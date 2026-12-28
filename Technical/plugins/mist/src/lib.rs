//! Mist: a granular instrument that makes its own recordings.

use ct_core::*;
use ct_dsp::reverb::{Decay, Diffuser, Fdn8};
use ct_dsp::util::{Rng, fast_tanh, midi_to_hz, semitones_to_ratio, sin_turns};
use ct_ui::Plugin;

mod picture;
pub mod sources;
mod voices;
use sources::{Bank, LEN, RATE, bank};
use voices::{State, Voices};

params! {
    SOURCE = P::choice("source", "Source", sources::NAMES, 0).desc("The recording the grains are cut from. Strings and Choir are lush, Glass and Bells are clear, Reeds are plain and steady, Air is mostly breath.");
    POSITION = P::pct("position", "Position", 0.45).desc("Where in the recording grains are read. Every source changes along the way, as the words under the picture say: mostly from dark and plain to bright and complex.");
    SIZE = P::skew("size", "Grain size", 15.0, 900.0, 180.0, 230.0).unit(Unit::Ms).desc("Length of each grain. Below 50 ms it buzzes and sputters, above 200 ms it flows.");
    DENSITY = P::skew("density", "Density", 1.0, 80.0, 16.0, 24.0).unit(Unit::Hz).desc("Grains started per second for each note. Few give separate drops of sound, many give a smooth cloud. Fullness changes more than loudness.");
    SPARKLE = P::pct("sparkle", "Sparkle", 0.12).desc("Share of grains that jump to another interval, an octave up unless you choose otherwise. A little adds air, a lot becomes a shimmer.");
    SHAPE = P::bipolar("shape", "Grain shape", 0.0).desc("Left: grains swell and stop short, like tape backwards. Middle: soft on both sides. Right: grains are plucked and die away.");
    TONE = P::hz("tone", "Tone", 150.0, 18_000.0, 4_500.0).desc("Low-pass over the cloud. Harder playing and pressure open it further.");
    SPACE = P::pct("space", "Space", 0.35).desc("Amount of the built-in reverb. Zero is dry and close.");

    SPRAY = P::pct("spray", "Spray", 0.18).group("Cloud").desc("How far apart in the recording neighbouring grains are read. Zero keeps rereading one spot, which sounds frozen and slightly robotic.");
    WANDER = P::pct("wander", "Wander", 0.3).group("Cloud").desc("Lets each note drift slowly along the recording on its own, so that held chords keep changing.");
    DETUNE = P::lin("detune", "Detune", 0.0, 100.0, 7.0).unit(Unit::Cents).group("Cloud").desc("Random mistuning of each grain. 5 to 15 cents is a section of players, 50 and more is seasick.");
    INTERVAL = P::choice("interval", "Sparkle to", &["Octave", "Two octaves", "Fifth", "Fifth and octave", "Octave below"], 0).group("Cloud").desc("Where the Sparkle grains jump to.");
    REVERSE = P::pct("reverse", "Reverse", 0.2).group("Cloud").desc("Share of grains that play backwards. Most audible with long grains and plucked shapes.");
    WIDTH = P::pct("width", "Width", 0.8).group("Cloud").desc("How far grains are thrown left and right.");
    TIMING = P::choice("timing", "Timing", &["Free", "1/4", "1/8", "1/8 triplet", "1/16", "1/16 triplet", "1/32"], 0).group("Cloud").desc("Free scatters grains at the rate set by Density. A note value starts them on the song's grid instead, for pulses that stay in time.");

    ATTACK = P::skew("attack", "Attack", 3.0, 5_000.0, 300.0, 60.0).unit(Unit::Ms).group("Note").desc("How long a note takes to arrive. Softer notes take a little longer.");
    RELEASE = P::skew("release", "Release", 20.0, 12_000.0, 1_200.0, 900.0).unit(Unit::Ms).group("Note").desc("How long the cloud keeps going after you let go.");
    BODY = P::pct("body", "Body", 0.25).group("Note").desc("A plain steady tone under the cloud. It holds the pitch when grains get few, short or wild.");
    VEL = P::pct("velocity", "Velocity", 0.6).group("Note").desc("How much playing softer makes notes quieter, darker and slower.");

    DECAY = P::skew("space_decay", "Space decay", 0.4, 20.0, 4.0, 4.5).unit(Unit::Sec).group("Output").desc("How long the reverb rings, to 60 dB down.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -8.0).group("Output").desc("Output level. A chord of four at full velocity stays below full scale at the default.");

    PRESS_TO = P::choice("press_to", "Press to", &["Bloom", "Swell", "Position", "Vibrato"], 0).group("Touch").desc("What pushing harder on a held pad does. Bloom makes the cloud brighter, denser and more sparkling. Swell makes notes start quiet and lets pressure bring them in: all but silent at a depth of 100 %, playable without pressure at 80 %.");
    PRESS = P::bipolar("press", "Press depth", 0.6).group("Touch").desc("How strongly pressure acts. Negative values turn it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Position", "Grain size", "Tone", "Sparkle"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
}

const VOICES: usize = 8;
const GRAINS: usize = 128;
/// Seconds of silence after which the room stops computing; far longer than any path through it.
const REST: f32 = 1.0;
/// Most grains one note may have sounding at once.
const OVERLAP: f32 = (GRAINS / VOICES) as f32 - 2.0;
/// Quarter notes between grains for each Timing after Free.
const GRID: [f64; 6] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];

/// Samples of a recording that one chunk of one grain can touch, a little over four per sample played.
const NEAR: usize = 5 * CHUNK;

/// Sine of `x` turns. The series is that of ct-dsp's `sin_turns`; the rounding is done by adding and
/// taking away a large number, because calling `round` would keep a loop from working four at a time.
#[inline(always)]
fn sine(x: f32) -> f32 {
    const BIG: f32 = 12_582_912.0;
    let t = x - ((x + BIG) - BIG);
    let u = (0.25 - (t.abs() - 0.25).abs()) * std::f32::consts::TAU;
    let q = u * u;
    let y = u * (1.0 + q * (-1.0 / 6.0 + q * (1.0 / 120.0 + q * (-1.0 / 5040.0 + q * (1.0 / 362_880.0 - q * (1.0 / 39_916_800.0))))));
    y.copysign(t)
}

/// Low-pass for both sides: ct-dsp's `Svf` with the two channels side by side.
#[derive(Clone, Copy, Default)]
struct Tone {
    a: [f64; 2],
    b: [f64; 2],
}
impl Tone {
    fn run(&mut self, hz: f32, q: f32, sr: f32, x: &mut [f32], y: &mut [f32]) {
        let g = (std::f64::consts::PI * hz as f64 / sr as f64).tan();
        let a1 = 1.0 / (1.0 + g * (g + 1.0 / q as f64));
        let (a2, a3) = (g * a1, g * g * a1);
        for (x, y) in x.iter_mut().zip(y) {
            let v = [*x as f64, *y as f64];
            let mut out = [0.0; 2];
            for s in 0..2 {
                let v3 = v[s] - self.b[s];
                let v1 = a1 * self.a[s] + a2 * v3;
                out[s] = self.b[s] + a2 * self.a[s] + a3 * v3;
                self.a[s] = 2.0 * v1 - self.a[s];
                self.b[s] = 2.0 * out[s] - self.b[s];
            }
            (*x, *y) = (out[0] as f32, out[1] as f32);
        }
    }
}

/// Untouched up to full scale, then rounded off; never above +4 dBFS. Ten fingers pressed to the
/// bottom add up to more than any single preset can be tuned for.
#[inline]
fn ceiling(x: f32) -> f32 {
    if x.abs() <= 1.0 { x } else { x.signum() * (1.0 + 0.58 * fast_tanh((x.abs() - 1.0) / 0.58)) }
}

/// Height of a grain at `t` in 0..=1 of its life. `shape` moves the top from the end to the start.
pub fn window(t: f32, shape: f32) -> f32 {
    let rise = if shape < 0.0 { 0.5 - 0.47 * shape } else { 0.5 - 0.485 * shape };
    let t = t.clamp(0.0, 1.0);
    let (x, tail) = if t < rise { (t / rise, shape < 0.0) } else { ((1.0 - t) / (1.0 - rise), shape > 0.0) };
    let s = sin_turns(x * 0.25);
    let w = s * s;
    // The long side of a lopsided grain falls away like something struck.
    if tail { w * (1.0 + shape.abs() * (w - 1.0)) } else { w }
}

#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    voice: u8,
    root: u8,
    source: u8,
    /// Direction, 1 or -1.
    dir: f32,
    pos: f64,
    /// Pitch against the voice.
    tune: f32,
    age: f32,
    step: f32,
    shape: f32,
    left: f32,
    right: f32,
    height: f32,
}

