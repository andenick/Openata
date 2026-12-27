//! The singer: what a person does between "sing this note" and the throat moving.

use crate::tract::{L0, N, Shape, Tract, areas, response};
use crate::*;
use ct_dsp::synth::Adsr;
use ct_dsp::util::{Rng, sin_turns};

pub const SINGERS: usize = 4;

/// Wanders slowly around zero with a spread of about one: no two moments are the same, and nothing jumps.
#[derive(Clone)]
struct Wander {
    rng: Rng,
    goal: f32,
    mid: f32,
    now: f32,
    left: f32,
}
impl Wander {
    fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let v = rng.bipolar();
        Self { rng, goal: v, mid: v, now: v, left: 0.0 }
    }
    fn tick(&mut self, dt: f32) -> f32 {
        self.left -= dt;
        if self.left <= 0.0 {
            self.left = self.rng.range(0.08, 0.4);
            self.goal = self.rng.gaussian().clamp(-2.0, 2.0);
        }
        let k = (dt * 9.0).min(1.0);
        self.mid += (self.goal - self.mid) * k;
        self.now += (self.mid - self.now) * k;
        self.now
    }
}

/// Where the tongue or lips close for a consonant, how wide they stay, and what else happens.
#[derive(Clone, Copy)]
struct Syllable {
    /// Place along the tube, 0 folds to 1 lips, and how much of the tube takes part.
    place: f32,
    width: f32,
    /// Remaining opening in square centimetres while closed.
    gap: f32,
    nose: f32,
    /// Level of the voice while closed, hiss while opening, and breath while closed.
    voice: f32,
    hiss: f32,
    breath: f32,
    /// Vowel the mouth comes from, if any.
    from: Option<(f32, f32)>,
}
const fn syllable(place: f32, width: f32, gap: f32, nose: f32, voice: f32) -> Syllable {
    Syllable { place, width, gap, nose, voice, hiss: 0.0, breath: 0.0, from: None }
}
/// In the order of the Consonant parameter, starting at 1.
const SYLLABLES: [Syllable; 9] = [
    syllable(0.985, 0.03, 0.002, 1.1, 1.0),
    syllable(0.86, 0.05, 0.002, 1.1, 1.0),
    syllable(0.86, 0.045, 0.22, 0.0, 0.85),
    Syllable { from: Some((0.0, 0.0)), ..syllable(0.985, 0.04, 0.18, 0.0, 0.9) },
    Syllable { from: Some((1.0, 0.0)), ..syllable(0.8, 0.05, 0.3, 0.0, 0.9) },
    Syllable { hiss: 0.35, ..syllable(0.86, 0.05, 0.002, 0.0, 0.35) },
    Syllable { hiss: 0.12, ..syllable(0.985, 0.03, 0.002, 0.0, 0.35) },
    Syllable { breath: 1.0, ..syllable(0.5, 0.05, 9.0, 0.0, 0.0) },
    Syllable { hiss: 1.0, ..syllable(0.88, 0.035, 0.09, 0.0, 0.0) },
];

#[derive(Clone)]
struct Singer {
    tract: Tract,
    pitch: Wander,
    loud: Wander,
    vib: f32,
    /// Fixed differences between people, -1..=1.
    tune: f32,
    size: f32,
    rate: f32,
    /// Seconds until this singer comes in, and how flat they start.
    late: f32,
    scoop: f32,
}

#[derive(Clone)]
pub struct Voice {
    singers: [Singer; SINGERS],
    env: Adsr,
    pub finger: Finger,
    pub key: u8,
    vel: f32,
    /// Seconds since the note began.
    age: f32,
    syl: Option<Syllable>,
    level: f32,
    pub gain: f32,
    pub shown: Shape,
    /// Tongue and mouth right now.
    pub mouth: (f32, f32),
    rng: Rng,
    env_now: f32,
    even: f32,
    even_goal: f32,
}

