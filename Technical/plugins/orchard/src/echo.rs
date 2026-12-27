//! The delay itself: one stereo loop, up to eight taps on it, and a reverser in front.

use crate::colour::Chain;
use ct_dsp::delay::DelayLine;
use ct_dsp::osc::{Lfo, LfoShape};
use ct_dsp::pitch::Drift;
use ct_dsp::reverb::Diffuser;
use ct_dsp::util::lerp;

pub const TAPS: usize = 8;
/// Longest pattern the memory holds.
pub const MAX_S: f32 = 10.0;

const NEAR: [[f32; 4]; 2] = [[3.1, 4.7, 7.3, 9.7], [3.7, 4.3, 6.9, 10.1]];
const FAR: [[f32; 4]; 2] = [[5.3, 11.3, 17.9, 23.1], [6.1, 10.7, 19.3, 21.7]];

/// Where the read heads stand.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Heads {
    /// Samples per step.
    pub step: f32,
    pub steps: usize,
    pub reverse: bool,
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub heads: Heads,
    pub taps: [f32; TAPS],
    pub feedback: f32,
    pub spread: f32,
    pub diffuse: f32,
    pub wobble: f32,
    pub slide: bool,
}

pub struct Echo {
    sr: f32,
    input: [DelayLine; 2],
    line: [DelayLine; 2],
    near: [Diffuser; 2],
    far: [Diffuser; 2],
    pub chain: Chain,
    now: Option<Heads>,
    old: Heads,
    fade: f32,
    step_per: f32,
    gains: [f32; TAPS],
    gain_goal: [f32; TAPS],
    set: Settings,
    feedback: f32,
    spread: f32,
    blur: f32,
    far_ok: f32,
    /// Position inside the slice being played backwards.
    slice: f32,
    reversed: f32,
    wow: [Lfo; 2],
    flutter: Lfo,
    drift: Drift,
    depth: f32,
    slew: f32,
    makeup: f32,
    makeup_goal: f32,
}

