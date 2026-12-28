//! Mosaic: twelve small engines behind the same three knobs.

pub mod engines;
mod lanes;
mod pool;
mod view;

use ct_core::*;
use ct_dsp::reverb::Plate;
use ct_dsp::synth::{Adsr, StartKind, VoiceEvent};
use ct_dsp::util::{Rng, midi_to_hz, sin_turns};
use ct_ui::Plugin;
use engines::{Engine, NAMES, Turn};
use lanes::{Twin, sine};
use pool::{Pool, VOICES};

params! {
    ENGINE = P::choice("engine", "Engine", NAMES, 4).desc("What makes the sound. All engines share the three knobs that follow. Click a tile to change it, even while notes sound.");
    STRUCTURE = P::pct("structure", "Structure", 0.42).desc("What the sound is made of: the interval, the chord, the vowel, the material. The pad's lower edge names it for each engine. In Mouth it opens the mouth, from oo and ee to a wide ah.");
    BRIGHT = P::pct("brightness", "Brightness", 0.36).desc("How much of the high end is heard: filter, folds, modulation depth or mallet, by engine.");
    TEXTURE = P::pct("texture", "Texture", 0.14).desc("From calm to restless: pulse width, turbulence, breath, scrape, grain density or bit crush, by engine.");
    SNAP = P::bipolar("snap", "Snap", 0.3).desc("Opens Brightness at the start of a note and lets it close again. Negative values start dark and open up.");
    DRIFT = P::pct("drift", "Drift", 0.22).desc("Lets all three knobs wander, differently for every note, so that a held chord stays alive.");
    DECAY = P::skew("decay", "Decay", 30.0, 12_000.0, 1200.0, 2200.0).unit(Unit::Ms).desc("How long a note takes to settle to Sustain. For Pluck and Bars it is how long they ring.");
    RELEASE = P::skew("release", "Release", 10.0, 8000.0, 700.0, 700.0).unit(Unit::Ms).desc("How long a note takes to die away after you let go.");
    ATTACK = P::skew("attack", "Attack", 1.0, 4000.0, 120.0, 8.0).unit(Unit::Ms).group("Shape").desc("How long a note takes to reach full level.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.75).group("Shape").desc("Level of a held note after the decay. Zero makes plucks of any engine.");
    SNAP_MS = P::skew("snap_time", "Snap time", 10.0, 4000.0, 250.0, 350.0).unit(Unit::Ms).group("Shape").desc("How quickly Snap wears off.");
    COLOUR = P::pct("colour", "Colour", 0.35).group("Shape").desc("Makes quiet moments darker, as in struck wood: the note loses its high end while it fades.");
    SUB = P::pct("sub", "Sub", 0.12).group("Shape").desc("Adds a sine one octave below the note.");
    RATE = P::skew("drift_rate", "Drift rate", 0.02, 12.0, 1.0, 0.35).unit(Unit::Hz).group("Motion").desc("How fast Drift wanders. Slow is weather, fast is a tremble.");
    SCATTER = P::pct("scatter", "Scatter", 0.12).group("Motion").desc("Starts every note at a slightly different place, so that repeated notes are never the same twice.");
    WIDTH = P::pct("width", "Width", 0.6).group("Motion").desc("Spreads the notes and the two sides of each engine. Zero is mono.");
    PRESS_TO = P::choice("press_to", "Press to", &["Dig in", "Brightness", "Texture", "Structure", "Vibrato", "Swell"], 0).group("Touch").desc("What pushing harder on a held pad does. Dig in raises Brightness and Texture together. Swell makes the note's level follow your finger: all but silent at a depth of 100 %, playable without pressure at 80 %.");
    PRESS = P::bipolar("press", "Press depth", 0.6).group("Touch").desc("How strongly pressure acts. Negative values turn it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Structure", "Brightness", "Texture"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
    VEL = P::pct("velocity", "Velocity", 0.6).group("Touch").desc("How much playing harder makes notes louder, brighter and rougher.");
    VMODE = P::choice("voices", "Voices", &["Poly", "Mono", "Legato"], 0).group("Voice").desc("Poly plays eight notes. Mono plays one and restarts it. Legato slides between overlapping notes without a new attack.");
    GLIDE = P::skew("glide", "Glide", 0.0, 2000.0, 150.0, 0.0).unit(Unit::Ms).group("Voice").desc("Time to slide from the last note to the next.");
    SPACE = P::pct("space", "Space", 0.24).group("Voice").desc("A built-in plate reverb. Turn it off if you use one of your own.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Voice").desc("Output level, to match this sound to the rest of the song.");
}

/// Slots: four per voice (structure, brightness, texture, level), then these.
pub const PER_VOICE: usize = 4;
pub const SOUNDING: usize = 32;
pub const NEWEST: usize = 33;
pub const NOW: usize = 34; // three slots: the newest note's three knobs

struct Voice {
    engine: Engine,
    amp: Adsr,
    envelope: [f32; 4],
    gate: Twin,
    knobs: [f32; 3],
    /// Phases and rates of the drift, new for every note.
    walk: [[f32; 2]; 3],
    pace: [f32; 3],
    offset: [f32; 3],
    snap: f32,
    vel: f32,
    vib: f32,
    sub: f32,
    pan: f32,
    hz: f32,
    level: f32,
    /// Gain that dips to zero while the engine is exchanged.
    swap: f32,
    strike: Option<f32>,
    fresh: bool,
}

struct Mosaic {
    sr: f32,
    pool: Pool,
    voices: Vec<Voice>,
    newest: usize,
    turn: usize,
    plate: Plate,
    idle: f32,
    rng: Rng,
}

const PLATE_S: f32 = 2.2;

impl Mosaic {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            pool: Pool::new(),
            voices: (0..VOICES)
                .map(|k| Voice {
                    engine: Engine::new(k as u64 * 31 + 7),
                    amp: Adsr::new(),
                    envelope: [f32::NAN; 4],
                    gate: Twin::default(),
                    knobs: [0.0; 3],
                    walk: [[0.0; 2]; 3],
                    pace: [1.0; 3],
                    offset: [0.0; 3],
                    snap: 0.0,
                    vel: 0.0,
                    vib: 0.0,
                    sub: 0.0,
                    pan: 0.0,
                    hz: 220.0,
                    level: 0.0,
                    swap: 1.0,
                    strike: None,
                    fresh: true,
                })
                .collect(),
            newest: 0,
            turn: 0,
            plate: Plate::new(),
            idle: f32::MAX,
            rng: Rng::new(0x7469_6C65),
        }
    }
}

