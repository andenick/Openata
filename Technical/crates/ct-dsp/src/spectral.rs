//! Short-time Fourier processing: STFT with a per-frame closure, phase vocoder, freeze, analyser.
//!
//! Every type here runs its FFT inside a single `tick` once per hop, so CPU load is bursty.

use crate::util::{Rng, fast_power_db, sin_turns};
use realfft::num_complex::Complex;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::f32::consts::TAU;
use std::sync::Arc;

type C32 = Complex<f32>;

/// Periodic Hann window.
fn hann(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| 0.5 - 0.5 * sin_turns(i as f32 / n as f32 + 0.25))
        .collect()
}

struct Fft {
    fwd: Arc<dyn RealToComplex<f32>>,
    inv: Arc<dyn ComplexToReal<f32>>,
    scratch: Vec<C32>,
}

impl Fft {
    fn new(n: usize) -> Self {
        let mut p = RealFftPlanner::new();
        let (fwd, inv) = (p.plan_fft_forward(n), p.plan_fft_inverse(n));
        let len = fwd.get_scratch_len().max(inv.get_scratch_len());
        Self {
            fwd,
            inv,
            scratch: vec![C32::default(); len],
        }
    }
    fn forward(&mut self, x: &mut [f32], out: &mut [C32]) {
        let n = self.fwd.get_scratch_len();
        let _ = self
            .fwd
            .process_with_scratch(x, out, &mut self.scratch[..n]);
    }
    /// Unscaled inverse; forces the DC and Nyquist bins to be real, as they must be.
    fn inverse(&mut self, spec: &mut [C32], out: &mut [f32]) {
        let last = spec.len() - 1;
        spec[0].im = 0.0;
        spec[last].im = 0.0;
        let n = self.inv.get_scratch_len();
        let _ = self
            .inv
            .process_with_scratch(spec, out, &mut self.scratch[..n]);
    }
}

/// One channel of framing: input ring, output overlap-add ring.
struct Channel {
    input: Vec<f32>,
    output: Vec<f32>,
    frame: Vec<f32>,
    spec: Vec<C32>,
}

impl Channel {
    fn new(n: usize) -> Self {
        Self {
            input: vec![0.0; n],
            output: vec![0.0; n],
            frame: vec![0.0; n],
            spec: vec![C32::default(); n / 2 + 1],
        }
    }
    fn reset(&mut self) {
        self.input.fill(0.0);
        self.output.fill(0.0);
    }
    /// Copies the ring (oldest sample at `pos`) through the window into `frame` and transforms it.
    fn analyse(&mut self, pos: usize, window: &[f32], fft: &mut Fft) {
        let n = window.len();
        for i in 0..n {
            self.frame[i] = self.input[(pos + i) & (n - 1)] * window[i];
        }
        fft.forward(&mut self.frame, &mut self.spec);
    }
    fn synthesise(&mut self, pos: usize, window: &[f32], scale: f32, fft: &mut Fft) {
        let n = window.len();
        fft.inverse(&mut self.spec, &mut self.frame);
        for i in 0..n {
            self.output[(pos + i) & (n - 1)] += self.frame[i] * window[i] * scale;
        }
    }
    #[inline]
    fn swap(&mut self, pos: usize, x: f32) -> f32 {
        self.input[pos] = crate::util::flush32(x);
        std::mem::replace(&mut self.output[pos], 0.0)
    }
}

struct Core {
    sr: f32,
    n: usize,
    hop: usize,
    pos: usize,
    count: usize,
    start: usize,
    window: Vec<f32>,
    scale: f32,
    fft: Fft,
}

