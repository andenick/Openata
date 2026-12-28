//! The player: right hand on the bow, left hand on the string, and the wooden body they play.

use crate::string::{Bow, Bowed, hurry};
use crate::*;
use ct_dsp::synth::Adsr;
use ct_dsp::util::{Rng, sin_turns};

pub const PLAYERS: usize = 4;
/// Points of one period shown in the picture.
pub const SHOWN: usize = 128;

/// Wanders slowly around zero with a spread of about one, without steps.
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

/// Resonances of a violin: air in the box, the lowest modes of the wood, a crowd of higher ones and
/// the hill where the bridge itself rocks (after N. Fletcher and T. Rossing, "The Physics of Musical
/// Instruments", ch. 10, and J. Woodhouse, "The acoustics of the violin", 2014).
/// Frequency in Hz, sharpness, strength.
const MODES: [(f32, f32, f32); 14] = [
    (275.0, 14.0, 1.1), (400.0, 22.0, -0.8), (455.0, 22.0, 1.1), (545.0, 22.0, -1.1), (700.0, 14.0, 1.0),
    (840.0, 16.0, -1.0), (1010.0, 16.0, 1.1), (1210.0, 15.0, -1.0), (1480.0, 14.0, 1.2), (1830.0, 12.0, -1.4),
    (2280.0, 8.0, 1.9), (2750.0, 6.0, -2.2), (3400.0, 5.0, 2.0), (4600.0, 4.0, -1.3),
];

/// Resonances run in groups of four; the last two are idle.
const LANES: usize = MODES.len().next_multiple_of(4);

/// The box as one ear hears it: damped rotations, each started by the string.
#[derive(Clone)]
struct Bank {
    re: [f32; LANES],
    im: [f32; LANES],
    c: [f32; LANES],
    s: [f32; LANES],
    gain: [f32; LANES],
}
impl Bank {
    const fn new() -> Self {
        let z = [0.0; LANES];
        Self { re: z, im: z, c: z, s: z, gain: z }
    }
    fn still(&mut self) {
        (self.re, self.im) = ([0.0; LANES], [0.0; LANES]);
    }
    /// `ring` is the time to fall by a factor of e^6.91, in samples.
    fn set(&mut self, i: usize, turn: f32, ring: f32, gain: f32) {
        // What the converter cannot carry stays out.
        let (gain, turn) = if turn < 0.49 { (gain, turn) } else { (0.0, 0.0) };
        let r = (-6.907_755 / ring).exp();
        let (s, c) = (std::f32::consts::TAU * turn).sin_cos();
        (self.c[i], self.s[i], self.gain[i]) = (r * c, r * s, gain);
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let mut sum = [0.0f32; 4];
        for g in 0..LANES / 4 {
            for k in 0..4 {
                let i = 4 * g + k;
                let (re, im) = (self.re[i] + self.gain[i] * x, self.im[i]);
                self.re[i] = re * self.c[i] - im * self.s[i];
                self.im[i] = re * self.s[i] + im * self.c[i];
                sum[k] += self.im[i];
            }
        }
        sum[0] + sum[1] + sum[2] + sum[3]
    }
}

#[derive(Clone)]
struct Wood {
    bank: [Bank; 2],
    key: i32,
}
impl Wood {
    /// Small notes come from small boxes: a cello is not a slow violin, but nearly.
    fn fit(&mut self, key: u8, size: f32, sr: f32) {
        let key = key as i32 * 64 + (size * 8.0) as i32;
        if key == self.key {
            return;
        }
        self.key = key;
        let scale = 2f32.powf(((key as f32 / 64.0 - 71.0) * 0.6).clamp(-26.0, 4.0) / 12.0 - size / 12.0);
        for (side, bank) in self.bank.iter_mut().enumerate() {
            for (i, (hz, q, amp)) in MODES.iter().enumerate() {
                // The two ears hear the box from two sides.
                let lean = if side == 0 { 1.0 } else { 1.0 + 0.035 * ((i * 5 % 7) as f32 - 3.0) / 3.0 };
                // The bridge does not grow as much as the box.
                let hz = hz * lean * if *hz > 2000.0 { scale.powf(0.6) } else { scale };
                let ring = q / (std::f32::consts::PI * hz);
                let flip = if side == 1 && i % 5 == 3 { -1.0 } else { 1.0 };
                bank.set(i, hz / sr, ring * 6.91 * sr, flip * amp * 2.0 / (ring * sr));
            }
        }
    }
}

