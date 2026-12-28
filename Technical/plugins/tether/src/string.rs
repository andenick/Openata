//! The slow string. A ring of springs is moved mode by mode, each with its exact solution, so it
//! cannot blow up however stiff, tight or undamped it is.

use ct_dsp::util::Rng;
use std::f32::consts::{PI, TAU};

/// Waves along the ring. 64 of them describe 128 masses.
pub const WAVES: usize = 64;
/// Times per second the string moves on. In between, the sound glides from one shape to the next.
pub const STEPS: f32 = 375.0;

pub const REST: [&str; 5] = ["Flat", "Sine", "Triangle", "Saw", "Pulse"];

/// Shape the string returns to: amplitude of wave `k` (from 1), as (cosine, sine) parts.
pub fn rest(kind: usize, k: usize) -> (f32, f32) {
    let f = k as f32;
    match kind {
        1 if k == 1 => (0.0, 1.0),
        2 if k % 2 == 1 => (0.0, 0.9 / (f * f) * if k % 4 == 1 { 1.0 } else { -1.0 }),
        3 => (0.0, 0.62 / f),
        // A pulse a fifth as long as the string.
        4 => ((PI * f * 0.2).sin() * 0.75 / f, 0.0),
        _ => (0.0, 0.0),
    }
}

/// Spectrum of a bump at `at` (0..1 along the string), `narrow` 0..1, of RMS 0.5.
pub fn bump(at: f32, narrow: f32) -> [(f32, f32); WAVES] {
    let width = 0.75 * 0.024f32.powf(narrow);
    let mut sum = 0.0;
    let size: [f32; WAVES] = std::array::from_fn(|i| {
        let a = (-0.5 * (width * (i as f32 + 1.0)).powi(2)).exp() / (1.0 + 0.04 * i as f32);
        sum += a * a;
        a
    });
    let g = 0.7 / sum.sqrt();
    // Rotate step by step instead of asking for 64 sines.
    let (s, c) = (TAU * at).sin_cos();
    let (mut x, mut y) = (1.0f32, 0.0f32);
    std::array::from_fn(|i| {
        (x, y) = (x * c - y * s, x * s + y * c);
        (g * size[i] * x, g * size[i] * y)
    })
}

#[derive(Clone, Copy, PartialEq)]
pub struct Material {
    /// Swings per second of the longest wave.
    pub motion: f32,
    /// 0: every place swings on its own at the same speed. 1: waves run along the string.
    pub tension: f32,
    pub stiffness: f32,
    /// Seconds for the longest wave to settle by 60 dB.
    pub settle: f32,
    pub wind: f32,
}

/// One step of motion for every wave, shared by all voices.
pub struct Law {
    step: [[f32; 3]; WAVES],
    kick: [f32; WAVES],
}
impl Law {
    pub const fn new() -> Self {
        Self { step: [[1.0, 0.0, 1.0]; WAVES], kick: [0.0; WAVES] }
    }
    /// Swings per second of wave `k` (from 1).
    pub fn speed(m: &Material, k: usize) -> f32 {
        let f = k as f32;
        let run = m.tension * m.tension;
        m.motion * ((1.0 - run) + run * f * f + 0.02 * m.stiffness * m.stiffness * f.powi(4)).sqrt()
    }
    pub fn set(&mut self, m: &Material) {
        let dt = 1.0 / STEPS;
        for i in 0..WAVES {
            let k = i + 1;
            // Faster than this and the steps can no longer show it.
            let w = TAU * Self::speed(m, k).min(0.42 * STEPS);
            let loss = 6.91 / m.settle * (0.8 + 0.2 * k as f32) + 0.8 * m.wind;
            let g = loss.min(0.95 * w);
            let wd = (w * w - g * g).sqrt();
            let (s, c) = (wd * dt).sin_cos();
            let e = (-g * dt).exp();
            self.step[i] = [e * (c + g / wd * s), e * w / wd * s, e * (c - g / wd * s)];
            self.kick[i] = 0.75 * m.wind * (2.0 * g * dt).sqrt() / (k as f32).powf(0.85);
        }
    }
}

#[derive(Clone)]
pub struct Slow {
    /// Cosine and sine parts of each wave: how far, and how fast (divided by its own speed).
    pub x: [(f32, f32); WAVES],
    v: [(f32, f32); WAVES],
    /// Where a finger holds it.
    held: f32,
}
impl Slow {
    pub const fn new() -> Self {
        Self { x: [(0.0, 0.0); WAVES], v: [(0.0, 0.0); WAVES], held: 0.0 }
    }
    pub fn clear(&mut self) {
        *self = Self::new();
    }
    /// Put the string to rest in its rest shape.
    pub fn settle(&mut self, kind: usize, level: f32) {
        self.clear();
        for (i, x) in self.x.iter_mut().enumerate() {
            let r = rest(kind, i + 1);
            *x = (r.0 * level, r.1 * level);
        }
    }
    pub fn hit(&mut self, b: &[(f32, f32); WAVES], level: f32) {
        for (x, b) in self.x.iter_mut().zip(b) {
            x.0 += b.0 * level;
            x.1 += b.1 * level;
        }
        // Striking a ringing string again and again must not pile up without end.
        let rms = (0.5 * self.x.iter().map(|x| x.0 * x.0 + x.1 * x.1).sum::<f32>()).sqrt();
        if rms > 0.9 {
            self.x.iter_mut().for_each(|x| *x = (x.0 * 0.9 / rms, x.1 * 0.9 / rms));
        }
    }
    /// One step. `push` is how far a finger lifts it with the bump `b`: going up it carries the
    /// string along, letting go leaves the string to swing back by itself.
    pub fn step(&mut self, law: &Law, kind: usize, level: f32, b: &[(f32, f32); WAVES], push: f32, storm: f32, rng: &mut Rng) {
        let carried = (push - self.held).max(0.0);
        self.held = push;
        for i in 0..WAVES {
            let r = rest(kind, i + 1);
            let to = (r.0 * level + b[i].0 * push, r.1 * level + b[i].1 * push);
            let [a, cross, d] = law.step[i];
            let kick = law.kick[i] + storm / (i + 1) as f32;
            let (n0, n1) = if kick > 0.0 { (1.7 * kick * rng.bipolar(), 1.7 * kick * rng.bipolar()) } else { (0.0, 0.0) };
            let x = (self.x[i].0 + b[i].0 * carried - to.0, self.x[i].1 + b[i].1 * carried - to.1);
            let v = (self.v[i].0 + n0, self.v[i].1 + n1);
            self.x[i] = (to.0 + a * x.0 + cross * v.0, to.1 + a * x.1 + cross * v.1);
            self.v[i] = (d * v.0 - cross * x.0, d * v.1 - cross * x.1);
        }
    }
}

pub const PATHS: [&str; 4] = ["Swing", "Wrinkle", "Mirror", "Stutter"];
/// Where along the string the scanner is at time `t` (0..1) of one cycle.
#[inline]
pub fn path(kind: usize, amount: f32, t: f32) -> f32 {
    use ct_dsp::util::sin_turns;
    match kind {
        0 => t + 0.55 * amount * sin_turns(t),
        1 => t + 0.16 * amount * sin_turns(5.0 * t),
        2 => {
            let back = 1.0 - (2.0 * t - 1.0).abs();
            t + (back - t) * amount
        }
        _ => {
            let u = 3.0 * t;
            let held = (u.floor() + (u - u.floor()).powi(4)) / 3.0;
            t + (held - t) * amount
        }
    }
}
