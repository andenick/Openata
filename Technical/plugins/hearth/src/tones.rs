//! Twelve top-octave generators whose clocks are divided down to every key, and the keys
//! themselves: a gate, a brightness and a finger each.

use ct_core::{Finger, Touch};
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::util::{Rng, sin_turns};
use std::sync::LazyLock;

const SIZE: usize = 2048;
const BANDS: usize = 27;
const LOWEST: f32 = 16.0;
/// Band-limited saws, three per octave, each with the harmonics that stay below 20 kHz.
static SAWS: LazyLock<Vec<[f32; SIZE + 1]>> = LazyLock::new(|| {
    let sine: Vec<f32> = (0..SIZE).map(|i| (std::f64::consts::TAU * i as f64 / SIZE as f64).sin() as f32).collect();
    (0..BANDS)
        .map(|b| {
            let top = LOWEST * ((b + 1) as f32 / 3.0).exp2();
            let count = ((20_000.0 / top) as usize).clamp(1, SIZE / 4);
            let mut t = [0.0; SIZE + 1];
            for h in 1..=count {
                let g = std::f32::consts::FRAC_2_PI / h as f32;
                for (i, y) in t.iter_mut().enumerate() {
                    *y += g * sine[(h * i) % SIZE];
                }
            }
            t
        })
        .collect()
});
/// Builds the tables now rather than on the audio thread.
pub fn warm_up() {
    LazyLock::force(&SAWS);
}
#[inline]
fn band(hz: f32) -> &'static [f32; SIZE + 1] {
    let k = (hz.max(LOWEST) / LOWEST).log2() * 3.0;
    &SAWS[(k as usize).min(BANDS - 1)]
}
/// A saw at a phase of 32 bits per turn.
#[inline]
fn saw(t: &[f32; SIZE + 1], phase: u32) -> f32 {
    let i = (phase >> 21) as usize;
    let f = (phase & 0x1f_ffff) as f32 * (1.0 / 2_097_152.0);
    t[i] + f * (t[i + 1] - t[i])
}

/// The generators run eleven octaves above key 0 and are divided from there, so octaves are
/// always exactly in phase, as in the hardware.
pub struct Generators {
    count: [u64; 12],
    step: [u64; 12],
    /// Fixed error and slow wander of each generator, -1..=1.
    error: [f32; 12],
    wander: [f32; 12],
    speed: [f32; 12],
    pub cents: [f32; 12],
}
const TOP: u32 = 11;
impl Generators {
    pub fn new() -> Self {
        let mut rng = Rng::new(0x4ea7);
        let mut error: [f32; 12] = std::array::from_fn(|_| rng.gaussian().clamp(-1.8, 1.8));
        let mean = error.iter().sum::<f32>() / 12.0;
        error.iter_mut().for_each(|e| *e -= mean);
        Self {
            count: std::array::from_fn(|k| (k as u64 * 0x9e37_79b9) << 20),
            step: [0; 12],
            error,
            wander: std::array::from_fn(|k| k as f32 * 0.37),
            speed: std::array::from_fn(|k| 0.03 + 0.011 * ((k * 5) % 12) as f32),
            cents: [0.0; 12],
        }
    }
    /// `age` 0..=1 sets how far the twelve are out of tune with each other.
    pub fn set(&mut self, age: f32, n: usize, sr: f32) {
        for k in 0..12 {
            self.wander[k] = (self.wander[k] + self.speed[k] * n as f32 / sr).fract();
            self.cents[k] = age * (4.2 * self.error[k] + 2.0 * sin_turns(self.wander[k]));
            let hz = 440.0 * ((k as f64 - 69.0 + self.cents[k] as f64 / 100.0) / 12.0 + TOP as f64).exp2();
            self.step[k] = (hz / sr as f64 * 4_294_967_296.0) as u64;
        }
    }
    #[inline]
    pub fn tick(&mut self) {
        for (c, s) in self.count.iter_mut().zip(&self.step) {
            *c = c.wrapping_add(*s);
        }
    }
    /// Phase of the octave below `key`, from which all registers follow by doubling.
    #[inline]
    fn half(&self, key: usize) -> u32 {
        (self.count[key % 12] >> (TOP + 1 - (key / 12) as u32)) as u32
    }
}

