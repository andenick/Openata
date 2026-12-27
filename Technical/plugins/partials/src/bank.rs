//! Up to 96 sine partials per voice, each with its own envelope, drift and place in the stereo field.
//!
//! Partials above hearing are never computed, so there is nothing to alias.

use crate::hands::{Bank, Hand};
use ct_core::CHUNK;
use ct_dsp::synth::StartKind;
use ct_dsp::util::{Rng, midi_to_hz};

pub const VOICES: usize = 10;
pub const MAX: usize = 96;
pub const DRAWN: usize = 16;
/// Partials fade out between these frequencies.
const EDGE: [f32; 2] = [17_000.0, 19_500.0];

/// Sine of a phase in turns, |error| < 5e-7.
#[inline(always)]
pub fn sine(x: f32) -> f32 {
    const ROUND: f32 = 12_582_912.0;
    let t = x - ((x + ROUND) - ROUND);
    let a = t.abs();
    let q = a.min(0.5 - a);
    let z = q * q;
    (q * (6.283_185_3 + z * (-41.341_702 + z * (81.605_25 + z * (-76.705_86 + z * (42.058_693 - z * 15.094_643)))))).copysign(t)
}

#[derive(Clone, Copy, PartialEq, Default)]
pub struct Sound {
    /// dB per octave, negative is darker.
    pub tilt: f32,
    /// -1 only odd partials, 1 only even ones (and the first).
    pub odd_even: f32,
    pub stretch: f32,
    pub blur: f32,
    /// Hz, and dB at the peak.
    pub formant: f32,
    pub depth: f32,
    pub fade: f32,
    pub morph: f32,
    pub count: f32,
    pub drift: f32,
    pub width: f32,
    /// Attack ms, bloom 0..1, decay ms, sustain, release ms.
    pub env: [f32; 5],
    pub velocity: f32,
    pub drawn: [f32; DRAWN],
    pub press_to: usize,
    pub press: f32,
    pub slide_to: usize,
    pub slide: f32,
    pub wheel: f32,
}

/// Frequency of partial `k` (from 1) as a multiple of the note.
pub fn place(k: f32, stretch: f32) -> f32 {
    // Bent, so that the middle of the knob is fine enough to tune a piano-like stretch.
    (k.log2() * (1.0 + 0.3 * stretch * stretch.abs())).exp2()
}
/// Height of partial `k` before formant, envelopes and fingers.
pub fn height(s: &Sound, k: usize) -> f32 {
    let n = k as f32;
    let shaped = 10f32.powf(s.tilt * n.log2() / 20.0)
        * if k == 1 {
            1.0
        } else if k % 2 == 1 {
            1.0 - s.odd_even.max(0.0)
        } else {
            1.0 + s.odd_even.min(0.0)
        }
        * (s.count + 1.0 - n).clamp(0.0, 1.0);
    let drawn = if k <= DRAWN {
        let v = s.drawn[k - 1];
        // The top of a bar is 0 dB, halfway -18, the bottom nothing.
        10f32.powf((v - 1.0) * 1.8) * (v * 12.0).min(1.0)
    } else {
        0.0
    };
    shaped + (drawn - shaped) * s.morph
}
/// Gain of the formant in dB at `hz`: a peak and a smaller one above it, as in a throat.
#[inline(always)]
pub fn formant_db(hz: f32, at: f32, depth: f32) -> f32 {
    let bell = |r: f32, w: f32| {
        let u = r * w;
        1.0 / (1.0 + u * u)
    };
    // (r - 1/r) is close to twice the distance in octaves times ln 2, without a logarithm.
    let r = hz / at;
    let q = r / 2.7;
    depth * (bell(r - 1.0 / r, 1.6) + 0.6 * bell(q - 1.0 / q, 2.2) - 0.25)
}

/// What all voices share, renewed when a knob moves.
struct Table {
    amp: [f32; MAX],
    ratio: [f32; MAX],
    log: [f32; MAX],
    pan: [f32; MAX],
    attack: [f32; MAX],
    decay: [f32; MAX],
    release: [f32; MAX],
    sustain: [f32; MAX],
    used: usize,
}
#[derive(Clone)]
struct Voice {
    phase: [f32; MAX],
    left: [f32; MAX],
    right: [f32; MAX],
    rise: [f32; MAX],
    fall: [f32; MAX],
    wander: [f32; MAX],
    down: bool,
    quick: bool,
    gone: f32,
    vel: f32,
    time: f32,
}
impl Voice {
    fn new() -> Self {
        Self {
            phase: [0.0; MAX],
            left: [0.0; MAX],
            right: [0.0; MAX],
            rise: [0.0; MAX],
            fall: [1.0; MAX],
            wander: [0.0; MAX],
            down: false,
            quick: false,
            gone: 1.0,
            vel: 0.0,
            time: 0.0,
        }
    }
}

