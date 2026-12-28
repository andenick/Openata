//! Dynamics: level detection, gain computers, release styles, limiter, gate, transients.
//!
//! A compressor is `detector -> GainComputer (dB in, dB out) -> release smoother -> db_to_lin`.
//! [`Compressor`] wires that up; build your own from the parts for anything unusual.

use crate::util::{db_to_lin, dot, flush, kaiser, lin_to_db, sinc, time_coef};

/// Level measured by an [`EnvelopeFollower`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detector {
    /// Rectified peak.
    Peak,
    /// Root mean square over about 10 ms (settable), before attack and release.
    Rms,
}

/// Level detector with separate attack and release time constants (63 % of a step).
#[derive(Clone, Debug)]
pub struct EnvelopeFollower {
    sr: f32,
    mode: Detector,
    rms_ms: f32,
    att: f64,
    rel: f64,
    win: f64,
    sq: f64,
    env: f64,
}

impl EnvelopeFollower {
    /// Creates a follower with 5 ms attack and 100 ms release at 48 kHz.
    pub fn new(mode: Detector) -> Self {
        let mut e = Self {
            sr: 48000.0,
            mode,
            rms_ms: 10.0,
            att: 1.0,
            rel: 1.0,
            win: 1.0,
            sq: 0.0,
            env: 0.0,
        };
        e.prepare(48000.0);
        e.set_times(5.0, 100.0);
        e
    }
    /// Sets the sample rate and clears state. Call [`set_times`](Self::set_times) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        self.win = time_coef(self.rms_ms, sample_rate);
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.sq = 0.0;
        self.env = 0.0;
    }
    /// Attack and release in ms. Zero is instant.
    pub fn set_times(&mut self, attack_ms: f32, release_ms: f32) {
        self.att = time_coef(attack_ms, self.sr);
        self.rel = time_coef(release_ms, self.sr);
    }
    /// Averaging time constant of the RMS detector.
    pub fn set_rms_window(&mut self, ms: f32) {
        self.rms_ms = ms;
        self.win = time_coef(ms, self.sr);
    }
    /// Feeds one sample and returns the linear envelope.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let x = flush(x as f64);
        let level = match self.mode {
            Detector::Peak => x.abs(),
            Detector::Rms => {
                self.sq = flush(self.sq + self.win * (x * x - self.sq));
                self.sq.sqrt()
            }
        };
        let c = if level > self.env { self.att } else { self.rel };
        self.env = flush(self.env + c * (level - self.env));
        self.env as f32
    }
    /// Current linear envelope.
    #[inline]
    pub fn value(&self) -> f32 {
        self.env as f32
    }
}

/// Static curve of a compressor or downward expander with a quadratic soft knee.
///
/// Reference: D. Giannoulis, M. Massberg, J. Reiss, "Digital Dynamic Range Compressor Design"
/// (JAES, 2012).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GainComputer {
    /// Threshold in dB.
    pub threshold_db: f32,
    /// Ratio, 1 or more. `f32::INFINITY` limits.
    pub ratio: f32,
    /// Total knee width in dB; 0 is a hard knee.
    pub knee_db: f32,
}

impl GainComputer {
    /// Creates a curve.
    pub fn new(threshold_db: f32, ratio: f32, knee_db: f32) -> Self {
        Self {
            threshold_db,
            ratio,
            knee_db,
        }
    }
    #[inline]
    fn knee(&self, over: f32) -> f32 {
        let w = self.knee_db.max(0.0);
        if 2.0 * over <= -w {
            0.0
        } else if 2.0 * over < w {
            (over + 0.5 * w).powi(2) / (2.0 * w)
        } else {
            over
        }
    }
    /// Gain change in dB (0 or negative) for an input level: attenuates above the threshold.
    #[inline]
    pub fn compress_db(&self, level_db: f32) -> f32 {
        -self.knee(level_db - self.threshold_db) * (1.0 - 1.0 / self.ratio.max(1.0))
    }
    /// Gain change in dB (0 or negative) for an input level: attenuates below the threshold.
    #[inline]
    pub fn expand_db(&self, level_db: f32) -> f32 {
        -self.knee(self.threshold_db - level_db) * (self.ratio.clamp(1.0, 1000.0) - 1.0)
    }
}

