//! One slot of the kit: the machine that plays a [`Recipe`].

use crate::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::util::{fast_tanh, sin_turns};

pub struct Slot {
    sr: f32,
    pub on: bool,
    pub held: bool,
    pub key: u8,
    pub pad: Pad,
    pub vel: f32,
    /// Samples since the hit.
    pub age: u32,
    pub finger: Finger,
    pub rolled: i64,
    /// Peak level that falls quickly, for the meters.
    pub peak: f32,
    luck: [f32; 4],
    /// Place on the drum when it was struck.
    place: f32,
    phase: [f32; 4],
    mod_phase: f32,
    env: [f32; 4],
    fall: [f32; 2],
    hiss: f32,
    burst: f32,
    claps: u8,
    choking: bool,
    shut: f32,
    gain: f32,
    low: Svf,
    high: Svf,
    /// A second high-pass for hats and cymbals, which must stay clear of the drums.
    thin: Svf,
    dull: f32,
    last: f32,
    ghost: f32,
    seed: u64,
    rng: Rng,
}

impl Slot {
    pub fn new(seed: u64) -> Self {
        Self {
            sr: 48_000.0,
            on: false,
            held: false,
            key: 255,
            pad: Pad { drum: HOME.iter().rposition(|h| h.0 <= seed as usize).unwrap_or(0), semis: 0.0, kind: 0 },
            vel: 0.0,
            age: 0,
            finger: Finger::default(),
            rolled: i64::MIN,
            peak: 0.0,
            luck: [0.0; 4],
            place: 0.0,
            phase: [0.0; 4],
            mod_phase: 0.0,
            env: [0.0; 4],
            fall: [0.0; 2],
            hiss: 0.0,
            burst: 0.0,
            claps: 0,
            choking: false,
            shut: 1.0,
            gain: 0.0,
            low: Svf::new(),
            high: Svf::new(),
            thin: Svf::new(),
            dull: 0.0,
            last: 0.0,
            ghost: 0.0,
            seed,
            rng: Rng::new(0x6b69_7400 + seed),
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.low.prepare(sr);
        self.high.prepare(sr);
        self.thin.prepare(sr);
    }
    pub fn reset(&mut self) {
        *self = Self::new(self.seed).with(self.sr);
    }
    fn with(mut self, sr: f32) -> Self {
        self.prepare(sr);
        self
    }
    pub fn strike(&mut self, key: u8, pad: Pad, vel: f32, luck: [f32; 4]) {
        // What still rings fades within a few milliseconds under the new hit.
        self.ghost += self.last;
        self.last = 0.0;
        (self.on, self.key, self.pad, self.vel, self.age, self.luck) = (true, key, pad, vel, 0, luck);
        (self.phase, self.mod_phase, self.env, self.fall) = ([0.0; 4], 0.0, [1.0; 4], [1.0; 2]);
        (self.hiss, self.burst, self.claps, self.choking, self.shut) = (1.0, 1.0, 0, false, 1.0);
        self.gain = -1.0;
        self.dull = 0.0;
    }
    pub fn hold(&mut self, t: &Touch) {
        self.held = true;
        self.rolled = i64::MIN;
        self.finger.start(t, self.key);
        self.place = self.finger.slide;
    }
    pub fn choke(&mut self) {
        self.choking = true;
    }
    pub fn ghosting(&self) -> bool {
        self.ghost.abs() > 1e-5
    }
    /// Milliseconds since the last hit for the picture, or what is already shown if newer.
    pub fn seen_ms(&self, shown: f32, sr: f32) -> f32 {
        let own = if self.on { self.age as f32 * 1000.0 / sr } else { -1.0 };
        // Slots of one drum are visited in turn: the first one of each writes fresh.
        let first = HOME[self.pad.drum].0 as u64 == self.seed;
        if first || own >= 0.0 && (shown < 0.0 || own < shown) { own } else { shown }
    }
    pub fn render(&mut self, c: &Ctx, get: &dyn Fn(usize) -> f32, metal: &[f32; CHUNK], out: &mut [f32]) {
        let sr = self.sr;
        let fade = (-1000.0 / (1.2 * sr)).exp();
        if !self.on {
            for o in out {
                *o = self.ghost;
                self.ghost *= fade;
            }
            return;
        }
        let push = self.finger.pressure * get(PRESS);
        let slide = self.finger.slide * get(SLIDE);
        let to = |k: usize, i: usize, v: f32| if c.choice(k) == i { v } else { 0.0 };
        // A slide over the pad bends place live; where the finger landed counts from the start.
        let place = to(SLIDE_TO, 0, slide * 1.6).clamp(0.0, 1.0);
        let stroke = Stroke {
            vel: self.vel,
            place,
            semis: self.finger.bend + 0.5 * self.luck[0] + 12.0 * (to(PRESS_TO, 1, push) + to(SLIDE_TO, 2, slide)),
            length: (1.0 + 0.18 * self.luck[1]) * 4f32.powf(to(SLIDE_TO, 1, slide)) * (1.0 - 0.93 * to(PRESS_TO, 2, push.abs() * 1.6).min(1.0)),
        };
        let r = recipe(self.pad, stroke, get);
        let top = 0.45 * sr;
        let per_ms = 1000.0 / sr;
        let k60 = |ms: f32| (-6.907_755 * per_ms / ms.max(3.0)).exp();
        let k1 = |ms: f32| (-per_ms / ms).exp();
        let (env, fall) = (r.ms.map(k60), r.fall.map(|f| k1(f.1.max(1.0))));
        let (hiss, burst) = (k60(r.hiss_ms), k60(r.burst_ms));
        let shut = if self.choking { k1(7.0) } else { 1.0 };
        let tonal = r.amp.iter().any(|a| *a > 0.0);
        let noisy = r.noise + r.metal + r.burst > 0.0;
        let thin = self.pad.drum >= CLOSED;
        if noisy {
            self.thin.set(SvfMode::Highpass, (0.8 * r.band.0).min(top), 0.9, 0.0);
            self.low.set(SvfMode::Highpass, r.band.0.min(top), 0.75, 0.0);
            self.high.set(SvfMode::Lowpass, r.band.1.min(top), if self.pad.drum == CLAP { 1.6 } else { 0.7 }, 0.0);
        }
        // Highs die first, as air and wires take them.
        let left = self.hiss.max(if tonal { self.env[0] * 0.8 } else { 0.0 });
        let cut = (r.cut * (1.0 + 0.35 * self.luck[2]) * (0.4 + 0.6 * left)).min(top);
        let dull = 1.0 - (-std::f32::consts::TAU * cut / sr).exp();
        let soft = 1.0 - get(VELOCITY) * (1.0 - self.vel * (0.35 + 0.65 * self.vel));
        let gain = r.gain * soft * 10f32.powf((get(level_param(self.pad.drum)) + 2.0 * self.luck[3]) / 20.0);
        if self.gain < 0.0 {
            self.gain = gain;
        }
        let dg = (gain - self.gain) / out.len() as f32;
        let squash = 1.0 / fast_tanh(r.squash);
        let gap = (r.claps.1 / per_ms) as u32;
        let inc = r.hz / sr;
        let mut peak = 0.0f32;
        for (i, o) in out.iter_mut().enumerate() {
            let mut y = 0.0;
            if tonal {
                let hz = inc * (1.0 + r.fall[0].0 * self.fall[0] + r.fall[1].0 * self.fall[1]);
                self.fall[0] *= fall[0];
                self.fall[1] *= fall[1];
                let bent = if r.fm.1 > 0.0 {
                    self.mod_phase = (self.mod_phase + hz * r.fm.0).fract();
                    r.fm.1 * 0.16 * self.env[1] * sin_turns(self.mod_phase)
                } else {
                    0.0
                };
                for k in 0..4 {
                    let step = hz * r.ratio[k];
                    self.phase[k] += step;
                    self.phase[k] -= self.phase[k].floor();
                    if r.amp[k] > 0.0 && step < 0.45 {
                        y += r.amp[k] * self.env[k] * sin_turns(self.phase[k] + bent);
                    }
                    self.env[k] *= env[k];
                }
                y = fast_tanh(y * r.squash) * squash;
            }
            if noisy {
                if self.claps < r.claps.0 && gap > 0 && self.age >= gap * (self.claps as u32 + 1) {
                    self.claps += 1;
                    (self.burst, self.hiss) = (1.0 - 0.12 * self.claps as f32, 1.0);
                }
                // While hands still arrive only the bursts sound, not the tail.
                let tail = if self.claps < r.claps.0 { 0.0 } else { self.hiss };
                let n = self.rng.bipolar() * (r.noise * tail + r.burst * self.burst) + metal[i] * r.metal * tail;
                let n = if thin { self.thin.tick(n) } else { n };
                y += self.high.tick(self.low.tick(n));
                self.hiss *= hiss;
                self.burst *= burst;
            }
            self.dull += (y - self.dull) * dull;
            self.shut *= shut;
            self.gain += dg;
            self.last = self.dull * self.gain * self.shut;
            *o = self.last + self.ghost;
            self.ghost *= fade;
            peak = peak.max(o.abs());
            self.age += 1;
        }
        self.peak = peak.max(self.peak * (-(out.len() as f32) / (0.12 * sr)).exp());
        let level = self.env.iter().zip(r.amp).fold(0.0f32, |a, (e, m)| a.max(e * m)).max((r.noise + r.metal) * self.hiss).max(r.burst * self.burst);
        if level < 1e-4 || self.shut < 1e-4 {
            self.on = false;
            self.ghost += self.last;
            (self.last, self.peak) = (0.0, 0.0);
        }
    }
}
