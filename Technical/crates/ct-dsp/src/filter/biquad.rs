use crate::util::flush;
use realfft::num_complex::Complex;
use std::f64::consts::{LN_10, TAU};

/// Second-order coefficients normalised to `a0 = 1`.
///
/// Constructors without a prefix follow R. Bristow-Johnson's "Audio EQ Cookbook" (bilinear
/// transform, cramped near Nyquist). The `matched_*` constructors follow M. Vicanek, "Matched Second
/// Order Digital Filters" (2016) and track the analogue curve up to Nyquist.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiquadCoeffs {
    /// Feedforward coefficients.
    pub b: [f64; 3],
    /// Feedback coefficients a1, a2.
    pub a: [f64; 2],
}

struct Cookbook {
    cos: f64,
    alpha: f64,
}

fn cookbook(sr: f32, freq: f32, q: f32) -> Cookbook {
    let w = TAU * super::clamp_freq(freq, sr as f64) / sr as f64;
    Cookbook {
        cos: w.cos(),
        alpha: w.sin() / (2.0 * (q as f64).max(0.025)),
    }
}

fn norm(b0: f64, b1: f64, b2: f64, a0: f64, a1: f64, a2: f64) -> BiquadCoeffs {
    BiquadCoeffs {
        b: [b0 / a0, b1 / a0, b2 / a0],
        a: [a1 / a0, a2 / a0],
    }
}

/// Impulse-invariant poles and the φ-domain denominator used by all matched designs.
struct Matched {
    a: [f64; 2],
    big_a: [f64; 3],
    phi: [f64; 3],
}

fn matched(sr: f32, freq: f32, zeta: f64) -> Matched {
    let w = TAU * super::clamp_freq(freq, sr as f64) / sr as f64;
    let r = (-zeta * w).exp();
    let a1 = if zeta <= 1.0 {
        -2.0 * r * ((1.0 - zeta * zeta).sqrt() * w).cos()
    } else {
        // 2·r·cosh(x) written with separate exponentials, so extreme damping cannot overflow.
        let x = (zeta * zeta - 1.0).sqrt() * w;
        -((x - zeta * w).exp() + (-x - zeta * w).exp())
    };
    let a2 = r * r;
    let p1 = (w * 0.5).sin().powi(2);
    let p0 = 1.0 - p1;
    Matched {
        a: [a1, a2],
        big_a: [(1.0 + a1 + a2).powi(2), (1.0 - a1 + a2).powi(2), -4.0 * a2],
        phi: [p0, p1, 4.0 * p0 * p1],
    }
}

impl Matched {
    fn r1(&self) -> f64 {
        self.big_a.iter().zip(self.phi).map(|(a, p)| a * p).sum()
    }
    fn r2(&self) -> f64 {
        -self.big_a[0] + self.big_a[1] + 4.0 * (self.phi[0] - self.phi[1]) * self.big_a[2]
    }
}

impl BiquadCoeffs {
    /// Passes the signal unchanged.
    pub const IDENTITY: Self = Self {
        b: [1.0, 0.0, 0.0],
        a: [0.0, 0.0],
    };

