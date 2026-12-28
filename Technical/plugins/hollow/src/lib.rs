//! Hollow: a drone made by six oscillators that bend each other, inside a loop of delays.

use ct_core::*;
use ct_dsp::reverb::{Decay, Diffuser, Fdn8};
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_dsp::util::{db_to_lin, fast_tanh, midi_to_hz, sin_turns};
use ct_ui::Plugin;

mod keys;
mod net;
mod picture;
use keys::{Keys, VOICINGS};
use net::{LONG, Lean, Loops, NODES, Net, OVER, Sight, Tone, WIRINGS, wire};

params! {
    VOICING = P::choice("voicing", "Voicing", VOICINGS, 2).desc("Which intervals the six oscillators take around one key. With several keys held they are shared out among the keys first.");
    DETUNE = P::lin("detune", "Detune", 0.0, 60.0, 7.0).unit(Unit::Cents).desc("Spreads the oscillators apart in pitch. 5 to 10 cents beats slowly, 30 and more is a swarm.");
    CROSS = P::pct("cross", "Cross", 0.42).desc("How strongly the oscillators bend each other. Low is a calm organ-like tone, half way grows overtones that keep shifting, full is a growl.");
    FEEDBACK = P::pct("feedback", "Feedback", 0.35).desc("Sends the sound round a loop of delays that also pushes the oscillators. Past about 75 % the loop starts to sing by itself while you hold a note.");
    DRIFT = P::pct("drift", "Drift", 0.5).desc("Lets each oscillator wander in pitch and slowly rise out of the sound and sink back into it.");
    TONE = P::hz("tone", "Tone", 80.0, 16_000.0, 2_400.0).desc("Low-pass over everything. Harder playing and pressure open it further.");
    HOLD = P::toggle("hold", "Hold", false).desc("When on, a chord goes on after you let go, until you play the next one. Turn it off to let the drone fade.");
    SPACE = P::pct("space", "Space", 0.4).desc("Amount of the built-in reverb. Zero is dry and close.");

    VOICES = P::int("voices", "Oscillators", 1, 6, 6).group("Network").desc("How many of the six take part. Two or three are easier to follow, six are a crowd.");
    WIRING = P::choice("wiring", "Wiring", WIRINGS, 0).group("Network").desc("Who bends whom. Ring passes it on round the circle, Pairs are three duets, Star has one leader, Web connects all.");
    SHAPE = P::pct("shape", "Shape", 0.25).group("Network").desc("The tone of each oscillator before it is bent, from a pure sine to a hollow, reedy square.");
    GRIT = P::db("grit", "Grit", 0.0, 30.0, 3.0).group("Network").desc("Drives the sum into soft saturation. Thickens at first, growls later. The level stays about the same.");
    LOOP = P::skew("loop", "Loop length", 8.0, 380.0, 90.0, 140.0).unit(Unit::Ms).group("Network").desc("Length of the feedback loop. Below 30 ms it is a pipe that colours the tone, above 100 ms it is an echoing cave.");
    WIDTH = P::pct("width", "Width", 0.8).group("Network").desc("How far the oscillators stand apart, left to right.");

    GLIDE = P::skew("glide", "Glide", 0.0, 8_000.0, 600.0, 160.0).unit(Unit::Ms).group("Note").desc("How long the oscillators take to slide to a new note or chord. Long glides turn chord changes into slow waves.");
    ATTACK = P::skew("attack", "Attack", 4.0, 8_000.0, 500.0, 140.0).unit(Unit::Ms).group("Note").desc("How long the drone takes to rise from silence.");
    RELEASE = P::skew("release", "Release", 30.0, 15_000.0, 1_500.0, 1_800.0).unit(Unit::Ms).group("Note").desc("How long it takes to fade once nothing is held.");
    VEL = P::pct("velocity", "Velocity", 0.6).group("Note").desc("How much playing softer makes a note quieter, darker and calmer. Harder strokes also start with a snarl.");

    DECAY = P::skew("space_decay", "Space decay", 0.4, 20.0, 4.0, 6.0).unit(Unit::Sec).group("Output").desc("How long the reverb rings, to 60 dB down.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -8.0).group("Output").desc("Output level. The whole network shares it, so chords are no louder than single notes.");

    PRESS_TO = P::choice("press_to", "Press to", &["Push", "Swell", "Tone", "Vibrato"], 0).group("Touch").desc("What pushing harder on a held pad does. Push drives that key's oscillators into their neighbours and opens the tone. Swell makes notes start quiet and lets pressure bring them in: all but silent at a depth of 100 %, playable without pressure at 80 %.");
    PRESS = P::bipolar("press", "Press depth", 0.6).group("Touch").desc("How strongly pressure acts. Negative values turn it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Tone", "Cross", "Detune", "Feedback"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
}

/// Points of one node's cycle in the picture.
const POINTS: usize = 40;
/// Slots from here on hold level, pitch and bending of each node.
const PUBLISHED: usize = 8;
/// Where Detune puts each node, and where it stands.
const APART: [f32; NODES] = [0.0, 0.8, -0.7, 0.45, -1.0, 1.0];
const PLACE: [f32; NODES] = [0.0, -0.6, 0.6, -1.0, 1.0, 0.25];
/// Turns by which a node at full Cross is pushed.
const PUSH: f32 = 0.55;

#[derive(Clone, Copy, Default)]
struct Player {
    key: u8,
    vel: f32,
    /// Where the pitch is, and where it is going, in semitones.
    pitch: f32,
    goal: f32,
    /// 1 while the node takes part.
    part: f32,
    finger: Finger,
    clock: f32,
    hz: f32,
}

struct Hollow {
    sr: f32,
    net: Net,
    player: [Player; NODES],
    keys: Keys,
    touch: Touch,
    loops: Loops,
    back: f32,
    over: [Oversampler; 2],
    lean: [Lean; 2],
    filter: Tone,
    env: f32,
    round: f32,
    /// Extra push after a stroke.
    snarl: f32,
    vibrato: f32,
    grit: f32,
    gain: f32,
    smear: [Diffuser; 2],
    room: Fdn8,
    /// Seconds in which nothing sounded or came back. Loops and room rest after one.
    still: f32,
    camera: Camera,
}
/// Seconds of silence after which loops and room stop computing; longer than any path through them.
const REST: f32 = 1.0;

/// Copies one whole cycle of one node after the other, for the picture. Taking points from
/// different cycles would show a shape that never was.
struct Camera {
    cycle: [f32; POINTS],
    caught: usize,
    whose: usize,
    /// Where the node was a sample ago.
    last: usize,
    /// The node was seen from the start of its cycle.
    rolling: bool,
}
impl Default for Camera {
    fn default() -> Self {
        Self { cycle: [0.0; POINTS], caught: 0, whose: 0, last: 0, rolling: false }
    }
}
impl Camera {
    #[inline]
    fn catch(&mut self, seen: &Sight, c: &Ctx) {
        let k = ((seen.phase[self.whose] * POINTS as f32) as usize).min(POINTS - 1);
        let out = seen.out[self.whose];
        if k < self.last {
            if self.rolling {
                let end = self.caught.clamp(1, POINTS);
                let last = self.cycle[end - 1];
                self.cycle[end..].fill(last);
                for (i, v) in self.cycle.iter().enumerate() {
                    c.viz.set_curve(0, self.whose * POINTS + i, *v);
                }
                self.whose = (self.whose + 1) % NODES;
            }
            // The next node is somewhere in the middle of its cycle, so wait for it to begin.
            (self.rolling, self.caught) = (!self.rolling, 0);
        }
        self.last = k;
        if self.rolling {
            // High notes pass several points in one sample.
            while self.caught <= k {
                self.cycle[self.caught] = out;
                self.caught += 1;
            }
        }
    }
}

impl Hollow {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            net: Net::new(),
            player: rest(),
            keys: Keys::new(),
            touch: Touch::default(),
            loops: Loops::new(),
            back: 0.0,
            over: [Oversampler::new(), Oversampler::new()],
            lean: [Lean::default(); 2],
            filter: Tone::default(),
            env: 0.0,
            round: 0.0,
            snarl: 0.0,
            vibrato: 0.0,
            grit: 1.0,
            gain: 0.0,
            smear: [Diffuser::new(), Diffuser::new()],
            room: Fdn8::new(),
            still: REST,
            camera: Camera::default(),
        }
    }
}
/// Players at rest, each with a slow clock that started at another time.
fn rest() -> [Player; NODES] {
    std::array::from_fn(|i| Player { key: 48, pitch: 48.0, goal: 48.0, clock: 11.3 * i as f32, ..Default::default() })
}

