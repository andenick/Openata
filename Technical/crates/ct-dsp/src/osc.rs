//! Oscillators: phasor, band-limited classic waveforms, wavetables, supersaw, LFO.

use crate::util::{Rng, kaiser, kaiser_beta, sin_turns, sinc};
use realfft::RealFftPlanner;
use realfft::num_complex::Complex;
use std::sync::LazyLock;

/// Phase accumulator in 0..1 with `f64` precision.
#[derive(Clone, Debug)]
pub struct Phasor {
    phase: f64,
    inc: f64,
    sr: f64,
    wrap: Option<f32>,
}

impl Phasor {
    /// Creates a phasor at 48 kHz, 440 Hz.
    pub fn new() -> Self {
        Self {
            phase: 0.0,
            inc: 440.0 / 48000.0,
            sr: 48000.0,
            wrap: None,
        }
    }
    /// Sets the sample rate, keeping the frequency.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.inc *= self.sr / sample_rate as f64;
        self.sr = sample_rate as f64;
        self.reset();
    }
    /// Returns to phase 0.
    pub fn reset(&mut self) {
        self.set_phase(0.0);
    }
    /// Sets the phase in turns.
    pub fn set_phase(&mut self, phase: f32) {
        self.phase = phase as f64 - (phase as f64).floor();
        self.wrap = None;
    }
    /// Sets the frequency. Negative values run backwards.
    #[inline]
    pub fn set_freq(&mut self, hz: f32) {
        self.inc = (hz as f64 / self.sr).clamp(-0.5, 0.5);
    }
    /// Returns the current phase (0..1), then advances.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        let out = self.phase as f32;
        self.phase += self.inc;
        self.wrap = None;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.wrap = Some((self.phase / self.inc) as f32);
        } else if self.phase < 0.0 {
            self.phase += 1.0;
            self.wrap = Some(((self.phase - 1.0) / self.inc) as f32);
        }
        // `as f32` may round up to exactly 1.0.
        if out >= 1.0 { 0.0 } else { out }
    }
    /// If the last [`tick`](Self::tick) wrapped, the fraction of a sample (0..1) that has passed
    /// since the wrap. Feed this to [`Osc::tick_sync`] for hard sync.
    #[inline]
    pub fn wrapped(&self) -> Option<f32> {
        self.wrap
    }
    /// Current phase without advancing.
    #[inline]
    pub fn phase(&self) -> f32 {
        self.phase as f32
    }
}

/// Classic two-sample polynomial BLEP residual (Välimäki and Huovilainen 2007).
///
/// `phase` in 0..1, `dt` = freq / sample rate. For a naive rising saw `2p - 1`, subtract the result;
/// for a pulse add it at the rising edge and subtract it at the falling edge.
/// Cheap and latency-free, but only about 40 dB of alias suppression at high notes.
/// [`Osc`] is far cleaner.
#[inline]
pub fn poly_blep(phase: f32, dt: f32) -> f32 {
    if phase < dt {
        let t = phase / dt;
        2.0 * t - t * t - 1.0
    } else if phase > 1.0 - dt {
        let t = (phase - 1.0) / dt;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}

/// Waveform of [`Osc`] and [`Lfo`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    /// Sine, 0 at phase 0.
    Sine,
    /// Triangle, 0 at phase 0 and rising (in phase with the sine).
    Triangle,
    /// Rising sawtooth, -1 at phase 0.
    Saw,
    /// Pulse: high for phase < pulse width, else low; 2 peak to peak. DC is removed, so the levels are
    /// `2 - 2·width` and `-2·width` (±1 at a width of 0.5).
    Square,
}

const BL_HALF: usize = 16;
const BL_RING: usize = 64;
const BL_RES: usize = 256;

struct BlepTable {
    step: Vec<f32>, // integral of the band-limited impulse, 0..1
    ramp: Vec<f32>, // integral of `step`, 0..BL_HALF
}

