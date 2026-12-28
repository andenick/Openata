//! The string over the object: a loop that says what returns from the far end before it is asked,
//! so that a bow can feel the string and a whole stretch of samples can be read at once.
//!
//! A Karplus-Strong loop with the loss filter and tuning of ct-dsp's `KarplusString` (D. Jaffe and
//! J. O. Smith, CMJ 1983). The fraction of a sample is read with a sixth-order Lagrange polynomial.

use std::f64::consts::TAU;

#[derive(Clone)]
pub struct Wire {
    buf: Vec<f32>,
    mask: usize,
    pos: usize,
    delay: f32,
    goal: f32,
    g: f32,
    a: f32,
    lp: f32,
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

impl Wire {
    pub fn new() -> Self {
        Self { buf: vec![0.0; 64], mask: 63, pos: 0, delay: 20.0, goal: 20.0, g: 0.0, a: 0.0, lp: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32, lowest_hz: f32) {
        let n = ((sr / lowest_hz) as usize + 16).next_power_of_two();
        self.buf = vec![0.0; n];
        self.mask = n - 1;
        self.clear();
    }
    pub fn clear(&mut self) {
        self.buf.fill(0.0);
        (self.lp, self.pos) = (0.0, 0);
    }
    /// `t60` in seconds for the fundamental, `bright` 0..1. A string that rings glides to its new
    /// pitch over the next stretch; `jump` is for one that does not.
    pub fn tune(&mut self, sr: f32, hz: f32, t60: f32, bright: f32, jump: bool) {
        let (sr, f) = (sr as f64, (hz as f64).clamp(sr as f64 / (self.mask as f64 - 12.0), 0.2 * sr as f64));
        let w = TAU * f / sr;
        let (sin, cos) = w.sin_cos();
        // Loop gain needed at the fundamental, and the darkest filter that still allows it.
        let rho = (-6.907_755 / (f * t60.max(0.01) as f64)).exp();
        let (p, q) = (1.0 - rho * rho, 1.0 - rho * rho * cos);
        let most = p / (q + (q * q - p * p).max(0.0).sqrt());
        let a = (0.75 * (1.0 - bright.clamp(0.0, 1.0) as f64).powi(2)).min(most * 0.999);
        let size = (1.0 - a) / (1.0 - 2.0 * a * cos + a * a).sqrt();
        self.a = a as f32;
        self.g = (rho / size).min(0.999_999) as f32;
        let late = (a * sin).atan2(1.0 - a * cos) / w;
        self.goal = (sr / f - late).clamp(3.1, self.mask as f64 - 8.0) as f32;
        if jump {
            self.delay = self.goal;
        }
    }
    /// How far the delay moves per sample to be in tune after `n`.
    pub fn glide(&self, n: usize) -> f32 {
        (self.goal - self.delay) / n as f32
    }
    /// To be called once those `n` samples are done, against rounding.
    pub fn arrive(&mut self) {
        self.delay = self.goal;
    }
    /// The most samples [`back`](Self::back) can tell in advance.
    pub fn ahead(&self) -> usize {
        (self.delay.min(self.goal) as usize - 2).max(1)
    }
    /// What returns from the far end during the next samples. Each must be answered by one
    /// [`push`](Self::push).
    pub fn back(&mut self, out: &mut [f32], glide: f32) {
        let mut whole = self.delay as usize;
        let mut w = lagrange(self.delay - whole as f32);
        for (i, out) in out.iter_mut().enumerate() {
            if glide != 0.0 {
                self.delay += glide;
                whole = self.delay as usize;
                w = lagrange(self.delay - whole as f32);
            }
            // k = 0 is the newest of the six, two samples nearer than the whole delay.
            let newest = self.pos.wrapping_add(i + 3).wrapping_sub(whole);
            *out = w.iter().enumerate().map(|(k, w)| w * self.buf[newest.wrapping_sub(k) & self.mask]).sum();
        }
        for out in out {
            self.lp = *out + self.a * (self.lp - *out);
            *out = self.g * self.lp;
        }
    }
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.pos = (self.pos + 1) & self.mask;
        self.buf[self.pos] = x;
    }
}

/// Two waves on their way to the near end and back: what was done to the string, and the string.
#[derive(Clone)]
pub struct Echo {
    buf: Vec<[f32; 2]>,
    pos: usize,
}
impl Echo {
    pub fn new() -> Self {
        Self { buf: vec![[0.0; 2]; 2], pos: 0 }
    }
    pub fn prepare(&mut self, longest: f32) {
        self.buf = vec![[0.0; 2]; (longest as usize + 4).next_power_of_two()];
    }
    pub fn clear(&mut self) {
        self.buf.fill([0.0; 2]);
    }
    /// What went in `delay` (at least 1) samples before the next push.
    #[inline]
    pub fn read(&self, delay: f32) -> [f32; 2] {
        let whole = delay as usize;
        let (t, mask) = (delay - whole as f32, self.buf.len() - 1);
        let near = self.pos.wrapping_add(1).wrapping_sub(whole);
        let (a, b) = (self.buf[near & mask], self.buf[near.wrapping_sub(1) & mask]);
        [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
    }
    #[inline]
    pub fn push(&mut self, done: f32, wave: f32) {
        self.pos = (self.pos + 1) & (self.buf.len() - 1);
        self.buf[self.pos] = [done, wave];
    }
}
