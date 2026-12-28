//! Six sine operators per voice, computed at four times the sample rate, one operator at a time
//! over a whole chunk so that the compiler can use vector instructions.

use crate::down::Down;
use crate::hands::{Bank, Hand};
use crate::recipes::{Op, RECIPES};
use ct_core::engine::CHUNK;
use ct_dsp::synth::StartKind;
use ct_dsp::util::midi_to_hz;

pub const VOICES: usize = 12;
const MAX: usize = CHUNK * 4;
const TURN: f32 = 4_294_967_296.0;
const UNIT: f32 = 1.0 / TURN;
/// Widest band, as a share of the host's rate, that voices at twice that rate may have.
const PLAIN: f32 = 1.3;
/// Chunks after the last voice in which the down-sampling filters fall silent.
const RING: u32 = 200;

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
/// The same, arranged so that a result is ready sooner, for loops that wait for each one.
#[inline(always)]
fn prompt_sine(x: f32) -> f32 {
    const ROUND: f32 = 12_582_912.0;
    let t = x - ((x + ROUND) - ROUND);
    let a = t.abs();
    let q = a.min(0.5 - a);
    let z = q * q;
    let z2 = z * z;
    let y = (6.283_185_3 - z * 41.341_702) + z2 * ((81.605_25 - z * 76.705_86) + z2 * (42.058_693 - z * 15.094_643));
    (q * y).copysign(t)
}

