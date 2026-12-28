//! Sextet: six-operator frequency modulation, played through eight macros.

mod down;
mod fm;
mod hands;
mod picture;
mod recipes;

use ct_core::*;
use ct_dsp::delay::ModDelay;
use ct_dsp::filter::{Svf, SvfMode};
use ct_ui::Plugin;
use fm::{Core, Sound};
use hands::Hands;
use recipes::NAMES;

const RATIOS: &[&str] = &["Voice", "0.5", "0.71", "1", "1.41", "2", "2.76", "3", "3.5", "4", "5", "6", "7", "9", "11", "14"];
const RATIO: [f32; 16] = [0.0, 0.5, 0.71, 1.0, 1.41, 2.0, 2.76, 3.0, 3.5, 4.0, 5.0, 6.0, 7.0, 9.0, 11.0, 14.0];
const fn ratio(id: &'static str, name: &'static str) -> P {
    P::choice(id, name, RATIOS, 0).group("Operator ratios").desc("Frequency of this operator as a multiple of the note. Voice keeps what the chosen voice uses. Whole numbers sound in tune, others like metal.")
}
const fn trim(id: &'static str, name: &'static str) -> P {
    P::lin(id, name, 0.0, 2.0, 1.0).unit(Unit::Percent).group("Operator levels").desc("How much this operator does, relative to the chosen voice. Drag its circle in the picture up for more, down for less.")
}

