//! A pool of string pairs, a tuner that decides which notes they play, and the hand that keeps
//! any one of them from running away.

use crate::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::physical::KarplusString;
use ct_dsp::util::lin_to_db;

pub const SCALE_NAMES: &[&str] =
    &["Chromatic", "Major", "Minor", "Dorian", "Mixolydian", "Harm. minor", "Major penta", "Minor penta", "Hirajoshi", "Major chord", "Minor chord", "Sus 4 chord", "Fifths", "Octaves"];
const SCALES: [&[i32]; 14] = [
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
    &[0, 2, 4, 5, 7, 9, 11],
    &[0, 2, 3, 5, 7, 8, 10],
    &[0, 2, 3, 5, 7, 9, 10],
    &[0, 2, 4, 5, 7, 9, 10],
    &[0, 2, 3, 5, 7, 8, 11],
    &[0, 2, 4, 7, 9],
    &[0, 3, 5, 7, 10],
    &[0, 2, 3, 7, 8],
    &[0, 4, 7],
    &[0, 3, 7],
    &[0, 5, 7],
    &[0, 7],
    &[0],
];

pub const MOST: usize = 24;
/// Strings that lost their note ring on for a moment, so the pool holds two full sets.
const POOL: usize = 2 * MOST;
/// Pairs that follow a moving knob in one buffer; the rest have their turn in the next.
const AT_ONCE: usize = 4;
/// Partials measured per string for the picture.
pub const PARTIALS: usize = 6;
const HISTORY: usize = 2048;
/// Strings are not tuned above this.
const CEILING_HZ: f32 = 5000.0;
/// Highest level of one string relative to the input.
const CAP: f32 = 0.5;
/// The same for all strings together.
const CAP_ALL: f32 = 0.7;

/// Drive left for something whose level tends past its limit. Steep but smooth: far below the limit
/// nothing happens, and a resonance forty times too strong settles 2 dB above it. It scales what
/// goes into the strings, never what they do, so nothing is distorted and decays stay true. It
/// grips at once and lets go slowly; otherwise it would chase the beating of a near miss.
#[derive(Clone, Copy)]
struct Brake {
    env: f32,
    gain: f32,
}
impl Brake {
    const NEW: Self = Self { env: 0.0, gain: 1.0 };
    #[inline]
    fn follow(&mut self, x: f32, k: f32) {
        self.env += (x * std::f32::consts::FRAC_PI_2 - self.env) * k;
    }
    /// Call every eight samples.
    fn update(&mut self, cap: f32, sr: f32) {
        let over = (self.env / (cap + 1e-6)).min(8.0);
        let square = over * over;
        let to = 1.0 / (1.0 + 8.0 * square * square * square);
        let seconds = if to < self.gain { 0.002 } else { 0.5 };
        self.gain += (to - self.gain) * (8.0 / (seconds * sr)).min(1.0);
    }
}

/// Decay of the string at `hz` when Decay reads `t`: low strings ring longer.
pub fn decay_at(hz: f32, t: f32) -> f32 {
    (t * (261.63 / hz).powf(0.3)).min(60.0)
}

/// Decay times of the first partials of a string, from the loop the library builds.
pub fn partial_decays<const N: usize>(hz: f32, t60: f32, bright: f32, sr: f32) -> [f32; N] {
    let w = std::f64::consts::TAU * hz as f64 / sr as f64;
    let rho = 10f64.powf(-3.0 / (hz * t60) as f64);
    let (p, q) = (1.0 - rho * rho, 1.0 - rho * rho * w.cos());
    let a = (0.75 * (1.0 - bright as f64).powi(2)).min(0.999 * p / (q + (q * q - p * p).max(0.0).sqrt()));
    let mag = |n: f64| (1.0 - a) / (1.0 - 2.0 * a * (w * n).cos() + a * a).sqrt();
    let g = rho / mag(1.0);
    std::array::from_fn(|n| (-3.0 / (hz as f64 * (g * mag(n as f64 + 1.0)).min(0.999_999).log10())) as f32)
}

struct Pair {
    strings: [KarplusString; 2],
    note: i32,
    /// Belongs to the scale; otherwise it is only fading.
    on: bool,
    hz: f32,
    /// Input gain of a full string, and its brake.
    match_level: f32,
    brake: Brake,
    feed: f32,
    /// Left and right gain of either string, and their step per sample.
    pan: [[f32; 2]; 2],
    history: Vec<f32>,
    at: usize,
}

