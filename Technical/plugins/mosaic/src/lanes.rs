//! Small tools that work on a chunk at a time, so that the compiler can do four samples at once.

use ct_dsp::filter::VOWELS;

/// The part before the point, for numbers from 0 up. `floor` is a function call on older processors.
#[inline(always)]
pub fn whole(x: f32) -> f32 {
    x as i32 as f32
}
/// To the nearest whole number, by adding and taking away a large one.
#[inline(always)]
pub fn nearest(x: f32) -> f32 {
    const BIG: f32 = 12_582_912.0;
    (x + BIG) - BIG
}
/// Sine of `x` turns, with the series of ct-dsp's `sin_turns`.
#[inline(always)]
pub fn sine(x: f32) -> f32 {
    let t = x - nearest(x);
    let u = (0.25 - (t.abs() - 0.25).abs()) * std::f32::consts::TAU;
    let q = u * u;
    let y = u * (1.0 + q * (-1.0 / 6.0 + q * (1.0 / 120.0 + q * (-1.0 / 5040.0 + q * (1.0 / 362_880.0 - q * (1.0 / 39_916_800.0))))));
    y.copysign(t)
}

/// Takes the constant part out of a signal: a first-order high-pass at 5 Hz.
#[derive(Clone, Copy, Default)]
pub struct Lean(f32);
impl Lean {
    pub fn take(&mut self, x: &mut [f32], sr: f32) {
        let k = std::f32::consts::TAU * 5.0 / sr;
        for v in x {
            self.0 += (*v - self.0) * k;
            *v -= self.0;
        }
    }
}

/// Low-pass or band-pass for both sides: ct-dsp's `Svf` with the two channels side by side.
#[derive(Clone, Copy, Default)]
pub struct Twin {
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 3],
    k: f64,
}
impl Twin {
    pub fn set(&mut self, hz: f32, q: f32, sr: f32) {
        let g = (std::f64::consts::PI * hz.min(0.49 * sr) as f64 / sr as f64).tan();
        self.k = 1.0 / (q as f64).max(0.025);
        let a = 1.0 / (1.0 + g * (g + self.k));
        self.c = [a, g * a, g * g * a];
    }
    /// Keeps the coefficients.
    pub fn clear(&mut self) {
        (self.a, self.b) = Default::default();
    }
    /// The Mouth engine has a single excitation and clears this state
    /// before changing engines. Only the first low-pass lane is needed.
    #[inline(always)]
    pub fn mono_low(&mut self, x: f32) -> f32 {
        let v3 = x as f64 - self.b[0];
        let v1 = self.c[0] * self.a[0] + self.c[1] * v3;
        let v2 = self.b[0] + self.c[1] * self.a[0] + self.c[2] * v3;
        self.a[0] = 2.0 * v1 - self.a[0];
        self.b[0] = 2.0 * v2 - self.b[0];
        v2 as f32
    }
    /// Low-pass and band-pass; the peak of the band-pass is 1.
    #[inline(always)]
    pub fn tick(&mut self, x: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        let (mut low, mut band) = ([0.0f32; 2], [0.0f32; 2]);
        for s in 0..2 {
            let v3 = x[s] as f64 - self.b[s];
            let v1 = self.c[0] * self.a[s] + self.c[1] * v3;
            let v2 = self.b[s] + self.c[1] * self.a[s] + self.c[2] * v3;
            self.a[s] = 2.0 * v1 - self.a[s];
            self.b[s] = 2.0 * v2 - self.b[s];
            (low[s], band[s]) = (v2 as f32, (self.k * v1) as f32);
        }
        (low, band)
    }
}

/// Vowels in the order in which a mouth opens: oo, ee, ih, eh, ae, ah. After the two closed ones,
/// which differ in the lips, the first formant rises all the way from 270 to 730 Hz.
const OPENING: [usize; 6] = [8, 0, 1, 2, 3, 4];
#[test]
fn mouth_mono_lowpass_matches_the_stereo_lane_for_modulated_cutoff() {
    let mut mono = Twin::default();
    let mut stereo = Twin::default();
    for rate in [44100., 48000., 96000.] {
        mono.clear();
        stereo.clear();
        for n in 0..4096 {
            let x = sine(n as f32 * 0.017);
            if n % 32 == 0 {
                let hz = 200. + 12000. * x.abs();
                mono.set(hz, 0.6, rate);
                stereo.set(hz, 0.6, rate);
            }
            assert_eq!(mono.mono_low(x), stereo.tick([x, x]).0[0]);
        }
    }
}
/// What brings these vowels to the same loudness, in dB. Measured by the test
/// `the_mouth_opens_all_the_way`. The formant tables alone make an open mouth the quieter one.
const EVEN: [f32; 6] = [-2.5, -2.6, -0.7, 1.6, 2.9, 1.5];
/// Five resonances side by side in eight lanes: the vowel filter of ct-dsp, with its own order of vowels.
#[derive(Clone, Copy, Default)]
pub struct Mouth {
    a: [f32; 8],
    b: [f32; 8],
    c: [[f32; 8]; 3],
    gain: [f32; 8],
}
impl Mouth {
    pub fn clear(&mut self) {
        (self.a, self.b) = Default::default();
    }
    /// `open` 0 to 1, `shift` scales all resonances, `sharp` their Q.
    pub fn set(&mut self, open: f32, shift: f32, sharp: f32, sr: f32) {
        let p = open.clamp(0.0, 1.0) * (OPENING.len() - 1) as f32;
        let i = (p as usize).min(OPENING.len() - 2);
        let t = p - i as f32;
        let (from, to) = (&VOWELS[OPENING[i]], &VOWELS[OPENING[i + 1]]);
        let even = EVEN[i] + (EVEN[i + 1] - EVEN[i]) * t;
        const WIDTH: [f32; 5] = [70.0, 90.0, 120.0, 150.0, 200.0];
        for n in 0..5 {
            // Upper resonances stay where they are and are quiet.
            let (hz, db) = if n < 3 {
                (from.freq[n] * (to.freq[n] / from.freq[n]).powf(t), from.level_db[n] + (to.level_db[n] - from.level_db[n]) * t)
            } else {
                (3500.0 + 1000.0 * (n - 3) as f32, -34.0)
            };
            let k = 1.0 / (hz / WIDTH[n] * sharp).max(0.5);
            let g = (std::f32::consts::PI * (hz * shift).min(0.49 * sr) / sr).tan();
            let a = 1.0 / (1.0 + g * (g + k));
            (self.c[0][n], self.c[1][n], self.c[2][n]) = (a, g * a, g * g * a);
            // Alternate signs avoid notches between neighbours.
            self.gain[n] = k * 10f32.powf((db + even) / 20.0) * if n % 2 == 0 { 1.0 } else { -1.0 };
        }
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        let mut out = [0.0f32; 8];
        for i in 0..8 {
            let v3 = x - self.b[i];
            let v1 = self.c[0][i] * self.a[i] + self.c[1][i] * v3;
            let v2 = self.b[i] + self.c[1][i] * self.a[i] + self.c[2][i] * v3;
            self.a[i] = 2.0 * v1 - self.a[i];
            self.b[i] = 2.0 * v2 - self.b[i];
            out[i] = v1 * self.gain[i];
        }
        out[0] + out[1] + out[2] + out[3] + out[4]
    }
}