/// Integrated windowed-sinc kernels, shared by all oscillators.
static BLEP: LazyLock<BlepTable> = LazyLock::new(|| {
    let n = 2 * BL_HALF * BL_RES;
    let over = 8; // integration sub-steps
    let h = 1.0 / (BL_RES * over) as f64;
    let beta = kaiser_beta(92.0);
    let kernel = |t: f64| 0.9 * sinc(0.9 * t) * kaiser(t / BL_HALF as f64, beta);
    let mut step = vec![0.0f64; n + 1];
    let mut acc = 0.0;
    for i in 0..n {
        for j in 0..over {
            let t = -(BL_HALF as f64) + (i * over + j) as f64 * h;
            acc += h * (kernel(t) + 4.0 * kernel(t + 0.5 * h) + kernel(t + h)) / 6.0;
        }
        step[i + 1] = acc;
    }
    step.iter_mut().for_each(|v| *v /= acc);
    let mut ramp = vec![0.0f64; n + 1];
    for i in 0..n {
        ramp[i + 1] = ramp[i] + 0.5 * (step[i] + step[i + 1]) / BL_RES as f64;
    }
    let scale = BL_HALF as f64 / ramp[n];
    let mut step: Vec<f32> = step.iter().map(|&v| v as f32).collect();
    let mut ramp: Vec<f32> = ramp.iter().map(|&v| (v * scale) as f32).collect();
    step.push(1.0);
    ramp.push(BL_HALF as f32);
    BlepTable { step, ramp }
});

/// Adds band-limited corrections for steps and slope changes to a naive signal.
///
/// This is the engine inside [`Osc`]; use it directly to clean any signal whose discontinuities you
/// can locate between samples. The output is delayed by [`Osc::LATENCY`] samples.
/// Method: band-limited step synthesis (Brandt 2001) with a linear-phase, Kaiser-windowed kernel.
#[derive(Clone)]
pub struct BlepBuffer {
    table: &'static BlepTable,
    buf: [f32; BL_RING],
    pos: usize,
}

impl std::fmt::Debug for BlepBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlepBuffer").finish_non_exhaustive()
    }
}

impl BlepBuffer {
    /// Creates an empty buffer (builds the shared kernel on first use).
    pub fn new() -> Self {
        Self {
            table: &BLEP,
            buf: [0.0; BL_RING],
            pos: 0,
        }
    }
    /// Clears pending output.
    pub fn reset(&mut self) {
        self.buf = [0.0; BL_RING];
    }
    /// Registers a jump of `height` that happened `ago` samples (0..1) before the current sample.
    #[inline]
    pub fn step(&mut self, ago: f32, height: f32) {
        self.add(ago, height, 0.0);
    }
    /// Registers a slope change of `delta` per sample, `ago` samples before the current sample.
    #[inline]
    pub fn corner(&mut self, ago: f32, delta: f32) {
        self.add(ago, 0.0, delta);
    }
    #[inline]
    fn add(&mut self, ago: f32, height: f32, delta: f32) {
        let ago = ago.clamp(0.0, 1.0);
        let x = ago * BL_RES as f32;
        let (i, frac) = (x as usize, x.fract());
        // Slot k holds the output for k - BL_HALF samples after the current one.
        for k in 0..2 * BL_HALF {
            let j = k * BL_RES + i;
            let tau = k as f32 - BL_HALF as f32 + ago;
            let slot = &mut self.buf[(self.pos + k) & (BL_RING - 1)];
            if height != 0.0 {
                let s = self.table.step[j] + frac * (self.table.step[j + 1] - self.table.step[j]);
                *slot += height * (s - if tau >= 0.0 { 1.0 } else { 0.0 });
            }
            if delta != 0.0 {
                let r = self.table.ramp[j] + frac * (self.table.ramp[j + 1] - self.table.ramp[j]);
                *slot += delta * (r - tau.max(0.0));
            }
        }
    }
    /// Pushes the current naive sample and returns the corrected output, delayed by
    /// [`Osc::LATENCY`] samples. Register the events of this sample before calling it.
    #[inline]
    pub fn tick(&mut self, naive: f32) -> f32 {
        self.buf[(self.pos + BL_HALF) & (BL_RING - 1)] += naive;
        let out = self.buf[self.pos];
        self.buf[self.pos] = 0.0;
        self.pos = (self.pos + 1) & (BL_RING - 1);
        out
    }
}