pub struct Core {
    sr: f32,
    voice: Vec<Voice>,
    pub sound: Sound,
    table: Table,
    made: Option<(Sound, usize)>,
    chunk: usize,
    rng: Rng,
    pub out: [[f32; CHUNK]; 2],
    /// Voice to publish, and its partials' levels.
    pub watch: usize,
    pub seen: [f32; MAX],
    pub seen_at: usize,
}

impl Core {
    pub fn new() -> Self {
        let zero = [0.0; MAX];
        Self {
            sr: 48_000.0,
            voice: vec![Voice::new(); VOICES],
            sound: Sound::default(),
            table: Table { amp: zero, ratio: zero, log: zero, pan: zero, attack: zero, decay: zero, release: zero, sustain: zero, used: 0 },
            made: None,
            chunk: CHUNK,
            rng: Rng::new(0x7061_7274),
            out: [[0.0; CHUNK]; 2],
            watch: 0,
            seen: zero,
            seen_at: 0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.reset();
    }
    pub fn reset(&mut self) {
        self.voice.iter_mut().for_each(|v| *v = Voice::new());
        self.rng = Rng::new(0x7061_7274);
        self.made = None;
        self.out = [[0.0; CHUNK]; 2];
        self.seen = [0.0; MAX];
    }
    pub fn begin(&mut self, sound: Sound, n: usize) {
        self.sound = sound;
        self.chunk = n;
        self.out = [[0.0; CHUNK]; 2];
        // Fingers and the wheel do not change the table.
        let key = Sound { wheel: 0.0, press: 0.0, slide: 0.0, formant: 0.0, depth: 0.0, ..sound };
        if self.made != Some((key, n)) {
            self.made = Some((key, n));
            self.build(n);
        }
    }
    fn build(&mut self, n: usize) {
        let (s, t) = (self.sound, &mut self.table);
        let ms = n as f32 * 1000.0 / self.sr;
        let [attack, bloom, decay, sustain, release] = s.env;
        // Share of the way in one chunk for a time to 60 dB.
        let part = |time: f32| 1.0 - (-6.9 * ms / time.max(0.3)).exp();
        let mut power = 0.0;
        t.used = 0;
        for i in 0..MAX {
            let k = (i + 1) as f32;
            t.log[i] = k.log2();
            t.ratio[i] = place(k, s.stretch);
            t.amp[i] = height(&s, i + 1);
            power += t.amp[i] * t.amp[i];
            if t.amp[i] > 1e-5 {
                t.used = i + 1;
            }
            // First partial in the middle, the others further and further out on alternating sides.
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            t.pan[i] = side * s.width * (t.log[i] / 3.0).min(1.0) * 0.9;
            // Bloom lets high partials arrive later, Fade lets them leave sooner.
            t.attack[i] = part((attack * 2.2 + 0.6) * (1.0 + 14.0 * bloom * bloom * t.log[i]) + 900.0 * bloom * bloom * t.log[i]);
            let hurry = (-1.1 * s.fade * t.log[i]).exp2();
            t.decay[i] = part(decay * hurry);
            t.release[i] = 1.0 - part(release * (-0.35 * s.fade * t.log[i]).exp2());
            t.sustain[i] = sustain * (-1.0 * s.fade * (1.0 - sustain) * t.log[i]).exp2();
        }
        // Equal loudness for thin and rich spectra, not equal peaks.
        let norm = power.max(1e-6).powf(-0.4);
        t.amp.iter_mut().for_each(|a| *a *= norm);
    }
}

impl Bank for Core {
    fn start(&mut self, v: usize, hand: &Hand, kind: StartKind) {
        let s = &mut self.voice[v];
        if kind == StartKind::Fresh {
            *s = Voice::new();
            // Sines from zero make a firm attack; blurred sounds start from anywhere.
            let loose = (self.sound.blur * 2.0).min(1.0);
            s.phase.iter_mut().skip(1).for_each(|p| *p = loose * self.rng.uniform());
            s.time = 40.0 * self.rng.uniform();
        }
        if kind != StartKind::Legato {
            (s.down, s.quick, s.gone, s.vel) = (true, false, 1.0, hand.vel);
            s.fall = [1.0; MAX];
        }
    }
    fn release(&mut self, v: usize, quick: bool) {
        self.voice[v].down = false;
        self.voice[v].quick |= quick;
    }
    fn render(&mut self, v: usize, hand: &Hand, from: usize, to: usize) -> bool {
        let (k, sr, t) = (self.sound, self.sr, &self.table);
        let n = to - from;
        let share = n as f32 / self.chunk as f32;
        let secs = n as f32 / sr;
        let s = &mut self.voice[v];

        let press = |i: usize| if k.press_to == i { hand.press * k.press } else { 0.0 };
        let slide = |i: usize| if k.slide_to == i { hand.slide * k.slide } else { 0.0 };
        let open = press(0) + slide(1);
        let hit = (s.vel - 0.8) * k.velocity;
        // dB per octave added by touch, as an exponent of 2.
        let lift = (11.0 * hit + 9.0 * open) / 6.02;
        let at = k.formant * (2.6 * press(1) + 2.6 * slide(0)).exp2();
        let depth = k.depth + 8.0 * (press(1).abs() + slide(0).abs());
        let blur = (k.blur + press(2) + slide(2)).clamp(0.0, 1.0);
        let vib = hand.vib * (0.5 * k.wheel);
        let base = midi_to_hz(hand.pitch + vib);
        let swell = if k.press_to == 3 {
            let d = k.press.abs();
            1.0 - d + d * if k.press > 0.0 { 1.15 * hand.press } else { 1.0 - hand.press }
        } else {
            1.0 + 0.2 * open
        };
        let loud = (3.3 * hit).exp2() * swell;
        let hold = if k.press_to == 3 { hand.press } else { 0.6 * open.max(0.0) }.min(1.0);
        let extra = if k.press_to == 4 { press(4) } else { 0.0 };

        s.time += secs;
        if s.quick {
            s.gone *= (-secs / 0.004).exp();
        }
        // Blur widens each partial into a band: its pitch and level wander several times a second.
        let wide = blur * blur;
        let stir = 1.0 - (-secs * (12.0 + 60.0 * wide)).exp();
        let shake = (1.5 / stir.max(1e-4)).sqrt();
        let top = EDGE[1].min(0.46 * sr);
        let near = EDGE[0].min(0.40 * sr);
        let gains = hand.gain[1] * loud;
        let over = 1.0 / n as f32;
        let mut peak = 0.0f32;
        let [ol, or] = &mut self.out;
        let (ol, or) = (&mut ol[from..to], &mut or[from..to]);

        for i in 0..MAX {
            let was = (s.left[i], s.right[i]);
            let ratio = if extra == 0.0 { t.ratio[i] } else { t.ratio[i] * (extra * extra.abs() * 0.3 * t.log[i]).exp2() };
            let hz = base * ratio;
            if i >= t.used || hz >= top {
                // Gone from the table or out of hearing: let it fall silent within this chunk.
                if was.0 == 0.0 && was.1 == 0.0 {
                    if hz >= top && i >= t.used {
                        break;
                    }
                    continue;
                }
            }
            // Envelopes.
            s.rise[i] += (1.0 - s.rise[i]) * t.attack[i] * share;
            if s.down {
                let goal = t.sustain[i].max(hold);
                let pace = if goal > s.fall[i] { t.decay[i].max(0.015) } else { t.decay[i] };
                // Decay waits for the attack.
                s.fall[i] += (goal - s.fall[i]) * pace * share * s.rise[i] * s.rise[i];
            } else {
                s.fall[i] *= 1.0 - (1.0 - t.release[i]) * share;
            }
            let mut level = 0.0;
            if i < t.used && hz < top {
                let tone = lift * t.log[i] + formant_db(hz, at, depth) * (1.0 / 6.02);
                level = t.amp[i] * tone.exp2() * s.rise[i] * s.fall[i] * s.gone;
                if hz > near {
                    level *= (top - hz) / (top - near);
                }
                if k.drift > 0.0 {
                    let rate = 0.11 + 0.031 * ((i * 7) % 11) as f32;
                    level *= 1.0 + 0.85 * k.drift * sine(s.time * rate + 0.381_97 * i as f32);
                }
            }
            let mut pan = t.pan[i];
            let mut bent = hz;
            if wide > 1e-4 {
                s.wander[i] += (self.rng.bipolar() * shake - s.wander[i]) * stir;
                let w = s.wander[i];
                bent *= 1.0 + 0.022 * wide * w;
                level *= (1.0 + 0.5 * wide * w).clamp(0.2, 2.0);
                pan = (pan + 0.4 * blur * k.width * w).clamp(-1.0, 1.0);
            }
            peak = peak.max(level);
            if v == self.watch {
                self.seen[i] = level * gains;
            }
            let now = (level * gains * (0.5 - 0.5 * pan).max(0.0).sqrt(), level * gains * (0.5 + 0.5 * pan).max(0.0).sqrt());
            (s.left[i], s.right[i]) = now;
            let inc = bent / sr;
            let start = s.phase[i];
            s.phase[i] = (start + inc * n as f32).fract();
            if was.0.max(was.1).max(now.0).max(now.1) < 3e-6 {
                continue;
            }
            // A rotating pointer, set anew from its phase every chunk so that nothing accumulates.
            let (mut y, mut x) = (sine(start + inc), sine(start + inc + 0.25));
            let (dy, dx) = (sine(inc), sine(inc + 0.25));
            let (da, db) = ((now.0 - was.0) * over, (now.1 - was.1) * over);
            let (mut a, mut b) = (was.0 + da, was.1 + db);
            for (l, r) in ol.iter_mut().zip(or.iter_mut()) {
                *l += y * a;
                *r += y * b;
                (y, x) = (y * dx + x * dy, x * dx - y * dy);
                a += da;
                b += db;
            }
        }
        // Silent for good: released, or decayed with nothing holding it.
        let rising = s.rise[0] < 0.5;
        rising || peak > 1e-5
    }
}
