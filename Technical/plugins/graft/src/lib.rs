//! Graft: a vocoder that gives one sound the spectrum of another.

pub mod dsp;
mod picture;

use ct_core::*;
use ct_ui::Plugin;

pub(crate) const ROOTS: &[&str] = &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
pub(crate) const CHORDS: &[&str] = &["One note", "Octaves", "Fifth", "Major", "Minor", "Sus 4", "Minor 7", "Wide"];
pub(crate) const CHORD_NOTES: [&[i32]; 8] = [&[0], &[0, 12], &[0, 7, 12], &[0, 4, 7, 12], &[0, 3, 7, 12], &[0, 5, 7, 12], &[0, 3, 7, 10], &[0, 7, 16, 23]];

params! {
    BANDS = P::int("bands", "Bands", 6, 40, 24).desc("How finely the voice is copied. 8 to 12 sounds like an old robot, 24 and up keeps words clear.");
    FORMANT = P::lin("formant", "Formant", -12.0, 12.0, 0.0).unit(Unit::Semi).smooth(80.0).desc("Moves the copied spectrum up or down without changing notes. Left is a giant, right is a child.");
    ATTACK = P::log("attack", "Attack", 0.5, 200.0, 3.0).unit(Unit::Ms).desc("How fast the sound opens. Short keeps consonants crisp, long turns speech into swells.");
    RELEASE = P::log("release", "Release", 5.0, 4000.0, 45.0).unit(Unit::Ms).desc("How long every band rings on. Short is dry and clear, above 300 ms the words smear into a pad.");
    CARRIER = P::choice("carrier", "Carrier", &["Sidechain", "Follow", "Chord", "Noise", "Itself"], 0).desc("The sound that gets shaped. Sidechain is another track. Follow is a synth that sings the notes it hears. Chord is a synth drone. Noise whispers.");
    MORPH = P::pct("morph", "Morph", 0.95).desc("How much of its own spectrum the carrier gives up. At 0 % you hear the carrier alone, at 100 % only its notes are left and the colour is all voice.");
    NOISE = P::pct("noise", "Noise", 0.6).desc("Swaps in hiss while the voice hisses, so S, T and F can be understood even with a dull carrier.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Balance of the input and the result.");
    ROOT = P::choice("root", "Root", ROOTS, 9).group("Built-in synth").desc("Lowest note of the drone when Carrier is Chord.");
    OCTAVE = P::int("octave", "Octave", 0, 5, 2).group("Built-in synth").desc("Octave of the drone. 2 suits speech, 1 is a growl, 4 is a thin choir.");
    CHORD = P::choice("chord", "Chord", CHORDS, 1).group("Built-in synth").desc("Notes the synth plays, on the root or on the note it follows.");
    DETUNE = P::pct("detune", "Detune", 0.3).group("Built-in synth").desc("Two saws per note drift apart and to the sides. More is wider and thicker.");
    CONTRAST = P::pct("contrast", "Contrast", 0.15).group("Shape").desc("Deepens the valleys between vowel peaks. Helps words through a dense carrier, too much sounds nasal.");
    FREEZE = P::toggle("freeze", "Freeze", false).group("Shape").desc("Holds the spectrum of this moment, so the carrier keeps singing one vowel.");
    SWAP = P::choice("input_is", "Input is", &["Voice", "Carrier"], 0).group("Shape").desc("Voice: this track shapes the sidechain. Carrier: put the plugin on the synth and send the voice to the sidechain.");
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "graft",
        name: "Graft",
        kind: Kind::Effect,
        family: Family::Pitch,
        tagline: "Vocoder that grafts one sound's spectrum onto another",
        guide: "Use Graft to make a synth talk, a pad follow drums, or one sound take the colour of another. Put it on the voice (or drums) and choose the synth track as sidechain; or put it on the synth, set input_is to Carrier and send the voice to the sidechain. With nothing in the sidechain a built-in synth follows the pitch of the voice, so it works at once. For clear words: bands 24 to 32, attack 3 ms, release 30 to 60 ms, noise 60 %, a bright carrier such as saws, and play chords between 100 and 400 Hz. For pads that breathe: release 500 ms or more, attack 40 ms. Morph sets how much colour is taken over: 100 % is a full vocoder, 50 % is halfway between the two sounds. Contrast helps if words blur. If the output is silent, the carrier is not playing: a vocoder needs both sounds at once.",
        params: PARAMS,
        presets: &[
            Preset { name: "Talking machine", desc: "Clear robot voice that follows the melody you sing or speak", values: &[("carrier", 1.0), ("bands", 26.0), ("contrast", 0.25)] },
            Preset { name: "Minor choir", desc: "Speech becomes a held minor chord, wide and soft", values: &[("carrier", 2.0), ("chord", 4.0), ("root", 9.0), ("octave", 2.0), ("bands", 30.0), ("release", 160.0), ("attack", 8.0), ("detune", 0.6), ("noise", 0.45)] },
            Preset { name: "Old telephone exchange", desc: "Eight coarse bands on one buzzing note", values: &[("carrier", 2.0), ("chord", 0.0), ("root", 4.0), ("bands", 8.0), ("release", 22.0), ("detune", 0.0), ("noise", 0.9), ("contrast", 0.0)] },
            Preset { name: "Whisper", desc: "Takes the voice's notes away and leaves only breath", values: &[("carrier", 3.0), ("bands", 34.0), ("release", 28.0), ("morph", 1.0)] },
            Preset { name: "Giant", desc: "Low drone with formants a fourth down", values: &[("carrier", 1.0), ("chord", 2.0), ("formant", -5.0), ("bands", 28.0), ("release", 70.0), ("detune", 0.5)] },
            Preset { name: "Drums play the pad", desc: "On drums, with a pad in the sidechain: hits open bands that ring on", values: &[("bands", 18.0), ("attack", 1.0), ("release", 380.0), ("contrast", 0.4), ("noise", 0.2), ("chord", 5.0)] },
            Preset { name: "Half and half", desc: "Morph in the middle: two sounds share one spectrum", values: &[("carrier", 0.0), ("morph", 0.5), ("bands", 32.0), ("release", 120.0), ("attack", 10.0), ("noise", 0.0), ("contrast", 0.0)] },
            Preset { name: "Cloud of words", desc: "Long release turns talking into a slow pad", values: &[("carrier", 2.0), ("chord", 7.0), ("root", 5.0), ("octave", 2.0), ("attack", 60.0), ("release", 1800.0), ("bands", 32.0), ("detune", 0.8), ("noise", 0.25)] },
            Preset { name: "Smaller me", desc: "The voice shapes itself with raised formants, notes untouched", values: &[("carrier", 4.0), ("formant", 4.0), ("bands", 36.0), ("release", 30.0), ("noise", 0.0), ("contrast", 0.0), ("morph", 1.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "followed_note", unit: "MIDI note", desc: "Note the built-in synth plays in Follow." },
            MeterSpec { slot: 1, id: "carrier_in_use", unit: "0..4", desc: "Carrier in use: 0 sidechain, 1 follow, 2 chord, 3 noise, 4 itself. 1 with Carrier at Sidechain means nothing has arrived there." },
            MeterSpec { slot: 2, id: "hiss", unit: "0..1", desc: "How much the voice is hissing right now." },
        ],
        sidechain: true,
        new: || Box::new(dsp::Graft::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
