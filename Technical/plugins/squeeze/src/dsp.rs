//! Detector, gain ballistics, colour and level match.

use crate::*;
use ct_core::viz::HIST;
use ct_dsp::delay::DelayLine;
use ct_dsp::dynamics::GainComputer;
use ct_dsp::filter::{Biquad, Svf, SvfMode};
use ct_dsp::meter::k_weighting;
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_dsp::util::{DcBlock, OnePoleSmoother, db_to_lin, fast_tanh, flush, lerp, time_coef};

/// Seconds shown in the picture's history.
pub const SECONDS: f32 = 2.5;
pub const SILENT: f32 = -120.0;

pub fn to_db(x: f32) -> f32 {
    20.0 * x.max(1e-6).log10()
}

/// How much of each behaviour a Character setting contains: clean, optical, FET. Sums to 1.
pub fn weights(character: f32) -> [f32; 3] {
    let c = character.clamp(0.0, 1.0) * 2.0;
    [(1.0 - c).max(0.0), 1.0 - (c - 1.0).abs(), (c - 1.0).max(0.0)]
}

/// Static curves of the three behaviours. Optical is rounder, FET is sharper.
pub fn curves(threshold: f32, ratio: f32, knee: f32) -> [GainComputer; 3] {
    [knee, knee + 12.0, knee * 0.5].map(|k| GainComputer::new(threshold, ratio, k))
}

/// Gain change in dB (0 or negative) once everything has settled.
pub fn static_gain(curves: &[GainComputer; 3], w: &[f32; 3], range: f32, level: f32) -> f32 {
    curves.iter().zip(w).map(|(c, w)| w * c.compress_db(level).max(-range)).sum()
}

#[derive(Clone, Copy, Default)]
struct Coefs {
    att: f64,
    rel: f64,
    slow_att: f64,
    slow_rel: f64,
    /// FET: the same knobs seen through a feedback loop, `ratio` times faster.
    fb_att: f64,
    fb_rel: f64,
    opto_att: f64,
    opto_rel: f64,
    memory: f64,
    auto: bool,
    release_ms: f64,
    sr: f64,
}

/// Gain reduction (positive dB) of one channel in the three behaviours at once, so that Character
/// can blend between them without a switch.
///
/// Each is a "smooth decoupled" detector (Giannoulis, Massberg and Reiss, 2012): a peak hold with
/// release, then a one-pole attack.
#[derive(Clone, Default)]
struct Ballistics {
    peak: [f64; 3],
    slow: [f64; 2],
    out: [f64; 3],
    lit: f64,
}

impl Ballistics {
    #[inline]
    fn tick(&mut self, target: [f32; 3], over_out: f32, k: &Coefs) -> [f32; 3] {
        let t = target.map(|x| flush(-x as f64));
        // Clean. Auto adds a slow envelope that only sustained reduction can charge.
        self.peak[0] = t[0].max(self.peak[0] + k.rel * (t[0] - self.peak[0]));
        let c = if t[0] > self.slow[0] { k.slow_att } else { k.slow_rel };
        self.slow[0] += c * (t[0] - self.slow[0]);
        let p = if k.auto { self.peak[0].max(self.slow[0]) } else { self.peak[0] };
        self.out[0] = flush(self.out[0] + k.att * (p - self.out[0]));
        // Optical: half lets go quickly, half slowly, and slower the longer the cell was lit.
        self.peak[1] = t[1].max(self.peak[1] + k.opto_rel * (t[1] - self.peak[1]));
        self.lit += k.memory * ((t[1] / 8.0).min(1.0) - self.lit);
        if t[1] > self.slow[1] {
            self.slow[1] = t[1];
        } else {
            let ms = (k.release_ms * (3.0 + 27.0 * self.lit)).min(6000.0);
            self.slow[1] += (t[1] - self.slow[1]) / (ms * 0.001 * k.sr).max(1.0);
        }
        self.out[1] = flush(self.out[1] + k.opto_att * (0.5 * (self.peak[1] + self.slow[1]) - self.out[1]));
        // FET: while the *output* is over the threshold the loop is closed and everything is quicker.
        let closed = over_out as f64 - self.out[2] > 0.0;
        let c = if closed { k.fb_rel } else { k.rel };
        self.peak[2] = t[2].max(self.peak[2] + c * (t[2] - self.peak[2]));
        self.out[2] = flush(self.out[2] + k.fb_att * (self.peak[2] - self.out[2]));
        self.out.map(|x| x as f32)
    }
}

