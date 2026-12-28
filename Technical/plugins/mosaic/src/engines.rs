//! Twelve small engines. Each turns the same three knobs into something of its own: Structure says
//! what the sound is made of, Brightness how much of it is heard, Texture how restless it is.

use crate::lanes::{Lean, Mouth, Twin, nearest, sine, whole};
use ct_core::CHUNK;
use ct_dsp::osc::{Osc, Wave};
use ct_dsp::physical::{KarplusString, ModalBank, ModalShape};
use ct_dsp::util::{Rng, sin_turns, smoothstep};
use std::f32::consts::TAU;

pub const NAMES: &[&str] = &["Pair", "Swarm", "Fold", "Ratio", "Mouth", "Chord", "Partials", "Pluck", "Bars", "Air", "Dust", "Digital"];
/// What Structure, Brightness and Texture turn in each engine.
pub const MEANING: [[&str; 3]; 12] = [
    ["interval", "filter", "pulse width"],
    ["spread", "filter", "turbulence"],
    ["symmetry", "folds", "growl"],
    ["ratio", "modulation", "feedback"],
    ["vowel, oo to ah", "head size", "breath"],
    ["chord", "filter", "ensemble"],
    ["spacing", "tilt", "shimmer"],
    ["pick place", "pick", "scrape"],
    ["material", "mallet", "roll"],
    ["interval", "upper air", "wind"],
    ["scatter", "grain tone", "density"],
    ["window", "resonance", "crunch"],
];
/// Brings the engines to the same loudness, in dB. Measured by the test `engines_are_equally_loud`.
const TRIM: [f32; 12] = [1.4, 6.4, -0.7, -1.9, 10.3, 3.8, 2.0, 2.7, 3.7, 3.1, 6.0, 0.9];

const PARTIALS: usize = 16;
const MODES: usize = 20;
const GRAINS: usize = 10;

/// One chunk of instructions. Pairs run from the start to the end of the chunk.
#[derive(Clone, Copy)]
pub struct Turn {
    pub n: usize,
    pub sr: f32,
    pub hz: (f32, f32),
    pub structure: (f32, f32),
    pub bright: (f32, f32),
    pub texture: (f32, f32),
    /// The note was struck at the start of this chunk, this hard.
    pub strike: Option<f32>,
    /// How long struck engines ring, in seconds.
    pub ring: f32,
}

#[derive(Clone, Copy, Default)]
struct Grain {
    phase: f32,
    inc: f32,
    level: f32,
    fall: f32,
    rise: f32,
    pan: f32,
}

pub struct Engine {
    pub kind: usize,
    sr: f32,
    phase: [f64; PARTIALS],
    slow: [f32; PARTIALS],
    osc: [Osc; 7],
    /// Low-pass, or three resonances.
    svf: [Twin; 3],
    mouth: Mouth,
    string: KarplusString,
    modes: ModalBank,
    tuned: [f32; 4],
    grains: [Grain; GRAINS],
    next: f32,
    last: [f32; 2],
    pulse: (f32, f32),
    mallet: f32,
    held: f32,
    /// Fold, Ratio and Digital lean to one side; this takes the lean out before the envelope.
    dc: [Lean; 2],
    rng: Rng,
}

/// A knob that rests on useful values and glides quickly between them.
pub fn stops(x: f32, list: &[f32]) -> f32 {
    let p = x.clamp(0.0, 1.0) * (list.len() - 1) as f32;
    let i = (p as usize).min(list.len() - 2);
    let t = smoothstep(((p - i as f32 - 0.32) / 0.36).clamp(0.0, 1.0));
    list[i] + (list[i + 1] - list[i]) * t
}

