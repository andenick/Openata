//! One voice: two oscillators, a filter with two and four poles, two envelopes. Runs at twice the
//! host rate; envelopes and cutoff move at the host rate.

use crate::edge::Edges;
use ct_dsp::util::Rng;

/// Rational tanh, exact at 0 and at the ends. Good to 2 %.
#[inline]
fn tanh(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}
/// A little more headroom on one side, which adds even harmonics.
const BIAS: f32 = 0.18;
#[inline]
fn soft(x: f32) -> f32 {
    const REST: f32 = BIAS * (27.0 + BIAS * BIAS) / (27.0 + 9.0 * BIAS * BIAS);
    tanh(x + BIAS) - REST
}

/// How loud each waveform of an oscillator is.
#[derive(Clone, Copy, Default)]
pub struct Waves {
    pub saw: f32,
    pub pulse: f32,
    pub tri: f32,
    /// Square one octave down.
    pub sub: f32,
}
impl Waves {
    pub fn is_silent(&self) -> bool {
        self.saw == 0.0 && self.pulse == 0.0 && self.tri == 0.0 && self.sub == 0.0
    }
    #[inline]
    pub fn add(&mut self, d: &Self) {
        self.saw += d.saw;
        self.pulse += d.pulse;
        self.tri += d.tri;
        self.sub += d.sub;
    }
    pub fn step(&self, to: &Self, n: f32) -> Self {
        Self { saw: (to.saw - self.saw) / n, pulse: (to.pulse - self.pulse) / n, tri: (to.tri - self.tri) / n, sub: (to.sub - self.sub) / n }
    }
}

/// All waveforms come from one phase and share one band-limited step buffer, so they stay locked
/// and cost little more than one.
pub struct Vco {
    phase: f64,
    high: bool,
    sub: f32,
    blep: Edges,
}
impl Vco {
    pub fn new() -> Self {
        Self { phase: 0.0, high: true, sub: 1.0, blep: Edges::new() }
    }
    pub fn start(&mut self, phase: f32) {
        self.phase = phase as f64;
        self.sub = 1.0;
        self.high = true;
        self.blep.reset();
    }
    /// Runs on unheard for `n` samples.
    pub fn skip(&mut self, inc: f64, n: usize) {
        self.phase = (self.phase + inc * n as f64).fract();
        self.high = true;
        self.blep.reset();
    }
    /// Triangle of the running phase, not band-limited: the modulator for cross modulation.
    #[inline]
    pub fn mellow(&self) -> f32 {
        4.0 * (self.phase as f32 - 0.5).abs() - 1.0
    }
    #[inline]
    fn naive(&self, w: &Waves, pw: f64) -> f32 {
        let p = self.phase as f32;
        w.saw * (2.0 * p - 1.0) + w.pulse * (if self.high { 2.0 } else { 0.0 } - 2.0 * pw as f32) + w.tri * self.mellow() + w.sub * self.sub
    }
    /// Move by `len` samples, ending `after` samples before now, and register every corner.
    /// Returns how long ago the phase wrapped.
    #[inline]
    fn go(&mut self, len: f64, after: f64, inc: f64, pw: f64, w: &Waves) -> Option<f32> {
        let p0 = self.phase;
        let mut p1 = p0 + inc * len;
        // Nothing happens at most samples.
        if p1 < 1.0 && self.high == (p1 < pw) && (w.tri == 0.0 || p0 >= 0.5 || p1 < 0.5) {
            self.phase = p1;
            return None;
        }
        let per = 1.0 / inc.max(1e-9);
        let mut wrapped = None;
        if self.high && p1 >= pw {
            self.high = false;
            self.blep.add(((p1 - pw) * per).clamp(0.0, len).max(0.0) as f32 + after as f32, -2.0 * w.pulse, 0.0);
        }
        if w.tri != 0.0 && p0 < 0.5 && p1 >= 0.5 {
            self.blep.add(((p1 - 0.5) * per + after) as f32, 0.0, 8.0 * inc as f32 * w.tri);
        }
        if p1 >= 1.0 {
            p1 -= 1.0;
            let ago = (p1 * per + after) as f32;
            wrapped = Some(ago);
            self.sub = -self.sub;
            self.high = true;
            self.blep.add(ago, 2.0 * (w.pulse - w.saw + w.sub * self.sub), 0.0);
            if w.tri != 0.0 {
                self.blep.add(ago, 0.0, -8.0 * inc as f32 * w.tri);
            }
            if p1 >= pw {
                self.high = false;
                self.blep.add(((p1 - pw) * per + after) as f32, -2.0 * w.pulse, 0.0);
            }
        } else if !self.high && p1 < pw {
            // The width moved past the phase.
            self.high = true;
            self.blep.add(after as f32, 2.0 * w.pulse, 0.0);
        }
        self.phase = p1;
        wrapped
    }
    /// `inc` in turns per sample, `sync`: how long ago the master wrapped.
    #[inline]
    pub fn tick(&mut self, inc: f64, pw: f64, w: &Waves, sync: Option<f32>) -> (f32, Option<f32>) {
        let mut wrapped;
        match sync {
            None => wrapped = self.go(1.0, 0.0, inc, pw, w),
            Some(ago) => {
                let ago = ago.clamp(0.0, 1.0);
                wrapped = self.go(1.0 - ago as f64, ago as f64, inc, pw, w);
                let before = self.naive(w, pw);
                let falling = self.phase < 0.5;
                (self.phase, self.high) = (0.0, true);
                self.blep.add(ago, self.naive(w, pw) - before, 0.0);
                if !falling && w.tri != 0.0 {
                    self.blep.add(ago, 0.0, -8.0 * inc as f32 * w.tri);
                }
                wrapped = self.go(ago as f64, 0.0, inc, pw, w).or(wrapped);
            }
        }
        let x = self.naive(w, pw);
        (self.blep.tick(x), wrapped)
    }
}