#[derive(Clone)]
struct Player {
    string: Bowed,
    pitch: Wander,
    arm: Wander,
    vib: f32,
    trem: f32,
    /// Fixed differences between people, -1..=1.
    tune: f32,
    rate: f32,
    late: f32,
    scoop: f32,
}

#[derive(Clone)]
pub struct Voice {
    players: [Player; PLAYERS],
    wood: Wood,
    env: Adsr,
    finger: Finger,
    pub key: u8,
    /// Key and glide of the last chunk, for a note that is ending.
    pub pitch: f32,
    vel: f32,
    age: f32,
    gain: f32,
    amp: f32,
    rng: Rng,
    /// Down bow or up bow.
    way: f32,
    pub hz: f32,
    pub speed: f32,
    pub place: f32,
    pub force: f32,
}

/// Settings shared by all voices in one chunk.
pub struct Common {
    pub dt: f32,
    pub sr: f32,
    pub players: usize,
    pub wheel: f32,
}

/// Distance of the bow from the bridge for the Position knob, as a share of the string.
pub fn place(position: f32) -> f32 {
    0.045 * 3.8f32.powf(position.clamp(0.0, 1.0))
}

/// Speed of the bow for the knob and what is added to it.
fn stroke(s: f32) -> f32 {
    0.03 + 0.97 * s.clamp(0.0, 1.0).powf(1.3)
}

