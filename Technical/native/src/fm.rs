//! Four-operator bass and percussion. The clean body bypasses the entire colour
//! path. Feedback, both FM stages, filtering and post-sum drive run oversampled.
use ct_core::{Ctx, Note, P, Processor, Unit};
use std::f32::consts::{PI, TAU};

const TYPES: &[&str] = &["Bass", "Kick", "Snare", "Hat", "Metal", "Zap", "Reserved 7", "Reserved 8"];
const PRESS_OPTIONS: &[&str] = &["Growl", "Longer", "Swell", "Pitch", "Wobble depth", "Roll", "Off", "Reserved 8"];
const SLIDE_OPTIONS: &[&str] = &[
    "Vowel",
    "Ratio",
    "Filter",
    "Wobble rate",
    "Noise",
    "Off",
    "Reserved 7",
    "Reserved 8",
];
const SIDE_OPTIONS: &[&str] = &["Pitch", "Vibrato", "Tone", "Pan", "Wobble depth", "Off", "Reserved 7", "Reserved 8"];
const CURVE_OPTIONS: &[&str] = &["Soft", "Normal", "Firm", "Slow", "Stay", "Reserved 6", "Reserved 7", "Reserved 8"];
const FINGERS_OPTIONS: &[&str] = &[
    "Each",
    "Hand",
    "Strongest",
    "Average",
    "Together",
    "Reserved 6",
    "Reserved 7",
    "Reserved 8",
];

pub fn param(id: &'static str, name: &'static str) -> P {
    let pct = |default| P::pct(id, name, default);
    let semi = |lo, hi| P::lin(id, name, lo, hi, 0.).unit(Unit::Semi);
    let (spec, group, help) = match id {
        "ratio" => (
            P::log(id, name, 0.25, 16., 1.).unit(Unit::Ratio),
            "Sound",
            "Frequency ratio of the first modulator. Integers stay harmonic, fractions bring out bell tones.",
        ),
        "bite" => (
            pct(0.35),
            "Sound",
            "Depth of the two stages of phase modulation. Halfway bends the carrier by twelve radians.",
        ),
        "feedback" => (pct(0.2), "Sound", "Feeds the outer oscillator back into itself for grit."),
        "body" => (
            pct(0.5),
            "Sound",
            "Blends in an undistorted sine that stays centred below the growl.",
        ),
        "fade" => (
            P::ms(id, name, 2., 4000., 350.),
            "Sound",
            "Shorten the bright attack or keep the growl open.",
        ),
        "sweep" => (
            semi(0., 60.),
            "Sound",
            "How far above the target pitch a strike starts. Kick and Zap add their own drop.",
        ),
        "length" => (
            P::ms(id, name, 10., 8000., 8000.),
            "Sound",
            "Time for a note to die away. Fully clockwise holds a bass or uses the drum's natural decay.",
        ),
        "drive" => (
            P::db(id, name, 0., 36., 6.),
            "Sound",
            "Push the combined bright voices into saturation. The sine body stays clean.",
        ),
        "type" => (
            P::choice(id, name, TYPES, 0),
            "Tone",
            "Choose the modulator stack, noise colour and strike envelope.",
        ),
        "filter" => (
            P::hz(id, name, 30., 20000., 20000.),
            "Tone",
            "Cutoff of the four-pole low-pass before the vowel.",
        ),
        "resonance" => (pct(0.), "Tone", "Emphasise the harmonics near the cutoff frequency."),
        "vowel" => (
            pct(0.),
            "Tone",
            "Bring in three vocal resonances, travelling from oo through ah to ee.",
        ),
        "noise" => (pct(0.), "Tone", "Bring out the wires of a snare or the hiss above a note."),
        "wobble_rate" => (
            P::skew(id, name, 0.05, 38., 4., 36.),
            "Tone",
            "0.05 to 30 Hz. Positions 31 to 38 follow tempo from four bars to 1/32. 36 is an eighth note.",
        ),
        "wobble_depth" => (pct(0.), "Tone", "Pulse the bite, cutoff and vowel together from each strike."),
        "level" => (P::db(id, name, -36., 12., -6.), "Tone", "Output level before the safety ceiling."),
        "press_to" => (
            P::choice(id, name, PRESS_OPTIONS, 0),
            "Touch",
            "Choose what changes as you press into a note.",
        ),
        "press" => (
            P::bipolar(id, name, 0.6),
            "Touch",
            "Pressure depth. Negative values reverse the gesture.",
        ),
        "slide_to" => (
            P::choice(id, name, SLIDE_OPTIONS, 0),
            "Touch",
            "Choose what moving up or down the pad controls.",
        ),
        "slide" => (
            P::bipolar(id, name, 0.5),
            "Touch",
            "Slide depth measured from the landing point on the pad.",
        ),
        "side_to" => (
            P::choice(id, name, SIDE_OPTIONS, 0),
            "Touch",
            "Route per-note bend to pitch, vibrato, tone, pan or wobble. The master bend stays on pitch.",
        ),
        "side" => (
            P::bipolar(id, name, 1.),
            "Touch",
            "How far a sideways gesture moves the selected destination.",
        ),
        "curve" => (
            P::choice(id, name, CURVE_OPTIONS, 1),
            "Touch",
            "Choose a pressure response. Slow glides in, Stay lingers as pressure falls.",
        ),
        "fingers" => (
            P::choice(id, name, FINGERS_OPTIONS, 0),
            "Touch",
            "Each finger is independent, Hand helps light fingers, Average and Together move the chord.",
        ),
        "play" => (
            P::choice(id, name, &["One line", "Up to six", "Reserved 3", "Reserved 4"], 0),
            "Play",
            "Play a last-note line or layer up to six hits.",
        ),
        "glide" => (
            P::skew(id, name, 0., 1000., 80., 40.).unit(Unit::Ms),
            "Play",
            "Pitch slide between overlapping bass notes in One line.",
        ),
        "velocity" => (pct(0.6), "Play", "Harder strikes increase both the level and the amount of bite."),
        "attack" => (
            P::skew(id, name, 0., 500., 30., 0.).unit(Unit::Ms),
            "Play",
            "Fade in each strike for a softer front edge.",
        ),
        "sweep_time" => (
            P::ms(id, name, 2., 800., 60.),
            "Play",
            "Time for the pitch sweep to land exactly on the played note.",
        ),
        "click" => (pct(0.), "Play", "Add a short tick to the front of a strike."),
        "tune" => (semi(-24., 24.), "Play", "Transpose the whole instrument in semitones."),
        "width" => (pct(0.), "Play", "Spread the upper harmonics while keeping the bass centred."),
        _ => panic!("unknown FM Bass & Drums parameter {id}"),
    };
    spec.group(group).desc(help)
}