/// Semitones above the root for four notes, per chord.
const CHORDS: [[f32; 4]; 9] = [
    [0.0, 0.0, 12.0, 12.0],
    [0.0, 7.0, 12.0, 19.0],
    [0.0, 5.0, 7.0, 12.0],
    [0.0, 3.0, 7.0, 12.0],
    [0.0, 4.0, 7.0, 12.0],
    [0.0, 3.0, 7.0, 10.0],
    [0.0, 4.0, 7.0, 11.0],
    [0.0, 3.0, 10.0, 14.0],
    [0.0, 4.0, 9.0, 14.0],
];
pub const RATIOS: [f32; 11] = [1.0, 2.0, 3.0, 0.5, 4.0, 5.0, 1.5, 7.0, 1.414, 2.76, 3.54];

#[inline]
fn exp2(x: f32) -> f32 {
    x.exp2()
}

impl Engine {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(0x6D6F_7361 + seed);
        Self {
            kind: 0,
            sr: 48_000.0,
            phase: [0.0; PARTIALS],
            slow: std::array::from_fn(|_| rng.uniform()),
            osc: std::array::from_fn(|_| Osc::new(Wave::Saw)),
            svf: [Twin::default(); 3],
            mouth: Mouth::default(),
            string: KarplusString::new(seed + 1),
            modes: ModalBank::new(),
            tuned: [-1.0; 4],
            grains: [Grain::default(); GRAINS],
            next: 0.0,
            last: [0.0; 2],
            pulse: (0.0, 0.0),
            mallet: 0.0,
            held: 0.0,
            dc: [Lean::default(); 2],
            rng,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.osc.iter_mut().for_each(|o| o.prepare(sr));
        self.string.prepare(sr, 16.0);
        self.modes.prepare(sr, MODES);
        self.reset(0);
    }
    /// Silence, ready to be `kind`. Only what that engine uses is cleared.
    pub fn reset(&mut self, kind: usize) {
        self.kind = kind.min(NAMES.len() - 1);
        self.phase = [0.0; PARTIALS];
        self.last = [0.0; 2];
        self.tuned = [-1.0; 4];
        self.held = 0.0;
        self.next = 0.0;
        self.svf.iter_mut().for_each(Twin::clear);
        self.dc = Default::default();
        match self.kind {
            0 | 1 | 4 | 5 => {
                let used = match self.kind { 4 => 1, 0 => 2, _ => self.osc.len() };
                for (k, o) in self.osc[..used].iter_mut().enumerate() {
                    o.set_wave(if self.kind == 5 || (self.kind == 0 && k == 1) { Wave::Square } else { Wave::Saw });
                    o.reset();
                    // A swarm that starts together would bark.
                    o.set_phase(if self.kind == 1 { (k as f32 * 0.618).fract() } else { 0.5 });
                }
                self.mouth.clear();
            }
            7 => self.string.reset(),
            8 => {
                self.modes.reset();
                self.pulse = (0.0, 0.0);
                self.mallet = 0.0;
            }
            10 => self.grains = [Grain::default(); GRAINS],
            _ => {}
        }
    }

