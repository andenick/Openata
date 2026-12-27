//! Sympathy: strings tuned to a scale that ring along with whatever plays.

mod dsp;
mod picture;

use ct_core::*;
pub use dsp::partial_decays;
use ct_ui::Plugin;

pub const ROOTS: &[&str] = &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

params! {
    ROOT = P::choice("root", "Root", ROOTS, 0).desc("Key note of the strings. Set it to the key of the song, or automate it along with the chords: strings that belong to both keep ringing.");
    SCALE = P::choice("scale", "Scale", dsp::SCALE_NAMES, 6).desc("Which notes get a string. Octaves and Fifths fit nearly any harmony, chords colour everything with that chord, full scales answer every note of the key.");
    DECAY = P::log("decay", "Decay", 0.1, 30.0, 3.0).unit(Unit::Sec).desc("How long a string at middle C rings, down to -60 dB. Lower strings ring longer, higher ones shorter. Under 0.5 s it is a tuned body, above 8 s a drone.");
    BRIGHTNESS = P::pct("brightness", "Brightness", 0.55).desc("How long the overtones last. Left is felt and gut, right is steel and sitar.");
    SPREAD = P::pct("spread", "Spread", 0.6).desc("Places the strings across the stereo image, low ones near the centre. 0 is mono.");
    EXCITER = P::pct("exciter", "Exciter", 0.3).desc("What sets the strings in motion. 0: everything that sounds, so held notes sing on. 100 %: only attacks, so every hit plucks the strings and nothing builds up.");
    VOICES = P::int("voices", "Voices", 3, 24, 12).desc("Number of strings, counted upward from the root. Few make a chord, many reach over several octaves and shimmer.");
    MIX = P::pct("mix", "Mix", 0.35).desc("Up to 50 % the strings rise under the original; above that the original gives way, until only strings are left.");
    OCTAVE = P::int("octave", "Octave", 1, 5, 3).group("Strings").desc("Octave of the lowest string. 3 starts at the C below middle C. 1 and 2 are for drones, 4 and 5 for glitter.");
    DETUNE = P::lin("detune", "Detune", 0.0, 25.0, 4.0).unit(Unit::Cents).group("Strings").desc("Every string is a pair, one per ear. This is how far the two are apart: 0 is still, 3 to 8 cents beat slowly, 20 is a honky-tonk piano.");
    STRUCK = P::lin("struck_at", "Struck at", 0.02, 0.5, 0.18).unit(Unit::Percent).group("Strings").desc("Where along the string it is set in motion. Near the end is thin and nasal, the middle is round and hollow.");
    TUNING = P::lin("tuning", "Tuning", 415.0, 466.0, 440.0).unit(Unit::Hz).group("Strings").desc("Pitch of the A above middle C, to match recordings that are not at 440 Hz.");
    LOW_CUT = P::hz("low_cut", "Low cut", 20.0, 1000.0, 120.0).group("Input").desc("Keeps anything below this from reaching the strings, so that kick and bass do not turn them to mud. The original sound is not cut.");
    OUTPUT = P::db("output", "Output", -24.0, 12.0, 0.0).group("Input").desc("Level of everything that leaves the plugin.");
}

pub mod slot {
    pub const STRINGS_DB: usize = 0;
    pub const INPUT_DB: usize = 1;
    pub const LOUDEST: usize = 2;
    pub const RINGING: usize = 3;
    pub const COUNT: usize = 4;
    pub const HIGHEST: usize = 5;
    pub const ATTACK: usize = 6;
}