type Patch = [f32; 32];
// The registry binds these plain values in the order in docs/tools.json.
const RATIO: usize = 0;
const BITE: usize = 1;
const FEEDBACK: usize = 2;
const BODY: usize = 3;
const FADE: usize = 4;
const SWEEP: usize = 5;
const LENGTH: usize = 6;
const DRIVE: usize = 7;
const TYPE: usize = 8;
const FILTER: usize = 9;
const RESONANCE: usize = 10;
const VOWEL: usize = 11;
const NOISE: usize = 12;
const WOBBLE_RATE: usize = 13;
const WOBBLE_DEPTH: usize = 14;
const LEVEL: usize = 15;
const PRESS_TO: usize = 16;
const PRESS: usize = 17;
const SLIDE_TO: usize = 18;
const SLIDE: usize = 19;
const SIDE_TO: usize = 20;
const SIDE: usize = 21;
const CURVE: usize = 22;
const FINGERS: usize = 23;
const PLAY: usize = 24;
const GLIDE: usize = 25;
const VELOCITY: usize = 26;
const ATTACK: usize = 27;
const SWEEP_TIME: usize = 28;
const CLICK: usize = 29;
const TUNE: usize = 30;
const WIDTH: usize = 31;
type Stereo = [f32; 2];
const POLY: usize = 6;
const MS: f32 = 0.001;

// Top positions above 30 Hz are tempo divisions. The first three follow the
// host's bar length and the rest are fixed note values.
fn speed(rate: f32, bpm: f32, bar: f32) -> f32 {
    if rate < 30.5 {
        return rate.min(30.);
    }
    let beats = match rate.round() as i32 {
        31 => 4. * bar,
        32 => 2. * bar,
        33 => bar,
        34 => 2.,
        35 => 1.,
        36 => 0.5,
        37 => 0.25,
        _ => 0.125,
    };
    bpm / (60. * beats)
}

// Topology-preserving state variable section. Prewarp only when controls change.
#[derive(Clone, Copy, Default)]
struct Filter {
    band: f32,
    low: f32,
}

#[derive(Clone, Copy, Default)]
struct Coeff {
    g: f32,
    k: f32,
    inv: f32,
}

impl Coeff {
    fn new(hz: f32, q: f32, sr: f32) -> Self {
        let g = (PI * (hz / sr).clamp(0.00001, 0.45)).tan();
        let k = 1. / q;
        Self {
            g,
            k,
            inv: 1. / (1. + g * (g + k)),
        }
    }
}

impl Filter {
    #[inline]
    fn run(&mut self, x: f32, c: Coeff) -> [f32; 3] {
        let band = (self.band + c.g * (x - self.low)) * c.inv;
        let low = self.low + c.g * band;
        self.band = 2. * band - self.band;
        self.low = 2. * low - self.low;
        [low, c.k * band, x - low - c.k * band]
    }
}

#[derive(Clone, Copy, Default)]
struct Motion {
    press: f32,
    slide: f32,
    bend: f32,
}
impl Motion {
    fn add(self, other: Self, gain: f32) -> Self {
        Self {
            press: self.press + gain * other.press,
            slide: self.slide + gain * other.slide,
            bend: self.bend + gain * other.bend,
        }
    }
    fn smooth(&mut self, target: Self, curve: usize, dt: f32) {
        let follow = |old: f32, x: f32, ms: f32| x + (old - x) * (-dt / (ms * MS)).exp2();
        let rise = target.press > self.press;
        let ms = match (curve, rise) {
            (3, true) => 120.,
            (3, false) => 400.,
            (4, false) => 6000.,
            (_, true) => 8.,
            _ => 35.,
        };
        self.press = follow(self.press, target.press, ms);
        self.slide = follow(self.slide, target.slide, 8.);
        self.bend = follow(self.bend, target.bend, 3.);
    }
}

