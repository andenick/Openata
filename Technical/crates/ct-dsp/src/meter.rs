//! Metering: loudness, true peak, RMS and crest factor, stereo correlation, third-octave spectrum.

use crate::dynamics::InterSample;
use crate::filter::{Biquad, BiquadCoeffs};
use crate::util::{flush, lin_to_db, sin_turns, time_coef};
use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};
use std::sync::Arc;

/// The two K-weighting stages of ITU-R BS.1770 for any sample rate.
///
/// The standard only lists 48 kHz coefficients; these come from the analogue parameters that
/// reproduce them (as used by libebur128 and pyloudnorm, both MIT; parameters only).
pub fn k_weighting(sample_rate: f32) -> [BiquadCoeffs; 2] {
    let sr = sample_rate as f64;
    let shelf = {
        let k = (std::f64::consts::PI * 1681.974450955533 / sr).tan();
        let q = 0.7071752369554196;
        let vh = 10f64.powf(3.999843853973347 / 20.0);
        let vb = vh.powf(0.4996667741545416);
        let a0 = 1.0 + k / q + k * k;
        BiquadCoeffs {
            b: [
                (vh + vb * k / q + k * k) / a0,
                2.0 * (k * k - vh) / a0,
                (vh - vb * k / q + k * k) / a0,
            ],
            a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        }
    };
    let highpass = {
        let k = (std::f64::consts::PI * 38.13547087602444 / sr).tan();
        let q = 0.5003270373238773;
        let a0 = 1.0 + k / q + k * k;
        BiquadCoeffs {
            b: [1.0, -2.0, 1.0],
            a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        }
    };
    [shelf, highpass]
}

const HIST_LO: f64 = -70.0;
const HIST_STEPS: f64 = 100.0; // bins per LU
const HIST_LEN: usize = 10_000; // up to +30 LUFS
const BLOCKS: usize = 300; // 10 ms sub-blocks in 3 s

/// Power histogram for gated averages over unlimited time in constant memory.
#[derive(Clone, Debug)]
struct Histogram {
    count: Vec<u32>,
    power: Vec<f64>,
}

impl Histogram {
    fn new() -> Self {
        Self {
            count: vec![0; HIST_LEN],
            power: vec![0.0; HIST_LEN],
        }
    }
    fn reset(&mut self) {
        self.count.fill(0);
        self.power.fill(0.0);
    }
    fn add(&mut self, power: f64) {
        let l = lufs(power);
        if l > HIST_LO {
            let i = (((l - HIST_LO) * HIST_STEPS) as usize).min(HIST_LEN - 1);
            self.count[i] = self.count[i].saturating_add(1);
            self.power[i] += power;
        }
    }
    /// Mean power of the bins from `from` up, and their count.
    fn mean(&self, from: usize) -> (f64, u64) {
        let n: u64 = self.count[from..].iter().map(|&c| c as u64).sum();
        (self.power[from..].iter().sum::<f64>() / n.max(1) as f64, n)
    }
    /// First bin above a gate `below` LU under the mean of all blocks.
    fn gate(&self, below: f64) -> Option<usize> {
        let (mean, n) = self.mean(0);
        (n > 0).then(|| {
            let g = (lufs(mean) - below - HIST_LO) * HIST_STEPS;
            (g.max(0.0) as usize).min(HIST_LEN - 1)
        })
    }
}

#[inline]
fn lufs(power: f64) -> f64 {
    -0.691 + 10.0 * power.max(1e-20).log10()
}

/// Loudness meter after ITU-R BS.1770-4 and EBU Tech 3341/3342: momentary (400 ms), short-term (3 s),
/// gated integrated loudness and loudness range, for mono or stereo.
///
/// Blocks are gated on the standard's 100 ms grid; momentary and short-term refresh every 10 ms.
/// Levels below measurement read -200.
#[derive(Clone, Debug)]
pub struct LoudnessMeter {
    filters: [[Biquad; 2]; 2],
    block: usize,
    count: usize,
    acc: f64,
    ring: Vec<f64>,
    pos: usize,
    filled: usize,
    momentary: f64,
    short: f64,
    max_momentary: f64,
    max_short: f64,
    blocks: Histogram,
    shorts: Histogram,
}

