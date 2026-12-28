//! Chorale: a scale-aware harmoniser with independent formants.

mod dsp;
pub mod harmony;
mod picture;
mod psola;

use ct_core::*;
use ct_ui::Plugin;
use harmony::{INTERVALS, KEYS, SCALES};

params! {
    VOICE1 = P::choice("voice_1", "Voice 1", INTERVALS, 10).desc("Interval of the first added voice. It counts steps of the scale, so a third is major or minor as the key wants. Sits on the left.");
    VOICE2 = P::choice("voice_2", "Voice 2", INTERVALS, 5).desc("Interval of the second added voice. Sits on the right.");
    VOICE3 = P::choice("voice_3", "Voice 3", INTERVALS, 0).desc("Interval of the third added voice. Sits in the middle.");
    KEY = P::choice("key", "Key", KEYS, 0).desc("Key note of the song. A wrong key gives wrong harmonies, so set this first. Not used by the Parallel scale.");
    FORMANT = P::lin("formant", "Formant", -8.0, 8.0, 0.0).unit(Unit::Semi).desc("Size of the added singers without changing their notes: left is a bigger chest, right is a smaller head.");
    HUMANISE = P::pct("humanise", "Humanise", 0.35).desc("Gives every voice its own small timing and tuning errors, so they sound like people instead of copies.");
    SPREAD = P::pct("spread", "Spread", 0.6).desc("Places voices 1 and 2 to the left and right. At 0 % all sit in the middle.");
    MIX = P::pct("mix", "Mix", 0.4).desc("Balance of the original and the added voices. 100 % leaves only the added ones.");
    SCALE = P::choice("scale", "Scale", SCALES, 0).group("Harmony").desc("Notes the added voices may use. Parallel keeps every voice at a fixed distance in any key.");
    TUNE = P::pct("tune", "Tune", 0.3).group("Harmony").desc("At 0 % the voices bend and shake with the lead. At 100 % they sit exactly on their notes, even when the lead does not.");
    GLIDE = P::log("glide", "Glide", 1.0, 400.0, 18.0).unit(Unit::Ms).group("Harmony").desc("Time the voices take to slide to a new interval. Short is choir-like, long is a lazy slide.");
    LEVEL1 = P::db("level_1", "Level 1", -24.0, 6.0, 0.0).group("Voices").desc("Loudness of voice 1.");
    LEVEL2 = P::db("level_2", "Level 2", -24.0, 6.0, 0.0).group("Voices").desc("Loudness of voice 2.");
    LEVEL3 = P::db("level_3", "Level 3", -24.0, 6.0, 0.0).group("Voices").desc("Loudness of voice 3.");
    FOLLOW = P::pct("formant_follow", "Size by pitch", 0.15).group("Voices").desc("Lets low voices sound bigger and high voices smaller. At 100 % they turn into giants and chipmunks.");
    BREATH = P::pct("breath", "Breath", 0.5).group("Voices").desc("How much of the consonants and breaths the added voices repeat. Less keeps words tight.");
    RANGE = P::choice("range", "Lead range", &["Low", "Normal", "High"], 1).group("Input").desc("Low follows bass down to 40 Hz with 50 ms delay. Normal starts at 75 Hz with 27 ms delay. High starts at 130 Hz with 15 ms delay.");
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "chorale",
        name: "Chorale",
        kind: Kind::Effect,
        family: Family::Pitch,
        tagline: "Harmony voices that know the key, with their own formants",
        guide: "Use Chorale on one voice or one melodic instrument at a time to add up to three harmony voices. First set key and scale to the song: the intervals count scale steps, so voice_1 = 3rd up sings a major or minor third as needed. For chords or full mixes it is the wrong tool, because it needs a single pitch. A close choir: 3rd up and 4th down, humanise 35 %, mix 40 %. Thicker lead: Unison and Octave down, humanise 60 %, spread 80 %. Octave up needs formant -2 to -4 to stay human. Tune 100 % with glide 1 ms gives a hard, electronic result. If you do not know the key, use scale Parallel with a 5th or octave. Set range to High for female voice and lead instruments to shorten the delay, Low for bass voice and bass guitar. The meters show the note heard and the notes sung.",
        params: PARAMS,
        presets: &[
            Preset { name: "Close trio", desc: "Third above and fourth below the lead, like two friends at the same microphone", values: &[("humanise", 0.45), ("spread", 0.5), ("mix", 0.42)] },
            Preset { name: "Backing pair", desc: "Third and fifth above, wide and soft behind the lead", values: &[("voice_1", 10.0), ("voice_2", 12.0), ("spread", 0.95), ("formant", 0.8), ("humanise", 0.5), ("mix", 0.32), ("breath", 0.25)] },
            Preset { name: "Whole choir", desc: "Octave below, third and sixth above, loose timing", values: &[("voice_1", 10.0), ("voice_2", 13.0), ("voice_3", 1.0), ("humanise", 0.85), ("spread", 0.9), ("mix", 0.55), ("formant_follow", 0.3), ("breath", 0.3)] },
            Preset { name: "Double take", desc: "Two unison singers left and right, for thick choruses", values: &[("voice_1", 8.0), ("voice_2", 8.0), ("humanise", 0.9), ("spread", 1.0), ("mix", 0.45), ("tune", 0.0), ("formant", -0.6)] },
            Preset { name: "Deep shadow", desc: "Octave below with a big chest, tight under the lead", values: &[("voice_1", 0.0), ("voice_2", 0.0), ("voice_3", 1.0), ("formant", -2.5), ("humanise", 0.15), ("breath", 0.2), ("mix", 0.45)] },
            Preset { name: "Glass vocoder", desc: "Hard-tuned fifths with no original, small and shiny", values: &[("voice_1", 8.0), ("voice_2", 12.0), ("voice_3", 15.0), ("tune", 1.0), ("glide", 1.0), ("formant", 4.0), ("humanise", 0.0), ("mix", 1.0), ("spread", 0.8)] },
            Preset { name: "Minor lament", desc: "Dark minor harmony below the melody that slides into place", values: &[("scale", 1.0), ("key", 9.0), ("voice_1", 6.0), ("voice_2", 4.0), ("glide", 90.0), ("formant", -1.2), ("mix", 0.45), ("humanise", 0.5)] },
            Preset { name: "Horn section", desc: "One saxophone or trumpet becomes four, in any key", values: &[("scale", 7.0), ("voice_1", 5.0), ("voice_2", 3.0), ("voice_3", 1.0), ("formant_follow", 0.5), ("humanise", 0.3), ("spread", 0.7), ("mix", 0.6), ("breath", 0.8)] },
            Preset { name: "Someone else", desc: "Only the formants move: the same tune from a larger person", values: &[("voice_1", 0.0), ("voice_2", 0.0), ("voice_3", 8.0), ("formant", -3.5), ("tune", 0.0), ("humanise", 0.0), ("breath", 1.0), ("mix", 1.0), ("spread", 0.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "lead_note", unit: "MIDI note", desc: "Pitch heard, with cents as decimals. 0 when there is no clear single pitch." },
            MeterSpec { slot: 1, id: "voice_1_note", unit: "MIDI note", desc: "Pitch sung by voice 1, 0 when silent." },
            MeterSpec { slot: 2, id: "voice_2_note", unit: "MIDI note", desc: "Pitch sung by voice 2, 0 when silent." },
            MeterSpec { slot: 3, id: "voice_3_note", unit: "MIDI note", desc: "Pitch sung by voice 3, 0 when silent." },
            MeterSpec { slot: 4, id: "clarity", unit: "0..1", desc: "How clearly the input has one pitch. Under 0.8 nothing is harmonised." },
        ],
        sidechain: false,
        new: || Box::new(dsp::Chorale::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