struct Voice {
    finger: Finger,
    /// 0..=1, and the same rounded off, so that notes swell instead of leaping.
    env: f32,
    round: f32,
    vel: f32,
    /// Gain at the end of the last chunk.
    gain: f32,
    /// Samples until the next grain.
    until: f32,
    /// Slow clock, in turns, and a different start for each voice.
    clock: f32,
    vibrato: f32,
    body: f32,
    body_gain: f32,
    filter: Tone,
    hz: f32,
    place: f32,
}

struct Mist {
    sr: f32,
    bank: &'static Bank,
    voices: Voices<VOICES>,
    voice: [Voice; VOICES],
    grains: [Grain; GRAINS],
    touch: Touch,
    rng: Rng,
    /// Last grid step, for Timing.
    step: i64,
    smear: [Diffuser; 2],
    room: Fdn8,
    /// Seconds in which nothing went in or came out. The room rests after one.
    still: f32,
    last: usize,
    frames: u32,
}

impl Mist {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            bank: bank(),
            voices: Voices::new(),
            voice: std::array::from_fn(|i| Voice {
                finger: Finger::default(),
                env: 0.0,
                round: 0.0,
                vel: 0.0,
                gain: 0.0,
                until: 0.0,
                clock: i as f32 * 3.71,
                vibrato: i as f32 * 0.13,
                body: 0.0,
                body_gain: 0.0,
                filter: Tone::default(),
                hz: 0.0,
                place: 0.0,
            }),
            grains: [Grain::default(); GRAINS],
            touch: Touch::default(),
            rng: Rng::new(0x6d69_7374),
            step: i64::MIN,
            smear: [Diffuser::new(), Diffuser::new()],
            room: Fdn8::new(),
            still: REST,
            last: 0,
            frames: 0,
        }
    }
}

