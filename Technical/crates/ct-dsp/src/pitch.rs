//! Pitch detection and time-domain pitch and frequency shifting.

use crate::delay::DelayLine;
use crate::shape::halfband_allpass;
use crate::util::{Rng, flush, sin_turns};
use realfft::num_complex::Complex;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

/// Result of a [`Yin`] analysis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PitchEstimate {
    /// Fundamental frequency in Hz.
    pub hz: f32,
    /// Periodicity 0..1: above 0.85 is a clear pitch, noise stays below 0.6 or so.
    pub clarity: f32,
}

/// YIN fundamental frequency estimator.
///
/// Reference: A. de Cheveigné and H. Kawahara, "YIN, a fundamental frequency estimator for speech
/// and music" (JASA, 2002). The difference function is computed by FFT. The period is refined by
/// parabolic interpolation at up to 16 multiples of itself, which keeps high notes accurate.
pub struct Yin {
    sr: f32,
    window: usize,
    max_lag: usize,
    min_lag: usize,
    hop: usize,
    count: usize,
    filled: usize,
    threshold: f32,
    ring: Vec<f32>,
    pos: usize,
    frame: Vec<f32>,
    diff: Vec<f32>,
    norm: Vec<f32>,
    a: Vec<f32>,
    b: Vec<f32>,
    fa: Vec<Complex<f32>>,
    fb: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
    fwd: Arc<dyn RealToComplex<f32>>,
    inv: Arc<dyn ComplexToReal<f32>>,
    last: Option<PitchEstimate>,
}