/// How gain reduction recovers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Release {
    /// One time constant.
    Fixed {
        /// Time constant in ms.
        ms: f32,
    },
    /// Program dependent: recovers fast after a short peak, slowly after sustained compression.
    /// A slow envelope charges over about 200 ms and holds the gain down.
    Auto {
        /// Fast time constant in ms (the slow one is 12 times longer).
        ms: f32,
    },
    /// Optical-cell style: half the reduction recovers in about 70 ms, the rest over 0.5 to 5 s, the
    /// longer the cell has been lit. Inspired by published LA-2A behaviour; not a circuit model.
    Opto,
}

/// Smooths a gain reduction signal in dB (0 or negative) with attack and a [`Release`] style.
#[derive(Clone, Debug)]
pub struct GainSmoother {
    sr: f32,
    release: Release,
    att: f64,
    rel: f64,
    slow_att: f64,
    slow_rel: f64,
    fast: f64,
    slow: f64,
    memory: f64,
    mem_coef: f64,
}

impl GainSmoother {
    /// Creates a smoother with 5 ms attack and 100 ms release at 48 kHz.
    pub fn new() -> Self {
        let mut s = Self {
            sr: 48000.0,
            release: Release::Fixed { ms: 100.0 },
            att: 1.0,
            rel: 1.0,
            slow_att: 1.0,
            slow_rel: 1.0,
            fast: 0.0,
            slow: 0.0,
            memory: 0.0,
            mem_coef: 0.0,
        };
        s.set(5.0, Release::Fixed { ms: 100.0 });
        s
    }
    /// Sets the sample rate and clears state. Call [`set`](Self::set) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.fast = 0.0;
        self.slow = 0.0;
        self.memory = 0.0;
    }
    /// Attack time constant and release style.
    pub fn set(&mut self, attack_ms: f32, release: Release) {
        self.release = release;
        self.att = time_coef(attack_ms, self.sr);
        match release {
            Release::Fixed { ms } => self.rel = time_coef(ms, self.sr),
            Release::Auto { ms } => {
                self.rel = time_coef(ms, self.sr);
                self.slow_att = time_coef(200.0, self.sr);
                self.slow_rel = time_coef(ms * 12.0, self.sr);
            }
            Release::Opto => {
                self.rel = time_coef(45.0, self.sr);
                self.mem_coef = time_coef(4000.0, self.sr);
            }
        }
    }
    /// Moves towards `target_db` (0 or negative) and returns the smoothed gain in dB.
    #[inline]
    pub fn tick(&mut self, target_db: f32) -> f32 {
        let t = flush(-target_db as f64).max(0.0); // positive reduction
        let out = match self.release {
            Release::Fixed { .. } => {
                let c = if t > self.fast { self.att } else { self.rel };
                self.fast = flush(self.fast + c * (t - self.fast));
                self.fast
            }
            Release::Auto { .. } => {
                let c = if t > self.fast { self.att } else { self.rel };
                self.fast = flush(self.fast + c * (t - self.fast));
                let c = if t > self.slow {
                    self.slow_att
                } else {
                    self.slow_rel
                };
                self.slow = flush(self.slow + c * (t - self.slow));
                self.fast.max(self.slow)
            }
            Release::Opto => {
                let c = if t > self.fast { self.att } else { self.rel };
                self.fast = flush(self.fast + c * (t - self.fast));
                // Memory 0..1 of how strongly and how long the cell has been lit.
                let lit = (t / 10.0).min(1.0);
                self.memory = flush(self.memory + self.mem_coef * (lit - self.memory));
                let c = if t > self.slow {
                    self.att
                } else {
                    1.0 / ((0.4 + 4.6 * self.memory) * self.sr as f64)
                };
                self.slow = flush(self.slow + c * (t - self.slow));
                0.6 * self.fast + 0.4 * self.slow
            }
        };
        -out as f32
    }
    /// Current gain in dB (0 or negative).
    #[inline]
    pub fn gain_db(&self) -> f32 {
        -match self.release {
            Release::Fixed { .. } => self.fast,
            Release::Auto { .. } => self.fast.max(self.slow),
            Release::Opto => 0.6 * self.fast + 0.4 * self.slow,
        } as f32
    }
}