params! {
    VOICE = P::choice("voice", "Voice", NAMES, 0).desc("Twelve complete six-operator sounds to start from, from keys and bells to brass and strings. The other knobs reshape whichever is chosen.");
    BRIGHT = P::pct("brightness", "Brightness", 0.5).desc("How hard the operators bend each other. At 0 only soft sine tones are left; high is rich, then harsh.");
    HARM = P::bipolar("harmonics", "Harmonics", 0.0).desc("Leans the colour of any voice to low, warm harmonics on the left or high, glassy ones on the right. The level stays about the same.");
    CLANG = P::pct("clang", "Clang", 0.0).desc("Pulls the harmonics off their places. A little shimmers, half is a bell, full is sheet metal. The note stays in tune.");
    FADE = P::log("fade", "Fade", 0.1, 10.0, 1.0).desc("How long the bright part of the note lasts, times the voice's own. Low gives a short bite and a pure tail.");
    LENGTH = P::log("length", "Length", 0.1, 10.0, 1.0).desc("How long struck voices ring, times the voice's own. Held voices such as brass are not shortened.");
    DYN = P::pct("dynamics", "Dynamics", 0.6).desc("How much playing harder brightens and lifts the sound. At 0 every note is equal.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -7.0).desc("Output level. At -7 dB a chord of four stays clear of the ceiling.");
    ATTACK = P::skew("attack", "Attack", 0.0, 3000.0, 200.0, 0.0).unit(Unit::Ms).group("Shape").desc("Extra fade-in on top of the voice's own. Turns keys and bells into pads.");
    RELEASE = P::log("release", "Release", 0.1, 10.0, 1.0).group("Shape").desc("How long the sound lasts after the key is let go, times the voice's own.");
    FEEDBACK = P::pct("feedback", "Feedback", 0.5).group("Shape").desc("One operator feeding itself. Adds edge like a sawtooth, then rasp.");
    WIDTH = P::pct("width", "Width", 0.6).group("Shape").desc("Spreads and detunes the parts of the voice between left and right.");
    CHORUS = P::pct("chorus", "Chorus", 0.35).group("Shape").desc("A slow stereo chorus behind the sound, as on the electric keys of the eighties.");
    PRESS_TO = P::choice("press_to", "Press to", &["Brightness", "Vibrato", "Swell", "Clang", "Growl"], 0).group("Touch").desc("What pushing into a held pad does. Brightness also keeps a ringing note alive. Swell makes notes start quiet and lets the finger bring them in.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. Negative turns it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Harmonics", "Brightness", "Vibrato"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
    MODE = P::choice("mode", "Play", &["Poly", "Mono", "Legato"], 0).group("Notes").desc("Poly plays chords. Mono restarts every note. Legato slides between overlapping notes without a new attack.");
    GLIDE = P::skew("glide", "Glide", 0.0, 1000.0, 120.0, 0.0).unit(Unit::Ms).group("Notes").desc("Time to slide from one note to the next.");
    TUNE = P::lin("tune", "Tune", -24.0, 24.0, 0.0).unit(Unit::Semi).group("Notes").desc("Moves the whole keyboard up or down, also while notes sound: let a movement or the camera bend a held chord.");
    R1 = ratio("ratio_1", "Ratio 1");
    R2 = ratio("ratio_2", "Ratio 2");
    R3 = ratio("ratio_3", "Ratio 3");
    R4 = ratio("ratio_4", "Ratio 4");
    R5 = ratio("ratio_5", "Ratio 5");
    R6 = ratio("ratio_6", "Ratio 6");
    L1 = trim("op_1", "Operator 1");
    L2 = trim("op_2", "Operator 2");
    L3 = trim("op_3", "Operator 3");
    L4 = trim("op_4", "Operator 4");
    L5 = trim("op_5", "Operator 5");
    L6 = trim("op_6", "Operator 6");
}

/// Knobs to what the voices need. The picture uses the same function.
fn sound(p: &dyn Fn(usize) -> f32) -> Sound {
    let b = 2.0 * p(BRIGHT);
    let mut s = Sound {
        leans: [0.0; 6],
        tune: p(TUNE),
        recipe: p(VOICE) as usize % NAMES.len(),
        bright: b * b.max(1.0),
        harmonics: p(HARM),
        clang: p(CLANG),
        fade: p(FADE),
        length: p(LENGTH),
        dynamics: p(DYN),
        attack: p(ATTACK),
        release: p(RELEASE),
        feedback: p(FEEDBACK),
        width: p(WIDTH),
        trim: std::array::from_fn(|i| p(L1 + i)),
        ratio: std::array::from_fn(|i| RATIO[p(R1 + i) as usize % RATIO.len()]),
        vib_wheel: 0.5,
        press_to: p(PRESS_TO) as usize,
        press: p(PRESS),
        slide_to: p(SLIDE_TO) as usize,
        slide: p(SLIDE),
    };
    s.leans = s.lean();
    s
}

struct Sextet {
    hands: Hands<{ fm::VOICES }>,
    core: Core,
    /// Whole-number ratios modulate each other into a constant offset that comes and goes with the
    /// envelopes. It cannot be heard, but it eats headroom and thumps.
    offset: [Svf; 2],
    chorus: [ModDelay; 2],
}

impl Processor for Sextet {
    fn prepare(&mut self, sr: f32) {
        self.hands.prepare(sr);
        self.core.prepare(sr);
        for d in &mut self.offset {
            d.prepare(sr);
            // Below the lowest key; the offset sways with the beating of the operators, up to 3 Hz.
            d.set(SvfMode::Highpass, 16.0, std::f32::consts::FRAC_1_SQRT_2, 0.0);
        }
        for (k, d) in self.chorus.iter_mut().enumerate() {
            d.prepare(sr, 30.0);
            d.set(7.0 + 2.3 * k as f32, 1.7, 0.63, 0.0);
            d.lfo().set_phase_offset(0.27 * k as f32);
        }
        self.reset();
    }
    fn reset(&mut self) {
        self.hands.reset();
        self.core.reset();
        self.offset.iter_mut().for_each(Svf::reset);
        self.chorus.iter_mut().for_each(ModDelay::reset);
    }
    fn tail(&self) -> f32 {
        8.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        self.core.begin(sound(&|i| c.get(i)), self.hands.touch.wheel);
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
            (*l, *r) = (self.offset[0].tick(*l), self.offset[1].tick(*r));
            let (w, g) = (0.75 * wet.tick(), level.tick());
            let (a, b) = (self.chorus[0].tick(*l), self.chorus[1].tick(*r));
            let g = g * (1.0 - 0.28 * w);
            (*l, *r) = ((*l + w * a) * g, (*r + w * b) * g);
        }
        let v = &self.core.voice[self.hands.newest];
        let on = self.hands.is_active(self.hands.newest);
        for i in 0..6 {
            c.viz.set(i, if on { v.seen[i] } else { 0.0 });
        }
        c.viz.set(6, self.hands.sounding() as f32);
        let r = &recipes::RECIPES[self.core.sound.recipe];
        let index = (0..6).filter(|&i| r.op[i].to != 0).map(|i| v.seen[i]).fold(0.0, f32::max);
        c.viz.set(7, if on { index } else { 0.0 });
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "sextet",
        name: "Sextet",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Six-operator FM played with eight knobs",
        guide: "Use Sextet for electric keys, bells, mallets, plucked and growling basses, brass and glassy pads: sounds with a lively attack that sampled or filter synths make dull. Pick the nearest Voice first, then set Brightness (50 % is as designed), Fade for how long the bite lasts, and Length for how long struck notes ring. Harmonics moves the colour between warm and glassy without making it louder. Clang above 30 % is bell and metal; keep it at 0 for chords. Press into a held pad to brighten and sustain that note. Tune moves held chords when a movement or the camera turns it. For pads add 200 to 800 ms of Attack. The index meter is the strongest modulation in radians: under 1 is mellow, 2 to 4 is bright, above 6 is harsh. To program deeper, change Operator ratios and drag the circles in the picture.",
        params: PARAMS,
        presets: &[
            Preset { name: "Ballad keys", desc: "Warm electric keys with a soft tine and chorus, for chords and slow songs", values: &[("brightness", 0.44), ("harmonics", -0.15), ("length", 1.4), ("chorus", 0.55), ("dynamics", 0.7), ("width", 0.7), ("level", -7.7)] },
            Preset { name: "Glass tower", desc: "Long bells for melodies and sparse chords", values: &[("voice", 1.0), ("brightness", 0.42), ("length", 1.6), ("release", 1.5), ("chorus", 0.4), ("width", 0.9)] },
            Preset { name: "Rubber line", desc: "Round, tight bass that snaps when played hard", values: &[("voice", 5.0), ("brightness", 0.55), ("fade", 0.6), ("mode", 2.0), ("glide", 45.0), ("chorus", 0.0), ("width", 0.2), ("dynamics", 0.8)] },
            Preset { name: "Lean and growl", desc: "Bass that snarls the harder the pad is pressed", values: &[("voice", 6.0), ("brightness", 0.38), ("mode", 2.0), ("glide", 70.0), ("press_to", 4.0), ("press", 0.9), ("chorus", 0.1), ("feedback", 0.4)] },
            Preset { name: "Brass from nothing", desc: "Quiet until pressed: pressure is the player's breath", values: &[("voice", 7.0), ("press_to", 2.0), ("press", 0.8), ("brightness", 0.5), ("chorus", 0.3), ("dynamics", 0.3), ("release", 1.6)] },
            Preset { name: "Wooden rain", desc: "Short mallets for fast patterns and ostinatos", values: &[("voice", 2.0), ("length", 0.8), ("brightness", 0.55), ("dynamics", 0.9), ("chorus", 0.15), ("level", -8.5)] },
            Preset { name: "Slow horizon", desc: "Wide, warm pad that opens over a second", values: &[("voice", 9.0), ("attack", 500.0), ("release", 2.2), ("brightness", 0.46), ("width", 1.0), ("chorus", 0.6), ("press", 0.7)] },
            Preset { name: "Scrap metal", desc: "Clanging, inharmonic hits for texture and percussion", values: &[("voice", 11.0), ("clang", 0.8), ("brightness", 0.72), ("fade", 0.35), ("length", 0.4), ("feedback", 0.8), ("dynamics", 0.9)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 6, id: "voices", unit: "", desc: "Notes sounding, 12 at most." },
            MeterSpec { slot: 7, id: "index", unit: "rad", desc: "Strongest modulation in the newest note. Below 1 is mellow, 2 to 4 bright, above 6 harsh." },
        ],
        sidechain: false,
        new: || {
            let s = sound(&|i| PARAMS[i].default);
            Box::new(Sextet { hands: Hands::new(), core: Core::new(s), offset: [Svf::new(), Svf::new()], chorus: [ModDelay::new(1), ModDelay::new(2)] })
        },
    },
    hero: picture::hero,
    hero_params: &[L1..L6 + 1],
};
