//! Orbit: a point circles over a landscape at the speed of the note, and its height is the sound.

mod pool;
pub mod terrain;
mod view;

use ct_core::*;
use ct_dsp::reverb::Plate;
use ct_dsp::synth::{Adsr, StartKind, VoiceEvent};
use ct_dsp::util::{DcBlock, fast_tanh, midi_to_hz, sin_turns};
use ct_ui::Plugin;
use pool::{Pool, VOICES};
use std::sync::LazyLock;
use terrain::{DETAIL, LEVELS, Terrain, terrains};

params! {
    TERRAIN = P::choice("terrain", "Terrain", terrain::NAMES, 0).desc("The landscape. Hills are round and vocal, Dunes and Terraces reedy, Ripples and Peaks bell-like, Ridges, Canyon and Moor rough.");
    SIZE = P::skew("size", "Orbit size", 0.01, 0.5, 0.17, 0.24).unit(Unit::Percent).desc("How far the orbit reaches, as a share of the landscape. A small one is nearly a sine, a large one crosses more hills and sounds brighter.");
    LOOPS = P::pct("loops", "Loops", 0.22).desc("Folds the orbit into petals. Each petal crosses the land again in the same note, which adds a hollow or nasal ring.");
    ERODE = P::pct("erosion", "Erosion", 0.3).desc("Wears the landscape down. This is the tone control: all the way up leaves a soft, almost pure note.");
    EAST = P::pct("east", "West to east", 0.36).desc("Where the orbit is centred. The same as dragging its centre sideways. Every place has its own colour.");
    NORTH = P::pct("north", "South to north", 0.42).desc("Where the orbit is centred. The same as dragging its centre up and down.");
    TRAVEL = P::pct("travel", "Travel", 0.28).desc("How far every note drifts over the land and back while it is held, so that its colour keeps changing.");
    RELEASE = P::skew("release", "Release", 10.0, 8000.0, 700.0, 600.0).unit(Unit::Ms).desc("How long a note takes to die away after you let go.");
    PETALS = P::int("petals", "Petals", 2, 8, 3).group("Orbit").desc("How many petals Loops folds the orbit into. High numbers ring higher.");
    STRETCH = P::pct("stretch", "Roundness", 0.7).group("Orbit").desc("From a narrow swing (0 %) to a full circle (100 %).");
    ANGLE = P::lin("angle", "Angle", 0.0, 180.0, 30.0).unit(Unit::Degrees).group("Orbit").desc("Which way the orbit leans. It matters most when Roundness is low.");
    SPIN = P::lin("spin", "Spin", -2.0, 2.0, 0.07).unit(Unit::Hz).group("Orbit").desc("Slowly turns the orbit while the note sounds. Slow is a shimmer, a few turns per second a wobble.");
    TRAVEL_S = P::skew("travel_time", "Travel time", 200.0, 40_000.0, 5000.0, 9000.0).unit(Unit::Ms).group("Orbit").desc("How long one trip over the land and back takes.");
    ATTACK = P::skew("attack", "Attack", 1.0, 4000.0, 120.0, 6.0).unit(Unit::Ms).group("Envelope").desc("How long a note takes to reach full level.");
    DECAY = P::skew("decay", "Decay", 20.0, 8000.0, 900.0, 1500.0).unit(Unit::Ms).group("Envelope").desc("How long a held note takes to settle to its sustain level. Fall settles in under half that time.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.62).group("Envelope").desc("Level of a held note after the decay. Zero makes plucks.");
    FALL = P::lin("fall", "Fall", -2.0, 2.0, 0.75).group("Envelope").desc("Notes start on a wider orbit and fall inwards, a bright attack that mellows. Negative values start small and climb.");
    PRESS_TO = P::choice("press_to", "Press to", &["Size", "Loops", "Vibrato", "Swell", "North"], 0).group("Touch").desc("What pushing harder on a held pad does. Size throws that note's orbit wider, and sharpens the land under it, which makes it brighter.");
    PRESS = P::bipolar("press", "Press depth", 0.55).group("Touch").desc("How strongly pressure acts. Negative values turn it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["East", "Loops", "Erosion", "Size"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE). East moves the note over the land.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.45).group("Touch").desc("How strongly the finger's position acts.");
    VEL = P::pct("velocity", "Velocity", 0.6).group("Touch").desc("How much playing harder makes notes louder, their orbits wider and the land sharper.");
    VMODE = P::choice("voices", "Voices", &["Poly", "Mono", "Legato"], 0).group("Voice").desc("Poly plays eight notes. Mono plays one and restarts it. Legato slides between overlapping notes without a new attack.");
    GLIDE = P::skew("glide", "Glide", 0.0, 2000.0, 150.0, 0.0).unit(Unit::Ms).group("Voice").desc("Time to slide from the last note to the next.");
    SPACE = P::pct("space", "Space", 0.24).group("Voice").desc("A built-in plate reverb. Turn it off if you use one of your own.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Voice").desc("Output level, to match this sound to the rest of the song.");
    BODY = P::pct("body", "Body", 0.2).group("Tone").desc("Mixes in a pure tone at the played note. It keeps wild orbits in tune to the ear and gives bass weight.");
    WIDTH = P::pct("width", "Width", 0.4).group("Tone").desc("Gives each ear its own orbit, a little apart and a few cents off. Zero is mono.");
}

/// Slots: six per voice (east, north, size, loops, angle, level), then these.
pub const PER_VOICE: usize = 6;
pub const SOUNDING: usize = 48;
pub const NEWEST: usize = 49;
pub const NEWEST_SIZE: usize = 50;
pub const HARMONICS: usize = 51;

/// The path of one cycle. Sound and picture both use it.
#[derive(Clone, Copy, Default)]
pub struct Path {
    pub centre: [f32; 2],
    /// Turns the unit figure into tile coordinates: size, roundness and angle in one matrix.
    m: [f32; 4],
    loops: f32,
}
impl Path {
    pub fn new(centre: [f32; 2], size: f32, round: f32, angle: f32, loops: f32) -> Self {
        let (s, c) = (sin_turns(angle), sin_turns(angle + 0.25));
        let round = 0.06 + 0.94 * round;
        // Two circles turning against each other, together never wider than one.
        let k = size / (1.0 + loops);
        Self { centre, m: [c * k, -s * k * round, s * k, c * k * round], loops }
    }
    /// `a` = (cos, sin) of the phase, `b` = the same of the phase times petals less one.
    #[inline]
    fn place(&self, a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
        let (u, v) = (a[0] + self.loops * b[0], a[1] - self.loops * b[1]);
        [self.centre[0] + self.m[0] * u + self.m[1] * v, self.centre[1] + self.m[2] * u + self.m[3] * v]
    }
    /// Place at `phase` in turns.
    pub fn at(&self, phase: f32, petals: i32) -> [f32; 2] {
        let q = phase * (petals - 1) as f32;
        self.place([sin_turns(phase + 0.25), sin_turns(phase)], [sin_turns(q + 0.25), sin_turns(q)])
    }
    fn towards(&self, to: &Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            centre: [mix(self.centre[0], to.centre[0]), mix(self.centre[1], to.centre[1])],
            m: std::array::from_fn(|k| mix(self.m[k], to.m[k])),
            loops: mix(self.loops, to.loops),
        }
    }
    /// Mean and deviation of the heights along the path, and the cosine and sine parts of the
    /// played note in them, from 24 places.
    pub fn survey(&self, land: &Terrain, petals: i32, level: f32) -> Survey {
        self.survey_of(petals, |p| land.at(p[0], p[1], level))
    }
    fn survey_of(&self, petals: i32, height: impl Fn([f32; 2]) -> f32) -> Survey {
        let (mut sum, mut sq, mut c, mut s) = (0.0, 0.0, 0.0, 0.0);
        let turns = (petals - 1).max(0) as usize;
        for (k, a) in PLACES.iter().enumerate() {
            let z = height(self.place(*a, PLACES[k * turns % PLACES.len()]));
            sum += z;
            sq += z * z;
            c += z * a[0];
            s += z * a[1];
        }
        let mean = sum / 24.0;
        let dev = (sq / 24.0 - mean * mean).max(0.0).sqrt().max(0.004);
        Survey { mean, dev, note: [c / 12.0 / dev, s / 12.0 / dev] }
    }
}
/// Cosine and sine of 24 even steps round the circle.
static PLACES: LazyLock<[[f32; 2]; 24]> = LazyLock::new(|| std::array::from_fn(|k| [sin_turns(k as f32 / 24.0 + 0.25), sin_turns(k as f32 / 24.0)]));
pub struct Survey {
    pub mean: f32,
    pub dev: f32,
    note: [f32; 2],
}
impl Survey {
    /// The pure tone to add for `body`, in step with the land's own so that the two never cancel,
    /// and the gain that keeps the loudness of the sum at 1.
    pub fn body(&self, body: f32) -> ([f32; 2], f32) {
        let own = (self.note[0].powi(2) + self.note[1].powi(2)).sqrt();
        let k = 1.6 * body / (own + 0.05);
        // Where the land has no such tone at all, fall back to a plain sine.
        let tone = [self.note[0] * k, (self.note[1] + if own < 0.05 { 0.05 - own } else { 0.0 }) * k];
        let cross = tone[0] * self.note[0] + tone[1] * self.note[1];
        (tone, (1.0 + 0.5 * (tone[0].powi(2) + tone[1].powi(2)) + cross).max(0.1).sqrt().recip())
    }
}

/// How worn the land must be, so that the fastest stretch of the path stays below the top of the
/// band. `turns` is how fast the point moves compared with a plain circle.
pub fn wear(erosion: f32, size: f32, loops: f32, petals: i32, hz: f32, sr: f32) -> f32 {
    let speed = std::f32::consts::TAU * size * (1.0 + loops * (petals - 1) as f32) / (1.0 + loops);
    let finest = 0.24 * sr / (hz * speed).max(1e-3);
    // Two copies are blended; the margin keeps the sharper one safe too.
    ((DETAIL / finest).log2() + 0.95).max(erosion * (LEVELS - 1) as f32).min((LEVELS - 1) as f32)
}

#[derive(Clone, Copy, Default)]
struct Side {
    phase: f64,
    path: Path,
    mean: f32,
    /// How far the heights lie from `mean`: the sound is divided by it. It grows as fast as the path
    /// moves and shrinks slowly, so that a note thrown off flat ground does not keep the gain it
    /// needed there.
    reach: f32,
    even: f32,
    tone: [f32; 2],
}
struct Voice {
    side: [Side; 2],
    amp: Adsr,
    wear: f32,
    fall: f32,
    vel: f32,
    trip: f32,
    spin: f32,
    vib: f32,
    /// Orbit as it is now: east, north and the size in octaves, following the knobs smoothly.
    now: [f32; 3],
    level: f32,
    fresh: bool,
}

struct Orbit {
    sr: f32,
    pool: Pool,
    voices: [Voice; VOICES],
    lands: &'static [Terrain],
    land: usize,
    old: usize,
    swap: f32,
    petals: i32,
    fold: f32,
    newest: usize,
    plate: Plate,
    dc: [DcBlock; 2],
    idle: f32,
}

const PLATE_S: f32 = 2.4;

impl Orbit {
    fn new() -> Self {
        LazyLock::force(&PLACES);
        Self {
            sr: 48_000.0,
            pool: Pool::new(),
            voices: std::array::from_fn(|_| Voice {
                side: [Side::default(); 2],
                amp: Adsr::new(),
                wear: 0.0,
                fall: 0.0,
                vel: 0.0,
                trip: 0.0,
                spin: 0.0,
                vib: 0.0,
                now: [0.0; 3],
                level: 0.0,
                fresh: true,
            }),
            lands: terrains(),
            land: 0,
            old: 0,
            swap: 1.0,
            petals: 3,
            fold: 0.0,
            newest: 0,
            plate: Plate::new(),
            dc: [DcBlock::new(), DcBlock::new()],
            idle: f32::MAX,
        }
    }
}

/// Heights up to four deviations pass as they are. What lies beyond can only be a cliff crossed
/// within one chunk, and is rounded off below six.
#[inline]
fn within_reach(x: f32) -> f32 {
    let over = x.abs() - 4.0;
    if over <= 0.0 { x } else { (4.0 + 2.0 * fast_tanh(0.5 * over)).copysign(x) }
}
/// Multiply two complex numbers.
#[inline]
fn turn(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
#[inline]
fn unit(turns: f64) -> [f32; 2] {
    let p = (turns - turns.floor()) as f32;
    [sin_turns(p + 0.25), sin_turns(p)]
}

impl Processor for Orbit {
    fn prepare(&mut self, sr: f32) {
        *self = Self::new();
        self.sr = sr;
        self.pool.prepare(sr);
        self.voices.iter_mut().for_each(|v| v.amp.prepare(sr));
        self.dc.iter_mut().for_each(|d| d.prepare(sr));
        self.plate.prepare(sr);
        self.plate.set(PLATE_S, 18.0, 8500.0, 4000.0, 0.5);
    }
    fn reset(&mut self) {
        self.pool.prepare(self.sr);
        self.voices.iter_mut().for_each(|v| v.amp.reset());
        self.dc.iter_mut().for_each(|d| d.reset());
        self.plate.reset();
        (self.idle, self.swap, self.fold, self.petals, self.land) = (f32::MAX, 1.0, 0.0, 3, 0);
    }
    fn tail(&self) -> f32 {
        10.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, self.sr);
        let secs = n as f32 / sr;
        self.pool.set_mode(c.choice(VMODE), c.get(GLIDE));
        let (voices, newest) = (&mut self.voices, &mut self.newest);
        self.pool.begin(c.notes, n, sr, |e| match e {
            VoiceEvent::Start { voice, velocity, kind, .. } => {
                let v = &mut voices[voice];
                *newest = voice;
                if kind == StartKind::Legato {
                    return;
                }
                if kind == StartKind::Fresh {
                    v.side.iter_mut().for_each(|s| s.phase = 0.0);
                    v.amp.reset();
                    (v.fresh, v.trip, v.spin, v.vib) = (true, 0.0, 0.0, 0.0);
                }
                (v.vel, v.fall) = (velocity, 1.0);
                v.amp.trigger();
            }
            VoiceEvent::Release { voice } => voices[voice].amp.release(),
        });
        if self.swap >= 1.0 {
            self.old = self.land;
            self.land = c.choice(TERRAIN).min(self.lands.len() - 1);
            if self.old != self.land {
                self.swap = 0.0;
            }
        }
        let swap = (self.swap, (self.swap + secs / 0.03).min(1.0));
        self.swap = swap.1;
        let (land, old) = (&self.lands[self.land], &self.lands[self.old]);

        let to = |i: usize, k: usize, v: f32| if c.choice(i) == k { v } else { 0.0 };
        let ease = |ms: f32| 1.0 - (-1000.0 * secs / ms).exp();
        let (settle, even_out, fall) = (ease(8.0), ease(2.0), (-6.9 * 1000.0 * secs / (0.4 * c.get(DECAY))).exp());
        let release = if self.pool.choke { 12.0 } else { c.get(RELEASE) };
        // A new number of petals would tear the path, so the loops close first and open again.
        let same = self.petals == c.int(PETALS);
        self.fold = (self.fold + if same { secs } else { -secs } / 0.012).clamp(0.0, 1.0);
        if self.fold <= 0.0 {
            self.petals = c.int(PETALS);
        }
        let (petals, fold) = (self.petals, self.fold);
        let (round, width, body) = (c.get(STRETCH), c.get(WIDTH), c.get(BODY));
        let mut sounding = 0;

        for (i, v) in self.voices.iter_mut().enumerate() {
            let slot = i * PER_VOICE;
            if !self.pool.va.is_active(i) {
                c.viz.set(slot + 5, 0.0);
                continue;
            }
            sounding += 1;
            let f = self.pool.finger[i];
            let (press, slide) = (f.pressure * c.get(PRESS), f.slide * c.get(SLIDE));
            let shake = 0.6 * to(PRESS_TO, 2, press.abs()) + 0.35 * self.pool.touch.wheel;
            v.vib = (v.vib + 5.4 * secs).fract();
            let pitch = self.pool.pitch[i] + shake * sin_turns(v.vib);
            let hz = midi_to_hz(pitch).min(0.45 * sr);

            // Where this note's orbit is now.
            v.fall *= fall;
            v.trip = (v.trip + 1000.0 * secs / c.get(TRAVEL_S)).fract();
            v.spin = (v.spin + c.get(SPIN) * secs).rem_euclid(1.0);
            let hard = c.get(VEL) * (v.vel - 0.8);
            let grow = c.get(FALL) * v.fall + 1.9 * hard + 3.2 * (to(PRESS_TO, 0, press) + to(SLIDE_TO, 3, slide));
            // Higher notes take smaller orbits, as higher strings are thinner.
            let size = (c.get(SIZE) * (grow - (pitch - 60.0) / 12.0 * 0.3).exp2()).clamp(0.004, 0.75);
            let loops = (c.get(LOOPS) + to(PRESS_TO, 1, press) + to(SLIDE_TO, 1, slide)).clamp(0.0, 1.0) * fold;
            // Playing harder also uncovers the finer detail of the land.
            let wide = to(PRESS_TO, 0, press) + to(SLIDE_TO, 3, slide);
            let erosion = (c.get(ERODE) - to(SLIDE_TO, 2, slide) - 0.45 * wide - 0.5 * hard).clamp(0.0, 1.0);
            let away = trip(v.trip, c.get(TRAVEL));
            let centre = [c.get(EAST) + away[0] + to(SLIDE_TO, 0, slide), c.get(NORTH) + away[1] + to(PRESS_TO, 4, press)];
            let want = [centre[0], centre[1], size.log2()];
            let pace = if v.fresh { 1.0 } else { settle };
            v.now = std::array::from_fn(|k| v.now[k] + (want[k] - v.now[k]) * pace);
            let (centre, size) = ([v.now[0], v.now[1]], v.now[2].exp2());
            let angle = c.get(ANGLE) / 360.0 + v.spin;
            let wear = wear(erosion, size, loops, petals, hz, sr);

            let mut swell = 1.0;
            if c.choice(PRESS_TO) == 3 {
                let d = c.get(PRESS).abs();
                let p = if c.get(PRESS) < 0.0 { 1.0 - f.pressure } else { f.pressure };
                // Never quite silent, so that an unpressed note can be found.
                swell = 1.0 - d + d * (0.05 + p.powf(1.4) * 1.25);
            }
            let level = (1.0 + 1.25 * hard).max(0.05) * swell;
            v.amp.set(c.get(ATTACK), c.get(DECAY), c.get(SUSTAIN), release);

            let first = std::mem::replace(&mut v.fresh, false);
            if first {
                (v.wear, v.level) = (wear, level);
            }
            let (wear0, level0) = (v.wear, v.level);
            (v.wear, v.level) = (wear, level);
            // The envelope once, shared by both sides.
            let (fade0, fade1) = self.pool.fade[i];
            let step = 1.0 / n as f32;
            let mut amp = [0.0f32; 32];
            for (j, a) in amp[..n].iter_mut().enumerate() {
                let t = (j + 1) as f32 * step;
                *a = v.amp.tick() * (level0 + (level - level0) * t) * (fade0 + (fade1 - fade0) * t) * 0.13;
            }
            // Without width both ears hear the same orbit, so one is enough.
            let sides = if width < 1e-3 && !first && v.side[0].phase == v.side[1].phase { 1 } else { 2 };
            for (k, s) in v.side.iter_mut().enumerate().take(sides) {
                let lean = if k == 0 { 1.0 } else { -1.0 };
                let mut path = Path::new(centre, size, round, angle, loops);
                path.centre[0] += lean * width * 0.035;
                path.centre[1] -= lean * width * 0.02;
                // Even out the level and take away the mean height, or every hill would thump.
                let look = if swap.1 >= 1.0 {
                    path.survey(land, petals, wear)
                } else {
                    // Two terrains at once: what counts is the ground between them.
                    path.survey_of(petals, |p| {
                        let was = old.at(p[0], p[1], wear);
                        was + (land.at(p[0], p[1], wear) - was) * swap.1
                    })
                };
                let (tone, even) = look.body(body);
                let tone = tone.map(|t| t * even);
                if first {
                    (s.path, s.mean, s.reach, s.even, s.tone) = (path, look.mean, look.dev, even, tone);
                }
                let from = *s;
                s.path = path;
                s.mean += (look.mean - s.mean) * even_out;
                s.even += (even - s.even) * even_out;
                for k in 0..2 {
                    s.tone[k] += (tone[k] - s.tone[k]) * even_out;
                }
                // The mean follows with a delay, and that delay is part of the distance.
                let reach = (look.dev * look.dev + (look.mean - s.mean).powi(2)).sqrt();
                s.reach = if reach > s.reach { reach } else { s.reach + (reach - s.reach) * even_out };
                let inc = hz as f64 * (1.0 + lean as f64 * width as f64 * 0.0026) / sr as f64;
                let q = (petals - 1) as f64;
                let (mut a, mut b) = (unit(s.phase), unit(s.phase * q));
                let (da, db) = (unit(inc), unit(inc * q));
                s.phase = (s.phase + inc * n as f64).fract();
                let mut buf = [0.0f32; 32];
                for (j, (o, amp)) in buf[..n].iter_mut().zip(&amp).enumerate() {
                    let t = (j + 1) as f32 * step;
                    let mix = |a: f32, b: f32| a + (b - a) * t;
                    let p = from.path.towards(&s.path, t).place(a, b);
                    let w = mix(wear0, wear);
                    let mut z = land.at(p[0], p[1], w);
                    if swap.0 < 1.0 {
                        let was = old.at(p[0], p[1], w);
                        z = was + (z - was) * (swap.0 + (swap.1 - swap.0) * t);
                    }
                    let z = within_reach((z - mix(from.mean, s.mean)) / mix(from.reach, s.reach)) * mix(from.even, s.even);
                    *o = (z + mix(from.tone[0], s.tone[0]) * a[0] + mix(from.tone[1], s.tone[1]) * a[1]) * amp;
                    a = turn(a, da);
                    b = turn(b, db);
                }
                if k == 0 {
                    l.iter_mut().zip(&buf).for_each(|(l, x)| *l += x);
                }
                if k == 1 || sides == 1 {
                    r.iter_mut().zip(&buf).for_each(|(r, x)| *r += x);
                }
            }
            if sides == 1 {
                v.side[1] = v.side[0];
            }
            for (k, x) in [centre[0].rem_euclid(1.0), centre[1].rem_euclid(1.0), size, loops, angle.fract(), v.amp.level() * level].into_iter().enumerate() {
                c.viz.set(slot + k, x);
            }
            if !v.amp.is_active() {
                self.pool.finished(i);
            }
            if i == self.newest {
                c.viz.set(NEWEST_SIZE, size);
                let speed = (1.0 + loops * (petals - 1) as f32) / (1.0 + loops);
                c.viz.set(HARMONICS, std::f32::consts::TAU * size * speed * DETAIL / v.wear.exp2());
            }
        }
        c.viz.set(SOUNDING, sounding as f32);
        c.viz.set(NEWEST, self.newest as f32);

        self.idle = if sounding > 0 { 0.0 } else { self.idle + secs };
        let (mut level, mut space) = (c.ramp_db(LEVEL), c.ramp(SPACE));
        let ringing = self.idle < 2.0 * PLATE_S;
        for (l, r) in l.iter_mut().zip(r) {
            let (g, wet) = (level.tick(), space.tick());
            let (x, y) = if ringing { (self.dc[0].tick(*l), self.dc[1].tick(*r)) } else { (0.0, 0.0) };
            let (a, b) = if ringing { self.plate.tick(x, y) } else { (0.0, 0.0) };
            *l = (x + a * wet * 0.9) * g;
            *r = (y + b * wet * 0.9) * g;
        }
    }
}

/// How far from home a note has drifted after the share `t` of its trip: a figure of eight, so it
/// passes home twice.
pub fn trip(t: f32, far: f32) -> [f32; 2] {
    [far * 0.5 * sin_turns(t), far * 0.3 * sin_turns(2.0 * t)]
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "orbit",
        name: "Orbit",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Circles over a landscape and plays its height",
        guide: "Use Orbit for tones that are neither analogue nor sampled: vocal pads, glassy keys, growling basses that change with touch. A point circles over a drawn landscape once per cycle of the note, and the height below it is the wave. Pick a Terrain, then set Orbit size: 5 % is nearly a sine, 20 % is full, above 35 % is bright and complex. Loops folds the orbit into petals and adds ring. Erosion is the tone control: raise it when a sound is harsh. West to east and South to north choose the place; there is no rule, so try a few. Travel and Spin keep a held note alive. For bass raise Body and keep Orbit size under 15 %. For plucks set Sustain to 0 and Fall to 1.5. Pressure throws the held note's orbit wider and brighter. Eight voices.",
        params: PARAMS,
        presets: &[
            Preset { name: "Valley choir", desc: "Slow vocal pad that drifts over soft hills", values: &[("terrain", 0.0), ("size", 0.26), ("loops", 0.35), ("erosion", 0.05), ("east", 0.55), ("north", 0.35), ("travel", 0.5), ("travel_time", 14_000.0), ("release", 2400.0), ("attack", 700.0), ("sustain", 0.9), ("fall", -0.6), ("spin", 0.05), ("width", 0.8), ("space", 0.42)] },
            Preset { name: "Glass marbles", desc: "Clear struck keys with a ringing edge that fades first", values: &[("terrain", 5.0), ("size", 0.13), ("loops", 0.55), ("petals", 5.0), ("erosion", 0.1), ("east", 0.3), ("north", 0.62), ("travel", 0.06), ("release", 1300.0), ("attack", 1.0), ("decay", 2600.0), ("sustain", 0.0), ("fall", 1.3), ("body", 0.5), ("spin", 0.0), ("space", 0.34)] },
            Preset { name: "Rope bass", desc: "Deep mono bass; pressing widens the swing until it growls", values: &[("terrain", 1.0), ("size", 0.12), ("loops", 0.1), ("stretch", 0.25), ("erosion", 0.2), ("east", 0.2), ("north", 0.5), ("travel", 0.05), ("body", 0.75), ("voices", 2.0), ("glide", 60.0), ("attack", 1.5), ("decay", 700.0), ("sustain", 0.75), ("fall", 1.2), ("release", 110.0), ("press", 0.8), ("width", 0.15), ("space", 0.0), ("level", 3.0)] },
            Preset { name: "Breath over dunes", desc: "Distant until you lean in; slide for colour", values: &[("terrain", 1.0), ("size", 0.2), ("loops", 0.25), ("erosion", 0.25), ("east", 0.55), ("north", 0.2), ("travel", 0.2), ("press_to", 3.0), ("press", 0.8), ("slide_to", 1.0), ("slide", 0.6), ("attack", 25.0), ("sustain", 1.0), ("fall", 0.0), ("release", 900.0), ("width", 0.6), ("space", 0.38), ("level", -2.0)] },
            Preset { name: "Copper lead", desc: "Nasal, singing mono lead with glide and vibrato on pressure", values: &[("terrain", 4.0), ("size", 0.24), ("loops", 0.42), ("petals", 4.0), ("erosion", 0.18), ("east", 0.44), ("north", 0.7), ("travel", 0.1), ("voices", 2.0), ("glide", 90.0), ("press_to", 2.0), ("press", 0.45), ("attack", 8.0), ("sustain", 0.9), ("release", 220.0), ("body", 0.2), ("space", 0.26)] },
            Preset { name: "Wobbling plate", desc: "Orbit turns three times in two seconds, for uneasy chords", values: &[("terrain", 2.0), ("size", 0.18), ("loops", 0.3), ("petals", 2.0), ("stretch", 0.1), ("spin", 1.5), ("erosion", 0.15), ("east", 0.6), ("north", 0.52), ("travel", 0.25), ("travel_time", 6000.0), ("attack", 40.0), ("sustain", 0.85), ("fall", 0.3), ("release", 900.0), ("width", 0.7)] },
            Preset { name: "Moor storm", desc: "Wide orbits over rough land: loud, torn and never the same twice", values: &[("terrain", 7.0), ("size", 0.42), ("loops", 0.7), ("petals", 6.0), ("erosion", 0.0), ("east", 0.5), ("north", 0.3), ("travel", 0.9), ("travel_time", 3500.0), ("spin", 0.35), ("attack", 20.0), ("sustain", 0.9), ("fall", 0.0), ("release", 500.0), ("body", 0.15), ("width", 1.0), ("level", -2.0), ("press_to", 1.0)] },
            Preset { name: "Lamp keys", desc: "Warm, round electric keys that brighten with velocity", values: &[("terrain", 0.0), ("size", 0.11), ("loops", 0.12), ("erosion", 0.15), ("east", 0.18), ("north", 0.75), ("travel", 0.05), ("attack", 1.5), ("decay", 2200.0), ("sustain", 0.2), ("fall", 1.1), ("release", 320.0), ("velocity", 0.95), ("body", 0.55), ("width", 0.35), ("space", 0.16)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: SOUNDING, id: "voices", unit: "", desc: "Notes sounding now, 0 to 8." },
            MeterSpec { slot: NEWEST_SIZE, id: "orbit_size", unit: "", desc: "Reach of the newest note's orbit as a share of the landscape, with velocity and pressure." },
            MeterSpec { slot: HARMONICS, id: "harmonics", unit: "", desc: "Roughly how many harmonics the newest note has: under 5 is mellow, above 40 is harsh." },
        ],
        sidechain: false,
        new: || Box::new(Orbit::new()),
    },
    hero: view::hero,
    hero_params: &[],
};