impl Core {
    fn new(sample_rate: f32, fft_size: usize, overlap: usize) -> Self {
        let n = fft_size.clamp(64, 65536).next_power_of_two();
        let overlap = overlap.clamp(2, 16).next_power_of_two();
        let hop = n / overlap;
        // Square-root Hann twice makes one Hann, whose overlapped copies sum to overlap / 2.
        let window: Vec<f32> = hann(n).iter().map(|w| w.max(0.0).sqrt()).collect();
        let scale = 2.0 / (overlap as f32 * n as f32);
        Self {
            sr: sample_rate,
            n,
            hop,
            pos: 0,
            count: 0,
            start: 0,
            window,
            scale,
            fft: Fft::new(n),
        }
    }
    fn reset(&mut self) {
        self.pos = 0;
        self.count = self.start;
    }
    /// Advances one sample; true when a frame is due.
    #[inline]
    fn advance(&mut self) -> bool {
        self.pos = (self.pos + 1) & (self.n - 1);
        self.count += 1;
        if self.count == self.hop {
            self.count = 0;
            true
        } else {
            false
        }
    }
}

/// Mono short-time Fourier transform with resynthesis.
///
/// Windows are square-root Hann on both sides; if the closure leaves the bins alone the output
/// equals the input delayed by exactly [`latency`](Self::latency) samples.
pub struct Stft {
    core: Core,
    ch: Channel,
}

/// Stereo version of [`Stft`]; the closure sees both channels of the same frame.
pub struct StereoStft {
    core: Core,
    ch: [Channel; 2],
}

macro_rules! stft_common {
    () => {
        /// FFT size.
        pub fn size(&self) -> usize {
            self.core.n
        }
        /// Number of bins passed to the closure: `size / 2 + 1`.
        pub fn bins(&self) -> usize {
            self.core.n / 2 + 1
        }
        /// Samples between frames.
        pub fn hop(&self) -> usize {
            self.core.hop
        }
        /// Latency in samples (equal to the FFT size).
        pub fn latency(&self) -> usize {
            self.core.n
        }
        /// From the next reset until the next `prepare`, frames begin `samples` into a hop, so that
        /// copies of a plugin with different values do not all transform in the same block.
        pub fn set_start(&mut self, samples: usize) {
            self.core.start = samples % self.core.hop;
        }
        /// Centre frequency of a bin.
        pub fn bin_hz(&self, bin: usize) -> f32 {
            bin as f32 * self.core.sr / self.core.n as f32
        }
        /// Scale factor from bin magnitude to sine peak amplitude.
        pub fn amplitude_scale(&self) -> f32 {
            2.0 / self.core.window.iter().sum::<f32>()
        }
    };
}

impl Stft {
    /// Creates a 1024-point transform at 48 kHz with 4x overlap.
    pub fn new() -> Self {
        let core = Core::new(48000.0, 1024, 4);
        let ch = Channel::new(core.n);
        Self { core, ch }
    }
    /// Allocates. `fft_size` is rounded up to a power of two (64..65536), `overlap` to 2, 4, 8
    /// or 16. Use 4 or more if the closure changes bins from frame to frame.
    pub fn prepare(&mut self, sample_rate: f32, fft_size: usize, overlap: usize) {
        self.core = Core::new(sample_rate, fft_size, overlap);
        self.ch = Channel::new(self.core.n);
    }
    /// Clears buffers.
    pub fn reset(&mut self) {
        self.ch.reset();
        self.core.reset();
    }
    stft_common!();
    /// Processes one sample. `f` receives the bins (DC to Nyquist) once per hop and edits them.
    #[inline]
    pub fn tick(&mut self, x: f32, f: impl FnOnce(&mut [Complex<f32>])) -> f32 {
        let c = &mut self.core;
        let y = self.ch.swap(c.pos, x);
        if c.advance() {
            self.ch.analyse(c.pos, &c.window, &mut c.fft);
            f(&mut self.ch.spec);
            self.ch.synthesise(c.pos, &c.window, c.scale, &mut c.fft);
        }
        y
    }
}

