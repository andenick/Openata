//! 240 compressors, 24 per octave, all keyed by the sidechain.
//!
//! Each band looks at one thing only: how loud the sidechain is at its own frequency. The two
//! signals are never compared with each other.

use ct_dsp::Complex;
use ct_dsp::util::{fast_db_to_lin, fast_power_db};

pub const BANDS: usize = 240;
const PER_OCT: f32 = 24.0;
/// Above the threshold by this much, a band has stepped back all the way.
const KNEE: f32 = 12.0;
/// A tone's power summed over its bins, against its strongest bin, for the root-Hann window.
const SPREAD: f64 = 1.234;

pub fn band_hz(b: usize) -> f32 {
    20.0 * (b as f32 / PER_OCT).exp2()
}
/// Music falls by about 4.5 dB per octave; levels are read with that taken out.
pub fn tilt_db(hz: f32) -> f32 {
    4.5 * (hz * 0.001).log2()
}

#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    pub depth: f32,
    pub precision: f32,
    pub attack: f32,
    pub release: f32,
    pub low: f32,
    pub high: f32,
    pub place: f32,
    pub thresh: f32,
    pub follow: bool,
}
impl Settings {
    /// Width of one band's ear in octaves: one at 0 %, a sixteenth at 100 %.
    pub fn ear_oct(&self) -> f32 {
        0.0625f32.powf(self.precision)
    }
}

pub struct Bands {
    bin_hz: f32,
    hop_s: f32,
    scale2: f32,
    /// Power summed up to each bin edge.
    sum: Vec<f64>,
    hz: Vec<f32>,
    tilt: Vec<f32>,
    /// For each bin, the band below it and how far it is towards the next.
    map: Vec<(usize, f32)>,
    /// Gain for middle and sides.
    gain: [Vec<f32>; 2],
    peak: f32,
    /// Sidechain, sound and reduction by band, in dB. The first two with the tilt taken out.
    pub key_db: Vec<f32>,
    pub main_db: Vec<f32>,
    pub cut_db: Vec<f32>,
    /// Level the threshold counts from, dBFS.
    pub reference: f32,
    pub key_peak_db: f32,
    pub loss_db: f32,
}

impl Bands {
    pub fn new(sr: f32, size: usize, hop: usize, amplitude_scale: f32) -> Self {
        let bins = size / 2 + 1;
        let bin_hz = sr / size as f32;
        Self {
            bin_hz,
            hop_s: hop as f32 / sr,
            scale2: amplitude_scale * amplitude_scale,
            sum: vec![0.0; bins + 1],
            hz: (0..BANDS).map(band_hz).collect(),
            tilt: (0..BANDS).map(|b| 10f32.powf(tilt_db(band_hz(b)) / 10.0)).collect(),
            map: (0..bins)
                .map(|k| {
                    let b = ((k as f32 * bin_hz).max(1.0) / 20.0).log2() * PER_OCT;
                    let b = b.clamp(0.0, (BANDS - 1) as f32 - 1e-3);
                    (b as usize, b.fract())
                })
                .collect(),
            gain: std::array::from_fn(|_| vec![1.0; BANDS]),
            peak: 0.0,
            key_db: vec![-120.0; BANDS],
            main_db: vec![-120.0; BANDS],
            cut_db: vec![0.0; BANDS],
            reference: 0.0,
            key_peak_db: -120.0,
            loss_db: 0.0,
        }
    }
    pub fn reset(&mut self) {
        self.gain.iter_mut().for_each(|g| g.fill(1.0));
        self.peak = 0.0;
        self.key_db.fill(-120.0);
        self.main_db.fill(-120.0);
        self.cut_db.fill(0.0);
        self.key_peak_db = -120.0;
        self.loss_db = 0.0;
    }

    fn add_up(&mut self, l: &[Complex<f32>], r: &[Complex<f32>]) {
        let mut run = 0.0f64;
        for (k, (l, r)) in l.iter().zip(r).enumerate() {
            run += (0.5 * (l.norm_sqr() + r.norm_sqr()) * self.scale2) as f64;
            self.sum[k + 1] = run;
        }
    }
    /// Power from the band's middle divided by `half` to the middle times `half`, tilt taken out.
    /// A sine reads as its peak level at any width.
    fn power(&self, b: usize, half: f32) -> f32 {
        let hz = self.hz[b];
        let bins = (self.sum.len() - 1) as f32;
        let (mut lo, mut hi) = (hz / half / self.bin_hz + 0.5, hz * half / self.bin_hz + 0.5);
        // The window smears a tone over about three bins, so an ear is never narrower.
        if hi - lo < 3.0 {
            let mid = 0.5 * (lo + hi);
            (lo, hi) = (mid - 1.5, mid + 1.5);
        }
        let (lo, hi) = (lo.clamp(0.0, bins), hi.clamp(0.0, bins));
        let at = |x: f32| {
            let i = (x as usize).min(self.sum.len() - 2);
            self.sum[i] + (self.sum[i + 1] - self.sum[i]) * (x - i as f32) as f64
        };
        ((at(hi) - at(lo)).max(0.0) / SPREAD) as f32 * self.tilt[b]
    }