impl LoudnessMeter {
    /// Creates a meter at 48 kHz.
    pub fn new() -> Self {
        let mut m = Self {
            filters: std::array::from_fn(|_| std::array::from_fn(|_| Biquad::new())),
            block: 480,
            count: 0,
            acc: 0.0,
            ring: vec![0.0; BLOCKS],
            pos: 0,
            filled: 0,
            momentary: 0.0,
            short: 0.0,
            max_momentary: 0.0,
            max_short: 0.0,
            blocks: Histogram::new(),
            shorts: Histogram::new(),
        };
        m.prepare(48000.0);
        m
    }
    /// Sets the sample rate and resets.
    pub fn prepare(&mut self, sample_rate: f32) {
        let k = k_weighting(sample_rate);
        for ch in &mut self.filters {
            for (f, c) in ch.iter_mut().zip(k) {
                f.prepare(sample_rate);
                f.set(c);
            }
        }
        self.block = (sample_rate / 100.0).round().max(1.0) as usize;
        self.reset();
    }
    /// Starts a new measurement.
    pub fn reset(&mut self) {
        self.filters.iter_mut().flatten().for_each(|f| f.reset());
        self.ring.fill(0.0);
        (self.count, self.acc, self.pos, self.filled) = (0, 0.0, 0, 0);
        (
            self.momentary,
            self.short,
            self.max_momentary,
            self.max_short,
        ) = (0.0, 0.0, 0.0, 0.0);
        self.blocks.reset();
        self.shorts.reset();
    }
    /// Feeds one stereo sample.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) {
        for (x, ch) in [l, r].into_iter().zip(&mut self.filters) {
            let [a, b] = ch;
            let y = b.tick64(a.tick64(flush(x as f64)));
            self.acc += y * y;
        }
        self.count += 1;
        if self.count == self.block {
            self.finish_block();
        }
    }
    /// Feeds one mono sample (a single channel, so 3 LU below the same signal on two channels).
    #[inline]
    pub fn tick_mono(&mut self, x: f32) {
        self.tick(x, 0.0);
    }
    fn finish_block(&mut self) {
        self.ring[self.pos] = self.acc / self.block as f64;
        self.acc = 0.0;
        self.count = 0;
        self.pos = (self.pos + 1) % BLOCKS;
        self.filled += 1;
        let recent = |n: usize| -> f64 {
            (1..=n)
                .map(|i| self.ring[(self.pos + BLOCKS - i) % BLOCKS])
                .sum::<f64>()
                / n as f64
        };
        self.momentary = recent(40);
        self.short = recent(BLOCKS);
        self.max_momentary = self.max_momentary.max(self.momentary);
        self.max_short = self.max_short.max(self.short);
        if self.filled.is_multiple_of(10) {
            if self.filled >= 40 {
                self.blocks.add(self.momentary);
            }
            if self.filled >= BLOCKS {
                self.shorts.add(self.short);
            }
        }
    }
    /// Loudness of the last 400 ms in LUFS.
    pub fn momentary(&self) -> f32 {
        lufs(self.momentary) as f32
    }
    /// Loudness of the last 3 s in LUFS.
    pub fn short_term(&self) -> f32 {
        lufs(self.short) as f32
    }
    /// Highest momentary loudness since the reset.
    pub fn max_momentary(&self) -> f32 {
        lufs(self.max_momentary) as f32
    }
    /// Highest short-term loudness since the reset.
    pub fn max_short_term(&self) -> f32 {
        lufs(self.max_short) as f32
    }
    /// Integrated loudness in LUFS with absolute (-70) and relative (-10 LU) gates. `None` until a
    /// block passes. Scans a 10,000-entry table: call it at display rate.
    pub fn integrated(&self) -> Option<f32> {
        let g = self.blocks.gate(10.0)?;
        let (mean, n) = self.blocks.mean(g);
        (n > 0).then(|| lufs(mean) as f32)
    }
    /// Loudness range in LU (EBU Tech 3342), or 0 before 3 s have passed. Call it at display rate.
    pub fn range(&self) -> f32 {
        let Some(g) = self.shorts.gate(20.0) else {
            return 0.0;
        };
        let n: u64 = self.shorts.count[g..].iter().map(|&c| c as u64).sum();
        if n == 0 {
            return 0.0;
        }
        let at = |q: f64| {
            let want = ((n - 1) as f64 * q).round() as u64;
            let mut seen = 0;
            for (i, &c) in self.shorts.count[g..].iter().enumerate() {
                seen += c as u64;
                if seen > want {
                    return i as f32 / HIST_STEPS as f32;
                }
            }
            0.0
        };
        at(0.95) - at(0.10)
    }
}