impl StereoStft {
    /// Creates a 1024-point transform at 48 kHz with 4x overlap.
    pub fn new() -> Self {
        let core = Core::new(48000.0, 1024, 4);
        let ch = [Channel::new(core.n), Channel::new(core.n)];
        Self { core, ch }
    }
    /// Allocates; see [`Stft::prepare`].
    pub fn prepare(&mut self, sample_rate: f32, fft_size: usize, overlap: usize) {
        self.core = Core::new(sample_rate, fft_size, overlap);
        self.ch = [Channel::new(self.core.n), Channel::new(self.core.n)];
    }
    /// Clears buffers.
    pub fn reset(&mut self) {
        self.ch.iter_mut().for_each(Channel::reset);
        self.core.reset();
    }
    stft_common!();
    /// Processes one stereo sample. `f` receives the left and right bins once per hop.
    #[inline]
    pub fn tick(
        &mut self,
        l: f32,
        r: f32,
        f: impl FnOnce(&mut [Complex<f32>], &mut [Complex<f32>]),
    ) -> (f32, f32) {
        let c = &mut self.core;
        let [a, b] = &mut self.ch;
        let y = (a.swap(c.pos, l), b.swap(c.pos, r));
        if c.advance() {
            a.analyse(c.pos, &c.window, &mut c.fft);
            b.analyse(c.pos, &c.window, &mut c.fft);
            f(&mut a.spec, &mut b.spec);
            a.synthesise(c.pos, &c.window, c.scale, &mut c.fft);
            b.synthesise(c.pos, &c.window, c.scale, &mut c.fft);
        }
        y
    }
}

/// Phase-vocoder pitch shifter with identity phase locking, for `C` phase-coherent channels.
///
/// Frames are time-stretched by the ratio (J. Laroche and M. Dolson, "Improved Phase Vocoder
/// Time-Scale Modification of Audio", IEEE TSAP, 1999), then each output grain is resampled back to
/// the original duration, so pitch is exact at every frequency. Frames with a strong broadband onset
/// reset their phases to keep attacks sharp. All channels receive the same phase rotation (measured
/// on the loudest one), which preserves the stereo image. Formants move with the pitch.
///
/// Shifting up by more than about a semitone leaves time before the first output of a frame, so the
/// second half of the work then waits for 64 samples and falls into another audio block.
pub struct PhaseVocoder<const C: usize = 1> {
    n: usize,
    hop: usize,
    ratio: f32,
    pos: usize,
    count: usize,
    ch: [VocoderChannel; C],
    window: Vec<f32>,
    mag: Vec<f32>,
    last_mag: Vec<f32>,
    /// Synthesis phase minus analysis phase of every bin, as angle and as factor.
    rotation: Vec<f32>,
    turn: Vec<C32>,
    turned: Vec<C32>,
    grain: Grain,
    /// The analysed frame waits for [`synthesise`](Self::synthesise).
    waiting: bool,
    primed: bool,
    transients: bool,
    fft: Fft,
}

/// How an output grain reads its frame: it only depends on the ratio.
#[derive(Default)]
struct Grain {
    ratio: f32,
    first: usize,
    /// Window, source index and fraction per output sample.
    map: Vec<(f32, u32, f32)>,
    gain: f32,
}

/// Samples between the two halves of the work of one frame, where the ratio allows it.
const LATER: usize = 64;

/// Two-channel [`PhaseVocoder`].
pub type StereoPhaseVocoder = PhaseVocoder<2>;

struct VocoderChannel {
    input: Vec<f32>,
    output: Vec<f32>,
    frame: Vec<f32>,
    spec: Vec<C32>,
    last: Vec<C32>,
}

impl PhaseVocoder<1> {
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        self.run([x])[0]
    }
}

impl PhaseVocoder<2> {
    /// Processes one stereo sample.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        let [l, r] = self.run([l, r]);
        (l, r)
    }
}