    /// 12 dB/oct lowpass.
    pub fn lowpass(sr: f32, freq: f32, q: f32) -> Self {
        let c = cookbook(sr, freq, q);
        let b = 1.0 - c.cos;
        norm(
            b * 0.5,
            b,
            b * 0.5,
            1.0 + c.alpha,
            -2.0 * c.cos,
            1.0 - c.alpha,
        )
    }
    /// 12 dB/oct highpass.
    pub fn highpass(sr: f32, freq: f32, q: f32) -> Self {
        let c = cookbook(sr, freq, q);
        let b = 1.0 + c.cos;
        norm(
            b * 0.5,
            -b,
            b * 0.5,
            1.0 + c.alpha,
            -2.0 * c.cos,
            1.0 - c.alpha,
        )
    }
    /// Bandpass with unity peak gain.
    pub fn bandpass(sr: f32, freq: f32, q: f32) -> Self {
        let c = cookbook(sr, freq, q);
        norm(
            c.alpha,
            0.0,
            -c.alpha,
            1.0 + c.alpha,
            -2.0 * c.cos,
            1.0 - c.alpha,
        )
    }
    /// Notch.
    pub fn notch(sr: f32, freq: f32, q: f32) -> Self {
        let c = cookbook(sr, freq, q);
        norm(
            1.0,
            -2.0 * c.cos,
            1.0,
            1.0 + c.alpha,
            -2.0 * c.cos,
            1.0 - c.alpha,
        )
    }
    /// Second-order allpass.
    pub fn allpass(sr: f32, freq: f32, q: f32) -> Self {
        let c = cookbook(sr, freq, q);
        norm(
            1.0 - c.alpha,
            -2.0 * c.cos,
            1.0 + c.alpha,
            1.0 + c.alpha,
            -2.0 * c.cos,
            1.0 - c.alpha,
        )
    }
    /// Bell.
    pub fn peak(sr: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        let c = cookbook(sr, freq, q);
        let a = (gain_db as f64 / 40.0 * LN_10).exp();
        norm(
            1.0 + c.alpha * a,
            -2.0 * c.cos,
            1.0 - c.alpha * a,
            1.0 + c.alpha / a,
            -2.0 * c.cos,
            1.0 - c.alpha / a,
        )
    }
    /// Low shelf.
    pub fn low_shelf(sr: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        let c = cookbook(sr, freq, q);
        let a = (gain_db as f64 / 40.0 * LN_10).exp();
        let (p, m, t) = (a + 1.0, a - 1.0, 2.0 * a.sqrt() * c.alpha);
        norm(
            a * (p - m * c.cos + t),
            2.0 * a * (m - p * c.cos),
            a * (p - m * c.cos - t),
            p + m * c.cos + t,
            -2.0 * (m + p * c.cos),
            p + m * c.cos - t,
        )
    }
    /// High shelf.
    pub fn high_shelf(sr: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        let c = cookbook(sr, freq, q);
        let a = (gain_db as f64 / 40.0 * LN_10).exp();
        let (p, m, t) = (a + 1.0, a - 1.0, 2.0 * a.sqrt() * c.alpha);
        norm(
            a * (p + m * c.cos + t),
            -2.0 * a * (m + p * c.cos),
            a * (p + m * c.cos - t),
            p - m * c.cos + t,
            2.0 * (m - p * c.cos),
            p - m * c.cos - t,
        )
    }
    /// Lowpass matched to the analogue prototype.
    pub fn matched_lowpass(sr: f32, freq: f32, q: f32) -> Self {
        let q = (q as f64).max(0.025);
        let m = matched(sr, freq, 0.5 / q);
        let b0 = m.big_a[0].sqrt();
        let b1 = ((m.r1() * q * q - m.big_a[0] * m.phi[0]) / m.phi[1])
            .max(0.0)
            .sqrt();
        let c0 = 0.5 * (b0 + b1);
        Self {
            b: [c0, b0 - c0, 0.0],
            a: m.a,
        }
    }
    /// Highpass matched to the analogue prototype.
    pub fn matched_highpass(sr: f32, freq: f32, q: f32) -> Self {
        let q = (q as f64).max(0.025);
        let m = matched(sr, freq, 0.5 / q);
        let b0 = q * m.r1().sqrt() / (4.0 * m.phi[1]);
        Self {
            b: [b0, -2.0 * b0, b0],
            a: m.a,
        }
    }
    /// Bandpass (unity peak) matched to the analogue prototype.
    pub fn matched_bandpass(sr: f32, freq: f32, q: f32) -> Self {
        let m = matched(sr, freq, 0.5 / (q as f64).max(0.025));
        let (r1, r2) = (m.r1(), m.r2());
        let b2 = (r1 - r2 * m.phi[1]) / (4.0 * m.phi[1] * m.phi[1]);
        let b1 = r2 + 4.0 * (m.phi[1] - m.phi[0]) * b2;
        let c1 = -0.5 * b1.max(0.0).sqrt();
        let c0 = 0.5 * ((b2 + c1 * c1).max(0.0).sqrt() - c1);
        Self {
            b: [c0, c1, -c0 - c1],
            a: m.a,
        }
    }
    /// Bell matched to the analogue prototype: no cramping near Nyquist. Boost and cut are mirror
    /// images, as in [`peak`](Self::peak).
    pub fn matched_peak(sr: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 1e-4 {
            return Self::IDENTITY;
        }
        if gain_db < 0.0 {
            // A cut is the exact inverse of the boost, whose zeros are inside the unit circle.
            let c = Self::matched_peak(sr, freq, q, -gain_db);
            let k = 1.0 / c.b[0];
            return Self {
                b: [k, c.a[0] * k, c.a[1] * k],
                a: [c.b[1] * k, c.b[2] * k],
            };
        }
        let g = (gain_db as f64 / 20.0 * LN_10).exp();
        let m = matched(sr, freq, 0.5 / ((q as f64).max(0.025) * g.sqrt()));
        let (r1, r2) = (m.r1() * g * g, m.r2() * g * g);
        let b0 = m.big_a[0];
        let b2 = (r1 - r2 * m.phi[1] - b0) / (4.0 * m.phi[1] * m.phi[1]);
        let b1 = (r2 + b0 + 4.0 * (m.phi[1] - m.phi[0]) * b2).max(0.0);
        let w = 0.5 * (b0.sqrt() + b1.sqrt());
        let c0 = 0.5 * (w + (w * w + b2).max(0.0).sqrt());
        Self {
            b: [c0, 0.5 * (b0.sqrt() - b1.sqrt()), -b2 / (4.0 * c0)],
            a: m.a,
        }
    }
    /// Complex response at `freq`.
    pub fn response_at(&self, freq: f32, sr: f32) -> Complex<f64> {
        let z = Complex::from_polar(1.0, -TAU * freq as f64 / sr as f64);
        (self.b[0] + z * self.b[1] + z * z * self.b[2]) / (1.0 + z * self.a[0] + z * z * self.a[1])
    }
    /// Linear gain at `freq`.
    pub fn magnitude_at(&self, freq: f32, sr: f32) -> f32 {
        self.response_at(freq, sr).norm() as f32
    }
}

