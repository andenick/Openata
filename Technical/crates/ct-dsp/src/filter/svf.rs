use super::{warp, warp_probe};
use crate::delay::DelayLine;
use crate::util::flush;
use realfft::num_complex::Complex;

/// Response type of [`Svf`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SvfMode {
    /// 12 dB/oct lowpass, gain `q` at the cutoff.
    Lowpass,
    /// 12 dB/oct highpass, gain `q` at the cutoff.
    Highpass,
    /// 6 dB/oct bandpass with unity peak gain.
    Bandpass,
    /// Notch, unity gain elsewhere.
    Notch,
    /// Second-order allpass, phase -180° at the cutoff.
    Allpass,
    /// Bell of `gain_db`.
    Peak,
    /// Low shelf of `gain_db` (half the gain at the corner).
    LowShelf,
    /// High shelf of `gain_db` (half the gain at the corner).
    HighShelf,
}

/// Simultaneous outputs of [`Svf::tick_multi`].
#[derive(Clone, Copy, Debug, Default)]
pub struct SvfOut {
    /// Lowpass.
    pub lp: f32,
    /// Bandpass with unity peak gain.
    pub bp: f32,
    /// Highpass.
    pub hp: f32,
}

/// Linear trapezoidal (TPT) state variable filter: the default filter for modulation and EQ.
///
/// Stable for any cutoff trajectory. Reference: A. Simper, "Solving the continuous SVF equations
/// using trapezoidal integration" (Cytomic, 2013); V. Zavalishin, "The Art of VA Filter Design".
#[derive(Clone, Debug)]
pub struct Svf {
    sr: f64,
    g: f64,
    k: f64,
    a1: f64,
    a2: f64,
    a3: f64,
    m: [f64; 3],
    ic1: f64,
    ic2: f64,
}

impl Svf {
    /// Creates a 1 kHz Butterworth lowpass at 48 kHz.
    pub fn new() -> Self {
        let mut s = Self {
            sr: 48000.0,
            g: 0.0,
            k: 0.0,
            a1: 0.0,
            a2: 0.0,
            a3: 0.0,
            m: [0.0; 3],
            ic1: 0.0,
            ic2: 0.0,
        };
        s.set(
            SvfMode::Lowpass,
            1000.0,
            std::f32::consts::FRAC_1_SQRT_2,
            0.0,
        );
        s
    }
    /// Sets the sample rate and clears state. Call [`set`](Self::set) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate as f64;
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }
    /// Sets everything. `gain_db` only matters for peak and shelves. For shelves `q` = 0.707 gives
    /// the steepest slope without overshoot. May be called every sample (costs one `tan`).
    #[inline]
    pub fn set(&mut self, mode: SvfMode, freq: f32, q: f32, gain_db: f32) {
        let mut g = warp(freq, self.sr);
        let q = (q as f64).max(0.025);
        let mut k = 1.0 / q;
        let a = if matches!(mode, SvfMode::Peak | SvfMode::LowShelf | SvfMode::HighShelf) {
            (gain_db as f64 / 40.0 * std::f64::consts::LN_10).exp()
        } else {
            1.0
        };
        self.m = match mode {
            SvfMode::Lowpass => [0.0, 0.0, 1.0],
            SvfMode::Bandpass => [0.0, k, 0.0],
            SvfMode::Highpass => [1.0, -k, -1.0],
            SvfMode::Notch => [1.0, -k, 0.0],
            SvfMode::Allpass => [1.0, -2.0 * k, 0.0],
            SvfMode::Peak => {
                k = 1.0 / (q * a);
                [1.0, k * (a * a - 1.0), 0.0]
            }
            SvfMode::LowShelf => {
                g /= a.sqrt();
                [1.0, k * (a - 1.0), a * a - 1.0]
            }
            SvfMode::HighShelf => {
                g *= a.sqrt();
                [a * a, k * (1.0 - a) * a, 1.0 - a * a]
            }
        };
        self.g = g;
        self.k = k;
        self.a1 = 1.0 / (1.0 + g * (g + k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }
    /// Changes only the cutoff, for lowpass, highpass, bandpass, notch, allpass and peak.
    /// For shelves call [`set`](Self::set).
    #[inline]
    pub fn set_freq(&mut self, freq: f32) {
        let g = warp(freq, self.sr);
        self.g = g;
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }
    #[inline]
    fn core(&mut self, x: f64) -> (f64, f64) {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = flush(2.0 * v1 - self.ic1);
        self.ic2 = flush(2.0 * v2 - self.ic2);
        (v1, v2)
    }
    /// Processes one sample in the chosen mode.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let x = x as f64;
        let (bp, lp) = self.core(x);
        (self.m[0] * x + self.m[1] * bp + self.m[2] * lp) as f32
    }
    /// Processes one sample and returns lowpass, bandpass and highpass together, using the cutoff
    /// and Q of the last [`set`](Self::set) and ignoring its mode.
    #[inline]
    pub fn tick_multi(&mut self, x: f32) -> SvfOut {
        let x = x as f64;
        let (bp, lp) = self.core(x);
        SvfOut {
            lp: lp as f32,
            bp: (self.k * bp) as f32,
            hp: (x - self.k * bp - lp) as f32,
        }
    }
    /// Complex response at `freq`, exact for the digital filter.
    pub fn response_at(&self, freq: f32) -> Complex<f64> {
        let s = Complex::new(0.0, warp_probe(freq, self.sr) / self.g);
        let d = s * s + s * self.k + 1.0;
        Complex::new(self.m[0], 0.0) + (s * self.m[1] + self.m[2]) / d
    }
    /// Linear gain at `freq`, exact for the digital filter.
    pub fn magnitude_at(&self, freq: f32) -> f32 {
        self.response_at(freq).norm() as f32
    }
}