/// Analogue-style envelope: the attack charges towards 1.3 and turns at 1, falls are exponential.
#[derive(Clone, Copy, Default)]
pub struct Env {
    pub level: f32,
    stage: u8,
}
#[derive(Clone, Copy, Default)]
pub struct Times {
    attack: f32,
    decay: f32,
    release: f32,
    sustain: f32,
}
impl Times {
    /// Milliseconds: attack from 0 to 1, falls to 60 dB down. `sr`: calls per second.
    pub fn new(attack: f32, decay: f32, sustain: f32, release: f32, sr: f32) -> Self {
        let k = |ms: f32, span: f32| 1.0 - (-span * 1000.0 / (ms.max(0.02) * sr)).exp();
        Self { attack: k(attack, (1.3f32 / 0.3).ln()), decay: k(decay, 6.9), release: k(release, 6.9), sustain }
    }
}
impl Env {
    pub fn trigger(&mut self) {
        self.stage = 1;
    }
    pub fn release(&mut self) {
        if self.stage != 0 {
            self.stage = 3;
        }
    }
    pub fn is_idle(&self) -> bool {
        self.stage == 0
    }
    #[inline]
    pub fn tick(&mut self, t: &Times) -> f32 {
        match self.stage {
            1 => {
                self.level += t.attack * (1.3 - self.level);
                if self.level >= 1.0 {
                    (self.level, self.stage) = (1.0, 2);
                }
            }
            2 => {
                // Aim a hair below, so that a pluck ends 80 dB down instead of creeping on unheard.
                self.level += t.decay * (t.sustain - 1e-4 - self.level);
                if self.level <= 0.0 {
                    (self.level, self.stage) = (0.0, 0);
                }
            }
            3 => {
                self.level += t.release * (-1e-4 - self.level);
                if self.level <= 0.0 {
                    (self.level, self.stage) = (0.0, 0);
                }
            }
            _ => {}
        }
        self.level
    }
}