/// Knob positions as the voices use them, renewed every chunk.
#[derive(Clone, Copy, PartialEq)]
pub struct Sound {
    pub recipe: usize,
    /// Added to every note, in semitones.
    pub tune: f32,
    /// Factor on every modulation index.
    pub bright: f32,
    /// -1..=1: weight of operators at low or high ratios.
    pub harmonics: f32,
    /// Octaves of level each operator gains at Harmonics 1, see [`Self::lean`].
    pub leans: [f32; 6],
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
    /// What Harmonics does to each operator of the chosen voice. Its own operators are the measure:
    /// those above their average ratio gain, those below lose, and all indices rise a little, so
    /// that voices with a single ratio get glassier as well. Carriers only trade level.
    pub fn lean(&self) -> [f32; 6] {
        let ops = &RECIPES[self.recipe].op;
        let place: [f32; 6] = std::array::from_fn(|i| if self.ratio[i] > 0.0 { self.ratio[i] } else { ops[i].ratio }.max(0.5).log2());
        let mean = |carriers: bool| {
            let (a, b) = (0..6).filter(|&i| (ops[i].to == 0) == carriers).map(|i| (i, ops[i].level * self.trim[i] + 1e-6)).fold((0.0, 0.0), |(a, b), (i, w)| (a + w * place[i], b + w));
            a / b
        };
        let (low, high) = (mean(true), mean(false));
        std::array::from_fn(|i| if ops[i].to == 0 { 0.9 * (place[i] - low).clamp(-1.5, 1.5) } else { 0.7 + 1.4 * ((place[i] - high) / 1.9).clamp(-1.0, 1.0) })
    }
    /// Indices in radians and carrier amplitudes at velocity 0.8 on middle C, before any finger.
    pub fn levels(&self, harmonics: f32) -> [f32; 6] {
        let ops = &RECIPES[self.recipe].op;
        let mut v: [f32; 6] = std::array::from_fn(|i| ops[i].level * self.trim[i] * if ops[i].to == 0 { 1.0 } else { self.bright });
        let h = harmonics.clamp(-1.6, 1.6);
        if h != 0.0 {
            let power = |v: &[f32; 6]| (0..6).filter(|&i| ops[i].to == 0).map(|i| v[i] * v[i]).sum::<f32>() + 1e-12;
            let before = power(&v);
            v.iter_mut().zip(self.leans).for_each(|(v, l)| *v *= (h * l).exp2());
            // Carriers lean without getting louder.
            let k = (before / power(&v)).sqrt();
            (0..6).filter(|&i| ops[i].to == 0).for_each(|i| v[i] *= k);
        }
        v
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
/// Share of the way covered in `n` ms by an exponential that needs `ms` for 60 dB.
#[inline]
fn part(ms: f32, n: f32) -> f32 {
    1.0 - (-6.9078 * n / ms.max(0.05)).exp()
}
/// Shares of the way that one operator's envelope covers in one segment.
#[derive(Clone, Copy, Default)]
struct Rate {
    up: f32,
    hold: f32,
    fall: f32,
    out: f32,
}
/// The same for all operators; every voice uses them until a knob moves.
#[derive(Clone, Copy, Default)]
struct Rates {
    /// Voice and length of the segment in samples; length 0 is never asked for.
    key: (usize, usize),
    op: [Rate; 6],
    lift: f32,
    quick: f32,
}
impl Rates {
    fn new(k: &Sound, recipe: usize, len: usize, sr: f32) -> Self {
        let (r, n) = (&RECIPES[recipe], len as f32 * 1000.0 / sr);
        let op = r.op.map(|o| {
            let (stretch, attack, release) = if o.to == 0 { (k.length, k.attack, 1.0) } else { (k.fade, k.attack * 0.7, 1.5) };
            Rate {
                up: 1.0 - (-1.61 * n / (o.a + attack).max(0.3)).exp(),
                hold: if o.hold > 0.0 { part(o.hold * stretch, n) } else { 0.0 },
                fall: part(o.d * stretch, n),
                out: part(r.release * k.release * release, n),
            }
        });
        Self { key: (recipe, len), op, lift: part(500.0, n), quick: part(25.0, n) }
    }
}
impl Env {
    fn step(&mut self, o: &Op, r: &Rate, out: f32, lift: f32, lean: f32) -> f32 {
        match self.stage {
            Stage::Off => {}
            Stage::Attack => {
                // Aims at 1.25 and turns at 1.
                self.level += (1.25 - self.level) * r.up;
                if self.level >= 1.0 {
                    (self.level, self.stage, self.rest) = (1.0, Stage::Decay, o.s);
                }
            }
            Stage::Decay => {
                self.rest *= 1.0 - r.hold;
                // Leaning on the key keeps the sound alive.
                let to = self.rest.max(lean);
                let k = if to > self.level { lift } else { r.fall };
                self.level += (to - self.level) * k;
                if self.level < 2e-5 && to < 1e-5 {
                    (self.level, self.stage) = (0.0, Stage::Off);
                }
            }
            Stage::Release => {
                self.level *= 1.0 - out;
                if self.level < 2e-5 {
                    (self.level, self.stage) = (0.0, Stage::Off);
                }
            }
        }
        self.level
    }
}

#[derive(Clone, Copy, Default)]
struct Tilt {
    key: Option<(usize, f32, f32)>,
    op: [f32; 6],
    feedback: f32,
    loud: f32,
}
impl Tilt {
    /// `hit`: velocity against 0.8, scaled by Dynamics; `oct`: octaves above middle C.
    fn follow(&mut self, recipe: usize, hit: f32, oct: f32) {
        if self.key != Some((recipe, hit, oct)) {
            self.key = Some((recipe, hit, oct));
            self.op = RECIPES[recipe].op.map(|o| if o.to == 0 { 1.0 } else { (5.0 * hit * o.vel - oct * o.key).exp2() });
            self.feedback = (0.4 * hit - 0.18 * oct.max(0.0)).exp2();
            self.loud = (4.0 * hit - 0.09 * oct).exp2();
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Voice {
    recipe: usize,
    phase: [u32; 6],
    env: [Env; 6],
    /// Output level of each operator at the end of the last segment.
    amp: [f32; 6],
    /// Last five outputs, oldest first, for feedback.
    own: [[f32; 5]; 6],
    /// Samples at once in each operator's feedback loop: 4, or fewer once the feedback has been
    /// strong in this note. See [`Loop`].
    pace: [u8; 6],
    /// What velocity and key do to modulators, feedback and level, and for which of them that is.
    tilt: Tilt,
    /// Computed at the full rate, because it has or had too much treble for half of it.
    full: bool,
    loud: f32,
    vel: f32,
    quick: bool,
    /// Fades to 0 and back while the recipe changes under a held note.
    swap: f32,
    pub seen: [f32; 6],
}

pub struct Core {
    sr: f32,
    down: Down,
    factor: usize,
    pub voice: [Voice; VOICES],
    pub sound: Sound,
    /// Its levels while no finger moves Harmonics.
    levels: [f32; 6],
    rates: Rates,
    /// Blocks until the filters below have rung out; 0 when nothing sounds.
    ringing: u32,
    bus: [[f32; MAX]; 2],
    /// Bus of the voices that run at half the rate, and chunks until the other one has rung out.
    half: [[f32; MAX]; 2],
    ringing_full: u32,
    last_wheel: f32,
}

impl Core {
    pub fn new(sound: Sound) -> Self {
        Self { sr: 48_000.0, down: Down::new(4), factor: 4, voice: [Voice::default(); VOICES], sound, levels: sound.levels(sound.harmonics), rates: Rates::default(), ringing: 0, bus: [[0.0; MAX]; 2], half: [[0.0; MAX]; 2], ringing_full: 0, last_wheel: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.factor = if sr < 60_000.0 { 4 } else if sr < 120_000.0 { 2 } else { 1 };
        self.down = Down::new(self.factor);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.down.reset();
        self.voice = [Voice::default(); VOICES];
        (self.bus, self.half, self.ringing_full) = ([[0.0; MAX]; 2], [[0.0; MAX]; 2], 0);
        (self.rates, self.ringing) = (Rates::default(), 0);
        self.last_wheel = 0.0;
    }
    pub fn begin(&mut self, sound: Sound, wheel: f32) {
        if self.sound != sound {
            self.sound = sound;
            self.levels = sound.levels(sound.harmonics);
            self.rates = Rates::default();
        }
        self.last_wheel = wheel;
    }
    /// Mix of all voices at the host's rate; clears the bus. False when all is silent.
    pub fn finish(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        if self.ringing == 0 {
            return false;
        }
        self.ringing -= 1;
        if self.factor != 4 {
            self.down.run(&mut self.bus, l, r);
            return true;
        }
        let full = (self.ringing_full > 0).then_some(&mut self.bus);
        self.down.run_two(full, &mut self.half, l, r);
        self.ringing_full = self.ringing_full.saturating_sub(1);
        true
    }
}

/// An operator that modulates itself.
struct Loop {
    start: u32,
    inc: u32,
    /// Half the feedback, in turns.
    b: f32,
    /// Level at the start and its step per sample.
    a: (f32, f32),
}
impl Loop {
    /// Computes `N` samples at once, which makes the loop `N` and a half samples long: 23 us with 4 at
    /// the full rate and 26 us with 2 at half of it. One sample of the hardware that made this sound
    /// known took 20 us, averaged like here to keep the loop calm. Near one radian so long a loop
    /// starts to ring by itself near 20 kHz, which folds back; then it takes two at the full rate, and
    /// with still more feedback one at a time.
    #[inline(always)]
    fn run<const N: usize>(self, y: &mut [f32], pm: &[f32], own: &mut [f32; 5]) {
        let mut past = *own;
        for (k, (y, m)) in y.chunks_mut(N).zip(pm.chunks(N)).enumerate() {
            let mut v = [0.0f32; N];
            let mut pm = [0.0f32; N];
            pm[..m.len()].copy_from_slice(m);
            for (l, v) in v.iter_mut().enumerate() {
                let p = self.start.wrapping_add(self.inc.wrapping_mul((k * N + l + 1) as u32));
                let x = p as i32 as f32 * UNIT + pm[l] + self.b * (past[4 - N + l] + past[5 - N + l]);
                *v = if N < 4 { prompt_sine(x) } else { sine(x) };
            }
            for (l, y) in y.iter_mut().enumerate() {
                *y = v[l] * (self.a.0 + self.a.1 * (k * N + l + 1) as f32);
            }
            let m = y.len();
            past = std::array::from_fn(|l| if l + m < 5 { past[l + m] } else { v[l + m - 5] });
        }
        *own = past;
    }
}

impl Bank for Core {
    fn start(&mut self, v: usize, hand: &Hand, kind: StartKind) {
        let s = &mut self.voice[v];
        if kind == StartKind::Fresh {
            *s = Voice { recipe: self.sound.recipe, swap: 1.0, pace: [4; 6], ..Default::default() };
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
        let sr = self.sr;
        let ms = (to - from) as f32 * 1000.0 / sr;
        let s = &mut self.voice[v];
        let mut k = self.sound;
        // A new recipe waits until the old one has faded out.
        if s.recipe != k.recipe {
            s.swap -= ms / 4.0;
            if s.swap <= 0.0 {
                (s.swap, s.recipe, s.own) = (0.0, k.recipe, [[0.0; 5]; 6]);
            }
            k.recipe = s.recipe;
            k.leans = k.lean();
        } else {
            s.swap = (s.swap + ms / 4.0).min(1.0);
        }
        let r = &RECIPES[k.recipe];
        if self.rates.key != (k.recipe, to - from) {
            self.rates = Rates::new(&k, k.recipe, to - from, sr);
        }
        let rates = &self.rates;
        self.ringing = RING;

        let press = |i: usize| if k.press_to == i { hand.press * k.press } else { 0.0 };
        let slide = |i: usize| if k.slide_to == i { hand.slide * k.slide } else { 0.0 };
        let (open, growl) = (press(0) + slide(1), press(4));
        let clang = (k.clang + 0.8 * press(3)).clamp(0.0, 1.0);
        let harmonics = k.harmonics + slide(0) * 1.5;
        let vib = hand.vib * ((press(1).abs() + slide(2).abs()) * 0.9 + self.last_wheel * k.vib_wheel);
        // Pressing holds a decaying note up.
        let lean = (0.55 * open + 0.4 * growl).clamp(0.0, 0.6).max(press(2).abs());

        let base = midi_to_hz(hand.pitch + k.tune + vib);
        let oct = (hand.pitch + k.tune - 60.0) / 12.0;
        let hit = (s.vel - 0.8) * k.dynamics;
        s.tilt.follow(k.recipe, hit, oct);
        let tilt = &s.tilt;
        let boost = if open + growl != 0.0 { (2.6 * open + 1.6 * growl).exp2() } else { 1.0 };

        let mut hz = [0.0f32; 6];
        let mut lev = [0.0f32; 6];
        let mut band = [0.0f32; 6];
        let mut loop_gain = [0.0f32; 6];
        let mut alive = false;
        let levels = if harmonics == self.sound.harmonics && k.recipe == self.sound.recipe { self.levels } else { k.levels(harmonics) };
        for i in (0..6).rev() {
            let o = &r.op[i];
            hz[i] = (base * k.ratio_of(i, clang)).min(0.45 * sr);
            let out = if s.quick { rates.quick } else { rates.op[i].out };
            let e = s.env[i].step(o, &rates.op[i], out, rates.lift, if o.s > 0.5 { lean.min(0.99) } else { lean });
            if o.to == 0 {
                alive |= s.env[i].stage != Stage::Off;
                lev[i] = levels[i] * e;
            } else {
                lev[i] = levels[i] * e * tilt.op[i] * boost;
            }
            loop_gain[i] = (k.feedback_of(i) + 0.9 * growl * (o.fb > 0.0) as u8 as f32).clamp(0.0, 1.5) * tilt.feedback;
            // Bandwidth after Carson, stack by stack.
            band[i] = hz[i] * (1.0 + 5.0 * loop_gain[i]);
            for j in i + 1..6 {
                if r.op[j].to & (1 << i) != 0 {
                    band[i] += (lev[j] + 0.5) * band[j];
                }
            }
        }
        // Keep the side bands below where they would fold back into hearing.
        let room = self.factor as f32 * sr - 18_000.0;
        let widest = (0..6).filter(|&i| r.op[i].to == 0).fold(0.0f32, |a, i| a.max(band[i]));
        // Half the rate does for most voices; one that has needed more keeps it until its next note.
        // Strong feedback needs a shorter loop.
        for (pace, b) in s.pace.iter_mut().zip(loop_gain) {
            *pace = (*pace).min(if b > 1.2 { 1 } else if b > 1.0 { 2 } else { 4 });
        }
        s.full |= self.factor != 4 || widest > PLAIN * sr || s.pace.iter().any(|p| *p < 4);
        let f = if s.full { self.factor } else { 2 };
        let (n, span) = ((to - from) * f, (from * f, to * f));
        let bus = if s.full {
            self.ringing_full = RING;
            &mut self.bus
        } else {
            &mut self.half
        };
        let lead = if s.full { 0.0 } else { self.down.lead() as f32 };
        let tame = if widest > room { (room / widest).powf(1.5) } else { 1.0 };

        let loud = tilt.loud * (1.0 + 0.35 * open) * s.swap;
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
            let start = start.wrapping_sub((inc as f32 * lead) as u32);
            if a0 == 0.0 && a1 == 0.0 {
                continue;
            }
            let step = (a1 - a0) * over;
            let (below, rest) = bufs.split_at_mut(i);
            let pm = &rest[0];
            let mut y = [0.0f32; MAX];
            if loop_gain[i] > 1e-3 {
                let b = loop_gain[i] * std::f32::consts::FRAC_1_PI * 0.25;
                let args = Loop { start, inc, b, a: (a0, step) };
                let (y, pm) = (&mut y[..n], &pm[..n]);
                match s.pace[i] {
                    1 => args.run::<1>(y, pm, &mut s.own[i]),
                    4 if s.full => args.run::<4>(y, pm, &mut s.own[i]),
                    _ => args.run::<2>(y, pm, &mut s.own[i]),
                }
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
                for (bus, g) in bus.iter_mut().zip(gains) {
                    for (j, (b, y)) in bus[span.0..span.1].iter_mut().zip(&y[..n]).enumerate() {
                        *b += y * g * (g0 + slope * (j + 1) as f32);
                    }
                }
            } else {
                for (t, buf) in below.iter_mut().enumerate() {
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
    let levels = k.levels(k.harmonics);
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
            let level = levels[i] * if o.to == 0 { r.gain } else { (5.0 * hit * o.vel).exp2() * std::f32::consts::FRAC_1_PI * 0.5 };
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

#[cfg(test)]
mod tests {
    use super::*;
    /// A voice at half the rate sounds like one at the full rate.
    #[test]
    fn half_the_rate_makes_no_difference() {
        let play = |recipe: usize, full: bool| {
            let k = Sound {
                recipe,
                tune: 0.0,
                bright: 1.0,
                harmonics: 0.0,
                leans: [0.0; 6],
                clang: 0.0,
                fade: 1.0,
                length: 1.0,
                dynamics: 0.5,
                attack: 0.0,
                release: 1.0,
                feedback: 0.5,
                width: 0.0,
                trim: [1.0; 6],
                ratio: [0.0; 6],
                vib_wheel: 0.0,
                press_to: 0,
                press: 0.0,
                slide_to: 0,
                slide: 0.0,
            };
            let mut core = Core::new(k);
            core.prepare(48_000.0);
            let mut hand = Hand::default();
            (hand.pitch, hand.vel, hand.gain) = (48.0, 0.8, [1.0; 2]);
            core.start(0, &hand, StartKind::Fresh);
            core.voice[0].full = full;
            let mut out = vec![];
            for _ in 0..600 {
                let (mut l, mut r) = ([0.0; CHUNK], [0.0; CHUNK]);
                core.render(0, &hand, 0, CHUNK);
                core.finish(&mut l, &mut r);
                out.extend(l);
            }
            (out, core.voice[0].full)
        };
        for recipe in 0..RECIPES.len() {
            let ((a, _), (b, stayed)) = (play(recipe, true), play(recipe, false));
            let rms = |x: &mut dyn Iterator<Item = f32>| (x.map(|v| v * v).sum::<f32>()).sqrt();
            let off = 20.0 * (rms(&mut a.iter().zip(&b).map(|(a, b)| a - b)) / rms(&mut a.iter().copied())).log10();
            println!("voice {recipe}: differs by {off:.0} dB{}", if stayed { ", needed the full rate" } else { "" });
            assert!(off < -30.0);
        }
    }
}
