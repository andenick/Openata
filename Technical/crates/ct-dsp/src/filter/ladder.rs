use super::{warp, warp_probe};
use crate::util::flush;
use realfft::num_complex::Complex;

/// `tanh(x) / x`, the effective transconductance of a differential pair.
#[inline]
fn tanh_gain(x: f64) -> f64 {
    let x2 = (x * x).min(24.7);
    let n = 135135.0 + x2 * (17325.0 + x2 * (378.0 + x2));
    let d = 135135.0 + x2 * (62370.0 + x2 * (3150.0 + x2 * 28.0));
    let g = n / d;
    if x * x > 24.7 { 1.0 / x.abs() } else { g }
}

/// Output taps of [`Ladder`], mixed from its stages (Oberheim Xpander style).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LadderMode {
    /// 24 dB/oct lowpass, the classic output.
    Lp24,
    /// 18 dB/oct lowpass.
    Lp18,
    /// 12 dB/oct lowpass.
    Lp12,
    /// 6 dB/oct lowpass.
    Lp6,
    /// 6+6 dB/oct bandpass.
    Bp12,
    /// 12+12 dB/oct bandpass.
    Bp24,
    /// 12 dB/oct highpass.
    Hp12,
    /// 24 dB/oct highpass.
    Hp24,
}

impl LadderMode {
    fn mix(self) -> [f64; 5] {
        match self {
            Self::Lp24 => [0.0, 0.0, 0.0, 0.0, 1.0],
            Self::Lp18 => [0.0, 0.0, 0.0, 1.0, 0.0],
            Self::Lp12 => [0.0, 0.0, 1.0, 0.0, 0.0],
            Self::Lp6 => [0.0, 1.0, 0.0, 0.0, 0.0],
            Self::Bp12 => [0.0, 2.0, -2.0, 0.0, 0.0],
            Self::Bp24 => [0.0, 0.0, 4.0, -8.0, 4.0],
            Self::Hp12 => [1.0, -2.0, 1.0, 0.0, 0.0],
            Self::Hp24 => [1.0, -4.0, 6.0, -4.0, 1.0],
        }
    }
}

/// Nonlinear four-pole transistor ladder with zero-delay feedback.
///
/// Each stage is `dy_i/dt = ωc (tanh y_{i-1} - tanh y_i)` with global feedback, integrated by the
/// trapezoidal rule. The implicit equations are solved by writing each tanh as a signal-dependent
/// gain and repeating the exact linear solution until it settles, three times at most. References: S. D'Angelo and
/// V. Välimäki, "Generalized Moog Ladder Filter" (IEEE TASLP, 2014); V. Zavalishin, "The Art of VA
/// Filter Design", ch. 6.
///
/// Oversample it (2x is plenty) when driving hard.
#[derive(Clone, Debug)]
pub struct Ladder {
    sr: f64,
    g: f64,
    k: f64,
    comp: f64,
    drive: f64,
    mix: [f64; 5],
    s: [f64; 4],
    y: [f64; 4],
}

impl Ladder {
    /// Creates a 1 kHz lowpass at 48 kHz without resonance.
    pub fn new() -> Self {
        let mut l = Self {
            sr: 48000.0,
            g: 0.0,
            k: 0.0,
            comp: 0.5,
            drive: 0.5,
            mix: LadderMode::Lp24.mix(),
            s: [0.0; 4],
            y: [0.0; 4],
        };
        l.set(1000.0, 0.0);
        l
    }
    /// Sets the sample rate and clears state. Call [`set`](Self::set) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate as f64;
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.s = [0.0; 4];
        self.y = [0.0; 4];
    }
    /// Chooses the output tap.
    pub fn set_mode(&mut self, mode: LadderMode) {
        self.mix = mode.mix();
    }
    /// Cutoff and resonance 0..1.2. Self-oscillation starts at 1.0 and is tuned to the cutoff, but
    /// needs some input to start. May change every sample.
    #[inline]
    pub fn set(&mut self, freq: f32, resonance: f32) {
        self.g = warp(freq, self.sr);
        self.k = 4.0 * resonance.clamp(0.0, 1.2) as f64;
        let over = resonance.min(1.2) as f64 - 1.0;
        if over > 0.0 {
            // Saturation flattens self-oscillation. This curve, fitted to the model itself, puts the
            // pitch back within a few cents.
            self.g *= (424.0 / 1200.0 * over / (1.0 + 1.93 * over)).exp2();
        }
    }
    /// Input drive in dB. At 0 dB a full-scale sine loses about 3 dB to saturation; the output is
    /// scaled back so the small-signal gain does not change.
    pub fn set_drive_db(&mut self, db: f32) {
        self.drive = 0.5 * (db.clamp(-60.0, 60.0) as f64 / 20.0 * std::f64::consts::LN_10).exp();
    }
    /// How much of the bass lost to resonance is restored, 0 (as the original) to 1 (all of it).
    /// Default 0.5.
    pub fn set_bass_compensation(&mut self, amount: f32) {
        self.comp = amount.clamp(0.0, 1.0) as f64;
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let x = flush(x as f64).clamp(-1e6, 1e6) * self.drive * (1.0 + self.k * self.comp);
        let (g, k) = (self.g, self.k);
        let s = self.s;
        let mut y = self.y;
        let mut u = x - k * y[3];
        let mut t0 = 1.0;
        for _ in 0..3 {
            // y_i = b_i + a_i·u: accumulate the affine map from u to y4, then close the loop.
            t0 = tanh_gain(u);
            let gains = y.map(tanh_gain);
            let last = u;
            let mut t = t0;
            let (mut a, mut b) = ([0.0; 4], [0.0; 4]);
            let (mut pa, mut pb) = (1.0, 0.0);
            for i in 0..4 {
                let ti = gains[i];
                let d = 1.0 / (1.0 + g * ti);
                a[i] = g * t * pa * d;
                b[i] = (s[i] + g * t * pb) * d;
                pa = a[i];
                pb = b[i];
                t = ti;
            }
            u = (x - k * b[3]) / (1.0 + k * a[3]);
            for i in 0..4 {
                y[i] = a[i] * u + b[i];
            }
            if (u - last).abs() < 1e-6 {
                break;
            }
        }
        for i in 0..4 {
            self.s[i] = flush(2.0 * y[i] - s[i]);
        }
        self.y = y;
        let m = &self.mix;
        ((m[0] * t0 * u + m[1] * y[0] + m[2] * y[1] + m[3] * y[2] + m[4] * y[3]) / self.drive)
            as f32
    }
    /// Small-signal linear gain at `freq` in the current mode.
    pub fn magnitude_at(&self, freq: f32) -> f32 {
        let s = Complex::new(0.0, warp_probe(freq, self.sr) / self.g);
        let p = 1.0 / (s + 1.0);
        let p4 = p * p * p * p;
        let u = (1.0 + self.k * self.comp) / (p4 * self.k + 1.0);
        let m = &self.mix;
        let tap = p * m[1] + p * p * m[2] + p * p * p * m[3] + p4 * m[4] + m[0];
        (u * tap).norm() as f32
    }
}