/// Band-limited oscillator: sine, triangle, saw, pulse with width modulation, hard sync and
/// through-zero FM.
///
/// Uses a 32-point windowed-sinc BLEP/BLAMP rather than the 2-point polynomial, so aliases below
/// 20 kHz are under -90 dB without oversampling. Cost is proportional to pitch. The output is
/// [`Osc::LATENCY`] samples late, the same for every waveform, so oscillators stay aligned.
#[derive(Clone, Debug)]
pub struct Osc {
    wave: Wave,
    phase: f64,
    inc: f64,
    sr: f64,
    pw: f64,
    pw_next: f64,
    blep: BlepBuffer,
}

impl Osc {
    /// Output delay in samples.
    pub const LATENCY: usize = BL_HALF;

    /// Creates an oscillator at 48 kHz, 440 Hz.
    pub fn new(wave: Wave) -> Self {
        Self {
            wave,
            phase: 0.0,
            inc: 440.0 / 48000.0,
            sr: 48000.0,
            pw: 0.5,
            pw_next: 0.5,
            blep: BlepBuffer::new(),
        }
    }
    /// Sets the sample rate, keeping the frequency.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.inc *= self.sr / sample_rate as f64;
        self.sr = sample_rate as f64;
        self.reset();
    }
    /// Clears the output delay and returns to phase 0.
    pub fn reset(&mut self) {
        self.phase = 0.0;
        self.pw = self.pw_next;
        self.blep.reset();
    }
    /// Sets the phase (turns). Call while silent: this is not band-limited.
    pub fn set_phase(&mut self, phase: f32) {
        self.phase = phase as f64 - (phase as f64).floor();
    }
    /// Chooses the waveform. Switching while sounding clicks.
    pub fn set_wave(&mut self, wave: Wave) {
        self.wave = wave;
    }
    /// Sets the frequency; may change every sample. Negative values run backwards.
    #[inline]
    pub fn set_freq(&mut self, hz: f32) {
        self.inc = (hz as f64 / self.sr).clamp(-0.49, 0.49);
    }
    /// Sets the pulse width, 0.01..0.99; may change every sample.
    #[inline]
    pub fn set_pulse_width(&mut self, width: f32) {
        self.pw_next = width.clamp(0.01, 0.99) as f64;
    }
    /// Next sample.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        self.tick_sync(None)
    }
    /// Next sample with hard sync. `sync` is [`Phasor::wrapped`] of the master oscillator:
    /// the time in samples since the reset, or `None`.
    #[inline]
    pub fn tick_sync(&mut self, sync: Option<f32>) -> f32 {
        let pw0 = self.pw;
        let dpw = self.pw_next - pw0;
        match sync {
            None => self.advance(1.0, 0.0, pw0, dpw),
            Some(ago) => {
                let ago = ago.clamp(0.0, 1.0) as f64;
                self.advance(1.0 - ago, ago, pw0, dpw);
                self.pw = pw0 + dpw * (1.0 - ago);
                let (v0, s0) = self.value_slope();
                self.phase = if self.inc < 0.0 { 1.0 - 1e-15 } else { 0.0 };
                let (v1, s1) = self.value_slope();
                self.blep.step(ago as f32, v1 - v0);
                self.blep.corner(ago as f32, s1 - s0);
                self.advance(ago, 0.0, self.pw, dpw);
            }
        }
        self.pw = self.pw_next;
        let naive = self.value_slope().0;
        self.blep.tick(naive)
    }
    /// Advances by `len` samples ending `after` samples before now, registering discontinuities.
    /// `pw0` is the pulse width at the start and `dpw` its slope per sample.
    #[inline]
    fn advance(&mut self, len: f64, after: f64, pw0: f64, dpw: f64) {
        let p0 = self.phase;
        let p1 = p0 + self.inc * len;
        let dir = if self.inc < 0.0 { -1.0f32 } else { 1.0 };
        let ago = |t: f64| (len - t + after) as f32; // t = time since segment start
        match self.wave {
            Wave::Sine => {}
            Wave::Saw => {
                if p1 >= 1.0 {
                    self.blep.step(ago((1.0 - p0) / self.inc), -2.0);
                } else if p1 < 0.0 {
                    self.blep.step(ago(-p0 / self.inc), 2.0);
                }
            }
            Wave::Triangle => {
                let c = 8.0 * self.inc.abs() as f32;
                // Corners at 0.25 (peak) and 0.75 (trough); the segment is shorter than half a turn.
                for k in -1..=3 {
                    let corner = 0.25 + 0.5 * k as f64;
                    let crossed = if self.inc >= 0.0 {
                        p0 < corner && corner <= p1
                    } else {
                        p1 <= corner && corner < p0
                    };
                    if crossed {
                        let sign = if k & 1 == 0 { -c } else { c };
                        self.blep.corner(ago((corner - p0) / self.inc), sign);
                    }
                }
            }
            Wave::Square => {
                // Both the phase and the width move linearly; find where they cross.
                let mut cross = |from: f64, t0: f64, t1: f64| {
                    let (a, b) = (
                        from - (pw0 + dpw * t0),
                        from + self.inc * (t1 - t0) - (pw0 + dpw * t1),
                    );
                    if (a < 0.0) != (b < 0.0) {
                        let t = t0 + (t1 - t0) * a / (a - b);
                        self.blep.step(ago(t), if a < 0.0 { -2.0 } else { 2.0 });
                    }
                };
                if p1 >= 1.0 {
                    let tw = (1.0 - p0) / self.inc;
                    cross(p0, 0.0, tw);
                    cross(0.0, tw, len);
                    self.blep.step(ago(tw), 2.0 * dir);
                } else if p1 < 0.0 {
                    let tw = -p0 / self.inc;
                    cross(p0, 0.0, tw);
                    cross(1.0, tw, len);
                    self.blep.step(ago(tw), 2.0 * dir);
                } else {
                    cross(p0, 0.0, len);
                }
            }
        }
        self.phase = p1 - p1.floor();
        if self.phase >= 1.0 {
            self.phase = 0.0;
        }
    }
    /// Naive waveform value and slope per sample at the current phase.
    #[inline]
    fn value_slope(&self) -> (f32, f32) {
        let p = self.phase;
        let d = self.inc as f32;
        match self.wave {
            Wave::Sine => {
                let p = p as f32;
                (
                    sin_turns(p),
                    std::f32::consts::TAU * d * sin_turns(p + 0.25),
                )
            }
            Wave::Saw => ((2.0 * p - 1.0) as f32, 2.0 * d),
            Wave::Square => (
                (if p < self.pw { 2.0 } else { 0.0 } - 2.0 * self.pw) as f32,
                0.0,
            ),
            Wave::Triangle => (
                triangle(p as f32),
                if (0.25..0.75).contains(&p) {
                    -4.0 * d
                } else {
                    4.0 * d
                },
            ),
        }
    }
}