/// What one voice's grains look like during this chunk.
struct Cloud {
    source: usize,
    place: f32,
    spray: f32,
    size: f32,
    sparkle: f32,
    interval: usize,
    detune: f32,
    reverse: f32,
    width: f32,
    shape: f32,
    level: f32,
}

impl Mist {
    fn spawn(&mut self, v: usize, c: &Cloud, age: f32) {
        let Some(slot) = self.grains.iter().position(|g| !g.on) else { return };
        let r = &mut self.rng;
        let (scatter, tune, jump, which, back, pan) = (r.bipolar(), r.bipolar(), r.uniform(), r.uniform(), r.uniform(), r.bipolar());
        let mut semis = 0.0;
        let mut level = c.level;
        if jump < c.sparkle {
            semis += match c.interval {
                0 => 12.0,
                1 => 24.0,
                2 => 7.0,
                3 => [7.0, 12.0, 19.0][(which * 2.99) as usize],
                _ => -12.0,
            };
            level *= 0.75;
        }
        let interval = semitones_to_ratio(semis);
        let tune = interval * semitones_to_ratio(c.detune * 0.01 * tune);
        let (root, rate) = self.bank.pick(self.voice[v].hz * tune);
        let travel = (c.size * self.sr * rate * RATE / self.sr).min(LEN as f32 * 0.9);
        let dir = if back < c.reverse { -1.0 } else { 1.0 };
        // Lining up the phase moves a grain by half a turn at most, so it needs that much room on
        // both sides; without it, grains would start beyond the ends of the recording.
        let turn = RATE / self.bank.root[root];
        let (low, high) = (8.0 + 0.5 * turn, LEN as f32 - 8.0 - 0.5 * turn - travel);
        let rest = (c.place * LEN as f32 - travel * 0.5).clamp(low, high);
        // Spray that would leave the recording is turned back into it. Grains near the ends then
        // still read different places, instead of all the first or the last one.
        let far = 0.5 * c.spray * scatter * LEN as f32;
        let from = if (low..=high).contains(&(rest + far)) { rest + far } else { (rest - far).clamp(low, high) };
        let start = from + if dir < 0.0 { travel } else { 0.0 };
        // Start in step with the note's own phase. Grains then support each other instead of
        // cancelling by chance, which is what makes most clouds of pure tones warble.
        let mut pos = (start + dir * travel * age) as f64;
        let now = self.voice[v].body * interval;
        let want = if dir > 0.0 { now } else { 0.5 - now };
        let miss = want - self.bank.phase(c.source, root, pos);
        pos += ((miss - miss.round()) * RATE / self.bank.root[root]) as f64;
        let a = (0.125 + 0.125 * pan * c.width).clamp(0.0, 0.25);
        self.grains[slot] = Grain {
            on: true,
            voice: v as u8,
            root: root as u8,
            source: c.source as u8,
            dir,
            pos,
            tune,
            age,
            step: 1.0 / (c.size * self.sr),
            shape: c.shape,
            left: level * sin_turns(0.25 - a),
            right: level * sin_turns(a),
            height: if age > 0.0 { window(age, c.shape) } else { 0.0 },
        };
    }
}