/// Output of [`DiodeSvf`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiodeSvfMode {
    /// 12 dB/oct lowpass.
    Lowpass,
    /// 6 dB/oct bandpass.
    Bandpass,
    /// 12 dB/oct highpass.
    Highpass,
}

/// Two-pole filter whose resonance path is clipped by diodes, in the spirit of the Korg MS-20.
///
/// Quiet signals ring freely; loud ones clip the feedback, so resonance collapses and screams. It
/// is an original state-variable model of that behaviour (zero-delay, trapezoidal), not a circuit
/// simulation. Background: T. Stinchcombe, "A Study of the Korg MS10 & MS20 Filters" (2006).
#[derive(Clone, Debug)]
pub struct DiodeSvf {
    sr: f64,
    g: f64,
    k: f64,
    drive: f64,
    mode: DiodeSvfMode,
    s1: f64,
    s2: f64,
    bp: f64,
}

impl DiodeSvf {
    /// Creates a 1 kHz lowpass at 48 kHz without resonance.
    pub fn new() -> Self {
        let mut f = Self {
            sr: 48000.0,
            g: 0.0,
            k: 0.0,
            drive: 1.0,
            mode: DiodeSvfMode::Lowpass,
            s1: 0.0,
            s2: 0.0,
            bp: 0.0,
        };
        f.set(1000.0, 0.0);
        f
    }
    /// Sets the sample rate and clears state. Call [`set`](Self::set) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate as f64;
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.s1 = 0.0;
        self.s2 = 0.0;
        self.bp = 0.0;
    }
    /// Chooses the output.
    pub fn set_mode(&mut self, mode: DiodeSvfMode) {
        self.mode = mode;
    }
    /// Cutoff and resonance 0..1.2. Self-oscillation starts at 1.0. May change every sample.
    #[inline]
    pub fn set(&mut self, freq: f32, resonance: f32) {
        self.g = warp(freq, self.sr);
        self.k = 2.0 * resonance.clamp(0.0, 1.2) as f64;
    }
    /// Level at which the diodes start to clip: higher drive clips earlier. The small-signal gain
    /// does not change.
    pub fn set_drive_db(&mut self, db: f32) {
        self.drive = (db.clamp(-60.0, 60.0) as f64 / 20.0 * std::f64::consts::LN_10).exp();
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let x = flush(x as f64).clamp(-1e6, 1e6) * self.drive;
        let x = x / (1.0 + 0.1 * x * x).sqrt(); // soft input stage
        let g = self.g;
        let (mut hp, mut bp) = (0.0, self.bp);
        for _ in 0..3 {
            // Diode pair: gain 1 for small signals, falling as 1/|v| once it conducts.
            let r = 2.0 - self.k / (1.0 + 2.0 * bp * bp).sqrt();
            hp = (x - (r + g) * self.s1 - self.s2) / (1.0 + g * (r + g));
            bp = self.s1 + g * hp;
        }
        let lp = self.s2 + g * bp;
        self.s1 = flush(2.0 * bp - self.s1);
        self.s2 = flush(2.0 * lp - self.s2);
        self.bp = bp;
        let y = match self.mode {
            DiodeSvfMode::Lowpass => lp,
            DiodeSvfMode::Bandpass => 2.0 * bp,
            DiodeSvfMode::Highpass => hp,
        };
        (y / self.drive) as f32
    }
    /// Small-signal linear gain at `freq` in the current mode.
    pub fn magnitude_at(&self, freq: f32) -> f32 {
        let s = Complex::new(0.0, warp_probe(freq, self.sr) / self.g);
        let d = s * s + s * (2.0 - self.k) + 1.0;
        let n = match self.mode {
            DiodeSvfMode::Lowpass => Complex::new(1.0, 0.0),
            DiodeSvfMode::Bandpass => s * 2.0,
            DiodeSvfMode::Highpass => s * s,
        };
        (n / d).norm() as f32
    }
}