#[inline]
fn triangle(p: f32) -> f32 {
    let q = p + 0.25;
    1.0 - 4.0 * (q - q.floor() - 0.5).abs()
}

/// Seven detuned saws in the manner of the Roland JP-8000 supersaw.
///
/// Detune ratios and mix curves follow the measurements of A. Szabo, "How to Emulate the Super Saw"
/// (KTH thesis, 2010). Voices are spread across the stereo field and start at random phases.
#[derive(Clone, Debug)]
pub struct SuperSaw {
    osc: [Osc; 7],
    freq: f32,
    detune: f32,
    center: f32,
    side: f32,
    pan: [(f32, f32); 7],
    rng: Rng,
}

const SUPERSAW_OFFSETS: [f32; 7] = [
    0.0, -0.110_023, -0.062_884, -0.019_524, 0.019_912, 0.062_165, 0.107_452,
];

impl SuperSaw {
    /// Creates a supersaw; `seed` sets the starting phases.
    pub fn new(seed: u64) -> Self {
        let mut s = Self {
            osc: std::array::from_fn(|_| Osc::new(Wave::Saw)),
            freq: 440.0,
            detune: 0.0,
            center: 0.0,
            side: 0.0,
            pan: [(0.707, 0.707); 7],
            rng: Rng::new(seed),
        };
        s.set(0.3, 0.5, 0.5);
        s.reset();
        s
    }
    /// Sets the sample rate.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.osc.iter_mut().for_each(|o| o.prepare(sample_rate));
        self.reset();
    }
    /// Clears state and draws new random phases. Call at note start.
    pub fn reset(&mut self) {
        for o in &mut self.osc {
            o.reset();
            o.set_phase(self.rng.uniform());
        }
    }
    /// `detune` 0..1 (outer voices reach ±1.8 semitones at 1), `mix` 0..1 of the six side saws,
    /// `spread` 0..1 stereo width.
    pub fn set(&mut self, detune: f32, mix: f32, spread: f32) {
        let mix = mix.clamp(0.0, 1.0);
        self.detune = detune.clamp(0.0, 1.0);
        self.center = (-0.553_66 * mix + 0.997_85) * 0.6;
        self.side = (-0.737_64 * mix * mix + 1.284_1 * mix + 0.044_372) * 0.6;
        let p = [0.0, -1.0, 0.66, -0.33, 0.33, -0.66, 1.0];
        for i in 0..7 {
            self.pan[i] = crate::util::PanLaw::EqualPower.gains(p[i] * spread.clamp(0.0, 1.0));
        }
        self.set_freq(self.freq);
    }
    /// Sets the pitch of the centre saw.
    #[inline]
    pub fn set_freq(&mut self, hz: f32) {
        self.freq = hz;
        for (o, k) in self.osc.iter_mut().zip(SUPERSAW_OFFSETS) {
            o.set_freq(hz * (1.0 + k * self.detune));
        }
    }
    /// Next stereo sample.
    #[inline]
    pub fn tick(&mut self) -> (f32, f32) {
        let (mut l, mut r) = (0.0, 0.0);
        for i in 0..7 {
            let v = self.osc[i].tick() * if i == 0 { self.center } else { self.side };
            l += v * self.pan[i].0;
            r += v * self.pan[i].1;
        }
        (l, r)
    }
}

