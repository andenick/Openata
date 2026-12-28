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
/// Partials worked on side by side. MAX is a multiple of it.
const LANES: usize = 8;
const ROUND: f32 = 12_582_912.0;

/// Sine of a phase in turns, |error| < 5e-7.
#[inline(always)]
pub fn sine(x: f32) -> f32 {
    let t = x - ((x + ROUND) - ROUND);
    let a = t.abs();
    let q = a.min(0.5 - a);
    let z = q * q;
    (q * (6.283_185_3 + z * (-41.341_702 + z * (81.605_25 + z * (-76.705_86 + z * (42.058_693 - z * 15.094_643)))))).copysign(t)
}

/// Decibels as a power of 2.
const DB: f32 = 0.166_096_4;

/// 2 to the power of `x`, relative error below 3e-7. Written so that the compiler can do several at once.
#[inline(always)]
pub fn exp2(x: f32) -> f32 {
    let x = x.clamp(-100.0, 100.0);
    let t = x + ROUND;
    let f = x - (t - ROUND);
    let p = 1.0 + f * (0.693_147_2 + f * (0.240_226_51 + f * (0.055_504_11 + f * (0.009_618_129 + f * (0.001_333_355_8 + f * 0.000_154_035_3)))));
    p * f32::from_bits(t.to_bits().wrapping_sub(ROUND.to_bits()).wrapping_add(127) << 23)
}
/// Sum of the squares.
fn power(x: &[f32; MAX]) -> f32 {
    let mut sum = [0.0f32; LANES];
    for x in x.chunks_exact(LANES) {
        for (s, x) in sum.iter_mut().zip(x) {
            *s += x * x;
        }
    }
    sum.iter().sum()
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
    exp2(k.log2() * bow(stretch))
}
/// Bent, so that the middle of the knob is fine enough to tune a piano-like stretch.
fn bow(stretch: f32) -> f32 {
    1.0 + 0.3 * stretch * stretch.abs()
}
/// Height of partial `k` before formant, envelopes and fingers.
pub fn height(s: &Sound, k: usize) -> f32 {
    height_at(s, k, (k as f32).log2())
}
/// The same with the logarithm of `k` at hand.
#[inline(always)]
fn height_at(s: &Sound, k: usize, log: f32) -> f32 {
    let n = k as f32;
    let shaped = exp2(s.tilt * log * DB)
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
        exp2((v - 1.0) * 36.0 * DB) * (v * 12.0).min(1.0)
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
    /// These three never change: logarithm of the partial's number, speed and start of its drift.
    log: [f32; MAX],
    rate: [f32; MAX],
    spot: [f32; MAX],
    amp: [f32; MAX],
    ratio: [f32; MAX],
    pan: [f32; MAX],
    side: [[f32; MAX]; 2],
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
    vel: f32,
    time: f32,
    /// Partials up to here were heard in the last chunk.
    last: usize,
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
            vel: 0.0,
            time: 0.0,
            last: 0,
        }
    }
}

/// Pitch, finger and formant response before the envelopes, blur and drift.
/// Held notes commonly reuse this expensive calculation for many chunks.
#[derive(Clone)]
struct Spectrum {
    key: Option<(usize, f32, f32, f32, f32, f32)>,
    hz: [f32; MAX],
    level: [f32; MAX],
    even: f32,
}

/// The partials of one voice that are worth computing, packed.
struct Heard {
    start: [f32; MAX],
    inc: [f32; MAX],
    /// Left and right level at the first sample, and what is added per sample.
    a: [f32; MAX],
    b: [f32; MAX],
    da: [f32; MAX],
    db: [f32; MAX],
}

