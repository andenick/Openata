//! The player: what lungs, tongue, lips and ears do with one note.

use crate::bore::{Blow, Kind, Tube};
use crate::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::synth::Adsr;
use ct_dsp::util::{Rng, sin_turns};

pub const PLAYERS: usize = 3;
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

#[derive(Clone)]
pub struct Player {
    pub tube: Tube,
    mute: Svf,
    pitch: Wander,
    lungs: Wander,
    vib: f32,
    /// Fixed differences between people, -1..=1.
    tune: f32,
    rate: f32,
    /// Seconds until this player comes in.
    late: f32,
    scoop: f32,
    cover: [f32; 2],
    dc: f32,
    /// Mean square of the tone, which the breath noise goes by.
    tone: f32,
    /// Mean square before and after the mute, and the gain that makes them equal.
    cup: [f32; 2],
    even: f32,
    wind: Rng,
    hush: [f32; 3],
    /// Loudness that wanders and swings with the vibrato, and tuning of the mute, in this chunk.
    sway: f32,
    cup_hz: f32,
}
impl Player {
    /// Hands on the pipe, ready for a note.
    fn rest(&mut self, kind: Kind) {
        self.tube.reset(kind);
        self.mute.reset();
        (self.cover, self.dc, self.tone, self.cup, self.even, self.hush) = ([0.0; 2], 0.0, 0.0, [0.0; 2], 1.0, [0.0; 3]);
    }
}

#[derive(Clone)]
pub struct Voice {
    players: [Player; PLAYERS],
    env: Adsr,
    finger: Finger,
    pub key: u8,
    /// Key and glide of the last chunk, for a note that is ending.
    pub pitch: f32,
    vel: f32,
    age: f32,
    gain: f32,
    kind: Kind,
    rng: Rng,
    /// Loudness, treble limit and mute at the end of the last chunk.
    loud: f32,
    dull: f32,
    muted: f32,
    windy: f32,
    pub hz: f32,
    pub breath: f32,
    goal: Goal,
}

/// Where a voice wants to be at the end of a chunk.
#[derive(Clone, Copy)]
struct Goal {
    gain: f32,
    loud: f32,
    dull: f32,
    mute: f32,
    windy: f32,
}

