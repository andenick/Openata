//! A tuned string that can be bent while it rings, without losing its highs.
//!
//! A Karplus-Strong loop with the loss filter and tuning of ct-dsp's `KarplusString` (D. Jaffe and
//! J. O. Smith, CMJ 1983). The fraction of a sample is read with a sixth-order Lagrange polynomial
//! that moves every sample, instead of an allpass that has to be swapped out during a bend.

use std::f64::consts::TAU;

#[derive(Clone)]
pub struct Loop {
    // The first five cells are mirrored after the ring for contiguous six-tap reads.
    buf: Vec<f32>,
    tuning: Option<[f32; 4]>,
    mask: usize,
    pos: usize,
    delay: f32,
    goal: f32,
    w: [f32; 6],
    whole: usize,
    g: f32,
    a: f32,
    lp: f32,
    /// What went into the loop last.
    pub out: f32,
}

/// Weights of six neighbouring samples for a point `t` (0..1) between the third and fourth.
#[inline]
fn lagrange(t: f32) -> [f32; 6] {
    let (a, b, c, d, e, f) = (t + 2.0, t + 1.0, t, t - 1.0, t - 2.0, t - 3.0);
    let (ab, cd, ef) = (a * b, c * d, e * f);
    [
        b * cd * ef * (-1.0 / 120.0),
        a * cd * ef * (1.0 / 24.0),
        ab * d * ef * (-1.0 / 12.0),
        ab * c * ef * (1.0 / 12.0),
        ab * cd * f * (-1.0 / 24.0),
        ab * cd * e * (1.0 / 120.0),
    ]
}