impl Pair {
    fn new(seed: u64) -> Self {
        Self {
            strings: [KarplusString::new(seed), KarplusString::new(seed + 100)],
            note: -1,
            on: false,
            hz: 220.0,
            match_level: 0.1,
            brake: Brake::NEW,
            feed: 0.0,
            pan: [[0.0; 2]; 2],
            history: vec![0.0; HISTORY],
            at: 0,
        }
    }
    fn silence(&mut self) {
        self.strings.iter_mut().for_each(KarplusString::reset);
        self.history.fill(0.0);
        (self.feed, self.brake) = (0.0, Brake::NEW);
    }
    fn tune(&mut self, tuning: f32, detune: f32) {
        self.hz = tuning * 2f32.powf((self.note - 69) as f32 / 12.0);
        let half = 2f32.powf(detune / 2400.0);
        self.strings[0].set_freq(self.hz / half);
        self.strings[1].set_freq(self.hz * half);
    }
    fn set_decay(&mut self, t60: f32, bright: f32) {
        self.strings.iter_mut().for_each(|s| s.set_decay(t60, bright));
        // Noise in gives about as much out, whatever the decay.
        let rho = 10f32.powf(-3.0 / (self.hz * t60));
        self.match_level = (1.0 - rho * rho).sqrt();
    }
    /// Strength of the first partials over the last period.
    fn partials(&self, sr: f32) -> [f32; PARTIALS] {
        let n = ((sr / self.hz).round() as usize).clamp(4, HISTORY);
        std::array::from_fn(|p| {
            let (s, c) = (std::f32::consts::TAU * (p + 1) as f32 / n as f32).sin_cos();
            let (mut x, mut y, mut re, mut im) = (1.0f32, 0.0f32, 0.0f32, 0.0f32);
            for k in 0..n {
                let v = self.history[(self.at + HISTORY - k) % HISTORY];
                re += v * x;
                im += v * y;
                (x, y) = (x * c - y * s, x * s + y * c);
            }
            2.0 * (re * re + im * im).sqrt() / n as f32
        })
    }
}

pub struct Sympathy {
    sr: f32,
    pool: Vec<Pair>,
    /// Pool index of each string from low to high.
    order: [usize; MOST],
    count: usize,
    low_cut: [Svf; 2],
    past: [DelayLine; 2],
    fast: f32,
    slow: f32,
    input: f32,
    /// Input level that is forgotten slowly: what the strings are measured against.
    known: f32,
    out_env: f32,
    all: Brake,
    stride: usize,
    tick: usize,
    turn: usize,
    fresh: bool,
    /// Pairs that have yet to follow a moved knob, and the next one.
    due: usize,
    next: usize,
}

impl Sympathy {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            pool: (0..POOL as u64).map(Pair::new).collect(),
            order: [0; MOST],
            count: 0,
            low_cut: [Svf::new(), Svf::new()],
            past: [DelayLine::new(), DelayLine::new()],
            fast: 0.0,
            slow: 0.0,
            input: 0.0,
            known: 0.0,
            out_env: 0.0,
            all: Brake::NEW,
            stride: 1,
            tick: 0,
            turn: 0,
            fresh: true,
            due: 0,
            next: 0,
        }
    }

    /// Gives every note of the scale a string. A string whose note stays keeps ringing; one whose
    /// note is gone fades by itself.
    fn assign(&mut self, c: &Ctx) {
        let scale = SCALES[c.choice(SCALE).min(SCALES.len() - 1)];
        let base = 12 * (c.get(OCTAVE).round() as i32 + 1) + c.choice(ROOT) as i32;
        let want = (c.get(VOICES).round() as usize).clamp(1, MOST);
        let (tuning, detune, decay, bright) = (c.get(TUNING), c.get(DETUNE), c.get(DECAY), c.get(BRIGHTNESS));
        let mut notes = [0; MOST];
        let mut n = 0;
        for (i, slot) in notes.iter_mut().enumerate().take(want) {
            let note = base + 12 * (i / scale.len()) as i32 + scale[i % scale.len()];
            if tuning * 2f32.powf((note - 69) as f32 / 12.0) > CEILING_HZ {
                break;
            }
            *slot = note;
            n += 1;
        }
        for p in &mut self.pool {
            if p.on && !notes[..n].contains(&p.note) {
                p.on = false;
                p.set_decay(decay_at(p.hz, decay).min(0.8), 0.4);
            }
        }
        for (k, note) in notes[..n].iter().enumerate() {
            let have = self.pool.iter().position(|p| p.on && p.note == *note);
            let at = have.unwrap_or_else(|| {
                let quiet = |p: &Pair| if p.on { f32::INFINITY } else { p.brake.env };
                let i = (0..POOL).min_by(|a, b| quiet(&self.pool[*a]).total_cmp(&quiet(&self.pool[*b]))).unwrap_or(0);
                let p = &mut self.pool[i];
                p.silence();
                (p.note, p.on) = (*note, true);
                p.tune(tuning, detune);
                // Pitch changes glide for a moment; a silent string has nothing to glide.
                p.strings.iter_mut().for_each(KarplusString::reset);
                p.set_decay(decay_at(p.hz, decay), bright);
                i
            });
            self.order[k] = at;
        }
        self.count = n;
    }

    fn publish(&mut self, c: &Ctx, attack: f32) {
        let v = c.viz;
        let db = |x: f32| if x > 1e-6 { lin_to_db(x) } else { -120.0 };
        v.set(slot::STRINGS_DB, db(self.out_env));
        v.set(slot::INPUT_DB, db(self.input));
        v.set(slot::COUNT, self.count as f32);
        v.set(slot::ATTACK, 100.0 * attack);
        let top = self.order[..self.count].iter().max_by(|a, b| self.pool[**a].brake.env.total_cmp(&self.pool[**b].brake.env)).map(|i| &self.pool[*i]);
        let (note, most) = top.map_or((0, 0.0), |p| (p.note, p.brake.env));
        v.set(slot::LOUDEST, if most > 1e-5 { note as f32 } else { 0.0 });
        v.set(slot::RINGING, self.order[..self.count].iter().filter(|i| most > 1e-5 && self.pool[**i].brake.env > 0.1 * most).count() as f32);
        v.set(slot::HIGHEST, if self.count > 0 { self.pool[self.order[self.count - 1]].note as f32 } else { 0.0 });

        // One string's partials at a time.
        self.turn += 1;
        if self.turn % 4 == 0 {
            let k = self.turn / 4 % MOST;
            if k < self.count {
                let p = &self.pool[self.order[k]];
                v.set_curve(1, k, p.note as f32);
                let a = if p.brake.env > 1e-6 { p.partials(self.sr / self.stride as f32) } else { [0.0; PARTIALS] };
                for (n, a) in a.iter().enumerate() {
                    v.set_curve(0, k * PARTIALS + n, *a);
                }
            }
        }
    }
}