impl Processor for Hollow {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.loops.prepare(sr);
        self.over.iter_mut().for_each(|o| o.prepare(sr, OVER, OversamplePhase::LowLatency));
        self.smear[0].prepare(sr, &[5.3, 8.9, 14.1]);
        self.smear[1].prepare(sr, &[6.1, 9.7, 12.7]);
        self.room.prepare(sr, 85.0);
        self.room.set_modulation(0.25);
        self.reset();
    }
    fn reset(&mut self) {
        (self.net, self.player, self.keys) = (Net::new(), rest(), Keys::new());
        self.touch.reset();
        self.loops.reset();
        self.over.iter_mut().for_each(Oversampler::reset);
        (self.filter, self.lean) = Default::default();
        self.smear.iter_mut().for_each(Diffuser::reset);
        self.room.reset();
        self.still = REST;
        (self.back, self.env, self.round, self.snarl, self.vibrato, self.gain) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        self.camera = Camera::default();
    }
    fn tail(&self) -> f32 {
        20.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, self.sr);
        let dt = n as f32 / sr;
        for e in c.notes {
            self.touch.note(e);
            self.keys.note(e);
        }
        self.keys.advance(dt, c.on(HOLD));
        if c.changed(DECAY) {
            let s = c.get(DECAY);
            self.room.set_decay(Decay { low_s: s * 0.8, mid_s: s, high_s: s * 0.35, low_hz: 200.0, high_hz: 4_000.0 });
        }
        let nodes = c.int(VOICES).clamp(1, NODES as i32) as usize;
        let from_silence = self.round < 1e-3;
        let struck = self.keys.struck.take();
        if let Some(vel) = struck {
            self.snarl = self.snarl.max(vel * vel);
        }
        if self.keys.deal || c.any_changed(&[VOICING, VOICES]) {
            self.keys.deal = false;
            for (i, p) in self.player.iter_mut().enumerate().take(nodes).filter(|_| !self.keys.notes().is_empty()) {
                let (key, vel, semis) = self.keys.node(i, nodes, c.choice(VOICING));
                (p.key, p.vel, p.goal) = (key, vel, key as f32 + semis);
                if from_silence {
                    p.pitch = p.goal;
                    p.finger.start(&self.touch, key);
                }
            }
        }
        let open = !self.keys.open;
        let seconds = 0.001 * if open { c.get(ATTACK) } else { c.get(RELEASE) };
        let (goal, k) = if open { (1.05, 2.4 / seconds) } else { (0.0, 6.9 / seconds) };
        self.env = (self.env + (goal - self.env) * (1.0 - (-dt * k).exp())).min(1.0);
        self.round += (self.env - self.round) * (1.0 - (-dt * if open { 5.0 } else { 40.0 } / seconds).exp());
        self.snarl *= (-dt / 0.35).exp();
        self.vibrato = (self.vibrato + 5.1 * dt).fract();

        let to = |i: usize, k: usize, v: f32| if c.choice(i) == k { v } else { 0.0 };
        let (press_depth, slide_depth, vel_depth) = (c.get(PRESS), c.get(SLIDE), c.get(VEL));
        let (drift, cross, detune) = (c.get(DRIFT), c.get(CROSS), c.get(DETUNE));
        let glide = 1.0 - (-dt / (c.get(GLIDE) * 0.000_3).max(1e-5)).exp();
        let quick = 1.0 - (-dt / 0.03).exp();
        let swell = c.choice(PRESS_TO) == 1;
        // Tone and Feedback belong to the whole network and follow the hardest finger.
        let (mut push, mut slide_all, mut soft_all) = (0.0f32, 0.0f32, 1.0f32);
        let share = 0.42 / (nodes as f32).sqrt();
        let w = &mut self.net;
        for (i, p) in self.player.iter_mut().enumerate() {
            p.finger.follow(&self.touch, p.key, open, n, sr);
            p.pitch += (p.goal - p.pitch) * glide;
            p.part += (((i < nodes) as u8 as f32) - p.part) * quick;
            p.clock += dt;
            let press = p.finger.pressure * press_depth;
            let slide = p.finger.slide * slide_depth;
            let soft = vel_depth * (1.0 - p.vel);
            if i < nodes {
                if press.abs() > push.abs() {
                    push = press;
                }
                if slide.abs() > slide_all.abs() {
                    slide_all = slide;
                }
                soft_all = soft_all.min(soft);
            }
            let wander = sin_turns(p.clock * (0.061 + 0.013 * i as f32));
            // Each node rises and sinks in its own time, between 9 and 16 seconds.
            let tide = 0.5 + 0.5 * sin_turns(p.clock * (0.111 - 0.0095 * i as f32) + 0.17 * i as f32);
            let spread = detune * (3.0 * to(SLIDE_TO, 2, slide)).exp2();
            let cents = spread * APART[i] + 9.0 * drift * wander + 45.0 * to(PRESS_TO, 3, press) * sin_turns(self.vibrato);
            p.hz = midi_to_hz(p.pitch + p.finger.bend + 0.01 * cents).min(0.4 * sr);
            w.step[i] = p.hz / (sr * OVER as f32);
            // High notes are bent less, or they would turn shrill.
            let calm = (220.0 / p.hz).powf(0.3).clamp(0.3, 1.3);
            let shove = to(PRESS_TO, 0, press);
            let bend = (cross + to(SLIDE_TO, 1, slide) - 0.45 * soft + 0.35 * shove + 0.16 * self.snarl * vel_depth).clamp(0.0, 1.3);
            let loud = if swell { if press_depth >= 0.0 { 1.0 - 0.97 * press_depth + press } else { 1.0 + press } } else { 1.0 };
            let level = p.part * (1.0 - 0.8 * drift * tide) * (1.0 - 0.7 * soft).powi(2) * loud.max(0.0) * (1.0 + 0.45 * shove);
            w.depth[1][i] = PUSH * bend.powf(1.2) * calm;
            (w.level[0][i], w.level[1][i]) = (w.level[1][i], level);
            let a = 0.125 + 0.125 * PLACE[i] * c.get(WIDTH);
            (w.left[i], w.right[i]) = (share * sin_turns(0.25 - a), share * sin_turns(a));
            c.viz.set(PUBLISHED + 3 * i, level * self.round);
            c.viz.set(PUBLISHED + 3 * i + 1, p.hz);
            c.viz.set(PUBLISHED + 3 * i + 2, w.depth[1][i] / PUSH);
        }
        for (from, row) in self.net.wires.iter_mut().enumerate() {
            for (to, x) in row.iter_mut().enumerate() {
                *x += (wire(c.choice(WIRING), nodes, from, to) - *x) * quick;
            }
        }
        // Each oscillator hears the others through a gentle low-pass, which keeps the web from hissing.
        self.net.ease = 1.0 - (-std::f32::consts::TAU * 2_600.0 / (sr * OVER as f32)).exp();

        let loop_gain = (c.get(FEEDBACK) + to(SLIDE_TO, 3, slide_all) + 0.2 * to(PRESS_TO, 0, push)).clamp(0.0, 1.0);
        // Only a held note may keep the loop alive.
        let gain = 1.32 * loop_gain * (0.62 + 0.38 * self.round.min(1.0));
        let lift = 2.0 * to(PRESS_TO, 0, push) + 3.0 * to(PRESS_TO, 2, push) + 3.0 * to(SLIDE_TO, 0, slide_all) - 2.2 * soft_all.min(1.0) + 0.8 * self.snarl * vel_depth;
        let cutoff = (c.get(TONE) * lift.exp2()).clamp(40.0, 0.45 * sr.min(48_000.0));
        let lp = 1.0 - (-std::f32::consts::TAU * (cutoff * 0.8).min(7_000.0) / sr).exp();
        let hp = 1.0 - (-std::f32::consts::TAU * 45.0 / sr).exp();
        let length = c.get(LOOP) * 0.001 * sr;
        // Divided by the answer to an ordinary level, so that Grit is not a volume knob.
        let (d0, d1) = (self.grit, db_to_lin(c.get(GRIT)));
        self.grit = d1;
        let fix = |d: f32| 0.28 / fast_tanh(0.28 * d);
        let (f0, f1) = (fix(d0), fix(d1));
        let gain_now = (self.gain, self.round);
        self.gain = self.round;
        let silent = self.round < 1e-5 && !open;
        if silent && self.still >= REST {
            l.fill(0.0);
            r.fill(0.0);
            self.publish(c);
            return;
        }
        let mut most = 0.0f32;
        let step = 1.0 / n as f32;

        // What comes back from the loops in this chunk; the network hears it one sample later.
        let (mut bl, mut br) = ([0.0f32; CHUNK], [0.0f32; CHUNK]);
        self.loops.read(length, lp, hp, &mut bl[..n], &mut br[..n]);
        let (mut x, mut y) = ([0.0f32; CHUNK], [0.0f32; CHUNK]);
        if silent {
            self.back = bl[n - 1] + br[n - 1];
        } else {
            let mut back = [0.0f32; CHUNK];
            for (t, b) in back[..n].iter_mut().enumerate() {
                *b = 0.35 * loop_gain * self.back;
                self.back = bl[t] + br[t];
            }
            let (mut fast, mut fast_r) = ([0.0f32; LONG], [0.0f32; LONG]);
            let mut seen = [Sight::default(); CHUNK];
            self.net.run(0.28 * c.get(SHAPE), &back[..n], dt, &mut fast, &mut fast_r, &mut seen[..n]);
            for s in &seen[..n] {
                self.camera.catch(s, c);
            }
            for ((fast, slow), over) in [(&mut fast, &mut x), (&mut fast_r, &mut y)].into_iter().zip(&mut self.over) {
                for (k, v) in fast[..n * OVER].iter_mut().enumerate() {
                    let at = (k / OVER + 1) as f32 * step;
                    *v = fast_tanh(*v * (d0 + (d1 - d0) * at)) * (f0 + (f1 - f0) * at);
                }
                for (slow, pair) in slow[..n].iter_mut().zip(fast.chunks_exact(OVER)) {
                    let mut k = 0;
                    *slow = over.tick(0.0, |_| {
                        k += 1;
                        pair[(k - 1) % OVER]
                    });
                }
            }
            self.lean[0].take(&mut x[..n], dt);
            self.lean[1].take(&mut y[..n], dt);
        }
        self.filter.run(cutoff, 0.85, sr, gain_now, &mut x[..n], &mut y[..n]);
        self.loops.write(gain, &x[..n], &y[..n]);

        let (mut space, mut level) = (c.ramp(SPACE), c.ramp_db(LEVEL));
        let [s0, s1] = &mut self.smear;
        for (t, (l, r)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
            let (x, y) = (x[t] + 0.75 * loop_gain * bl[t], y[t] + 0.75 * loop_gain * br[t]);
            let (s, g) = (space.tick(), level.tick());
            let (wl, wr) = self.room.tick(s0.tick(x) * s, s1.tick(y) * s);
            let dry = 1.0 - 0.35 * s;
            most = most.max(x.abs()).max(y.abs()).max(wl.abs()).max(wr.abs());
            *l = g * (x * dry + 0.6 * wl);
            *r = g * (y * dry + 0.6 * wr);
        }
        self.still = if silent && most < 1e-6 { self.still + dt } else { 0.0 };
        self.publish(c);
    }
}