impl Loop {
    pub fn new() -> Self {
        Self { buf: vec![0.0; 13], tuning: None, mask: 7, pos: 0, delay: 100.0, goal: 100.0, w: [0.0; 6], whole: 0, g: 0.0, a: 0.0, lp: 0.0, out: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32, lowest_hz: f32) {
        let n = ((sr / lowest_hz) as usize + 16).next_power_of_two();
        self.buf = vec![0.0; n + 5];
        self.tuning = None;
        self.mask = n - 1;
        self.clear();
    }
    pub fn clear(&mut self) {
        self.buf.fill(0.0);
        (self.lp, self.out, self.pos) = (0.0, 0.0, 0);
    }
    /// `t60` in seconds for the fundamental, `bright` 0..1. The pitch glides there over the next
    /// `run`, or jumps.
    pub fn tune(&mut self, sr: f32, hz: f32, t60: f32, bright: f32, jump: bool) {
        let key = [sr, hz, t60, bright];
        // After a bend, the last accumulated step may differ from the goal by
        // a few ulps. Re-read the fractional weights even on a tuning hit.
        if self.tuning == Some(key) {
            if jump {
                self.delay = self.goal;
            }
            self.fraction();
            return;
        }
        self.tuning = Some(key);
        let (sr, f) = (sr as f64, (hz as f64).clamp(sr as f64 / (self.mask as f64 - 12.0), 0.15 * sr as f64));
        let w = TAU * f / sr;
        let (sin, cos) = w.sin_cos();
        // Loop gain needed at the fundamental, and the darkest filter that still allows it.
        let rho = (-6.907_755 / (f * t60.max(0.01) as f64)).exp();
        let (p, q) = (1.0 - rho * rho, 1.0 - rho * rho * cos);
        let most = p / (q + (q * q - p * p).max(0.0).sqrt());
        let a = (0.75 * (1.0 - bright.clamp(0.0, 1.0) as f64).powi(2)).min(most * 0.999);
        let size = (1.0 - a) / (1.0 - 2.0 * a * cos + a * a).sqrt();
        self.a = a as f32;
        self.g = (rho / size).min(0.999_99) as f32;
        let late = (a * sin).atan2(1.0 - a * cos) / w;
        self.goal = (sr / f - late).clamp(3.1, self.mask as f64 - 8.0) as f32;
        if jump {
            self.delay = self.goal;
        }
        self.fraction();
    }
    /// Samples per swing, about.
    pub fn period(&self) -> f32 {
        self.goal
    }
    #[inline]
    fn fraction(&mut self) {
        self.whole = self.delay as usize;
        self.w = lagrange(self.delay - self.whole as f32);
    }
    /// Runs `n` samples: `f` gets what comes back from the far end and answers with what to add.
    #[inline]
    pub fn run(&mut self, n: usize, mut f: impl FnMut(usize, f32) -> f32) {
        // `run` always covers a stretch over which the pitch moves in a straight line.
        let step = (self.goal - self.delay) / n as f32;
        let moving = step != 0.0;
        for i in 0..n {
            if moving {
                self.delay += step;
                self.fraction();
            }
            let start = self.pos.wrapping_sub(self.whole + 2) & self.mask;
            let taps = &self.buf[start..start + 6];
            let mut y = 0.0;
            for (k, w) in self.w.iter().enumerate() {
                y += w * taps[5 - k];
            }
            self.lp = y + self.a * (self.lp - y);
            let v = self.g * self.lp;
            let v = v + f(i, v);
            self.pos = (self.pos + 1) & self.mask;
            self.buf[self.pos] = v;
            if self.pos < 5 {
                self.buf[self.mask + 1 + self.pos] = v;
            }
            self.out = v;
        }
        if moving {
            self.delay = self.goal;
        }
    }
}

pub const NAMES: [&str; 9] = ["Major", "Minor", "Dorian", "Harmonic minor", "Pentatonic", "Minor penta", "Hirajoshi", "Phrygian", "Fifths"];
const STEPS: [&[u8]; 9] = [
    &[0, 2, 4, 5, 7, 9, 11],
    &[0, 2, 3, 5, 7, 8, 10],
    &[0, 2, 3, 5, 7, 9, 10],
    &[0, 2, 3, 5, 7, 8, 11],
    &[0, 2, 4, 7, 9],
    &[0, 3, 5, 7, 10],
    &[0, 2, 3, 7, 8],
    &[0, 1, 3, 5, 7, 8, 10],
    &[0, 7],
];
/// Strings that only ring along.
pub const HALO: usize = 14;
/// Key of sympathetic string `i`, upwards from the root nearest above `low`.
pub fn halo_key(scale: usize, root: usize, low: i32, i: usize) -> f32 {
    let steps = STEPS[scale.min(8)];
    let first = low + (root as i32 - low).rem_euclid(12);
    let octave = i / steps.len();
    // Wide scales run out of the instrument, so they fold back two octaves up.
    let key = first + 12 * octave as i32 + steps[i % steps.len()] as i32;
    (if key > first + 48 { key - 24 } else { key }) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapped_taps_and_cached_tuning_match_scalar_delay_through_bends() {
        let mut fast = Loop::new();
        for sr in [48_000.0, 96_000.0] {
            fast.prepare(sr, 100.0);
            let mut scalar = fast.clone();
            for chunk in 0..600 {
                let hz = [118.0, 118.0, 260.3, 812.5, 3000.0, 160.0][chunk / 20 % 6];
                let jump = chunk % 31 == 0;
                fast.tune(sr, hz, 1.2, 0.65, jump);
                scalar.tuning = None;
                scalar.tune(sr, hz, 1.2, 0.65, jump);
                let n = [1, 7, 31, 32][chunk % 4];
                let step = (scalar.goal - scalar.delay) / n as f32;
                fast.run(n, |i, back| {
                    if step != 0.0 {
                        scalar.delay += step;
                        scalar.fraction();
                    }
                    let mut y = 0.0;
                    for (k, w) in scalar.w.iter().enumerate() {
                        let pos = (scalar.pos + scalar.mask + 4 - scalar.whole - k) & scalar.mask;
                        y += w * scalar.buf[pos];
                    }
                    scalar.lp = y + scalar.a * (scalar.lp - y);
                    let value = scalar.g * scalar.lp;
                    assert_eq!(back, value);
                    let x = if chunk % 17 == 0 && i == 0 { 0.6 } else { 0.0 };
                    scalar.pos = (scalar.pos + 1) & scalar.mask;
                    scalar.buf[scalar.pos] = value + x;
                    x
                });
                scalar.delay = scalar.goal;
            }
        }
    }
}