/// Ready-made feed-forward compressor gain: detector, curve and release in one.
///
/// `tick` takes the sidechain and returns a linear gain for the audio, so stereo linking is just
/// `let g = comp.tick(l.abs().max(r.abs()))`.
#[derive(Clone, Debug)]
pub struct Compressor {
    /// Static curve; change it freely.
    pub curve: GainComputer,
    detector: EnvelopeFollower,
    smoother: GainSmoother,
}

impl Compressor {
    /// Creates a compressor: -18 dB, 4:1, 6 dB knee, 5 ms attack, 100 ms release.
    pub fn new(mode: Detector) -> Self {
        let mut detector = EnvelopeFollower::new(mode);
        detector.set_times(0.0, 0.0);
        Self {
            curve: GainComputer::new(-18.0, 4.0, 6.0),
            detector,
            smoother: GainSmoother::new(),
        }
    }
    /// Sets the sample rate and clears state. Call [`set_times`](Self::set_times) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.detector.prepare(sample_rate);
        self.detector.set_times(0.0, 0.0);
        self.smoother.prepare(sample_rate);
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.detector.reset();
        self.smoother.reset();
    }
    /// Attack time constant and release style.
    pub fn set_times(&mut self, attack_ms: f32, release: Release) {
        self.smoother.set(attack_ms, release);
    }
    /// Feeds the sidechain and returns the linear gain to apply.
    #[inline]
    pub fn tick(&mut self, sidechain: f32) -> f32 {
        let level = lin_to_db(self.detector.tick(sidechain));
        db_to_lin(self.smoother.tick(self.curve.compress_db(level)))
    }
    /// Current gain change in dB (0 or negative), for a meter.
    pub fn gain_db(&self) -> f32 {
        self.smoother.gain_db()
    }
}

/// Interpolating peak detector shared by the limiter and the true-peak meter: polyphase
/// Kaiser-windowed sinc with `T` taps per phase, in the manner of ITU-R BS.1770-4 Annex 2.
#[derive(Clone, Debug)]
pub(crate) struct InterSample<const T: usize> {
    taps: [[f32; T]; 7],
    phases: usize, // interpolated points between two samples
    hist: [f32; T],
}

impl<const T: usize> InterSample<T> {
    /// The peak returned covers the interval between the samples `DELAY` and `DELAY - 1` ago.
    pub(crate) const DELAY: usize = T / 2;
    /// `factor` 2, 4 or 8 times oversampling.
    pub(crate) fn new(factor: usize, beta: f64) -> Self {
        let mut taps = [[0.0; T]; 7];
        for (p, row) in taps.iter_mut().enumerate().take(factor - 1) {
            let frac = (p + 1) as f64 / factor as f64;
            // hist[i] is i samples old; the wanted point is DELAY - frac samples old.
            let t: [f64; T] = std::array::from_fn(|i| {
                let d = i as f64 - (Self::DELAY as f64 - frac);
                sinc(d) * kaiser(d / Self::DELAY as f64, beta)
            });
            let s: f64 = t.iter().sum();
            *row = t.map(|v| (v / s) as f32);
        }
        Self {
            taps,
            phases: factor - 1,
            hist: [0.0; T],
        }
    }
    pub(crate) fn reset(&mut self) {
        self.hist = [0.0; T];
    }
    #[inline]
    fn push(&mut self, x: f32) -> f32 {
        self.hist.copy_within(0..T - 1, 1);
        self.hist[0] = x;
        self.hist[Self::DELAY].abs()
    }
    /// Largest magnitude among the sample `DELAY` ago and the points that follow it.
    #[inline]
    pub(crate) fn tick(&mut self, x: f32) -> f32 {
        let mut p = self.push(x);
        for t in &self.taps[..self.phases] {
            p = p.max(dot(t, &self.hist).abs());
        }
        p
    }
}