/// True-peak meter with 4x interpolation, in the manner of ITU-R BS.1770-4 Annex 2.
///
/// Reads up to 0.5 dB low for tones close to 20 kHz at 48 kHz, inherent in 4x.
#[derive(Clone, Debug)]
pub struct TruePeak {
    isp: InterSample<12>,
    max: f32,
}

impl TruePeak {
    /// Creates a meter.
    pub fn new() -> Self {
        Self {
            isp: InterSample::new(4, 4.5),
            max: 0.0,
        }
    }
    /// Present for uniformity: the interpolator does not depend on the sample rate.
    pub fn prepare(&mut self, _sample_rate: f32) {
        self.reset();
    }
    /// Clears the held maximum.
    pub fn reset(&mut self) {
        self.isp.reset();
        self.max = 0.0;
    }
    /// Feeds one sample; returns the linear true peak around the sample six ticks ago.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let p = self.isp.tick(crate::util::flush32(x));
        self.max = self.max.max(p);
        p
    }
    /// Highest value since the reset, in dBTP.
    pub fn max_db(&self) -> f32 {
        lin_to_db(self.max)
    }
}

const LEVEL_BLOCKS: usize = 30;

/// Peak, RMS and crest factor over a sliding 300 ms window, refreshed every 10 ms.
#[derive(Clone, Debug)]
pub struct LevelMeter {
    block: usize,
    count: usize,
    acc: f64,
    top: f32,
    ring: [(f64, f32); LEVEL_BLOCKS],
    pos: usize,
    power: f64,
    peak: f32,
}

impl LevelMeter {
    /// Creates a meter at 48 kHz.
    pub fn new() -> Self {
        Self {
            block: 480,
            count: 0,
            acc: 0.0,
            top: 0.0,
            ring: [(0.0, 0.0); LEVEL_BLOCKS],
            pos: 0,
            power: 0.0,
            peak: 0.0,
        }
    }
    /// Sets the sample rate and resets.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.block = (sample_rate / 100.0).round().max(1.0) as usize;
        self.reset();
    }
    /// Clears the meter.
    pub fn reset(&mut self) {
        *self = Self {
            block: self.block,
            ..Self::new()
        };
    }
    /// Feeds one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) {
        self.acc += flush(x as f64).powi(2);
        self.top = self.top.max(x.abs());
        self.count += 1;
        if self.count == self.block {
            self.ring[self.pos] = (self.acc / self.block as f64, self.top);
            self.pos = (self.pos + 1) % LEVEL_BLOCKS;
            (self.acc, self.top, self.count) = (0.0, 0.0, 0);
            self.power = self.ring.iter().map(|r| r.0).sum::<f64>() / LEVEL_BLOCKS as f64;
            self.peak = self.ring.iter().fold(0.0, |a, r| a.max(r.1));
        }
    }
    /// RMS level in dB (a full-scale sine reads -3.01).
    pub fn rms_db(&self) -> f32 {
        lin_to_db(self.power.sqrt() as f32)
    }
    /// Sample peak in dB.
    pub fn peak_db(&self) -> f32 {
        lin_to_db(self.peak)
    }
    /// Peak minus RMS in dB (3.01 for a sine, 0 for a square, 0 for silence).
    pub fn crest_db(&self) -> f32 {
        self.peak_db() - self.rms_db()
    }
}