    /// Adds `t.n` samples to `l` and `r`, each scaled by the matching entry of `amp`.
    pub fn render(&mut self, t: &Turn, amp: &[f32], l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (t.n, t.sr);
        let step = 1.0 / n as f32;
        let (hz, s, b, x) = (t.hz.1.min(0.4 * sr), t.structure.1, t.bright.1, t.texture.1);
        let inc = hz as f64 / sr as f64;
        // Harmonics that fit under the top of the band.
        let room = 0.42 * sr / hz;
        let trim = 10f32.powf(TRIM[self.kind] / 20.0);
        let mut put = |j: usize, a: f32, b: f32| {
            l[j] += a * amp[j] * trim;
            r[j] += b * amp[j] * trim;
        };
        let at = |p: (f32, f32), j: usize| p.0 + (p.1 - p.0) * (j as i32 + 1) as f32 * step;
        let (mut out, mut out_r) = ([0.0f32; CHUNK], [0.0f32; CHUNK]);
        match self.kind {
            // Two oscillators, one filter for each ear.
            0 => {
                let apart = stops(s, &[0.06, 0.18, 5.0, 7.0, 12.0, 19.0, 24.0]);
                self.osc[0].set_freq(hz);
                self.osc[1].set_freq(hz * exp2(apart / 12.0));
                self.osc[1].set_pulse_width(0.5 - 0.44 * x);
                let cut = (hz.max(60.0).sqrt() * 12.0 * exp2(6.6 * b - 0.6)).min(0.45 * sr);
                self.svf[0].set(cut, 1.0, sr);
                for j in 0..n {
                    let (a, c) = (self.osc[0].tick() * 0.5, self.osc[1].tick() * 0.42);
                    let [y, z] = self.svf[0].tick([a + 0.7 * c, 0.7 * a + c]).0;
                    put(j, y, z);
                }
            }
            1 => {
                let cut = (hz.max(60.0).sqrt() * 14.0 * exp2(6.4 * b - 0.6)).min(0.45 * sr);
                self.svf[0].set(cut, 0.8, sr);
                let wide = 0.02 + 0.5 * s * s;
                // Past two thirds some bees leave for other octaves.
                let leave = smoothstep(((s - 0.66) / 0.3).clamp(0.0, 1.0)) * 12.0;
                for (k, o) in self.osc.iter_mut().enumerate() {
                    self.slow[k] = (self.slow[k] + (0.9 + 0.37 * k as f32) * n as f32 / sr).fract();
                    let side = [0.0, -1.0, 1.0, -0.62, 0.57, -0.29, 0.33][k];
                    let storm = 1.1 * x * x * (sin_turns(self.slow[k]) + sin_turns(self.slow[k] * 3.0 + 0.2 * k as f32));
                    let jump = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, -1.0][k] * leave;
                    o.set_freq(hz * exp2((side * wide + storm * if k == 0 { 0.3 } else { 1.0 } + jump) / 12.0));
                }
                for j in 0..n {
                    let (mut a, mut c) = (0.0, 0.0);
                    for (k, o) in self.osc.iter_mut().enumerate() {
                        let v = o.tick() * 0.24;
                        let pan = [0.5, 0.15, 0.85, 0.3, 0.7, 0.05, 0.95][k];
                        a += v * (1.0 - pan);
                        c += v * pan;
                    }
                    let [y, z] = self.svf[0].tick([a, c]).0;
                    put(j, y, z);
                }
            }
            // sin(depth * sin): the spectrum of phase modulation, so depth sets the bandwidth.
            2 => {
                let most = (room - 3.0).clamp(0.4, 13.0);
                let (from, half) = (self.phase[0] as f32, 0.5 * inc as f32);
                self.phase[0] = (self.phase[0] + inc * 0.5 * n as f64).fract();
                for j in 0..n {
                    let (s, b, x) = (at(t.structure, j), at(t.bright, j), at(t.texture, j));
                    let p = from + half * (j as i32) as f32;
                    let wave = sine(p * 2.0);
                    let growl = 1.0 + 0.85 * x * sine(p);
                    let depth = ((0.9 + 12.0 * b * b) * growl).min(most) / TAU;
                    let lean = 0.25 * s;
                    out[j] = sine(depth * wave + lean) * 0.8;
                    out_r[j] = sine(depth * wave * (1.0 - 0.12 * s) + lean) * 0.8;
                }
                self.dc[0].take(&mut out[..n], sr);
                self.dc[1].take(&mut out_r[..n], sr);
                (0..n).for_each(|j| put(j, out[j], out_r[j]));
            }
            3 => {
                let ratio = stops(s, &RATIOS);
                let most = ((room - 1.0) / ratio.max(1.0) - 1.0).clamp(0.05, 9.0);
                let from = [0, 1, 2].map(|k| self.phase[k] as f32);
                let steps = [inc, inc * ratio as f64, 0.31 / sr as f64];
                for (p, d) in self.phase.iter_mut().zip(steps) {
                    *p = (*p + d * n as f64).fract();
                }
                let [carry, modulate, slow] = steps.map(|d| d as f32);
                // The modulator hears itself, so it goes first and one sample at a time.
                let mut m = [0.0f32; CHUNK];
                for (j, m) in m[..n].iter_mut().enumerate() {
                    let x = at(t.texture, j);
                    // The mean of the last two outputs keeps strong feedback from hunting.
                    let back = 0.2 * x * x * (self.last[0] + self.last[1]) * 0.5;
                    *m = sine(from[1] + modulate * j as f32 + back);
                    self.last = [*m, self.last[0]];
                }
                for j in 0..n {
                    let (b, i) = (at(t.bright, j), (j as i32) as f32);
                    let depth = (0.15 + 8.5 * b * b).min(most) / TAU;
                    // A little of a second, slower modulator widens the image without hollowing it.
                    let wide = 0.02 * sine(from[2] + slow * i);
                    let c = from[0] + carry * i + depth * m[j];
                    (out[j], out_r[j]) = (sine(c + wide) * 0.8, sine(c - wide) * 0.8);
                }
                self.dc[0].take(&mut out[..n], sr);
                self.dc[1].take(&mut out_r[..n], sr);
                (0..n).for_each(|j| put(j, out[j], out_r[j]));
            }
            4 => {
                self.osc[0].set_freq(hz);
                self.mouth.set(s, exp2(1.3 * b - 0.45), 1.0 - 0.4 * x, sr);
                self.svf[0].set(450.0 * exp2(5.2 * b), 0.6, sr);
                for j in 0..n {
                    let x = at(t.texture, j);
                    let tone = self.osc[0].tick();
                    // Breath flows with the voice: loudest while the throat is open.
                    let breath = self.rng.bipolar() * (0.4 + 0.6 * (0.5 - 0.5 * tone)) * 1.6;
                    let src = tone * (1.0 - 0.85 * x) + breath * x;
                    let y = self.mouth.tick(src) + 0.05 * tone;
                    let y = self.svf[0].mono_low(y) * 1.5;
                    put(j, y, y);
                }
            }
            // Pulse waves: the root in the middle, the other three notes once for each ear.
            5 => {
                let c = s * (CHORDS.len() - 1) as f32;
                let i = (c as usize).min(CHORDS.len() - 2);
                let m = smoothstep(((c - i as f32 - 0.35) / 0.3).clamp(0.0, 1.0));
                for (k, o) in self.osc.iter_mut().enumerate() {
                    let note = if k > 3 { k - 3 } else { k };
                    let st = CHORDS[i][note] + (CHORDS[i + 1][note] - CHORDS[i][note]) * m;
                    self.slow[k] = (self.slow[k] + (0.35 + 0.13 * k as f32) * n as f32 / sr).fract();
                    let lean = [0.0, -0.8, 0.9, -1.1, 0.8, -0.9, 1.1][k];
                    o.set_freq(hz * exp2((st + lean * 0.2 * x * x) / 12.0));
                    o.set_pulse_width(0.42 - 0.3 * x * (0.5 + 0.5 * sin_turns(self.slow[k])));
                }
                let cut = (hz.max(60.0).sqrt() * 13.0 * exp2(6.6 * b - 0.5)).min(0.45 * sr);
                self.svf[0].set(cut, 0.8, sr);
                for j in 0..n {
                    let y = self.osc.each_mut().map(|o| o.tick());
                    let side = |a: usize| 0.22 * y[0] + 0.18 * y[a] + 0.16 * y[a + 1] + 0.14 * y[a + 2];
                    let [y, z] = self.svf[0].tick([side(1), side(4)]).0;
                    put(j, y, z);
                }
            }
            // Sixteen partials as turning pointers.
            6 => {
                let gap = stops(s, &[1.0, 2.0, 3.0, 4.0, 1.5]);
                let slope = 3.0 - 2.9 * b.powf(0.8);
                let mut spin = [[0.0f32; 2]; PARTIALS];
                let mut turn = spin;
                let mut gain = [(0.0f32, 0.0f32); PARTIALS];
                let mut power = 0.0;
                for k in 0..PARTIALS {
                    let ratio = 1.0 + k as f32 * gap;
                    self.slow[k] = (self.slow[k] + (0.23 + 0.11 * k as f32) * n as f32 / sr).fract();
                    let glint = 1.0 + x * (1.6 * sin_turns(self.slow[k]) - 0.4 * k.min(1) as f32);
                    let g = if ratio < room && glint > 0.0 { ratio.powf(-slope) * glint * ((room - ratio) * 0.5).min(1.0) } else { 0.0 };
                    power += g * g;
                    let p = self.phase[k];
                    turn[k] = [sin_turns(p as f32 + 0.25), sin_turns(p as f32)];
                    let (si, co) = (std::f64::consts::TAU * inc * ratio as f64).sin_cos();
                    spin[k] = [co as f32, si as f32];
                    self.phase[k] = (p + inc * ratio as f64 * n as f64).fract();
                    gain[k].1 = g;
                }
                let level = 0.62 / power.max(1e-6).sqrt();
                for k in 0..PARTIALS {
                    // `tuned` is too short for sixteen, so remember gains where the grains live.
                    let g = &mut self.grains[k % GRAINS];
                    let was = if k < GRAINS { &mut g.level } else { &mut g.pan };
                    let now = gain[k].1 * level;
                    gain[k] = (if t.strike.is_some() && self.held == 0.0 { now } else { *was }, now);
                    *was = now;
                }
                self.held = 1.0;
                let mut sum = [[0.0f32; 32]; 2];
                for k in 0..PARTIALS {
                    if gain[k].0 < 1e-5 && gain[k].1 < 1e-5 {
                        continue;
                    }
                    let (mut p, d) = (turn[k], spin[k]);
                    let slope = (gain[k].1 - gain[k].0) * step;
                    let mut g = gain[k].0;
                    let side = &mut sum[k & 1];
                    for v in &mut side[..n] {
                        g += slope;
                        *v += p[1] * g;
                        p = [p[0] * d[0] - p[1] * d[1], p[0] * d[1] + p[1] * d[0]];
                    }
                }
                for j in 0..n {
                    let (a, c) = (sum[0][j], sum[1][j]);
                    put(j, a + 0.75 * c, 0.75 * a + c);
                }
            }
            7 => {
                self.string.set_freq(hz);
                let ring = t.ring.clamp(0.08, 12.0);
                if self.tuned != [b, ring, 0.0, 0.0] {
                    self.string.set_decay(ring, 0.15 + 0.8 * b);
                    self.tuned = [b, ring, 0.0, 0.0];
                }
                if let Some(v) = t.strike {
                    // A soft pick puts less into the string, so it plucks harder.
                    let even = 1.0 + 2.4 * (1.0 - b).powi(2);
                    self.string.pluck((0.55 + 0.75 * v) * even, 0.5 - 0.46 * s, 0.12 + 0.85 * b);
                }
                let keep = 10f32.powf(-3.0 / (hz * ring).max(1.0));
                let rub = 0.55 * (1.0 - keep * keep).max(1e-6).sqrt();
                for j in 0..n {
                    let x = at(t.texture, j);
                    let y = self.string.tick(self.rng.bipolar() * rub * x * x);
                    put(j, y, y);
                }
            }
            8 => {
                let ring = t.ring.clamp(0.05, 12.0);
                let want = [hz, s, b, ring];
                if want.iter().zip(&self.tuned).any(|(a, b)| (a - b).abs() > 1e-4 * a.abs()) {
                    self.tuned = want;
                    let shapes = [ModalShape::Harmonic, ModalShape::Bar, ModalShape::Membrane, ModalShape::Bell];
                    let p = s * 3.0;
                    let i = (p as usize).min(2);
                    let m = smoothstep(((p - i as f32 - 0.25) / 0.5).clamp(0.0, 1.0));
                    for k in 0..MODES {
                        // The bell's hum lies an octave below its note.
                        let of = |z: ModalShape| if z == ModalShape::Bell && k == 0 { 0.5 } else { z.ratio(k) };
                        let ratio = of(shapes[i]) * (of(shapes[i + 1]) / of(shapes[i])).powf(m);
                        let g = 1.0 / (1.0 + k as f32).powf(1.6 - 1.25 * b) * if ratio < room { 1.0 } else { 0.0 };
                        self.modes.set_mode(k, hz * ratio, ring / ratio.max(1.0).powf(1.1 - 0.7 * b), g);
                    }
                    self.modes.set_count(MODES);
                }
                if let Some(v) = t.strike {
                    self.pulse = (1.0, 0.6 + 0.7 * v);
                }
                // The mallet touches the bar for a share of its period: felt for nearly half,
                // steel for a hundredth. A pulse holds the same push however short it is.
                let width = (0.45 / hz * exp2(-5.0 * b)).clamp(1.5 / sr, 0.006);
                let fall = 1.0 / (width * sr);
                let push = 0.6 * fall;
                self.next -= n as f32 / sr * (1.5 + 15.0 * x);
                if x > 0.03 && self.next <= 0.0 {
                    self.next = self.rng.range(0.6, 1.4);
                    if self.pulse.0 <= 0.0 {
                        self.pulse = (1.0, 0.25 + 0.65 * x * self.rng.uniform());
                    }
                }
                let lp = 1.0 - (-2.5 / (width * sr)).exp();
                for j in 0..n {
                    let mut e = 0.0;
                    if self.pulse.0 > 0.0 {
                        e = self.pulse.1 * push;
                        self.pulse.0 -= fall;
                    }
                    self.mallet += (e - self.mallet) * lp;
                    let y = self.modes.tick(self.mallet);
                    put(j, y, y);
                }
            }
            9 => {
                let up = stops(s, &[2.0, 1.5, 3.0, 4.0, 2.5]);
                let q = 90.0 * exp2(-5.2 * x);
                let boost = (q * 0.5).sqrt().max(0.7) * (3000.0 / hz).sqrt().clamp(0.5, 4.0);
                let [low, mid, high] = &mut self.svf;
                low.set(hz, q, sr);
                mid.set(hz * up, q, sr);
                high.set(hz * up * 2.0, q * 0.5, sr);
                // A band of noise is as strong as it is wide, and the upper ones are the widest.
                // Without this, Brightness is a volume knob and pressing blows the sound up.
                let even = |b: f32| {
                    let (a, c, d) = (1.0 - 0.45 * b, 0.75 * b, 0.6 * b * b);
                    (a * a + up * (c * c + 4.0 * d * d)).sqrt().recip()
                };
                let even = (even(t.bright.0), even(t.bright.1));
                for j in 0..n {
                    let b = at(t.bright, j);
                    let e = [self.rng.bipolar() * boost, self.rng.bipolar() * boost];
                    let (f0, f1, f2) = (low.tick(e).1, mid.tick(e).1, high.tick(e).1);
                    let y = [0, 1].map(|s| f0[s] * (1.0 - 0.45 * b) + b * (0.75 * f1[s] + 0.6 * b * f2[s]) + 0.03 * b * b * e[s]);
                    let g = 1.6 * at(even, j);
                    put(j, y[0] * g, y[1] * g);
                }
            }
            10 => {
                let set: &[f32] = match (s * 5.0) as usize {
                    0 => &[0.0, 0.0, 0.0, 12.0],
                    1 => &[0.0, 12.0, 0.0, -12.0, 24.0],
                    2 => &[0.0, 7.0, 12.0, 19.0],
                    3 => &[0.0, 3.0, 5.0, 7.0, 10.0, 12.0],
                    _ => &[0.0, 2.0, 7.0, 9.0, 14.0, 16.0, 21.0, 24.0, -12.0],
                };
                let rate = 5.0 * exp2(4.6 * x);
                if let Some(v) = t.strike {
                    self.sow(0.0, 0.7 + 0.3 * v, hz, 0.35, sr);
                    self.next = 1.0;
                }
                self.next -= rate * n as f32 / sr;
                if self.next <= 0.0 {
                    self.next = self.rng.range(0.5, 1.5);
                    let st = set[(self.rng.uniform() * set.len() as f32) as usize % set.len()];
                    let loud = self.rng.range(0.35, 1.0) / (1.0 + 1.1 * x);
                    let long = (2.4 / rate).clamp(0.05, 0.4) * self.rng.range(0.6, 1.4);
                    self.sow(st, loud, hz, long, sr);
                }
                let mut depth = [0.0f32; CHUNK];
                for (j, d) in depth[..n].iter_mut().enumerate() {
                    let b = at(t.bright, j).max(0.0);
                    *d = (0.05 + 7.0 * b * b.sqrt()) / TAU;
                }
                for g in self.grains.iter_mut().filter(|g| g.level > 4e-4) {
                    let edge = (0.25 / g.inc).min(1.0);
                    let (mut level, mut rise) = ([0.0f32; CHUNK], [0.0f32; CHUNK]);
                    for (l, r) in level[..n].iter_mut().zip(&mut rise) {
                        (*l, *r) = (g.level, g.rise);
                        g.level *= g.fall;
                        g.rise += (1.0 - g.rise) * 0.02;
                    }
                    for j in 0..n {
                        let p = g.phase + g.inc * (j as i32 + 1) as f32;
                        // Grains lose their edge as they fade, like struck glass.
                        let deep = depth[j] * level[j].min(1.0) * edge;
                        let y = sine(p + deep * sine(p * 2.0)) * level[j] * rise[j];
                        out[j] += y * (1.0 - g.pan);
                        out_r[j] += y * g.pan;
                    }
                    g.phase = (g.phase + g.inc * n as f32).fract();
                }
                (0..n).for_each(|j| put(j, out[j], out_r[j]));
            }
            // A sine that restarts with every cycle inside a window that ends at zero.
            _ => {
                let most = (room * 0.5).clamp(1.0, 24.0);
                let (from, d) = (self.phase[0] as f32, inc as f32);
                self.phase[0] = (self.phase[0] + inc * n as f64).fract();
                // Crushing: so many steps in time per cycle, so many in height.
                let crush = x > 0.02;
                let grid = (6.0 * exp2(6.0 * (1.0 - x))).round();
                let bits = exp2(8.0 - 6.0 * x);
                for j in 0..n {
                    let (s, b, x) = (at(t.structure, j), at(t.bright, j), at(t.texture, j));
                    let p = from + d * (j as i32) as f32;
                    let p = p - whole(p);
                    let p = if crush { whole(p * grid) / grid } else { p };
                    let k = (1.0 + 23.0 * b * b).min(most);
                    let saw = 1.0 - p;
                    let tri = 1.0 - (2.0 * p - 1.0).abs();
                    let flat = (3.0 * (1.0 - p)).min(1.0);
                    let w = if s < 0.5 { saw + (tri - saw) * 2.0 * s } else { tri + (flat - tri) * (2.0 * s - 1.0) };
                    let y = w * sine(k * p) * 0.95;
                    let rough = if crush { nearest(y * bits) / bits } else { y };
                    out[j] = y + (rough - y) * (x * 4.0).min(1.0);
                }
                self.dc[0].take(&mut out[..n], sr);
                (0..n).for_each(|j| put(j, out[j], out[j]));
            }
        }
    }
    fn sow(&mut self, st: f32, loud: f32, hz: f32, long: f32, sr: f32) {
        let quiet = (0..GRAINS).min_by(|a, b| self.grains[*a].level.total_cmp(&self.grains[*b].level)).unwrap_or(0);
        let inc = (hz * exp2(st / 12.0) / sr).min(0.4);
        self.grains[quiet] = Grain { phase: 0.0, inc, level: loud, fall: (-6.9 / (long * 3.0 * sr)).exp(), rise: 0.0, pan: self.rng.range(0.2, 0.8) };
    }
}
