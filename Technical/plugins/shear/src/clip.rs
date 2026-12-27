//! The clip curve, kept as "what is taken away" so that a signal under the knee passes untouched.

use ct_dsp::delay::DelayLine;
use ct_dsp::shape::{OversamplePhase, Oversampler};

/// Quadratic-knee clip at 1, minus its input. Straight up to `1 - k`, flat from `1 + k`.
#[derive(Clone, Copy)]
pub struct Curve {
    k: f64,
}
impl Curve {
    /// `knee_db` is how far under the ceiling the bend begins.
    pub fn new(knee_db: f32) -> Self {
        Self { k: (1.0 - 10f64.powf(-knee_db as f64 / 20.0)).max(1e-3) }
    }
    #[inline]
    fn over(&self, x: f64) -> f64 {
        x.abs() - (1.0 - self.k)
    }
    /// The curve, then its first and second antiderivative.
    #[inline]
    pub fn f(&self, x: f64) -> f64 {
        let (o, k) = (self.over(x), self.k);
        if o <= 0.0 {
            0.0
        } else if o < 2.0 * k {
            -o * o / (4.0 * k) * x.signum()
        } else {
            (k - o) * x.signum()
        }
    }
    #[inline]
    fn f1(&self, x: f64) -> f64 {
        let (o, k) = (self.over(x), self.k);
        if o <= 0.0 {
            0.0
        } else if o < 2.0 * k {
            -o * o * o / (12.0 * k)
        } else {
            -2.0 / 3.0 * k * k + o * (k - 0.5 * o)
        }
    }
    #[inline]
    fn f2(&self, x: f64) -> f64 {
        let (o, k) = (self.over(x), self.k);
        x.signum()
            * if o <= 0.0 {
                0.0
            } else if o < 2.0 * k {
                -o * o * o * o / (48.0 * k)
            } else {
                k * k * k / 3.0 + o * (-2.0 / 3.0 * k * k + o * (0.5 * k - o / 6.0))
            }
    }
}

/// Second-order antiderivative antialiasing (S. Bilbao, F. Esqueda, J. Parker, V. Välimäki,
/// "Antiderivative Antialiasing for Memoryless Nonlinearities", IEEE SPL 24(7), 2017).
/// Delays by exactly one sample.
#[derive(Clone, Copy, Default)]
struct Adaa2 {
    x1: f64,
    x2: f64,
}
const NEAR: f64 = 1e-4;
impl Adaa2 {
    #[inline]
    fn tick(&mut self, x: f64, c: &Curve) -> f64 {
        let (x0, x1, x2) = (x, self.x1, self.x2);
        (self.x1, self.x2) = (x0, x1);
        if c.over(x0).max(c.over(x1)).max(c.over(x2)) <= 0.0 {
            return 0.0;
        }
        let d = |a: f64, b: f64| if (a - b).abs() < NEAR { c.f1(0.5 * (a + b)) } else { (c.f2(a) - c.f2(b)) / (a - b) };
        if (x0 - x2).abs() >= NEAR {
            return 2.0 / (x0 - x2) * (d(x0, x1) - d(x1, x2));
        }
        let m = 0.5 * (x0 + x2);
        let e = m - x1;
        if e.abs() < NEAR { c.f(0.5 * (m + x1)) } else { 2.0 / e * (c.f1(m) + (c.f2(x1) - c.f2(m)) / e) }
    }
}

/// One channel at one quality: returns the difference signal, `latency()` samples late.
pub struct Clipper {
    os: Oversampler,
    shape: Adaa2,
    /// Fills the shaper's one-sample delay up to a whole sample at the host rate.
    pad: [f32; 8],
    pos: usize,
    /// Further whole samples, to give two qualities the same latency.
    wait: DelayLine,
    extra: usize,
}
impl Clipper {
    pub fn new() -> Self {
        Self { os: Oversampler::new(), shape: Adaa2::default(), pad: [0.0; 8], pos: 0, wait: DelayLine::with_capacity(32), extra: 0 }
    }
    pub fn prepare(&mut self, sr: f32, factor: usize, phase: OversamplePhase) {
        self.os.prepare(sr, factor, phase);
        self.extra = 0;
        self.reset();
    }
    /// Pads up to `latency` samples in total.
    pub fn pad_to(&mut self, latency: usize) {
        self.extra = latency.saturating_sub(self.latency()).min(31);
    }
    pub fn reset(&mut self) {
        self.os.reset();
        self.wait.reset();
        self.shape = Adaa2::default();
        self.pad = [0.0; 8];
        self.pos = 0;
    }
    pub fn latency(&self) -> usize {
        self.os.latency() + 1 + self.extra
    }
    #[inline]
    pub fn tick(&mut self, x: f32, c: &Curve) -> f32 {
        let n = self.os.factor() - 1;
        let (shape, pad, pos) = (&mut self.shape, &mut self.pad, &mut self.pos);
        let y = self.os.tick(x, |v| {
            let y = shape.tick((v as f64).clamp(-1e4, 1e4), c) as f32;
            let out = std::mem::replace(&mut pad[*pos], y);
            *pos = if *pos + 1 >= n { 0 } else { *pos + 1 };
            out
        });
        self.wait.push(y);
        self.wait.read(self.extra)
    }
}