impl Echo {
    pub fn new() -> Self {
        let lines = || [DelayLine::new(), DelayLine::new()];
        let blur = || [Diffuser::new(), Diffuser::new()];
        let heads = Heads { step: 12_000.0, steps: 1, reverse: false };
        Self {
            sr: 48_000.0,
            input: lines(),
            line: lines(),
            near: blur(),
            far: blur(),
            chain: Chain::new(),
            now: None,
            old: heads,
            fade: 1.0,
            step_per: 0.0,
            gains: [0.0; TAPS],
            gain_goal: [0.0; TAPS],
            set: Settings { heads, taps: [0.0; TAPS], feedback: 0.0, spread: 0.0, diffuse: 0.0, wobble: 0.0, slide: false },
            feedback: 0.0,
            spread: 0.0,
            blur: 0.0,
            far_ok: 0.0,
            slice: 0.0,
            reversed: 0.0,
            wow: [Lfo::new(3), Lfo::new(4)],
            flutter: Lfo::new(5),
            drift: Drift::new(6),
            depth: 0.0,
            slew: 0.0,
            makeup: 1.0,
            makeup_goal: 1.0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for k in 0..2 {
            self.input[k].prepare(sr, 5000.0);
            self.line[k].prepare(sr, MAX_S * 1000.0 + 100.0);
            self.near[k].prepare(sr, &NEAR[k]);
            self.far[k].prepare(sr, &FAR[k]);
            self.wow[k].prepare(sr);
            self.wow[k].set_shape(LfoShape::Sine);
            self.wow[k].set_rate(0.61);
            self.wow[k].set_phase_offset(0.2 * k as f32);
        }
        self.flutter.prepare(sr);
        self.flutter.set_rate(5.7);
        self.drift.prepare(sr, 1.3);
        self.chain.prepare(sr);
        self.slew = 1.0 - (-1.0 / (0.012 * sr)).exp();
        self.reset();
    }
    pub fn reset(&mut self) {
        self.input.iter_mut().chain(&mut self.line).for_each(DelayLine::reset);
        self.near.iter_mut().chain(&mut self.far).for_each(Diffuser::reset);
        self.wow.iter_mut().for_each(Lfo::reset);
        self.flutter.reset();
        self.drift.reset();
        self.chain.reset();
        self.now = None;
        self.fade = 1.0;
        self.slice = 0.0;
    }
    /// Once per chunk of `n` samples. `beat_phase` 0..1 is the place inside the current step, if the song is running.
    pub fn set(&mut self, s: Settings, n: usize, beat_phase: Option<f32>) {
        self.set = s;
        let far = FAR[0].iter().sum::<f32>() * 0.001 * self.sr;
        self.far_ok = ((s.heads.step * s.heads.steps as f32 - far) / (0.03 * self.sr)).clamp(0.0, 1.0);
        for (k, g) in self.gain_goal.iter_mut().enumerate() {
            *g = if k < s.heads.steps { s.taps[k] } else { 0.0 };
        }
        self.step_per = 0.0;
        self.makeup_goal = self.chain.makeup();
        if self.now.is_none() {
            self.makeup = self.makeup_goal;
        }
        match self.now {
            None => {
                self.now = Some(s.heads);
                (self.gains, self.feedback, self.spread) = (self.gain_goal, s.feedback, s.spread);
                self.depth = s.wobble;
                self.blur = (s.diffuse * 8.0).min(1.0);
                self.reversed = s.heads.reverse as u8 as f32;
            }
            Some(mut h) if h != s.heads => {
                let same = h.steps == s.heads.steps && h.reverse == s.heads.reverse;
                if s.slide && same {
                    // The heads travel, and the pitch bends on the way.
                    let gap = s.heads.step - h.step;
                    let k = 1.0 - (-(n as f32) / (0.14 * self.sr)).exp();
                    if gap.abs() < 0.5 {
                        h.step = s.heads.step;
                    } else {
                        self.step_per = gap * k / n as f32;
                    }
                    self.now = Some(h);
                } else if self.fade >= 1.0 {
                    self.old = h;
                    self.now = Some(s.heads);
                    self.fade = 0.0;
                }
            }
            _ => {}
        }
        let g = 0.72 * s.diffuse.sqrt();
        self.near.iter_mut().chain(&mut self.far).for_each(|d| d.set_amount(g));
        // Follow the song, but only correct real jumps: rounding must not make the head jitter.
        if let Some(p) = beat_phase {
            let want = p * s.heads.step;
            let off = (want - self.slice).abs();
            if off.min(s.heads.step - off) > 200.0 {
                self.slice = want;
            }
        }
    }
    /// Reads both channels at a delay, whole samples when nothing moves.
    #[inline]
    fn read(&self, delay: f32, moving: Option<[f32; 2]>) -> [f32; 2] {
        match moving {
            None => {
                let d = delay.max(0.0).round() as usize;
                [self.line[0].read(d), self.line[1].read(d)]
            }
            Some(m) => [self.line[0].read_cubic(delay + m[0]), self.line[1].read_cubic(delay + m[1])],
        }
    }
    /// The slice of `step` samples that just ended, backwards, with short fades at its ends.
    #[inline]
    fn backwards(&mut self, step: f32) -> [f32; 2] {
        let len = step.min(0.5 * self.input[0].max_delay() as f32 - 2.0);
        self.slice += 1.0;
        if self.slice >= len {
            self.slice = 0.0;
        }
        let p = self.slice;
        let edge = (0.006 * self.sr).min(0.25 * len);
        let w = (p.min(len - p) / edge).min(1.0);
        let w = w * w * (3.0 - 2.0 * w);
        let d = (2.0 * p) as usize;
        [self.input[0].read(d) * w, self.input[1].read(d) * w]
    }
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> [f32; 2] {
        let s = self.set;
        let Some(mut now) = self.now else { return [0.0; 2] };
        let k = self.slew;
        self.feedback += (s.feedback - self.feedback) * k;
        self.spread += (s.spread - self.spread) * k;
        self.depth += (s.wobble - self.depth) * k;
        self.blur += ((s.diffuse * 8.0).min(1.0) - self.blur) * k;
        self.reversed += (now.reverse as u8 as f32 - self.reversed) * k;
        now.step += self.step_per;
        self.now = Some(now);

        let latency = self.chain.kind().latency();
        let ms = 0.001 * self.sr;
        let moving = if self.depth > 1e-4 {
            let depth = self.depth * self.depth * ms;
            let f = 0.16 * depth * self.flutter.tick();
            let d = 0.9 * depth * self.drift.tick();
            let base = 4.0 * depth + 1.0;
            Some([0, 1].map(|i| base + 2.6 * depth * self.wow[i].tick() + f + d))
        } else if self.step_per != 0.0 {
            Some([0.0; 2])
        } else {
            None
        };
        // The wobble only ever adds delay, by `base` on average; take that off again.
        let base = if self.depth > 1e-4 { 4.0 * self.depth * self.depth * ms + 1.0 } else { 0.0 };

        // Around the loop.
        let far = FAR[0].iter().sum::<f32>() * ms;
        let d = now.step * now.steps as f32 - 1.0 - latency - base;
        let mut back = self.read(d, moving);
        let w = self.blur * self.far_ok;
        if w > 1e-3 {
            let x = self.read(d - far, moving);
            for i in 0..2 {
                back[i] = lerp(back[i], self.far[i].tick(x[i]), w);
            }
        }
        if self.fade < 1.0 {
            let o = self.read(self.old.step * self.old.steps as f32 - 1.0 - latency - base, moving);
            back = [lerp(o[0], back[0], self.fade), lerp(o[1], back[1], self.fade)];
        }
        if now.steps & 1 == 1 {
            back = [lerp(back[0], back[1], self.spread), lerp(back[1], back[0], self.spread)];
        }
        self.input[0].push(l);
        self.input[1].push(r);
        let mut x = [l, r];
        if self.reversed > 1e-3 {
            let b = self.backwards(now.step);
            x = [lerp(l, b[0], self.reversed), lerp(r, b[1], self.reversed)];
        }
        // Ping-pong: everything enters on the left and changes sides at every step.
        let p = self.spread;
        let x = [lerp(x[0], 0.7 * (x[0] + x[1]), p), x[1] * (1.0 - p)];
        let w = self.chain.tick([x[0] + back[0] * self.feedback, x[1] + back[1] * self.feedback]);
        self.line[0].push(w[0]);
        self.line[1].push(w[1]);

        // The taps.
        let blur = self.blur;
        let near = NEAR[0].iter().sum::<f32>() * ms;
        let (mut sharp, mut soft) = ([0.0f32; 2], [0.0f32; 2]);
        for i in 0..TAPS {
            self.gains[i] += (self.gain_goal[i] - self.gains[i]) * k;
            let g = self.gains[i];
            if g < 1e-4 {
                continue;
            }
            let swap = if i & 1 == 1 { p } else { 0.0 };
            let mut add = |h: Heads, g: f32| {
                let d = h.step * (i as f32 + if h.reverse { 0.0 } else { 1.0 }) - latency - base;
                for (out, d, w) in [(&mut sharp, d, 1.0 - blur), (&mut soft, d - near, blur)] {
                    if w > 1e-3 {
                        let v = self.read(d.max(0.0), moving);
                        out[0] += g * w * lerp(v[0], v[1], swap);
                        out[1] += g * w * lerp(v[1], v[0], swap);
                    }
                }
            };
            add(now, g * self.fade);
            if self.fade < 1.0 {
                add(self.old, g * (1.0 - self.fade));
            }
        }
        self.fade = (self.fade + 1.0 / (0.03 * self.sr)).min(1.0);
        if blur > 1e-3 {
            sharp[0] += self.near[0].tick(soft[0]);
            sharp[1] += self.near[1].tick(soft[1]);
        }
        self.makeup += (self.makeup_goal - self.makeup) * k;
        let m = self.makeup;
        [sharp[0] * m, sharp[1] * m]
    }
}