impl Yin {
    /// Creates a detector for 60..1500 Hz at 48 kHz.
    pub fn new() -> Self {
        let mut p = RealFftPlanner::new();
        let (fwd, inv) = (p.plan_fft_forward(16), p.plan_fft_inverse(16));
        let mut y = Self {
            sr: 48000.0,
            window: 0,
            max_lag: 0,
            min_lag: 0,
            hop: 1,
            count: 0,
            filled: 0,
            threshold: 0.12,
            ring: Vec::new(),
            pos: 0,
            frame: Vec::new(),
            diff: Vec::new(),
            norm: Vec::new(),
            a: Vec::new(),
            b: Vec::new(),
            fa: Vec::new(),
            fb: Vec::new(),
            scratch: Vec::new(),
            fwd,
            inv,
            last: None,
        };
        y.prepare(48000.0, 60.0, 1500.0);
        y
    }
    /// Allocates for a pitch range. The analysis needs about two periods of `min_hz` of signal and
    /// runs every quarter period of `min_hz` (at least every 64 samples).
    pub fn prepare(&mut self, sample_rate: f32, min_hz: f32, max_hz: f32) {
        self.sr = sample_rate;
        self.max_lag = (sample_rate / min_hz.max(10.0)).ceil() as usize + 2;
        self.min_lag = ((sample_rate / max_hz).floor() as usize).max(2);
        self.window = self.max_lag;
        self.hop = (self.max_lag / 4).max(64);
        let total = self.window + self.max_lag + 2;
        let n = (total + self.window).next_power_of_two();
        let mut p = RealFftPlanner::new();
        self.fwd = p.plan_fft_forward(n);
        self.inv = p.plan_fft_inverse(n);
        self.ring = vec![0.0; total];
        self.frame = vec![0.0; total];
        self.diff = vec![0.0; self.max_lag + 2];
        self.norm = vec![0.0; self.max_lag + 2];
        self.a = vec![0.0; n];
        self.b = vec![0.0; n];
        self.fa = vec![Complex::default(); n / 2 + 1];
        self.fb = vec![Complex::default(); n / 2 + 1];
        let s = self.fwd.get_scratch_len().max(self.inv.get_scratch_len());
        self.scratch = vec![Complex::default(); s];
        self.reset();
    }
    /// Forgets the signal.
    pub fn reset(&mut self) {
        self.ring.fill(0.0);
        self.pos = 0;
        self.count = 0;
        self.filled = 0;
        self.last = None;
    }
    /// Voicing threshold on the normalised difference, 0.05 (strict) to 0.3 (lenient).
    pub fn set_threshold(&mut self, t: f32) {
        self.threshold = t.clamp(0.01, 0.9);
    }
    /// Samples of signal needed before the first estimate.
    pub fn latency(&self) -> usize {
        self.ring.len()
    }
    /// Latest estimate; `None` while unvoiced.
    pub fn estimate(&self) -> Option<PitchEstimate> {
        self.last
    }
    /// Feeds one sample. Returns `true` when a new analysis has been made; read it with
    /// [`estimate`](Self::estimate).
    #[inline]
    pub fn push(&mut self, x: f32) -> bool {
        self.ring[self.pos] = crate::util::flush32(x);
        self.pos = if self.pos + 1 == self.ring.len() {
            0
        } else {
            self.pos + 1
        };
        self.filled = (self.filled + 1).min(self.ring.len());
        self.count += 1;
        if self.count >= self.hop && self.filled == self.ring.len() {
            self.count = 0;
            self.last = self.analyse();
            true
        } else {
            false
        }
    }
    fn analyse(&mut self) -> Option<PitchEstimate> {
        let (w, total, n) = (self.window, self.ring.len(), self.a.len());
        for i in 0..total {
            let j = self.pos + i;
            self.frame[i] = self.ring[if j >= total { j - total } else { j }];
        }
        let power: f32 = self.frame.iter().map(|v| v * v).sum::<f32>() / total as f32;
        if power < 1e-9 {
            return None; // below -90 dB
        }
        // Correlation of the first `w` samples with the whole frame.
        self.a[..w].copy_from_slice(&self.frame[..w]);
        self.a[w..].fill(0.0);
        self.b[..total].copy_from_slice(&self.frame);
        self.b[total..].fill(0.0);
        let len = self.fwd.get_scratch_len();
        let _ = self
            .fwd
            .process_with_scratch(&mut self.a, &mut self.fa, &mut self.scratch[..len]);
        let _ = self
            .fwd
            .process_with_scratch(&mut self.b, &mut self.fb, &mut self.scratch[..len]);
        for (x, y) in self.fa.iter_mut().zip(&self.fb) {
            *x = x.conj() * y;
        }
        self.fa[0].im = 0.0;
        self.fa[n / 2].im = 0.0;
        let len = self.inv.get_scratch_len();
        let _ = self
            .inv
            .process_with_scratch(&mut self.fa, &mut self.a, &mut self.scratch[..len]);
        // d(t) = energy(0) + energy(t) - 2·corr(t), with a running energy.
        let e0: f64 = self.frame[..w].iter().map(|&v| v as f64 * v as f64).sum();
        let (mut et, mut sum) = (e0, 0.0f64);
        self.norm[0] = 1.0;
        for t in 0..self.diff.len() {
            let d = (e0 + et - 2.0 * self.a[t] as f64 / n as f64).max(0.0);
            self.diff[t] = d as f32;
            if t > 0 {
                sum += d;
                self.norm[t] = if sum > 0.0 {
                    (d * t as f64 / sum) as f32
                } else {
                    1.0
                };
            }
            let (out, new) = (self.frame[t] as f64, self.frame[t + w] as f64);
            et += new * new - out * out;
        }
        let mut t = self.min_lag;
        while t < self.max_lag && self.norm[t] >= self.threshold {
            t += 1;
        }
        if t >= self.max_lag {
            return None;
        }
        while t + 1 < self.max_lag && self.norm[t + 1] < self.norm[t] {
            t += 1;
        }
        let first = self.vertex(t);
        // Later multiples of the period divide the interpolation error, so follow them.
        let mut period = first;
        let mut m = 2;
        while m <= 16 {
            let guess = period * m as f32;
            let g = guess.round() as usize;
            let slack = 1 + (0.01 * first) as usize;
            // `vertex` reads one place beyond the search.
            if g + 2 >= self.max_lag || g + slack + 1 >= self.diff.len() {
                break;
            }
            let c = (g - slack..=g + slack)
                .min_by(|&a, &b| self.diff[a].total_cmp(&self.diff[b]))
                .unwrap_or(g);
            if self.norm[c] > 2.0 * self.threshold {
                break;
            }
            period = self.vertex(c) / m as f32;
            m *= 2;
        }
        Some(PitchEstimate {
            hz: self.sr / period,
            clarity: (1.0 - self.norm[t]).clamp(0.0, 1.0),
        })
    }
    /// Position of the parabola through a minimum of the difference function and its neighbours.
    fn vertex(&self, t: usize) -> f32 {
        let (a, b, c) = (self.diff[t - 1], self.diff[t], self.diff[t + 1]);
        let den = a - 2.0 * b + c;
        let off = if den > 0.0 { 0.5 * (a - c) / den } else { 0.0 };
        t as f32 + off.clamp(-1.0, 1.0)
    }
}

/// Low-latency time-domain pitch shifter with correlation-aligned splices.
///
/// A read head runs at the pitch ratio through a short delay. When it reaches the edge of the
/// window it jumps, crossfading to the position where the waveform matches best. Good for single notes
/// within an octave; chords and large shifts warble, for which use
/// [`crate::spectral::PhaseVocoder`].
#[derive(Clone, Debug)]
pub struct GrainShifter {
    line: DelayLine,
    ratio: f32,
    window: f32,
    fade: f32,
    head: f32,
    old: f32,
    mix: f32,
}

