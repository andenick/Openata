//! Physical models: plucked string, modal resonators, bowed string, blown reed.

use crate::delay::{DelayLine, Thiran};
use crate::util::{DcBlock, Rng, flush, flush32};
use std::f64::consts::TAU;

/// Plucked or externally excited string: a tuned delay loop with calibrated decay.
///
/// Extended Karplus-Strong (D. Jaffe and J. O. Smith, "Extensions of the Karplus-Strong
/// Plucked-String Algorithm", CMJ, 1983). The loop delay is corrected for the phase delay of the loss
/// filter, and the fraction is an allpass solved exactly at the fundamental. While the pitch moves,
/// the loop switches to a cubic interpolator, which bends without clicks.
#[derive(Clone, Debug)]
pub struct KarplusString {
    sr: f32,
    line: DelayLine,
    frac: Thiran,
    whole: usize,
    delay: f32,
    bend: f32,
    bend_step: f32,
    freq: f32,
    t60: f32,
    bright: f32,
    g: f64,
    a: f64,
    lp: f64,
    exc: DelayLine,
    exc_left: u32,
    exc_comb: f32,
    exc_lp: f32,
    exc_coef: f32,
    exc_gain: f32,
    rng: Rng,
}

impl KarplusString {
    /// Creates a string; call [`prepare`](Self::prepare) before use. `seed` varies the pluck noise.
    pub fn new(seed: u64) -> Self {
        let mut s = Self {
            sr: 48000.0,
            line: DelayLine::new(),
            frac: Thiran::new(),
            whole: 100,
            delay: 100.0,
            bend: 0.0,
            bend_step: 0.0,
            freq: 220.0,
            t60: 3.0,
            bright: 0.5,
            g: 0.99,
            a: 0.0,
            lp: 0.0,
            exc: DelayLine::new(),
            exc_left: 0,
            exc_comb: 1.0,
            exc_lp: 0.0,
            exc_coef: 1.0,
            exc_gain: 0.0,
            rng: Rng::new(seed),
        };
        s.prepare(48000.0, 20.0);
        s
    }
    /// Allocates for pitches down to `min_hz`.
    pub fn prepare(&mut self, sample_rate: f32, min_hz: f32) {
        self.sr = sample_rate;
        let ms = 1000.0 / min_hz.max(5.0) + 1.0;
        self.line.prepare(sample_rate, ms);
        self.exc.prepare(sample_rate, ms);
        self.bend_step = 1.0 / (0.02 * sample_rate);
        self.update();
        self.reset();
    }
    /// Silences the string.
    pub fn reset(&mut self) {
        self.line.reset();
        self.exc.reset();
        self.frac.reset();
        self.lp = 0.0;
        self.exc_left = 0;
        self.bend = 0.0;
    }
    /// Sets the pitch. May be called every sample for bends and vibrato.
    #[inline]
    pub fn set_freq(&mut self, hz: f32) {
        if hz != self.freq {
            self.freq = hz;
            self.bend = 1.0;
            self.update();
        }
    }
    /// `t60_s` is the decay time of the fundamental; `brightness` 0..1 controls how long the upper
    /// partials last. Brightness is raised automatically where a duller string could not ring for
    /// the requested time.
    pub fn set_decay(&mut self, t60_s: f32, brightness: f32) {
        self.t60 = t60_s.max(0.01);
        self.bright = brightness.clamp(0.0, 1.0);
        self.update();
    }
    fn update(&mut self) {
        let sr = self.sr as f64;
        let f = crate::util::limit64(self.freq as f64, 5.0, sr * 0.2);
        let w = TAU * f / sr;
        // Loop gain needed at the fundamental.
        let rho = 10f64.powf(-3.0 / (f * self.t60 as f64));
        // Loss filter g(1-a)/(1-a·z^-1). The gain at DC must stay below 1, which limits a.
        let (p, q) = (1.0 - rho * rho, 1.0 - rho * rho * w.cos());
        let a_max = p / (q + (q * q - p * p).max(0.0).sqrt());
        let a = (0.75 * (1.0 - self.bright as f64).powi(2)).min(a_max * 0.999);
        let mag = (1.0 - a) / (1.0 - 2.0 * a * w.cos() + a * a).sqrt();
        self.a = a;
        self.g = (rho / mag).min(0.999_999);
        let loss_delay = (a * w.sin()).atan2(1.0 - a * w.cos()) / w;
        let total = crate::util::limit64(
            1.0 / (f / sr) - loss_delay,
            2.6,
            self.line.max_delay() as f64 - 3.0,
        );
        self.whole = (total - 0.5) as usize;
        self.delay = total as f32;
        self.frac
            .set_delay_at(total - self.whole as f64, f as f32, self.sr);
    }
    /// Plucks with a noise burst one period long. `position` 0..0.5 is the point along the string
    /// (0.5 = middle, hollow), `hardness` 0..1 the brightness of the pick.
    pub fn pluck(&mut self, velocity: f32, position: f32, hardness: f32) {
        let period = self.sr / self.freq.max(5.0);
        self.exc_left = period.ceil() as u32;
        self.exc_comb = (period * position.clamp(0.0, 0.5)).max(1.0);
        self.exc_gain = velocity;
        let hz = 400.0 * 45f32.powf(hardness.clamp(0.0, 1.0));
        self.exc_coef = 1.0 - (-std::f32::consts::TAU * hz / self.sr).exp();
    }
    /// Advances one sample. `input` is an external excitation (0 for a plucked string).
    #[inline]
    pub fn tick(&mut self, input: f32) -> f32 {
        let burst = if self.exc_left > 0 {
            self.exc_left -= 1;
            self.rng.bipolar() * self.exc_gain
        } else {
            0.0
        };
        self.exc_lp = flush32(self.exc_lp + self.exc_coef * (burst - self.exc_lp));
        self.exc.push(self.exc_lp);
        // The reflection from the near end removes harmonics with a node at the pick position.
        let pick = self.exc_lp - self.exc.read_linear(self.exc_comb);

        let mut y = self.frac.tick(self.line.read(self.whole - 1));
        if self.bend > 0.0 {
            y += self.bend * (self.line.read_cubic(self.delay - 1.0) - y);
            self.bend = (self.bend - self.bend_step).max(0.0);
        }
        self.lp = flush(y as f64 + self.a * (self.lp - y as f64));
        let v = (self.g * self.lp) as f32 + pick + input;
        self.line.push(v);
        v
    }
}