/// Settings shared by all voices in one chunk.
pub struct Common {
    pub dt: f32,
    pub sr: f32,
    pub singers: usize,
    pub wheel: f32,
    /// Counts chunks, so that voices take turns with slower work.
    pub turn: usize,
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed * 977 + 13);
        let mut singer = |i: usize| {
            let s = seed * 64 + i as u64 * 7 + 1;
            // The first singer is in tune and on time; the others give the section its width.
            let own = if i == 0 { 0.25 } else { 1.0 };
            Singer {
                tract: Tract::new(s),
                pitch: Wander::new(s + 1),
                loud: Wander::new(s + 2),
                vib: rng.uniform(),
                tune: rng.bipolar() * own,
                size: rng.bipolar() * own,
                rate: rng.bipolar(),
                late: 0.0,
                scoop: 0.0,
            }
        };
        let singers = std::array::from_fn(&mut singer);
        let shown = Shape { area: areas(0.2, 0.5, 0.4), nose: 0.0, length: L0, hz: 220.0, tension: 0.4, voice: 0.0, breath: 0.0, hiss: 0.0, hiss_at: 24, edge: 1.0 };
        Self { singers, env: Adsr::new(), finger: Finger::default(), key: 60, vel: 0.8, age: 0.0, syl: None, level: 0.0, gain: 0.0, shown, mouth: (0.2, 0.5), rng, env_now: 0.0, even: 0.0, even_goal: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.env.prepare(sr);
        self.env.reset();
    }
    pub fn set_times(&mut self, attack: f32, release: f32) {
        self.env.set(attack, 200.0, 1.0, release);
    }
    pub fn active(&self) -> bool {
        self.env.is_active()
    }
    pub fn start(&mut self, key: u8, vel: f32, fresh: bool, c: &Ctx, touch: &Touch) {
        (self.key, self.vel, self.age, self.gain) = (key, vel, 0.0, 1.0);
        self.finger.start(touch, key);
        let loose = c.get(LOOSE);
        for (i, s) in self.singers.iter_mut().enumerate() {
            if fresh {
                s.tract.reset(self.rng.uniform());
                s.vib = self.rng.uniform();
            }
            s.late = if i == 0 { 0.0 } else { loose * self.rng.range(0.004, 0.06) };
            // Singers reach a note from below, further when they sing softly.
            s.scoop = -loose * self.rng.range(35.0, 130.0) * (1.2 - 0.6 * vel);
        }
        if fresh {
            self.env.reset();
            self.level = 0.0;
        }
        self.syl = match c.choice(CONSONANT) {
            0 => None,
            10 => Some(SYLLABLES[(self.rng.next_u32() % 7) as usize]),
            k => Some(SYLLABLES[(k - 1).min(8)]),
        };
        self.env.trigger();
    }
    pub fn slur(&mut self, key: u8, touch: &Touch) {
        self.key = key;
        self.finger.bend = touch.bend(key);
    }
    pub fn release(&mut self) {
        self.env.release();
    }

    /// Adds this voice to `mix` (one lane per singer). `gain` is where the stealing fade ends.
    pub fn render(&mut self, c: &Ctx, k: &Common, touch: &Touch, held: bool, pitch: f32, gain: f32, l: &mut [f32], r: &mut [f32]) {
        self.finger.follow(touch, self.key, held, c.n, k.sr);
        let (press, slide) = (self.finger.pressure * c.get(PRESS), self.finger.slide * c.get(SLIDE));
        let to = |i: usize, n: usize, v: f32| if c.choice(i) == n { v } else { 0.0 };
        self.age += k.dt;
        let dynamics = c.get(DYNAMICS);
        let soft = 1.0 - self.vel;

        // --- Mouth. ---
        let sing = to(PRESS_TO, 0, press);
        let mut front = (c.get(FRONT) + to(SLIDE_TO, 0, slide)).clamp(0.0, 1.0);
        let mut open = c.get(OPEN) + 0.45 * sing - 0.12 * dynamics * soft;
        let note = pitch + self.finger.bend;
        let hz = 440.0 * 2f32.powf((note - 69.0) / 12.0);
        // Low keys sing with longer throats: a bass is a bigger person than a soprano.
        let mut length = c.get(SIZE) * 2f32.powf((60.0 - note) / 12.0 * 0.15 - 0.5 * to(SLIDE_TO, 1, slide));
        // On high notes a singer opens the mouth so that the first resonance stays above the note
        // (J. Sundberg, "The Acoustics of the Singing Voice", 1977); past that the larynx rises.
        let need = (hz * 1.03 * length / L0 / 275.0).ln() / (735.0f32 / 275.0).ln();
        open = (open.max(need)).clamp(0.0, 1.0);
        if need > 1.0 {
            length = length.min(L0 * 735.0 / (hz * 1.03));
        }
        let length = length.clamp(8.0, 25.0);

        self.level_by_ear(c, k, &areas(front, open, c.get(RING)), length, hz, open);
        // --- Consonant: closed for a third of its length, then it opens into the vowel. ---
        let span = c.get(CONS_MS) * 1e-3 * (1.0 + 0.4 * soft);
        let shut = match self.syl {
            Some(_) if self.age < span => {
                let t = ((self.age / span - 0.35) / 0.65).max(0.0);
                1.0 - t * t * (3.0 - 2.0 * t)
            }
            _ => 0.0,
        };
        if shut <= 0.0 {
            self.syl = None;
        }
        let nasal = (c.get(NASAL) + to(SLIDE_TO, 2, slide)).clamp(0.0, 1.0);
        let mut nose = 1.3 * nasal.powi(2);
        // The last third of Nose closes the lips: a hum. Pressing opens them again.
        let hum = ((nasal - 0.67) * 3.0 - 2.0 * sing.max(0.0)).clamp(0.0, 1.0);
        let (mut voiced, mut hiss, mut puff, mut hiss_at) = (1.0f32, 0.0, 0.0, 24);
        if let Some((u, v)) = self.syl.and_then(|s| s.from) {
            front += (u - front) * shut;
            open += (v - open) * shut;
        }
        let mut area = areas(front, open, c.get(RING) + 0.25 * sing);
        if hum > 0.0 {
            for a in &mut area[N - 2..] {
                *a += (0.002 - *a) * hum;
            }
        }
        if let Some(s) = self.syl {
            for (i, a) in area.iter_mut().enumerate() {
                let d = ((i as f32 + 0.5) / N as f32 - s.place) / s.width;
                let near = shut * (1.0 - d * d * 0.25).max(0.0).powi(2);
                *a += (s.gap.min(*a) - *a) * near;
            }
            nose = nose.max(s.nose * shut);
            voiced = 1.0 + (s.voice - 1.0) * shut;
            // Air hisses while the gap is small but not shut.
            let burst = if s.gap < 0.05 { (4.0 * shut * (1.0 - shut)).powi(2) } else { shut };
            hiss = s.hiss * burst;
            puff = s.breath * shut;
            hiss_at = ((s.place * N as f32) as usize + 1).min(N - 1);
        }

        // --- Folds. ---
        let tension = (c.get(TENSION) + 0.45 * sing - 0.35 * dynamics * soft).clamp(0.0, 1.0);
        let swell = if c.choice(PRESS_TO) == 3 { let p = press.abs().min(1.0); 0.03 + 0.97 * p * (2.0 - p) } else { 1.0 };
        let loud = (1.0 - 0.75 * dynamics * soft) * (1.0 + 0.3 * sing) * swell;
        let breath = (c.get(BREATH) + to(PRESS_TO, 2, press)).clamp(0.0, 1.0);
        for _ in 0..c.n {
            self.env_now = self.env.tick();
        }
        // A little push at the front of the note, then it settles.
        let push = 1.0 + 0.25 * self.vel * (-self.age * 7.0).exp();
        let e = self.env_now * push * loud;
        let even = self.even;
        let base = Shape { area, nose, length, hz, tension, voice: 0.175 * e * even * voiced, breath: 0.0, hiss: 0.09 * hiss * e * even, hiss_at, edge: (1.0 - 0.9 * dynamics * soft + 2.8 * sing).max(0.0) };

        // --- One pass per singer. ---
        let grow = ((self.age - c.get(VIB_DELAY) * 1e-3) / 0.45).clamp(0.0, 1.0);
        let depth = c.get(VIBRATO) * grow * grow * (3.0 - 2.0 * grow) + 110.0 * (to(PRESS_TO, 1, press.abs()) + to(SLIDE_TO, 3, slide.abs()) + k.wheel) + 25.0 * sing.max(0.0);
        let (loose, spread) = (c.get(LOOSE), c.get(SPREAD));
        let share = 1.0 / (k.singers as f32).sqrt();
        let scoop = (-self.age / 0.055).exp();
        let mut lane = [0.0f32; 32];
        for (i, s) in self.singers.iter_mut().enumerate().take(k.singers) {
            s.late -= k.dt;
            s.vib = (s.vib + k.dt * c.get(VIB_RATE) * (1.0 + 0.12 * loose * s.rate)).fract();
            let wave = sin_turns(s.vib);
            let (drift, sway) = (s.pitch.tick(k.dt), s.loud.tick(k.dt));
            let cents = depth * wave + loose * (9.0 * drift + 11.0 * s.tune) + s.scoop * scoop;
            let on = if s.late > 0.0 { 0.0 } else { 1.0 };
            let level = on * (1.0 + 0.10 * loose * sway + 0.0012 * depth * wave);
            let mut shape = base;
            shape.hz *= 2f32.powf(cents / 1200.0);
            shape.length *= 1.0 + 0.05 * loose * s.size;
            shape.tension = (tension + 0.06 * loose * sway + 0.0008 * depth * wave).clamp(0.0, 1.0);
            // Soft folds leak, pressed folds do not.
            shape.breath = 0.28 * e * even * (breath * breath * (1.3 - 0.6 * tension) + 0.012 + puff);
            shape.voice *= level * (1.0 - 0.55 * breath * breath);
            shape.breath *= level;
            shape.hiss *= on;
            let lane = &mut lane[..c.n];
            lane.fill(0.0);
            s.tract.run(&shape, k.sr, lane);
            let place = if k.singers == 1 { 0.0 } else { spread * (2.0 * i as f32 / (k.singers - 1) as f32 - 1.0) };
            // Neighbouring keys lean to opposite sides, so chords fill the room too.
            let place = place * if self.key % 2 == 0 { 0.9 } else { -0.9 } + if k.singers == 1 { spread * 0.35 * ((self.key % 5) as f32 - 2.0) / 2.0 } else { 0.0 };
            let (gl, gr) = ((0.5 * (1.0 - place)).sqrt() * share * 1.414, (0.5 * (1.0 + place)).sqrt() * share * 1.414);
            let step = (gain - self.gain) / c.n as f32;
            let mut g = self.gain;
            for (j, x) in lane.iter().enumerate() {
                g += step;
                l[j] += x * g * gl;
                r[j] += x * g * gr;
            }
        }
        self.gain = gain;
        self.level = e;
        self.mouth = (front, open);
        self.shown = Shape { voice: e, hz, ..base };
    }
    /// A note that lands on a resonance is up to 20 dB louder than one that misses it. A singer
    /// evens that out by ear; so does this, from the strength of the first harmonics.
    fn level_by_ear(&mut self, c: &Ctx, k: &Common, area: &[f32; N], length: f32, hz: f32, open: f32) {
        let new = self.age <= k.dt * 1.5;
        if new || c.changed(FRONT) || (k.turn + self.key as usize) % 8 == 0 {
            let power: f32 = (1..=6).map(|h| (response(area, length, hz * h as f32) / h as f32).powi(2)).sum();
            self.even_goal = (0.35 + 0.25 * open) / power.sqrt().max(0.1).powf(0.85);
        }
        if new {
            self.even = self.even_goal;
        }
        self.even += (self.even_goal - self.even) * (k.dt / 0.04).min(1.0);
    }
    /// Loudness of the voice now, for choosing which one to show.
    pub fn level(&self) -> f32 {
        self.level
    }
}