/// Speed of the bow when the finger is the bow. `depth` is how much of it waits for the finger: all of
/// it at 1; at 0.8 a note without pressure is 14 dB below full.
fn swell(depth: f32, pressure: f32) -> f32 {
    let (d, p) = (depth.abs().min(1.0), pressure.clamp(0.0, 1.0));
    0.015 + 0.9 * (1.0 - d + d * p * (0.4 + 0.6 * p))
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        Self::with(Bowed::new, seed)
    }
    /// See [`Bowed::renewed`].
    pub fn renewed(self, seed: u64) -> Self {
        let mut old = self.players.map(|p| p.string).into_iter();
        Self::with(|s| old.next().expect("as many as before").renewed(s), seed)
    }
    fn with(mut string: impl FnMut(u64) -> Bowed, seed: u64) -> Self {
        let mut rng = Rng::new(seed * 641 + 3);
        let players = std::array::from_fn(|i| {
            let s = seed * 64 + i as u64 * 11 + 1;
            let own = if i == 0 { 0.2 } else { 1.0 };
            Player { string: string(s), pitch: Wander::new(s + 1), arm: Wander::new(s + 2), vib: rng.uniform(), trem: rng.uniform(), tune: rng.bipolar() * own, rate: rng.bipolar(), late: 0.0, scoop: 0.0 }
        });
        let wood = Wood { bank: [Bank::new(), Bank::new()], key: -1 };
        Self { players, wood, env: Adsr::new(), finger: Finger::default(), key: 60, pitch: 60.0, vel: 0.8, age: 0.0, gain: 1.0, amp: 0.0, rng, way: 1.0, hz: 220.0, speed: 0.0, place: 0.12, force: 0.4 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.env.prepare(sr);
        self.env.reset();
        self.wood.bank.iter_mut().for_each(Bank::still);
        self.wood.key = -1;
    }
    pub fn set_times(&mut self, attack: f32, release: f32) {
        self.env.set(attack, 200.0, 1.0, release);
    }
    pub fn active(&self) -> bool {
        self.env.is_active()
    }
    pub fn start(&mut self, key: u8, vel: f32, c: &Ctx, touch: &Touch, sr: f32) {
        self.pitch = key as f32;
        (self.key, self.vel, self.age, self.gain, self.amp) = (key, vel, 0.0, 1.0, 0.0);
        self.finger.start(touch, key);
        self.way = -self.way;
        self.wood.bank.iter_mut().for_each(Bank::still);
        self.wood.fit(key, c.get(SIZE), sr);
        let speed = if c.choice(PRESS_TO) == 3 { swell(c.get(PRESS), 0.0) } else { stroke(c.get(SPEED) + 0.75 * c.get(DYNAMICS) * (vel - 0.75)) };
        let loose = c.get(LOOSE);
        for (i, p) in self.players.iter_mut().enumerate() {
            // Players do not start in step, or four of them would begin twice as loud as they go on.
            let corner = 0.7 + if i == 0 { 0.0 } else { loose.sqrt() * self.rng.range(-0.5, 0.5) };
            p.string.reset(self.way * 0.6 * speed * hurry(speed), corner);
            p.vib = self.rng.uniform();
            p.late = if i == 0 { 0.0 } else { loose * self.rng.range(0.004, 0.045) };
            // A finger lands a little flat and rolls into place.
            p.scoop = -loose * self.rng.range(4.0, 40.0) * (1.3 - 0.6 * vel);
        }
        self.env.reset();
        self.env.trigger();
    }
    /// The finger moves on the same bow.
    pub fn slur(&mut self, key: u8, vel: f32, touch: &Touch) {
        self.key = key;
        self.vel += 0.5 * (vel - self.vel);
        self.finger.bend = touch.bend(key);
    }
    pub fn release(&mut self) {
        self.env.release();
    }

    /// Adds this voice to `l` and `r`. `gain` is where the stealing fade ends.
    pub fn render(&mut self, c: &Ctx, k: &Common, touch: &Touch, held: bool, pitch: f32, gain: f32, l: &mut [f32], r: &mut [f32]) {
        self.pitch = pitch;
        self.finger.follow(touch, self.key, held, c.n, k.sr);
        let (press, slide) = (self.finger.pressure * c.get(PRESS), self.finger.slide * c.get(SLIDE));
        let to = |i: usize, n: usize, v: f32| if c.choice(i) == n { v } else { 0.0 };
        self.age += k.dt;
        let mut env = 0.0;
        for _ in 0..c.n {
            env = self.env.tick();
        }

        // --- Right hand. ---
        let lean = to(PRESS_TO, 0, press);
        let bite = c.get(BITE);
        let hit = (-self.age / 0.035).exp();
        let dynamics = c.get(DYNAMICS) * (self.vel - 0.75);
        let speed = if c.choice(PRESS_TO) == 3 {
            swell(c.get(PRESS), self.finger.pressure)
        } else {
            stroke(c.get(SPEED) + 0.75 * dynamics + 0.42 * lean)
        };
        let speed = speed * (1.0 + 0.35 * bite * hit) * env;
        let weight = (c.get(FORCE) + 0.4 * dynamics + 0.5 * lean + to(SLIDE_TO, 3, slide) + 0.5 * bite * hit).clamp(0.0, 1.0);
        let spot = c.get(POSITION) + to(SLIDE_TO, 0, slide) - 0.22 * lean;
        let place = place(spot);
        let note = pitch + self.finger.bend;
        let hz = 440.0 * 2f32.powf((note - 69.0) / 12.0);
        // Between too light, where the string flutters an octave up, and too heavy, where it cannot
        // let go, there is a wedge (Schelleng's diagram). These edges were measured on this string.
        let least = 0.18 * (0.12 / place).powf(0.75) * (1.0 + 0.45 * ((note - 68.0) / 18.0).clamp(0.0, 1.0));
        let most = 0.58 * (0.152 / place).powi(2).min(1.0) * (1.0 - 0.5 * ((note - 76.0) / 16.0).clamp(0.0, 1.0));
        let force = least.min(0.7 * most) + (most - least.min(0.7 * most)) * weight;
        // A heavier bow makes the corner in the string sharper (L. Cremer, "The Physics of the
        // Violin", 1984), and that is most of what loud means on a string.
        let bright = (c.get(STRING) + 1.8 * (weight - 0.4) + 0.4 * dynamics + 0.3 * lean + 0.25 * bite * hit).clamp(-0.6, 1.9);
        let rosin = c.get(ROSIN);
        let (grain, scratch) = (0.7 * rosin.powf(1.5), 0.8 * bite * hit);
        // Towards the bridge the string's motion under the bow turns into short pulses, and the
        // note grows thin; over the fingerboard it loses its corner and every third partial or so.
        let over = 2.0 * spot.clamp(0.0, 1.0) - 1.0;
        let (thin, soft) = (if over < 0.0 { -over } else { -0.8 * over }, over.max(0.0));
        let tremolo = (c.get(TREMOLO) + to(PRESS_TO, 2, press.abs()) + to(SLIDE_TO, 2, slide.abs())).clamp(0.0, 1.0);

        // --- Left hand, one pass per player. ---
        let grow = ((self.age - c.get(VIB_DELAY) * 1e-3) / 0.35).clamp(0.0, 1.0);
        let depth = c.get(VIBRATO) * grow * grow * (3.0 - 2.0 * grow) + 60.0 * (to(PRESS_TO, 1, press.abs()) + to(SLIDE_TO, 1, slide.abs()) + k.wheel) + 14.0 * lean.max(0.0);
        let (loose, spread) = (c.get(LOOSE), c.get(SPREAD));
        let scoop = (-self.age / 0.04).exp();
        let mut lane = [0.0f32; 32];
        let mut bus = [[0.0f32; 32]; 2];
        for (i, p) in self.players.iter_mut().enumerate().take(k.players) {
            p.late -= k.dt;
            p.vib = (p.vib + k.dt * c.get(VIB_RATE) * (1.0 + 0.14 * loose * p.rate)).fract();
            // Rolling the finger goes further back than forward.
            let wave = sin_turns(p.vib) - 0.25;
            let (drift, sway) = (p.pitch.tick(k.dt), p.arm.tick(k.dt));
            let cents = depth * wave * (1.0 + 0.2 * loose * sway) + loose * (4.0 * drift + 9.0 * p.tune) + p.scoop * scoop;
            p.trem = (p.trem + k.dt * 5.8 * (1.0 + 0.2 * p.rate * loose + 0.12 * drift)).fract();
            let shake = (2.2 * sin_turns(p.trem)).clamp(-1.0, 1.0);
            let on = if p.late > 0.0 { 0.0 } else { 1.0 };
            let bow = Bow { hz: hz * 2f32.powf(cents / 1200.0), speed: on * speed * self.way * (1.0 + loose * 0.06 * sway) * (1.0 + tremolo * (shake - 1.0)), force: force * (1.0 + 0.05 * loose * drift), place, bright, thin, soft, grain, scratch };
            let lane = &mut lane[..c.n];
            lane.fill(0.0);
            p.string.run(&bow, k.sr, lane);
            let side = if k.players == 1 { 0.0 } else { spread * (2.0 * i as f32 / (k.players - 1) as f32 - 1.0) };
            let side = (side * if self.key % 2 == 0 { 0.9 } else { -0.9 } + if k.players == 1 { spread * 0.3 * ((self.key % 5) as f32 - 2.0) / 2.0 } else { 0.0 }).clamp(-1.0, 1.0);
            let (gl, gr) = ((1.0 - side).sqrt(), (1.0 + side).sqrt());
            for (j, x) in lane.iter().enumerate() {
                bus[0][j] += x * gl;
                bus[1][j] += x * gr;
            }
        }

        // --- Wood. ---
        let body = c.get(BODY);
        let amp = 0.26 * env.sqrt() / (k.players as f32).sqrt();
        let n = c.n as f32;
        let (a, b) = self.wood.bank.split_at_mut(1);
        for (bus, bank, out) in [(&bus[0], &mut a[0], l), (&bus[1], &mut b[0], r)] {
            let mut g = self.gain * self.amp;
            let step = (gain * amp - g) / n;
            for (x, o) in bus.iter().zip(out.iter_mut()) {
                g += step;
                let wood = bank.tick(*x);
                *o += g * (x * (1.0 - 0.72 * body) + 1.1 * body * wood);
            }
        }
        (self.gain, self.amp) = (gain, amp);
        (self.hz, self.speed, self.place, self.force) = (hz, speed, place, weight);
    }
    /// One period of the wave at the bridge, for the picture.
    pub fn show(&self, viz: &Viz) {
        for i in 0..SHOWN {
            viz.set_curve(0, i, self.players[0].string.period(i as f32 / SHOWN as f32));
        }
    }
}
