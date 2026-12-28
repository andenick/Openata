//! Delay lines and delay-based effects.

use crate::osc::{Lfo, LfoShape};
use crate::util::{PanLaw, flush32, time_coef};

/// Four-point, third-order Hermite (Catmull-Rom) interpolation between `x0` (t = 0) and `x1` (t = 1).
#[inline]
pub fn hermite(xm1: f32, x0: f32, x1: f32, x2: f32, t: f32) -> f32 {
    let c1 = 0.5 * (x1 - xm1);
    let c2 = xm1 - 2.5 * x0 + 2.0 * x1 - 0.5 * x2;
    let c3 = 0.5 * (x2 - xm1) + 1.5 * (x0 - x1);
    ((c3 * t + c2) * t + c1) * t + x0
}

/// Circular buffer with fractional reads.
///
/// [`push`](Self::push) writes a sample; `read_*(0.0)` then returns that same sample and
/// `read_*(d)` the one `d` samples earlier. For a feedback loop, read first and push after:
/// the loop time is then `d + 1`.
#[derive(Clone, Debug)]
pub struct DelayLine {
    buf: Vec<f32>,
    mask: usize,
    pos: usize,
    max: usize,
}

impl DelayLine {
    /// Creates a minimal line; call [`prepare`](Self::prepare) before use.
    pub fn new() -> Self {
        Self::with_capacity(1)
    }
    /// Creates a line able to delay by `max_samples`.
    pub fn with_capacity(max_samples: usize) -> Self {
        let n = (max_samples + 4).next_power_of_two();
        Self {
            buf: vec![0.0; n],
            mask: n - 1,
            pos: 0,
            max: max_samples,
        }
    }
    /// Allocates for delays up to `max_ms`.
    pub fn prepare(&mut self, sample_rate: f32, max_ms: f32) {
        *self =
            Self::with_capacity((sample_rate as f64 * max_ms as f64 * 0.001).ceil() as usize + 1);
    }
    /// Clears the contents.
    pub fn reset(&mut self) {
        self.buf.fill(0.0);
    }
    /// Longest delay in samples. Longer reads are clamped.
    pub fn max_delay(&self) -> usize {
        self.max
    }
    /// Writes one sample.
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.pos = (self.pos + 1) & self.mask;
        self.buf[self.pos] = flush32(x);
    }
    /// Reads at a whole number of samples.
    #[inline]
    pub fn read(&self, delay: usize) -> f32 {
        self.at(delay.min(self.max))
    }
    #[inline]
    fn at(&self, delay: usize) -> f32 {
        self.buf[self.pos.wrapping_sub(delay) & self.mask]
    }
    /// Reads with linear interpolation: cheap, dulls highs (-3 dB at sr/4 for a half-sample delay).
    #[inline]
    pub fn read_linear(&self, delay: f32) -> f32 {
        let d = crate::util::limit(delay, 0.0, self.max as f32);
        let i = d as usize;
        let t = d - i as f32;
        let a = self.at(i);
        a + t * (self.at(i + 1) - a)
    }
    /// Reads with Hermite interpolation: the default for modulated delays. For `delay < 1` the
    /// missing future sample is replaced by the newest one.
    #[inline]
    pub fn read_cubic(&self, delay: f32) -> f32 {
        let ([a, b, c, d], t) = self.around(delay);
        hermite(a, b, c, d, t)
    }
    /// The four samples around `delay`, newest first, and the fraction, for [`hermite`].
    #[inline]
    pub(crate) fn around(&self, delay: f32) -> ([f32; 4], f32) {
        let d = crate::util::limit(delay, 0.0, self.max as f32);
        let i = d as i32; // a single instruction, unlike `usize`
        let k = i as usize;
        let newer = if k == 0 { self.at(0) } else { self.at(k - 1) };
        ([newer, self.at(k), self.at(k + 1), self.at(k + 2)], d - i as f32)
    }
}

/// First-order Thiran allpass: a fractional delay with perfectly flat magnitude.
///
/// Put it in series with a whole-sample delay in tuned feedback loops. Reference: Laakso et al.,
/// "Splitting the Unit Delay" (IEEE SP Magazine, 1996). Fast modulation causes transients; use
/// [`DelayLine::read_cubic`] for vibrato and chorus.
#[derive(Clone, Debug, Default)]
pub struct Thiran {
    a: f64,
    x1: f64,
    y1: f64,
}

impl Thiran {
    /// Creates a one-sample delay.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the low-frequency delay in samples; accurate over the widest band for 0.5..1.5.
    #[inline]
    pub fn set_delay(&mut self, samples: f32) {
        let d = samples.clamp(0.05, 2.0) as f64;
        self.a = (1.0 - d) / (1.0 + d);
    }
    /// Sets the coefficient so that the phase delay is exactly `samples` at `freq`.
    pub fn set_delay_at(&mut self, samples: f64, freq: f32, sample_rate: f32) {
        // Solving arg H = -w·d for H = (a + z^-1)/(1 + a·z^-1).
        let w = std::f64::consts::TAU * freq as f64 / sample_rate as f64;
        let d = samples.clamp(0.05, 2.0);
        self.a = (((1.0 - d) * w * 0.5).sin() / ((1.0 + d) * w * 0.5).sin()).clamp(-0.98, 0.98);
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let x = x as f64;
        let y = self.a * (x - self.y1) + self.x1;
        self.x1 = x;
        self.y1 = crate::util::flush(y);
        y as f32
    }
}