impl Processor for Mist {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.smear[0].prepare(sr, &[5.3, 8.9, 14.1]);
        self.smear[1].prepare(sr, &[6.1, 9.7, 12.7]);
        self.room.prepare(sr, 85.0);
        self.room.set_modulation(0.25);
        self.reset();
    }
    fn reset(&mut self) {
        for (i, v) in self.voice.iter_mut().enumerate() {
            (v.env, v.round, v.gain, v.until, v.body, v.body_gain) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            (v.clock, v.vibrato) = (i as f32 * 3.71, i as f32 * 0.13);
            v.filter = Tone::default();
        }
        self.voices = Voices::new();
        self.grains = [Grain::default(); GRAINS];
        self.touch.reset();
        self.rng = Rng::new(0x6d69_7374);
        self.step = i64::MIN;
        self.smear.iter_mut().for_each(Diffuser::reset);
        self.room.reset();
        self.still = REST;
        self.frames = 0;
    }
    fn tail(&self) -> f32 {
        20.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, self.sr);
        for e in c.notes {
            self.touch.note(e);
            self.voices.note(e);
        }
        self.voices.advance(n, sr);
        let dt = n as f32 / sr;
        let timing = c.choice(TIMING);
        // On the grid, a grain starts whenever the song crosses a step.
        let mut on_grid = false;
        if timing > 0 {
            let step = (c.transport.beat / GRID[timing - 1] + 1e-6).floor() as i64;
            on_grid = step != self.step;
            self.step = step;
        }
        if c.changed(DECAY) {
            let s = c.get(DECAY);
            self.room.set_decay(Decay { low_s: s * 0.9, mid_s: s, high_s: s * 0.4, low_hz: 220.0, high_hz: 4_500.0 });
        }
        let to = |i: usize, k: usize, v: f32| if c.choice(i) == k { v } else { 0.0 };
        let (press_depth, slide_depth, vel_depth) = (c.get(PRESS), c.get(SLIDE), c.get(VEL));
        let swell = c.choice(PRESS_TO) == 1;
        let mut bus = [[[0.0f32; CHUNK]; 2]; VOICES];
        // Per voice: pitch, cutoff and gain for this chunk; then new grains.
        let mut plan = [(0.0f32, 0.0f32, 0.0f32, 0.0f32); VOICES];
        for i in 0..VOICES {
            let started = self.voices.slot[i].started();
            let s = self.voices.slot[i];
            if s.state == State::Free {
                continue;
            }
            let v = &mut self.voice[i];
            if let Some(fresh) = started {
                self.last = i;
                v.finger.start(&self.touch, s.key);
                if fresh {
                    (v.env, v.round, v.gain, v.body, v.body_gain, v.vel) = (0.0, 0.0, 0.0, 0.0, 0.0, s.vel);
                    v.filter = Tone::default();
                    self.grains.iter_mut().filter(|g| g.voice as usize == i).for_each(|g| g.on = false);
                }
            }
            v.finger.follow(&self.touch, s.key, s.down(), n, sr);
            v.vel += (s.vel - v.vel) * (1.0 - (-dt / 0.02).exp());
            let press = v.finger.pressure * press_depth;
            let slide = v.finger.slide * slide_depth;
            let soft = vel_depth * (1.0 - v.vel);
            let seconds = if s.down() { c.get(ATTACK) * 0.001 * (1.0 + 2.0 * soft) } else { c.get(RELEASE) * 0.001 };
            // Aiming past the top gives a rise that arrives.
            let (goal, k) = if s.down() { (1.05, 2.4 / seconds) } else { (0.0, 6.9 / seconds) };
            v.env = (v.env + (goal - v.env) * (1.0 - (-dt * k).exp())).min(1.0);
            v.round += (v.env - v.round) * (1.0 - (-dt * if s.down() { 5.0 } else { 40.0 } / seconds).exp());
            let bloom = to(PRESS_TO, 0, press);
            v.vibrato = (v.vibrato + 5.3 * dt).fract();
            v.clock += dt;
            let shake = 0.45 * to(PRESS_TO, 3, press) * sin_turns(v.vibrato);
            v.hz = midi_to_hz(s.key as f32 + v.finger.bend + shake);
            let drift = 0.6 * sin_turns(v.clock * 0.071) + 0.4 * sin_turns(v.clock * 0.113 + 0.3);
            v.place = (c.get(POSITION) + to(PRESS_TO, 2, press) + to(SLIDE_TO, 0, slide) + 0.25 * c.get(WANDER) * drift - 0.3 * soft + 0.3 * bloom).clamp(0.0, 1.0);
            let open = 2.6 * bloom + 3.0 * to(SLIDE_TO, 2, slide) - 2.4 * soft + 0.35 * (s.key as f32 - 60.0) / 12.0;
            let cutoff = (c.get(TONE) * open.exp2()).clamp(60.0, 0.45 * sr.min(48_000.0));
            let loud = if swell { if press_depth >= 0.0 { 1.0 - 0.97 * press_depth + press } else { 1.0 + press } } else { 1.0 };
            let gain = v.round * loud.max(0.0) * (1.0 - 0.75 * soft).powi(2) * (0.9 * bloom).exp() * s.to;
            plan[i] = (v.hz, cutoff, v.gain, gain);
            v.gain = gain;

            let size = c.get(SIZE) * 0.001 * (2.0 * to(SLIDE_TO, 1, slide)).exp2();
            let size = size.clamp(0.012, 1.2);
            let mut density = c.get(DENSITY) * (1.3 * bloom).exp2();
            if timing > 0 {
                density = (c.transport.bpm / 60.0 / GRID[timing - 1]) as f32;
            }
            let density = density.min(OVERLAP / size);
            // Grains in step add up, others only add their power. How much they are in step depends
            // on the source, and falls with mistuning over the length of a grain.
            let overlap = density * size;
            let slip = 0.0021 * c.get(DETUNE) * v.hz * size;
            let step = [0.75, 0.6, 1.0, 0.95, 1.0, 0.25][c.choice(SOURCE) % 6] / (1.0 + slip * slip);
            let together = 0.35 + 0.375 * overlap + step * 0.25 * overlap * overlap;
            let cloud = Cloud {
                source: c.choice(SOURCE),
                place: v.place,
                spray: c.get(SPRAY),
                size,
                sparkle: (c.get(SPARKLE) + 0.45 * bloom + to(SLIDE_TO, 3, slide)).clamp(0.0, 1.0),
                interval: c.choice(INTERVAL),
                detune: c.get(DETUNE),
                reverse: c.get(REVERSE),
                width: c.get(WIDTH),
                shape: c.get(SHAPE),
                level: 1.0 / together.sqrt(),
            };
            if let Some(fresh) = started {
                // A note speaks at once: it starts with a cloud that is already on its way.
                let head = if fresh { (density * size).clamp(1.0, 8.0) as usize } else { 1 };
                for k in 0..head {
                    self.spawn(i, &cloud, k as f32 / head as f32);
                }
                self.voice[i].until = sr / density;
            } else if timing > 0 {
                if on_grid {
                    self.spawn(i, &cloud, 0.0);
                }
            } else {
                self.voice[i].until = (self.voice[i].until - n as f32).min(sr / density * 1.6);
                if self.voice[i].until <= 0.0 {
                    self.spawn(i, &cloud, 0.0);
                    let gap = sr / density * (1.0 + 0.6 * self.rng.bipolar());
                    self.voice[i].until = (self.voice[i].until + gap).max(0.0);
                }
            }
        }

        let mut sounding = 0;
        for g in self.grains.iter_mut().filter(|g| g.on) {
            sounding += 1;
            let rec = self.bank.recording(g.source as usize, g.root as usize);
            let speed = g.dir * (plan[g.voice as usize].0 * g.tune / self.bank.root[g.root as usize]).min(4.0) * RATE / sr;
            g.age += g.step * n as f32;
            let end = if g.age >= 1.0 { 0.0 } else { window(g.age, g.shape) };
            // A bend may carry a grain to the edge of the recording; it then turns round, once.
            let ahead = g.pos + (speed * n as f32) as f64;
            let over = if speed < 0.0 { ahead < 2.0 } else { ahead > (LEN - 4) as f64 };
            if over {
                g.dir = -g.dir;
            }
            let speed = if over { -speed } else { speed };
            // The samples this chunk touches lie in one piece, so counting from its lower end keeps
            // every position above zero, whichever way the grain runs.
            let low = g.pos.min(g.pos + (speed * n as f32) as f64) as isize - 1;
            let low = low.clamp(0, (LEN - NEAR) as isize) as usize;
            let near = &rec[low..low + NEAR];
            let from = (g.pos - low as f64) as f32;
            let mut tap = [[0.0f32; CHUNK]; 5];
            for i in 0..n {
                let at = from + speed * i as f32;
                let whole = (at as i32 as usize).clamp(1, NEAR - 3);
                let [t, p, q, r, s] = &mut tap;
                t[i] = at - whole as f32;
                (p[i], q[i], r[i], s[i]) = (near[whole - 1], near[whole], near[whole + 1], near[whole + 2]);
            }
            let dh = (end - g.height) / n as f32;
            let [bl, br] = &mut bus[g.voice as usize];
            for i in 0..n {
                let (t, p, q, r, s) = (tap[0][i], tap[1][i], tap[2][i], tap[3][i], tap[4][i]);
                let (a, b, d) = (0.5 * (r - p), p - 2.5 * q + 2.0 * r - 0.5 * s, 0.5 * (s - p) + 1.5 * (q - r));
                let x = (((d * t + b) * t + a) * t + q) * (g.height + dh * (i as i32 + 1) as f32);
                bl[i] += x * g.left;
                br[i] += x * g.right;
            }
            g.pos += (speed * n as f32) as f64;
            g.height = end;
            g.on = g.age < 1.0;
        }

        let body = c.get(BODY) * 0.5;
        for i in 0..VOICES {
            if self.voices.slot[i].state == State::Free {
                continue;
            }
            let (hz, cutoff, from, to) = plan[i];
            let v = &mut self.voice[i];
            let [bl, br] = &mut bus[i];
            let (b0, db) = (v.body_gain, (body - v.body_gain) / n as f32);
            v.body_gain = body;
            let step = hz / sr;
            if b0 > 0.0 || db > 0.0 {
                for (k, (l, r)) in bl[..n].iter_mut().zip(&mut br[..n]).enumerate() {
                    let k = (k as i32 + 1) as f32;
                    let at = v.body + step * k;
                    let tone = (b0 + db * k) * (sine(at) + 0.12 * sine(2.0 * at));
                    *l += tone;
                    *r += tone;
                }
            }
            v.body += step * n as f32;
            v.filter.run(cutoff, 0.6, sr, &mut bl[..n], &mut br[..n]);
            let dg = (to - from) / n as f32;
            for k in 0..n {
                let g = from + dg * (k as i32 + 1) as f32;
                l[k] += g * bl[k];
                r[k] += g * br[k];
            }
            // Two turns, so that a fifth and an octave below keep their phase too.
            v.body %= 2.0;
            if self.voices.slot[i].state == State::Released && v.round < 3e-4 {
                self.voices.slot[i].state = State::Free;
                self.grains.iter_mut().filter(|g| g.voice as usize == i).for_each(|g| g.on = false);
            }
        }

        let playing = self.voices.slot.iter().any(|s| s.state != State::Free);
        if playing {
            self.still = 0.0;
        } else if self.still >= REST {
            l.fill(0.0);
            r.fill(0.0);
            self.publish(c, sounding);
            return;
        }
        let mut most = 0.0f32;
        let (mut space, mut level) = (c.ramp(SPACE), c.ramp_db(LEVEL));
        let [s0, s1] = &mut self.smear;
        for (l, r) in l.iter_mut().zip(r) {
            let (s, g) = (space.tick(), level.tick());
            let (wl, wr) = self.room.tick(s0.tick(*l) * s, s1.tick(*r) * s);
            let dry = 1.0 - 0.4 * s;
            most = most.max(wl.abs()).max(wr.abs());
            *l = ceiling(g * (*l * dry + 0.55 * wl));
            *r = ceiling(g * (*r * dry + 0.55 * wr));
        }

        self.still = if most > 1e-6 { 0.0 } else { self.still + dt };
        self.publish(c, sounding);
    }
}