const WT_MAX_HARMONICS: usize = 1024;
const WT_LEVELS: usize = 21; // half-octave steps from 1024 harmonics down to 1

/// A set of single-cycle frames, each stored as band-limited copies half an octave apart.
///
/// Takes about 120 kB per frame. Building allocates and runs FFTs: do it off the audio thread, then share it (`Arc<Wavetable>`).
#[derive(Clone, Debug)]
pub struct Wavetable {
    levels: Vec<WtLevel>,
    frames: usize,
}

#[derive(Clone, Debug)]
struct WtLevel {
    size: usize,
    harmonics: usize,
    data: Vec<f32>, // frames × (size + 3): one guard sample before, two after
}

impl Wavetable {
    /// Builds from harmonic spectra. `frames[f][h]` is the complex amplitude of harmonic `h + 1`:
    /// the wave is `Σ Re(c_h)·sin(2πhp) + Im(c_h)·cos(2πhp)`.
    /// At most 1024 harmonics are used. No normalisation is applied.
    pub fn from_spectra(frames: &[Vec<Complex<f32>>]) -> Self {
        let mut planner = RealFftPlanner::<f32>::new();
        let count = frames.len().max(1);
        let mut levels = Vec::with_capacity(WT_LEVELS);
        for l in 0..WT_LEVELS {
            let harmonics = (WT_MAX_HARMONICS as f64 * (-(l as f64) / 2.0).exp2()).round() as usize;
            // Generous oversampling keeps the interpolation error below -90 dB; small tables are cheap.
            let size = (harmonics * 5)
                .max((harmonics * 32).min(2048))
                .next_power_of_two();
            let ifft = planner.plan_fft_inverse(size);
            let mut data = vec![0.0; count * (size + 3)];
            let mut spec = ifft.make_input_vec();
            let mut time = ifft.make_output_vec();
            for (f, frame) in frames.iter().enumerate() {
                spec.fill(Complex::new(0.0, 0.0));
                for (h, c) in frame.iter().take(harmonics).enumerate() {
                    // a·sin + b·cos = Re((b - ja)·e^{jθ}); the inverse FFT doubles each bin.
                    spec[h + 1] = Complex::new(c.im * 0.5, -c.re * 0.5);
                }
                let _ = ifft.process(&mut spec, &mut time);
                let row = &mut data[f * (size + 3)..(f + 1) * (size + 3)];
                row[1..=size].copy_from_slice(&time);
                row[0] = time[size - 1];
                row[size + 1] = time[0];
                row[size + 2] = time[1];
            }
            levels.push(WtLevel {
                size,
                harmonics,
                data,
            });
        }
        Self {
            levels,
            frames: count,
        }
    }
    /// Builds from sampled single cycles of any (even) length. DC is removed.
    pub fn from_cycles(cycles: &[Vec<f32>]) -> Self {
        let mut planner = RealFftPlanner::<f32>::new();
        let spectra: Vec<Vec<Complex<f32>>> = cycles
            .iter()
            .map(|c| {
                if c.len() < 2 {
                    return Vec::new();
                }
                let fft = planner.plan_fft_forward(c.len());
                let (mut x, mut out) = (c.clone(), fft.make_output_vec());
                let _ = fft.process(&mut x, &mut out);
                let k = 2.0 / c.len() as f32;
                let top = out.len() - usize::from(c.len() % 2 == 0);
                out[1..top.max(1)]
                    .iter()
                    .map(|v| Complex::new(-v.im * k, v.re * k))
                    .collect()
            })
            .collect();
        Self::from_spectra(&spectra)
    }
    /// Four frames morphing sine, triangle, saw, square.
    pub fn classic() -> Self {
        let make = |f: &dyn Fn(usize) -> f32| {
            (1..=WT_MAX_HARMONICS)
                .map(|h| Complex::new(f(h), 0.0))
                .collect::<Vec<_>>()
        };
        let pi = std::f32::consts::PI;
        Self::from_spectra(&[
            make(&|h| if h == 1 { 1.0 } else { 0.0 }),
            make(&|h| match h % 4 {
                1 => 8.0 / (pi * pi * (h * h) as f32),
                3 => -8.0 / (pi * pi * (h * h) as f32),
                _ => 0.0,
            }),
            make(&|h| -2.0 / (pi * h as f32)),
            make(&|h| {
                if h % 2 == 1 {
                    4.0 / (pi * h as f32)
                } else {
                    0.0
                }
            }),
        ])
    }
    /// Scales every frame so its peak at full bandwidth is `peak`.
    pub fn normalize(&mut self, peak: f32) {
        for f in 0..self.frames {
            let l0 = &self.levels[0];
            let row = &l0.data[f * (l0.size + 3)..(f + 1) * (l0.size + 3)];
            let p = row.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            if p > 1e-9 {
                for l in &mut self.levels {
                    let w = l.size + 3;
                    l.data[f * w..(f + 1) * w]
                        .iter_mut()
                        .for_each(|v| *v *= peak / p);
                }
            }
        }
    }
    /// Number of frames.
    pub fn frames(&self) -> usize {
        self.frames
    }
    /// Full-bandwidth waveform of a frame at `phase` in 0..1, for drawing.
    pub fn sample(&self, frame: usize, phase: f32) -> f32 {
        self.levels[0].read(frame.min(self.frames - 1), phase - phase.floor())
    }
}

