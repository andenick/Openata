//! Partials: additive synthesis with shaped and drawn spectra.

mod bank;
mod guard;
mod hands;
mod picture;

use bank::{Core, DRAWN, Sound};
use ct_core::*;
use ct_ui::Plugin;
use guard::Guard;
use hands::Hands;

const fn drawn(id: &'static str, name: &'static str, default: f32) -> P {
    P::pct(id, name, default).group("Drawn").desc("Height of one partial in the drawn spectrum, which Morph brings in. Full is 0 dB, half is -18 dB. Paint across the bars in the picture.")
}

params! {
    TILT = P::lin("tilt", "Tilt", -24.0, 0.0, -7.5).unit(Unit::Db).desc("Balance of low and high partials in dB per octave. -6 is as bright as a sawtooth, -18 is nearly a flute, 0 is a buzz.");
    ODD = P::bipolar("odd_even", "Odd and even", 0.0).desc("Left keeps only odd partials, hollow like a clarinet. Right keeps the even ones, an octave brighter and open.");
    STRETCH = P::bipolar("stretch", "Stretch", 0.0).desc("Moves the partials apart or together. A little right is a piano's stiffness, far right is bells, left is dark metal. The centre is in tune.");
    BLUR = P::pct("blur", "Blur", 0.22).desc("Smears each partial into a narrow band of noise. Low adds life, half is a choir, full is wind that still has a pitch.");
    FORMANT = P::hz("formant", "Formant", 150.0, 8000.0, 800.0).desc("Centre of a resonance that stays put while notes change, like a throat or a violin's body. Sweep it for vowels.");
    FADE = P::pct("fade", "Fade", 0.45).desc("How much sooner high partials die away than low ones. This is what makes a sound struck or plucked.");
    MORPH = P::pct("morph", "Morph", 0.0).desc("From the spectrum shaped by the knobs to the sixteen partials you drew.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -11.0).desc("Output level. A chord too loud for 0 dBFS is held just below it; turn this down if it sounds squeezed.");
    DEPTH = P::db("formant_depth", "Formant depth", 0.0, 30.0, 9.0).group("Spectrum").desc("Strength of the resonance. 0 is none, 9 a body, 20 a clear vowel.");
    COUNT = P::lin("count", "Partials", 1.0, 96.0, 64.0).group("Spectrum").desc("How many partials there are at most. Few is pure and cheap to compute, many matters for low, bright notes.");
    DRIFT = P::pct("drift", "Drift", 0.3).group("Spectrum").desc("Every partial slowly breathes on its own, so that held notes keep changing.");
    BLOOM = P::pct("bloom", "Bloom", 0.0).group("Spectrum").desc("High partials arrive later than low ones: the note opens like a flower.");
    WIDTH = P::pct("width", "Width", 0.7).group("Spectrum").desc("Spreads the partials between left and right. The lowest stay in the middle.");
    PRESS_TO = P::choice("press_to", "Press to", &["Brightness", "Formant", "Blur", "Swell", "Stretch"], 0).group("Touch").desc("What pushing into a held pad does. Brightness also lifts partials that have died away. Swell makes notes start quiet and lets the finger bring them in.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. Negative turns it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Formant", "Brightness", "Blur"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
    ATTACK = P::skew("attack", "Attack", 0.0, 5000.0, 250.0, 4.0).unit(Unit::Ms).group("Envelope").desc("Time for the note to arrive.");
    DECAY = P::skew("decay", "Decay", 20.0, 20000.0, 2000.0, 4500.0).unit(Unit::Ms).group("Envelope").desc("Time for the lowest partial to fall to Sustain. Fade makes the others quicker.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.35).group("Envelope").desc("Level the partials keep while the key is down.");
    RELEASE = P::skew("release", "Release", 5.0, 15000.0, 900.0, 900.0).unit(Unit::Ms).group("Envelope").desc("Time to fade after the key is let go.");
    VELOCITY = P::pct("velocity", "Velocity", 0.6).group("Envelope").desc("How much playing harder brightens and lifts the sound.");
    MODE = P::choice("mode", "Play", &["Poly", "Mono", "Legato"], 0).group("Notes").desc("Poly plays chords. Mono restarts every note. Legato slides between overlapping notes without a new attack.");
    GLIDE = P::skew("glide", "Glide", 0.0, 1000.0, 120.0, 0.0).unit(Unit::Ms).group("Notes").desc("Time to slide from one note to the next.");
    D1 = drawn("drawn_1", "Partial 1", 1.0);
    D2 = drawn("drawn_2", "Partial 2", 0.3);
    D3 = drawn("drawn_3", "Partial 3", 0.8);
    D4 = drawn("drawn_4", "Partial 4", 0.1);
    D5 = drawn("drawn_5", "Partial 5", 0.65);
    D6 = drawn("drawn_6", "Partial 6", 0.0);
    D7 = drawn("drawn_7", "Partial 7", 0.2);
    D8 = drawn("drawn_8", "Partial 8", 0.75);
    D9 = drawn("drawn_9", "Partial 9", 0.0);
    D10 = drawn("drawn_10", "Partial 10", 0.55);
    D11 = drawn("drawn_11", "Partial 11", 0.0);
    D12 = drawn("drawn_12", "Partial 12", 0.4);
    D13 = drawn("drawn_13", "Partial 13", 0.0);
    D14 = drawn("drawn_14", "Partial 14", 0.0);
    D15 = drawn("drawn_15", "Partial 15", 0.3);
    D16 = drawn("drawn_16", "Partial 16", 0.45);
}

fn sound(p: &dyn Fn(usize) -> f32, wheel: f32) -> Sound {
    Sound {
        tilt: p(TILT),
        odd_even: p(ODD),
        stretch: p(STRETCH),
        blur: p(BLUR),
        formant: p(FORMANT),
        depth: p(DEPTH),
        fade: p(FADE),
        morph: p(MORPH),
        count: p(COUNT),
        drift: p(DRIFT),
        width: p(WIDTH),
        env: [p(ATTACK), p(BLOOM), p(DECAY), p(SUSTAIN), p(RELEASE)],
        velocity: p(VELOCITY),
        drawn: std::array::from_fn(|i| p(D1 + i)),
        press_to: p(PRESS_TO) as usize,
        press: p(PRESS),
        slide_to: p(SLIDE_TO) as usize,
        slide: p(SLIDE),
        wheel,
    }
}

struct Partials {
    hands: Hands<{ bank::VOICES }>,
    core: Core,
    guard: Guard,
}

impl Processor for Partials {
    fn prepare(&mut self, sr: f32) {
        self.hands.prepare(sr);
        self.core.prepare(sr);
        self.guard.prepare(sr);
    }
    fn reset(&mut self) {
        self.hands.reset();
        self.core.reset();
        self.guard.reset();
    }
    fn tail(&self) -> f32 {
        8.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        self.core.begin(sound(&|i| c.get(i), self.hands.touch.wheel), c.n);
        self.core.watch = self.hands.newest;
        self.hands.run(c, c.choice(MODE), c.get(GLIDE), &mut self.core);
        self.core.finish();
        let mut level = c.ramp_db(LEVEL);
        for (i, (l, r)) in l.iter_mut().zip(r).enumerate() {
            let g = 0.62 * level.tick();
            (*l, *r) = self.guard.tick(self.core.out[0][i] * g, self.core.out[1][i] * g);
        }
        let v = self.hands.newest;
        let on = self.hands.is_active(v);
        c.viz.set(0, self.hands.sounding() as f32);
        // The picture's levels go out a quarter at a time.
        for _ in 0..24 {
            let i = self.core.seen_at;
            c.viz.set_curve(0, i, if on { self.core.seen[i] } else { 0.0 });
            self.core.seen_at = (i + 1) % bank::MAX;
        }
        c.viz.set(1, if on { self.hands.hand[v].pitch } else { 0.0 });
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "partials",
        name: "Partials",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Additive synth with shaped and drawn spectra",
        guide: "Use Partials for clear plucks, glass and bell tones, breathing pads, vowels, clarinets, organs and pitched wind: sounds built from separate sine waves instead of filtered ones. Start with Tilt for brightness (-6 dB per octave is a sawtooth, -14 is soft) and Fade for how struck it sounds. Blur of 15 to 30 % keeps held notes alive; above 60 % it becomes a cloud. Formant with Formant depth of 12 dB or more gives vowels that stay put while notes change. Stretch above 30 % is bells; keep it near 0 for chords. For your own colour, paint the sixteen bars and turn Morph up. Pads want Attack above 200 ms, Sustain above 70 % and some Bloom. It never aliases, at any setting. The voices meter helps to judge processor use: lower Partials to 32 if it matters.",
        params: PARAMS,
        presets: &[
            Preset { name: "Morning glass", desc: "Clear, soft plucks with a breath of air, for arpeggios and chords", values: &[("tilt", -9.0), ("fade", 0.6), ("blur", 0.15), ("formant", 1400.0), ("formant_depth", 7.0), ("sustain", 0.15), ("decay", 3500.0), ("release", 1400.0), ("level", -8.0)] },
            Preset { name: "Many voices", desc: "Slow wordless choir; slide or Formant changes the vowel", values: &[("tilt", -8.0), ("blur", 0.52), ("formant", 720.0), ("formant_depth", 17.0), ("attack", 350.0), ("sustain", 0.95), ("fade", 0.15), ("release", 1500.0), ("bloom", 0.25), ("width", 1.0), ("press_to", 1.0), ("press", 0.35), ("level", -12.0)] },
            Preset { name: "Hollow wood", desc: "Odd partials only: a warm clarinet-like lead", values: &[("tilt", -9.0), ("odd_even", -0.95), ("blur", 0.12), ("formant", 1100.0), ("formant_depth", 8.0), ("attack", 30.0), ("sustain", 0.9), ("fade", 0.2), ("release", 160.0), ("mode", 2.0), ("glide", 40.0), ("width", 0.3), ("level", -10.0)] },
            Preset { name: "Bent bells", desc: "Stretched partials that ring for seconds", values: &[("tilt", -5.0), ("stretch", 0.62), ("fade", 0.7), ("blur", 0.05), ("formant", 2400.0), ("formant_depth", 4.0), ("sustain", 0.0), ("decay", 9000.0), ("release", 5000.0), ("count", 28.0), ("drift", 0.45)] },
            Preset { name: "Drawn organ", desc: "Your sixteen bars, steady, with a slow shimmer", values: &[("morph", 1.0), ("blur", 0.1), ("fade", 0.0), ("sustain", 1.0), ("formant_depth", 0.0), ("release", 180.0), ("drift", 0.5), ("attack", 6.0), ("level", -13.5)] },
            Preset { name: "Wind with a note", desc: "Fully blurred: pitched air, brought in by pressure", values: &[("blur", 1.0), ("tilt", -5.0), ("formant", 1800.0), ("formant_depth", 14.0), ("attack", 200.0), ("sustain", 1.0), ("fade", 0.1), ("release", 2200.0), ("press_to", 3.0), ("press", 0.8), ("width", 1.0), ("level", -8.0)] },
            Preset { name: "Wire bass", desc: "Bright low string with every partial decaying by itself", values: &[("tilt", -5.0), ("count", 96.0), ("fade", 0.8), ("stretch", 0.12), ("formant", 420.0), ("formant_depth", 11.0), ("sustain", 0.25), ("decay", 5000.0), ("release", 140.0), ("blur", 0.05), ("width", 0.25), ("mode", 2.0), ("glide", 30.0), ("velocity", 0.8), ("level", -5.0)] },
            Preset { name: "Opening flower", desc: "Pad whose harmonics arrive one after another", values: &[("bloom", 0.85), ("attack", 250.0), ("sustain", 1.0), ("fade", 0.1), ("tilt", -5.5), ("blur", 0.35), ("release", 3000.0), ("formant", 1000.0), ("formant_depth", 10.0), ("width", 1.0), ("drift", 0.5)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "voices", unit: "", desc: "Notes sounding, 10 at most." },
            MeterSpec { slot: 1, id: "pitch", unit: "key", desc: "MIDI key of the newest note with bend and glide, 0 when silent." },
        ],
        sidechain: false,
        new: || Box::new(Partials { hands: Hands::new(), core: Core::new(), guard: Guard::new() }),
    },
    hero: picture::hero,
    hero_params: &[D1..D1 + DRAWN],
};