    /// One frame of the sidechain: decides how far every band steps back.
    pub fn listen(&mut self, l: &[Complex<f32>], r: &[Complex<f32>], s: &Settings) {
        self.add_up(l, r);
        let ear = (0.5 * s.ear_oct()).exp2();
        let (mut loudest, mut in_range) = (0.0f32, 0.0f32);
        for b in 0..BANDS {
            let p = self.power(b, ear);
            loudest = loudest.max(p);
            // A cymbal above High limit must not raise the threshold for the kick. The meter
            // still sees the entire key, including signals outside the working range.
            if (s.low..=s.high).contains(&self.hz[b]) {
                in_range = in_range.max(p);
            }
            self.key_db[b] = fast_power_db(p + 1e-12).max(-120.0);
        }
        // Up in 5 ms, down over three seconds: a pause does not make a whisper count as loud.
        let t = if in_range > self.peak { 0.005 } else { 3.0 };
        self.peak += (in_range - self.peak) * (1.0 - (-self.hop_s / t).exp());
        self.key_peak_db = 10.0 * (loudest + 1e-12).log10();
        self.reference = if s.follow { (10.0 * (self.peak + 1e-12).log10()).max(-50.0) } else { 0.0 };
        let line = self.reference + s.thresh;
        // The labelled time is when nine tenths of the way are done.
        let pole = |ms: f32| 1.0 - (-2.303 * self.hop_s / (ms * 0.001)).exp();
        let (up, down) = (pole(s.attack), pole(s.release));
        for b in 0..BANDS {
            let t = 1.0 - ((self.key_db[b] - line) / KNEE).clamp(0.0, 1.0);
            let aim = s.depth * (1.0 - t * t) * seam(self.hz[b], s.low, s.high);
            let c = &mut self.cut_db[b];
            *c += (aim - *c) * if aim > *c { up } else { down };
        }
        let share = [1.0 - s.place.max(0.0), 1.0 + s.place.min(0.0)];
        for (gain, share) in self.gain.iter_mut().zip(share) {
            for b in 0..BANDS {
                let c = (self.cut_db[b.saturating_sub(1)] + 2.0 * self.cut_db[b] + self.cut_db[(b + 1).min(BANDS - 1)]) * 0.25;
                gain[b] = fast_db_to_lin(-c * share);
            }
        }
    }

    /// One frame of the sound.
    pub fn duck(&mut self, l: &mut [Complex<f32>], r: &mut [Complex<f32>]) {
        self.add_up(l, r);
        let half = (0.5f32 / 12.0).exp2();
        for b in 0..BANDS {
            self.main_db[b] = fast_power_db(self.power(b, half) + 1e-12).max(-120.0);
        }
        let before = self.sum[self.sum.len() - 1];
        let mut after = 0.0f64;
        for ((l, r), (b, t)) in l.iter_mut().zip(r.iter_mut()).zip(&self.map) {
            let at = |g: &[f32]| g[*b] + t * (g[b + 1] - g[*b]);
            let (gm, gs) = (at(&self.gain[0]), at(&self.gain[1]));
            let (m, s) = ((*l + *r) * (0.5 * gm), (*l - *r) * (0.5 * gs));
            (*l, *r) = (m + s, m - s);
            after += (0.5 * (l.norm_sqr() + r.norm_sqr()) * self.scale2) as f64;
        }
        self.loss_db = if before > 1e-10 { (10.0 * (before / after.max(1e-12)).log10()) as f32 } else { 0.0 };
    }

    /// Largest reduction in dB and its frequency.
    pub fn worst(&self) -> (f32, f32) {
        let (b, c) = self.cut_db.iter().enumerate().fold((0, 0.0f32), |a, (b, c)| if *c > a.1 { (b, *c) } else { a });
        (c, if c > 0.05 { band_hz(b) } else { 0.0 })
    }
}

/// 1 between the limits, falling to 0 over a sixth of an octave outside them.
fn seam(hz: f32, low: f32, high: f32) -> f32 {
    let lower = if low <= 20.5 { 1.0 } else { 1.0 - 8.7 * (low - hz) / low };
    let upper = if high >= 19_500.0 { 1.0 } else { 1.0 - 8.7 * (hz - high) / high };
    lower.min(upper).clamp(0.0, 1.0)
}