/// Detector used by the limiter; longer than the meter's, because clipped noise and bright cymbals have
/// much of their peaks right below half the sample rate.
type LimiterDetector = InterSample<96>;
/// Samples the sound waits beyond the lookahead when only sample peaks are looked at.
const SAMPLE_DELAY: usize = 16;

/// Stereo-linked lookahead limiter with optional true-peak detection.
///
/// The gain needed at each sample is held over the lookahead window (sliding minimum), released
/// exponentially, then averaged by two cascaded moving averages that together span the window. The
/// result is smooth and by construction never larger than any gain needed inside it, so sample
/// peaks cannot exceed the ceiling. With true-peak detection, inter-sample peaks are
/// measured with 96 taps at a rate of at least 350 kHz. The changing gain can create new ones, so allow about
/// 0.2 dB below a hard true-peak specification for dense, bright material.
#[derive(Clone, Debug)]
pub struct Limiter {
    sr: f32,
    ceiling: f32,
    true_peak: bool,
    rel: f64,
    isp: [LimiterDetector; 2],
    prev_peak: f32,
    audio: Vec<(f32, f32)>,
    audio_pos: usize,
    queue: Vec<(u64, f32)>, // monotonic ring buffer for the sliding minimum
    q_head: usize,
    q_len: usize,
    window: usize,
    time: u64,
    env: f64,
    boxes: [MovingAverage; 2],
    gain: f32,
}

/// Moving average over fixed-point values, so the running sum never drifts.
#[derive(Clone, Debug)]
struct MovingAverage {
    buf: Vec<u32>,
    pos: usize,
    sum: u64,
}

const FIX: f64 = 2_147_483_648.0; // 1.0 in 1.31 fixed point

impl MovingAverage {
    fn new(n: usize) -> Self {
        let mut m = Self {
            buf: vec![0; n.max(1)],
            pos: 0,
            sum: 0,
        };
        m.reset();
        m
    }
    fn reset(&mut self) {
        self.buf.fill(FIX as u32);
        self.sum = FIX as u64 * self.buf.len() as u64;
    }
    #[inline]
    fn tick(&mut self, x: u32) -> u32 {
        self.sum = self.sum + x as u64 - self.buf[self.pos] as u64;
        self.buf[self.pos] = x;
        self.pos = if self.pos + 1 == self.buf.len() {
            0
        } else {
            self.pos + 1
        };
        (self.sum / self.buf.len() as u64) as u32
    }
}

