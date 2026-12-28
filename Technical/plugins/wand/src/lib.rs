//! Wand: one line of melody without frets. A key, a finger or a hand in the air says where it is.

mod picture;
pub mod scale;
mod tone;

use ct_core::*;
use ct_dsp::filter::VOWELS;
use ct_dsp::osc::Wavetable;
use ct_dsp::pitch::Drift;
use ct_dsp::reverb::Plate;
use ct_dsp::synth::{Adsr, StartKind, VoiceAllocator, VoiceEvent, VoiceMode};
use ct_dsp::util::{fast_tanh, sin_turns};
use ct_ui::Plugin;
use scale::Scale;
use std::sync::Arc;
use tone::{Air, Line, Mouth};

pub const ROOTS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const NAMES: [&str; 12] = {
    let mut n = [""; 12];
    let mut i = 0;
    while i < 12 {
        n[i] = scale::SCALES[i].0;
        i += 1;
    }
    n
};

params! {
    HAND = P::pct("hand", "Hand", 0.5).desc("Where the hand is between the lowest and the highest note. This is the pitch whenever no key is down. Made for the camera, a macro, a recorded movement or the mouse.");
    LIFT = P::pct("lift", "Lift", 0.0).desc("The other hand: raises the sound without any key. 0 is silent, so only keys play. Give it to Right hand open in the camera, or draw it.");
    SNAP = P::pct("snap", "Snap", 0.5).desc("How strongly the pitch is pulled to the scale while hand or finger move. 0 is a bare theremin, 50 leans into the notes and still slides, 100 gives clean steps. A key always plays its own note.");
    TONE = P::pct("tone", "Tone", 0.32).desc("From a pure whistle through an old theremin and a singing saw to a bowed string and a thin pulse. Louder playing opens it further.");
    VOICE = P::pct("voice", "Voice", 0.35).desc("How much a throat shapes the tone. 0 is an instrument, 100 a singer.");
    VOWEL = P::pct("vowel", "Vowel", 0.42).desc("What the throat sings: 0 oo, 25 uh, 50 ah, 75 eh, 100 ee.");
    VIBRATO = P::lin("vibrato", "Vibrato", 0.0, 100.0, 28.0).unit(Unit::Cents).desc("How far the pitch swings when it stands still. It waits while you slide and grows in when you arrive.");
    ROOM = P::pct("room", "Room", 0.35).desc("A hall around the voice.");
    ROOT = P::choice("root", "Root", &ROOTS, 9).group("Scale").desc("First note of the scale.");
    SCALE = P::choice("scale", "Scale", &NAMES, 7).group("Scale").desc("Notes that Snap pulls to and Harmony moves in. Rast and Five equal have notes between the piano keys.");
    LOW = P::int("lowest", "Lowest note", 24, 84, 45).group("Scale").desc("MIDI note at the bottom of the hand's reach. 60 is middle C.");
    SPAN = P::int("octaves", "Octaves", 1, 5, 2).group("Scale").desc("How far the hand reaches. Two is easy to hit, four is a big gesture.");
    PRESS_TO = P::choice("press_to", "Press to", &["Volume", "Vowel", "Vibrato", "Swell"], 0).group("Touch").desc("What pushing harder does. Volume: louder and brighter from where velocity left it. Vowel: opens towards ee. Swell: the finger is the volume, and Press depth says how little sounds without it.");
    PRESS = P::bipolar("press", "Press depth", 0.75).group("Touch").desc("How strongly pressure acts. Negative values make Volume and Vowel go the other way. In Swell 80 % leaves a quiet note for keyboards without pressure, 100 % almost none.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Vowel", "Tone", "Vibrato", "Air"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.5).group("Touch").desc("How strongly the finger's position acts.");
    DYNAMICS = P::pct("dynamics", "Dynamics", 0.6).group("Touch").desc("How much velocity sets the volume of a note.");
    TUNE = P::lin("tune", "Tune", -24.0, 24.0, 0.0).unit(Unit::Semi).smooth(15.0).group("Player").desc("Moves everything that sounds up or down, after Snap and Scale, also while a note is held. Give it to a movement, a macro or the camera to bend notes.");
    GLIDE = P::skew("glide", "Glide", 0.0, 1500.0, 150.0, 85.0).unit(Unit::Ms).group("Player").desc("Time to slide to the next note. It slides whenever the last note is still sounding, so play legato, or raise Release and it always slides.");
    ATTACK = P::ms("attack", "Attack", 1.0, 2000.0, 18.0).group("Player").desc("Time for a note to come in.");
    RELEASE = P::ms("release", "Release", 10.0, 4000.0, 180.0).group("Player").desc("Time for a note to fade after the key is let go.");
    VIB_RATE = P::lin("vibrato_rate", "Vibrato rate", 3.0, 8.0, 5.6).unit(Unit::Hz).group("Player").desc("Swings per second. 5 to 6 is a trembling hand.");
    LOOSE = P::pct("looseness", "Looseness", 0.35).group("Player").desc("Human error: pitch and strength wander a little, and no two swings are alike. 0 is a machine.");
    HARMONY = P::choice("harmony", "Harmony", &["One line", "Octave below", "Third above", "Third and fifth", "Fifth below"], 0).group("Sound").desc("More voices that follow every slide in parallel and land on notes of the scale.");
    DOUBLE = P::pct("double", "Double", 0.25).group("Sound").desc("Two more voices to the left and right, a little out of tune, for width.");
    AIR = P::pct("air", "Air", 0.12).group("Sound").desc("Breath around the tone. A whistle is mostly this.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Sound").desc("Output level. One note at full velocity peaks near -12 dBFS at 0 dB.");
}