impl Processor for Mosaic {
    fn prepare(&mut self, sr: f32) {
        *self = Self::new();
        self.sr = sr;
        self.pool.prepare(sr);
        for v in &mut self.voices {
            v.engine.prepare(sr);
            v.amp.prepare(sr);
        }
        self.plate.prepare(sr);
        self.plate.set(PLATE_S, 18.0, 8500.0, 4000.0, 0.5);
    }
    fn reset(&mut self) {
        self.pool.prepare(self.sr);
        self.voices.iter_mut().for_each(|v| v.amp.reset());
        self.plate.reset();
        self.idle = f32::MAX;
        self.rng = Rng::new(0x7469_6C65);
    }
    fn tail(&self) -> f32 {
        10.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, self.sr);
        let secs = n as f32 / sr;
        let kind = c.choice(ENGINE);
        // Pluck and Bars die by themselves, so the envelope stays out of their way.
        let struck = kind == 7 || kind == 8;
        self.pool.set_mode(c.choice(VMODE), c.get(GLIDE));
        let (voices, newest, turn, rng) = (&mut self.voices, &mut self.newest, &mut self.turn, &mut self.rng);
        self.pool.begin(c.notes, n, sr, |e| match e {
            VoiceEvent::Start { voice, velocity, kind: how, .. } => {
                let v = &mut voices[voice];
                *newest = voice;
                if how == StartKind::Legato {
                    return;
                }
                if how == StartKind::Fresh {
                    v.engine.reset(kind);
                    v.amp.reset();
                    v.gate.clear();
                    (v.fresh, v.swap, v.vib, v.sub) = (true, 1.0, 0.0, 0.0);
                    v.walk = std::array::from_fn(|_| [rng.uniform(), rng.uniform()]);
                    v.pace = std::array::from_fn(|_| rng.range(0.7, 1.4));
                    // Notes take their places from the middle outwards, left and right in turn.
                    *turn += 1;
                    v.pan = [0.0, -0.5, 0.5, -0.25, 0.25, -0.8, 0.8, 0.1][*turn % 8];
                }
                v.offset = std::array::from_fn(|_| rng.bipolar());
                (v.vel, v.snap, v.strike) = (velocity, 1.0, Some(velocity));
                v.amp.trigger();
            }
            VoiceEvent::Release { voice } => voices[voice].amp.release(),
        });