/// Stereo correlation: 1 = mono, 0 = unrelated, -1 = opposite polarity.
#[derive(Clone, Debug)]
pub struct Correlation {
    coef: f64,
    ll: f64,
    rr: f64,
    lr: f64,
}

impl Correlation {
    /// Creates a meter at 48 kHz with a 300 ms time constant.
    pub fn new() -> Self {
        let mut c = Self {
            coef: 0.0,
            ll: 0.0,
            rr: 0.0,
            lr: 0.0,
        };
        c.prepare(48000.0, 300.0);
        c
    }
    /// Sets the sample rate and averaging time constant.
    pub fn prepare(&mut self, sample_rate: f32, ms: f32) {
        self.coef = time_coef(ms, sample_rate);
        self.reset();
    }
    /// Clears the averages.
    pub fn reset(&mut self) {
        (self.ll, self.rr, self.lr) = (0.0, 0.0, 0.0);
    }
    /// Feeds one stereo sample.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) {
        let (l, r) = (l as f64, r as f64);
        self.ll = flush(self.ll + self.coef * (l * l - self.ll));
        self.rr = flush(self.rr + self.coef * (r * r - self.rr));
        self.lr = flush(self.lr + self.coef * (l * r - self.lr));
    }
    /// Correlation in -1..1; 0 for silence.
    pub fn value(&self) -> f32 {
        let d = (self.ll * self.rr).sqrt();
        if d < 1e-12 {
            0.0
        } else {
            (self.lr / d).clamp(-1.0, 1.0) as f32
        }
    }
}

/// Averaged third-octave band levels, 20 Hz to 20 kHz: a compact description of tonal balance.
///
/// Bands follow the base-ten centres of IEC 61260 and are summed from an FFT with at most 3 Hz per
/// bin, so the lowest three bands leak into each other by a few dB for pure tones.
///
/// The work of one frame is spread over the next 400 samples, so that no single audio block pays for
/// it all; [`levels_db`](Self::levels_db) includes the frame after that.
pub struct ThirdOctave {
    sr: f32,
    n: usize,
    ring: Vec<f32>,
    pos: usize,
    count: usize,
    window: Vec<f32>,
    /// Position of the oldest sample of the frame in work, and the next step to do.
    from: usize,
    step: usize,
    /// Even and odd samples of the frame, their spectra, and the power of the whole.
    half: [Vec<f32>; 2],
    spec: [Vec<Complex<f32>>; 2],
    twiddle: Vec<Complex<f32>>,
    power: Vec<f32>,
    scratch: Vec<Complex<f32>>,
    fft: Arc<dyn RealToComplex<f32>>,
    sums: [f64; Self::BANDS],
    frames: u64,
}

/// Steps in which [`ThirdOctave`] works off one frame, one every 64 samples.
const STEPS: usize = 7;

