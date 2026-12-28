//! Small helpers: unit conversion, fast maths, noise, smoothing, panning, mid/side.

use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_4};
use std::f64::consts::TAU;

/// Decibels to linear gain.
#[inline]
pub fn db_to_lin(db: f32) -> f32 {
    (db * (std::f32::consts::LN_10 / 20.0)).exp()
}

/// Linear gain to decibels. The sign is ignored and the result is floored at -200 dB.
#[inline]
pub fn lin_to_db(lin: f32) -> f32 {
    20.0 * lin.abs().max(1e-10).log10()
}

/// MIDI note number (fractional allowed) to Hz, A4 = note 69 = 440 Hz.
#[inline]
pub fn midi_to_hz(note: f32) -> f32 {
    (440.0 * ((note as f64 - 69.0) / 12.0).exp2()) as f32
}

/// Hz to fractional MIDI note number.
#[inline]
pub fn hz_to_midi(hz: f32) -> f32 {
    (69.0 + 12.0 * (hz.max(1e-6) as f64 / 440.0).log2()) as f32
}

/// Semitones to a frequency ratio.
#[inline]
pub fn semitones_to_ratio(semitones: f32) -> f32 {
    (semitones / 12.0).exp2()
}

/// Clamp for computed bounds: unlike [`f32::clamp`] it never panics. NaN and crossed bounds give one
/// of the bounds.
#[inline]
pub(crate) fn limit(x: f32, lo: f32, hi: f32) -> f32 {
    x.max(lo).min(hi)
}

/// `f64` version of [`limit`].
#[inline]
pub(crate) fn limit64(x: f64, lo: f64, hi: f64) -> f64 {
    x.max(lo).min(hi)
}

/// Linear interpolation from `a` (t = 0) to `b` (t = 1).
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Hermite smoothstep of `t`, clamped to 0..1.
#[inline]
pub fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Replaces values too small to hear (|x| < 1e-25) and non-finite values by zero.
///
/// Used on every feedback state in this crate, so a NaN fed into a filter cannot stick.
#[inline]
pub fn flush(x: f64) -> f64 {
    let a = x.abs();
    if a > 1e-25 && a < 1e25 { x } else { 0.0 }
}

/// `f32` version of [`flush`].
#[inline]
pub fn flush32(x: f32) -> f32 {
    let a = x.abs();
    if a > 1e-25 && a < 1e25 { x } else { 0.0 }
}

/// One-pole coefficient `1 - exp(-1 / (time * sr))` for a time constant in ms.
/// A time of zero gives 1 (no smoothing).
#[inline]
pub fn time_coef(ms: f32, sample_rate: f32) -> f64 {
    let n = ms.max(0.0) as f64 * 0.001 * sample_rate as f64;
    if n < 1e-3 { 1.0 } else { -(-1.0 / n).exp_m1() }
}

/// Rational `tanh` (Lambert continued fraction, 7/6 Padé form), clamped to ±1.
/// Absolute error below 1e-4 for every input, and below 2e-6 for |x| < 3.
#[inline]
pub fn fast_tanh(x: f32) -> f32 {
    let x = x.clamp(-4.97, 4.97);
    let x2 = x * x;
    let n = x * (135135.0 + x2 * (17325.0 + x2 * (378.0 + x2)));
    let d = 135135.0 + x2 * (62370.0 + x2 * (3150.0 + x2 * 28.0));
    (n / d).clamp(-1.0, 1.0)
}

/// `sin(2π · turns)` for any phase given in turns (cycles).
/// Absolute error below 4e-7 for phases in -1..1.
#[inline]
pub fn sin_turns(turns: f32) -> f32 {
    // Adding 1.5 · 2^23 rounds to a whole number. `round` would be a function call on plain x86-64
    // and keep the loops around it from vectorising.
    const WHOLE: f32 = 12_582_912.0;
    // Fold to a quarter wave, then an 11th order odd polynomial.
    let mut t = turns - ((turns + WHOLE) - WHOLE);
    if t > 0.25 {
        t = 0.5 - t;
    } else if t < -0.25 {
        t = -0.5 - t;
    }
    // Phases beyond 4 million turns have no fraction left; keep the result finite all the same.
    let x = t.clamp(-0.25, 0.25) * std::f32::consts::TAU;
    let x2 = x * x;
    x * (1.0
        + x2 * (-1.0 / 6.0
            + x2 * (1.0 / 120.0
                + x2 * (-1.0 / 5040.0 + x2 * (1.0 / 362_880.0 - x2 * (1.0 / 39_916_800.0))))))
}