impl<const C: usize> PhaseVocoder<C> {
    /// Creates a 2048-point shifter.
    pub fn new() -> Self {
        let empty = |_| VocoderChannel {
            input: Vec::new(),
            output: Vec::new(),
            frame: Vec::new(),
            spec: Vec::new(),
            last: Vec::new(),
        };
        let mut p = Self {
            n: 0,
            hop: 1,
            ratio: 1.0,
            pos: 0,
            count: 0,
            ch: std::array::from_fn(empty),
            window: Vec::new(),
            mag: Vec::new(),
            last_mag: Vec::new(),
            rotation: Vec::new(),
            turn: Vec::new(),
            turned: Vec::new(),
            grain: Grain::default(),
            waiting: false,
            primed: false,
            transients: true,
            fft: Fft::new(64),
        };
        p.prepare(48000.0, 2048);
        p
    }
    /// Allocates. `fft_size` (rounded up to a power of two) should span at least three periods of
    /// the lowest note: 2048 at 48 kHz suits most material, 4096 bass and dense mixes; double it at
    /// 96 kHz. Overlap is 8, or 16 for ratios above 2.03.
    pub fn prepare(&mut self, _sample_rate: f32, fft_size: usize) {
        let n = fft_size.clamp(256, 32768).next_power_of_two();
        let bins = n / 2 + 1;
        self.n = n;
        self.hop = n / 8;
        for c in &mut self.ch {
            *c = VocoderChannel {
                input: vec![0.0; n],
                output: vec![0.0; 2 * n],
                frame: vec![0.0; n],
                spec: vec![C32::default(); bins],
                last: vec![C32::default(); bins],
            };
        }
        self.window = hann(n);
        self.mag = vec![0.0; bins];
        self.last_mag = vec![0.0; bins];
        self.rotation = vec![0.0; bins];
        self.turn = vec![C32::new(1.0, 0.0); bins];
        self.turned = vec![C32::default(); bins];
        self.grain = Grain {
            map: Vec::with_capacity(n),
            ..Default::default()
        };
        self.fft = Fft::new(n);
        self.reset();
    }
    /// Clears buffers and phase memory.
    pub fn reset(&mut self) {
        for c in &mut self.ch {
            c.input.fill(0.0);
            c.output.fill(0.0);
        }
        self.last_mag.fill(0.0);
        self.pos = 0;
        self.count = 0;
        self.waiting = false;
        self.primed = false;
    }
    /// Pitch ratio, 0.25..4 (2 = an octave up). Takes effect at the next frame.
    pub fn set_ratio(&mut self, ratio: f32) {
        self.ratio = ratio.clamp(0.25, 4.0);
    }
    /// Phase reset on onsets (default on).
    pub fn set_transient_reset(&mut self, on: bool) {
        self.transients = on;
    }
    /// Latency in samples (equal to the FFT size).
    pub fn latency(&self) -> usize {
        self.n
    }
    #[inline]
    fn run(&mut self, x: [f32; C]) -> [f32; C] {
        let (n, m) = (self.n, 2 * self.n - 1);
        let mut y = [0.0; C];
        for c in 0..C {
            self.ch[c].input[self.pos & (n - 1)] = crate::util::flush32(x[c]);
            y[c] = std::mem::replace(&mut self.ch[c].output[self.pos & m], 0.0);
        }
        self.pos = (self.pos + 1) & m;
        self.count += 1;
        if self.count >= self.hop {
            self.analyse();
            self.count = 0;
            self.waiting = true;
        }
        if self.waiting && (self.count == LATER || self.grain.first < LATER || self.hop <= LATER) {
            self.waiting = false;
            self.synthesise();
        }
        y
    }
    fn analyse(&mut self) {
        let n = self.n;
        // Grains get shorter as the ratio rises, so high ratios need a smaller hop. `count` still
        // holds the distance to the previous frame.
        // An octave up may be out of tune by 25 cents before that is worth twice the work.
        self.hop = if self.ratio > 2.03 { n / 16 } else { n / 8 };
        self.mag.fill(0.0);
        for c in &mut self.ch {
            for i in 0..n {
                c.frame[i] = c.input[(self.pos + i) & (n - 1)] * self.window[i];
            }
            std::mem::swap(&mut c.spec, &mut c.last);
            self.fft.forward(&mut c.frame, &mut c.spec);
            for (m, v) in self.mag.iter_mut().zip(&c.spec) {
                *m += v.norm_sqr();
            }
        }
        let (mut rise, mut total) = (0.0f32, 1e-9f32);
        for (m, last) in self.mag.iter_mut().zip(&self.last_mag) {
            *m = m.sqrt();
            rise += (*m - 2.0 * last).max(0.0);
            total += *m;
        }
        if !self.primed || (self.transients && rise > 0.35 * total) {
            self.rotation.fill(0.0);
            self.turn.fill(C32::new(1.0, 0.0));
            self.primed = true;
        } else {
            self.lock_phases();
        }
        self.last_mag.copy_from_slice(&self.mag);

        if self.grain.ratio != self.ratio {
            self.plan_grain();
        }
    }
    /// Resamples the central part of the frame by the ratio and overlap-adds it, windowed again.
    fn synthesise(&mut self) {
        let n = self.n;
        let g = &self.grain;
        let scale = self.hop as f32 / (g.gain * n as f32);
        for c in &mut self.ch {
            for ((y, x), turn) in self.turned.iter_mut().zip(&c.spec).zip(&self.turn) {
                *y = x * turn;
            }
            self.fft.inverse(&mut self.turned, &mut c.frame);
            let start = self.pos + 2 * n - self.count + g.first;
            for (i, &(w, j, f)) in g.map.iter().enumerate() {
                let s = &c.frame[j as usize - 1..j as usize + 3];
                let v = crate::delay::hermite(s[0], s[1], s[2], s[3], f);
                c.output[(start + i) & (2 * n - 1)] += v * w * scale;
            }
        }
    }
    fn plan_grain(&mut self) {
        let (n, r) = (self.n, self.ratio);
        let centre = 0.5 * n as f32;
        let len = if r > 1.0 { n as f32 / r } else { n as f32 }; // output grain length
        let first = (centre - 0.5 * len).ceil() as usize;
        let last = ((centre + 0.5 * len).floor() as usize).min(n - 1);
        let g = &mut self.grain;
        (g.ratio, g.first, g.gain) = (r, first, 0.0);
        g.map.clear();
        for i in first..=last {
            let t = i as f32 - centre;
            let x = centre + t * r;
            let j = x as usize;
            let (w, f) = (0.5 + 0.5 * sin_turns(t / len + 0.25), x - j as f32);
            // The interpolation needs a neighbour before and two after.
            if j >= 1 && j + 2 < n {
                g.gain += w * (self.window[j] + f * (self.window[j + 1] - self.window[j]));
                g.map.push((w, j as u32, f));
            } else {
                g.map.push((0.0, 1, 0.0));
            }
        }
    }
    /// Updates the rotation (synthesis phase minus analysis phase) of every bin. Each spectral peak
    /// gains `(ratio - 1)` times its own phase advance, and its neighbours turn with it.
    fn lock_phases(&mut self) {
        let bins = self.mag.len();
        let (mut start, mut k) = (0, 0);
        while k < bins {
            // A peak is a bin no smaller than its two neighbours on each side.
            let m = self.mag[k];
            let peak = (k.saturating_sub(2)..(k + 3).min(bins)).all(|j| self.mag[j] <= m);
            if !peak && k + 1 < bins {
                k += 1;
                continue;
            }
            // The region ends at the lowest bin before the next peak rises.
            let mut end = k + 1;
            while end < bins && self.mag[end] <= self.mag[end - 1] {
                end += 1;
            }
            let loud = (0..C).fold(0, |a, c| {
                if self.ch[c].spec[k].norm_sqr() > self.ch[a].spec[k].norm_sqr() {
                    c
                } else {
                    a
                }
            });
            let measured = (self.ch[loud].spec[k] * self.ch[loud].last[k].conj()).arg();
            // Bin k advances by k·interval/n turns between frames; the measurement refines that.
            let whole = k as f32 * (self.count as f32 / self.n as f32);
            let d = measured / TAU - whole.fract();
            let turns = whole + d - d.round();
            let a = self.rotation[k] / TAU + (self.ratio - 1.0) * turns;
            let a = (a - a.round()) * TAU;
            self.rotation[start..end].fill(a);
            self.turn[start..end].fill(C32::from_polar(1.0, a));
            start = end;
            k = end;
        }
    }
}