impl WtLevel {
    #[inline]
    fn read(&self, frame: usize, phase: f32) -> f32 {
        let x = phase * self.size as f32;
        let i = (x as usize).min(self.size - 1);
        let t = x - i as f32;
        let at = frame * (self.size + 3) + i;
        let s = &self.data[at..at + 4];
        crate::delay::hermite(s[0], s[1], s[2], s[3], t)
    }
}

/// Plays a [`Wavetable`] with smooth band-limiting and morphing between frames.
#[derive(Clone, Debug)]
pub struct WavetableOsc {
    phasor: Phasor,
    position: f32,
    level: usize,
    fade: f32,
}

impl WavetableOsc {
    /// Creates an oscillator at 48 kHz, 440 Hz.
    pub fn new() -> Self {
        let mut o = Self {
            phasor: Phasor::new(),
            position: 0.0,
            level: 0,
            fade: 0.0,
        };
        o.set_freq(440.0);
        o
    }
    /// Sets the sample rate. Call [`set_freq`](Self::set_freq) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.phasor.prepare(sample_rate);
        self.set_freq((self.phasor.inc * self.phasor.sr) as f32);
    }
    /// Returns to phase 0.
    pub fn reset(&mut self) {
        self.phasor.reset();
    }
    /// Sets the phase in turns.
    pub fn set_phase(&mut self, phase: f32) {
        self.phasor.set_phase(phase);
    }
    /// Sets the pitch and picks the band-limited copies; may change every sample.
    #[inline]
    pub fn set_freq(&mut self, hz: f32) {
        self.phasor.set_freq(hz);
        // Level l holds 1024·2^(-l/2) harmonics; the brightest level used must stay below Nyquist.
        let inc = self.phasor.inc.abs() as f32;
        let x = (2.0
            * (inc * 2.0 * WT_MAX_HARMONICS as f32 * 1.001)
                .max(1e-6)
                .log2())
        .max(0.0);
        let top = (WT_LEVELS - 1) as f32;
        let l = (x.ceil()).min(top);
        self.level = l as usize;
        // Fade towards the next darker level as the pitch approaches the switching point.
        self.fade = if x > 0.0 {
            (1.0 - (l - x)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.fade = if l >= top {
            0.0
        } else {
            ((self.fade - 0.5) * 2.0).max(0.0)
        };
    }
    /// Morph position 0..1 across all frames.
    #[inline]
    pub fn set_position(&mut self, position: f32) {
        self.position = position.clamp(0.0, 1.0);
    }
    /// Next sample from `table`.
    #[inline]
    pub fn tick(&mut self, table: &Wavetable) -> f32 {
        self.tick_pm(table, 0.0)
    }
    /// Next sample with phase modulation in turns. Phase modulation adds sidebands that are not
    /// band-limited.
    #[inline]
    pub fn tick_pm(&mut self, table: &Wavetable, pm: f32) -> f32 {
        let p = self.phasor.tick() + pm;
        let p = p - p.floor();
        let pos = self.position * (table.frames - 1) as f32;
        let f0 = pos as usize;
        let t = pos - f0 as f32;
        let read = |level: usize| {
            let l = &table.levels[level.min(WT_LEVELS - 1)];
            let a = l.read(f0, p);
            if t > 0.0 {
                a + t * (l.read(f0 + 1, p) - a)
            } else {
                a
            }
        };
        let a = read(self.level);
        if self.fade > 0.0 {
            a + self.fade * (read(self.level + 1) - a)
        } else {
            a
        }
    }
    /// Highest harmonic currently reproduced at full level.
    pub fn harmonics(&self, table: &Wavetable) -> usize {
        table.levels[self.level].harmonics
    }
}

/// Shape of an [`Lfo`]. All shapes are bipolar (-1..1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LfoShape {
    /// Sine, starts at 0 rising.
    Sine,
    /// Triangle, starts at 0 rising.
    Triangle,
    /// Rising ramp from -1.
    SawUp,
    /// Falling ramp from 1.
    SawDown,
    /// +1 then -1.
    Square,
    /// New random value each cycle.
    SampleHold,
    /// Random values joined by smooth curves.
    SmoothRandom,
}

