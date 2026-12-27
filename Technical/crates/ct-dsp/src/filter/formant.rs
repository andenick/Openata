use super::{Svf, SvfMode};
use crate::util::{db_to_lin, lerp};

/// Formant frequencies (Hz) and levels (dB) of one vowel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vowel {
    /// Name with an example word.
    pub name: &'static str,
    /// First three formants of an average male voice.
    pub freq: [f32; 3],
    /// Their levels in dB.
    pub level_db: [f32; 3],
}

const fn v(name: &'static str, freq: [f32; 3], level_db: [f32; 3]) -> Vowel {
    Vowel {
        name,
        freq,
        level_db,
    }
}

/// Average male vowel formants measured by G. Peterson and H. Barney, "Control Methods Used in a
/// Study of the Vowels" (JASA, 1952), ordered so neighbours morph naturally.
/// Shift by about 1.17 for an average female voice and 1.35 for a child.
pub const VOWELS: [Vowel; 10] = [
    v("ee (heed)", [270.0, 2290.0, 3010.0], [-4.0, -24.0, -28.0]),
    v("ih (hid)", [390.0, 1990.0, 2550.0], [-3.0, -23.0, -27.0]),
    v("eh (head)", [530.0, 1840.0, 2480.0], [-2.0, -17.0, -24.0]),
    v("ae (had)", [660.0, 1720.0, 2410.0], [-1.0, -12.0, -22.0]),
    v("ah (hod)", [730.0, 1090.0, 2440.0], [-1.0, -5.0, -28.0]),
    v("aw (hawed)", [570.0, 840.0, 2410.0], [0.0, -7.0, -34.0]),
    v("uh (hud)", [640.0, 1190.0, 2390.0], [-1.0, -10.0, -27.0]),
    v("oo (hood)", [440.0, 1020.0, 2240.0], [-1.0, -12.0, -34.0]),
    v("u (who'd)", [300.0, 870.0, 2240.0], [-3.0, -19.0, -43.0]),
    v("er (heard)", [490.0, 1350.0, 1690.0], [-5.0, -15.0, -20.0]),
];

/// Five parallel resonators that impose a vowel on a signal, with morphing and formant shift.
/// Formants four and five are fixed at 3500 and 4500 Hz (before shifting) and quiet.
#[derive(Clone, Debug)]
pub struct FormantBank {
    bands: [Svf; 5],
    gain: [f32; 5],
}

impl FormantBank {
    /// Creates a bank set to "ah" at 48 kHz.
    pub fn new() -> Self {
        let mut f = Self {
            bands: std::array::from_fn(|_| Svf::new()),
            gain: [0.0; 5],
        };
        f.set(4.0, 1.0, 1.0);
        f
    }
    /// Sets the sample rate and clears state. Call [`set`](Self::set) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.bands.iter_mut().for_each(|b| b.prepare(sample_rate));
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.bands.iter_mut().for_each(|b| b.reset());
    }
    /// `position` 0..9 walks through [`VOWELS`] (fractions morph), `shift` scales all formants,
    /// `sharpness` scales their Q (1 = natural).
    pub fn set(&mut self, position: f32, shift: f32, sharpness: f32) {
        let p = position.clamp(0.0, (VOWELS.len() - 1) as f32);
        let i = (p as usize).min(VOWELS.len() - 2);
        let t = p - i as f32;
        let (a, b) = (&VOWELS[i], &VOWELS[i + 1]);
        const WIDTH: [f32; 5] = [70.0, 90.0, 120.0, 150.0, 200.0];
        for n in 0..5 {
            let (f, db) = if n < 3 {
                // Morph frequencies geometrically, which sounds even.
                let f = a.freq[n] * (b.freq[n] / a.freq[n]).powf(t);
                (f, lerp(a.level_db[n], b.level_db[n], t))
            } else {
                (3500.0 + 1000.0 * (n - 3) as f32, -34.0)
            };
            let q = (f / WIDTH[n] * sharpness).max(0.5);
            self.bands[n].set(SvfMode::Bandpass, f * shift, q, 0.0);
            // Alternate signs avoid notches between neighbouring parallel formants.
            self.gain[n] = db_to_lin(db) * if n % 2 == 0 { 1.0 } else { -1.0 };
        }
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        self.bands
            .iter_mut()
            .zip(&self.gain)
            .map(|(b, g)| b.tick(x) * g)
            .sum()
    }
    /// Linear gain at `freq`.
    pub fn magnitude_at(&self, freq: f32) -> f32 {
        self.bands
            .iter()
            .zip(&self.gain)
            .map(|(b, &g)| b.response_at(freq) * g as f64)
            .sum::<realfft::num_complex::Complex<f64>>()
            .norm() as f32
    }
}