pub struct Core {
    sr: f32,
    voice: Vec<Voice>,
    spectra: Vec<Spectrum>,
    pub sound: Sound,
    table: Table,
    made: Option<(Sound, usize)>,
    chunk: usize,
    rng: Rng,
    /// Left and right of every sample, still in lanes.
    bus: [[[f32; LANES]; 2]; CHUNK],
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
            spectra: vec![Spectrum { key: None, hz: zero, level: zero, even: 0.0 }; VOICES],
            sound: Sound::default(),
            table: Table {
                log: std::array::from_fn(|i| (i as f32 + 1.0).log2()),
                rate: std::array::from_fn(|i| 0.11 + 0.031 * ((i * 7) % 11) as f32),
                spot: std::array::from_fn(|i| (0.381_97 * i as f32).fract()),
                amp: zero,
                ratio: zero,
                pan: zero,
                side: [zero; 2],
                attack: zero,
                decay: zero,
                release: zero,
                sustain: zero,
                used: 0,
            },
            made: None,
            chunk: CHUNK,
            rng: Rng::new(0x7061_7274),
            bus: [[[0.0; LANES]; 2]; CHUNK],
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
        self.bus = [[[0.0; LANES]; 2]; CHUNK];
        // Fingers and the wheel do not change the table.
        let key = Sound { wheel: 0.0, press: 0.0, slide: 0.0, formant: 0.0, depth: 0.0, ..sound };
        if self.made != Some((key, n)) {
            self.made = Some((key, n));
            self.build(n);
        }
    }
    /// Call after all voices have rendered: adds the lanes up into `out`.
    pub fn finish(&mut self) {
        for (i, lanes) in self.bus.iter().enumerate().take(self.chunk) {
            (self.out[0][i], self.out[1][i]) = (lanes[0].iter().sum(), lanes[1].iter().sum());
        }
    }
    fn build(&mut self, n: usize) {
        // Also called after a reset or sample-rate change, before rendering.
        self.spectra.iter_mut().for_each(|s| s.key = None);
        let (s, t) = (self.sound, &mut self.table);
        let ms = n as f32 * 1000.0 / self.sr;
        let [attack, bloom, decay, sustain, release] = s.env;
        // Share of the way in one chunk for a time to 60 dB; 9.95 is 6.9 as a power of 2.
        let part = |time: f32| 1.0 - exp2(-9.954_6 * ms / time.max(0.3));
        let (bow, late) = (bow(s.stretch), bloom * bloom);
        let mut sum = 0.0;
        t.used = 0;
        for i in 0..MAX {
            t.amp[i] = height_at(&s, i + 1, t.log[i]);
            sum += t.amp[i] * t.amp[i];
            if t.amp[i] > 1e-5 {
                t.used = i + 1;
            }
        }
        // Equal loudness for thin and rich spectra, not equal peaks.
        let norm = sum.max(1e-6).powf(-0.4);
        for i in 0..MAX {
            let log = t.log[i];
            t.amp[i] = if i < t.used { t.amp[i] * norm } else { 0.0 };
            t.ratio[i] = exp2(log * bow);
            // First partial in the middle, the others further and further out on alternating sides.
            let way = if i % 2 == 0 { 0.9 } else { -0.9 };
            t.pan[i] = way * s.width * (log / 3.0).min(1.0);
            t.side[0][i] = (0.5 - 0.5 * t.pan[i]).max(0.0).sqrt();
            t.side[1][i] = (0.5 + 0.5 * t.pan[i]).max(0.0).sqrt();
            // Bloom lets high partials arrive later, Fade lets them leave sooner.
            t.attack[i] = part((attack * 2.2 + 0.6) * (1.0 + 14.0 * late * log) + 900.0 * late * log);
            t.decay[i] = part(decay * exp2(-1.1 * s.fade * log));
            t.release[i] = part(release * exp2(-0.35 * s.fade * log));
            t.sustain[i] = sustain * exp2(-s.fade * (1.0 - sustain) * log);
        }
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
            (s.down, s.vel) = (true, hand.vel);
            s.fall = [1.0; MAX];
        }
    }
    fn release(&mut self, v: usize) {
        self.voice[v].down = false;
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
        // Blur widens each partial into a band: its pitch and level wander several times a second.
        let wide = blur * blur;
        let top = EDGE[1].min(0.46 * sr);
        let near = EDGE[0].min(0.40 * sr);
        let gains = hand.gain[1] * loud;

        // Everything is done for all partials at once, a line at a time, which the compiler turns into
        // instructions that do four or eight. `m` partials were heard or will be.
        let m = t.used.max(s.last).next_multiple_of(LANES).min(MAX);
        let cached = &mut self.spectra[v];
        let key = (m, base, extra, lift, at, depth);
        if cached.key != Some(key) {
            let hz = &mut cached.hz;
            for i in 0..m {
                hz[i] = base * t.ratio[i];
            }
            if extra != 0.0 {
                let warp = extra * extra.abs() * 0.3;
                for i in 0..m {
                    hz[i] *= exp2(warp * t.log[i]);
                }
            }
            // Rebalance after touch and formant gain. Clear the unused tail too:
            // power and the level meter read all MAX values when the count shrinks.
            let mut plain = [0.0f32; MAX];
            let level = &mut cached.level;
            level[m..].fill(0.);
            for i in 0..m {
                plain[i] = if hz[i] < top { t.amp[i] } else { 0.0 };
                level[i] = plain[i] * exp2(lift * t.log[i] + formant_db(hz[i], at, depth) * DB);
            }
            cached.even = (power(level) / power(&plain).max(1e-12)).max(1.0).powf(-0.4);
            cached.key = Some(key);
        }
        let (mut hz, mut level, even) = (cached.hz, cached.level, cached.even);

        // Envelopes.
        for i in 0..m {
            s.rise[i] += (1.0 - s.rise[i]) * t.attack[i] * share;
        }
        if s.down {
            for i in 0..m {
                let goal = t.sustain[i].max(hold);
                let pace = if goal > s.fall[i] { t.decay[i].max(0.015) } else { t.decay[i] };
                // Decay waits for the attack.
                s.fall[i] += (goal - s.fall[i]) * pace * share * s.rise[i] * s.rise[i];
            }
        } else {
            for i in 0..m {
                s.fall[i] *= 1.0 - t.release[i] * share;
            }
        }
        let slope = 1.0 / (top - near);
        for i in 0..m {
            level[i] *= even * s.rise[i] * s.fall[i] * ((top - hz[i]) * slope).clamp(0.0, 1.0);
        }
        if k.drift > 0.0 {
            for i in 0..m {
                level[i] *= 1.0 + 0.85 * k.drift * sine(s.time * t.rate[i] + t.spot[i]);
            }
        }
        let (mut left, mut right) = (t.side[0], t.side[1]);
        if wide > 1e-4 {
            let stir = 1.0 - (-secs * (12.0 + 60.0 * wide)).exp();
            let shake = (1.5 / stir.max(1e-4)).sqrt();
            for w in &mut s.wander[..m] {
                *w += (self.rng.bipolar() * shake - *w) * stir;
            }
            for i in 0..m {
                let w = s.wander[i];
                hz[i] *= 1.0 + 0.022 * wide * w;
                level[i] *= (1.0 + 0.5 * wide * w).clamp(0.2, 2.0);
                let pan = (t.pan[i] + 0.4 * blur * k.width * w).clamp(-1.0, 1.0);
                left[i] = (0.5 - 0.5 * pan).sqrt();
                right[i] = (0.5 + 0.5 * pan).sqrt();
            }
        }
        let peak = level[..m].iter().fold(0.0f32, |a, v| a.max(*v));
        if v == self.watch {
            for i in 0..MAX {
                self.seen[i] = level[i] * gains;
            }
        }

        // Only partials that can be heard go on.
        let (over, per) = (1.0 / n as f32, 1.0 / sr);
        let mut on = Heard { start: [0.0; MAX], inc: [0.0; MAX], a: [0.0; MAX], b: [0.0; MAX], da: [0.0; MAX], db: [0.0; MAX] };
        let mut count = 0;
        s.last = 0;
        for i in 0..m {
            let (was_a, was_b) = (s.left[i], s.right[i]);
            let (now_a, now_b) = (level[i] * gains * left[i], level[i] * gains * right[i]);
            (s.left[i], s.right[i]) = (now_a, now_b);
            let (start, inc) = (s.phase[i], hz[i] * per);
            let end = start + inc * n as f32;
            s.phase[i] = end - ((end + ROUND) - ROUND);
            if was_a.max(was_b).max(now_a).max(now_b) >= 3e-6 {
                s.last = i + 1;
                (on.start[count], on.inc[count]) = (start, inc);
                (on.da[count], on.db[count]) = ((now_a - was_a) * over, (now_b - was_b) * over);
                (on.a[count], on.b[count]) = (was_a + on.da[count], was_b + on.db[count]);
                count += 1;
            }
        }
        // Rotating pointers, set anew from their phases every chunk so that nothing accumulates.
        // Keep the oscillator's eight working vectors in registers on SSE2.
        // The mix still has eight lanes, so its summation order is unchanged.
        const GROUP: usize = if cfg!(target_feature = "avx") { LANES } else { 4 };
        for g in (0..count).step_by(GROUP) {
            let offset = g & (LANES - GROUP);
            let lanes = |x: &[f32; MAX]| -> [f32; GROUP] { std::array::from_fn(|j| x[g + j]) };
            let (start, inc) = (lanes(&on.start), lanes(&on.inc));
            let (mut a, mut b, da, db) = (lanes(&on.a), lanes(&on.b), lanes(&on.da), lanes(&on.db));
            let (mut y, mut x, mut dy, mut dx) = ([0.0f32; GROUP], [0.0f32; GROUP], [0.0f32; GROUP], [0.0f32; GROUP]);
            for j in 0..GROUP {
                (y[j], x[j]) = (sine(start[j] + inc[j]), sine(start[j] + inc[j] + 0.25));
                (dy[j], dx[j]) = (sine(inc[j]), sine(inc[j] + 0.25));
            }
            for [l, r] in &mut self.bus[from..to] {
                for j in 0..GROUP {
                    l[offset + j] += y[j] * a[j];
                    r[offset + j] += y[j] * b[j];
                    let turned = y[j] * dx[j] + x[j] * dy[j];
                    x[j] = x[j] * dx[j] - y[j] * dy[j];
                    y[j] = turned;
                    a[j] += da[j];
                    b[j] += db[j];
                }
            }
        }
        // Silent for good: released, or decayed with nothing holding it.
        let rising = s.rise[0] < 0.5;
        rising || peak > 1e-5
    }
}

