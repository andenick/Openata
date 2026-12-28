//! Vesper: a big analogue-style polysynth. Twelve voices, no two of them quite alike.

mod down;
mod edge;
mod keys;
mod picture;
mod synth;
pub mod voice;

use ct_core::*;
use ct_ui::Plugin;

params! {
    CUTOFF = P::hz("cutoff", "Cutoff", 30.0, 18_000.0, 620.0).desc("Where the filter starts to dull the sound. The first knob to reach for: low is dark and round, high is open and bright.");
    RES = P::pct("resonance", "Resonance", 0.18).desc("Emphasis at the cutoff. A little adds vowel and bite; above 90 % the filter sings a note of its own, in tune with the keys.");
    ENV = P::bipolar("env", "Filter env", 0.42).desc("How far each note opens the filter before it settles. This is the bark of brass and the snap of a bass. Negative values close it instead.");
    DETUNE = P::skew("detune", "Detune", 0.0, 100.0, 18.0, 11.0).unit(Unit::Cents).desc("Distance between the two oscillators, and between stacked voices. A few cents shimmer, 10 to 20 are wide, 50 is sour.");
    ATTACK = P::skew("attack", "Attack", 0.3, 8000.0, 200.0, 2.0).unit(Unit::Ms).desc("How long a note takes to reach full level. Below 5 ms it punches, above 300 ms it swells.");
    RELEASE = P::skew("release", "Release", 5.0, 12_000.0, 600.0, 420.0).unit(Unit::Ms).desc("How long a note rings after the key is let go, for level and filter together.");
    DRIFT = P::pct("drift", "Drift", 0.35).desc("How much the twelve voices differ in tuning, brightness, timing and pulse width, and wander. 0 is a computer, 35 % a well-kept instrument, 100 % one that needs service.");
    WIDTH = P::pct("width", "Width", 0.7).desc("Spreads the voices between the speakers. Neighbouring voices sit on opposite sides. Mono stays intact at any setting.");
    WAVE_1 = P::choice("wave_1", "Wave 1", &["Saw", "Pulse", "Saw + pulse", "Triangle"], 0).group("Oscillators").desc("Waveform of the first oscillator. Saw is full, pulse is hollow, both together are the thickest, triangle is soft.");
    WAVE_2 = P::choice("wave_2", "Wave 2", &["Saw", "Pulse", "Saw + pulse", "Triangle"], 2).group("Oscillators").desc("Waveform of the second oscillator.");
    PITCH_2 = P::int("pitch_2", "Pitch 2", -24, 36, 0).unit(Unit::Semi).group("Oscillators").desc("Interval of the second oscillator above the first. 7 is a fifth, 12 an octave. With Sync on it changes tone, not pitch.");
    PW = P::lin("pulse_width", "Pulse width", 0.05, 0.95, 0.5).unit(Unit::Percent).group("Oscillators").desc("Share of each cycle that the pulse is high. 50 % is hollow like a clarinet, the ends are thin and nasal. Only for waves with a pulse.");
    PWM = P::pct("pulse_motion", "Pulse motion", 0.35).group("Oscillators").desc("Lets the pulse width sway slowly, in every voice at its own pace. Gives a single note the movement of an ensemble. Only for waves with a pulse.");
    MIX = P::pct("mix", "Balance", 0.5).group("Interplay").desc("Balance between the oscillators: 0 % is only the first, 100 % only the second.");
    SYNC = P::toggle("sync", "Sync", false).group("Interplay").desc("Restarts oscillator 2 with every cycle of oscillator 1. Turn up Pitch 2 or Pitch sweep to hear the tearing harmonics.");
    CROSS = P::pct("cross_mod", "Cross mod", 0.0).group("Interplay").desc("Oscillator 1 modulates the pitch of oscillator 2, fast enough to become tone: metallic, bell-like, then noise. You hear it in oscillator 2, so Balance must not be at 0 %.");
    SWEEP = P::bipolar("pitch_sweep", "Pitch sweep", 0.0).group("Interplay").desc("The filter envelope also bends oscillator 2, up to three octaves. With Sync on this is the classic screaming lead.");
    SLOPE = P::choice("filter_type", "Filter", &["Low 24 dB", "Low 12 dB", "Band 12 dB", "High 12 dB"], 0).group("Filter").desc("24 dB is dark, thick and round. 12 dB is brassy and open, letting more top through. Band and High are for thin and airy parts.");
    DRIVE = P::db("drive", "Filter drive", 0.0, 24.0, 6.0).group("Filter").desc("How hard the oscillators hit the filter. Thickens and compresses; high settings growl and tame the resonance. Level stays about the same.");
    KEY = P::pct("key_follow", "Key follow", 0.45).group("Filter").desc("How much the filter opens for higher notes. At 100 % a singing filter plays in tune, with C3 at the Cutoff frequency.");
    F_ATTACK = P::skew("filter_attack", "Attack", 0.3, 6000.0, 200.0, 4.0).unit(Unit::Ms).group("Filter envelope").desc("Time the filter takes to open. 30 to 80 ms gives brass its bloom.");
    F_DECAY = P::skew("filter_decay", "Decay", 10.0, 12_000.0, 800.0, 1100.0).unit(Unit::Ms).group("Filter envelope").desc("Time the filter takes to close again. Short is a pluck, long is a sigh.");
    F_SUSTAIN = P::pct("filter_sustain", "Sustain", 0.3).group("Filter envelope").desc("How open the filter stays while the key is held.");
    DECAY = P::skew("decay", "Decay", 10.0, 12_000.0, 800.0, 1800.0).unit(Unit::Ms).group("Level envelope").desc("Time the level takes to fall to Sustain after the attack.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.75).group("Level envelope").desc("Level while the key is held. 0 % turns every note into a pluck.");
    VEL = P::pct("velocity", "Velocity", 0.55).group("Level envelope").desc("How much softer playing lowers both the level and the opening of the filter.");
    VOICING = P::choice("voices", "Voices", &["12 single", "6 pairs", "3 fours", "Solo", "Solo x 4", "Solo x 12"], 0).group("Voices").desc("How the twelve voices are shared. Pairs and fours stack several on each note for size. Solo plays one line; overlapping keys slide without a new attack.");
    GLIDE = P::skew("glide", "Glide", 0.0, 3000.0, 150.0, 0.0).unit(Unit::Ms).group("Voices").desc("Slide between notes. Each voice slides from the note it played last, at its own pace, so chords fan in from everywhere.");
    LEVEL = P::db("level", "Level", -24.0, 12.0, 0.0).group("Voices").desc("Output level of the whole instrument.");
    PRESS_TO = P::choice("press_to", "Press to", &["Brightness", "Vibrato", "Swell", "Detune"], 0).group("Touch").desc("What pushing into a held pad does, for each note alone. Brightness opens the filter; Swell makes notes start quietly, at full depth as a whisper, and rise with pressure.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. Negative closes the filter or narrows the detune instead.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Resonance", "Pulse width", "Cross mod", "Vibrato"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE). Pulse width blends a pulse in where no wave has one, and Cross mod brings up oscillator 2 when Balance hides it.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
    SUB = P::pct("sub", "Sub", 0.0).group("Extras").desc("Square wave an octave below oscillator 1. Weight for basses and solo lines.");
    NOISE = P::pct("noise", "Noise", 0.0).group("Extras").desc("Adds hiss before the filter: breath for pads, wind and surf with high resonance.");
    // Last, although it belongs further up: hosts know parameters by their place in this list.
    TUNE = P::lin("tune", "Tune", -24.0, 24.0, 0.0).unit(Unit::Semi).group("Voices").desc("Moves the whole keyboard up or down, also while notes sound: let a movement or the camera bend a held chord. A singing filter follows with Key follow.");
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "vesper",
        name: "Vesper",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Big analogue-style polysynth with twelve unruly voices",
        guide: "Use Vesper for brass, pads, wide chords, basses and leads that should sound large and slightly alive. Start with Cutoff and Filter env: low cutoff with 40 to 60 % envelope is brass or bass, high cutoff with little envelope is strings. Attack and Release turn a stab into a pad. Detune of 8 to 15 cents with Width at 70 % is a wide chord; Voices set to 6 pairs doubles that at the cost of polyphony, Solo x 12 is one enormous line. Drift between 25 and 50 % keeps repeated notes from sounding identical; above 70 % the tuning is audibly loose. If a chord turns muddy, lower Release, raise Cutoff or use the 12 dB filter. For sync leads switch Sync on and raise Pitch sweep to 40 %. Pressing a pad opens the filter of that note only. Tune, the rail in the picture, bends held chords when a movement or the camera turns it. The picture shows the voices from left to right with their tuning, and each sounding voice's filter.",
        params: PARAMS,
        presets: &[
            Preset { name: "Evening brass", desc: "Broad brass chords that bloom; press to push them", values: &[("cutoff", 430.0), ("env", 0.5), ("resonance", 0.1), ("detune", 9.0), ("attack", 22.0), ("release", 260.0), ("filter_attack", 55.0), ("filter_decay", 1600.0), ("filter_sustain", 0.45), ("filter_type", 1.0), ("drive", 9.0), ("wave_2", 0.0), ("width", 0.75)] },
            Preset { name: "Wide open strings", desc: "Slow stereo pad of moving pulses for long chords", values: &[("cutoff", 2600.0), ("env", 0.12), ("resonance", 0.08), ("detune", 14.0), ("attack", 520.0), ("release", 1700.0), ("wave_1", 1.0), ("wave_2", 1.0), ("pulse_motion", 0.8), ("width", 1.0), ("drift", 0.45), ("filter_attack", 900.0), ("sustain", 1.0), ("drive", 3.0), ("filter_type", 1.0), ("voices", 1.0), ("level", -4.0)] },
            Preset { name: "Solo of twelve", desc: "All voices on one note: a giant unison lead or riff", values: &[("voices", 5.0), ("detune", 19.0), ("cutoff", 1500.0), ("env", 0.34), ("filter_decay", 700.0), ("filter_sustain", 0.45), ("glide", 60.0), ("width", 1.0), ("release", 180.0), ("wave_2", 0.0), ("press_to", 1.0), ("sustain", 0.9)] },
            Preset { name: "Tearing sync lead", desc: "Screaming solo line; the sweep digs in with velocity", values: &[("voices", 3.0), ("sync", 1.0), ("pitch_sweep", 0.62), ("pitch_2", 9.0), ("mix", 0.85), ("cutoff", 2400.0), ("env", 0.25), ("resonance", 0.12), ("filter_decay", 1500.0), ("filter_sustain", 0.22), ("glide", 45.0), ("press_to", 1.0), ("press", 0.7), ("drive", 10.0), ("release", 140.0), ("width", 0.0), ("wave_2", 0.0)] },
            Preset { name: "Round bottom bass", desc: "Snappy solo bass with a sub octave, mono", values: &[("voices", 3.0), ("cutoff", 160.0), ("env", 0.5), ("resonance", 0.28), ("filter_attack", 0.3), ("filter_decay", 330.0), ("filter_sustain", 0.12), ("sub", 0.6), ("detune", 7.0), ("attack", 0.5), ("release", 90.0), ("width", 0.0), ("drive", 11.0), ("key_follow", 0.3), ("velocity", 0.7), ("wave_1", 0.0), ("wave_2", 1.0)] },
            Preset { name: "Rises under the hand", desc: "Soft until pressed: lean in and the chord swells to full size", values: &[("press_to", 2.0), ("press", 0.8), ("cutoff", 700.0), ("env", 0.2), ("attack", 40.0), ("release", 1300.0), ("voices", 1.0), ("detune", 13.0), ("width", 1.0), ("sustain", 1.0), ("filter_sustain", 0.8), ("filter_type", 1.0), ("pulse_motion", 0.6), ("wave_1", 2.0), ("noise", 0.12)] },
            Preset { name: "Glass and wire", desc: "Metallic plucks from cross modulation, for arpeggios", values: &[("cross_mod", 0.42), ("pitch_2", 19.0), ("wave_1", 3.0), ("wave_2", 3.0), ("mix", 0.6), ("cutoff", 1900.0), ("env", 0.4), ("filter_decay", 420.0), ("filter_sustain", 0.05), ("decay", 1300.0), ("sustain", 0.0), ("release", 900.0), ("attack", 0.5), ("detune", 5.0), ("width", 0.9), ("slide_to", 2.0), ("filter_type", 1.0)] },
            Preset { name: "Out of service", desc: "Badly tuned, wandering and close to falling apart", values: &[("drift", 1.0), ("detune", 24.0), ("cutoff", 900.0), ("resonance", 0.45), ("env", 0.3), ("drive", 15.0), ("attack", 60.0), ("release", 1100.0), ("glide", 240.0), ("noise", 0.2), ("width", 0.85), ("wave_1", 2.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 48, id: "voices", unit: "", desc: "Voices sounding now, of 12." },
            MeterSpec { slot: 49, id: "spread", unit: "ct", desc: "Distance between the lowest and highest tuned sounding oscillator, apart from the notes themselves." },
        ],
        sidechain: false,
        new: || Box::new(synth::Vesper::new()),
    },
    hero: picture::hero,
    hero_params: &[TUNE..TUNE + 1],
};