/// Tempo-synchronised note lengths: name and length in quarter-note beats.
pub const DIVISIONS: [(&str, f32); 21] = [
    ("8 bars", 32.0),
    ("4 bars", 16.0),
    ("2 bars", 8.0),
    ("1 bar", 4.0),
    ("1/2 D", 3.0),
    ("1/2", 2.0),
    ("1/2 T", 4.0 / 3.0),
    ("1/4 D", 1.5),
    ("1/4", 1.0),
    ("1/4 T", 2.0 / 3.0),
    ("1/8 D", 0.75),
    ("1/8", 0.5),
    ("1/8 T", 1.0 / 3.0),
    ("1/16 D", 0.375),
    ("1/16", 0.25),
    ("1/16 T", 1.0 / 6.0),
    ("1/32 D", 0.1875),
    ("1/32", 0.125),
    ("1/32 T", 1.0 / 12.0),
    ("1/64", 0.0625),
    ("1/64 T", 1.0 / 24.0),
];

/// Rate in Hz of entry `index` of [`DIVISIONS`] at `bpm`.
#[inline]
pub fn division_hz(index: usize, bpm: f32) -> f32 {
    bpm.max(1.0) / 60.0 / DIVISIONS[index.min(DIVISIONS.len() - 1)].1
}

/// Length in seconds of entry `index` of [`DIVISIONS`] at `bpm`.
#[inline]
pub fn division_seconds(index: usize, bpm: f32) -> f32 {
    1.0 / division_hz(index, bpm)
}