/// What the knobs say for all keys, once per chunk.
#[derive(Clone, Copy, Default)]
pub struct Bow {
    /// Levels of 16', 8', 4' and brass.
    pub mix: [f32; 4],
    pub attack: f32,
    pub release: f32,
    pub dynamics: f32,
    /// Octaves that Tone moves the brass filter.
    pub tone: f32,
    /// The same for the lowpasses of the strings, as a ratio.
    pub open: f32,
    /// Pressure and slide, each to one place: brightness, octave, swell, vibrato, tremolo.
    pub press: [f32; 5],
    pub slide: [f32; 5],
    pub wheel: f32,
}

/// The registers at their defaults, which set the scale: what [`Bow::mix`] is then.
const PLAIN: [f32; 4] = [0.2, 0.8, 0.253, 0.0];
/// Lowpass corners of the registers at the middle of Tone, and how loud each is against the others after its body.
pub const CORNERS: [f32; 3] = [2400.0, 6200.0, 9500.0];
const WEIGHT: [f32; 4] = [0.62, 0.6, 0.55, 1.05];

/// Share of a saw's power above harmonic `h`, where all of it is 1.645 (the sum of 1 / n^2).
#[inline]
fn above(h: f32) -> f32 {
    1.0 / (h.max(0.0) + 0.608)
}
/// Power of one key, predicted from what its registers let through. `tone` moves all lowpasses by octaves, `tilt`
/// is the finger's treble gain above 900 Hz, `lip` the corner of the brass.
fn power(hz: f32, mix: &[f32; 4], tone: f32, tilt: f32, lip: f32) -> f32 {
    let mut sum = 0.0;
    for (k, f) in [0.5, 1.0, 2.0].into_iter().enumerate() {
        let f = hz * f;
        let (knee, top) = (above(900.0 / f), above(CORNERS[k] * tone / f));
        let through = (1.645 - knee) + tilt * tilt * (knee - top).max(0.0);
        sum += (mix[k] * WEIGHT[k]).powi(2) * through.max(0.02);
    }
    sum + (mix[3] * WEIGHT[3]).powi(2) * (1.645 - above(lip / hz)).max(0.02)
}

