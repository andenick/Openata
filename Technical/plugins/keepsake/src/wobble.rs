//! Pitch that will not hold still, defined in cents and integrated into a moving read point.

use ct_dsp::util::{Rng, sin_turns};
use std::f32::consts::TAU;

pub const KINDS: &[&str] = &["Warp", "Drift", "Flutter", "Slip"];

/// A smooth random walk between -1 and 1 that takes a new aim at each period.
struct Wander {
    rng: Rng,
    from: f32,
    to: f32,
    t: f32,
}
impl Wander {
    fn new(seed: u64) -> Self {
        Self { rng: Rng::new(seed), from: 0.0, to: 0.0, t: 1.0 }
    }
    #[inline]
    fn tick(&mut self, inc: f32, glide: f32) -> f32 {
        self.t += inc;
        if self.t >= 1.0 {
            self.t = self.t.fract();
            self.from = self.to;
            // Always a clear move: aims alternate between the halves.
            let v = self.rng.range(0.25, 1.0);
            self.to = if self.from > 0.0 { -v } else { v };
        }
        let s = (self.t / glide).min(1.0);
        self.from + (self.to - self.from) * s * s * (3.0 - 2.0 * s)
    }
}

pub struct Wobble {
    sr: f32,
    phase: f32,
    fast: f32,
    wander: [Wander; 2],
    offset: [f64; 2],
    pub cents: [f32; 2],
}
/// The window in seconds the read point may use on either side of its centre.
pub const LIMIT_S: f32 = 0.045;

/// Largest pitch deviation for a knob position. Squared, so the first half stays musical.
pub fn depth(amount: f32) -> f32 {
    70.0 * amount * amount
}
/// `(leak in Hz, excursion in seconds)` for a depth in cents.
pub fn reach(kind: usize, cents: f32, hz: f32) -> (f32, f32) {
    let ratio = 2f32.powf(cents / 1200.0) - 1.0;
    match kind {
        0 => (0.05, 1.15 * ratio / (TAU * hz)),
        1 => (0.12 * hz, 0.55 * ratio / hz),
        2 => (0.05, 1.3 * ratio / (TAU * 6.0 * hz.max(0.5))),
        _ => (0.3 * hz, 0.75 * ratio / hz),
    }
}

impl Wobble {
    pub fn new() -> Self {
        Self { sr: 48_000.0, phase: 0.0, fast: 0.0, wander: [Wander::new(21), Wander::new(22)], offset: [0.0; 2], cents: [0.0; 2] }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.reset();
    }
    pub fn reset(&mut self) {
        *self = Self { sr: self.sr, ..Self::new() };
    }
    /// Read-point offsets in samples for left and right. `spread` 0..=1 sets them apart.
    #[inline]
    pub fn tick(&mut self, kind: usize, cents: f32, hz: f32, leak_hz: f32, spread: f32) -> [f32; 2] {
        let inc = hz / self.sr;
        self.phase = (self.phase + inc).fract();
        self.fast = (self.fast + 6.0 * hz.max(0.5) / self.sr).fract();
        let glide = if kind == 3 { 0.06 } else { 1.0 };
        let w = [self.wander[0].tick(inc, glide), self.wander[1].tick(inc * 0.83, glide)];
        let shape = |turn: f32, w: f32| match kind {
            0 => sin_turns(self.phase + turn),
            2 => 0.6 * sin_turns(self.fast + turn) + 0.25 * sin_turns(2.7 * self.fast + 0.2) + 0.15 * w,
            _ => w,
        };
        let a = shape(0.0, w[0]);
        let b = if kind == 0 || kind == 2 { shape(0.3 * spread, w[0]) } else { a + (w[1] - a) * spread };
        self.cents = [cents * a, cents * b];
        let leak = (TAU * leak_hz / self.sr) as f64;
        std::array::from_fn(|k| {
            let p = (self.cents[k] as f64 * std::f64::consts::LN_2 / 1200.0).exp();
            self.offset[k] += 1.0 - p - leak * self.offset[k];
            self.offset[k] as f32
        })
    }
}