/// Freezes the spectrum of a moment and sustains it as a smooth, non-looping drone.
///
/// While frozen, bins keep their captured magnitude and advance at their measured frequency, plus
/// a little random phase drift so the texture never repeats.
pub struct SpectralFreeze {
    stft: Stft,
    state: FreezeState,
}

struct FreezeState {
    frozen: bool,
    want: bool,
    prev: Vec<C32>,
    mag: Vec<f32>,
    phase: Vec<f32>,
    step: Vec<f32>,
    drift: f32,
    rng: Rng,
}

impl SpectralFreeze {
    /// Creates a freeze at 48 kHz with 4096 points.
    pub fn new(seed: u64) -> Self {
        let state = FreezeState {
            frozen: false,
            want: false,
            prev: Vec::new(),
            mag: Vec::new(),
            phase: Vec::new(),
            step: Vec::new(),
            drift: 0.05,
            rng: Rng::new(seed),
        };
        let mut f = Self {
            stft: Stft::new(),
            state,
        };
        f.prepare(48000.0, 4096);
        f
    }
    /// Allocates.
    pub fn prepare(&mut self, sample_rate: f32, fft_size: usize) {
        self.stft.prepare(sample_rate, fft_size, 4);
        let n = self.stft.bins();
        let s = &mut self.state;
        s.prev = vec![C32::default(); n];
        s.mag = vec![0.0; n];
        s.phase = vec![0.0; n];
        s.step = vec![0.0; n];
        s.frozen = false;
    }
    /// Clears buffers and thaws.
    pub fn reset(&mut self) {
        self.stft.reset();
        self.state.prev.fill(C32::default());
        self.state.frozen = false;
    }
    /// Freezes or thaws at the next frame; the overlap of the frames crossfades.
    pub fn set_frozen(&mut self, on: bool) {
        self.state.want = on;
    }
    /// Random phase drift per frame, 0 (static, tonal) to 1 (noisy, diffuse). Default 0.05.
    pub fn set_drift(&mut self, amount: f32) {
        self.state.drift = amount.clamp(0.0, 1.0);
    }
    /// Latency in samples.
    pub fn latency(&self) -> usize {
        self.stft.latency()
    }
    /// Processes one sample: input when thawed, drone when frozen.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let s = &mut self.state;
        self.stft.tick(x, |bins| {
            if s.want && !s.frozen {
                // Capture magnitude, and the phase advance since the previous frame.
                for k in 0..bins.len() {
                    s.mag[k] = bins[k].norm();
                    s.phase[k] = bins[k].arg();
                    s.step[k] = (bins[k] * s.prev[k].conj()).arg();
                }
                // Bins around a peak move with the peak, which keeps partials steady.
                let n = bins.len();
                for k in 2..n - 2 {
                    if (k - 2..=k + 2).all(|j| s.mag[j] <= s.mag[k]) {
                        for j in [k - 2, k - 1, k + 1, k + 2] {
                            s.step[j] = s.step[k];
                        }
                    }
                }
            } else if s.want {
                let amount = s.drift * std::f32::consts::PI;
                for k in 0..bins.len() {
                    let p = s.phase[k] + s.step[k] + amount * s.rng.bipolar();
                    s.phase[k] = p - (p / TAU).round() * TAU;
                    bins[k] = C32::from_polar(s.mag[k], s.phase[k]);
                }
            } else {
                s.prev.copy_from_slice(bins);
            }
            s.frozen = s.want;
        })
    }
}