/// `sin(x)` in radians through [`sin_turns`]. Absolute error below 1e-6 for |x| < 2π,
/// growing with |x| as `f32` phase resolution runs out.
#[inline]
pub fn fast_sin(x: f32) -> f32 {
    sin_turns(x * std::f32::consts::FRAC_1_PI * 0.5)
}

/// Modified Bessel function of the first kind, order 0 (power series).
pub(crate) fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
    while term > sum * 1e-17 {
        term *= (x / (2.0 * k)) * (x / (2.0 * k));
        sum += term;
        k += 1.0;
    }
    sum
}

/// Kaiser window at `x` in -1..1.
pub(crate) fn kaiser(x: f64, beta: f64) -> f64 {
    if x.abs() > 1.0 {
        0.0
    } else {
        bessel_i0(beta * (1.0 - x * x).sqrt()) / bessel_i0(beta)
    }
}

/// Kaiser beta for a given stopband attenuation in dB (Kaiser 1974).
pub(crate) fn kaiser_beta(atten_db: f64) -> f64 {
    if atten_db > 50.0 {
        0.1102 * (atten_db - 8.7)
    } else {
        0.5842 * (atten_db - 21.0).max(0.0).powf(0.4) + 0.07886 * (atten_db - 21.0).max(0.0)
    }
}

/// `sin(πx) / (πx)`.
pub(crate) fn sinc(x: f64) -> f64 {
    let p = std::f64::consts::PI * x;
    if p.abs() < 1e-9 { 1.0 } else { p.sin() / p }
}

/// Dot product written so the compiler can vectorise it: in runs of 16 and then of 4, whose sums are
/// added in pairs, because one long chain of additions would take longer than the products.
#[inline]
pub(crate) fn dot(a: &[f32], b: &[f32]) -> f32 {
    let ((a16, a), (b16, b)) = (a.as_chunks::<16>(), b.as_chunks::<16>());
    let ((a4, a), (b4, b)) = (a.as_chunks::<4>(), b.as_chunks::<4>());
    let mut acc = [0.0f32; 16];
    for (x, y) in a16.iter().zip(b16) {
        for i in 0..16 {
            acc[i] += x[i] * y[i];
        }
    }
    let mut sum: [f32; 4] =
        std::array::from_fn(|i| (acc[i] + acc[i + 4]) + (acc[i + 8] + acc[i + 12]));
    for (x, y) in a4.iter().zip(b4) {
        for i in 0..4 {
            sum[i] += x[i] * y[i];
        }
    }
    let tail: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    (sum[0] + sum[2]) + (sum[1] + sum[3]) + tail
}

/// xorshift64* pseudo random generator (Vigna 2016). Fast, never allocates, not cryptographic.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    /// Creates a generator. Equal seeds give equal sequences; any seed is valid.
    pub fn new(seed: u64) -> Self {
        // SplitMix64 finaliser, so that seeds 1, 2, 3 are unrelated.
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Self((z ^ (z >> 31)).max(1))
    }
    /// Next 32 random bits.
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }
    /// Uniform in 0..1 (1 excluded).
    #[inline]
    pub fn uniform(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }
    /// Uniform in -1..1.
    #[inline]
    pub fn bipolar(&mut self) -> f32 {
        self.uniform() * 2.0 - 1.0
    }
    /// Uniform in `lo..hi`.
    #[inline]
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.uniform()
    }
    /// Normal distribution, mean 0, standard deviation 1 (Box-Muller).
    #[inline]
    pub fn gaussian(&mut self) -> f32 {
        let u = 1.0 - self.uniform();
        (-2.0 * u.ln()).sqrt() * sin_turns(self.uniform())
    }
}