        let to = |i: usize, k: usize, v: f32| if c.choice(i) == k { v } else { 0.0 };
        let ease = |ms: f32| 1.0 - (-1000.0 * secs / ms).exp();
        let (settle, snap) = (ease(7.0), (-4.0 * 1000.0 * secs / c.get(SNAP_MS)).exp());
        let envelope = [if struck { 1.0 } else { c.get(ATTACK) }, c.get(DECAY),
                        if struck { 1.0 } else { c.get(SUSTAIN) }, c.get(RELEASE)];
        let (drift, scatter, colour, sub, width) = (c.get(DRIFT), c.get(SCATTER), c.get(COLOUR), c.get(SUB), c.get(WIDTH));
        let step = 1.0 / n as f32;
        let mut sounding = 0;

        for (i, v) in self.voices.iter_mut().enumerate() {
            let slot = i * PER_VOICE;
            if !self.pool.va.is_active(i) {
                c.viz.set(slot + 3, 0.0);
                continue;
            }
            sounding += 1;
            let f = self.pool.finger[i];
            let (press, slide) = (f.pressure * c.get(PRESS), f.slide * c.get(SLIDE));
            let shake = 0.6 * to(PRESS_TO, 4, press.abs()) + 0.35 * self.pool.touch.wheel;
            v.vib = (v.vib + 5.4 * secs).fract();
            let hz = midi_to_hz(self.pool.pitch[i] + shake * sin_turns(v.vib)).min(0.4 * sr);

            // Where this note's three knobs stand now.
            v.snap *= snap;
            let hard = c.get(VEL) * (v.vel - 0.8);
            let mut knobs = [c.get(STRUCTURE), c.get(BRIGHT), c.get(TEXTURE)];
            for (k, knob) in knobs.iter_mut().enumerate() {
                let w = &mut v.walk[k];
                w[0] = (w[0] + c.get(RATE) * v.pace[k] * secs).fract();
                w[1] = (w[1] + c.get(RATE) * v.pace[k] * 0.618 * secs).fract();
                // A knob at zero should mean none, so drift fades out towards the bottom end.
                let room = (*knob * 4.0).min(1.0);
                *knob += (drift * 0.14 * (sin_turns(w[0]) + sin_turns(w[1])) + scatter * 0.25 * v.offset[k]) * room;
            }
            knobs[0] += to(PRESS_TO, 3, press) + to(SLIDE_TO, 0, slide);
            knobs[1] += 0.8 * hard + 0.5 * c.get(SNAP) * v.snap + 0.6 * to(PRESS_TO, 0, press) + to(PRESS_TO, 1, press) + to(SLIDE_TO, 1, slide);
            knobs[2] += 0.12 * hard + 0.4 * to(PRESS_TO, 0, press) + to(PRESS_TO, 2, press) + to(SLIDE_TO, 2, slide);

            let mut swell = 1.0;
            if c.choice(PRESS_TO) == 5 {
                let d = c.get(PRESS).abs();
                let p = if c.get(PRESS) < 0.0 { 1.0 - f.pressure } else { f.pressure };
                // Never quite silent, so that an unpressed note can be found.
                swell = 1.0 - d + d * (0.05 + p.powf(1.4) * 1.25);
            }
            let level = (1.0 + 1.25 * hard).max(0.05) * swell;
            // Per voice so an idle voice picks up automation on its next attack.
            if v.envelope != envelope {
                v.amp.set(envelope[0], envelope[1], envelope[2], envelope[3]);
                v.envelope = envelope;
            }

            let first = std::mem::replace(&mut v.fresh, false);
            if first {
                v.knobs = knobs.map(|k| k.clamp(0.0, 1.0));
                (v.hz, v.level) = (hz, level);
            }
            let from = v.knobs;
            for (now, want) in v.knobs.iter_mut().zip(knobs) {
                *now += (want.clamp(0.0, 1.0) - *now) * settle;
            }
            // A new engine enters a sounding note through a dip of 4 ms.
            let swap = v.swap;
            v.swap = if v.engine.kind == kind { (swap + secs / 0.004).min(1.0) } else { (swap - secs / 0.004).max(0.0) };
            let (fade0, fade1) = self.pool.fade[i];
            let mut amp = [0.0f32; 32];
            for (j, a) in amp[..n].iter_mut().enumerate() {
                let t = (j + 1) as f32 * step;
                *a = v.amp.tick() * (v.level + (level - v.level) * t) * (fade0 + (fade1 - fade0) * t) * (swap + (v.swap - swap) * t);
            }
            let turn = Turn {
                n,
                sr,
                hz: (v.hz, hz),
                structure: (from[0], v.knobs[0]),
                bright: (from[1], v.knobs[1]),
                texture: (from[2], v.knobs[2]),
                strike: v.strike.take(),
                ring: c.get(DECAY) / 1000.0,
            };
            (v.hz, v.level) = (hz, level);
            let (mut a, mut b) = ([0.0f32; 32], [0.0f32; 32]);
            v.engine.render(&turn, &amp, &mut a, &mut b);

            // Quiet is dark: the gate's cutoff follows the envelope. Then the sub and the place.
            let shade = colour * (1.0 - v.amp.level().min(1.0)).powi(2);
            let cut = (20_000.0 * (-(shade * 6.5)).exp2()).max(hz * 1.2).min(0.45 * sr);
            v.gate.set(cut, 0.6, sr);
            let low = 0.5 * hz / sr;
            let place = v.pan * width * 0.7;
            let (gl, gr) = (((1.0 - place) * 0.5).sqrt() * 1.414, ((1.0 + place) * 0.5).sqrt() * 1.414);
            for (a, b) in a[..n].iter_mut().zip(&mut b[..n]) {
                [*a, *b] = v.gate.tick([*a, *b]).0;
            }
            let turned = v.sub;
            v.sub = (v.sub + low * n as f32).fract();
            for j in 0..n {
                let s = sine(turned + low * (j as i32) as f32) * sub * amp[j] * 0.8;
                let (x, y) = (a[j], b[j]);
                let (m, d) = ((x + y) * 0.5, (x - y) * 0.5 * width * 1.5);
                l[j] += ((m + d) * gl + s) * 0.18;
                r[j] += ((m - d) * gr + s) * 0.18;
            }
            for (k, x) in v.knobs.into_iter().chain([v.amp.level() * level]).enumerate() {
                c.viz.set(slot + k, x);
            }
            if v.swap <= 0.0 && v.engine.kind != kind {
                v.engine.reset(kind);
                v.strike = Some(0.6 * v.vel);
            }
            if !v.amp.is_active() {
                self.pool.va.voice_finished(i);
            }
            if i == self.newest {
                (0..3).for_each(|k| c.viz.set(NOW + k, v.knobs[k]));
            }
        }
        c.viz.set(SOUNDING, sounding as f32);
        c.viz.set(NEWEST, self.newest as f32);