impl Limiter {
    /// Creates a limiter: 0 dB ceiling, 100 ms release, true peak on, 5 ms lookahead at 48 kHz.
    pub fn new() -> Self {
        let mut l = Self {
            sr: 48000.0,
            ceiling: 1.0,
            true_peak: true,
            rel: 0.0,
            isp: std::array::from_fn(|_| LimiterDetector::new(8, 7.0)),
            prev_peak: 0.0,
            audio: Vec::new(),
            audio_pos: 0,
            queue: Vec::new(),
            q_head: 0,
            q_len: 0,
            window: 1,
            time: 0,
            env: 1.0,
            boxes: [MovingAverage::new(1), MovingAverage::new(1)],
            gain: 1.0,
        };
        l.prepare(48000.0, 5.0);
        l
    }
    /// Allocates for the lookahead (0.1 ms or more) and resets.
    pub fn prepare(&mut self, sample_rate: f32, lookahead_ms: f32) {
        self.sr = sample_rate;
        let n = ((lookahead_ms * 0.001 * sample_rate).round() as usize).max(4);
        let (a, b) = (n / 2, n - n / 2);
        let factor = if sample_rate < 80_000.0 {
            8
        } else if sample_rate < 160_000.0 {
            4
        } else {
            2
        };
        self.isp = std::array::from_fn(|_| LimiterDetector::new(factor, 7.0));
        // Averages of length a and b together reach a + b - 1 samples.
        self.boxes = [MovingAverage::new(a), MovingAverage::new(b)];
        self.window = n;
        self.queue = vec![(0, 1.0); n + 2];
        let wait = if self.true_peak {
            LimiterDetector::DELAY
        } else {
            SAMPLE_DELAY
        };
        self.audio = vec![(0.0, 0.0); n - 1 + wait];
        self.audio_pos = 0;
        self.set_release_ms(100.0);
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.isp.iter_mut().for_each(LimiterDetector::reset);
        self.boxes.iter_mut().for_each(MovingAverage::reset);
        self.audio.fill((0.0, 0.0));
        self.prev_peak = 0.0;
        self.q_len = 0;
        self.time = 0;
        self.env = 1.0;
        self.gain = 1.0;
    }
    /// Output ceiling in dB.
    pub fn set_ceiling_db(&mut self, db: f32) {
        self.ceiling = db_to_lin(db);
    }
    /// Release time constant in ms.
    pub fn set_release_ms(&mut self, ms: f32) {
        self.rel = time_coef(ms, self.sr);
    }
    /// Detects inter-sample peaks when on. Call it before `prepare`: it takes 32 samples more latency.
    pub fn set_true_peak(&mut self, on: bool) {
        self.true_peak = on;
    }
    /// Latency in samples.
    pub fn latency(&self) -> usize {
        self.audio.len()
    }
    /// Current gain in dB (0 or negative), for a meter.
    pub fn gain_db(&self) -> f32 {
        lin_to_db(self.gain)
    }
    /// Processes one stereo sample. For mono pass the same value twice.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        let (l, r) = (crate::util::flush32(l), crate::util::flush32(r));
        let delayed = self.audio[self.audio_pos];
        self.audio[self.audio_pos] = (l, r);
        self.audio_pos = if self.audio_pos + 1 == self.audio.len() {
            0
        } else {
            self.audio_pos + 1
        };

        // Peak around the sample that has to be turned down by the end of the lookahead. An inter-sample
        // peak belongs to both of its neighbours, so include the previous interval.
        let here = if self.true_peak {
            self.isp[0].tick(l).max(self.isp[1].tick(r))
        } else {
            let (l, r) = self.audio[(self.audio_pos + self.window - 2) % self.audio.len()];
            l.abs().max(r.abs())
        };
        let p = here.max(self.prev_peak);
        self.prev_peak = if self.true_peak { here } else { 0.0 };
        let need = if p > self.ceiling {
            self.ceiling / p
        } else {
            1.0
        };

        // Sliding minimum over `window` samples (monotonic queue).
        let cap = self.queue.len();
        while self.q_len > 0 && self.queue[(self.q_head + self.q_len - 1) % cap].1 >= need {
            self.q_len -= 1;
        }
        self.queue[(self.q_head + self.q_len) % cap] = (self.time, need);
        self.q_len += 1;
        if self.queue[self.q_head].0 + self.window as u64 <= self.time {
            self.q_head = (self.q_head + 1) % cap;
            self.q_len -= 1;
        }
        self.time += 1;
        let hold = self.queue[self.q_head].1 as f64;

