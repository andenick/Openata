//! One note: up to seven readers on the same table, a drive, a filter for each side.

use crate::waves::{Choice, Place, Table, Warp};
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::synth::Adsr;
use ct_dsp::util::{Rng, fast_tanh, sin_turns};

pub const MOST: usize = 7;

/// Goals for the end of a chunk; the voice glides to them.
#[derive(Clone, Copy, Default)]
pub struct Aim {
    pub semis: f32,
    pub position: f32,
    pub warp_kind: usize,
    pub warp: f32,
    pub unison: usize,
    /// Cents from the middle to the outermost reader.
    pub detune: f32,
    pub spread: f32,
    /// log2 of Hz, before the envelope.
    pub cutoff: f32,
    pub env_cutoff: f32,
    pub env_position: f32,
    pub env_warp: f32,
    pub q: f32,
    /// 0 low 24, 1 low 12, 2 band, 3 high.
    pub mode: usize,
    pub drive: f32,
    pub sub: f32,
    pub level: f32,
    pub glide: f32,
    pub env: [f32; 4],
}

pub struct Voice {
    rate: f32,
    pub note: f32,
    pub vel: f32,
    /// Pitch now, on its way to `note`.
    pitch: f32,
    phase: [f32; MOST],
    sub: f32,
    pub amp: Adsr,
    filter: [[Svf; 2]; 2],
    now: Aim,
    fresh: bool,
    rng: Rng,
    /// The voice's own slow life: two wandering clocks.
    pub drift: [f32; 2],
    speed: [f32; 2],
    pub shown: [f32; 3],
    count: f32,
    mirrored: bool,
}