#[derive(Clone, Copy, Default)]
struct Key {
    id: u64,
    key: u8,
    ch: u8,
    velocity: f32,
    held: bool,
    initial: Motion,
    touch: Motion,
}
impl Key {
    fn gesture(self, curve: usize, chord: bool) -> Motion {
        let origin = self.initial.slide;
        let dy = self.touch.slide - origin;
        let room = if dy >= 0. { 1. - origin } else { origin };
        let dead = (room * 0.4).min(if chord { 0.12 } else { 0.08 });
        let press = ((self.touch.press - 0.05) / 0.85).clamp(0., 1.);
        Motion {
            press: match curve {
                0 => press,
                2 => press.powf(2.2),
                _ => press * press.sqrt(),
            },
            slide: dy.signum() * ((dy.abs() - dead) / (room.clamp(0.2, 0.5) - dead)).clamp(0., 1.),
            bend: self.touch.bend - self.initial.bend,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Voice {
    note: Key,
    active: bool,
    kind: usize,
    gate: bool,
    pedal: bool,
    motion: Motion,
    phase: [f32; 4],
    feedback: f32,
    seed: u32,
    age: f32,
    life: f32,
    amp: f32,
    bright: f32,
    burst: f32,
    tick: f32,
    cut: f32,
    pitch: f32,
    start: f32,
    glide: f32,
    wobble: f32,
    roll: f32,
    filter: [Filter; 2],
    throat: [Filter; 3],
    noise: Filter,
    hat: Filter,
    spread: [Filter; 2],
    allpass: f32,
}

struct Shape {
    ratio: f32,
    index: f32,
    sustain: f32,
    feedback: f32,
    body: f32,
    filter: [Coeff; 2],
    vowel: f32,
    formant: [Coeff; 3],
    noise: f32,
    amp: f32,
    pan: f32,
    decay: f32,
    release: f32,
    fade: f32,
    sweep: f32,
    pitch: f32,
    wobble: f32,
}

fn vowel(freq: f32, sr: f32) -> [Coeff; 3] {
    // Centre frequencies for oo, ah and ee.
    let vowels = [[320., 870., 2200.], [730., 1090., 2440.], [270., 2290., 3010.]];
    let i = usize::from(freq >= 0.5);
    let t = 2. * freq - i as f32;
    std::array::from_fn(|j| Coeff::new(vowels[i][j] * (1. - t) + vowels[i + 1][j] * t, 6., sr))
}

fn depth(x: f32) -> f32 {
    12. * x * x * (3. + 2. * x)
}

impl Voice {
    fn hit(note: Key, kind: usize, start: f32) -> Self {
        Self {
            note,
            kind,
            active: true,
            gate: true,
            start,
            pitch: start,
            amp: 1.,
            bright: 1.,
            burst: 1.,
            tick: 1.,
            cut: 1.,
            seed: 0xb5297a4d ^ note.key as u32,
            ..Self::default()
        }
    }
    fn shape(&self, p: &Patch, hz: f32, sr: f32, wheel: f32) -> Shape {
        let drum = self.kind != 0;
        let press = self.motion.press * p[PRESS];
        let slide = self.motion.slide * p[SLIDE];
        let side = self.motion.bend * p[SIDE];
        let down = |i| if p[PRESS_TO] as usize == i { press } else { 0. };
        let up = |i| if p[SLIDE_TO] as usize == i { slide } else { 0. };
        let x = |i| {
            if p[SIDE_TO] as usize == i {
                side.signum() * ((side.abs() - 0.15) / 1.85).clamp(0., 1.)
            } else {
                0.
            }
        };
        let growl = down(0);
        let speed = hz * (up(3) * 3.).exp2();
        let depth_mod = (p[WOBBLE_DEPTH] + wheel + down(4) + x(4)).clamp(0., 1.);
        let wobble = depth_mod * 0.5 * (1. - (TAU * self.wobble).cos());
        let colour = (p[VOWEL] + up(0) + wobble * 0.7).clamp(0., 1.);
        let freq = p[FILTER] * (up(2) * 6. + x(2) * 3. - 4. * wobble).exp2();
        let resonance = p[RESONANCE] * p[RESONANCE];
        let strike = (1. - p[VELOCITY] * (1. - self.note.velocity)).clamp(0.01, 1.);
        let bite = (p[BITE] + growl * 0.68 + x(2) * 0.3).clamp(0., 1.);
        let sustain = if drum { 0. } else { 0.25 + 0.4 * growl.max(0.) };
        let kind = self.kind;
        let length = if p[LENGTH] >= 7999. {
            [f32::INFINITY, 520., 360., 115., 1800., 245.][kind]
        } else {
            p[LENGTH]
        };
        let sweep = match kind {
            1 => 24.,
            5 => 48.,
            _ => 0.,
        };
        let velocity_gain = strike.sqrt() * (1. + 0.35 * down(2)).max(0.);
        let swell = if p[PRESS_TO] == 2. {
            (1. - p[PRESS].max(0.) + down(2)).clamp(0., 1.)
        } else {
            1.
        };
        let vibrato = (TAU * 5.5 * self.life).sin() * x(1) * 0.65;
        Shape {
            ratio: (p[RATIO] * (up(1) * 3.).exp2()).clamp(0.25, 16.),
            index: depth(bite) * strike * (1. - 0.85 * wobble),
            sustain,
            feedback: 1.8 * (p[FEEDBACK] + growl * 0.6).clamp(0., 1.),
            body: match kind {
                1 => 1. - (1. - p[BODY]).powf(2.322),
                2 => p[BODY] * p[BODY],
                3 | 4 => 0.,
                _ => p[BODY],
            },
            filter: [Coeff::new(freq, 0.5412, sr), Coeff::new(freq, 1.3066 + 14. * resonance, sr)],
            vowel: colour,
            formant: vowel(colour, sr),
            noise: (p[NOISE] + up(4) + [0., 0.05, 0.65, 0.6, 0., 0.][kind]).clamp(0., 1.),
            amp: velocity_gain * swell,
            pan: x(3),
            decay: (-9.21 / (sr * MS * length * (down(1) * 3.).exp2())).exp(),
            release: (-9.21 / (sr * 0.095)).exp(),
            fade: (-4.605 / (sr * MS * p[FADE])).exp(),
            sweep: sweep + (60. - sweep) * p[SWEEP] / 60.,
            pitch: p[TUNE] + self.note.initial.bend + if p[SIDE_TO] == 0. { side } else { vibrato } + down(3) * 12.,
            wobble: speed / sr,
        }
    }

    /// One oversampled step. A voice has no allocations, locks or access to host state.
    #[inline]
    fn tick(&mut self, p: &Patch, s: &Shape, r: &Rate, master: f32) -> (Stereo, f32) {
        self.age += r.dt;
        self.life += r.dt;
        if self.kind == 0 && !self.gate && !self.pedal {
            self.amp *= s.release;
        } else {
            self.amp *= s.decay;
        }
        self.bright *= s.fade;
        self.burst *= r.burst;
        self.tick *= r.click;
        if self.cut < 1. {
            self.cut = (self.cut - r.dt / 0.003).max(0.)
        }
        let rolling = p[PRESS_TO] == 5. && self.gate && self.motion.press > 0.35 && p[PRESS].abs() > 0.;
        if self.cut == 0. || (self.amp < 0.00008 && !rolling) {
            self.active = false;
            return ([0.; 2], 0.);
        }
        if rolling && self.amp < 0.00008 {
            self.amp = 0.;
        }
        self.wobble = (self.wobble + s.wobble).fract();
        if rolling && self.life > 0.12 {
            self.roll += r.dt * (4. + 18. * self.motion.press * p[PRESS]).max(1.);
            if self.roll >= 1. {
                self.roll -= 1.;
                self.age = 0.;
                self.bright = 1.;
                self.amp = 1.;
                self.burst = 1.;
                self.tick = 1.;
            }
        }

        let glide_time = p[GLIDE] * MS;
        self.glide = if glide_time > 0. {
            (self.glide + r.dt / glide_time).min(1.)
        } else {
            1.
        };
        self.pitch = self.start + (self.note.key as f32 - self.start) * self.glide;
        let fall = (1. - self.age / (MS * p[SWEEP_TIME])).max(0.);
        let pitch = self.pitch + s.pitch + master + s.sweep * fall * fall * fall;
        let hz = (440. * ((pitch - 69.) / 12.).exp2()).min(r.sr * 0.108);
        let m1 = hz * s.ratio;
        let m2 = m1 * [1., 1., std::f32::consts::SQRT_2, 3.5, std::f32::consts::SQRT_2, 2.][self.kind];
        // Taper the index with the estimated occupied band. Mute an outer
        // oscillator above its usable band instead of folding it down.
        let budget = (r.sr * 0.44 - hz).max(0.);
        // The nested modulator adds a term proportional to the square of
        // the index, so a bound based on just the first modulator is too loose.
        let limit = 2. * budget / (m1 + (m1 * m1 + 2.4 * m2 * budget).sqrt());
        let index = s.index * (s.sustain + (1. - s.sustain) * self.bright);
        let depth = index.min(limit) * (2. - 2. * m1 / budget).clamp(0., 1.);
        let outer = (depth * 0.6).min((budget - m1).max(0.) / m2);
        let fb = (self.phase[2] + s.feedback * self.feedback).sin();
        self.feedback = 0.5 * (self.feedback + fb);
        let modulator = (self.phase[1] + outer * fb).sin();
        let carrier = (self.phase[0] + depth * modulator).sin();
        let clean = self.phase[3].sin();
        for (phase, freq) in self.phase.iter_mut().zip([hz, m1, m2, hz]) {
            *phase += freq.min(r.sr * 0.48) * r.step;
            if *phase >= TAU {
                *phase -= TAU
            }
        }
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = self.seed as i32 as f32 / 2147483648.;
        let bands = self.noise.run(white, r.noise);
        let noise = match self.kind {
            1 => bands[0] * self.tick,
            2 => bands[2] * self.burst,
            3 => bands[2],
            _ => white,
        };
        let input = carrier * (1. - s.noise * 0.65) + noise * s.noise * 1.65 + p[CLICK] * white * self.tick;
        let input = if self.kind == 3 { self.hat.run(input, r.hat)[2] } else { input };
        let low = self.filter[0].run(input, s.filter[0])[0];
        let mut tone = self.filter[1].run(low, s.filter[1])[0];
        if s.vowel > 0. {
            let mut mouth = 0.;
            for (f, c) in self.throat.iter_mut().zip(s.formant) {
                mouth += f.run(tone, c)[1];
            }
            tone += (mouth * 2.6 - tone) * (s.vowel * 12.).min(0.92);
        }
        let attack = (self.age / (p[ATTACK] * MS + 0.00045)).min(1.);
        let amp = self.amp * self.cut * attack;
        let centre = tone * amp * s.amp * (1. - s.body) / (1. + 0.9 * p[RESONANCE] * p[RESONANCE]);
        // A short allpass generates a second phase for upper harmonics.
        // The difference is high-passed twice, so width never widens Body.
        let shifted = self.allpass - 0.86 * centre;
        self.allpass = centre + 0.86 * shifted;
        let side = (shifted - centre) * 0.35 * p[WIDTH] + centre * s.pan * 0.8;
        let side = self.spread[0].run(side, r.width)[2];
        let side = self.spread[1].run(side, r.width)[2];
        let body = clean * amp * s.amp * s.body;
        ([centre - side, centre + side], body)
    }
}

struct Rate {
    sr: f32,
    dt: f32,
    step: f32,
    factor: usize,
    click: f32,
    burst: f32,
    noise: Coeff,
    hat: Coeff,
    width: Coeff,
    aa: [Coeff; 6],
}
impl Rate {
    fn new(host: f32) -> Self {
        let factor = if host > 60000. { 2 } else { 4 };
        let sr = host * factor as f32;
        Self {
            sr,
            dt: sr.recip(),
            step: TAU / sr,
            factor,
            click: (-1. / (0.0018 * sr)).exp(),
            burst: (-1. / (0.135 * sr)).exp(),
            noise: Coeff::new(1450., 0.707, sr),
            hat: Coeff::new(4000., 0.707, sr),
            width: Coeff::new(150., 0.707, sr),
            // 12th-order Chebyshev type I at 0.38 of the host rate.
            // Pair the poles in increasing Q order to leave headroom.
            aa: std::array::from_fn(|i| {
                let epsilon = (10_f32.powf(0.005) - 1.).sqrt();
                let alpha = epsilon.recip().asinh() / 12.;
                let theta = (11 - 2 * i) as f32 * PI / 24.;
                let re = alpha.sinh() * theta.sin();
                let im = alpha.cosh() * theta.cos();
                let rad = re.hypot(im);
                let prewarped = (PI * 0.38 * host / sr).tan() * rad;
                Coeff::new(sr * prewarped.atan() / PI, rad / (2. * re), sr)
            }),
        }
    }
}

struct Instrument {
    rate: Rate,
    voices: [Voice; POLY],
    tails: [Voice; POLY],
    keys: [Key; 128],
    channels: [Motion; 16],
    next: u64,
    wheel: f32,
    pedal: bool,
    poly: bool,
    lowpass: [[Filter; 6]; 2],
}

impl Instrument {
    fn at(sr: f32) -> Self {
        Self {
            rate: Rate::new(sr),
            voices: [Voice::default(); POLY],
            tails: [Voice::default(); POLY],
            keys: [Key::default(); 128],
            channels: [Motion {
                slide: 0.5,
                ..Motion::default()
            }; 16],
            next: 0,
            wheel: 0.,
            pedal: false,
            poly: false,
            lowpass: [[Filter::default(); 6]; 2],
        }
    }

    fn retire(&mut self, i: usize) {
        let v = &mut self.voices[i];
        if v.active {
            self.tails[i] = *v;
            self.tails[i].cut = 0.999999;
            self.tails[i].gate = false;
            self.tails[i].pedal = false;
            v.active = false;
        }
    }

    fn strike(&mut self, key: Key, kind: usize) {
        let slot = if self.poly {
            self.voices.iter().position(|v| !v.active).unwrap_or_else(|| {
                // Released voices go first, quietest then oldest.
                let mut best = 0;
                let score = |v: &Voice| ((v.gate as u32), v.amp, v.note.id);
                for i in 1..POLY {
                    if score(&self.voices[i]) < score(&self.voices[best]) {
                        best = i
                    }
                }
                best
            })
        } else {
            0
        };
        let old = &self.voices[slot];
        let start = if !self.poly && kind == 0 && old.active && old.gate {
            old.pitch
        } else {
            key.key as f32
        };
        self.retire(slot);
        self.voices[slot] = Voice::hit(key, kind, start);
    }

    fn release(&mut self, id: u64, kind: usize) {
        if !self.poly
            && kind == 0
            && self.voices[0].note.id == id
            && let Some(key) = self.keys.iter().filter(|k| k.held).max_by_key(|k| k.id).copied()
        {
            self.strike(key, kind);
            return;
        }
        for v in &mut self.voices {
            if v.gate && v.note.id == id {
                v.gate = false;
                v.pedal = self.pedal;
            }
        }
    }

    fn event(&mut self, event: Note, kind: usize) {
        match event {
            Note::On { key, ch, vel } if vel > 0. => {
                let ch = ch & 15;
                let mut initial = self.channels[ch as usize];
                // Channel zero is the master. Keep strip pitch out of the
                // per-note side gesture, also when a keyboard uses this channel.
                if ch == 0 {
                    initial.bend = 0.
                }
                let slot = self.keys.iter().position(|k| !k.held).unwrap_or_else(|| {
                    let mut oldest = 0;
                    for i in 1..self.keys.len() {
                        if self.keys[i].id < self.keys[oldest].id {
                            oldest = i
                        }
                    }
                    self.keys[oldest].held = false;
                    self.release(self.keys[oldest].id, kind);
                    oldest
                });
                self.next = self.next.wrapping_add(1);
                let note = Key {
                    id: self.next,
                    key,
                    ch,
                    velocity: vel.clamp(0., 1.),
                    held: true,
                    initial,
                    touch: initial,
                };
                self.keys[slot] = note;
                self.strike(note, kind);
            }
            Note::Off { key, ch, .. } | Note::On { key, ch, .. } => {
                if let Some(k) = self
                    .keys
                    .iter_mut()
                    .filter(|k| k.held && k.ch == ch & 15 && k.key == key)
                    .min_by_key(|k| k.id)
                {
                    k.held = false;
                    let id = k.id;
                    self.release(id, kind);
                }
            }
            Note::Cc { cc: 64, v, .. } => {
                self.pedal = v >= 0.5;
                if !self.pedal {
                    for voice in &mut self.voices {
                        voice.pedal = false
                    }
                }
            }
            Note::Cc { cc: 1, v, .. } => self.wheel = v.clamp(0., 1.),
            Note::Cc { cc: 74, v, ch } => self.event(Note::Timbre { v, ch, key: None }, kind),
            Note::Cc { .. } => {}
            Note::Bend { key, ch, .. } | Note::Pressure { key, ch, .. } | Note::Timbre { key, ch, .. } => {
                let ch = ch & 15;
                let apply = |m: &mut Motion| match event {
                    Note::Bend { semis, .. } => m.bend = semis.clamp(-96., 96.),
                    Note::Pressure { v, .. } => m.press = v.clamp(0., 1.),
                    Note::Timbre { v, .. } => m.slide = v.clamp(0., 1.),
                    _ => {}
                };
                if key.is_none() {
                    apply(&mut self.channels[ch as usize]);
                    if ch == 0 && matches!(event, Note::Bend { .. }) {
                        return;
                    }
                }
                let all = ch == 0 && key.is_none();
                let mut newest = None;
                for k in &mut self.keys {
                    if !k.held {
                        continue;
                    }
                    if all {
                        apply(&mut k.touch)
                    } else if (ch == 0 || k.ch == ch)
                        && key.is_none_or(|v| k.key == v)
                        && newest.as_ref().is_none_or(|old: &&mut Key| old.id < k.id)
                    {
                        newest = Some(k)
                    }
                }
                if let Some(k) = newest {
                    apply(&mut k.touch)
                }
            }
            Note::AllOff | Note::SoundOff => {
                for k in &mut self.keys {
                    k.held = false
                }
                for i in 0..POLY {
                    self.retire(i)
                }
                self.pedal = false;
                self.channels = [Motion {
                    slide: 0.5,
                    ..Motion::default()
                }; 16];
                self.wheel = 0.;
            }
        }
    }

    fn expression(&mut self, p: &Patch, dt: f32) {
        let curve = p[CURVE] as usize;
        let chord = self.keys.iter().filter(|k| k.held).take(3).count() >= 3;
        let mut sum = Motion::default();
        let mut strongest = Motion::default();
        let mut count = 0;
        for key in self.keys.iter().filter(|k| k.held) {
            let motion = key.gesture(curve, chord);
            if count == 0 || motion.press > strongest.press {
                strongest = motion
            }
            sum = sum.add(motion, 1.);
            count += 1;
            for v in &mut self.voices {
                if v.gate && v.note.id == key.id {
                    v.note.touch = key.touch
                }
            }
        }
        if count == 0 {
            return;
        }
        let average = Motion::default().add(sum, 1. / count as f32);
        for v in &mut self.voices {
            if !v.gate || !v.active {
                continue;
            }
            let own = v.note.gesture(curve, chord);
            let mut gesture = match p[FINGERS] as usize {
                1 => Motion {
                    press: own.press.max(strongest.press * 0.6),
                    ..own
                },
                2 => {
                    if count > 1 {
                        Motion::default()
                    } else {
                        own
                    }
                }
                3 => average,
                4 => strongest,
                _ => own,
            };
            if !self.poly {
                gesture.press = strongest.press
            }
            v.motion.smooth(gesture, curve, dt);
        }
    }

    fn render(&mut self, p: &Patch, bpm: f32, bar: f32, events: &[Note], left: &mut [f32], right: &mut [f32]) {
        let kind = if p[TYPE] < 6. { p[TYPE] as usize } else { 0 };
        if self.poly && p[PLAY] != 1. {
            for i in 1..POLY {
                self.retire(i)
            }
        }
        self.poly = p[PLAY] == 1.;
        for &note in events {
            self.event(note, kind)
        }
        if !self.voices.iter().chain(&self.tails).any(|v| v.active) {
            self.lowpass = [[Filter::default(); 6]; 2];
            left.fill(0.);
            right.fill(0.);
            return;
        }
        self.expression(p, self.rate.dt * (left.len() * self.rate.factor) as f32);
        let r = &self.rate;
        let hz = speed(p[WOBBLE_RATE], bpm, bar);
        let mut shapes: [Option<Shape>; POLY * 2] = std::array::from_fn(|_| None);
        for (v, shape) in self.voices.iter().chain(&self.tails).zip(&mut shapes) {
            if v.active {
                *shape = Some(v.shape(p, hz, r.sr, self.wheel))
            }
        }
        let drive = 10_f32.powf(p[DRIVE] / 20.);
        // Unity at zero drive. Keep the saturated level of a nominal
        // single modulated oscillator steady against the clean sine.
        let compensation = 0.39_f32.tanh() / (0.39 * drive).tanh();
        let gain = 10_f32.powf(p[LEVEL] / 20.);
        let master = self.channels[0].bend;
        for (l, r_out) in left.iter_mut().zip(right) {
            let mut out = [0.; 2];
            for _ in 0..r.factor {
                let mut sum = [0.; 2];
                let mut body = 0.;
                for (v, s) in self.voices.iter_mut().chain(&mut self.tails).zip(&shapes) {
                    if v.active
                        && let Some(s) = s
                    {
                        let (pair, clean) = v.tick(p, s, r, master);
                        sum[0] += pair[0];
                        sum[1] += pair[1];
                        body += clean;
                    }
                }
                for c in 0..2 {
                    let mut y = (body + (sum[c] * drive).tanh() * compensation) * gain;
                    for (filter, coeff) in self.lowpass[c].iter_mut().zip(r.aa) {
                        y = filter.run(y, coeff)[0];
                    }
                    out[c] = guard(y);
                }
            }
            *l = out[0];
            *r_out = out[1];
        }
    }
}

// Unity below the knee and a continuous slope into a -1 dBFS ceiling.
fn guard(x: f32) -> f32 {
    if x.abs() < 0.72 {
        x
    } else {
        x.signum() * (0.72 + 0.17 * ((x.abs() - 0.72) / 0.17).tanh())
    }
}

impl Processor for Instrument {
    fn prepare(&mut self, sample_rate: f32) {
        *self = Self::at(sample_rate)
    }
    fn reset(&mut self) {
        *self = Self::at(self.rate.sr / self.rate.factor as f32)
    }
    fn tail(&self) -> f32 {
        8.
    }
    fn process(&mut self, ctx: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let p = std::array::from_fn(|i| ctx.get(i));
        self.render(
            &p,
            (ctx.transport.bpm as f32).clamp(1., 1000.),
            (ctx.transport.beats_per_bar as f32).clamp(1., 64.),
            ctx.notes,
            l,
            r,
        )
    }
}

pub fn new() -> Box<dyn Processor> {
    Box::new(Instrument::at(48000.))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ct_core::serde_json::{self, Value};

    fn defaults() -> Patch {
        let doc: Value = serde_json::from_str(include_str!("../../docs/tools.json")).unwrap();
        let slots = doc["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["tool"] == "fm-bass-drums")
            .unwrap()["slots"]
            .as_array()
            .unwrap();
        let order = "ratio bite feedback body fade sweep length drive type filter resonance vowel noise wobble_rate wobble_depth level press_to press slide_to slide side_to side curve fingers play glide velocity attack sweep_time click tune width";
        assert_eq!(slots.len(), 32);
        std::array::from_fn(|i| {
            let id = order.split_whitespace().nth(i).unwrap();
            assert_eq!(slots[i]["id"], id);
            let spec = param(id, id);
            assert_eq!(spec.steps().is_some(), slots[i]["kind"] == "list");
            assert!(spec.min() <= spec.default && spec.default <= spec.max());
            spec.default
        })
    }
    fn on(key: u8, ch: u8) -> Note {
        Note::On { key, ch, vel: 1. }
    }
    fn off(key: u8, ch: u8) -> Note {
        Note::Off { key, ch, vel: 0. }
    }
    fn run(s: &mut Instrument, p: &Patch, notes: &[Note], n: usize) -> Vec<[f32; 2]> {
        let mut result = Vec::with_capacity(n);
        let mut left = [0.; 32];
        let mut right = [0.; 32];
        for i in (0..n).step_by(32) {
            let block = (n - i).min(32);
            let events = if i == 0 { notes } else { &[] };
            s.render(p, 120., 4., events, &mut left[..block], &mut right[..block]);
            for j in 0..block {
                let pair = [left[j], right[j]];
                assert!(pair.iter().all(|v| v.abs() <= 0.891));
                result.push(pair);
            }
        }
        result
    }
    fn rms(samples: &[[f32; 2]]) -> f32 {
        (samples.iter().map(|x| x[0] * x[0]).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn decimator_keeps_the_audio_band_and_rejects_the_first_fold() {
        for host in [44100., 48000., 96000.] {
            let rate = Rate::new(host);
            for (hz, pass) in [(16000., true), (host - 16000., false)] {
                let mut filters = [Filter::default(); 6];
                let (mut x, mut y) = (0_f32, 0_f32);
                for i in 0..4096 {
                    let mut sample = if i == 0 { 1. } else { 0. };
                    for (f, c) in filters.iter_mut().zip(rate.aa) {
                        sample = f.run(sample, c)[0]
                    }
                    let angle = TAU * hz * (i as f32) / rate.sr;
                    x += sample * angle.cos();
                    y += sample * angle.sin();
                }
                let gain = 20. * x.hypot(y).log10();
                assert!(if pass { gain.abs() < 0.1 } else { gain < -70. }, "{host} Hz, {hz} Hz, {gain} dB");
            }
        }
    }

    #[test]
    fn pressure_roll_restarts_short_hats_only_while_held() {
        let mut p = defaults();
        p[TYPE] = 3.;
        p[PRESS_TO] = 5.;
        p[LENGTH] = 80.;
        let mut s = Instrument::at(48000.);
        let x = run(&mut s, &p, &[on(57, 1), Note::Pressure { v: 1., ch: 1, key: None }], 16000);
        assert!(rms(&x[5000..5650]) < 1e-6);
        assert!(rms(&x[9200..]) > 0.001);
        let x = run(&mut s, &p, &[off(57, 1)], 9600);
        assert_eq!(rms(&x[5000..]), 0.);
    }

    #[test]
    fn all_slots_reach_the_signal_with_their_sources_active() {
        let base = defaults();
        let mut p = base;
        p[WOBBLE_DEPTH] = 0.45;
        let change = [
            1.5, 0.15, 0.75, 0.8, 660., 5., 180., 14., 1., 350., 0.8, 0.7, 0.4, 14., 0.8, -13., 3., -0.55, 1., -0.45, 1., -0.5, 0., 4., 1.,
            250., 0.1, 35., 400., 1., 3., 1.,
        ];
        let audition = |preset: &Patch| {
            let mut s = Instrument::at(48000.);
            run(&mut s, preset, &[on(35, 1), Note::Pressure { v: 0.8, ch: 1, key: None }], 150);
            run(
                &mut s,
                preset,
                &[
                    Note::On { key: 47, vel: 0.65, ch: 2 },
                    Note::Pressure { v: 0.35, ch: 2, key: None },
                    Note::Timbre { v: 0.9, ch: 2, key: None },
                    Note::Bend {
                        semis: 1.,
                        ch: 2,
                        key: None,
                    },
                ],
                4250,
            )
        };
        for (i, v) in change.into_iter().enumerate() {
            let mut first = p;
            if i == 28 {
                first[5] = 14.
            }
            if i == 23 {
                first[24] = 1.
            }
            let a = audition(&first);
            first[i] = v;
            let b = audition(&first);
            assert!(a.iter().zip(b).any(|(x, y)| (x[0] - y[0]).abs() > 0.0001), "inactive slot {i}");
        }
    }

    #[test]
    fn drive_stays_within_two_db_on_the_low_e_probe() {
        let mut p = defaults();
        let mut s = Instrument::at(48000.);
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for db in [0., 6., 12., 18., 24., 30., 36.] {
            p[DRIVE] = db;
            s.reset();
            let x = run(&mut s, &p, &[on(28, 1)], 16000);
            let level = 20. * rms(&x).log10();
            lo = lo.min(level);
            hi = hi.max(level);
        }
        assert!(hi - lo < 2., "RMS range {lo} to {hi} dB");
    }

    #[test]
    fn pressure_opens_the_upper_band_on_a_held_bass() {
        let p = defaults();
        let measure = |pressure: f32| {
            let mut s = Instrument::at(48000.);
            let y = run(
                &mut s,
                &p,
                &[
                    on(28, 1),
                    Note::Pressure {
                        ch: 1,
                        key: None,
                        v: pressure,
                    },
                ],
                24000,
            );
            let mut hp = Filter::default();
            let c = Coeff::new(1000., 0.707, 48000.);
            let treble = y.iter().map(|x| [hp.run(x[0], c)[2]; 2]).collect::<Vec<_>>();
            (rms(&y[12000..]), rms(&treble[12000..]))
        };
        let (rest, dark) = measure(0.);
        let (lean, bright) = measure(1.);
        assert!((20. * (lean / rest).log10()).abs() < 4.);
        assert!(20. * (bright / dark).log10() > 6.);
    }

    #[test]
    fn six_distinct_strikes_reset_and_ceiling() {
        let mut p = defaults();
        for sr in [44100., 48000., 96000.] {
            let mut s = Instrument::at(sr);
            let mut previous = vec![];
            for kind in 0..6 {
                p[TYPE] = kind as f32;
                s.reset();
                let sample = run(&mut s, &p, &[on(40, 1)], 4096);
                assert!(rms(&sample) > 0.001);
                assert!(!previous.contains(&sample));
                s.reset();
                assert_eq!(sample, run(&mut s, &p, &[on(40, 1)], 4096));
                previous.push(sample);
                let mut stress = p;
                for i in [1, 2, 10, 11, 12, 14, 29, 31] {
                    stress[i] = 1.
                }
                stress[0] = 16.;
                stress[7] = 36.;
                stress[15] = 12.;
                stress[24] = 1.;
                run(
                    &mut s,
                    &stress,
                    &[on(19, 1), on(25, 2), on(39, 3), on(45, 4), on(72, 5), on(113, 6)],
                    2048,
                );
                let out = run(&mut s, &stress, &[Note::AllOff], 1600);
                assert_eq!(rms(&out[1000..]), 0.);
            }
        }
    }

    #[test]
    fn clean_body_stays_mono_and_bypasses_colour() {
        let mut p = defaults();
        p[BODY] = 1.;
        let mut s = Instrument::at(48000.);
        let base = run(&mut s, &p, &[on(28, 1)], 4096);
        s.reset();
        p[DRIVE] = 36.;
        p[FILTER] = 30.;
        p[RESONANCE] = 1.;
        p[VOWEL] = 1.;
        p[WIDTH] = 1.;
        let wet = run(&mut s, &p, &[on(28, 1)], 4096);
        assert_eq!(rms(&base), rms(&wet));
        assert!(wet.iter().all(|pair| pair[0] == pair[1]));
    }

    #[test]
    fn fingers_are_channel_specific_and_freeze_under_pedal() {
        let mut p = defaults();
        p[PLAY] = 1.;
        let mut s = Instrument::at(48000.);
        run(
            &mut s,
            &p,
            &[
                on(44, 1),
                on(44, 2),
                Note::Pressure { v: 1., ch: 1, key: None },
                Note::Timbre { v: 1., ch: 2, key: None },
                Note::Bend {
                    semis: 2.,
                    ch: 1,
                    key: Some(44),
                },
            ],
            4096,
        );
        let a = s.voices[0].motion;
        let b = s.voices[1].motion;
        assert!(a.press > 0.95 && a.slide == 0. && a.bend > 1.95);
        assert!(b.press == 0. && b.slide > 0.95 && b.bend == 0.);
        run(
            &mut s,
            &p,
            &[
                Note::Cc { cc: 64, ch: 0, v: 1. },
                off(44, 1),
                Note::Pressure { v: 0., ch: 1, key: None },
            ],
            8192,
        );
        assert!(s.voices[0].pedal && s.voices[0].motion.press == a.press);
        run(&mut s, &p, &[Note::Cc { cc: 64, ch: 0, v: 0. }], 8192);
        assert!(!s.voices[0].active && s.voices[1].active);
    }

    #[test]
    fn newest_mono_key_returns_and_sync_starts_on_the_strike() {
        let p = defaults();
        let mut s = Instrument::at(48000.);
        run(&mut s, &p, &[on(36, 1)], 3000);
        assert!((s.voices[0].wobble - 0.25).abs() < 0.001);
        run(&mut s, &p, &[on(48, 2)], 960);
        assert!((s.voices[0].pitch - 42.).abs() < 0.02);
        run(&mut s, &p, &[off(48, 2)], 2024);
        assert_eq!(s.voices[0].pitch, 36.);
        let y = run(&mut s, &p, &[off(36, 1)], 8192);
        assert_eq!(rms(&y[6000..]), 0.);
    }
}
