//! Spots what sticks out of a spectrum and decides how far to push it back.
//!
//! Everything happens on 240 bands, 24 per octave, and never on single FFT bins. A band is compared
//! with the octave on either side of it, itself left out, so that a lone peak is seen at its full
//! height. The comparison is a fourth-power mean, which follows the peaks of a harmonic sound and not the
//! gaps between them: an even row of overtones is no resonance.
//!
//! Two ears listen at each band, one as wide as Sharpness says and one a third of that. The wide one
//! notices a honk, the narrow one a whistle that the wide one would dilute among its neighbours.

use ct_dsp::util::{fast_db_to_lin, fast_exp2, fast_power_db};

pub const BANDS: usize = 240;
const PER_OCT: f32 = 24.0;
/// Neighbourhood on each side, in bands.
const AROUND: usize = 24;
/// Width of the second ear, as a share of the first.
const NARROW: f32 = 0.35;
/// The fourth-power mean of music lies about this far above its plain mean. Adding it back makes
/// Selectivity mean decibels above the average surroundings.
const PEAKY: f32 = 2.0;

pub fn band_hz(b: usize) -> f32 {
    20.0 * (b as f32 / PER_OCT).exp2()
}

#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    pub depth: f32,
    pub sharp: f32,
    pub select: f32,
    pub recovery: f32,
    pub focus: f32,
    pub width: f32,
}
impl Settings {
    /// Width of one band's ear, in octaves: a third at 0 %, a sixteenth at 100 %.
    pub fn ear_oct(&self) -> f32 {
        0.36 * 0.17f32.powf(self.sharp)
    }
    /// Share of Depth allowed at a frequency: 1 in the focus range, falling over half an octave.
    pub fn allowed(&self, hz: f32) -> f32 {
        let out = (hz / self.focus).log2().abs() - 0.5 * self.width;
        let t = (0.5 - out / 0.6).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

pub struct Spotter {
    bin_hz: f32,
    hop_s: f32,
    /// Bins an FFT window resolves, for the confidence margin.
    frame_s: f32,
    scale2: f32,
    set: Option<Settings>,
    /// Power summed up to each bin edge.
    sum: Vec<f64>,
    ears: [Ear; 2],
    /// Fourth powers of the levels.
    fourths: Vec<f64>,
    hz: Vec<f32>,
    tilt: Vec<f32>,
    gain: Vec<f32>,
    /// For each bin, the band below it and how far it is towards the next.
    map: Vec<(usize, f32)>,
    pub level_db: Vec<f32>,
    pub cut_db: Vec<f32>,
    pub limit_db: Vec<f32>,
}

type Bin = ct_dsp::Complex<f32>;

/// Share of one side's neighbourhood that lies outside the audible range.
fn sides_short(b: usize, reach: usize) -> f32 {
    (reach.saturating_sub(b) + (b + reach + 1).saturating_sub(BANDS)) as f32 / reach as f32
}

/// Sum in four lanes, which the compiler can do side by side.
fn add_up(x: &[f64]) -> f64 {
    let (fours, rest) = x.as_chunks::<4>();
    let sum = fours.iter().fold([0.0; 4], |a: [f64; 4], v| std::array::from_fn(|i| a[i] + v[i]));
    sum.iter().chain(rest).sum()
}

struct Ear {
    span: Vec<(f32, f32)>,
    /// Smoothed level, with music's usual tilt taken out.
    power: Vec<f32>,
    margin: Vec<f32>,
    over: Vec<f32>,
}
impl Ear {
    fn new() -> Self {
        Self { span: vec![(0.0, 0.0); BANDS], power: vec![0.0; BANDS], margin: vec![0.0; BANDS], over: vec![0.0; BANDS] }
    }
}

impl Spotter {
    pub fn new(sr: f32, size: usize, hop: usize, amplitude_scale: f32) -> Self {
        let bin_hz = sr / size as f32;
        let bins = size / 2 + 1;
        let map = (0..bins)
            .map(|k| {
                let b = ((k as f32 * bin_hz).max(1.0) / 20.0).log2() * PER_OCT;
                let b = b.clamp(0.0, (BANDS - 1) as f32 - 1e-3);
                (b as usize, b.fract())
            })
            .collect();
        Self {
            bin_hz,
            hop_s: hop as f32 / sr,
            frame_s: size as f32 / sr,
            scale2: amplitude_scale * amplitude_scale,
            set: None,
            sum: vec![0.0; bins + 1],
            ears: std::array::from_fn(|_| Ear::new()),
            fourths: vec![0.0; BANDS],
            hz: (0..BANDS).map(band_hz).collect(),
            tilt: (0..BANDS).map(|b| (band_hz(b) * 0.001).powf(1.5)).collect(),
            gain: vec![1.0; BANDS],
            map,
            level_db: vec![-120.0; BANDS],
            cut_db: vec![0.0; BANDS],
            limit_db: vec![0.0; BANDS],
        }
    }
    pub fn reset(&mut self) {
        self.ears.iter_mut().for_each(|e| e.power.fill(0.0));
        self.gain.fill(1.0);
        self.level_db.fill(-120.0);
        self.cut_db.fill(0.0);
        self.set = None;
    }
    fn memory_s(s: &Settings) -> f32 {
        (s.recovery * 0.001 * 0.35).clamp(0.012, 0.09)
    }
    fn prepare_bands(&mut self, s: &Settings) {
        let bins = (self.sum.len() - 1) as f32;
        for (ear, width) in self.ears.iter_mut().zip([1.0, NARROW]) {
            let half = (0.5 * width * s.ear_oct()).exp2();
            for b in 0..BANDS {
                let hz = band_hz(b);
                let (mut lo, mut hi) = (hz / half / self.bin_hz + 0.5, hz * half / self.bin_hz + 0.5);
                // The window smears a tone over about two bins, so an ear is never narrower.
                if hi - lo < 2.0 {
                    let mid = 0.5 * (lo + hi);
                    (lo, hi) = (mid - 1.0, mid + 1.0);
                }
                ear.span[b] = (lo.clamp(0.0, bins), hi.clamp(0.0, bins));
                // Noise fluctuates by 4.3 dB / sqrt(n) when n independent values are averaged.
                // Asking a peak to clear that as well keeps chance from being taken for resonance,
                // which is what musical noise is.
                let n = ((hi - lo) * 0.67).max(1.0) * (1.0 + 2.0 * Self::memory_s(s) / (0.4 * self.frame_s));
                ear.margin[b] = 1.2 * 4.34 / n.sqrt();
            }
        }
        for b in 0..BANDS {
            self.limit_db[b] = s.depth * s.allowed(band_hz(b));
        }
    }
    pub fn analyse(&mut self, l: &[Bin], r: &[Bin], place: usize, s: &Settings) {
        if self.set != Some(*s) {
            self.set = Some(*s);
            self.prepare_bands(s);
        }
        let mut total = 0.0f64;
        for k in 0..l.len() {
            let p = match place {
                1 => 0.25 * (l[k] + r[k]).norm_sqr(),
                2 => 0.25 * (l[k] - r[k]).norm_sqr(),
                _ => 0.5 * (l[k].norm_sqr() + r[k].norm_sqr()),
            };
            total += (p * self.scale2) as f64;
            self.sum[k + 1] = total;
        }
        let sum = &self.sum;
        let at = |x: f32| {
            let i = (x as usize).min(sum.len() - 2);
            sum[i] + (sum[i + 1] - sum[i]) * (x - i as f32) as f64
        };
        let keep = (-self.hop_s / Self::memory_s(s)).exp();
        for (ear, width) in self.ears.iter_mut().zip([1.0, NARROW]) {
            let mut loudest = 0.0f32;
            for b in 0..BANDS {
                let (lo, hi) = ear.span[b];
                let p = if hi > lo + 0.1 { ((at(hi) - at(lo)) / (hi - lo) as f64) as f32 } else { 0.0 };
                // Music falls by about 4.5 dB per octave; levelling that first makes both sides equal.
                let p = p * self.tilt[b];
                ear.power[b] = p + (ear.power[b] - p) * keep;
                loudest = loudest.max(ear.power[b]);
                self.fourths[b] = (ear.power[b] as f64).powi(4);
            }
            // Nothing is judged against near-silence.
            let floor = (loudest * 1e-5).max(1e-10);
            let gap = ((0.8 * width * s.ear_oct() * PER_OCT) as usize).max(2);
            for b in 0..BANDS {
                // At low frequencies the FFT itself smears a peak over many bands.
                let smear = (1.5 * self.bin_hz / self.hz[b] * PER_OCT / std::f32::consts::LN_2) as usize;
                let gap = gap.max(smear).min(AROUND * 2);
                let reach = AROUND.max(gap + 12);
                // Added up afresh each time: a running sum of such high powers would drown quiet
                // parts of the spectrum in the rounding error of loud ones.
                let sides = [b.saturating_sub(reach)..b.saturating_sub(gap), (b + gap + 1).min(BANDS)..(b + reach + 1).min(BANDS)];
                let count = (sides[0].len() + sides[1].len()).max(1) as f64;
                let sum: f64 = sides.into_iter().map(|s| add_up(&self.fourths[s])).sum();
                let around = (sum / count).sqrt().sqrt() as f32;
                // At the ends one side runs out, and a mere slope would look like a peak.
                let missing = sides_short(b, reach);
                ear.over[b] = fast_power_db((ear.power[b] + 1e-20) / around.max(floor)) + PEAKY - s.select - ear.margin[b] - 4.0 * missing;
            }
        }
        let attack = 1.0 - (-self.hop_s / (0.12 * s.recovery * 0.001).max(0.004)).exp();
        let release = 1.0 - (-self.hop_s / (s.recovery * 0.001)).exp();
        for b in 0..BANDS {
            let over = self.ears[0].over[b].max(self.ears[1].over[b]);
            let d = self.limit_db[b];
            // Slope 2 at first, bending until Depth is the most there is.
            let aim = if over > 0.0 && d > 0.01 { d * (1.0 - fast_exp2(-2.0 * std::f32::consts::LOG2_E * over / d)) } else { 0.0 };
            let c = &mut self.cut_db[b];
            *c += (aim - *c) * if aim > *c { attack } else { release };
            self.level_db[b] = fast_power_db(self.ears[1].power[b] / self.tilt[b] + 1e-12).max(-120.0);
        }
        // Neighbouring gains never differ by a step.
        let mut last = self.cut_db[0];
        for b in 0..BANDS {
            let next = self.cut_db[(b + 1).min(BANDS - 1)];
            let g = 0.25 * last + 0.5 * self.cut_db[b] + 0.25 * next;
            last = self.cut_db[b];
            self.gain[b] = fast_db_to_lin(-g);
        }
    }
    pub fn apply(&self, l: &mut [Bin], r: &mut [Bin], place: usize) {
        for ((l, r), (b, t)) in l.iter_mut().zip(r).zip(&self.map) {
            let g = self.gain[*b] + t * (self.gain[b + 1] - self.gain[*b]);
            match place {
                1 | 2 => {
                    let (m, d) = ((*l + *r) * 0.5, (*l - *r) * 0.5);
                    let (m, d) = if place == 1 { (m * g, d) } else { (m, d * g) };
                    (*l, *r) = (m + d, m - d);
                }
                _ => (*l, *r) = (*l * g, *r * g),
            }
        }
    }
    /// Largest reduction in dB and its frequency.
    pub fn worst(&self) -> (f32, f32) {
        let (b, c) = self.cut_db.iter().enumerate().fold((0, 0.0f32), |a, (b, c)| if *c > a.1 { (b, *c) } else { a });
        (c, if c > 0.05 { band_hz(b) } else { 0.0 })
    }
    /// Average over the bands that may be reduced at all.
    pub fn mean_cut(&self) -> f32 {
        let (mut sum, mut n) = (0.0, 0.0);
        for (c, l) in self.cut_db.iter().zip(&self.limit_db) {
            if *l > 0.5 {
                sum += c;
                n += 1.0;
            }
        }
        sum / f32::max(n, 1.0)
    }
}