        self.idle = if sounding > 0 { 0.0 } else { self.idle + secs };
        let (mut level, mut space) = (c.ramp_db(LEVEL), c.ramp(SPACE));
        let ringing = self.idle < 2.0 * PLATE_S;
        for (l, r) in l.iter_mut().zip(r) {
            let (g, wet) = (level.tick(), space.tick());
            let (a, b) = if ringing { self.plate.tick(*l, *r) } else { (0.0, 0.0) };
            *l = (*l + a * wet * 0.9) * g;
            *r = (*r + b * wet * 0.9) * g;
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "mosaic",
        name: "Mosaic",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Twelve small engines behind the same three knobs",
        guide: "Use Mosaic when you want a new sound quickly. Pick one of twelve engines, then play three knobs: Structure is what the sound is made of, Brightness how much high end it has, Texture how restless it is. They mean the same in every engine, so changing the engine keeps the intent of a patch. For keys use Ratio, Pluck or Bars; for pads Mouth, Swarm, Partials or Air; for bass Pair, Fold or Digital with Sub up; for rhythm and haze Dust. Press on a pad digs in (brighter and rougher), slide moves Structure.",
        params: PARAMS,
        presets: &[
            Preset { name: "Talking pad", desc: "Soft choir whose vowels drift apart; press to open the mouth", values: &[("engine", 4.0), ("structure", 0.35), ("press_to", 3.0), ("press", 0.6), ("brightness", 0.4), ("texture", 0.2), ("snap", 0.0), ("drift", 0.6), ("drift_rate", 0.18), ("attack", 450.0), ("sustain", 0.95), ("release", 1800.0), ("space", 0.45), ("width", 0.9), ("level", -1.2)] },
            Preset { name: "Clay marimba", desc: "Struck bars from felt to steel, by how hard you play", values: &[("engine", 8.0), ("structure", 0.33), ("brightness", 0.35), ("texture", 0.0), ("snap", 0.0), ("drift", 0.05), ("decay", 1800.0), ("release", 500.0), ("velocity", 0.9), ("press_to", 2.0), ("press", 0.8), ("space", 0.2), ("sub", 0.0), ("level", -0.2)] },
            Preset { name: "Folded bass", desc: "Mono bass that folds over itself when you lean on it", values: &[("engine", 2.0), ("structure", 0.3), ("brightness", 0.26), ("texture", 0.08), ("snap", 0.55), ("snap_time", 220.0), ("drift", 0.08), ("sub", 0.5), ("sustain", 0.8), ("release", 120.0), ("voices", 2.0), ("glide", 45.0), ("space", 0.04), ("width", 0.25)] },
            Preset { name: "Glass tines", desc: "Bright two-operator keys with a hard, clean strike", values: &[("engine", 3.0), ("structure", 0.4), ("brightness", 0.3), ("texture", 0.05), ("snap", 0.5), ("snap_time", 180.0), ("attack", 1.0), ("decay", 2600.0), ("sustain", 0.0), ("release", 600.0), ("velocity", 0.9), ("colour", 0.5), ("sub", 0.0), ("level", -0.3)] },
            Preset { name: "Wind lead", desc: "Played by pressure: quiet breath swells with your finger", values: &[("engine", 9.0), ("structure", 0.0), ("brightness", 0.45), ("texture", 0.12), ("snap", 0.0), ("attack", 40.0), ("sustain", 1.0), ("release", 350.0), ("press_to", 5.0), ("press", 0.8), ("slide_to", 1.0), ("space", 0.5), ("sub", 0.0), ("level", 1.5)] },
            Preset { name: "Swarm wall", desc: "Wide, loud stack of saws; press for turbulence", values: &[("engine", 1.0), ("structure", 0.55), ("brightness", 0.62), ("texture", 0.12), ("snap", 0.25), ("attack", 4.0), ("sustain", 0.85), ("release", 400.0), ("press_to", 2.0), ("width", 1.0), ("space", 0.25), ("sub", 0.35), ("level", 0.0)] },
            Preset { name: "Rain on tin", desc: "Grains of the held chord fall faster the harder you press", values: &[("engine", 10.0), ("structure", 0.5), ("brightness", 0.35), ("texture", 0.45), ("snap", 0.0), ("drift", 0.5), ("sustain", 1.0), ("release", 1500.0), ("press_to", 2.0), ("press", 0.9), ("width", 1.0), ("space", 0.5), ("sub", 0.0), ("level", 1.7)] },
            Preset { name: "Prepared string", desc: "Plucked near the bridge, then scraped under pressure", values: &[("engine", 7.0), ("structure", 0.8), ("brightness", 0.6), ("texture", 0.0), ("snap", 0.0), ("drift", 0.1), ("decay", 3500.0), ("release", 250.0), ("press_to", 2.0), ("press", 1.0), ("space", 0.22), ("sub", 0.05), ("level", -2.2)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: SOUNDING, id: "voices", unit: "", desc: "Notes sounding now, 0 to 8." },
            MeterSpec { slot: NOW, id: "structure_now", unit: "", desc: "Structure of the newest note from 0 to 1, with drift and touch." },
            MeterSpec { slot: NOW + 1, id: "brightness_now", unit: "", desc: "Brightness of the newest note from 0 to 1, with snap, velocity and touch." },
            MeterSpec { slot: NOW + 2, id: "texture_now", unit: "", desc: "Texture of the newest note from 0 to 1, with drift and touch." },
        ],
        sidechain: false,
        new: || Box::new(Mosaic::new()),
    },
    hero: view::hero,
    hero_params: &[],
};