#[test]
fn cached_spectrum_matches_rebuilding_on_every_chunk() {
    let (mut live, mut reference) = (Core::new(), Core::new());
    for rate in [44_100., 96_000.] {
        live.prepare(rate);
        reference.prepare(rate);
        let mut hand = Hand::default();
        hand.pitch = 43.;
        hand.vel = 0.88;
        hand.gain = [1., 1.];
        let mut sound = Sound {
            count: 96., tilt: -5., velocity: 0.6, formant: 1200., depth: 9.,
            blur: 0.4, width: 0.9, drift: 0.3, press: 0.7, slide: 0.4,
            env: [1., 0., 400., 0.9, 80.], ..Sound::default()
        };
        for step in 0..80 {
            match step {
                7 => hand.pitch += 3.5,
                13 => hand.press = 0.7,
                17 => hand.slide = 0.5,
                23 => sound.depth = 19.,
                29 => sound.formant = 620.,
                31 => sound.press_to = 4,
                37 => hand.press = 0.3,
                41 => sound.count = 9.,
                47 => sound.stretch = -0.5,
                53 => sound.count = 89.,
                59 => sound.tilt = -9.,
                _ => {}
            }
            let n = if step == 63 { 7 } else { CHUNK };
            reference.spectra[0].key = None;
            for core in [&mut live, &mut reference] {
                core.begin(sound, n);
                if step == 0 {
                    core.start(0, &hand, StartKind::Fresh);
                } else if step == 68 {
                    core.release(0);
                }
                core.render(0, &hand, 0, n);
                core.finish();
            }
            assert_eq!(live.seen, reference.seen, "meter at step {step}");
            assert_eq!(live.out, reference.out, "stereo at step {step}");
        }
        assert!(live.out[0].iter().any(|v| v.abs() > 0.001));
    }
}
