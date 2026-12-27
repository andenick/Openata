//! Six sine operators per voice, computed at four times the sample rate, one operator at a time
//! over a whole chunk so that the compiler can use vector instructions.

use crate::hands::{Bank, Hand};
use crate::recipes::{Op, RECIPES};
use ct_core::engine::CHUNK;
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_dsp::synth::StartKind;
use ct_dsp::util::midi_to_hz;

pub const VOICES: usize = 12;
const MAX: usize = CHUNK * 4;
const TURN: f32 = 4_294_967_296.0;

/// Sine of a phase in turns, |error| < 5e-7 while |x| < 1000. No branches and no library calls.
#[inline(always)]
pub fn sine(x: f32) -> f32 {
    const ROUND: f32 = 12_582_912.0;
    let t = x - ((x + ROUND) - ROUND);
    let a = t.abs();
    let q = a.min(0.5 - a);
    let z = q * q;
    let y = q * (6.283_185_3 + z * (-41.341_702 + z * (81.605_25 + z * (-76.705_86 + z * (42.058_693 - z * 15.094_643)))));
    y.copysign(t)
}

/// Knob positions as the voices use them, renewed every chunk.
#[derive(Clone, Copy)]
pub struct Sound {
    pub recipe: usize,
    /// Factor on every modulation index.
    pub bright: f32,
    /// -1..=1: weight of modulators at low or high ratios.
    pub harmonics: f32,
    pub clang: f32,
    pub fade: f32,
    pub length: f32,
    pub dynamics: f32,
    /// Added to the attacks, ms.
    pub attack: f32,
    pub release: f32,
    pub feedback: f32,
    pub width: f32,
    pub trim: [f32; 6],
    /// 0 keeps the recipe's ratio.
    pub ratio: [f32; 6],
    /// Octaves of vibrato at full wheel and full pressure.
    pub vib_wheel: f32,
    pub press_to: usize,
    pub press: f32,
    pub slide_to: usize,
    pub slide: f32,
}
impl Sound {
    pub fn ratio_of(&self, i: usize, clang: f32) -> f32 {
        const PULL: [f32; 6] = [0.0, 0.41, 0.0, 0.137, 0.0, 0.273];
        let o = &RECIPES[self.recipe].op[i];
        let r = if self.ratio[i] > 0.0 { self.ratio[i] } else { o.ratio };
        // Carriers stay in tune, so that a clangorous sound still has a pitch.
        let k = if o.to == 0 { 0.0 } else { PULL[i] + 0.07 * i as f32 };
        r * (1.0 + clang * clang * k) * (1.0 + o.cents * self.width * 5.777e-4)
    }
    /// Index in radians or carrier amplitude at velocity 0.8 on middle C, before any finger.
    pub fn level_of(&self, i: usize, harmonics: f32) -> f32 {
        let o = &RECIPES[self.recipe].op[i];
        let t = self.trim[i];
        if o.to == 0 {
            return o.level * t;
        }
        // Rank by ratio: 1 sits at the bottom, 14 at the top.
        let rank = (o.ratio.max(1.0).log2() / 1.9 - 1.0).clamp(-1.0, 1.0);
        o.level * t * self.bright * (1.5 * harmonics * rank).exp2()
    }
    pub fn feedback_of(&self, i: usize) -> f32 {
        let o = &RECIPES[self.recipe].op[i];
        // The knob also wakes the last operator of recipes that have no feedback of their own.
        let own = if o.fb > 0.0 { o.fb } else if i == 5 && RECIPES[self.recipe].op.iter().all(|o| o.fb == 0.0) { 0.35 } else { 0.0 };
        (own * self.feedback * 2.0).min(1.5)
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Stage {
    #[default]
    Off,
    Attack,
    Decay,
    Release,
}
#[derive(Clone, Copy, Default)]
struct Env {
    stage: Stage,
    level: f32,
    /// Slowly falling sustain level.
    rest: f32,
}
/// Share of the way covered in `n` samples by an exponential that needs `ms` for 60 dB.
#[inline]
fn part(ms: f32, n: f32) -> f32 {
    1.0 - (-6.9078 * n / ms.max(0.05)).exp()
}
impl Env {
    /// `n` in ms.
    fn step(&mut self, o: &Op, n: f32, attack: f32, stretch: f32, release: f32, lean: f32) -> f32 {
        match self.stage {
            Stage::Off => {}
            Stage::Attack => {
                // Aims at 1.25 and turns at 1.
                self.level += (1.25 - self.level) * (1.0 - (-1.61 * n / (o.a + attack).max(0.3)).exp());
                if self.level >= 1.0 {
                    (self.level, self.stage, self.rest) = (1.0, Stage::Decay, o.s);
                }
            }
            Stage::Decay => {
                if o.hold > 0.0 {
                    self.rest *= 1.0 - part(o.hold * stretch, n);
                }
                // Leaning on the key keeps the sound alive.
                let to = self.rest.max(lean);
                let k = if to > self.level { part(500.0, n) } else { part(o.d * stretch, n) };
                self.level += (to - self.level) * k;
                if self.level < 2e-5 && to < 1e-5 {
                    (self.level, self.stage) = (0.0, Stage::Off);
                }
            }
            Stage::Release => {
                self.level *= 1.0 - part(release, n);
                if self.level < 2e-5 {
                    (self.level, self.stage) = (0.0, Stage::Off);
                }
            }
        }
        self.level
    }
}

#[derive(Clone, Copy, Default)]
pub struct Voice {
    recipe: usize,
    phase: [u32; 6],
    env: [Env; 6],
    /// Output level of each operator at the end of the last segment.
    amp: [f32; 6],
    /// Last two outputs, for feedback.
    own: [[f32; 2]; 6],
    loud: f32,
    vel: f32,
    quick: bool,
    /// Fades to 0 and back while the recipe changes under a held note.
    swap: f32,
    pub seen: [f32; 6],
}

pub struct Core {
    sr: f32,
    os: [Oversampler; 2],
    factor: usize,
    pub voice: [Voice; VOICES],
    pub sound: Sound,
    bus: [[f32; MAX]; 2],
    last_wheel: f32,
}

impl Core {
    pub fn new(sound: Sound) -> Self {
        Self { sr: 48_000.0, os: [Oversampler::new(), Oversampler::new()], factor: 4, voice: [Voice::default(); VOICES], sound, bus: [[0.0; MAX]; 2], last_wheel: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.factor = if sr < 60_000.0 { 4 } else if sr < 120_000.0 { 2 } else { 1 };
        for o in &mut self.os {
            o.prepare(sr, self.factor, OversamplePhase::LowLatency);
        }
        self.reset();
    }
    pub fn reset(&mut self) {
        self.os.iter_mut().for_each(Oversampler::reset);
        self.voice = [Voice::default(); VOICES];
        self.bus = [[0.0; MAX]; 2];
        self.last_wheel = 0.0;
    }
    pub fn begin(&mut self, sound: Sound, wheel: f32) {
        self.sound = sound;
        self.last_wheel = wheel;
    }
    /// Mix of all voices at the host's rate; clears the bus.
    pub fn finish(&mut self, l: &mut [f32], r: &mut [f32]) {
        let f = self.factor;
        for ((os, bus), out) in self.os.iter_mut().zip(&mut self.bus).zip([l, r]) {
            for (y, x) in out.iter_mut().zip(bus.chunks_exact_mut(f)) {
                let mut k = 0;
                *y = os.tick(0.0, |_| {
                    k += 1;
                    x[k - 1]
                });
                x.fill(0.0);
            }
        }
    }
}

impl Bank for Core {
    fn start(&mut self, v: usize, hand: &Hand, kind: StartKind) {
        let s = &mut self.voice[v];
        if kind == StartKind::Fresh {
            *s = Voice { recipe: self.sound.recipe, swap: 1.0, ..Default::default() };
        }
        if kind != StartKind::Legato {
            s.env.iter_mut().for_each(|e| e.stage = Stage::Attack);
            (s.vel, s.quick) = (hand.vel, false);
        }
    }
    fn release(&mut self, v: usize, quick: bool) {
        let s = &mut self.voice[v];
        s.quick |= quick;
        s.env.iter_mut().filter(|e| e.stage != Stage::Off).for_each(|e| e.stage = Stage::Release);
    }
    fn render(&mut self, v: usize, hand: &Hand, from: usize, to: usize) -> bool {
        let (f, sr) = (self.factor, self.sr);
        let (n, span) = ((to - from) * f, (from * f, to * f));
        let ms = (to - from) as f32 * 1000.0 / sr;
        let s = &mut self.voice[v];
        let mut k = self.sound;
        // A new recipe waits until the old one has faded out.
        if s.recipe != k.recipe {
            s.swap -= ms / 4.0;
            if s.swap <= 0.0 {
                (s.swap, s.recipe, s.own) = (0.0, k.recipe, [[0.0; 2]; 6]);
            }
            k.recipe = s.recipe;
        } else {
            s.swap = (s.swap + ms / 4.0).min(1.0);
        }
        let r = &RECIPES[k.recipe];

        let press = |i: usize| if k.press_to == i { hand.press * k.press } else { 0.0 };
        let slide = |i: usize| if k.slide_to == i { hand.slide * k.slide } else { 0.0 };
        let (open, growl) = (press(0) + slide(1), press(4));
        let clang = (k.clang + 0.8 * press(3)).clamp(0.0, 1.0);
        let harmonics = k.harmonics + slide(0) * 1.5;
        let vib = hand.vib * ((press(1).abs() + slide(2).abs()) * 0.9 + self.last_wheel * k.vib_wheel);
        // Pressing holds a decaying note up.
        let lean = (0.55 * open + 0.4 * growl).clamp(0.0, 0.6).max(press(2).abs());

        let base = midi_to_hz(hand.pitch + vib);
        let oct = (hand.pitch - 60.0) / 12.0;
        let hit = (s.vel - 0.8) * k.dynamics;
        let boost = (2.6 * open + 1.6 * growl).exp2();

        let mut hz = [0.0f32; 6];
        let mut lev = [0.0f32; 6];
        let mut band = [0.0f32; 6];
        let mut loop_gain = [0.0f32; 6];
        let mut alive = false;
        for i in (0..6).rev() {
            let o = &r.op[i];
            hz[i] = (base * k.ratio_of(i, clang)).min(0.45 * sr);
            let (stretch, attack) = if o.to == 0 { (k.length, k.attack) } else { (k.fade, k.attack * 0.7) };
            let release = if s.quick { 25.0 } else { r.release * k.release * if o.to == 0 { 1.0 } else { 1.5 } };
            let e = s.env[i].step(o, ms, attack, stretch, release, if o.s > 0.5 { lean.min(0.99) } else { lean });
            if o.to == 0 {
                alive |= s.env[i].stage != Stage::Off;
                lev[i] = k.level_of(i, harmonics) * e;
            } else {
                lev[i] = k.level_of(i, harmonics) * e * (5.0 * hit * o.vel - oct * o.key).exp2() * boost;
            }
            loop_gain[i] = (k.feedback_of(i) + 0.9 * growl * (o.fb > 0.0) as u8 as f32).clamp(0.0, 1.5) * (0.4 * hit - 0.18 * oct.max(0.0)).exp2();
            // Bandwidth after Carson, stack by stack.
            band[i] = hz[i] * (1.0 + 5.0 * loop_gain[i]);
            for j in i + 1..6 {
                if r.op[j].to & (1 << i) != 0 {
                    band[i] += (lev[j] + 0.5) * band[j];
                }
            }
        }
        // Keep the side bands below where they would fold back into hearing.
        let room = f as f32 * sr - 18_000.0;
        let widest = (0..6).filter(|&i| r.op[i].to == 0).fold(0.0f32, |a, i| a.max(band[i]));
        let tame = if widest > room { (room / widest).powf(1.5) } else { 1.0 };

        let loud = (4.0 * hit).exp2() * (1.0 + 0.35 * open) * s.swap * (-0.09 * oct).exp2();
        let loud = if k.press_to == 2 && k.press != 0.0 {
            let d = k.press.abs();
            loud * (1.0 - d + d * if k.press > 0.0 { hand.press * 1.15 } else { 1.0 - hand.press })
        } else {
            loud
        } * r.gain;

        let mut bufs = [[0.0f32; MAX]; 6];
        let over = 1.0 / n as f32;
        let (g0, g1) = (s.loud * hand.gain[0], loud * hand.gain[1]);
        s.loud = loud;
        for i in (0..6).rev() {
            let o = &r.op[i];
            let inc = ((hz[i] / (f as f32 * sr)) * TURN) as u32;
            // Modulators are measured in turns from here on.
            let (a0, a1) = (s.amp[i], if o.to == 0 { lev[i] } else { lev[i] * tame * std::f32::consts::FRAC_1_PI * 0.5 });
            s.amp[i] = a1;
            s.seen[i] = lev[i] * if o.to == 0 { g1 } else { tame };
            let start = s.phase[i];
            s.phase[i] = start.wrapping_add(inc.wrapping_mul(n as u32));
            if a0 == 0.0 && a1 == 0.0 {
                continue;
            }
            let step = (a1 - a0) * over;
            let pm = bufs[i];
            let mut y = [0.0f32; MAX];
            const UNIT: f32 = 1.0 / TURN;
            if loop_gain[i] > 1e-3 {
                let b = loop_gain[i] * std::f32::consts::FRAC_1_PI * 0.25;
                let mut p = start;
                let [mut y1, mut y2] = s.own[i];
                for (j, y) in y[..n].iter_mut().enumerate() {
                    p = p.wrapping_add(inc);
                    let v = sine(p as i32 as f32 * UNIT + pm[j] + b * (y1 + y2));
                    (y2, y1) = (y1, v);
                    *y = v * (a0 + step * (j + 1) as f32);
                }
                s.own[i] = [y1, y2];
            } else {
                for (j, (y, m)) in y[..n].iter_mut().zip(&pm[..n]).enumerate() {
                    let p = start.wrapping_add(inc.wrapping_mul(j as u32 + 1));
                    *y = sine(p as i32 as f32 * UNIT + m) * (a0 + step * (j + 1) as f32);
                }
            }
            if o.to == 0 {
                let pan = (o.pan * k.width).clamp(-1.0, 1.0);
                let gains = [(0.5 * (1.0 - pan)).sqrt(), (0.5 * (1.0 + pan)).sqrt()];
                let slope = (g1 - g0) * over;
                for (bus, g) in self.bus.iter_mut().zip(gains) {
                    for (j, (b, y)) in bus[span.0..span.1].iter_mut().zip(&y[..n]).enumerate() {
                        *b += y * g * (g0 + slope * (j + 1) as f32);
                    }
                }
            } else {
                for (t, buf) in bufs[..i].iter_mut().enumerate() {
                    if o.to & (1 << t) != 0 {
                        buf[..n].iter_mut().zip(&y[..n]).for_each(|(b, y)| *b += y);
                    }
                }
            }
        }
        alive
    }
}

/// The wave a middle C has just after its attack, for the picture: the same formulas, held still.
pub fn portrait(k: &Sound, vel: f32, cycles: f32, n: usize) -> Vec<f32> {
    let r = &RECIPES[k.recipe];
    let hit = (vel - 0.8) * k.dynamics;
    let mut own = [[0.0f32; 2]; 6];
    // Fine steps, because high ratios move fast.
    let fine = 8;
    let mut out = Vec::with_capacity(n);
    for j in 0..n * fine {
        let t = j as f32 / (n * fine) as f32 * cycles;
        let mut y = [0.0f32; 6];
        let mut sum = 0.0;
        for i in (0..6).rev() {
            let o = &r.op[i];
            let pm: f32 = (i + 1..6).filter(|&m| r.op[m].to & (1 << i) != 0).map(|m| y[m]).sum();
            let b = k.feedback_of(i) * std::f32::consts::FRAC_1_PI * 0.25;
            let fb = if b > 0.0 { b * (own[i][0] + own[i][1]) } else { 0.0 };
            let v = sine(t * (k.ratio_of(i, k.clang) / (1.0 + o.cents * k.width * 5.777e-4)) + pm + fb);
            if b > 0.0 {
                own[i] = [v, own[i][0]];
            }
            let level = k.level_of(i, k.harmonics) * if o.to == 0 { r.gain } else { (5.0 * hit * o.vel).exp2() * std::f32::consts::FRAC_1_PI * 0.5 };
            y[i] = v * level;
            if o.to == 0 {
                sum += y[i];
            }
        }
        if j % fine == 0 {
            out.push(sum * (4.0 * hit).exp2());
        }
    }
    out
}