/// How far away an extra line is.
#[derive(Clone, Copy)]
enum Part {
    Off,
    Semis(f32),
    Steps(i32),
}

struct Wand {
    sr: f32,
    alloc: VoiceAllocator<1>,
    env: Adsr,
    touch: Touch,
    finger: Finger,
    key: u8,
    held: [bool; 128],
    gate: bool,
    /// True while a key decides the pitch, false while the hand does.
    keyed: bool,
    vel: f32,
    /// Smoothed hand height in semitones, two steps for speed without corners.
    hand: [f32; 2],
    /// Pitch after snapping, and the part of a slide that is still to go.
    note: f32,
    go: f32,
    gone: f32,
    /// What came out last, without vibrato.
    pitch: f32,
    slow: f32,
    /// Seconds the pitch has stood still.
    still: f32,
    swing: f32,
    vib: f32,
    push: f32,
    amp: f32,
    lift: f32,
    lines: [Line; 3],
    levels: [f32; 3],
    parts: [Part; 2],
    drift: [Drift; 4],
    table: Arc<Wavetable>,
    mouth: Mouth,
    air: Air,
    plate: Plate,
    ring: f32,
    wet: f32,
    dc: [f32; 2],
}

impl Wand {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            alloc: VoiceAllocator::new(),
            env: Adsr::new(),
            touch: Touch::default(),
            finger: Finger::default(),
            key: 60,
            held: [false; 128],
            gate: false,
            keyed: false,
            vel: 0.8,
            hand: [57.0; 2],
            note: 57.0,
            go: 0.0,
            gone: 1.0,
            pitch: 57.0,
            slow: 57.0,
            still: 0.0,
            swing: 0.0,
            vib: 0.0,
            push: 0.0,
            amp: 0.0,
            lift: 0.0,
            lines: std::array::from_fn(|_| Line::new()),
            levels: [0.0; 3],
            parts: [Part::Off; 2],
            drift: std::array::from_fn(|i| Drift::new(i as u64 + 3)),
            table: tone::table(),
            mouth: Mouth::new(),
            air: Air::new(),
            plate: Plate::new(),
            ring: 0.0,
            wet: 0.0,
            dc: [0.0; 2],
        }
    }
    /// Something new decides the pitch. What sounds now slides there; what is silent starts there.
    fn hand_over(&mut self, to: f32) {
        if self.amp > 1e-3 {
            (self.go, self.gone) = (self.pitch - to, 0.0);
            self.still = 0.0;
        } else {
            (self.go, self.gone, self.swing, self.still) = (0.0, 1.0, 0.0, 0.1);
            (self.pitch, self.slow) = (to, to);
        }
        self.note = to;
    }
}

