//! A four-stage diode ladder low-pass, solved without delay in the loop.
//!
//! Derived from the circuit: a transistor pair feeds a chain of four capacitors joined by diode
//! pairs, the first capacitor half the size of the others. With v = capacitor voltages,
//!   v1' = 2w (tanh(x - fb) - tanh(v1 - v2)),  v2' = w (tanh(v1 - v2) - tanh(v2 - v3)),
//!   v3' = w (tanh(v2 - v3) - tanh(v3 - v4)),  v4' = w (tanh(v3 - v4) - tanh(v4)),
//! and fb = k * highpass(v4). For small signals that is 1 / (s^4/2 + 4 s^3 + 10 s^2 + 8 s + 1),
//! which rings at s = j sqrt(2) and starts to sing at k = 17.

/// Feedback at which the plain ladder would oscillate.
pub const SING: f32 = 17.0;

#[derive(Clone, Copy, Default)]
pub struct Diode {
    s: [f64; 4],
    low: f64,
    /// Conductances found last time: tanh(v) / v of each stage.
    t: [f64; 5],
}

/// tanh(x) / x, a Pade form good to 1e-4.
#[inline]
fn slope(x: f64) -> f64 {
    let q = x * x;
    if q > 24.0 {
        return 1.0 / q.sqrt();
    }
    (135_135.0 + q * (17_325.0 + q * (378.0 + q))) / (135_135.0 + q * (62_370.0 + q * (3_150.0 + q * 28.0)))
}

impl Diode {
    pub fn reset(&mut self) {
        *self = Self { t: [1.0; 5], ..Self::default() };
    }
    /// Coefficient for a resonance at `hz`. Use it for the feedback high-pass too, times sqrt(2).
    pub fn coef(hz: f32, sr: f32) -> f64 {
        (std::f64::consts::PI * (hz / sr).clamp(1e-5, 0.48) as f64).tan() * std::f64::consts::FRAC_1_SQRT_2
    }
    /// One sample. `g` from [`Self::coef`], `k` is the feedback, `gh` the high-pass coefficient.
    #[inline]
    pub fn tick(&mut self, x: f64, g: f64, k: f64, gh: f64) -> f64 {
        let s = self.s;
        let h = 1.0 / (1.0 + gh);
        let kk = k * h;
        let mut v = [0.0; 4];
        // Two passes: the first with the previous conductances, the second with corrected ones.
        for _ in 0..2 {
            let [t0, t1, t2, t3, t4] = self.t.map(|t| t * g);
            let d1 = 1.0 / (1.0 + 2.0 * t1);
            let (a1, b1, c1) = (d1 * (s[0] + 2.0 * t0 * (x + kk * self.low)), d1 * 2.0 * t1, -d1 * 2.0 * t0 * kk);
            let d2 = 1.0 / (1.0 + t1 + t2 - t1 * b1);
            let (a2, b2, c2) = (d2 * (s[1] + t1 * a1), d2 * t2, d2 * t1 * c1);
            let d3 = 1.0 / (1.0 + t2 + t3 - t2 * b2);
            let (a3, b3) = (d3 * (s[2] + t2 * a2), d3 * (t3 + t2 * c2));
            v[3] = (s[3] + t3 * a3) / (1.0 + t3 + t4 - t3 * b3);
            v[2] = a3 + b3 * v[3];
            v[1] = a2 + b2 * v[2] + c2 * v[3];
            v[0] = a1 + b1 * v[1] + c1 * v[3];
            let fb = kk * (v[3] - self.low);
            self.t = [slope(x - fb), slope(v[0] - v[1]), slope(v[1] - v[2]), slope(v[2] - v[3]), slope(v[3])];
        }
        for (s, v) in self.s.iter_mut().zip(v) {
            *s = 2.0 * v - *s;
            if s.abs() < 1e-20 {
                *s = 0.0;
            }
        }
        let low = (self.low + gh * v[3]) * h;
        self.low = 2.0 * low - self.low;
        v[3]
    }
}

/// Small-signal gain at `hz` for a ladder tuned to `cut` with feedback `k` through a high-pass at `hp`.
pub fn gain_at(hz: f32, cut: f32, k: f32, hp: f32) -> f32 {
    let w = std::f32::consts::SQRT_2 * hz / cut;
    let (w2, r) = (w * w, hz / hp);
    let (re, im) = (0.5 * w2 * w2 - 10.0 * w2 + 1.0, 8.0 * w - 4.0 * w2 * w);
    let m = k * r / (1.0 + r * r);
    ((re + m * r).powi(2) + (im + m).powi(2)).sqrt().recip()
}