        self.env = if hold < self.env {
            hold
        } else {
            self.env + self.rel * (hold - self.env)
        };
        // Rounding down keeps the guarantee.
        let g = self.boxes[0].tick((self.env * FIX) as u32);
        let g = self.boxes[1].tick(g);
        self.gain = (g as f64 / FIX) as f32;
        let c = self.ceiling;
        // The clamp only catches the last bit of f32 rounding.
        (
            crate::util::limit(delayed.0 * self.gain, -c, c),
            crate::util::limit(delayed.1 * self.gain, -c, c),
        )
    }
}

/// Noise gate with hysteresis, hold and range. Returns a gain, so it can be keyed externally.
#[derive(Clone, Debug)]
pub struct Gate {
    sr: f32,
    detector: EnvelopeFollower,
    open_at: f32,
    close_at: f32,
    floor_db: f32,
    hold: u32,
    held: u32,
    open: bool,
    att: f64,
    rel: f64,
    gain_db: f64,
}

impl Gate {
    /// Creates a gate: opens at -40 dB, closes 6 dB lower, 1/50/100 ms, 80 dB range.
    pub fn new() -> Self {
        let mut g = Self {
            sr: 48000.0,
            detector: EnvelopeFollower::new(Detector::Peak),
            open_at: 0.0,
            close_at: 0.0,
            floor_db: -80.0,
            hold: 0,
            held: 0,
            open: false,
            att: 1.0,
            rel: 1.0,
            gain_db: -80.0,
        };
        g.prepare(48000.0);
        g.set_threshold(-40.0, 6.0, 80.0);
        g.set_times(1.0, 50.0, 100.0);
        g
    }
    /// Sets the sample rate and resets. Call [`set_times`](Self::set_times) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        self.detector.prepare(sample_rate);
        self.detector.set_times(0.05, 10.0);
        self.reset();
    }
    /// Closes the gate at once.
    pub fn reset(&mut self) {
        self.detector.reset();
        self.open = false;
        self.held = 0;
        self.gain_db = self.floor_db as f64;
    }
    /// Opening threshold, how far below it the gate closes, and attenuation when closed (all dB).
    pub fn set_threshold(&mut self, open_db: f32, hysteresis_db: f32, range_db: f32) {
        self.open_at = db_to_lin(open_db);
        self.close_at = db_to_lin(open_db - hysteresis_db.max(0.0));
        self.floor_db = -range_db.clamp(0.0, 120.0);
    }
    /// Attack and release time constants (in the dB domain) and hold time.
    pub fn set_times(&mut self, attack_ms: f32, hold_ms: f32, release_ms: f32) {
        // Attack has to cover the whole range, so a dB-domain constant is a fifth of the time.
        self.att = time_coef(attack_ms * 0.2, self.sr);
        self.rel = time_coef(release_ms, self.sr);
        self.hold = (hold_ms.max(0.0) * 0.001 * self.sr) as u32;
    }
    /// Feeds the key signal and returns the linear gain.
    #[inline]
    pub fn tick(&mut self, key: f32) -> f32 {
        let e = self.detector.tick(key);
        if e >= self.open_at || (self.open && e >= self.close_at) {
            self.open = true;
            self.held = self.hold;
        } else if self.held > 0 {
            self.held -= 1;
        } else {
            self.open = false;
        }
        let (goal, c) = if self.open {
            (0.0, self.att)
        } else {
            (self.floor_db as f64, self.rel)
        };
        self.gain_db += c * (goal - self.gain_db);
        db_to_lin(self.gain_db as f32)
    }
    /// True while open or holding.
    pub fn is_open(&self) -> bool {
        self.open
    }
    /// Current gain in dB.
    pub fn gain_db(&self) -> f32 {
        self.gain_db as f32
    }
}

/// Result of a [`TransientDetector`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Transient {
    /// How far the fast envelope is above the slow one, in dB: positive during attacks.
    pub attack_db: f32,
    /// How far a slow-release envelope is above the normal one, in dB: positive during tails.
    pub sustain_db: f32,
    /// True for one sample when an attack begins.
    pub onset: bool,
}