impl GrainShifter {
    /// Creates a shifter; call [`prepare`](Self::prepare) before use.
    pub fn new() -> Self {
        let mut s = Self {
            line: DelayLine::new(),
            ratio: 1.0,
            window: 0.0,
            fade: 1.0,
            head: 0.0,
            old: 0.0,
            mix: 1.0,
        };
        s.prepare(48000.0, 30.0);
        s
    }
    /// Allocates. `window_ms` 15..100: it should hold at least two periods of the lowest note
    /// (30 ms for 70 Hz). Longer splices less often but smears attacks and adds latency.
    pub fn prepare(&mut self, sample_rate: f32, window_ms: f32) {
        self.window = window_ms.clamp(5.0, 200.0) * 0.001 * sample_rate;
        self.fade = self.window * 0.25;
        self.line = DelayLine::with_capacity((self.window * 3.0) as usize + 16);
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.line.reset();
        self.head = 0.5 * self.window + Self::MIN;
        self.old = self.head;
        self.mix = 1.0;
    }
    const MIN: f32 = 4.0;
    /// Pitch ratio, 0.25..4. May change every sample.
    #[inline]
    pub fn set_ratio(&mut self, ratio: f32) {
        self.ratio = ratio.clamp(0.25, 4.0);
    }
    /// Average delay in samples. The actual delay wanders by half a window around it.
    pub fn latency(&self) -> usize {
        (0.5 * self.window + Self::MIN) as usize
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        self.line.push(x);
        let drift = 1.0 - self.ratio; // change of delay per sample
        self.head += drift;
        self.old = (self.old + drift).max(1.0);
        if self.mix < 1.0 {
            // Fade faster if the head approaches the edge quickly.
            self.mix = (self.mix + drift.abs().max(0.25) / self.fade).min(1.0);
        } else if self.head < Self::MIN + self.fade.min(self.window * 0.25) && drift < 0.0 {
            self.splice(true);
        } else if self.head > self.window + Self::MIN && drift > 0.0 {
            self.splice(false);
        }
        self.head = crate::util::limit(self.head, 1.0, self.line.max_delay() as f32 - 3.0);
        let new = self.line.read_cubic(self.head);
        if self.mix >= 1.0 {
            return new;
        }
        let old = self.line.read_cubic(self.old);
        // The splice is aligned, so both signals agree and a linear-sum fade keeps the level.
        let w = 0.5 - 0.5 * sin_turns(0.5 * self.mix + 0.25);
        old + w * (new - old)
    }
    /// Starts a crossfade to the best matching position away from the current one.
    fn splice(&mut self, later: bool) {
        let base = self.head as usize;
        let (lo, hi) = ((self.window * 0.15) as usize, (self.window * 0.75) as usize);
        let len = (self.fade as usize).max(16);
        let step = (len / 48).max(1); // compare about 48 points
        let score = |jump: usize| -> f32 {
            let at = if later {
                base + jump
            } else {
                base.saturating_sub(jump).max(1)
            };
            let (mut dot, mut e) = (0.0f32, 1e-9f32);
            let mut i = 0;
            while i < len {
                let (a, b) = (self.line.read(base + i), self.line.read(at + i));
                dot += a * b;
                e += b * b;
                i += step;
            }
            dot / e.sqrt()
        };
        // Coarse then fine search; ties go to the longest jump, which splices less often.
        let coarse = ((hi - lo) / 160).max(1);
        let mut best = (f32::MIN, hi);
        let mut j = hi;
        while j >= lo.max(1) {
            let s = score(j);
            if s > best.0 * if best.0 > 0.0 { 1.02 } else { 1.0 } + 1e-12 {
                best = (s, j);
            }
            if j < coarse {
                break;
            }
            j -= coarse;
        }
        let centre = best.1;
        let mut fine = (score(centre), centre);
        for j in centre.saturating_sub(coarse).max(1)..=centre + coarse {
            let s = score(j);
            if s > fine.0 {
                fine = (s, j);
            }
        }
        // Sub-sample refinement keeps the phase continuous, and so the pitch exact.
        let j = fine.1.max(2);
        let (a, b, c) = (score(j - 1), score(j), score(j + 1));
        let den = a - 2.0 * b + c;
        let frac = if den < 0.0 {
            (0.5 * (a - c) / den).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        let jump = j as f32 + frac;
        self.old = self.head;
        self.head = if later {
            self.head + jump
        } else {
            (self.head - jump).max(1.0)
        };
        self.mix = 0.0;
    }
}

/// Single-sideband frequency shifter (Bode shifter): moves all partials by the same number of Hz.
///
/// The quadrature pair is an elliptic halfband allpass design rotated by a quarter of the sample
/// rate (R. Ansari, "IIR Discrete-Time Hilbert Transformers", IEEE TASSP, 1987), redesigned for each
/// sample rate to work from 20 Hz up.
#[derive(Clone, Debug)]
pub struct FreqShifter {
    a: Vec<(f64, [f64; 4])>, // coefficient; x1, x2, y1, y2
    b: Vec<(f64, [f64; 4])>,
    delay: f64,
    phase: f64,
    inc: f64,
    sr: f64,
}

impl FreqShifter {
    /// Creates a shifter at 48 kHz with zero shift.
    pub fn new() -> Self {
        let mut f = Self {
            a: Vec::new(),
            b: Vec::new(),
            delay: 0.0,
            phase: 0.0,
            inc: 0.0,
            sr: 48000.0,
        };
        f.prepare(48000.0);
        f
    }
    /// Designs the allpasses for the sample rate.
    pub fn prepare(&mut self, sample_rate: f32) {
        let hz = self.inc * self.sr;
        self.sr = sample_rate as f64;
        self.inc = hz / self.sr;
        let n = if sample_rate < 60_000.0 {
            18
        } else if sample_rate < 120_000.0 {
            20
        } else {
            22
        };
        let c = halfband_allpass(n, 20.0 / self.sr);
        self.a = c.iter().step_by(2).map(|&c| (c, [0.0; 4])).collect();
        self.b = c
            .iter()
            .skip(1)
            .step_by(2)
            .map(|&c| (c, [0.0; 4]))
            .collect();
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.a
            .iter_mut()
            .chain(&mut self.b)
            .for_each(|s| s.1 = [0.0; 4]);
        self.delay = 0.0;
        self.phase = 0.0;
    }
    /// Shift in Hz; negative values move [`tick`](Self::tick) down.
    #[inline]
    pub fn set_shift(&mut self, hz: f32) {
        self.inc = hz as f64 / self.sr;
    }
    /// Splits a signal into two versions 90° apart (in-phase, quadrature).
    #[inline]
    pub fn quadrature(&mut self, x: f32) -> (f32, f32) {
        // Substituting z -> jz in the halfband turns (c + z^-2)/(1 + c·z^-2) into the form below.
        let run = |chain: &mut Vec<(f64, [f64; 4])>, x: f64| {
            chain.iter_mut().fold(x, |x, (c, s)| {
                let y = *c * (x + s[3]) - s[1];
                *s = [x, s[0], flush(y), s[2]];
                y
            })
        };
        let x = flush(x as f64);
        let i = run(&mut self.a, x);
        let d = std::mem::replace(&mut self.delay, x);
        let q = run(&mut self.b, d);
        (i as f32, q as f32)
    }
    /// Processes one sample and returns `(shifted by +shift, shifted by -shift)`.
    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        let (i, q) = self.quadrature(x);
        self.phase += self.inc;
        self.phase -= self.phase.floor();
        let p = self.phase as f32;
        let (c, s) = (sin_turns(p + 0.25), sin_turns(p));
        (i * c - q * s, i * c + q * s)
    }
}