macro_rules! meter {
    ($slot:expr, $id:literal, $unit:literal, $desc:literal) => {
        MeterSpec { slot: $slot, id: $id, unit: $unit, desc: $desc }
    };
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "sympathy",
        name: "Sympathy",
        kind: Kind::Effect,
        family: Family::Pitch,
        tagline: "Strings tuned to your scale that ring along",
        guide: "Use Sympathy to give dry, unpitched or stiff parts a tuned resonance: drums that answer in key, a piano with its pedal down, a voice over a drone. Set Root and Scale to the song first; a wrong key is the only way to make it ugly. If the harmony moves, use Octaves, Fifths or a pentatonic, or automate Root and Scale per chord. Decay 0.3 to 1 s makes a tuned body, 2 to 5 s an accompaniment, above 8 s a drone. On drums raise Exciter to 70 % or more and Low cut to 200 Hz; on held chords leave Exciter near 0. Mix 20 to 40 % on an insert, 100 % on a send. Each string is held to about the level of the input, so a note that hits a string exactly will not run away. If it is dense, lower Voices before Mix. The strings follow a scale, not MIDI notes: the host gives audio effects no note input here.",
        params: PARAMS,
        presets: &[
            Preset { name: "Drums in key", desc: "Every hit plucks a pentatonic harp; set Root to the song", values: &[("scale", 7.0), ("decay", 1.6), ("exciter", 0.85), ("low_cut", 180.0), ("brightness", 0.6), ("mix", 0.38)] },
            Preset { name: "Pedal down", desc: "The open strings of a piano around keys or a voice, in a major key", values: &[("scale", 1.0), ("voices", 22.0), ("decay", 4.0), ("brightness", 0.4), ("exciter", 0.0), ("detune", 2.5), ("mix", 0.3)] },
            Preset { name: "Tuned room", desc: "Short resonance that gives clicks and percussion a body with a pitch", values: &[("scale", 11.0), ("decay", 0.35), ("brightness", 0.35), ("octave", 2.0), ("voices", 8.0), ("exciter", 0.0), ("mix", 0.45)] },
            Preset { name: "Sitar shadow", desc: "Thin, bright strings behind a lead", values: &[("scale", 3.0), ("brightness", 0.95), ("struck_at", 0.04), ("decay", 5.0), ("detune", 7.0), ("octave", 4.0), ("voices", 11.0), ("mix", 0.33)] },
            Preset { name: "Drone from noise", desc: "Hiss, rain or a field recording becomes a held fifth", values: &[("scale", 12.0), ("decay", 14.0), ("brightness", 0.5), ("octave", 2.0), ("voices", 9.0), ("exciter", 0.0), ("mix", 0.85)] },
            Preset { name: "Minor cathedral", desc: "Wide minor chord over four octaves for swells and transitions", values: &[("scale", 10.0), ("voices", 13.0), ("decay", 9.0), ("brightness", 0.65), ("spread", 1.0), ("detune", 9.0), ("mix", 0.5)] },
            Preset { name: "Felt under a voice", desc: "Soft octaves and fifths that fit nearly any chord", values: &[("scale", 12.0), ("brightness", 0.15), ("decay", 2.5), ("voices", 7.0), ("low_cut", 200.0), ("mix", 0.25)] },
            Preset { name: "Glass harp", desc: "High pentatonic glitter from hi-hats and picks", values: &[("scale", 6.0), ("octave", 5.0), ("voices", 14.0), ("decay", 3.5), ("struck_at", 0.5), ("exciter", 0.6), ("low_cut", 600.0), ("mix", 0.4)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            meter!(slot::STRINGS_DB, "strings_level", "dBFS", "Level of the strings before Mix, -120 when silent."),
            meter!(slot::INPUT_DB, "input_level", "dBFS", "Level of the input after Low cut. Strings much below it mean that the material misses the scale."),
            meter!(slot::LOUDEST, "loudest_note", "MIDI", "Note number of the string that rings most, 0 when silent. 60 is middle C."),
            meter!(slot::RINGING, "ringing", "", "How many strings are within 20 dB of the loudest one."),
            meter!(slot::COUNT, "strings", "", "Number of strings in use. Fewer than Voices if the scale would pass 5 kHz."),
            meter!(slot::HIGHEST, "highest_note", "MIDI", "Note number of the highest string."),
            meter!(slot::ATTACK, "attack", "%", "How much of an attack the input is right now; this is what Exciter listens for."),
        ],
        sidechain: false,
        new: || Box::new(dsp::Sympathy::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