/// Settings shared by all voices in one chunk.
pub struct Common {
    pub dt: f32,
    pub sr: f32,
    pub players: usize,
    pub wheel: f32,
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        Self::with(Tube::new, seed)
    }
    /// See [`Tube::renewed`].
    pub fn renewed(self, seed: u64) -> Self {
        let mut old = self.players.map(|p| p.tube).into_iter();
        Self::with(|s| old.next().expect("as many as before").renewed(s), seed)
    }
    fn with(mut tube: impl FnMut(u64) -> Tube, seed: u64) -> Self {
        let mut rng = Rng::new(seed * 733 + 5);
        let players = std::array::from_fn(|i| {
            let s = seed * 64 + i as u64 * 11 + 1;
            let own = if i == 0 { 0.2 } else { 1.0 };
            Player { tube: tube(s), mute: Svf::new(), pitch: Wander::new(s + 1), lungs: Wander::new(s + 2), vib: rng.uniform(), tune: rng.bipolar() * own, rate: rng.bipolar(), late: 0.0, scoop: 0.0, cover: [0.0; 2], dc: 0.0, tone: 0.0, cup: [0.0; 2], even: 1.0, wind: Rng::new(s + 3), hush: [0.0; 3], sway: 1.0, cup_hz: 5000.0 }
        });
        Self { players, env: Adsr::new(), finger: Finger::default(), key: 60, pitch: 60.0, vel: 0.8, age: 0.0, gain: 1.0, kind: Kind::Cane, rng, loud: 0.0, dull: 0.1, muted: 0.0, windy: 0.0, hz: 220.0, breath: 0.0, goal: Goal { gain: 1.0, loud: 0.0, dull: 0.1, mute: 0.0, windy: 0.0 } }
    }
    /// The people who play this note.
    pub fn players(&mut self, k: &Common) -> &mut [Player] {
        &mut self.players[..k.players]
    }
    pub fn prepare(&mut self, sr: f32) {
        self.env.prepare(sr);
        self.env.reset();
        for p in &mut self.players {
            p.mute.prepare(sr);
            p.mute.set(SvfMode::Lowpass, 5000.0, 2.2, 0.0);
        }
    }
    pub fn set_times(&mut self, attack: f32, release: f32) {
        self.env.set(attack, 200.0, 1.0, release);
    }
    pub fn active(&self) -> bool {
        self.env.is_active()
    }
    pub fn start(&mut self, key: u8, vel: f32, c: &Ctx, touch: &Touch) {
        self.pitch = key as f32;
        (self.key, self.vel, self.age, self.gain) = (key, vel, 0.0, 1.0);
        self.kind = Kind::ALL[c.choice(KIND).min(3)];
        self.finger.start(touch, key);
        let loose = c.get(LOOSE);
        for (i, p) in self.players.iter_mut().enumerate() {
            p.rest(self.kind);
            p.vib = self.rng.uniform();
            p.late = if i == 0 { 0.0 } else { loose * self.rng.range(0.003, 0.03) };
            // Reeds and lips reach the note from below; a flute starts a little flat too.
            p.scoop = -loose * self.rng.range(15.0, 70.0) * (1.3 - 0.7 * vel);
        }
        (self.loud, self.breath, self.muted) = (0.0, 0.0, -1.0);
        self.env.reset();
        self.env.trigger();
    }
    /// A slur: new fingering on the same breath.
    pub fn slur(&mut self, key: u8, vel: f32, touch: &Touch) {
        self.key = key;
        self.vel += 0.5 * (vel - self.vel);
        self.finger.bend = touch.bend(key);
    }
    pub fn release(&mut self) {
        self.env.release();
    }

    /// Decides what everybody does in this chunk. `gain` is where the stealing fade ends.
    pub fn plan(&mut self, c: &Ctx, k: &Common, touch: &Touch, held: bool, pitch: f32, gain: f32) {
        self.pitch = pitch;
        self.finger.follow(touch, self.key, held, c.n, k.sr);
        let (press, slide) = (self.finger.pressure * c.get(PRESS), self.finger.slide * c.get(SLIDE));
        let to = |i: usize, n: usize, v: f32| if c.choice(i) == n { v } else { 0.0 };
        self.age += k.dt;
        let mut env = 0.0;
        for _ in 0..c.n {
            env = self.env.tick();
        }

        // --- Lungs and lips. ---
        let blow = to(PRESS_TO, 0, press);
        let growl = c.get(GROWL) + to(PRESS_TO, 1, press.abs());
        let lungs = (c.get(BREATH) + c.get(DYNAMICS) * 0.8 * (self.vel - 0.75) + 0.85 * blow + 0.2 * growl).clamp(0.05, 1.0);
        // Swell: how far the breath is handed over to the finger, and how far the finger has brought it up. Turned
        // around, the finger takes it away.
        let (hand, up) = if c.choice(PRESS_TO) == 3 {
            let (d, p) = (c.get(PRESS), self.finger.pressure);
            (d.abs(), if d < 0.0 { 1.0 - p } else { p })
        } else {
            (0.0, 1.0)
        };
        let effort = lungs + (0.02 + 0.95 * up - lungs) * hand;
        // Every pipe gets louder nearly in proportion to a tenth plus the breath. A finger that blows up a soft note
        // would add 13 dB to it; the player holds a third of that back, and nothing where no finger presses.
        let still = (c.get(BREATH) + c.get(DYNAMICS) * 0.8 * (self.vel - 0.75) + 0.2 * c.get(GROWL)).clamp(0.05, 1.0);
        let hold = if lungs > still { ((0.1 + still) / (0.1 + lungs)).powf(0.3) } else { 1.0 };
        let tongue = c.get(TONGUE);
        let hit = (-self.age / 0.022).exp();
        let breath = (0.10 + 0.90 * effort + 0.25 * tongue * hit) * env.sqrt();
        let lip = (c.get(LIP) + to(SLIDE_TO, 0, slide) + 0.15 * blow).clamp(0.0, 1.0);
        let note = pitch + self.finger.bend;
        let hz = 440.0 * 2f32.powf((note - 69.0) / 12.0);
        let air = (c.get(AIR) + to(SLIDE_TO, 2, slide.abs())).min(1.0);
        // A pipe that sounds hides what stirs it, so the breath one hears is added beside it: at the top of Air there is
        // twice as much power in it as in the note, half way an eighth. The sum stays as loud as the note was.
        let windy = 2.0 * air * air * air * air;
        let air = (air * air * 1.4 + 0.02 + tongue * hit * if self.kind == Kind::Jet { 1.6 } else { 0.5 }).min(2.0);

        // The four pipes are not equally loud, and only two of them get louder by themselves.
        let own = match self.kind {
            Kind::Cane => 0.62 * (0.45 + 0.55 * effort),
            Kind::Cone => 0.42 * (0.16 + 0.84 * effort),
            Kind::Jet => 0.36 * (0.20 + 0.80 * effort),
            Kind::Lips => 0.45 * (0.50 + 0.50 * effort) * (220.0 / hz).powf(0.3).clamp(0.5, 1.5),
        };
        let swell = 1.0 - 0.88 * hand * hand * (1.0 - up) * (1.0 - up);
        let loud = own * env * swell * hold / (k.players as f32).sqrt();
        // Soft playing covers the treble.
        let open = c.get(BELL) - 0.5 * to(SLIDE_TO, 1, slide.abs());
        let limit = hz * 1.5 + (700.0 + 18_000.0 * effort.powf(2.2)) * 4f32.powf(open - 0.5);
        let dull = 1.0 - (-std::f32::consts::TAU * limit / k.sr).exp();
        let mute = (c.get(MUTE) + to(SLIDE_TO, 1, slide)).clamp(0.0, 1.0);

        // --- One pass per player. ---
        let grow = ((self.age - c.get(VIB_DELAY) * 1e-3) / 0.4).clamp(0.0, 1.0);
        let depth = c.get(VIBRATO) * grow * grow * (3.0 - 2.0 * grow) * (0.6 + 0.6 * effort) + 70.0 * (to(PRESS_TO, 2, press.abs()) + to(SLIDE_TO, 3, slide.abs()) + k.wheel);
        let loose = c.get(LOOSE);
        let scoop = (-self.age / 0.035).exp();
        // Flutes and brass swell with the vibrato, reeds mostly bend.
        let pulse = if self.kind == Kind::Jet { 0.0045 } else { 0.002 };
        for p in self.players(k) {
            p.late -= k.dt;
            p.vib = (p.vib + k.dt * c.get(VIB_RATE) * (1.0 + 0.1 * loose * p.rate)).fract();
            let wave = sin_turns(p.vib);
            let (drift, sway) = (p.pitch.tick(k.dt), p.lungs.tick(k.dt));
            let cents = depth * wave + loose * (5.0 * drift + 9.0 * p.tune) + p.scoop * scoop;
            let on = if p.late > 0.0 { 0.0 } else { 1.0 };
            p.tube.blow = Blow { hz: hz * 2f32.powf(cents / 1200.0), breath: on * breath * (1.0 + loose * 0.05 * sway + pulse * depth * wave), lip, bell: c.get(BELL), air, growl: growl.min(1.5), blare: c.get(BLARE) * effort * effort };
            p.sway = 1.0 + (0.04 * sway * loose + pulse * depth * wave).clamp(-0.6, 0.6);
            p.cup_hz = 5200.0 * 13f32.powf(-mute) * (1.0 + 0.1 * sway * loose);
        }
        self.goal = Goal { gain, loud, dull, mute, windy };
        (self.hz, self.breath) = (hz, breath.min(1.0));
    }
    /// Adds what the pipes of this voice did to `l` and `r`: past the bell, the mute and the breath beside them.
    pub fn add(&mut self, c: &Ctx, k: &Common, l: &mut [f32], r: &mut [f32]) {
        let spread = c.get(SPREAD);
        let Goal { gain, loud, dull, mute, windy } = self.goal;
        let n = c.n as f32;
        // Time to judge a level: 25 ms.
        let slow = 1.0 / (0.025 * k.sr);
        // Breath: noise between 400 Hz and two poles at 4.5 kHz, and the gain that gives it a mean square of one.
        let pole = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz / k.sr).exp();
        let (top, bottom) = (pole(4500.0), pole(400.0));
        let full = (1.5 * k.sr / (std::f32::consts::PI * (4500.0 / 4.0 - 400.0 / 2.0))).sqrt();
        for (i, p) in self.players.iter_mut().enumerate().take(k.players) {
            if mute > 0.003 || self.muted > 0.003 {
                p.mute.set_freq(p.cup_hz);
            }
            let place = if k.players == 1 { 0.0 } else { spread * (i as f32 - 0.5 * (k.players - 1) as f32) * 2.0 / (k.players - 1) as f32 };
            let place = (place * 0.9 + if k.players == 1 { spread * 0.3 * ((self.key % 5) as f32 - 2.0) / 2.0 } else { 0.0 }).clamp(-1.0, 1.0);
            let (gl, gr) = ((1.0 - place).sqrt(), (1.0 + place).sqrt());
            let was = if self.muted < 0.0 { mute } else { self.muted };
            let (mut g, mut a, mut m) = (self.gain * self.loud, self.dull, was);
            let (dg, da, dm) = ((gain * loud - g) / n, (dull - a) / n, (mute - m) / n);
            // Shares of note and breath. A pipe that has not spoken yet counts as a quiet one: the breath comes first.
            let size = p.tone.max(0.01).sqrt();
            let mix = |w: f32| (1.0 / (1.0 + w).sqrt(), full * size * (w / (1.0 + w)).sqrt());
            let ((mut t, mut h), (t1, h1)) = (mix(self.windy), mix(windy));
            let (dt, dh, lean) = ((t1 - t) / n, (h1 - h) / n, 0.35 / size);
            let mut e = p.even;
            p.even = ((p.cup[0] + 1e-7) / (p.cup[1] + 1e-7)).sqrt().min(3.0);
            let de = (p.even - e) / n;
            for (j, x) in p.tube.heard[..c.n].iter().enumerate() {
                g += dg;
                a += da;
                m += dm;
                p.dc += 0.0016 * (x - p.dc);
                p.cover[0] += a * (x - p.dc - p.cover[0]);
                p.cover[1] += a * (p.cover[0] - p.cover[1]);
                let mut y = p.cover[1];
                p.tone += slow * (y * y - p.tone);
                if h > 0.0 || h1 > 0.0 {
                    // A little stronger on one side of the wave.
                    p.hush[0] += top * (p.wind.bipolar() - p.hush[0]);
                    p.hush[1] += top * (p.hush[0] - p.hush[1]);
                    p.hush[2] += bottom * (p.hush[1] - p.hush[2]);
                    t += dt;
                    h += dh;
                    y = y * t + (p.hush[1] - p.hush[2]) * h * (0.9 + y * lean).clamp(0.3, 1.5);
                }
                if mute > 0.0 || was > 0.0 {
                    let cup = y + (1.6 * p.mute.tick(y) - y) * (m * 4.0).min(1.0);
                    // The cup rings where it is tuned to. It changes the colour of the horn, not how loud it is.
                    p.cup[0] += slow * (y * y - p.cup[0]);
                    p.cup[1] += slow * (cup * cup - p.cup[1]);
                    e += de;
                    y = cup * e;
                }
                l[j] += y * g * gl * p.sway;
                r[j] += y * g * gr * p.sway;
            }
        }
        (self.gain, self.loud, self.dull, self.muted, self.windy) = (gain, loud, dull, mute, windy);
    }
    /// One period of the pressure at the mouth, for the picture.
    pub fn show(&self, viz: &Viz) {
        for i in 0..SHOWN {
            viz.set_curve(0, i, self.players[0].tube.period(i as f32 / SHOWN as f32));
        }
    }
    pub fn kind(&self) -> usize {
        self.kind as usize
    }
}