/// Slow random pitch drift in cents, for humanising any of the shifters or oscillators.
#[derive(Clone, Debug)]
pub struct Drift {
    rng: Rng,
    y: [f64; 2],
    coef: f64,
    gain: f64,
}

impl Drift {
    /// Creates a drift source.
    pub fn new(seed: u64) -> Self {
        let mut d = Self {
            rng: Rng::new(seed),
            y: [0.0; 2],
            coef: 0.0,
            gain: 0.0,
        };
        d.prepare(48000.0, 1.0);
        d
    }
    /// Sets the sample rate and the bandwidth of the wander in Hz (0.2..5 is natural).
    pub fn prepare(&mut self, sample_rate: f32, hz: f32) {
        self.coef = -(-std::f64::consts::TAU * hz as f64 / sample_rate as f64).exp_m1();
        // Two equal one-poles pass a noise power of about a/4 (for small a); uniform noise has 1/3.
        self.gain = (12.0 / self.coef).sqrt();
        self.reset();
    }
    /// Returns to zero.
    pub fn reset(&mut self) {
        self.y = [0.0; 2];
    }
    /// Next value, standard deviation about 1. Multiply by the depth in cents.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        let x = self.rng.bipolar() as f64 * self.gain;
        self.y[0] += self.coef * (x - self.y[0]);
        self.y[1] = flush(self.y[1] + self.coef * (self.y[0] - self.y[1]));
        self.y[1] as f32
    }
}
