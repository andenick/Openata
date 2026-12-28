//! Nonlinear shaping: memoryless curves, antiderivative anti-aliasing, tape hysteresis, bit
//! crushing and oversampling.
//!
//! Pick by need: [`Adaa1`] is cheap, adds half a sample of delay and dulls the top octave slightly;
//! [`Oversampler`] works with any code; both together are best.

mod down;
mod hysteresis;
mod oversample;

pub use down::Down;
pub use hysteresis::Hysteresis;
pub(crate) use oversample::halfband_allpass;
pub use oversample::{OversamplePhase, Oversampler};

use crate::util::{Rng, flush};

/// A memoryless curve with a known antiderivative, for [`Adaa1`]. Implement it for your own curves.
pub trait Shaper {
    /// The curve.
    fn f(&self, x: f64) -> f64;
    /// Its first antiderivative (any constant offset).
    fn ad(&self, x: f64) -> f64;
    /// Between inputs closer than this, [`Adaa1`] takes the curve at the midpoint instead of the
    /// costly antiderivative. For a smooth curve 0.01 is right (error -110 dBFS); a curve with
    /// corners needs the default.
    #[inline]
    fn near(&self) -> f64 {
        1e-4
    }
}

/// `tanh(x)`: symmetric soft clipping, odd harmonics.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tanh;

/// `ln(cosh(x))` without overflow.
#[inline]
fn ln_cosh(x: f64) -> f64 {
    let a = x.abs();
    a + (-2.0 * a).exp().ln_1p() - std::f64::consts::LN_2
}

impl Shaper for Tanh {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        x.tanh()
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        ln_cosh(x)
    }
    #[inline]
    fn near(&self) -> f64 {
        0.01
    }
}

/// `x / sqrt(1 + x²)`: like tanh with a softer knee, and cheaper.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Algebraic;

impl Shaper for Algebraic {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        x / (1.0 + x * x).sqrt()
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        (1.0 + x * x).sqrt()
    }
    #[inline]
    fn near(&self) -> f64 {
        0.01
    }
}

/// Clamp to ±1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HardClip;

impl Shaper for HardClip {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        x.clamp(-1.0, 1.0)
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        if x.abs() <= 1.0 {
            0.5 * x * x
        } else {
            x.abs() - 0.5
        }
    }
}

/// Biased tanh, a single-ended tube stage: even and odd harmonics.
///
/// `bias` 0..1.5 sets the asymmetry. Small-signal gain is 1 and silence stays at zero, but loud
/// signals produce DC, so follow it with a [`crate::util::DcBlock`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tube {
    bias: f64,
    offset: f64,
    gain: f64,
}

impl Tube {
    /// Creates a stage with the given bias.
    pub fn new(bias: f32) -> Self {
        let bias = bias.clamp(-1.5, 1.5) as f64;
        let offset = bias.tanh();
        Self {
            bias,
            offset,
            gain: 1.0 / (1.0 - offset * offset),
        }
    }
}

impl Shaper for Tube {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        ((x + self.bias).tanh() - self.offset) * self.gain
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        (ln_cosh(x + self.bias) - x * self.offset) * self.gain
    }
    #[inline]
    fn near(&self) -> f64 {
        0.01
    }
}

/// `sin(πx/2)`: smooth wavefolder. Peaks at ±1 for x = ±1 and folds back beyond.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SineFold;

impl Shaper for SineFold {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        (x * std::f64::consts::FRAC_PI_2).sin()
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        -(x * std::f64::consts::FRAC_PI_2).cos() * std::f64::consts::FRAC_2_PI
    }
    #[inline]
    fn near(&self) -> f64 {
        0.01
    }
}

/// Reflecting wavefolder: linear inside ±1, mirrored beyond. Brighter than [`SineFold`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TriangleFold;

impl Shaper for TriangleFold {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        let t = (x + 1.0).rem_euclid(4.0);
        if t < 2.0 { t - 1.0 } else { 3.0 - t }
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        let t = (x + 1.0).rem_euclid(4.0);
        if t < 2.0 {
            t * (0.5 * t - 1.0)
        } else {
            (t - 2.0) * (2.0 - 0.5 * t)
        }
    }
}

/// First-order antiderivative anti-aliasing around a [`Shaper`].
///
/// Reference: J. Parker, V. Zavalishin, E. Le Bivic, "Reducing the Aliasing of Nonlinear
/// Waveshaping Using Continuous-Time Convolution" (DAFx, 2016). Delays by half a sample and acts as a
/// two-point average on quiet signals (-3 dB at sr/4), so prefer it inside an [`Oversampler`] or
/// where the treble loss is welcome.
#[derive(Clone, Debug)]
pub struct Adaa1<S: Shaper> {
    shape: S,
    x1: f64,
    /// Antiderivative at `x1`, if it was needed.
    ad1: Option<f64>,
}

impl<S: Shaper> Adaa1<S> {
    /// Wraps a curve. No sample rate is needed.
    pub fn new(shape: S) -> Self {
        Self {
            shape,
            x1: 0.0,
            ad1: None,
        }
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.ad1 = None;
    }
    /// Replaces the curve; safe while running.
    pub fn set_shape(&mut self, shape: S) {
        self.ad1 = None;
        self.shape = shape;
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let x = flush(x as f64).clamp(-1e6, 1e6);
        let d = x - self.x1;
        let y = if d.abs() < self.shape.near() {
            self.ad1 = None;
            self.shape.f(0.5 * (x + self.x1))
        } else {
            let last = self.ad1.unwrap_or_else(|| self.shape.ad(self.x1));
            let ad = self.shape.ad(x);
            self.ad1 = Some(ad);
            (ad - last) / d
        };
        self.x1 = x;
        y as f32
    }
}

/// Applies a [`Shaper`] directly, without anti-aliasing. Meant for use inside an [`Oversampler`].
#[inline]
pub fn shape<S: Shaper>(s: &S, x: f32) -> f32 {
    s.f(x as f64) as f32
}

/// Sample-rate and bit-depth reducer. Aliasing is the point, so nothing is filtered.
#[derive(Clone, Debug)]
pub struct Bitcrush {
    sr: f32,
    steps: f32,
    inc: f32,
    phase: f32,
    held: f32,
    dither: bool,
    rng: Rng,
}

impl Bitcrush {
    /// Creates a transparent crusher.
    pub fn new() -> Self {
        Self {
            sr: 48000.0,
            steps: 8_388_608.0,
            inc: 1.0,
            phase: 1.0,
            held: 0.0,
            dither: false,
            rng: Rng::new(1),
        }
    }
    /// Sets the sample rate. Call [`set`](Self::set) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        self.reset();
    }
    /// Clears the held sample.
    pub fn reset(&mut self) {
        self.phase = 1.0;
        self.held = 0.0;
    }
    /// `bits` 1..24 (fractions allowed), `rate_hz` the reduced sample rate, `dither` adds
    /// triangular dither before quantising.
    pub fn set(&mut self, bits: f32, rate_hz: f32, dither: bool) {
        self.steps = (bits.clamp(1.0, 24.0) - 1.0).exp2();
        self.inc = (rate_hz / self.sr).clamp(1e-5, 1.0);
        self.dither = dither;
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            let d = if self.dither {
                self.rng.uniform() - self.rng.uniform()
            } else {
                0.0
            };
            self.held = (x * self.steps + d).round() / self.steps;
        }
        self.phase += self.inc;
        self.held
    }
}