/// One output of a [`MultiTap`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tap {
    /// Delay in ms.
    pub time_ms: f32,
    /// Linear gain.
    pub gain: f32,
    /// Pan, -1..1 (equal power).
    pub pan: f32,
}

/// Mono-in, stereo-out delay with up to 16 taps. Tap changes glide over about 50 ms.
#[derive(Clone, Debug)]
pub struct MultiTap {
    line: DelayLine,
    taps: [(f32, f32, f32); Self::MAX_TAPS], // current delay, left gain, right gain
    goal: [(f32, f32, f32); Self::MAX_TAPS],
    count: usize,
    sr: f32,
    coef: f32,
}

impl MultiTap {
    /// Largest number of taps.
    pub const MAX_TAPS: usize = 16;
    /// Creates a delay without taps.
    pub fn new() -> Self {
        Self {
            line: DelayLine::new(),
            taps: [(0.0, 0.0, 0.0); Self::MAX_TAPS],
            goal: [(0.0, 0.0, 0.0); Self::MAX_TAPS],
            count: 0,
            sr: 48000.0,
            coef: 1.0,
        }
    }
    /// Allocates for tap times up to `max_ms`.
    pub fn prepare(&mut self, sample_rate: f32, max_ms: f32) {
        self.sr = sample_rate;
        self.line.prepare(sample_rate, max_ms);
        self.coef = time_coef(15.0, sample_rate) as f32;
    }
    /// Clears the line and completes glides.
    pub fn reset(&mut self) {
        self.line.reset();
        self.taps = self.goal;
    }
    /// Sets the taps (at most 16 are used). Removed taps fade out.
    pub fn set_taps(&mut self, taps: &[Tap]) {
        for i in 0..Self::MAX_TAPS {
            if let Some(t) = taps.get(i) {
                let (l, r) = PanLaw::EqualPower.gains(t.pan);
                self.goal[i] = (t.time_ms.max(0.0) * 0.001 * self.sr, t.gain * l, t.gain * r);
                if i >= self.count {
                    self.taps[i].0 = self.goal[i].0;
                }
            } else {
                self.goal[i].1 = 0.0;
                self.goal[i].2 = 0.0;
            }
        }
        self.count = self.count.max(taps.len().min(Self::MAX_TAPS));
    }
    /// Pushes `x` and returns the stereo sum of the taps.
    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        self.line.push(x);
        let (mut l, mut r) = (0.0, 0.0);
        for (t, g) in self.taps[..self.count].iter_mut().zip(&self.goal) {
            t.0 += self.coef * (g.0 - t.0);
            t.1 = flush32(t.1 + self.coef * (g.1 - t.1));
            t.2 = flush32(t.2 + self.coef * (g.2 - t.2));
            let v = self.line.read_cubic(t.0);
            l += v * t.1;
            r += v * t.2;
        }
        (l, r)
    }
}

/// Delay with LFO modulation and feedback: chorus, flanger, vibrato, wobbly echo.
#[derive(Clone, Debug)]
pub struct ModDelay {
    line: DelayLine,
    lfo: Lfo,
    sr: f32,
    delay: f32,
    goal: f32,
    depth: f32,
    feedback: f32,
    coef: f32,
}

impl ModDelay {
    /// Creates a delay; `seed` drives random LFO shapes.
    pub fn new(seed: u64) -> Self {
        Self {
            line: DelayLine::new(),
            lfo: Lfo::new(seed),
            sr: 48000.0,
            delay: 0.0,
            goal: 0.0,
            depth: 0.0,
            feedback: 0.0,
            coef: 1.0,
        }
    }
    /// Allocates for total delays (time plus depth) up to `max_ms`.
    pub fn prepare(&mut self, sample_rate: f32, max_ms: f32) {
        self.sr = sample_rate;
        self.line.prepare(sample_rate, max_ms);
        self.lfo.prepare(sample_rate);
        self.coef = time_coef(30.0, sample_rate) as f32;
    }
    /// Clears the line and restarts the LFO.
    pub fn reset(&mut self) {
        self.line.reset();
        self.lfo.reset();
        self.delay = self.goal;
    }
    /// Centre time, modulation depth (± ms), rate and feedback (limited to ±0.99).
    /// Time and depth changes glide like tape.
    pub fn set(&mut self, time_ms: f32, depth_ms: f32, rate_hz: f32, feedback: f32) {
        self.goal = time_ms.max(0.0) * 0.001 * self.sr;
        self.depth = depth_ms.max(0.0) * 0.001 * self.sr;
        self.lfo.set_rate(rate_hz);
        self.feedback = feedback.clamp(-0.99, 0.99);
    }
    /// The LFO, to change its shape or phase offset (e.g. 0.25 apart for left and right).
    pub fn lfo(&mut self) -> &mut Lfo {
        &mut self.lfo
    }
    /// Pushes `x` and returns only the delayed signal.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        self.delay += self.coef * (self.goal - self.delay);
        let d = (self.delay + self.depth * self.lfo.tick()).max(1.0);
        // Read before push, so the loop delay is d (the read is d - 1 old at this point).
        let y = self.line.read_cubic(d - 1.0);
        self.line.push(x + y * self.feedback);
        y
    }
    /// Chooses the LFO shape.
    pub fn set_shape(&mut self, shape: LfoShape) {
        self.lfo.set_shape(shape);
    }
}