pub const KEYS: usize = 32;
#[derive(Clone)]
pub struct Key {
    pub key: u8,
    vel: f32,
    pub held: bool,
    pub kept: bool,
    pub level: f32,
    pub finger: Finger,
    /// Waiting for this slot to fall silent before it changes key.
    next: Option<(u8, f32)>,
    pub born: u64,
    /// Phase gained by bending, on top of the divided clock.
    extra: u32,
    dark: [f32; 3],
    lip: Svf,
    blow: f32,
    shake: f32,
    age: f32,
    /// Power of this key and stroke with the registers at their defaults and no finger.
    plain: f32,
    /// Last values, to glide from.
    gain: [f32; 4],
    fresh: bool,
}
impl Key {
    pub fn new(k: usize) -> Self {
        Self {
            key: 60,
            vel: 0.0,
            held: false,
            kept: false,
            level: 0.0,
            finger: Finger::default(),
            next: None,
            born: 0,
            extra: 0,
            dark: [0.0; 3],
            lip: Svf::new(),
            blow: 0.0,
            shake: k as f32 * 0.618,
            age: 0.0,
            plain: 1.0,
            gain: [0.0; 4],
            fresh: true,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.lip.prepare(sr);
    }
    pub fn reset(&mut self) {
        (self.level, self.held, self.kept, self.next) = (0.0, false, false, None);
        (self.dark, self.blow) = ([0.0; 3], 0.0);
        self.lip.reset();
    }
    pub fn is_silent(&self) -> bool {
        !self.held && !self.kept && self.level < 1e-5 && self.next.is_none()
    }
    /// The key this slot is or will be on.
    pub fn target(&self) -> u8 {
        self.next.map_or(self.key, |n| n.0)
    }
    pub fn press(&mut self, key: u8, vel: f32, now: u64, touch: &Touch) {
        self.born = now;
        (self.held, self.kept) = (true, false);
        if self.key != key && self.level > 1e-3 {
            self.next = Some((key, vel));
        } else {
            self.begin(key, vel, touch);
        }
    }
    fn begin(&mut self, key: u8, vel: f32, touch: &Touch) {
        if self.level < 1e-3 {
            self.fresh = true;
            self.extra = 0;
            self.dark = [0.0; 3];
            self.lip.reset();
            self.blow = 0.0;
        }
        (self.key, self.vel, self.next, self.age) = (key, vel, None, 0.0);
        self.finger.start(touch, key);
    }
    /// Adds this key to the four register buses. `clock` is advanced by the caller, so the phases
    /// arrive as a table.
    pub fn render(&mut self, g: &Phases, b: &Bow, touch: &Touch, sr: f32, bus: &mut [[f32; 32]; 4], n: usize) {
        if self.next.is_some() && self.level < 2e-3 {
            let (key, vel) = self.next.unwrap_or((60, 0.0));
            self.begin(key, vel, touch);
        }
        self.finger.follow(touch, self.key, self.held, n, sr);
        let (p, s) = (self.finger.pressure, self.finger.slide);
        let to = |k: usize| b.press[k] * p + b.slide[k] * s;
        let stroke = b.dynamics * 3.2 * (self.vel - 0.6);
        let bright = 3.0 * to(0) + stroke;
        let octave = to(1).clamp(0.0, 1.0);
        // Swell: silent but for a whisper until pressed.
        let depth = b.press[2].abs();
        let mut loud = 1.0 - 0.98 * depth.min(1.0) + depth.min(1.0) * 1.15 * p * (0.35 + 0.65 * p) + 0.6 * b.slide[2].max(0.0) * s;
        loud *= 1.0 - b.dynamics * 0.75 * (1.0 - self.vel);
        let dt = n as f32 / sr;
        self.age += dt;
        self.shake += dt;
        let sway = (to(3).abs() + b.wheel).min(1.0) * 0.45 * sin_turns(self.shake * 5.4);
        let trem = to(4).abs().min(1.0);
        // A tremolo bow is not a sine: it turns quickly and never quite evenly.
        let wrist = 0.5 + 0.5 * sin_turns(self.shake * 9.5 + 0.12 * sin_turns(self.shake * 1.7));
        loud *= 1.0 - 0.85 * trem * wrist * wrist * (3.0 - 2.0 * wrist);
        let bright = bright + 0.6 * trem * (1.0 - wrist);

        let base = 440.0 * ((self.key as f32 - 69.0) / 12.0).exp2();
        let ratio = ct_dsp::util::semitones_to_ratio(self.finger.bend + sway);
        let hz = base * ratio;
        let step = ((ratio - 1.0) as f64 * base as f64 * 0.5 / sr as f64 * 4_294_967_296.0) as i64 as u32;
        let table = [band(hz * 0.5), band(hz), band(hz * 2.0), band(hz * 4.0)];
        // Each key has its own tilt above 900 Hz, which finger and velocity move.
        let soft = 1.0 - (-std::f32::consts::TAU * 900.0 / sr).exp();
        let tilt = bright.exp2();
        let half = &g.half[self.key as usize & 127];

        // Registers, Tone, the finger's treble and its octave all add sound. The key is levelled for what they add, or
        // one patch would be five times as loud as the next and a pressed chord would hit the ceiling. The finger is
        // held back less than the knobs: it is meant to be heard.
        let mix = [b.mix[0] * (1.0 - 0.6 * octave), b.mix[1] * (1.0 - 0.3 * octave), b.mix[2] + 0.9 * octave, b.mix[3]];
        let brass = |bright: f32| (8.2 + b.tone * 0.8 + 2.9 * self.blow + bright * 0.9 + 0.25 * (self.key as f32 - 60.0) / 12.0).exp2();
        let lip = brass(bright);
        if self.fresh {
            self.plain = power(hz, &PLAIN, 1.0, stroke.exp2(), 1000.0);
        }
        let still = power(hz, &b.mix, b.open, stroke.exp2(), brass(stroke));
        let now = if tilt == stroke.exp2() && octave == 0.0 { still } else { power(hz, &mix, b.open, tilt, lip) };
        let even = loud * (still / self.plain + 1e-3).powf(-0.4) * ((now + 1e-3) / (still + 1e-3)).powf(-0.28);
        let goal = mix.map(|m| m * even);
        if self.fresh {
            self.gain = goal;
            self.fresh = false;
        }
        let slope: [f32; 4] = std::array::from_fn(|k| (goal[k] - self.gain[k]) / n as f32);
        let sounding = self.held || self.kept;
        let (aim, rate) = if self.next.is_some() {
            (0.0, 1.0 - (-1.0 / (0.0006 * sr)).exp())
        } else if sounding {
            // Louder strokes also start sooner.
            let ms = b.attack * (1.0 + b.dynamics * 1.2 * (0.6 - self.vel));
            (1.25, 1.0 - (-1.6 * 1000.0 / (ms.max(1.0) * sr)).exp())
        } else {
            (0.0, 1.0 - (-6.9 * 1000.0 / (b.release.max(3.0) * sr)).exp())
        };
        let brass = goal[3] > 1e-4 || self.gain[3] > 1e-4;
        let high = goal[2] > 1e-4 || self.gain[2] > 1e-4;
        if brass {
            // The brass opens with its own, slower breath and closes a little again.
            let up = 1.0 - (-dt / (0.02 + 0.0012 * b.attack)).exp();
            let to = if sounding { 0.75 + 0.35 * (-self.age * 2.2).exp() } else { 0.25 };
            self.blow += (to - self.blow) * up;
            self.lip.set(SvfMode::Lowpass, lip.clamp(150.0, 0.4 * sr), 1.25, 0.0);
        }
        for i in 0..n {
            self.level = (self.level + (aim - self.level) * rate).min(1.0);
            self.extra = self.extra.wrapping_add(step);
            let h = half[i].wrapping_add(self.extra);
            for (g, s) in self.gain.iter_mut().zip(slope) {
                *g += s;
            }
            let mut put = |k: usize, x: f32| {
                self.dark[k] += (x - self.dark[k]) * soft;
                bus[k][i] += (self.dark[k] + (x - self.dark[k]) * tilt) * self.gain[k] * self.level;
            };
            put(0, saw(table[0], h));
            let eight = saw(table[1], h << 1);
            put(1, eight);
            if high {
                put(2, saw(table[2], h << 2));
            }
            if brass {
                bus[3][i] += self.lip.tick(eight) * self.gain[3] * self.level;
            }
        }
        if !sounding && self.level < 1e-5 {
            self.level = 0.0;
        }
    }
}

/// Phases of the divided clocks for one chunk, worked out only for keys that sound.
pub struct Phases {
    half: Vec<[u32; 32]>,
}
impl Phases {
    pub fn new() -> Self {
        Self { half: vec![[0; 32]; 128] }
    }
    pub fn fill(&mut self, g: &mut Generators, keys: &[Key], n: usize) {
        for i in 0..n {
            g.tick();
            for k in keys.iter().filter(|k| !k.is_silent()) {
                self.half[k.key as usize & 127][i] = g.half(k.key as usize & 127);
                let next = k.target() as usize & 127;
                self.half[next][i] = g.half(next);
            }
        }
    }
}