/// `tan(pi f / rate)` over pitch, so that cutoff can move every sample without a `tan`.
pub struct Warp {
    table: Vec<f32>,
    top: f32,
}
impl Warp {
    const FROM: f32 = 2.0;
    const PER: f32 = 64.0;
    pub fn new(rate: f32) -> Self {
        let top = (0.45 * rate).min(22_000.0).log2();
        let n = ((top - Self::FROM) * Self::PER) as usize + 3;
        let table = (0..n).map(|k| (std::f32::consts::PI * 2f32.powf(Self::FROM + k as f32 / Self::PER) / rate).tan()).collect();
        Self { table, top }
    }
    /// `pitch` is log2 of the frequency in Hz.
    #[inline]
    pub fn at(&self, pitch: f32) -> f32 {
        let x = (pitch.clamp(4.0, self.top) - Self::FROM) * Self::PER;
        let i = x as usize;
        let (a, b) = (self.table[i], self.table[i + 1]);
        a + (b - a) * (x - i as f32)
    }
}

/// Where the 12 dB filter's output is taken.
#[derive(Clone, Copy, Default)]
pub struct Taps {
    pub four: f32,
    pub low: f32,
    pub band: f32,
    pub high: f32,
}
/// One value for each of four voices, which are computed together.
pub type Four = [f32; 4];
#[inline(always)]
fn each(f: impl Fn(usize) -> f32) -> Four {
    [f(0), f(1), f(2), f(3)]
}
/// The filters of four voices and the amplifiers behind them.
#[derive(Clone, Copy, Default)]
pub struct Filter {
    /// Four poles.
    s: [Four; 4],
    /// Two poles.
    b: Four,
    l: Four,
    /// Mean before the amplifier and behind it.
    dc: [Four; 2],
}
/// Filter settings for one host sample.
#[derive(Clone, Copy, Default)]
pub struct Tune {
    g: Four,
    big: Four,
    feed: Four,
    solve: Four,
    damp: Four,
    guess: Four,
    makeup: Four,
}
/// Loop gain at which four poles sing.
pub const EDGE: f32 = 4.0;
/// Resonance knob to loop gain of the 24 dB filter, singing from 92 %.
pub fn loop_gain(res: f32) -> f32 {
    EDGE / 0.92 * res
}
/// Resonance knob to damping of the 12 dB filter, singing from 96 %.
pub fn damping(res: f32) -> f32 {
    let r = 1.0 - res / 0.96;
    1.6 * r * if r > 0.0 { 0.55 + 0.45 * r } else { 1.0 }
}
/// How much of the level that resonance takes from the 24 dB filter is given back.
pub const KEEP: f32 = 0.5;
impl Tune {
    #[inline(always)]
    pub fn new(g: Four, res: Four) -> Self {
        let big = each(|k| g[k] / (1.0 + g[k]));
        let feed = each(|k| loop_gain(res[k]));
        let solve = each(|k| 1.0 / (1.0 + feed[k] * (big[k] * big[k]) * (big[k] * big[k])));
        let damp = each(|k| damping(res[k]));
        let guess = each(|k| 1.0 / (1.0 + g[k] * (g[k] + damp[k])));
        Self { g, big, feed, solve, damp, guess, makeup: each(|k| 1.0 + KEEP * feed[k]) }
    }
}
impl Filter {
    /// Forget one voice.
    pub fn clear(&mut self, k: usize) {
        self.s.iter_mut().chain([&mut self.b, &mut self.l]).chain(&mut self.dc).for_each(|v| v[k] = 0.0);
    }
    #[inline(always)]
    pub fn tick(&mut self, x: Four, t: &Tune, taps: &Taps) -> Four {
        let mut out = [0.0; 4];
        if taps.four > 0.0 {
            // Four one-pole stages in a loop, solved without delay for the linear part; the sum at
            // the input saturates. That one nonlinearity bounds the loop and, having no memory,
            // leaves the pitch of self-oscillation alone.
            let (g, s) = (&t.big, &mut self.s);
            let sum = each(|k| (1.0 - g[k]) * (g[k] * (g[k] * (g[k] * s[0][k] + s[1][k]) + s[2][k]) + s[3][k]));
            let mut v = each(|k| soft((x[k] * t.makeup[k] - t.feed[k] * sum[k]) * t.solve[k]));
            for s in s.iter_mut() {
                let d = each(|k| g[k] * (v[k] - s[k]));
                v = each(|k| s[k] + d[k]);
                *s = each(|k| v[k] + d[k]);
            }
            out = each(|k| v[k] * taps.four);
        }
        if taps.four < 1.0 {
            // State-variable filter whose damping grows with the energy in it.
            let x = each(|k| soft(x[k]));
            let v3 = each(|k| x[k] - self.l[k]);
            // Where the band signal is about to be, so that the damping is not a sample late.
            let b = each(|k| (self.b[k] + t.g[k] * v3[k]) * t.guess[k]);
            let damp = each(|k| t.damp[k] + 0.9 * b[k] * b[k]);
            let a = each(|k| 1.0 / (1.0 + t.g[k] * (t.g[k] + damp[k])));
            let b = each(|k| a[k] * (self.b[k] + t.g[k] * v3[k]));
            let l = each(|k| self.l[k] + t.g[k] * b[k]);
            self.b = each(|k| 2.0 * b[k] - self.b[k]);
            self.l = each(|k| 2.0 * l[k] - self.l[k]);
            out = each(|k| out[k] + l[k] * taps.low + b[k] * taps.band + (x[k] - damp[k] * b[k] - l[k]) * taps.high);
        }
        out
    }
    /// The amplifier behind the filter saturates too, which puts back an edge the filter cannot
    /// dull. The mean, below about 6 Hz, is taken away on both sides: before, so that it saturates
    /// evenly, and behind, because a lopsided wave comes out with a new offset, which would thump
    /// with the envelope. `slow` is the share of the way the means go per sample.
    #[inline(always)]
    pub fn amplify(&mut self, x: Four, push: f32, slow: f32) -> Four {
        let [a, b] = self.dc;
        let y = each(|k| tanh((x[k] - a[k]) * push));
        self.dc = [each(|k| a[k] + (x[k] - a[k]) * slow), each(|k| b[k] + (y[k] - b[k]) * slow)];
        each(|k| y[k] - b[k])
    }
}
/// Small-signal gain of the filter as it is heard, for drawing. `w` is frequency over cutoff.
pub fn response(w: f32, res: f32, taps: &Taps) -> f32 {
    let (feed, k) = (loop_gain(res).min(3.96), damping(res).max(0.02));
    // (1 + jw)^4
    let (a, b) = (1.0 - w * w, 2.0 * w);
    let (re, im) = (a * a - b * b + feed, 2.0 * a * b);
    let four = (1.0 + KEEP * feed) / (re * re + im * im).sqrt();
    let two = 1.0 / (a * a + (k * w).powi(2)).sqrt();
    four * taps.four + two * (taps.low + taps.band * w + taps.high * w * w)
}