/// Level-independent transient detector from envelope differences. Peaks are held for a few
/// milliseconds first, so steady low notes read as steady.
///
/// A transient shaper is `x * db_to_lin(attack_amount * t.attack_db + sustain_amount * t.sustain_db)`
/// with amounts of -1..1.
#[derive(Clone, Debug)]
pub struct TransientDetector {
    env: [EnvelopeFollower; 4],
    threshold: f32,
    floor: f32,
    armed: bool,
    /// Highest level since the last onset, and the lowest once it fell from there.
    top: f32,
    low: f32,
    wait: u32,
    sr: f32,
    hold: [f32; 2],
    held: u32,
}

impl TransientDetector {
    /// Creates a detector at 48 kHz with a 6 dB onset threshold.
    pub fn new() -> Self {
        let mut t = Self {
            env: std::array::from_fn(|_| EnvelopeFollower::new(Detector::Peak)),
            threshold: 6.0,
            floor: 1e-3,
            armed: true,
            top: 0.0,
            low: f32::INFINITY,
            wait: 0,
            sr: 48000.0,
            hold: [0.0; 2],
            held: 0,
        };
        t.prepare(48000.0);
        t
    }
    /// Sets the sample rate and clears state.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        // fast attack, slow attack (same release); normal release, long release (same attack)
        for (e, (a, r)) in
            self.env
                .iter_mut()
                .zip([(0.5, 60.0), (20.0, 60.0), (1.0, 60.0), (1.0, 400.0)])
        {
            e.prepare(sample_rate);
            e.set_times(a, r);
        }
        self.reset();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.env.iter_mut().for_each(|e| e.reset());
        self.armed = true;
        (self.top, self.low) = (0.0, f32::INFINITY);
        self.wait = 0;
        self.hold = [0.0; 2];
        self.held = 0;
    }
    /// Onset threshold (dB of envelope difference) and the level below which nothing triggers.
    pub fn set_sensitivity(&mut self, threshold_db: f32, floor_db: f32) {
        self.threshold = threshold_db.max(0.1);
        self.floor = db_to_lin(floor_db);
    }
    /// Feeds one sample. Differences are limited to 0..24 dB.
    #[inline]
    pub fn tick(&mut self, x: f32) -> Transient {
        // Hold peaks for 6 to 12 ms, so the envelopes do not follow the waveform of low notes.
        self.held += 1;
        if self.held as f32 >= 0.006 * self.sr {
            self.held = 0;
            self.hold = [0.0, self.hold[0]];
        }
        self.hold[0] = self.hold[0].max(x.abs());
        let x = self.hold[0].max(self.hold[1]);
        let e: [f32; 4] = std::array::from_fn(|i| self.env[i].tick(x));
        let diff = |a: f32, b: f32| {
            // The small bias fades the effect out for signals under about -90 dB.
            (20.0 * ((a + 3e-5) / (b + 3e-5)).log10()).clamp(0.0, 24.0)
        };
        let attack_db = diff(e[0], e[1]);
        let mut onset = false;
        self.wait = self.wait.saturating_sub(1);
        // After a short hit both envelopes fall side by side, so their difference stays large and says
        // nothing about the next one. That one shows in a rise from the lowest level in between.
        if self.wait > 0 {
            (self.top, self.low) = (e[0], f32::INFINITY);
        } else if e[0] < 0.7 * self.top {
            self.low = self.low.min(e[0]);
        } else {
            self.top = self.top.max(e[0]);
        }
        let rose = diff(e[0], self.low) > self.threshold;
        if (self.armed || rose) && self.wait == 0 && attack_db > self.threshold && e[0] > self.floor {
            onset = true;
            self.armed = false;
            self.wait = (0.03 * self.sr) as u32;
        } else if attack_db < self.threshold * 0.5 {
            self.armed = true;
        }
        Transient {
            attack_db,
            sustain_db: diff(e[3], e[2]),
            onset,
        }
    }
}