/// Resonance knob to Q.
pub fn quality(res: f32) -> f32 {
    0.6 * (res * 5.2).exp2()
}
/// Place of reader `k` of `n`, -1..=1.
fn seat(k: usize, n: usize) -> f32 {
    if n < 2 { 0.0 } else { 2.0 * k as f32 / (n - 1) as f32 - 1.0 }
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed.wrapping_mul(0x9e37_79b9).wrapping_add(77));
        Self {
            rate: 96_000.0,
            note: 60.0,
            vel: 0.0,
            pitch: 60.0,
            phase: [0.0; MOST],
            sub: 0.0,
            amp: Adsr::new(),
            filter: std::array::from_fn(|_| std::array::from_fn(|_| Svf::new())),
            now: Aim::default(),
            fresh: true,
            drift: [rng.uniform(), rng.uniform()],
            speed: [0.7 + 0.6 * rng.uniform(), 0.31 + 0.25 * rng.uniform()],
            rng,
            shown: [0.0; 3],
            count: 1.0,
            mirrored: seed % 2 == 0,
        }
    }
    pub fn prepare(&mut self, rate: f32) {
        self.rate = rate;
        self.amp.prepare(rate);
        self.filter.iter_mut().flatten().for_each(|f| f.prepare(rate));
    }
    pub fn reset(&mut self) {
        self.amp.reset();
        self.filter.iter_mut().flatten().for_each(Svf::reset);
        self.vel = 0.0;
    }
    pub fn is_silent(&self) -> bool {
        !self.amp.is_active()
    }
    /// `from`: pitch to glide from.
    pub fn start(&mut self, note: u8, vel: f32, from: f32, fresh: bool) {
        (self.note, self.vel) = (note as f32, vel);
        if fresh {
            self.reset();
            self.pitch = from;
            // The middle reader always starts at the same point, so single waves hit alike.
            for p in &mut self.phase {
                *p = self.rng.uniform();
            }
            self.phase[0] = 0.0;
            self.sub = 0.0;
        }
        self.vel = vel;
        self.fresh = fresh;
        self.amp.trigger();
    }
    /// The voice's own movement, -1..=1, `rate` in Hz. Two unrelated sines never repeat.
    pub fn wander(&mut self, rate: f32, secs: f32) -> f32 {
        for (d, s) in self.drift.iter_mut().zip(self.speed) {
            *d = (*d + rate * s * secs).fract();
        }
        0.65 * sin_turns(self.drift[0]) + 0.35 * sin_turns(self.drift[1])
    }
    pub fn render(&mut self, table: &Table, aim: &Aim, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let secs = n as f32 / self.rate;
        let [a, d, s, rel] = aim.env;
        self.amp.set(a, d, s, rel);
        let glide = if aim.glide < 1.0 { 1.0 } else { 1.0 - (-secs * 3000.0 / aim.glide).exp() };
        self.pitch += (self.note - self.pitch) * glide;
        if self.fresh {
            self.fresh = false;
            self.now = *aim;
            self.count = aim.unison as f32;
        }
        // The envelope is read at both ends of the chunk; between them everything glides.
        let e0 = self.amp.level();
        let was = self.now;
        self.now = *aim;
        // Readers that join or leave do so over 20 ms.
        let count = self.count;
        let to = aim.unison as f32;
        self.count = count + (to - count).clamp(-secs * 50.0 * 6.0, secs * 50.0 * 6.0);
        let used = (count.max(self.count).ceil() as usize).clamp(1, MOST);

        let hz = ct_dsp::util::midi_to_hz(self.pitch + aim.semis).min(0.2 * self.rate);
        let place_warp = |a: &Aim, e: f32| (a.warp + a.env_warp * e).clamp(0.0, 1.0);
        let place_pos = |a: &Aim, e: f32| (a.position + a.env_position * e).clamp(0.0, 1.0);
        let w0 = place_warp(&was, e0);
        let p0 = place_pos(&was, e0);
        let warp = Warp::new(aim.warp_kind, 0.5 * (w0 + place_warp(aim, e0)), hz / self.rate);
        let norm = 1.0 / (0.35 + 0.65 * count).sqrt();
        let mut inc = [0.0f32; MOST];
        let mut copy = [Choice::default(); MOST];
        let mut pan = [(0.0f32, 0.0f32); MOST];
        for k in 0..used {
            // Reader 0 sits in the middle; the others alternate outwards.
            let x = if used < 2 { 0.0 } else { seat(if k == 0 { used / 2 } else if k <= used / 2 { k - 1 } else { k }, used) };
            let f = hz * ct_dsp::util::semitones_to_ratio(0.01 * aim.detune * x);
            inc[k] = f / self.rate;
            copy[k] = Choice::new(inc[k] * (1.0 + 0.8 * (warp.steep - 1.0)));
            // Neighbours in pitch stand on opposite sides, and every second voice is mirrored, so
            // that no speaker is always the flat one.
            let order = ((x * 0.5 + 0.5) * (used - 1) as f32).round() as usize;
            let flip = if (order.min(used - 1 - order) % 2 == 0) == self.mirrored { 1.0 } else { -1.0 };
            let side = x.signum() * x.abs().sqrt() * aim.spread * flip;
            let weight = (count - k as f32).clamp(0.0, 1.0) * norm;
            pan[k] = (weight * (1.0 - side).min(1.0), weight * (1.0 + side).min(1.0));
        }
        let step = 1.0 / n as f32;
        let mut position = p0;
        let dpos = (place_pos(aim, e0) - p0) * step;
        let mut level = was.level;
        let dlevel = (aim.level - was.level) * step;
        let mut cut = was.cutoff;
        let dcut = (aim.cutoff - was.cutoff) * step;
        let mut q = was.q;
        let dq = (aim.q - was.q) * step;
        let drive = aim.drive;
        let make = 1.0 / (1.0 + 0.55 * (drive - 1.0));
        let modes = [SvfMode::Lowpass, SvfMode::Lowpass, SvfMode::Bandpass, SvfMode::Highpass];
        let mode = modes[aim.mode.min(3)];
        let twice = aim.mode == 0;
        // The level of a resonant filter's band output already follows its Q.
        let trim = if aim.mode == 2 { 1.3 } else { 1.0 };
        let sub_inc = 0.5 * hz / self.rate;
        let mut e = e0;
        for i in 0..n {
            position += dpos;
            level += dlevel;
            cut += dcut;
            q += dq;
            if i % 8 == 0 {
                let f = (cut + aim.env_cutoff * e).clamp(4.6, 14.2).exp2().min(0.4 * self.rate);
                // The first of two stages stays flat, the second rings.
                let (q0, q1) = if twice { (0.56, q) } else { (q, q) };
                for ch in &mut self.filter {
                    ch[0].set(mode, f, q0, 0.0);
                    if twice {
                        ch[1].set(mode, f, q1, 0.0);
                    }
                }
            }
            let place = Place::new(position);
            let (mut x, mut y) = (0.0, 0.0);
            for k in 0..used {
                let p = self.phase[k];
                self.phase[k] = p + inc[k];
                if self.phase[k] >= 1.0 {
                    self.phase[k] -= 1.0;
                }
                let (at, g) = warp.at(p);
                let v = table.read(copy[k], at, place) * g;
                x += v * pan[k].0;
                y += v * pan[k].1;
            }
            self.sub += sub_inc;
            self.sub -= (self.sub >= 1.0) as u32 as f32;
            let s = aim.sub * sin_turns(self.sub);
            let mut out = [x + s, y + s];
            e = self.amp.tick();
            for (v, f) in out.iter_mut().zip(&mut self.filter) {
                if drive > 1.0 {
                    *v = fast_tanh(*v * drive) * make;
                }
                *v = f[0].tick(*v);
                if twice {
                    *v = f[1].tick(*v);
                }
                // Resonance is held in by a soft ceiling rather than by the output.
                *v = 1.6 * fast_tanh(*v * 0.625) * trim;
            }
            l[i] += out[0] * e * level;
            r[i] += out[1] * e * level;
        }
        self.shown = [e, position, (cut + aim.env_cutoff * e).clamp(4.6, 14.2)];
    }
    pub fn release(&mut self) {
        self.amp.release();
    }
    pub fn at_pitch(&self) -> f32 {
        self.pitch
    }
}