impl Hollow {
    fn publish(&mut self, c: &Ctx) {
        c.viz.set(0, self.loops.energy.sqrt());
        c.viz.set(1, self.round);
        c.viz.set(2, self.player[0].hz);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "hollow",
        name: "Hollow",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "A drone of voices that bend each other",
        guide: "Use Hollow for drones, dark beds, slow chords and growling basses. Six oscillators share all the keys you hold: one key gives a full Voicing, a chord spreads them out, and a new chord slides them there with Glide. Start with Cross around 40 %, which sets how much they bend each other, then add Feedback for a singing, cavernous loop and Drift for slow movement. Tone keeps it dark. Turn on Hold to leave a drone running while your hands do something else; the next chord replaces it. Pressing a pad pushes that key's oscillators into the others. If it gets harsh, lower Cross or Tone; if it booms, shorten Loop length. It is one shared network and not a polyphonic synth, so fast separate lines are not its job.",
        params: PARAMS,
        presets: &[
            Preset { name: "Cave of fifths", desc: "Wide, slowly breathing drone from a single low key", values: &[("voicing", 2.0), ("cross", 0.4), ("feedback", 0.5), ("drift", 0.7), ("tone", 1_600.0), ("loop", 210.0), ("glide", 500.0), ("attack", 900.0), ("release", 4_000.0), ("space", 0.5)] },
            Preset { name: "Calm organ", desc: "Clear and steady, for chords under a voice or a lead", values: &[("voicing", 1.0), ("cross", 0.12), ("feedback", 0.12), ("drift", 0.25), ("detune", 4.0), ("shape", 0.1), ("grit", 0.0), ("tone", 4_000.0), ("glide", 60.0), ("attack", 60.0), ("release", 700.0), ("space", 0.35), ("slide_to", 2.0), ("slide", 0.25)] },
            Preset { name: "Wake it by pressure", desc: "Quiet until you press; each finger lifts its own voices", values: &[("press_to", 1.0), ("press", 0.8), ("voicing", 3.0), ("cross", 0.5), ("feedback", 0.4), ("tone", 3_200.0), ("attack", 20.0), ("release", 1_200.0), ("space", 0.5), ("drift", 0.3), ("level", -4.0)] },
            Preset { name: "Growling bass", desc: "Three voices, hard and close; dig in for more teeth", values: &[("voices", 3.0), ("voicing", 1.0), ("wiring", 0.0), ("cross", 0.7), ("feedback", 0.1), ("loop", 12.0), ("grit", 14.0), ("drift", 0.15), ("detune", 5.0), ("tone", 1_100.0), ("glide", 70.0), ("attack", 6.0), ("release", 220.0), ("space", 0.08), ("level", -4.0), ("width", 0.3), ("press", 0.9), ("velocity", 0.8)] },
            Preset { name: "Singing loop", desc: "Feedback on the edge of howling; hold one note and wait", values: &[("voicing", 0.0), ("cross", 0.3), ("feedback", 0.88), ("loop", 46.0), ("tone", 2_800.0), ("drift", 0.6), ("detune", 11.0), ("shape", 0.5), ("attack", 1_500.0), ("release", 3_000.0), ("space", 0.45)] },
            Preset { name: "Endless minor", desc: "Holds itself; play a chord and it slides there by itself", values: &[("hold", 1.0), ("voicing", 4.0), ("glide", 3_500.0), ("cross", 0.35), ("feedback", 0.45), ("drift", 0.8), ("tone", 1_900.0), ("attack", 2_500.0), ("release", 8_000.0), ("space", 0.6), ("space_decay", 11.0)] },
            Preset { name: "Swarm", desc: "Everything bends everything, far apart in pitch; tense and busy", values: &[("wiring", 3.0), ("voicing", 5.0), ("cross", 0.85), ("detune", 34.0), ("feedback", 0.3), ("drift", 0.6), ("tone", 5_000.0), ("grit", 8.0), ("space", 0.35)] },
            Preset { name: "Pipe in the wall", desc: "A short loop makes a hollow, blown tone for low notes", values: &[("voicing", 0.0), ("wiring", 1.0), ("cross", 0.25), ("feedback", 0.7), ("loop", 9.0), ("shape", 0.9), ("tone", 1_500.0), ("drift", 0.4), ("attack", 180.0), ("release", 900.0), ("space", 0.4)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "loop", unit: "", desc: "Loudness inside the feedback loop, 0 to about 1. Above 0.4 it sings by itself." },
            MeterSpec { slot: 1, id: "envelope", unit: "", desc: "How far the drone has risen, 0 to 1." },
            MeterSpec { slot: 2, id: "pitch", unit: "Hz", desc: "Pitch of the first oscillator, including glide and drift." },
        ],
        sidechain: false,
        new: || Box::new(Hollow::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