/// Compares K-weighted energy before and after the gain and returns the make-up that evens them out.
/// Listens quickly after a control moves, then averages over ever longer, so it settles and stays.
struct Match {
    base: [f32; MATCH],
    settling: usize,
    k: [[Biquad; 2]; 4],
    e_in: f64,
    e_out: f64,
    /// Short-term and overall input energy, to leave quiet stretches out as loudness meters do.
    short: f64,
    all: f64,
    /// Seconds left before a new phrase counts: its first peak always slips through the attack.
    wait: f64,
    age: f64,
    gain: OnePoleSmoother,
}

impl Match {
    fn new() -> Self {
        Self {
            base: [0.0; MATCH],
            settling: 0,
            k: std::array::from_fn(|_| [Biquad::new(), Biquad::new()]),
            e_in: 1e-3,
            e_out: 1e-3,
            short: 0.0,
            all: 0.0,
            wait: 0.1,
            age: 0.0,
            gain: OnePoleSmoother::new(0.0),
        }
    }
    fn prepare(&mut self, sr: f32) {
        for ch in &mut self.k {
            for (f, c) in ch.iter_mut().zip(k_weighting(sr)) {
                f.prepare(sr);
                f.set(c);
            }
        }
        self.gain.prepare(sr, 40.0);
        self.start(0.0);
    }
    fn start(&mut self, guess_db: f32) {
        self.k.iter_mut().flatten().for_each(|f| f.reset());
        (self.e_in, self.short, self.all, self.age) = (1e-3, 0.0, 0.0, 0.0);
        self.wait = 0.1;
        self.e_out = 1e-3 * 10f64.powf(-guess_db as f64 / 10.0);
        self.gain.reset(guess_db);
    }
    /// Only shorten the integration window once the knobs have stopped moving for 150 ms.
    /// The input and output meters still hear every change made by a movement or camera route.
    fn controls(&mut self, c: &Ctx, first: bool) {
        let mut moved = false;
        for (i, last) in self.base.iter_mut().enumerate() {
            let base = c.base_norm(i);
            moved |= i != OUTPUT && i != MIX && *last != base;
            *last = base;
        }
        if first {
            self.settling = 0;
        } else if moved {
            self.settling = (0.15 * c.sr) as usize;
        } else if self.settling > 0 {
            self.settling = self.settling.saturating_sub(c.n);
            if self.settling == 0 {
                self.age = self.age.min(0.3);
            }
        }
    }
    #[inline]
    fn listen(&mut self, x: [f32; 4], dt: f64) {
        let e: [f64; 4] = std::array::from_fn(|i| {
            let [a, b] = &mut self.k[i];
            let y = b.tick(a.tick(x[i])) as f64;
            y * y
        });
        let (a, b) = (e[0] + e[1], e[2] + e[3]);
        // Quiet passages say nothing about the setting, so they do not move it.
        self.short += dt / 0.1 * (a - self.short);
        if self.short > 1e-7 {
            self.wait -= dt;
            self.all += dt / (0.5 * self.age + 0.2) * (a - self.all);
        }
        if self.short < 1e-7 {
            self.wait = 0.1;
        } else if self.wait <= 0.0 && self.short > 0.1 * self.all {
            self.age = (self.age + dt).min(20.0);
            // The window grows to half the time since the change: the first hit is soon forgotten.
            let c = dt / (0.5 * self.age + 0.2);
            self.e_in += c * (a - self.e_in);
            self.e_out += c * (b - self.e_out);
        }
    }
    fn wanted_db(&self) -> f32 {
        (10.0 * ((self.e_in + 1e-15) / (self.e_out + 1e-15)).log10()) as f32
    }
}

/// Reads one delay, or glides from the old one to the new one when it changes.
#[derive(Default)]
struct Glide {
    from: usize,
    to: usize,
    t: f32,
}
impl Glide {
    fn aim(&mut self, d: usize) {
        if d != self.to && self.t >= 1.0 {
            (self.from, self.to, self.t) = (self.to, d, 0.0);
        }
    }
    #[inline]
    fn advance(&mut self, step: f32) {
        self.t = (self.t + step).min(1.0);
    }
    #[inline]
    fn read(&self, line: &DelayLine, extra: usize) -> f32 {
        let b = line.read(self.to + extra);
        if self.t >= 1.0 { b } else { lerp(line.read(self.from + extra), b, self.t) }
    }
}

struct Channel {
    low_cut: Svf,
    power: f32,
    ballistics: Ballistics,
    input: DelayLine,
    wet: DelayLine,
    os: Oversampler,
    dc: DcBlock,
}

pub struct Squeeze {
    sr: f32,
    first: bool,
    shown: bool,
    ch: [Channel; 2],
    look: Glide,
    os_delay: usize,
    level: Match,
    listen: [OnePoleSmoother; 3],
    keyed: OnePoleSmoother,
    // Picture and meters.
    env: f32,
    low: f32,
    count: f32,
    avg: f64,
}