/// Spectral slope for [`Noise`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoiseColor {
    /// Flat spectrum, RMS 0.577.
    White,
    /// -3 dB per octave from 10 Hz up, RMS about 0.2.
    Pink,
    /// -6 dB per octave above 20 Hz, RMS about 0.2.
    Brown,
}

const PINK_STAGES: usize = 7;

/// White, pink and brown noise source, correct at any sample rate.
///
/// Pink noise uses alternating real poles and zeros, two octaves between poles, which approximates
/// -3 dB/octave within about ±0.3 dB (standard fractional-slope construction, see J. O. Smith,
/// "Spectral Audio Signal Processing", section on 1/f noise).
#[derive(Clone, Debug)]
pub struct Noise {
    rng: Rng,
    pink: [(f64, f64, f64, f64); PINK_STAGES], // pole, zero, x1, y1
    pink_gain: f64,
    brown: f64,
    brown_coef: f64,
}

impl Noise {
    /// Creates a source with the given seed.
    pub fn new(seed: u64) -> Self {
        let mut n = Self {
            rng: Rng::new(seed),
            pink: [(0.0, 0.0, 0.0, 0.0); PINK_STAGES],
            pink_gain: 1.0,
            brown: 0.0,
            brown_coef: 0.0,
        };
        n.prepare(48000.0);
        n
    }
    /// Sets the sample rate.
    pub fn prepare(&mut self, sample_rate: f32) {
        let sr = sample_rate as f64;
        for (i, s) in self.pink.iter_mut().enumerate() {
            let fp = 10.0 * 4f64.powi(i as i32);
            *s = (
                (-TAU * fp / sr).exp(),
                (-TAU * fp * 2.0 / sr).exp(),
                0.0,
                0.0,
            );
        }
        self.brown_coef = -(-TAU * 20.0 / sr).exp_m1();
        // Normalise from the exact power gain, integrated numerically over log frequency.
        let mut power = 0.0;
        let steps = 400;
        let ratio = (sr * 0.5 / 0.5f64).powf(1.0 / steps as f64);
        let mut f = 0.5;
        for _ in 0..steps {
            let fc = f * ratio.sqrt();
            let c = (TAU * fc / sr).cos();
            let mut h = 1.0;
            for &(p, z, _, _) in &self.pink {
                h *= (1.0 - 2.0 * z * c + z * z) / (1.0 - 2.0 * p * c + p * p);
            }
            power += h * f * (ratio - 1.0) / (sr * 0.5);
            f *= ratio;
        }
        self.pink_gain = 0.2 / (power / 3.0).sqrt();
        self.reset();
    }
    /// Clears filter states; the random sequence continues.
    pub fn reset(&mut self) {
        for s in &mut self.pink {
            s.2 = 0.0;
            s.3 = 0.0;
        }
        self.brown = 0.0;
    }
    /// Uniform white noise in -1..1.
    #[inline]
    pub fn white(&mut self) -> f32 {
        self.rng.bipolar()
    }
    /// Pink noise, RMS about 0.2.
    #[inline]
    pub fn pink(&mut self) -> f32 {
        let mut x = self.rng.bipolar() as f64;
        for (p, z, x1, y1) in &mut self.pink {
            let y = x - *z * *x1 + *p * *y1;
            *x1 = x;
            *y1 = y;
            x = y;
        }
        (x * self.pink_gain) as f32
    }
    /// Brown noise, RMS about 0.2.
    #[inline]
    pub fn brown(&mut self) -> f32 {
        let x = self.rng.bipolar() as f64;
        self.brown += self.brown_coef * (x - self.brown);
        // Variance of a one-pole driven by uniform noise is (1/3) * a / (2 - a).
        let rms = (self.brown_coef / (2.0 - self.brown_coef) / 3.0).sqrt();
        (self.brown * 0.2 / rms) as f32
    }
    /// Next sample of the chosen colour.
    #[inline]
    pub fn tick(&mut self, color: NoiseColor) -> f32 {
        match color {
            NoiseColor::White => self.white(),
            NoiseColor::Pink => self.pink(),
            NoiseColor::Brown => self.brown(),
        }
    }
}