/// Frequency ratios of the modes of simple bodies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalShape {
    /// Harmonic series (string, open pipe).
    Harmonic,
    /// Odd harmonics (stopped pipe).
    OddHarmonic,
    /// Free bar: glockenspiel, vibraphone without tuning (Euler-Bernoulli).
    Bar,
    /// Ideal circular membrane (zeros of Bessel functions).
    Membrane,
    /// Church bell with minor third (typical tuned partials).
    Bell,
}

impl ModalShape {
    /// Ratio of mode `i` (from 0) to the first mode.
    pub fn ratio(self, i: usize) -> f32 {
        const MEMBRANE: [f32; 12] = [
            1.0, 1.593, 2.136, 2.295, 2.653, 2.917, 3.155, 3.500, 3.598, 3.647, 4.059, 4.132,
        ];
        const BELL: [f32; 10] = [0.5, 1.0, 1.2, 1.5, 2.0, 2.5, 2.667, 3.0, 4.0, 5.333];
        // Beyond the tables, continue with the spacing of the last entries.
        let table = |t: &[f32], step: f32| {
            t.get(i)
                .copied()
                .unwrap_or_else(|| t[t.len() - 1] + step * (i + 1 - t.len()) as f32)
        };
        match self {
            Self::Harmonic => (i + 1) as f32,
            Self::OddHarmonic => (2 * i + 1) as f32,
            Self::Bar => match i {
                0 => 1.0,
                // Roots of cosh(x)cos(x) = 1 approach (i + 3/2)π; the first is 4.73004.
                _ => (((i as f32 + 1.5) * std::f32::consts::PI) / 4.730_04).powi(2),
            },
            Self::Membrane => table(&MEMBRANE, 0.17),
            Self::Bell => table(&BELL, 1.33),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Mode {
    re: f64,
    im: f64,
    c: f64,
    s: f64,
    gain: f64,
}

/// Bank of exponentially decaying sine modes.
///
/// Each mode is a damped complex rotation, so frequency and decay are exact and may change while
/// ringing. An impulse of height 1 starts a mode with amplitude `gain`.
#[derive(Clone, Debug)]
pub struct ModalBank {
    sr: f64,
    modes: Vec<Mode>,
    count: usize,
}

impl ModalBank {
    /// Creates an empty bank; call [`prepare`](Self::prepare) before use.
    pub fn new() -> Self {
        Self {
            sr: 48000.0,
            modes: Vec::new(),
            count: 0,
        }
    }
    /// Allocates `max_modes`.
    pub fn prepare(&mut self, sample_rate: f32, max_modes: usize) {
        self.sr = sample_rate as f64;
        self.modes = vec![Mode::default(); max_modes];
        self.count = 0;
    }
    /// Silences all modes, keeping their tuning.
    pub fn reset(&mut self) {
        for m in &mut self.modes {
            m.re = 0.0;
            m.im = 0.0;
        }
    }
    /// Sets one mode. Modes at or above 0.49 × sample rate are muted. Indices beyond the prepared
    /// maximum are ignored.
    pub fn set_mode(&mut self, index: usize, hz: f32, t60_s: f32, gain: f32) {
        let Some(m) = self.modes.get_mut(index) else {
            return;
        };
        let ok = hz > 0.0 && (hz as f64) < 0.49 * self.sr;
        let r = 10f64.powf(-3.0 / (t60_s.max(1e-4) as f64 * self.sr));
        let (s, c) = (TAU * hz as f64 / self.sr).sin_cos();
        m.c = r * c;
        m.s = r * s;
        m.gain = if ok { gain as f64 } else { 0.0 };
        if !ok {
            m.re = 0.0;
            m.im = 0.0;
        }
        self.count = self.count.max(index + 1);
    }
    /// Number of modes that run; lowering it silences the rest.
    pub fn set_count(&mut self, count: usize) {
        self.count = count.min(self.modes.len());
    }
    /// Tunes the first `count` modes to a shape. `t60_s` applies to the first mode; higher modes
    /// decay faster by `ratio^damping` (0 = all equal, 1 = typical, 2 = dull). `position` 0..0.5
    /// weights modes by where the body is struck.
    pub fn set_shape(
        &mut self,
        shape: ModalShape,
        hz: f32,
        t60_s: f32,
        damping: f32,
        position: f32,
        count: usize,
    ) {
        for i in 0..count.min(self.modes.len()) {
            let ratio = shape.ratio(i);
            let weight = (std::f32::consts::PI * (i + 1) as f32 * position.clamp(0.02, 0.5)).sin();
            let gain = weight.abs() / (i + 1) as f32;
            self.set_mode(i, hz * ratio, t60_s / ratio.max(1.0).powf(damping), gain);
        }
        self.set_count(count);
    }
    /// Advances one sample with excitation `x`.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let x = flush(x as f64);
        let mut out = 0.0;
        for m in &mut self.modes[..self.count] {
            let re = m.re + m.gain * x;
            let (r, i) = (re * m.c - m.im * m.s, re * m.s + m.im * m.c);
            m.re = flush(r);
            m.im = flush(i);
            out += i;
        }
        out as f32
    }
}

/// Bowed string: two waveguide segments joined at the bow by a friction curve.
///
/// Reference: M. McIntyre, R. Schumacher, J. Woodhouse, "On the Oscillations of Musical
/// Instruments" (JASA, 1983), in the waveguide form of J. O. Smith, "Physical Audio Signal
/// Processing". A simple model: one polarisation, no body, memoryless friction.
#[derive(Clone, Debug)]
pub struct BowedString {
    sr: f32,
    neck: DelayLine,
    bridge: DelayLine,
    neck_len: f32,
    bridge_len: f32,
    lp: f32,
    freq: f32,
    position: f32,
    velocity: f32,
    slope: f32,
}

impl BowedString {
    const LOSS: f32 = 0.95;
    const POLE: f32 = 0.35;
    /// Creates a string; call [`prepare`](Self::prepare) before use.
    pub fn new() -> Self {
        let mut b = Self {
            sr: 48000.0,
            neck: DelayLine::new(),
            bridge: DelayLine::new(),
            neck_len: 10.0,
            bridge_len: 10.0,
            lp: 0.0,
            freq: 220.0,
            position: 0.13,
            velocity: 0.0,
            slope: 3.0,
        };
        b.prepare(48000.0, 30.0);
        b
    }
    /// Allocates for pitches down to `min_hz`.
    pub fn prepare(&mut self, sample_rate: f32, min_hz: f32) {
        self.sr = sample_rate;
        let ms = 1000.0 / min_hz.max(5.0) + 1.0;
        self.neck.prepare(sample_rate, ms);
        self.bridge.prepare(sample_rate, ms);
        self.set_freq(self.freq);
        self.reset();
    }
    /// Silences the string.
    pub fn reset(&mut self) {
        self.neck.reset();
        self.bridge.reset();
        self.lp = 0.0;
    }
    /// Sets the pitch.
    pub fn set_freq(&mut self, hz: f32) {
        self.freq = crate::util::limit(hz, 10.0, self.sr * 0.1);
        let w = std::f32::consts::TAU * self.freq / self.sr;
        let delay = (Self::POLE * w.sin()).atan2(1.0 - Self::POLE * w.cos()) / w;
        let total = self.sr / self.freq - delay;
        self.bridge_len = (total * self.position).max(2.0);
        self.neck_len = (total - self.bridge_len).max(2.0);
    }
    /// Bow speed 0..1 (0 lifts the bow), pressure 0..1, and distance from the bridge 0.03..0.5.
    pub fn set_bow(&mut self, speed: f32, pressure: f32, position: f32) {
        self.velocity = 0.03 + 0.25 * speed.clamp(0.0, 1.0);
        if speed <= 0.0 {
            self.velocity = 0.0;
        }
        self.slope = 5.0 - 4.0 * pressure.clamp(0.0, 1.0);
        let position = position.clamp(0.03, 0.5);
        if position != self.position {
            self.position = position;
            self.set_freq(self.freq);
        }
    }
    /// Advances one sample.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        let b = self.bridge.read_cubic(self.bridge_len - 1.0);
        self.lp = flush32(b + Self::POLE * (self.lp - b));
        let from_bridge = -Self::LOSS * self.lp;
        let from_nut = -self.neck.read_cubic(self.neck_len - 1.0);
        let string = from_bridge + from_nut;
        let force = if self.velocity > 0.0 {
            // Friction falls as the bow slips faster: sticking near zero, sliding beyond.
            let slip = self.velocity - string;
            let grip = ((slip * self.slope).abs() + 0.75).powi(4).recip().min(1.0);
            slip * grip
        } else {
            0.0
        };
        self.neck.push(from_bridge + force);
        self.bridge.push(from_nut + force);
        b * 2.0
    }
}

/// Clarinet-like blown tube: one waveguide with an inverting open end and a pressure-controlled reed.
///
/// References: McIntyre, Schumacher, Woodhouse (as [`BowedString`]); J. O. Smith, "Efficient
/// Simulation of the Reed-Bore and Bow-String Mechanisms" (ICMC, 1986).
#[derive(Clone, Debug)]
pub struct ReedTube {
    sr: f32,
    bore: DelayLine,
    len: f32,
    freq: f32,
    last: f32,
    breath: f32,
    goal: f32,
    coef: f32,
    noise: f32,
    stiffness: f32,
    rng: Rng,
    dc: DcBlock,
}

impl ReedTube {
    /// Creates a tube; call [`prepare`](Self::prepare) before use.
    pub fn new(seed: u64) -> Self {
        let mut r = Self {
            sr: 48000.0,
            bore: DelayLine::new(),
            len: 100.0,
            freq: 220.0,
            last: 0.0,
            breath: 0.0,
            goal: 0.0,
            coef: 1.0,
            noise: 0.0,
            stiffness: 0.3,
            rng: Rng::new(seed),
            dc: DcBlock::new(),
        };
        r.prepare(48000.0, 30.0);
        r
    }
    /// Allocates for pitches down to `min_hz`.
    pub fn prepare(&mut self, sample_rate: f32, min_hz: f32) {
        self.sr = sample_rate;
        self.bore
            .prepare(sample_rate, 500.0 / min_hz.max(5.0) + 1.0);
        self.coef = crate::util::time_coef(8.0, sample_rate) as f32;
        self.dc.prepare_with_cutoff(sample_rate, 15.0);
        self.set_freq(self.freq);
        self.reset();
    }
    /// Silences the tube.
    pub fn reset(&mut self) {
        self.bore.reset();
        self.dc.reset();
        self.last = 0.0;
        self.breath = 0.0;
    }
    /// Sets the pitch.
    pub fn set_freq(&mut self, hz: f32) {
        self.freq = crate::util::limit(hz, 10.0, self.sr * 0.1);
        // Half a period per trip (the end inverts), minus half a sample for the averaging filter.
        self.len = (0.5 * self.sr / self.freq - 0.5).max(2.0);
    }
    /// Breath pressure 0..1 (speaks above about 0.35), breath noise 0..1, reed stiffness 0..1.
    pub fn set_breath(&mut self, pressure: f32, noise: f32, stiffness: f32) {
        self.goal = pressure.clamp(0.0, 1.0);
        self.noise = noise.clamp(0.0, 1.0) * 0.3;
        self.stiffness = 0.2 + 0.4 * stiffness.clamp(0.0, 1.0);
    }
    /// Advances one sample.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        self.breath = flush32(self.breath + self.coef * (self.goal - self.breath));
        let blow = self.breath * (1.0 + self.noise * self.rng.bipolar());
        let end = self.bore.read_cubic(self.len - 1.0);
        // Open end: inverting, with a gentle lowpass from radiation.
        let back = -0.95 * 0.5 * (end + self.last);
        self.last = end;
        let diff = back - blow;
        // The reed closes as mouth pressure exceeds bore pressure.
        let reed = (0.7 - self.stiffness * diff).clamp(-1.0, 1.0);
        self.bore.push(blow + diff * reed);
        self.dc.tick(end)
    }
}