/// Low-frequency oscillator. Not band-limited; meant for modulation.
#[derive(Clone, Debug)]
pub struct Lfo {
    shape: LfoShape,
    phase: f64,
    inc: f64,
    sr: f64,
    offset: f32,
    rng: Rng,
    prev: f32,
    next: f32,
}

impl Lfo {
    /// Creates a 1 Hz sine LFO at 48 kHz. `seed` drives the random shapes.
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let (prev, next) = (rng.bipolar(), rng.bipolar());
        Self {
            shape: LfoShape::Sine,
            phase: 0.0,
            inc: 1.0 / 48000.0,
            sr: 48000.0,
            offset: 0.0,
            rng,
            prev,
            next,
        }
    }
    /// Sets the sample rate, keeping the rate in Hz.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.inc *= self.sr / sample_rate as f64;
        self.sr = sample_rate as f64;
        self.reset();
    }
    /// Restarts the cycle (use for note retrigger).
    pub fn reset(&mut self) {
        self.phase = 0.0;
    }
    /// Chooses the shape.
    pub fn set_shape(&mut self, shape: LfoShape) {
        self.shape = shape;
    }
    /// Sets the rate in Hz.
    #[inline]
    pub fn set_rate(&mut self, hz: f32) {
        self.inc = (hz.max(0.0) as f64 / self.sr).min(0.5);
    }
    /// Sets the rate from [`DIVISIONS`].
    pub fn set_division(&mut self, index: usize, bpm: f32) {
        self.set_rate(division_hz(index, bpm));
    }
    /// Phase offset in turns, e.g. 0.25 between left and right. Ignored by the random shapes.
    pub fn set_phase_offset(&mut self, turns: f32) {
        self.offset = turns - turns.floor();
    }
    /// Locks the cycle to the host: `beats` is the transport position in quarter notes.
    pub fn sync_to_beats(&mut self, beats: f64, division: usize) {
        let p = beats / DIVISIONS[division.min(DIVISIONS.len() - 1)].1 as f64;
        self.phase = p - p.floor();
    }
    /// Value at the current phase plus an extra offset in turns, without advancing.
    #[inline]
    pub fn peek(&self, extra: f32) -> f32 {
        let p = self.phase as f32 + self.offset + extra;
        let wrapped = || p - p.floor();
        match self.shape {
            LfoShape::Sine => sin_turns(p), // wraps by itself, without a call to `floor`
            LfoShape::Triangle => triangle(wrapped()),
            LfoShape::SawUp => 2.0 * wrapped() - 1.0,
            LfoShape::SawDown => 1.0 - 2.0 * wrapped(),
            LfoShape::Square => {
                if wrapped() < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            LfoShape::SampleHold => self.next,
            LfoShape::SmoothRandom => {
                let t = self.phase as f32;
                self.prev + (self.next - self.prev) * (t * t * t * (t * (t * 6.0 - 15.0) + 10.0))
            }
        }
    }
    /// Current value in -1..1, then advances.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        let out = self.peek(0.0);
        self.phase += self.inc;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.prev = self.next;
            self.next = self.rng.bipolar();
        }
        out
    }
}