/// First-order DC blocker (trapezoidal highpass, default corner 5 Hz).
#[derive(Clone, Debug)]
pub struct DcBlock {
    g: f64,
    s: f64,
}

impl DcBlock {
    /// Creates a blocker for 48 kHz.
    pub fn new() -> Self {
        let mut d = Self { g: 0.0, s: 0.0 };
        d.prepare(48000.0);
        d
    }
    /// Sets the sample rate with a 5 Hz corner.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.prepare_with_cutoff(sample_rate, 5.0);
    }
    /// Sets the sample rate and corner frequency.
    pub fn prepare_with_cutoff(&mut self, sample_rate: f32, hz: f32) {
        let g = (std::f64::consts::PI * hz as f64 / sample_rate as f64).tan();
        self.g = g / (1.0 + g);
        self.s = 0.0;
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.s = 0.0;
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let v = (x as f64 - self.s) * self.g;
        let lp = v + self.s;
        self.s = flush(lp + v);
        (x as f64 - lp) as f32
    }
}

/// Exponential smoother with a time constant (63 % of a step after `ms`).
/// For parameters with a definite arrival time use [`Ramp`] or [`crate::synth::Smoothed`].
#[derive(Clone, Debug)]
pub struct OnePoleSmoother {
    coef: f64,
    y: f64,
}

impl OnePoleSmoother {
    /// Creates a smoother resting at `value`.
    pub fn new(value: f32) -> Self {
        Self {
            coef: 1.0,
            y: value as f64,
        }
    }
    /// Sets sample rate and time constant.
    pub fn prepare(&mut self, sample_rate: f32, ms: f32) {
        self.coef = time_coef(ms, sample_rate);
    }
    /// Jumps to `value`.
    pub fn reset(&mut self, value: f32) {
        self.y = value as f64;
    }
    /// Moves towards `target` and returns the smoothed value.
    #[inline]
    pub fn tick(&mut self, target: f32) -> f32 {
        self.y = flush(self.y + self.coef * (target as f64 - self.y));
        self.y as f32
    }
    /// Current value.
    #[inline]
    pub fn value(&self) -> f32 {
        self.y as f32
    }
}

/// Linear ramp that lands exactly on its target after a fixed time.
#[derive(Clone, Debug)]
pub struct Ramp {
    value: f32,
    target: f32,
    step: f32,
    left: u32,
    length: u32,
}

impl Ramp {
    /// Creates a ramp resting at `value`.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            target: value,
            step: 0.0,
            left: 0,
            length: 1,
        }
    }
    /// Sets the duration of later moves.
    pub fn prepare(&mut self, sample_rate: f32, ms: f32) {
        self.length = (sample_rate * ms.max(0.0) * 0.001).round().max(1.0) as u32;
    }
    /// Jumps to `value`.
    pub fn reset(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.left = 0;
    }
    /// Starts a move to `target`. Setting the same target again does nothing.
    #[inline]
    pub fn set_target(&mut self, target: f32) {
        if target != self.target {
            self.target = target;
            self.left = self.length;
            self.step = (target - self.value) / self.length as f32;
        }
    }
    /// Next value.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        if self.left > 0 {
            self.left -= 1;
            self.value = if self.left == 0 {
                self.target
            } else {
                self.value + self.step
            };
        }
        self.value
    }
    /// Current value.
    #[inline]
    pub fn value(&self) -> f32 {
        self.value
    }
    /// True while moving.
    #[inline]
    pub fn is_moving(&self) -> bool {
        self.left > 0
    }
}

/// How level behaves as a source moves across the stereo field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanLaw {
    /// Gains sum to 1; -6 dB at the centre.
    Linear,
    /// Constant power (sine/cosine); -3 dB at the centre.
    EqualPower,
    /// Compromise between the two; -4.5 dB at the centre.
    Minus4_5,
    /// Balance control: 0 dB at the centre, attenuates only the far side.
    Balance,
}

