//! The transport: speed errors written in cents, turned into a moving read point.

use ct_dsp::{pitch::Drift, util::sin_turns};
use std::f32::consts::TAU;

pub struct Motion {
    sr: f32,
    wow: f32,
    flutter: [f32; 3],
    drift: Drift,
    rough: Drift,
    /// Distance of the read point from its centre, in samples.
    offset: f64,
    leak: f64,
    /// Speed error right now, in cents.
    pub cents: f32,
}

/// The three flutter partials: a capstan, its second and an idler. `(rate ratio, share)`.
const PARTS: [(f32, f32); 3] = [(1.0, 0.5), (2.0, 0.2), (1.37, 0.15)];

/// Greatest excursion in seconds for a sine of `cents` at `hz`.
fn swing(cents: f32, hz: f32) -> f32 {
    (2f32.powf(cents / 1200.0) - 1.0) / (TAU * hz)
}
/// Half the width of the window the read point needs, in seconds.
pub fn reach(wow: f32, wow_hz: f32, flutter: f32, flutter_hz: f32) -> f32 {
    1.45 * swing(wow, wow_hz) + 1.3 * swing(flutter, flutter_hz)
}

impl Motion {
    pub fn new() -> Self {
        Self { sr: 48_000.0, wow: 0.0, flutter: [0.0; 3], drift: Drift::new(11), rough: Drift::new(12), offset: 0.0, leak: 0.0, cents: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.drift.prepare(sr, 0.5);
        self.rough.prepare(sr, 14.0);
        self.leak = std::f64::consts::TAU * 0.05 / sr as f64;
        self.reset();
    }
    pub fn reset(&mut self) {
        self.wow = 0.0;
        self.flutter = [0.0, 0.3, 0.7];
        self.drift.reset();
        self.rough.reset();
        self.offset = 0.0;
        self.cents = 0.0;
    }
    /// Returns the read point's distance from centre in samples; positive is later.
    #[inline]
    pub fn tick(&mut self, wow: f32, wow_hz: f32, flutter: f32, flutter_hz: f32) -> f32 {
        self.wow = (self.wow + wow_hz / self.sr).fract();
        let (d, n) = (self.drift.tick().clamp(-2.0, 2.0), self.rough.tick().clamp(-2.0, 2.0));
        let mut f = 0.15 * n;
        for (p, (ratio, share)) in self.flutter.iter_mut().zip(PARTS) {
            *p = (*p + flutter_hz * ratio / self.sr).fract();
            f += share * sin_turns(*p);
        }
        self.cents = wow * (0.85 * sin_turns(self.wow) + 0.1 * d) + flutter * f;
        // Reading at speed p moves the read point by 1 - p per sample; the leak keeps it centred.
        let p = (self.cents as f64 * std::f64::consts::LN_2 / 1200.0).exp();
        self.offset += 1.0 - p - self.leak * self.offset;
        self.offset as f32
    }
}

/// Moments where the oxide has worn off. Smooth dips, random but repeatable.
pub struct Dropout {
    rng: ct_dsp::util::Rng,
    left: f32,
    length: f32,
    depth: f32,
}
impl Dropout {
    pub fn new(seed: u64) -> Self {
        Self { rng: ct_dsp::util::Rng::new(seed), left: 0.0, length: 1.0, depth: 0.0 }
    }
    /// `age` 0..=1. Returns a gain reduction in dB, 0 or below. Call at `rate` times a second.
    pub fn tick(&mut self, age: f32, rate: f32) -> f32 {
        if self.left <= 0.0 {
            let (a, b, c) = (self.rng.uniform(), self.rng.uniform(), self.rng.uniform());
            if a < 3.5 * age * age / rate {
                self.length = (0.02 + 0.13 * b * b) * rate;
                self.left = self.length;
                self.depth = age * (3.0 + 21.0 * c * c);
            }
            return 0.0;
        }
        self.left -= 1.0;
        let t = 1.0 - self.left / self.length;
        -self.depth * (0.5 - 0.5 * (TAU * t).cos())
    }
}
