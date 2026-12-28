use super::{Svf, SvfMode, warp, warp_probe};
use crate::util::{db_to_lin, flush};
use realfft::num_complex::Complex;
use std::f32::consts::FRAC_1_SQRT_2;

/// Two-band Linkwitz-Riley crossover, 24 dB/oct. `low + high` is a second-order allpass, so the
/// bands sum to a flat magnitude. Reference: S. Linkwitz, "Active Crossover Networks for
/// Noncoincident Drivers" (JAES, 1976).
#[derive(Clone, Debug)]
pub struct LinkwitzRiley4 {
    first: Svf,
    low: Svf,
    high: Svf,
}

impl LinkwitzRiley4 {
    /// Creates a 1 kHz crossover at 48 kHz.
    pub fn new() -> Self {
        let mut c = Self {
            first: Svf::new(),
            low: Svf::new(),
            high: Svf::new(),
        };
        c.set_freq(1000.0);
        c
    }
    /// Sets the sample rate and clears state. Call [`set_freq`](Self::set_freq) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.first.prepare(sample_rate);
        self.low.prepare(sample_rate);
        self.high.prepare(sample_rate);
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.first.reset();
        self.low.reset();
        self.high.reset();
    }
    /// Sets the crossover frequency (each band is -6 dB there).
    pub fn set_freq(&mut self, freq: f32) {
        self.first.set(SvfMode::Lowpass, freq, FRAC_1_SQRT_2, 0.0);
        self.low.set(SvfMode::Lowpass, freq, FRAC_1_SQRT_2, 0.0);
        self.high.set(SvfMode::Highpass, freq, FRAC_1_SQRT_2, 0.0);
    }
    /// Returns `(low, high)`.
    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        let o = self.first.tick_multi(x);
        (self.low.tick(o.lp), self.high.tick(o.hp))
    }
    /// Gains `(low, high)` at `freq`.
    pub fn magnitude_at(&self, freq: f32) -> (f32, f32) {
        (
            self.low.magnitude_at(freq).powi(2),
            self.high.magnitude_at(freq).powi(2),
        )
    }
}

/// Splits a signal into 1 to 8 bands with fourth-order Linkwitz-Riley filters.
///
/// Each band also passes through the allpasses of the higher splits, so the sum of all bands has an
/// exactly flat magnitude for any number of bands.
#[derive(Clone, Debug)]
pub struct Crossover {
    split: [LinkwitzRiley4; Self::MAX_BANDS - 1],
    align: [[Svf; Self::MAX_BANDS - 1]; Self::MAX_BANDS - 1], // [band][later split]
    bands: usize,
}

impl Crossover {
    /// Largest number of bands.
    pub const MAX_BANDS: usize = 8;
    /// Creates a single full-range band.
    pub fn new() -> Self {
        Self {
            split: std::array::from_fn(|_| LinkwitzRiley4::new()),
            align: std::array::from_fn(|_| std::array::from_fn(|_| Svf::new())),
            bands: 1,
        }
    }
    /// Sets the sample rate and the split frequencies (n frequencies give n + 1 bands).
    pub fn prepare(&mut self, sample_rate: f32, freqs: &[f32]) {
        self.split.iter_mut().for_each(|s| s.prepare(sample_rate));
        self.align
            .iter_mut()
            .flatten()
            .for_each(|s| s.prepare(sample_rate));
        self.set_freqs(freqs);
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.split.iter_mut().for_each(|s| s.reset());
        self.align.iter_mut().flatten().for_each(|s| s.reset());
    }
    /// Changes the split frequencies, ascending. A frequency below its predecessor is raised to it.
    pub fn set_freqs(&mut self, freqs: &[f32]) {
        let n = freqs.len().min(Self::MAX_BANDS - 1);
        let mut last = 0.0f32;
        for (i, &f) in freqs.iter().take(n).enumerate() {
            let f = f.max(last);
            last = f;
            self.split[i].set_freq(f);
            for band in 0..i {
                self.align[band][i].set(SvfMode::Allpass, f, FRAC_1_SQRT_2, 0.0);
            }
        }
        self.bands = n + 1;
    }
    /// Number of bands.
    pub fn bands(&self) -> usize {
        self.bands
    }
    /// Splits one sample. Entries beyond [`bands`](Self::bands) are zero.
    #[inline]
    pub fn tick(&mut self, x: f32) -> [f32; Self::MAX_BANDS] {
        let mut out = [0.0; Self::MAX_BANDS];
        let mut rest = x;
        for i in 0..self.bands - 1 {
            let (mut low, high) = self.split[i].tick(rest);
            for ap in &mut self.align[i][i + 1..self.bands - 1] {
                low = ap.tick(low);
            }
            out[i] = low;
            rest = high;
        }
        out[self.bands - 1] = rest;
        out
    }
    /// Linear gain of `band` at `freq`.
    pub fn magnitude_at(&self, band: usize, freq: f32) -> f32 {
        if band >= self.bands {
            return 0.0;
        }
        let mut g = 1.0;
        for (i, s) in self.split[..self.bands - 1].iter().enumerate() {
            let (l, h) = s.magnitude_at(freq);
            if i < band {
                g *= h;
            } else if i == band {
                g *= l;
            }
        }
        g
    }
}

/// First-order tilt: raises one side of the pivot and lowers the other by the same amount.
#[derive(Clone, Debug)]
pub struct TiltEq {
    sr: f64,
    pivot: f32,
    tilt_db: f32,
    pole: f64,
    coef: f64,
    lo: f64,
    hi: f64,
    s: f64,
}

impl TiltEq {
    /// Creates a flat filter with a 1 kHz pivot at 48 kHz.
    pub fn new() -> Self {
        let mut t = Self {
            sr: 48000.0,
            pivot: 1000.0,
            tilt_db: 0.0,
            pole: 0.0,
            coef: 0.0,
            lo: 1.0,
            hi: 1.0,
            s: 0.0,
        };
        t.set(1000.0, 0.0);
        t
    }
    /// Sets the sample rate, keeping the curve.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate as f64;
        self.set(self.pivot, self.tilt_db);
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.s = 0.0;
    }
    /// Pivot frequency (always 0 dB) and tilt: highs move by `+tilt_db`, lows by `-tilt_db`.
    pub fn set(&mut self, pivot: f32, tilt_db: f32) {
        (self.pivot, self.tilt_db) = (pivot, tilt_db);
        let a = db_to_lin(tilt_db.clamp(-40.0, 40.0)) as f64;
        // H(s) = (1/a)·(1 + a·s)/(1 + s/a): 1/a at DC, 1 at the pivot, a at infinity.
        self.pole = warp(pivot, self.sr) * a;
        self.coef = self.pole / (1.0 + self.pole);
        self.lo = 1.0 / a;
        self.hi = a;
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let x = x as f64;
        let v = (x - self.s) * self.coef;
        let lp = v + self.s;
        self.s = flush(lp + v);
        (self.lo * lp + self.hi * (x - lp)) as f32
    }
    /// Linear gain at `freq`.
    pub fn magnitude_at(&self, freq: f32) -> f32 {
        let s = Complex::new(0.0, warp_probe(freq, self.sr) / self.pole);
        ((s * self.hi + self.lo) / (s + 1.0)).norm() as f32
    }
}