impl Processor for Sympathy {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for p in &mut self.pool {
            p.strings.iter_mut().for_each(|s| s.prepare(sr, 28.0));
        }
        self.low_cut.iter_mut().for_each(|f| f.prepare(sr));
        self.past.iter_mut().for_each(|d| d.prepare(sr, 20.0));
        self.stride = (sr / 60_000.0).ceil() as usize;
        self.reset();
    }
    fn reset(&mut self) {
        for p in &mut self.pool {
            p.silence();
            p.on = false;
        }
        self.low_cut.iter_mut().for_each(Svf::reset);
        self.past.iter_mut().for_each(DelayLine::reset);
        (self.fast, self.slow, self.input, self.known, self.out_env) = (0.0, 0.0, 0.0, 0.0, 0.0);
        (self.count, self.tick, self.turn, self.due) = (0, 0, 0, 0);
        self.all = Brake::NEW;
        self.fresh = true;
    }
    fn tail(&self) -> f32 {
        30.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        if c.changed(LOW_CUT) {
            self.low_cut.iter_mut().for_each(|f| f.set(SvfMode::Highpass, c.get(LOW_CUT), 0.707, 0.0));
        }
        let new_set = self.fresh || c.any_changed(&[ROOT, SCALE, VOICES, OCTAVE]);
        if new_set {
            self.assign(c);
        }
        if c.any_changed(&[TUNING, DETUNE, DECAY, BRIGHTNESS]) {
            self.due = POOL;
        }
        let mut free = AT_ONCE;
        while self.due > 0 && free > 0 {
            let p = &mut self.pool[self.next];
            if p.on {
                p.tune(c.get(TUNING), c.get(DETUNE));
                p.set_decay(decay_at(p.hz, c.get(DECAY)), c.get(BRIGHTNESS));
                free -= 1;
            }
            self.next = (self.next + 1) % POOL;
            self.due -= 1;
        }

        // Pans move by a line over the chunk.
        let spread = c.get(SPREAD);
        let jump = std::mem::take(&mut self.fresh);
        let mut pans = [[[0.0f32; 2]; 2]; MOST];
        let mut steps = pans;
        let glide = if jump { 1.0 } else { 1.0 - (-(c.n as f32) / (0.02 * c.sr)).exp() };
        for k in 0..self.count {
            let p = &mut self.pool[self.order[k]];
            let side = if k % 2 == 0 { 1.0 } else { -1.0 } * (0.15 + 0.65 * k as f32 / self.count.max(2) as f32);
            for (j, ear) in [-0.5f32, 0.5].iter().enumerate() {
                let x = ((side + ear) * spread).clamp(-1.0, 1.0);
                let angle = (x + 1.0) * std::f32::consts::FRAC_PI_4;
                for (ch, to) in [angle.cos(), angle.sin()].into_iter().enumerate() {
                    let from = if new_set && p.brake.env == 0.0 { to } else { p.pan[j][ch] };
                    pans[k][j][ch] = from;
                    let end = from + (to - from) * glide;
                    steps[k][j][ch] = (end - from) / c.n as f32;
                    p.pan[j][ch] = end;
                }
            }
        }

        let struck = c.get(STRUCK);
        let gaps: [f32; MOST] = std::array::from_fn(|k| struck * c.sr / self.pool[self.order[k]].hz);
        let only = c.get(EXCITER);
        // Sustained sound drives the strings less than attacks do. What hits a pitch reaches the
        // limit all the same, and what does not stays far below it, so the strings pick notes out
        // instead of colouring everything.
        let (steady, sharp) = (0.32 * (1.0 - only), 1.0 + only);
        let feed_k = 1.0 - (-1.0 / (0.01 * c.sr)).exp();
        let env_k = 1.0 - (-1.0 / (0.02 * c.sr)).exp();
        let rate = |s: f32| 1.0 - (-1.0 / (s * c.sr)).exp();
        let (fast_up, fast_down, slow_up, slow_down, let_go, forget) = (rate(0.0005), rate(0.03), rate(0.05), rate(0.06), rate(0.25), rate(2.0));
        // Many strings share the job, but few of them ring at a time.
        let share = 1.9 / (self.count.max(1) as f32).powf(0.35);
        let (mut mix, mut out) = (c.ramp(MIX), c.ramp_db(OUTPUT));
        let mut attack = 0.0;

        for i in 0..c.n {
            let x = [self.low_cut[0].tick(l[i]), self.low_cut[1].tick(r[i])];
            let level = x[0].abs().max(x[1].abs());
            self.fast += (level - self.fast) * if level > self.fast { fast_up } else { fast_down };
            self.slow += (self.fast - self.slow) * if self.fast > self.slow { slow_up } else { slow_down };
            self.input = if level > self.input { level } else { self.input + (level - self.input) * let_go };
            self.known = if level > self.known { level } else { self.known + (level - self.known) * forget };
            attack = ((self.fast / (self.slow + 1e-6) - 1.3) * 0.8).clamp(0.0, 1.0);
            let gate = steady + (sharp - steady) * attack;
            for ch in 0..2 {
                self.past[ch].push(x[ch] * gate);
            }
            self.tick += 1;
            let keep = self.tick % self.stride == 0;

            if i % 8 == 0 {
                self.all.update(CAP_ALL * self.known, c.sr);
            }
            let mut wet = [0.0f32; 2];
            for k in 0..self.count {
                let p = &mut self.pool[self.order[k]];
                p.feed += (1.0 - p.feed) * feed_k;
                if (i + k) % 8 == 0 {
                    p.brake.update(CAP * self.known, c.sr);
                }
                let gain = p.match_level * p.brake.gain * p.feed * self.all.gain;
                let gap = gaps[k];
                let mut both = 0.0;
                for j in 0..2 {
                    let e = (self.past[j].read(0) - self.past[j].read_linear(gap)) * gain;
                    let y = p.strings[j].tick(e) - e;
                    both += y;
                    wet[0] += y * (pans[k][j][0] + steps[k][j][0] * i as f32);
                    wet[1] += y * (pans[k][j][1] + steps[k][j][1] * i as f32);
                }
                both *= 0.5;
                p.brake.follow(both.abs(), env_k);
                if keep {
                    p.at = (p.at + 1) & (HISTORY - 1);
                    p.history[p.at] = both;
                }
            }
            for p in self.pool.iter_mut().filter(|p| !p.on && p.brake.env > 0.0) {
                let mut both = 0.0;
                for j in 0..2 {
                    let y = p.strings[j].tick(0.0);
                    both += 0.5 * y;
                    wet[0] += y * p.pan[j][0];
                    wet[1] += y * p.pan[j][1];
                }
                p.brake.follow(both.abs(), env_k);
                if p.brake.env < 1e-6 {
                    p.silence();
                }
            }
            let wet = wet.map(|v| v * share * 0.7);
            self.all.follow((wet[0].abs() + wet[1].abs()) * 0.5, env_k);
            let m = wet[0].abs().max(wet[1].abs());
            self.out_env = if m > self.out_env { m } else { self.out_env + (m - self.out_env) * let_go };
            let m = mix.tick();
            let (dry, w, g) = ((2.0 - 2.0 * m).min(1.0), (2.0 * m).min(1.0), out.tick());
            l[i] = (l[i] * dry + wet[0] * w) * g;
            r[i] = (r[i] * dry + wet[1] * w) * g;
        }
        self.publish(c, attack);
    }
}