impl ThirdOctave {
    /// Number of bands.
    pub const BANDS: usize = 31;
    /// Creates a meter at 48 kHz.
    pub fn new() -> Self {
        let mut t = Self {
            sr: 48000.0,
            n: 0,
            ring: Vec::new(),
            pos: 0,
            count: 0,
            window: Vec::new(),
            from: 0,
            step: STEPS,
            half: [Vec::new(), Vec::new()],
            spec: [Vec::new(), Vec::new()],
            twiddle: Vec::new(),
            power: Vec::new(),
            scratch: Vec::new(),
            fft: RealFftPlanner::new().plan_fft_forward(16),
            sums: [0.0; Self::BANDS],
            frames: 0,
        };
        t.prepare(48000.0);
        t
    }
    /// Allocates and resets.
    pub fn prepare(&mut self, sample_rate: f32) {
        let n = ((sample_rate / 3.0) as usize).next_power_of_two();
        self.sr = sample_rate;
        self.n = n;
        self.window = (0..n)
            .map(|i| 0.5 - 0.5 * sin_turns(i as f32 / n as f32 + 0.25))
            .collect();
        self.fft = RealFftPlanner::new().plan_fft_forward(n / 2);
        self.ring = vec![0.0; n];
        self.half = [vec![0.0; n / 2], vec![0.0; n / 2]];
        self.spec = [(); 2].map(|_| vec![Complex::default(); n / 4 + 1]);
        self.twiddle = (0..=n / 4)
            .map(|k| {
                let turn = k as f32 / n as f32;
                Complex::new(sin_turns(turn + 0.25), -sin_turns(turn))
            })
            .collect();
        self.power = vec![0.0; n / 2 + 1];
        self.scratch = vec![Complex::default(); self.fft.get_scratch_len()];
        self.reset();
    }
    /// Starts a new average.
    pub fn reset(&mut self) {
        self.ring.fill(0.0);
        (self.pos, self.count, self.frames, self.step) = (0, 0, 0, STEPS);
        self.sums = [0.0; Self::BANDS];
    }
    /// Centre frequency of a band (exact base-ten value, e.g. 1995.3 for "2 kHz").
    pub fn center_hz(band: usize) -> f32 {
        10f32.powf((band as f32 + 13.0) / 10.0)
    }
    /// Feeds one sample. An FFT runs on every half window once the first is full.
    #[inline]
    pub fn tick(&mut self, x: f32) {
        self.ring[self.pos] = crate::util::flush32(x);
        self.pos = (self.pos + 1) & (self.n - 1);
        self.count += 1;
        if self.count == self.n {
            self.count = self.n / 2;
            (self.from, self.step) = (self.pos, 0);
        }
        if self.step < STEPS && self.count & 63 == 0 {
            self.work(self.step);
            self.step += 1;
        }
    }
    fn work(&mut self, step: usize) {
        let n = self.n;
        match step {
            // Oldest samples first, before new ones overwrite them.
            0 | 1 => {
                let [even, odd] = &mut self.half;
                for i in step * n / 4..(step + 1) * n / 4 {
                    let at = |i: usize| self.ring[(self.from + i) & (n - 1)] * self.window[i];
                    (even[i], odd[i]) = (at(2 * i), at(2 * i + 1));
                }
            }
            2 | 3 => {
                let k = step - 2;
                let _ = self.fft.process_with_scratch(
                    &mut self.half[k],
                    &mut self.spec[k],
                    &mut self.scratch,
                );
            }
            // Join the halves: X[k] = E + W·O and X[n/2 - k] = conj(E - W·O).
            4 => {
                let [even, odd] = &self.spec;
                for k in 0..=n / 4 {
                    let turned = odd[k] * self.twiddle[k];
                    self.power[k] = (even[k] + turned).norm_sqr();
                    self.power[n / 2 - k] = (even[k] - turned).norm_sqr();
                }
            }
            // The top three bands hold as many bins as all others.
            5 => self.add_bands(0..Self::BANDS - 3),
            _ => {
                self.add_bands(Self::BANDS - 3..Self::BANDS);
                self.frames += 1;
            }
        }
    }
    fn add_bands(&mut self, bands: std::ops::Range<usize>) {
        let n = self.n;
        // One-sided power; the Hann window has a mean square of 3/8.
        let k = 2.0 / (0.375 * (n as f64) * (n as f64));
        let bin = self.sr as f64 / n as f64;
        let edge = 10f64.powf(0.05);
        for b in bands {
            let f = Self::center_hz(b) as f64;
            let (lo, hi) = (f / edge / bin, (f * edge / bin).min(n as f64 / 2.0));
            if lo >= hi {
                continue; // above the Nyquist frequency
            }
            let (first, last) = ((lo + 0.5) as usize, (hi + 0.5) as usize);
            // Bins count by the share of their width that lies inside the band.
            let whole: f64 = self.power[first..=last].iter().map(|p| *p as f64).sum();
            let below = (lo + 0.5 - first as f64) * self.power[first] as f64;
            let above = (last as f64 + 0.5 - hi) * self.power[last] as f64;
            self.sums[b] += k * (whole - below - above);
        }
    }
    /// Average RMS level of each band in dB since the reset (a full-scale sine reads -3.01).
    pub fn levels_db(&self) -> [f32; Self::BANDS] {
        let n = self.frames.max(1) as f64;
        self.sums
            .map(|s| (10.0 * (s / n).max(1e-20).log10()) as f32)
    }
}