/// Smoothed magnitude spectrum for analyser displays. Feed samples with [`push`](Self::push);
/// call [`update`](Self::update) from wherever the display is drawn.
pub struct SpectrumAnalyzer {
    sr: f32,
    n: usize,
    ring: Vec<f32>,
    pos: usize,
    window: Vec<f32>,
    frame: Vec<f32>,
    spec: Vec<C32>,
    level: Vec<f32>,
    fft: Fft,
}

impl SpectrumAnalyzer {
    /// Creates a 4096-point analyser at 48 kHz.
    pub fn new() -> Self {
        let mut a = Self {
            sr: 48000.0,
            n: 0,
            ring: Vec::new(),
            pos: 0,
            window: Vec::new(),
            frame: Vec::new(),
            spec: Vec::new(),
            level: Vec::new(),
            fft: Fft::new(64),
        };
        a.prepare(48000.0, 4096);
        a
    }
    /// Allocates; `fft_size` is rounded up to a power of two.
    pub fn prepare(&mut self, sample_rate: f32, fft_size: usize) {
        let n = fft_size.clamp(64, 65536).next_power_of_two();
        self.sr = sample_rate;
        self.n = n;
        self.window = hann(n);
        self.ring = vec![0.0; n];
        self.frame = vec![0.0; n];
        self.spec = vec![C32::default(); n / 2 + 1];
        self.level = vec![-160.0; n / 2 + 1];
        self.fft = Fft::new(n);
        self.pos = 0;
    }
    /// Clears the display.
    pub fn reset(&mut self) {
        self.ring.fill(0.0);
        self.level.fill(-160.0);
    }
    /// Adds one sample.
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.ring[self.pos] = x;
        self.pos = (self.pos + 1) & (self.n - 1);
    }
    /// Transforms the newest samples. Rising levels show at once; falling ones drop by at most
    /// `fall_db` per call (use `f32::INFINITY` for no smoothing).
    pub fn update(&mut self, fall_db: f32) {
        for i in 0..self.n {
            self.frame[i] = self.ring[(self.pos + i) & (self.n - 1)] * self.window[i];
        }
        self.fft.forward(&mut self.frame, &mut self.spec);
        let k = 4.0 / self.n as f32; // Hann has a coherent gain of 1/2
        for (l, c) in self.level.iter_mut().zip(&self.spec) {
            let db = fast_power_db((c.norm_sqr() * (k * k)).max(1e-16));
            *l = db.max(*l - fall_db).max(-160.0);
        }
    }
    /// Transforms the newest samples and returns the power in each bin, where a full-scale sine
    /// reads 1. For meters that add powers up: it saves going to dB and back. Shares its memory with
    /// the dB levels, so use an analyser for one or the other.
    pub fn update_power(&mut self) -> &[f32] {
        let (new, old) = self.ring.split_at(self.pos);
        let (start, end) = self.window.split_at(old.len());
        for ((f, x), w) in self.frame.iter_mut().zip(old).zip(start) {
            *f = x * w;
        }
        for ((f, x), w) in self.frame[old.len()..].iter_mut().zip(new).zip(end) {
            *f = x * w;
        }
        self.fft.forward(&mut self.frame, &mut self.spec);
        let k = 16.0 / (self.n as f32 * self.n as f32);
        for (l, c) in self.level.iter_mut().zip(&self.spec) {
            *l = c.norm_sqr() * k;
        }
        &self.level
    }
    /// Level of each bin in dB; a full-scale sine reads 0.
    pub fn levels_db(&self) -> &[f32] {
        &self.level
    }
    /// Frequency of a bin.
    pub fn bin_hz(&self, bin: usize) -> f32 {
        bin as f32 * self.sr / self.n as f32
    }
    /// Highest level between two frequencies, interpolating when they are closer than a bin. Call it
    /// once per pixel column with the edges of that column.
    pub fn level_between(&self, lo_hz: f32, hi_hz: f32) -> f32 {
        let last = self.level.len() - 1;
        let bin = |hz: f32| crate::util::limit(hz * self.n as f32 / self.sr, 0.0, last as f32);
        let (a, b) = (bin(lo_hz.min(hi_hz)), bin(hi_hz.max(lo_hz)));
        let at = |x: f32| {
            let i = x as usize;
            let j = (i + 1).min(last);
            self.level[i] + (x - i as f32) * (self.level[j] - self.level[i])
        };
        let mut m = at(a).max(at(b));
        for i in a.ceil() as usize..=b as usize {
            m = m.max(self.level[i]);
        }
        m
    }
}
