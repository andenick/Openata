//! Bend: phase distortion with two lines.

mod down;
mod hands;
mod line;
mod picture;

use ct_core::*;
use ct_dsp::delay::ModDelay;
use ct_dsp::util::DcBlock;
use ct_ui::Plugin;
use hands::Hands;
use line::{Core, NAMES, Sound};

params! {
    SHAPE_A = P::choice("shape_a", "Shape A", NAMES, 0).desc("What the first line bends a sine into. Saw is bright, Square hollow, Pulse thin, Double an octave with a growl. The Comb shapes whistle like a resonant filter.");
    SHAPE_B = P::choice("shape_b", "Shape B", NAMES, 5).desc("The same for the second line. Blend decides how much of it is heard.");
    DIST = P::pct("distortion", "Distortion", 0.3).desc("How far the sine is bent where the sound settles. 0 is a pure sine, full is as bright as the shape gets. This is the brightness control.");
    RES = P::pct("resonance", "Resonance", 0.3).desc("Adds a whistle that climbs through the harmonics as the distortion opens, like a filter about to sing.");
    SWEEP = P::bipolar("sweep", "Sweep", 0.45).desc("How far each note opens beyond Distortion before it settles. Left of centre it starts dark and brightens.");
    TIME = P::ms("sweep_time", "Sweep time", 20.0, 10000.0, 900.0).desc("How long the sweep takes to settle. 100 ms is a pluck, 1 s a sigh, 5 s a slow sunset.");
    BLEND = P::pct("blend", "Blend", 0.42).desc("From line A to line B.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -8.0).desc("Output level. At -8 dB a chord of four stays clear of the ceiling.");
    INTERVAL = P::lin("interval", "B interval", -24.0, 24.0, 0.0).unit(Unit::Semi).group("Lines").desc("Pitch of line B against line A. 12 is an octave up, 7 a fifth. With Ring, odd values make bells.");
    DETUNE = P::skew("detune", "Detune", 0.0, 50.0, 12.0, 9.0).unit(Unit::Cents).group("Lines").desc("Difference in tuning between the lines. A few cents breathe slowly, 20 is wide and sour.");
    OFFSET = P::bipolar("b_offset", "B offset", 0.0).group("Lines").desc("Makes line B brighter or duller than line A, so that the two move at different heights.");
    RING = P::pct("ring", "Ring", 0.0).group("Lines").desc("Multiplies the lines with each other. Hollow on the same pitch, clangorous when B interval is not an octave. The level stays about the same.");
    CHORUS = P::pct("chorus", "Chorus", 0.4).group("Lines").desc("A slow stereo chorus that makes thin sounds wide.");
    PRESS_TO = P::choice("press_to", "Press to", &["Distortion", "Resonance", "Vibrato", "Swell", "Ring"], 0).group("Touch").desc("What pushing into a held pad does. Distortion also lifts notes that have faded. Swell makes notes start quiet and lets the finger bring them in.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. Negative turns it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Blend", "Resonance", "Distortion"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
    ATTACK = P::skew("attack", "Attack", 0.5, 5000.0, 200.0, 3.0).unit(Unit::Ms).group("Envelope").desc("Time for the note to reach full level.");
    DECAY = P::skew("decay", "Decay", 5.0, 10000.0, 900.0, 1600.0).unit(Unit::Ms).group("Envelope").desc("Time to fall towards the sustain level.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.65).group("Envelope").desc("Level while the key stays down. 0 makes plucked sounds.");
    RELEASE = P::skew("release", "Release", 5.0, 10000.0, 600.0, 380.0).unit(Unit::Ms).group("Envelope").desc("Time to fade after the key is let go.");
    RISE = P::skew("sweep_rise", "Sweep rise", 0.0, 3000.0, 150.0, 0.0).unit(Unit::Ms).group("Envelope").desc("Time for the sweep to open before it falls. 60 ms gives brass, longer gives slow wah.");
    VELOCITY = P::pct("velocity", "Velocity", 0.6).group("Voices").desc("How much playing harder opens the distortion and lifts the level.");
    WIDTH = P::pct("width", "Width", 0.6).group("Voices").desc("Places line A to the left and line B to the right.");
    MODE = P::choice("mode", "Play", &["Poly", "Mono", "Legato"], 0).group("Voices").desc("Poly plays chords. Mono restarts every note. Legato slides between overlapping notes without a new attack.");
    GLIDE = P::skew("glide", "Glide", 0.0, 1000.0, 120.0, 0.0).unit(Unit::Ms).group("Voices").desc("Time to slide from one note to the next.");
    TUNE = P::lin("tune", "Tune", -24.0, 24.0, 0.0).unit(Unit::Semi).group("Voices").desc("Moves the whole keyboard up or down, also while notes sound: let a movement or the camera bend a held chord.");
}

fn sound(p: &dyn Fn(usize) -> f32, wheel: f32) -> Sound {
    Sound {
        tune: p(TUNE),
        shape: [p(SHAPE_A) as usize % NAMES.len(), p(SHAPE_B) as usize % NAMES.len()],
        dist: p(DIST),
        offset: p(OFFSET),
        res: p(RES),
        sweep: p(SWEEP),
        time: p(TIME),
        rise: p(RISE),
        blend: p(BLEND),
        interval: p(INTERVAL),
        detune: p(DETUNE),
        ring: p(RING),
        width: p(WIDTH),
        env: [p(ATTACK), p(DECAY), p(SUSTAIN), p(RELEASE)],
        velocity: p(VELOCITY),
        press_to: p(PRESS_TO) as usize,
        press: p(PRESS),
        slide_to: p(SLIDE_TO) as usize,
        slide: p(SLIDE),
        wheel,
    }
}

struct Bend {
    hands: Hands<{ line::VOICES }>,
    core: Core,
    chorus: [ModDelay; 2],
    dc: [DcBlock; 2],
}

impl Processor for Bend {
    fn prepare(&mut self, sr: f32) {
        self.hands.prepare(sr);
        self.core.prepare(sr);
        for (k, d) in self.chorus.iter_mut().enumerate() {
            d.prepare(sr, 30.0);
            d.set(8.0 + 2.0 * k as f32, 2.0, 0.55, 0.0);
            d.lfo().set_phase_offset(0.27 * k as f32);
        }
        self.dc.iter_mut().for_each(|d| d.prepare(sr));
        self.reset();
    }
    fn reset(&mut self) {
        self.hands.reset();
        self.core.reset();
        self.chorus.iter_mut().for_each(ModDelay::reset);
        self.dc.iter_mut().for_each(DcBlock::reset);
    }
    fn tail(&self) -> f32 {
        5.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        self.core.sound = sound(&|i| c.get(i), self.hands.touch.wheel);
        self.hands.run(c, c.choice(MODE), c.get(GLIDE), &mut self.core);
        let (mut wet, mut level) = (c.ramp(CHORUS), c.ramp_db(LEVEL));
        let (mut l, mut r) = (l, r);
        if !self.core.finish(l, r) {
            l.fill(0.0);
            r.fill(0.0);
            // Nothing sounds and the chorus has run empty.
            (l, r) = (&mut [], &mut []);
        }
        for (l, r) in l.iter_mut().zip(r) {
            let (w, g) = (0.75 * wet.tick(), 0.62 * level.tick());
            let (x, y) = (self.dc[0].tick(*l), self.dc[1].tick(*r));
            let (a, b) = (self.chorus[0].tick(x), self.chorus[1].tick(y));
            let g = g * (1.0 - 0.28 * w);
            (*l, *r) = ((x + w * a) * g, (y + w * b) * g);
        }
        let v = self.hands.newest;
        let on = self.hands.is_active(v);
        c.viz.set(0, self.hands.sounding() as f32);
        for i in 0..3 {
            c.viz.set(1 + i, if on { self.core.seen[v][i] } else { 0.0 });
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "bend",
        name: "Bend",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Phase distortion synth with two lines",
        guide: "Use Bend for glassy sweeps, hollow basses, thin funky leads, toy brass and resonant pads that sound like a filter but cut cleaner. A sine is bent into a brighter wave; Distortion is where that settles, Sweep is how far each note opens first, and Sweep time how long it takes to come back. Choose two shapes, then Blend them. For a filter-like sweep take a Comb shape or raise Resonance above 40 %. For bass use Saw or Square, Sweep time 150 to 400 ms, B interval -12 and Legato. For bells set Ring to 60 % or more and B interval to 7 or 14. Press into a held pad to bend further. Tune moves held chords when a movement or the camera turns it. The bend meter shows the distortion of the newest note right now.",
        params: PARAMS,
        presets: &[
            Preset { name: "Plastic sunset", desc: "Wide resonant pad that slowly closes, for chords", values: &[("shape_b", 6.0), ("distortion", 0.24), ("sweep", 0.6), ("sweep_time", 4200.0), ("sweep_rise", 180.0), ("attack", 90.0), ("sustain", 0.9), ("release", 1400.0), ("chorus", 0.65), ("resonance", 0.45), ("detune", 12.0), ("level", -8.3)] },
            Preset { name: "Rubber band", desc: "Funky plucked bass with a quick snap", values: &[("shape_b", 1.0), ("interval", -12.0), ("distortion", 0.18), ("sweep", 0.7), ("sweep_time", 260.0), ("sustain", 0.4), ("decay", 700.0), ("release", 90.0), ("chorus", 0.0), ("width", 0.0), ("mode", 2.0), ("glide", 35.0), ("detune", 0.0)] },
            Preset { name: "Toy brass", desc: "Bright synthetic horns that bloom after the attack", values: &[("shape_b", 0.0), ("distortion", 0.45), ("resonance", 0.08), ("sweep", 0.38), ("sweep_time", 700.0), ("sweep_rise", 70.0), ("attack", 18.0), ("sustain", 0.85), ("release", 220.0), ("detune", 14.0), ("width", 0.8)] },
            Preset { name: "Glass organ", desc: "Hollow, steady tone for arpeggios and pop chords", values: &[("shape_a", 1.0), ("shape_b", 3.0), ("distortion", 0.3), ("resonance", 0.0), ("sweep", 0.2), ("sweep_time", 90.0), ("sustain", 1.0), ("release", 160.0), ("interval", 12.0), ("blend", 0.35)] },
            Preset { name: "Whistling comb", desc: "Lead that screams when pressed; resonance follows the finger", values: &[("shape_a", 5.0), ("shape_b", 7.0), ("resonance", 0.9), ("distortion", 0.3), ("sweep", 0.3), ("sweep_time", 500.0), ("press", 0.7), ("mode", 2.0), ("glide", 60.0), ("sustain", 0.95), ("chorus", 0.2)] },
            Preset { name: "Ice bells", desc: "Ring-modulated bells for sparse melodies", values: &[("shape_a", 0.0), ("shape_b", 2.0), ("ring", 0.8), ("interval", 14.0), ("distortion", 0.05), ("sweep", 0.4), ("sweep_time", 1600.0), ("sustain", 0.0), ("decay", 4500.0), ("release", 2500.0), ("resonance", 0.1), ("blend", 0.3)] },
            Preset { name: "Breath and bow", desc: "Quiet until pressed; pressure brings the note in and holds it", values: &[("shape_a", 4.0), ("shape_b", 0.0), ("press_to", 3.0), ("press", 0.8), ("sustain", 1.0), ("distortion", 0.35), ("sweep", 0.1), ("release", 500.0), ("chorus", 0.5), ("velocity", 0.3)] },
            Preset { name: "Opening door", desc: "Starts as a sine and brightens for seconds, for drones and builds", values: &[("shape_a", 2.0), ("shape_b", 6.0), ("distortion", 0.8), ("sweep", -0.8), ("sweep_time", 7000.0), ("sustain", 1.0), ("resonance", 0.6), ("release", 1800.0), ("attack", 40.0), ("detune", 16.0), ("level", -8.5)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "voices", unit: "", desc: "Notes sounding, 10 at most." },
            MeterSpec { slot: 1, id: "bend", unit: "", desc: "Distortion of line A in the newest note right now, 0 pure sine to 1 fully bent. High notes are limited to stay clean." },
        ],
        sidechain: false,
        new: || Box::new(Bend { hands: Hands::new(), core: Core::new(), chorus: [ModDelay::new(1), ModDelay::new(2)], dc: [DcBlock::new(), DcBlock::new()] }),
    },
    hero: picture::hero,
    hero_params: &[],
};