impl Processor for Wand {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.env.prepare(sr);
        self.lines.iter_mut().for_each(|l| l.prepare(sr));
        self.mouth.prepare(sr);
        self.plate.prepare(sr);
        for (i, d) in self.drift.iter_mut().enumerate() {
            // One tick per chunk of 32 samples.
            d.prepare(sr / 32.0, [0.9, 1.3, 0.7, 2.0][i]);
        }
        self.reset();
    }
    fn reset(&mut self) {
        self.alloc.prepare(self.sr);
        self.alloc.set_mode(VoiceMode::Legato);
        self.env.reset();
        self.touch.reset();
        self.plate.reset();
        self.lines.iter_mut().for_each(|l| l.reset(440.0));
        (self.held, self.gate, self.keyed, self.amp, self.push, self.lift) = ([false; 128], false, false, 0.0, 0.0, 0.0);
        (self.ring, self.levels, self.dc, self.hand) = (0.0, [0.0; 3], [0.0; 2], [-1.0; 2]);
    }
    fn tail(&self) -> f32 {
        // A hand in the air sends no notes, so the host must never put this one to sleep.
        1e9
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let dt = c.n as f32 / self.sr;
        if c.any_changed(&[ATTACK, RELEASE]) {
            self.env.set(c.get(ATTACK), 200.0, 1.0, c.get(RELEASE));
        }
        let scale = Scale::new(c.choice(ROOT), c.choice(SCALE));
        let snap = c.get(SNAP);

        // --- The hand: camera pictures come 30 times a second, so smooth over about that long. ---
        let span = 12.0 * c.int(SPAN) as f32;
        let aim = c.int(LOW) as f32 + span * c.get(HAND);
        if self.hand[0] < 0.0 {
            self.hand = [aim; 2];
        }
        let k = 1.0 - (-dt / 0.013).exp();
        self.hand[0] += k * (aim - self.hand[0]);
        self.hand[1] += k * (self.hand[0] - self.hand[1]);

        // --- Keys. ---
        for n in c.notes {
            self.touch.note(n);
            match *n {
                Note::On { key, vel, .. } => {
                    self.held[(key & 127) as usize] = true;
                    self.alloc.note_on(key, vel);
                }
                Note::Off { key, .. } => {
                    self.held[(key & 127) as usize] = false;
                    self.alloc.note_off(key);
                }
                Note::Cc { cc: 64, v, .. } => self.alloc.set_pedal(v >= 0.5),
                Note::AllOff => {
                    self.held = [false; 128];
                    self.alloc.all_notes_off();
                }
                _ => {}
            }
        }
        for _ in 0..c.n {
            self.alloc.tick();
        }
        while let Some(e) = self.alloc.next_event() {
            match e {
                VoiceEvent::Start { note, velocity, kind, .. } => {
                    self.key = note;
                    self.finger.start(&self.touch, note);
                    if kind == StartKind::Legato {
                        self.vel += 0.6 * (velocity - self.vel);
                    } else {
                        self.vel = velocity;
                    }
                    self.env.trigger();
                    (self.gate, self.keyed) = (true, true);
                    self.hand_over(note as f32 + self.finger.bend);
                }
                VoiceEvent::Release { .. } => {
                    self.env.release();
                    self.gate = false;
                }
            }
        }
        let lift = c.get(LIFT);
        let lift = if lift < 0.01 { 0.0 } else { lift };
        if self.keyed && !self.gate && (lift > 0.0 || !self.env.is_active()) {
            self.keyed = false;
            let to = scale.snap(self.hand[1], snap, None, Some(self.pitch));
            self.hand_over(to);
        }

        // --- Pitch: where it should be, then what is left of the slide. ---
        let held = self.held[(self.key & 127) as usize];
        self.finger.follow(&self.touch, self.key, held, c.n, self.sr);
        let (raw, own) = if self.keyed { (self.key as f32 + self.finger.bend, Some(self.key as f32)) } else { (self.hand[1], None) };
        let aim = scale.snap(raw, snap, own, Some(self.note));
        // Small quick movements are a finger's own vibrato: Snap must not swallow them.
        self.slow += (raw - self.slow) * (dt / 0.2).min(1.0);
        let shake = raw - self.slow;
        let shake = if self.keyed { 0.8 * snap * shake * (-(shake / 0.45).powi(2)).exp() } else { 0.0 };
        // Steps of a snapped hand are slid over in a quarter of the glide; unsnapped it is immediate.
        let glide = c.get(GLIDE) * 1e-3;
        let ease = 0.0005 + snap * snap * (0.012 + 0.25 * glide).min(0.12);
        self.note += (aim - self.note) * (1.0 - (-dt / ease).exp());
        if self.gone < 1.0 {
            self.gone = if glide < 0.002 { 1.0 } else { (self.gone + dt / glide).min(1.0) };
        }
        let t = 1.0 - self.gone;
        let was = self.pitch;
        self.pitch = self.note + self.go * t * t * (3.0 - 2.0 * t);
        let pitch = self.pitch + shake;

        // --- Vibrato waits until the pitch stands still. ---
        let speed = (self.pitch - was).abs() / dt;
        self.still = if speed > 5.0 { 0.0 } else { self.still + dt };
        let press = self.finger.pressure * c.get(PRESS);
        let slide = self.finger.slide * c.get(SLIDE);
        let (press, slide) = if self.keyed { (press, slide) } else { (0.0, 0.0) };
        let to = |i: usize, n: usize, v: f32| if c.choice(i) == n { v } else { 0.0 };
        let grow = ((self.still - 0.12) / 0.45).clamp(0.0, 1.0);
        self.swing += (grow * grow * (3.0 - 2.0 * grow) - self.swing) * (dt / 0.05).min(1.0);
        let loose = c.get(LOOSE);
        let d: [f32; 4] = std::array::from_fn(|i| self.drift[i].tick());
        let more = 90.0 * (to(PRESS_TO, 2, press.abs()) + to(SLIDE_TO, 2, slide.abs()) + self.touch.wheel);
        let depth = (c.get(VIBRATO) * self.swing + more) * (1.0 + 0.25 * loose * d[1]);
        self.vib = (self.vib + dt * c.get(VIB_RATE) * (1.0 + 0.10 * loose * d[2])).fract();
        let wave = sin_turns(self.vib);
        let pitch = pitch + (depth * wave + 5.0 * loose * d[0]) / 100.0;
        // Tune comes last: it bends the note, and the scale stays where it is.
        let tune = c.get(TUNE);
        let pitch = pitch + tune;

        // --- Volume. ---
        let mut env = self.env.level();
        for _ in 0..c.n {
            env = self.env.tick();
        }
        if !self.gate && !self.env.is_active() {
            self.alloc.voice_finished(0);
        }
        let dynamics = c.get(DYNAMICS);
        let strike = 1.0 - dynamics * (1.0 - self.vel);
        let effort = match c.choice(PRESS_TO) {
            0 => (0.62 * strike + 0.6 * press).clamp(0.08, 1.2),
            3 => {
                let (p, depth) = (if self.keyed { self.finger.pressure } else { 0.0 }, c.get(PRESS).abs());
                let rest = strike * (1.0 - 0.94 * depth.powf(1.26));
                rest + (1.005 - rest) * p * (2.0 - p)
            }
            _ => 0.72 * strike,
        };
        self.push = env * effort;
        self.lift += (lift - self.lift) * (1.0 - (-dt / 0.02).exp());
        // The louder of the two hands leads, without a corner where they cross.
        let hand = 0.95 * self.lift;
        let loud = (self.push * self.push + hand * hand).sqrt();
        let amp = loud * loud.sqrt() * (1.0 + 0.0022 * depth * wave * 0.6 + 0.05 * loose * d[3]);
        let amp = if amp < 1e-4 { 0.0 } else { amp };

        // --- Sound. ---
        let sounding = amp > 0.0 || self.amp > 0.0;
        let hz = |note: f32| 440.0 * 2f32.powf((note - 69.0) / 12.0);
        let voice = c.get(VOICE);
        let main = hz(pitch).clamp(16.0, 9000.0);
        if sounding {
            let tone = (c.get(TONE) + to(SLIDE_TO, 1, slide) + 0.42 * (loud - 0.55)).clamp(0.0, 1.0);
            // A throat needs harmonics to work on.
            let position = tone + 0.62 * (1.0 - tone) * voice;
            self.parts = match c.choice(HARMONY) {
                0 => [Part::Off, Part::Off],
                1 => [Part::Semis(-12.0), Part::Off],
                2 => [Part::Steps(2), Part::Off],
                3 => [Part::Steps(2), Part::Steps(4)],
                _ => [Part::Steps(-3), Part::Off],
            };
            let count = self.parts.iter().filter(|p| !matches!(p, Part::Off)).count();
            let share = 0.36 / (1.0 + 0.7 * count as f32).sqrt();
            let side = c.get(DOUBLE);
            let off = [2f32.powf((-9.0 - 4.0 * d[1]) / 1200.0), 2f32.powf((8.0 + 4.0 * d[2]) / 1200.0)];
            // The ear wants high notes softer.
            let even = (220.0 / main).powf(0.25).clamp(0.5, 1.5) * share / (1.0 + side * side).sqrt();
            for (i, line) in self.lines.iter_mut().enumerate() {
                let (on, note) = if i == 0 {
                    (1.0, pitch)
                } else {
                    match self.parts[i - 1] {
                        Part::Off => (0.0, pitch),
                        Part::Semis(s) => (0.8, pitch + s),
                        // The slide itself is followed; vibrato and drift come along on top.
                        Part::Steps(k) => (0.8, scale.along(self.pitch, k) + (pitch - self.pitch)),
                    }
                };
                let g = on * amp * even;
                if g > 0.0 || self.levels[i] > 0.0 {
                    line.run(&self.table, hz(note).clamp(16.0, 9000.0), position, (self.levels[i], g), side, off, l, r);
                }
                self.levels[i] = g;
            }
            let air = c.get(AIR) + to(SLIDE_TO, 3, slide.abs());
            self.air.run(0.5 * air * air * amp, self.sr, l, r);
            let vowel = (c.get(VOWEL) + to(PRESS_TO, 1, press) + to(SLIDE_TO, 0, slide)).clamp(0.0, 1.0);
            // VOWELS runs from ee over ah to oo.
            let place = 8.0 * (1.0 - vowel);
            let (i, t) = ((place as usize).min(7), place - (place as usize).min(7) as f32);
            let first = VOWELS[i].freq[0] + (VOWELS[i + 1].freq[0] - VOWELS[i].freq[0]) * t;
            // A singer opens the mouth before the note climbs past the first resonance.
            let size = (main * 1.02 / first).max(1.12);
            self.mouth.run(voice, place, size.min(4.0), self.sr, l, r);
            for (side, x) in l.iter_mut().zip(r.iter_mut()).map(|(a, b)| [a, b]).flat_map(|v| v.into_iter().enumerate()) {
                self.dc[side] += 0.001 * (*x - self.dc[side]);
                *x = fast_tanh(*x - self.dc[side]);
            }
            self.ring = 6.0 * self.sr;
        }
        self.amp = amp;

        // --- Room and level. ---
        let room = c.get(ROOM);
        if room > 0.0 && self.ring > 0.0 {
            self.plate.set(1.2 + 2.2 * room, 18.0, 8000.0, 4600.0, 0.5);
            let (mut wet, step) = (self.wet, (0.95 * room * room.sqrt() - self.wet) / c.n as f32);
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                wet += step;
                let (a, b) = self.plate.tick(*l, *r);
                *l += a * wet;
                *r += b * wet;
            }
            self.wet = wet;
            self.ring -= c.n as f32;
        }
        let mut level = c.ramp_db(LEVEL);
        for (l, r) in l.iter_mut().zip(r) {
            let g = level.tick();
            *l *= g;
            *r *= g;
        }

        // --- What the picture and agents see. ---
        c.viz.set(0, if amp > 0.0 { main } else { 0.0 });
        c.viz.set(1, loud);
        c.viz.set(2, raw);
        // The picture shows the place on the scale, before Tune.
        c.viz.set(3, pitch - tune);
        for (i, p) in self.parts.iter().enumerate() {
            c.viz.set(4 + i, match p {
                Part::Off => -1.0,
                Part::Semis(s) => pitch - tune + s,
                Part::Steps(k) => scale.along(self.pitch, *k) + pitch - tune - self.pitch,
            });
        }
        c.viz.set(7, self.pitch + tune);
        c.viz.set(6, if self.keyed { self.key as f32 } else { -1.0 });
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "wand",
        name: "Wand",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "A lead without frets, for a finger or a hand in the air",
        guide: "Use Wand for theremin lines, wordless voices, sliding leads and basses, and for playing with the camera. Two ways to play. With keys or pads: each key plays its own note, legato notes slide in Glide time, pressure is the volume, and bending a pad moves through the scale as strongly as Snap says. Without keys: Hand is the pitch between Lowest note and Octaves above it, Lift is the volume; connect Hand to a camera hand height and Lift to hand open, or draw both. Set Root and Scale first when using Snap or Harmony. Tone goes from whistle to string, Voice adds a throat and Vowel says what it sings. Vibrato waits until the pitch stands still. Tune shifts what sounds without leaving the scale's steps, so a movement or a hand can bend a held note. Snap 0 with Glide 200 is a theremin, Snap 100 with Glide 0 a flute with steps.",
        params: PARAMS,
        presets: &[
            Preset { name: "Moon song", desc: "Wordless voice that slides between notes; push to open up", values: &[("voice", 0.75), ("vowel", 0.38), ("tone", 0.4), ("double", 0.35), ("glide", 130.0), ("release", 320.0), ("room", 0.55), ("vibrato", 34.0)] },
            Preset { name: "Old theremin", desc: "Bare valve tone with a trembling hand, no scale at all", values: &[("snap", 0.0), ("tone", 0.25), ("voice", 0.0), ("glide", 220.0), ("release", 260.0), ("vibrato", 55.0), ("looseness", 0.7), ("double", 0.0), ("air", 0.03), ("room", 0.45), ("slide_to", 1.0), ("slide", 0.4)] },
            Preset { name: "Hand in the air", desc: "Plays without keys: move Hand, and give Lift to the camera", values: &[("lift", 0.6), ("snap", 0.8), ("octaves", 2.0), ("lowest", 57.0), ("harmony", 1.0), ("voice", 0.5), ("tone", 0.45), ("glide", 100.0), ("double", 0.5), ("room", 0.5)] },
            Preset { name: "Finger is the volume", desc: "Bowed line that grows from quiet to full under one finger", values: &[("press_to", 3.0), ("press", 0.8), ("tone", 0.75), ("voice", 0.2), ("vowel", 0.5), ("attack", 30.0), ("release", 250.0), ("glide", 90.0), ("room", 0.4)] },
            Preset { name: "Three sisters", desc: "One finger sings three parts that stay in the scale", values: &[("harmony", 3.0), ("scale", 1.0), ("root", 0.0), ("voice", 0.85), ("vowel", 0.45), ("tone", 0.45), ("double", 0.3), ("glide", 110.0), ("release", 300.0), ("room", 0.45), ("vibrato", 20.0)] },
            Preset { name: "Someone whistling", desc: "Pure tone with breath, best above C5", values: &[("tone", 0.0), ("voice", 0.0), ("air", 0.55), ("glide", 60.0), ("attack", 25.0), ("release", 90.0), ("vibrato", 30.0), ("double", 0.0), ("room", 0.4), ("level", 3.0), ("slide_to", 2.0), ("slide", 0.5)] },
            Preset { name: "Sliding bass", desc: "Round low line; short glide, says wow when pushed", values: &[("tone", 0.6), ("voice", 0.45), ("vowel", 0.05), ("press_to", 1.0), ("press", 0.5), ("glide", 70.0), ("release", 80.0), ("attack", 3.0), ("vibrato", 0.0), ("double", 0.1), ("room", 0.05), ("lowest", 28.0), ("dynamics", 0.4)] },
            Preset { name: "Between the keys", desc: "Rast from D with quarter tones; bend a pad to find them", values: &[("scale", 10.0), ("root", 2.0), ("snap", 0.75), ("tone", 0.65), ("voice", 0.35), ("vowel", 0.62), ("glide", 60.0), ("attack", 6.0), ("vibrato", 22.0), ("room", 0.3)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch", unit: "Hz", desc: "Pitch of the line now, 0 when silent." },
            MeterSpec { slot: 1, id: "loudness", unit: "", desc: "How hard it is played, 0 to about 1." },
            MeterSpec { slot: 7, id: "note", unit: "", desc: "Pitch as a MIDI note with fractions; 60 is middle C. Vibrato is left out." },
        ],
        sidechain: false,
        new: || Box::new(Wand::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