/// Biquad section in transposed direct form II with `f64` state.
///
/// Best for static or slowly changing EQ. For audio-rate modulation use [`super::Svf`].
#[derive(Clone, Debug)]
pub struct Biquad {
    c: BiquadCoeffs,
    s1: f64,
    s2: f64,
    sr: f32,
}

impl Biquad {
    /// Creates a pass-through section.
    pub fn new() -> Self {
        Self {
            c: BiquadCoeffs::IDENTITY,
            s1: 0.0,
            s2: 0.0,
            sr: 48000.0,
        }
    }
    /// Sets the sample rate (used by [`magnitude_at`](Self::magnitude_at)) and clears state.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.s1 = 0.0;
        self.s2 = 0.0;
    }
    /// Installs coefficients without clearing state.
    #[inline]
    pub fn set(&mut self, coeffs: BiquadCoeffs) {
        self.c = coeffs;
    }
    /// Current coefficients.
    pub fn coeffs(&self) -> BiquadCoeffs {
        self.c
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        self.tick64(x as f64) as f32
    }
    /// Processes one `f64` sample.
    #[inline]
    pub fn tick64(&mut self, x: f64) -> f64 {
        let y = self.c.b[0] * x + self.s1;
        self.s1 = flush(self.c.b[1] * x - self.c.a[0] * y + self.s2);
        self.s2 = flush(self.c.b[2] * x - self.c.a[1] * y);
        y
    }
    /// Linear gain at `freq`.
    pub fn magnitude_at(&self, freq: f32) -> f32 {
        self.c.magnitude_at(freq, self.sr)
    }
}