impl Mist {
    fn publish(&mut self, c: &Ctx, sounding: usize) {
        let sr = self.sr;
        self.frames += 1;
        if self.frames % 8 == 1 {
            let v = &self.voice[self.last];
            c.viz.set(0, v.hz);
            c.viz.set(1, sounding as f32);
            c.viz.set(2, if self.voices.slot[self.last].state == State::Free { -1.0 } else { v.place });
            for (k, g) in self.grains.iter().enumerate() {
                let hz = self.voice[g.voice as usize].hz * g.tune;
                c.viz.set_curve(0, k, (g.pos / LEN as f64) as f32);
                c.viz.set_curve(1, k, g.dir * hz * RATE / (self.bank.root[g.root as usize] * g.step * sr) / LEN as f32);
                c.viz.set_curve(2, k, if g.on { g.height * self.voice[g.voice as usize].gain.min(1.0) } else { 0.0 });
                c.viz.set_curve(3, k, hz);
            }
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "mist",
        name: "Mist",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Granular clouds from sounds it makes itself",
        guide: "Use Mist for pads, drones, shimmering chords and pulsing textures. It needs no samples: pick a Source, then move Position, which goes from dark to bright inside that source. Grain size and Density set the texture: 200 to 400 ms at 20 per second is a smooth pad, 30 to 80 ms at 10 per second is a sputter. Sparkle adds octave grains, Tone and Space place it in the mix. For rhythm, set Timing to a note value and turn Grain shape right. If notes lose their pitch, raise Body; if a chord gets thick, lower Space and Tone. Pressing a held pad makes the cloud bloom; with Press to on Swell the whole sound is played by pressure.",
        params: PARAMS,
        presets: &[
            Preset { name: "Slow strings", desc: "Wide, warm string pad that keeps moving; long chords", values: &[("source", 0.0), ("position", 0.4), ("size", 380.0), ("density", 26.0), ("attack", 420.0), ("release", 1_800.0), ("sparkle", 0.1), ("tone", 2_600.0), ("space", 0.45), ("wander", 0.5)] },
            Preset { name: "Choir by pressure", desc: "Quiet until you press: the pads breathe a choir in and out", values: &[("source", 1.0), ("position", 0.35), ("size", 320.0), ("density", 24.0), ("attack", 30.0), ("release", 1_100.0), ("press_to", 1.0), ("press", 0.8), ("tone", 5_500.0), ("space", 0.5), ("sparkle", 0.05), ("detune", 10.0), ("level", -3.0)] },
            Preset { name: "Glass keys", desc: "Clear plucked grains for melodies and arpeggios", values: &[("source", 2.0), ("position", 0.45), ("size", 420.0), ("density", 7.0), ("shape", 0.95), ("attack", 3.0), ("release", 700.0), ("reverse", 0.0), ("body", 0.45), ("tone", 7_000.0), ("space", 0.4), ("wander", 0.15)] },
            Preset { name: "Pulse in sixteenths", desc: "Plucked reeds repeating in time with the song; hold a chord", values: &[("source", 3.0), ("position", 0.55), ("size", 150.0), ("timing", 4.0), ("shape", 0.9), ("attack", 3.0), ("release", 250.0), ("reverse", 0.0), ("spray", 0.5), ("sparkle", 0.25), ("interval", 3.0), ("tone", 2_800.0), ("space", 0.25), ("body", 0.0)] },
            Preset { name: "Frozen bells", desc: "Bells spread into a glittering haze two octaves high", values: &[("source", 4.0), ("position", 0.6), ("size", 260.0), ("density", 34.0), ("sparkle", 0.45), ("interval", 1.0), ("attack", 250.0), ("release", 3_500.0), ("tone", 9_000.0), ("space", 0.7), ("space_decay", 9.0), ("detune", 4.0)] },
            Preset { name: "Breath and grit", desc: "Short grains of air that sputter; push for more", values: &[("source", 5.0), ("position", 0.7), ("size", 28.0), ("density", 14.0), ("spray", 1.0), ("shape", 0.5), ("attack", 5.0), ("release", 300.0), ("body", 0.55), ("sparkle", 0.3), ("detune", 25.0), ("tone", 8_000.0), ("space", 0.3)] },
            Preset { name: "Backwards tide", desc: "Grains that swell and stop on eighths, for slow scenes", values: &[("source", 1.0), ("position", 0.55), ("size", 700.0), ("timing", 2.0), ("shape", -0.9), ("reverse", 1.0), ("attack", 200.0), ("release", 1_500.0), ("tone", 4_200.0), ("space", 0.55), ("sparkle", 0.3), ("body", 0.1)] },
            Preset { name: "Low fog", desc: "Dark drone for one low note; pressure lifts it", values: &[("source", 0.0), ("position", 0.12), ("size", 800.0), ("density", 14.0), ("sparkle", 0.35), ("interval", 4.0), ("attack", 1_500.0), ("release", 5_000.0), ("tone", 700.0), ("wander", 0.9), ("space", 0.5), ("body", 0.5), ("press", 0.9)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch", unit: "Hz", desc: "Pitch of the note played last." },
            MeterSpec { slot: 1, id: "grains", unit: "", desc: "Grains sounding now, 128 at most. Below about 3 per note the cloud has gaps." },
            MeterSpec { slot: 2, id: "place", unit: "", desc: "Where in the recording the last note is reading, 0 to 1, or -1 when silent." },
        ],
        sidechain: false,
        new: || Box::new(Mist::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