impl PanLaw {
    /// Left and right gains for `pan` in -1 (left) to 1 (right).
    #[inline]
    pub fn gains(self, pan: f32) -> (f32, f32) {
        let p = pan.clamp(-1.0, 1.0);
        match self {
            PanLaw::Linear => (0.5 * (1.0 - p), 0.5 * (1.0 + p)),
            PanLaw::EqualPower => {
                let a = (p + 1.0) * FRAC_PI_4;
                (a.cos().max(0.0), a.sin())
            }
            PanLaw::Minus4_5 => {
                let (l, r) = PanLaw::EqualPower.gains(p);
                let (a, b) = PanLaw::Linear.gains(p);
                ((l * a).sqrt(), (r * b).sqrt())
            }
            PanLaw::Balance => ((1.0 - p).min(1.0), (1.0 + p).min(1.0)),
        }
    }
}

/// Left/right to mid/side: `m = (l + r) / 2`, `s = (l - r) / 2`.
#[inline]
pub fn ms_encode(l: f32, r: f32) -> (f32, f32) {
    (0.5 * (l + r), 0.5 * (l - r))
}

/// Mid/side to left/right, exact inverse of [`ms_encode`].
#[inline]
pub fn ms_decode(m: f32, s: f32) -> (f32, f32) {
    (m + s, m - s)
}

/// Scales the side signal: 0 = mono, 1 = unchanged, 2 = twice as wide.
#[inline]
pub fn stereo_width(l: f32, r: f32, width: f32) -> (f32, f32) {
    let (m, s) = ms_encode(l, r);
    ms_decode(m, s * width)
}

/// Constant-power dry/wet gains `(dry, wet)` for a mix of 0..1.
#[inline]
pub fn mix_equal_power(mix: f32) -> (f32, f32) {
    let a = mix.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
    (a.cos().max(0.0), a.sin())
}

/// Gain that keeps the level steady when summing `n` uncorrelated voices.
#[inline]
pub fn voice_gain(n: f32) -> f32 {
    if n <= 1.0 {
        1.0
    } else if n == 2.0 {
        FRAC_1_SQRT_2
    } else {
        n.sqrt().recip()
    }
}

/// `log2` of a positive normal number, error below 5e-6. Has no branch and calls no library, so a
/// loop over a slice turns into vector code.
#[inline(always)]
pub fn fast_log2(x: f32) -> f32 {
    let bits = x.to_bits();
    let whole = (bits >> 23) as i32 - 127;
    let m = f32::from_bits((bits & 0x7f_ffff) | 0x3f80_0000);
    // ln m = 2 atanh t, taken from the middle of the octave.
    let t = (m - std::f32::consts::SQRT_2) / (m + std::f32::consts::SQRT_2);
    let u = t * t;
    whole as f32 + 0.5 + 2.885_390_1 * t * (1.0 + u * (1.0 / 3.0 + u * (0.2 + u / 7.0)))
}

/// `2^x` for `x` up to 127, relative error below 5e-7. Below -126 it stays at the smallest normal
/// number. Turns into vector code like [`fast_log2`].
#[inline(always)]
pub fn fast_exp2(x: f32) -> f32 {
    let x = if x < -126.0 { -126.0 } else { x };
    // Adding 1.5 * 2^23 rounds to a whole number and leaves it in the low bits.
    let t = x + 12_582_912.0;
    let f = (x - (t - 12_582_912.0)) * std::f32::consts::LN_2;
    let p = 1.0
        + f * (1.0
            + f * (0.5 + f * (1.0 / 6.0 + f * (1.0 / 24.0 + f * (1.0 / 120.0 + f / 720.0)))));
    p * f32::from_bits((t.to_bits() << 23).wrapping_add(127 << 23))
}

/// A power in dB, for positive normal numbers, error below 2e-5 dB from -150 to 150 dB. See
/// [`fast_log2`].
#[inline(always)]
pub fn fast_power_db(power: f32) -> f32 {
    3.010_299_9 * fast_log2(power)
}

/// [`db_to_lin`] for loops over many bands or bins. See [`fast_exp2`].
#[inline(always)]
pub fn fast_db_to_lin(db: f32) -> f32 {
    fast_exp2(db * 0.166_096_4)
}