/// The part of a voice that never changes: how it differs from its neighbours. Every figure is
/// between -1 and 1 and is scaled by Drift.
#[derive(Clone, Copy)]
pub struct Nature {
    pub tune: [f32; 2],
    pub cutoff: f32,
    pub time: f32,
    pub pulse: f32,
    pub rate: f32,
    pub glide: f32,
    pub level: f32,
}
pub fn nature(voice: usize) -> Nature {
    let mut r = Rng::new(0x7665_7370 + 31 * voice as u64);
    let mut x = || 0.6 * (r.bipolar() + r.bipolar());
    Nature { tune: [x(), x()], cutoff: x(), time: x(), pulse: x(), rate: x(), glide: x(), level: x() }
}
/// Place of each voice between the speakers. Neighbours sit on opposite sides, so that any stack
/// is balanced and consecutive notes alternate.
pub fn seat(voice: usize) -> f32 {
    let far = [0.5, 0.92, 0.12, 0.79, 0.3, 0.65][voice / 2 % 6];
    if voice.is_multiple_of(2) { -far } else { far }
}
/// Detune of a voice within its stack, -1..=1. Every second stack is turned around, so that
/// neither side is always the flat one.
pub fn fan(voice: usize, stack: usize) -> f32 {
    if stack < 2 {
        return 0.0;
    }
    let x = (voice % stack) as f32 / (stack - 1) as f32 * 2.0 - 1.0;
    if (voice / stack).is_multiple_of(2) { x } else { -x }
}