impl Squeeze {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            first: true,
            shown: false,
            ch: std::array::from_fn(|_| Channel {
                low_cut: Svf::new(),
                power: 0.0,
                ballistics: Ballistics::default(),
                input: DelayLine::new(),
                wet: DelayLine::new(),
                os: Oversampler::new(),
                dc: DcBlock::new(),
            }),
            look: Glide::default(),
            os_delay: 0,
            level: Match::new(),
            listen: std::array::from_fn(|_| OnePoleSmoother::new(0.0)),
            keyed: OnePoleSmoother::new(0.0),
            env: 0.0,
            low: 0.0,
            count: 0.0,
            avg: 0.0,
        }
    }
    fn look_samples(ms: f32, sr: f32) -> usize {
        (ms * 0.001 * sr).round() as usize
    }
}

impl Processor for Squeeze {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for c in &mut self.ch {
            c.low_cut.prepare(sr);
            c.input.prepare(sr, 14.0);
            c.wet.prepare(sr, 4.0);
            c.os.prepare(sr, 4, OversamplePhase::LowLatency);
            c.dc.prepare(sr);
        }
        self.os_delay = self.ch[0].os.latency();
        self.level.prepare(sr);
        self.listen.iter_mut().for_each(|s| s.prepare(sr, 5.0));
        self.keyed.prepare(sr, 5.0);
        self.shown = false;
        self.reset();
    }
    fn reset(&mut self) {
        for c in &mut self.ch {
            c.low_cut.reset();
            c.power = 0.0;
            c.ballistics = Ballistics::default();
            c.input.reset();
            c.wet.reset();
            c.os.reset();
            c.dc.reset();
        }
        self.look = Glide { t: 1.0, ..Default::default() };
        (self.env, self.low, self.count, self.avg) = (0.0, 0.0, 0.0, 0.0);
        self.first = true;
    }
    fn latency_for(&self, p: &dyn Fn(usize) -> f32) -> usize {
        self.os_delay + Self::look_samples(p(LOOK), self.sr)
    }
    fn tail(&self) -> f32 {
        0.1
    }

    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let sr = self.sr;
        let (threshold, ratio, range) = (c.get(THRESHOLD), c.get(RATIO), c.get(RANGE));
        let w = weights(c.get(CHARACTER));
        let curve = curves(threshold, ratio, c.get(KNEE));
        let (att, rel) = (c.get(ATTACK), c.get(RELEASE));
        let k = Coefs {
            att: time_coef(att, sr),
            rel: time_coef(rel, sr),
            slow_att: time_coef(250.0, sr),
            slow_rel: time_coef(rel * 10.0, sr),
            fb_att: time_coef(att / ratio, sr),
            fb_rel: time_coef(rel / ratio, sr),
            opto_att: time_coef(att.max(0.5), sr),
            opto_rel: time_coef(rel * 0.4, sr),
            memory: time_coef(2500.0, sr),
            auto: c.on(AUTO),
            release_ms: rel as f64,
            sr: sr as f64,
        };
        let cut = c.get(LOW_CUT);
        let filtered = cut > 20.5;
        if filtered && c.changed(LOW_CUT) || self.first {
            self.ch.iter_mut().for_each(|h| h.low_cut.set(SvfMode::Highpass, cut, 0.707, 0.0));
        }
        let average = c.choice(DETECT) == 1;
        let win = time_coef(10.0, sr) as f32;
        let mut link = c.ramp(LINK);
        let colour = c.get(COLOUR);
        // Compressed sound hovers around the threshold, so the curves are scaled to it: a quiet track
        // gets the same colour as a loud one, and transients that escape the attack get more.
        let reference = db_to_lin(threshold.max(-40.0) + 6.0);

        // No sidechain connected: listen to the input, and say so.
        let wants_key = c.choice(KEY) == 1;
        let key = c.sidechain.filter(|_| wants_key);
        let keyed = if key.is_some() { 1.0 } else { 0.0 };

        let look = Self::look_samples(c.get(LOOK), sr);
        let monitor = c.choice(LISTEN);
        // Make-up can never exceed what the curve could have taken away.
        let most = -static_gain(&curve, &w, range, 0.0);
        let matching = c.on(MATCH);
        self.level.controls(c, self.first);
        if self.first {
            self.look = Glide { from: look, to: look, t: 1.0 };
            for (i, s) in self.listen.iter_mut().enumerate() {
                s.reset((i == monitor) as u8 as f32);
            }
            self.keyed.reset(keyed);
            let guess = -static_gain(&curve, &w, range, -10.0) * 0.6;
            self.level.start(if matching { guess } else { 0.0 });
            self.first = false;
        }
        self.look.aim(look);
        if !self.shown {
            // An untouched history should read as silence, not as full scale.
            (0..HIST).for_each(|_| (c.viz.push(0, SILENT), c.viz.push(1, 0.0)).0);
            self.shown = true;
        }

        let (mut out_gain, mut mix) = (c.ramp_db(OUTPUT), c.ramp(MIX));
        let dt = 1.0 / sr as f64;
        let env_fall = (-1.0 / (0.05 * sr)).exp();
        let every = sr * SECONDS / HIST as f32;
        let mut gr_now = 0.0;
        let want = if matching { self.level.wanted_db().clamp(-3.0, most + 0.5) } else { 0.0 };
        let mut makeup = db_to_lin(self.level.gain.value());
        let next = {
            for _ in 1..c.n {
                self.level.gain.tick(want);
            }
            db_to_lin(self.level.gain.tick(want))
        };
        let makeup_step = (next - makeup) / c.n as f32;

        for i in 0..c.n {
            let x = [l[i], r[i]];
            let ext = self.keyed.tick(keyed);
            let mut det = [0.0f32; 2];
            let mut level = [0.0f32; 2];
            for j in 0..2 {
                let h = &mut self.ch[j];
                h.input.push(x[j]);
                let side = key.map_or(0.0, |(a, b)| if j == 0 { a[i] } else { b[i] });
                let mut d = lerp(x[j], side, ext);
                if filtered {
                    d = h.low_cut.tick(d);
                }
                det[j] = d;
                h.power += win * (d * d - h.power);
                // Average mode reads a sine the same as peak mode does.
                level[j] = to_db(if average { (2.0 * h.power).sqrt() } else { d.abs() });
            }
            let top = level[0].max(level[1]);
            let lk = link.tick();
            self.look.advance(100.0 / sr);
            let mut wet = [0.0f32; 2];
            let mut dry = [0.0f32; 2];
            let mut gr = 0.0f32;
            for j in 0..2 {
                let h = &mut self.ch[j];
                let lev = lerp(level[j], top, lk);
                let target: [f32; 3] = std::array::from_fn(|m| curve[m].compress_db(lev).max(-range));
                let g = h.ballistics.tick(target, lev - threshold, &k);
                let g = w[0] * g[0] + w[1] * g[1] + w[2] * g[2];
                gr = gr.max(g);
                let v = self.look.read(&h.input, 0) * db_to_lin(-g);
                h.wet.push(v);
                // Only what the colour *adds* goes through the oversampler, so the clean end stays
                // clean and the round trip cannot dull it.
                let work = (g / 12.0).min(1.0);
                let opto = colour * w[1] * (0.02 + 0.05 * work);
                let fet = colour * w[2] * (0.3 + 0.5 * work);
                let add = reference
                    * h.os.tick(v / reference, |v| {
                        let a = opto * v * v / (1.0 + v * v);
                        a + if fet > 1e-3 { fast_tanh(fet * v) / fet - v } else { 0.0 }
                    });
                wet[j] = h.wet.read(self.os_delay) + h.dc.tick(add);
                dry[j] = self.look.read(&h.input, self.os_delay);
            }
            self.level.listen([dry[0], dry[1], wet[0], wet[1]], dt);
            makeup += makeup_step;
            let (m, o) = (mix.tick(), out_gain.tick());
            let s: [f32; 3] = std::array::from_fn(|n| self.listen[n].tick((n == monitor) as u8 as f32));
            for (j, y) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let result = lerp(dry[j], wet[j] * makeup, m) * o;
                *y = result * s[0] + (dry[j] - wet[j]) * s[1] + det[j] * s[2];
            }

            // Telemetry: held detector peak, and the deepest reduction in each column.
            let p = 10f32.powf(top * 0.05);
            self.env = p.max(self.env * env_fall);
            self.low = self.low.max(gr);
            gr_now = gr;
            self.count += 1.0;
            if self.count >= every {
                self.count -= every;
                c.viz.push(0, to_db(self.env));
                c.viz.push(1, -self.low);
                self.low = 0.0;
            }
        }
        if self.env > 1e-3 {
            self.avg += time_coef(1000.0, sr) * c.n as f64 * (gr_now as f64 - self.avg);
        }
        c.viz.set(0, gr_now);
        c.viz.set(1, self.avg as f32);
        c.viz.set(2, to_db(self.env));
        c.viz.set(3, self.level.gain.value());
        c.viz.set(4, if !wants_key { 0.0 } else if key.is_some() { 1.0 } else { 2.0 });
    }
}