/// First-order TPT filter: lowpass, highpass and allpass from the same state.
#[derive(Clone, Debug)]
pub struct OnePole {
    sr: f64,
    g: f64,
    s: f64,
}

impl OnePole {
    /// Creates a 1 kHz filter at 48 kHz.
    pub fn new() -> Self {
        let mut f = Self {
            sr: 48000.0,
            g: 0.0,
            s: 0.0,
        };
        f.set_freq(1000.0);
        f
    }
    /// Sets the sample rate and clears state. Call [`set_freq`](Self::set_freq) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate as f64;
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.s = 0.0;
    }
    /// Sets the -3 dB frequency.
    #[inline]
    pub fn set_freq(&mut self, freq: f32) {
        let g = warp(freq, self.sr);
        self.g = g / (1.0 + g);
    }
    /// Lowpass and highpass outputs; they sum to the input.
    #[inline]
    pub fn tick_both(&mut self, x: f32) -> (f32, f32) {
        let x = x as f64;
        let v = (x - self.s) * self.g;
        let lp = v + self.s;
        self.s = flush(lp + v);
        (lp as f32, (x - lp) as f32)
    }
    /// 6 dB/oct lowpass.
    #[inline]
    pub fn tick_lp(&mut self, x: f32) -> f32 {
        self.tick_both(x).0
    }
    /// 6 dB/oct highpass.
    #[inline]
    pub fn tick_hp(&mut self, x: f32) -> f32 {
        self.tick_both(x).1
    }
    /// First-order allpass (phase -90° at the cutoff), the building block of phasers.
    #[inline]
    pub fn tick_ap(&mut self, x: f32) -> f32 {
        let (l, h) = self.tick_both(x);
        l - h
    }
    fn s_at(&self, freq: f32) -> f64 {
        warp_probe(freq, self.sr) * (1.0 - self.g) / self.g
    }
    /// Lowpass gain at `freq`.
    pub fn magnitude_at(&self, freq: f32) -> f32 {
        (1.0 / (1.0 + self.s_at(freq).powi(2)).sqrt()) as f32
    }
    /// Highpass gain at `freq`.
    pub fn magnitude_hp_at(&self, freq: f32) -> f32 {
        let s = self.s_at(freq);
        (s / (1.0 + s * s).sqrt()) as f32
    }
}

/// Comb filter with feedforward and feedback paths and damping in the loop.
///
/// `y = x + ff·v[n-D]`, `v = x + fb·lowpass(v[n-D])`.
#[derive(Clone, Debug)]
pub struct Comb {
    line: DelayLine,
    sr: f32,
    delay: f32,
    fb: f32,
    ff: f32,
    damp: f64,
    lp: f64,
}

impl Comb {
    /// Creates a comb; call [`prepare`](Self::prepare) before use.
    pub fn new() -> Self {
        Self {
            line: DelayLine::new(),
            sr: 48000.0,
            delay: 100.0,
            fb: 0.0,
            ff: 0.0,
            damp: 0.0,
            lp: 0.0,
        }
    }
    /// Allocates for tunings down to `min_freq`.
    pub fn prepare(&mut self, sample_rate: f32, min_freq: f32) {
        self.sr = sample_rate;
        self.line.prepare(sample_rate, 1000.0 / min_freq.max(1.0));
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.line.reset();
        self.lp = 0.0;
    }
    /// Sets the peak spacing `freq`, feedback and feedforward (each limited to ±0.999) and
    /// damping 0..1. With damping 0 the first feedback peak sits exactly at `freq`.
    #[inline]
    pub fn set(&mut self, freq: f32, feedback: f32, feedforward: f32, damping: f32) {
        self.damp = damping.clamp(0.0, 1.0) as f64 * 0.95;
        // The one-pole damper adds damp/(1-damp) samples at low frequencies.
        let extra = (self.damp / (1.0 - self.damp)) as f32;
        let period = self.sr / crate::util::limit(freq, 1.0, self.sr * 0.4);
        self.delay = crate::util::limit(period - extra, 2.0, self.line.max_delay() as f32);
        self.fb = feedback.clamp(-0.999, 0.999);
        self.ff = feedforward.clamp(-0.999, 0.999);
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let d = self.line.read_cubic(self.delay - 1.0);
        self.lp = flush(d as f64 + self.damp * (self.lp - d as f64));
        let v = x + self.fb * self.lp as f32;
        self.line.push(v);
        v + self.ff * d
    }
    /// Linear gain at `freq` (ignores the small treble loss of the interpolator).
    pub fn magnitude_at(&self, freq: f32) -> f32 {
        let w = std::f64::consts::TAU * freq as f64 / self.sr as f64;
        let z = Complex::from_polar(1.0, -w * self.delay as f64);
        let lp = Complex::new(1.0 - self.damp, 0.0) / (1.0 - Complex::from_polar(self.damp, -w));
        ((1.0 + z * self.ff as f64) / (1.0 - z * lp * self.fb as f64)).norm() as f32
    }
}
