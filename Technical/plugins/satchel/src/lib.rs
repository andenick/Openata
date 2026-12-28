//! Satchel: a pocket studio. Eight small engines, sixteen steps you draw, and effects you punch in
//! by pressing the pad harder.

mod engines;
mod picture;
mod punch;
pub mod seq;
mod studio;

use ct_core::*;
use ct_ui::Plugin;

params! {
    ENGINE = P::choice("engine", "Engine", engines::NAMES, 0).desc("Eight instruments: Squelch (whistling digital sweeps), Swarm (many saws), Twang (plucked string), Chip (pulse), Bell, Voice, Fold (warm folding bass) and Kit (twelve drums, tuned by the key you hold).");
    TONE = P::pct("tone", "Tone", 0.42).desc("Dark to bright, in every engine.");
    SHAPE = P::pct("shape", "Shape", 0.35).desc("The character of the engine. The picture says what it means: bite, detune, pulse width, metal, vowel, folds or punch.");
    MOTION = P::pct("motion", "Motion", 0.45).desc("What moves inside each note or along with the song. The picture says what it means in this engine.");
    TAIL = P::pct("tail", "Tail", 0.32).desc("How long notes ring: dry clicks on the left, long washes on the right.");
    SPACE = P::pct("space", "Space", 0.22).desc("Dotted-eighth echo from side to side, and a small bright room.");
    MODE = P::choice("mode", "Sequencer", &["Off", "Held", "Latch"], 1).desc("Off: play the engine from the keys. Held: the pattern runs while a key is down, moved to that key. Latch: it keeps running after you let go, until the next key; the same key again stops it. The sustain pedal latches too.");
    LEVEL = P::db("level", "Level", -24.0, 6.0, 0.0).desc("Output level. Loud peaks are rounded off gently.");
    RATE = P::choice("rate", "Step", &["1/4", "1/8", "1/8 triplet", "1/16", "1/16 triplet", "1/32"], 3).group("Sequence").desc("Length of one step. Always locked to the song.");
    LENGTH = P::int("length", "Length", 1, 16, 16).group("Sequence").desc("Steps before the pattern starts over. Odd numbers wander against the beat.");
    SWING = P::pct("swing", "Swing", 0.18).group("Sequence").desc("Delays every second step. 66 % is a triplet feel.");
    SCALE = P::choice("scale", "Scale", &["Every note", "Major", "Minor", "Major five", "Minor five", "Dorian"], 4).group("Sequence").desc("Moves drawn pitches to the nearest note of this scale above the played key, so any drawing is in key. Kit ignores it, because its steps are drums.");
    PRESS_TO = P::choice("press_to", "Press to", &["Stutter", "Dive", "Half speed", "Crush", "Swell"], 0).group("Touch").desc("What pressing harder punches in, on everything that sounds, from about a third of the pad's range so that you can hold a pattern without it. Stutter repeats in ever smaller pieces, Dive drops a filter, Half speed drags the tape, Crush breaks it into bits. Swell instead brings each note up with your finger.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. 50 % reaches the full effect at the bottom of the pad, more gets there sooner. A negative Dive climbs instead of falling.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Tone", "Shape", "Repeats"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE). Repeats strikes every step up to four times.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
    PITCH_1 = P::int("pitch_1", "Pitch 1", -12, 12, 0).unit(Unit::Semi).group("Steps").desc("Pitch of step 1, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_2 = P::int("pitch_2", "Pitch 2", -12, 12, 0).unit(Unit::Semi).group("Steps").desc("Pitch of step 2, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_3 = P::int("pitch_3", "Pitch 3", -12, 12, 12).unit(Unit::Semi).group("Steps").desc("Pitch of step 3, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_4 = P::int("pitch_4", "Pitch 4", -12, 12, 0).unit(Unit::Semi).group("Steps").desc("Pitch of step 4, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_5 = P::int("pitch_5", "Pitch 5", -12, 12, 3).unit(Unit::Semi).group("Steps").desc("Pitch of step 5, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_6 = P::int("pitch_6", "Pitch 6", -12, 12, 0).unit(Unit::Semi).group("Steps").desc("Pitch of step 6, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_7 = P::int("pitch_7", "Pitch 7", -12, 12, 7).unit(Unit::Semi).group("Steps").desc("Pitch of step 7, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_8 = P::int("pitch_8", "Pitch 8", -12, 12, 10).unit(Unit::Semi).group("Steps").desc("Pitch of step 8, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_9 = P::int("pitch_9", "Pitch 9", -12, 12, 0).unit(Unit::Semi).group("Steps").desc("Pitch of step 9, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_10 = P::int("pitch_10", "Pitch 10", -12, 12, 12).unit(Unit::Semi).group("Steps").desc("Pitch of step 10, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_11 = P::int("pitch_11", "Pitch 11", -12, 12, 0).unit(Unit::Semi).group("Steps").desc("Pitch of step 11, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_12 = P::int("pitch_12", "Pitch 12", -12, 12, 7).unit(Unit::Semi).group("Steps").desc("Pitch of step 12, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_13 = P::int("pitch_13", "Pitch 13", -12, 12, -2).unit(Unit::Semi).group("Steps").desc("Pitch of step 13, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_14 = P::int("pitch_14", "Pitch 14", -12, 12, 3).unit(Unit::Semi).group("Steps").desc("Pitch of step 14, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_15 = P::int("pitch_15", "Pitch 15", -12, 12, 5).unit(Unit::Semi).group("Steps").desc("Pitch of step 15, counted from the key you play and moved to the nearest note of the scale.");
    PITCH_16 = P::int("pitch_16", "Pitch 16", -12, 12, 7).unit(Unit::Semi).group("Steps").desc("Pitch of step 16, counted from the key you play and moved to the nearest note of the scale.");
    GATE_1 = P::pct("gate_1", "Gate 1", 0.55).group("Steps").desc("How long step 1 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_2 = P::pct("gate_2", "Gate 2", 0.0).group("Steps").desc("How long step 2 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_3 = P::pct("gate_3", "Gate 3", 0.3).group("Steps").desc("How long step 3 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_4 = P::pct("gate_4", "Gate 4", 0.5).group("Steps").desc("How long step 4 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_5 = P::pct("gate_5", "Gate 5", 0.45).group("Steps").desc("How long step 5 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_6 = P::pct("gate_6", "Gate 6", 0.0).group("Steps").desc("How long step 6 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_7 = P::pct("gate_7", "Gate 7", 0.6).group("Steps").desc("How long step 7 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_8 = P::pct("gate_8", "Gate 8", 0.3).group("Steps").desc("How long step 8 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_9 = P::pct("gate_9", "Gate 9", 0.5).group("Steps").desc("How long step 9 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_10 = P::pct("gate_10", "Gate 10", 0.3).group("Steps").desc("How long step 10 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_11 = P::pct("gate_11", "Gate 11", 0.0).group("Steps").desc("How long step 11 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_12 = P::pct("gate_12", "Gate 12", 0.5).group("Steps").desc("How long step 12 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_13 = P::pct("gate_13", "Gate 13", 0.45).group("Steps").desc("How long step 13 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_14 = P::pct("gate_14", "Gate 14", 0.0).group("Steps").desc("How long step 14 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_15 = P::pct("gate_15", "Gate 15", 0.5).group("Steps").desc("How long step 15 sounds. 0 % is a rest, 100 % holds until the next step.");
    GATE_16 = P::pct("gate_16", "Gate 16", 0.95).group("Steps").desc("How long step 16 sounds. 0 % is a rest, 100 % holds until the next step.");
    ACCENT_1 = P::pct("accent_1", "Accent 1", 0.9).group("Steps").desc("How hard step 1 is struck: louder and brighter.");
    ACCENT_2 = P::pct("accent_2", "Accent 2", 0.4).group("Steps").desc("How hard step 2 is struck: louder and brighter.");
    ACCENT_3 = P::pct("accent_3", "Accent 3", 0.35).group("Steps").desc("How hard step 3 is struck: louder and brighter.");
    ACCENT_4 = P::pct("accent_4", "Accent 4", 0.6).group("Steps").desc("How hard step 4 is struck: louder and brighter.");
    ACCENT_5 = P::pct("accent_5", "Accent 5", 0.4).group("Steps").desc("How hard step 5 is struck: louder and brighter.");
    ACCENT_6 = P::pct("accent_6", "Accent 6", 0.3).group("Steps").desc("How hard step 6 is struck: louder and brighter.");
    ACCENT_7 = P::pct("accent_7", "Accent 7", 0.85).group("Steps").desc("How hard step 7 is struck: louder and brighter.");
    ACCENT_8 = P::pct("accent_8", "Accent 8", 0.35).group("Steps").desc("How hard step 8 is struck: louder and brighter.");
    ACCENT_9 = P::pct("accent_9", "Accent 9", 0.7).group("Steps").desc("How hard step 9 is struck: louder and brighter.");
    ACCENT_10 = P::pct("accent_10", "Accent 10", 0.3).group("Steps").desc("How hard step 10 is struck: louder and brighter.");
    ACCENT_11 = P::pct("accent_11", "Accent 11", 0.4).group("Steps").desc("How hard step 11 is struck: louder and brighter.");
    ACCENT_12 = P::pct("accent_12", "Accent 12", 0.5).group("Steps").desc("How hard step 12 is struck: louder and brighter.");
    ACCENT_13 = P::pct("accent_13", "Accent 13", 0.9).group("Steps").desc("How hard step 13 is struck: louder and brighter.");
    ACCENT_14 = P::pct("accent_14", "Accent 14", 0.4).group("Steps").desc("How hard step 14 is struck: louder and brighter.");
    ACCENT_15 = P::pct("accent_15", "Accent 15", 0.45).group("Steps").desc("How hard step 15 is struck: louder and brighter.");
    ACCENT_16 = P::pct("accent_16", "Accent 16", 0.75).group("Steps").desc("How hard step 16 is struck: louder and brighter.");
}

type Values = [(&'static str, f32); 64];
/// A preset is a drawing and some knobs. Unused places repeat the first knob.
const fn draw<const N: usize>(pitch: [i8; 16], gate: [u8; 16], accent: [u8; 16], knobs: [(&'static str, f32); N]) -> Values {
    let mut v = [knobs[0]; 64];
    let mut k = 0;
    while k < 16 {
        v[k] = (PARAMS[PITCH_1 + k].id, pitch[k] as f32);
        v[16 + k] = (PARAMS[GATE_1 + k].id, gate[k] as f32 / 100.0);
        v[32 + k] = (PARAMS[ACCENT_1 + k].id, accent[k] as f32 / 100.0);
        k += 1;
    }
    k = 0;
    while k < N {
        v[48 + k] = knobs[k];
        k += 1;
    }
    v
}
static KIT: Values = draw(
    [0, 5, 5, 0, 3, 5, 0, 5, 1, 5, 0, 5, 4, 5, 7, 2],
    [50, 50, 50, 30, 50, 50, 40, 50, 40, 50, 60, 50, 50, 50, 50, 40],
    [95, 30, 60, 30, 90, 25, 45, 60, 50, 30, 90, 35, 90, 30, 60, 25],
    [("engine", 7.0), ("scale", 0.0), ("tone", 0.5), ("shape", 0.45), ("motion", 0.5), ("tail", 0.35), ("space", 0.1), ("swing", 0.24)],
);
static MARBLES: Values = draw(
    [0, 7, 12, 4, 9, 0, 7, 12, 2, 7, 12, 4, 9, 7, 4, 2],
    [40, 0, 40, 40, 0, 40, 40, 0, 40, 0, 40, 40, 40, 0, 40, 40],
    [80, 40, 40, 50, 40, 60, 40, 70, 80, 40, 40, 60, 40, 40, 50, 30],
    [("engine", 4.0), ("scale", 3.0), ("tone", 0.45), ("shape", 0.5), ("motion", 0.6), ("tail", 0.5), ("space", 0.5), ("level", -2.0), ("length", 13.0), ("swing", 0.0)],
);
static RUBBER: Values = draw(
    [0, 0, 0, 12, 0, -2, 0, 3, 0, 0, 12, 0, -5, -5, -2, 10],
    [60, 0, 35, 25, 0, 50, 0, 60, 70, 0, 25, 40, 50, 0, 95, 25],
    [95, 30, 40, 60, 30, 70, 30, 60, 90, 30, 55, 40, 80, 30, 60, 85],
    [("engine", 6.0), ("tone", 0.55), ("shape", 0.4), ("motion", 0.6), ("tail", 0.25), ("space", 0.0), ("swing", 0.3), ("press_to", 1.0)],
);
static CHOIR: Values = draw(
    [0, 0, 3, 3, 7, 7, 5, 3, 0, 0, 10, 10, 7, 5, 3, 2],
    [100, 100, 100, 100, 100, 100, 100, 90, 100, 100, 100, 100, 100, 100, 100, 90],
    [70, 30, 50, 30, 80, 30, 50, 60, 70, 30, 60, 30, 50, 60, 50, 40],
    [("engine", 5.0), ("scale", 5.0), ("tone", 0.4), ("shape", 0.45), ("motion", 0.5), ("tail", 0.6), ("space", 0.6), ("rate", 1.0), ("press_to", 2.0), ("swing", 0.0)],
);
static CIRCLES: Values = draw(
    [0, 7, 3, 12, 7, 10, 5, 0, 7, 3, 12, 7, 10, 5, 3, 7],
    [90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90],
    [90, 40, 50, 60, 35, 55, 40, 80, 40, 50, 60, 35, 55, 40, 50, 40],
    [("engine", 2.0), ("scale", 2.0), ("tone", 0.6), ("shape", 0.25), ("motion", 0.25), ("tail", 0.45), ("space", 0.35), ("length", 7.0), ("swing", 0.0)],
);
static ARCADE: Values = draw(
    [0, 4, 7, 12, 0, 4, 7, 12, -3, 0, 4, 9, -5, -1, 2, 7],
    [35, 35, 35, 60, 35, 35, 35, 60, 35, 35, 35, 60, 35, 35, 35, 60],
    [80, 40, 40, 70, 60, 40, 40, 70, 80, 40, 40, 70, 80, 40, 40, 90],
    [("engine", 3.0), ("scale", 1.0), ("tone", 0.6), ("shape", 0.55), ("motion", 0.3), ("tail", 0.12), ("space", 0.18), ("rate", 5.0), ("swing", 0.0), ("press_to", 3.0)],
);
static LEAN: Values = draw(
    [0, 12, 7, 0, 3, 12, 10, 7, 0, 12, 7, 5, 3, 0, 10, 12],
    [80, 60, 60, 60, 80, 60, 60, 60, 80, 60, 60, 60, 80, 60, 60, 60],
    [90, 40, 50, 40, 80, 40, 50, 40, 90, 40, 50, 40, 80, 40, 60, 60],
    [("engine", 1.0), ("press_to", 4.0), ("press", 0.8), ("tone", 0.5), ("shape", 0.5), ("motion", 0.4), ("tail", 0.45), ("space", 0.45), ("slide_to", 2.0), ("swing", 0.1)],
);

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "satchel",
        name: "Satchel",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Pocket studio: eight engines, 16 drawn steps, punch-in press",
        guide: "Use Satchel to find a riff quickly: hold one key and the drawn pattern runs in time with the song, moved to that key; hold several for chords. Choose Engine first, then Tone, Shape, Motion and Tail, which mean similar things everywhere. Draw pitch, gate and accent in the picture; a gate of 0 is a rest. Scale keeps any drawing in key, so set it to match the song (Minor five fits almost anything minor, Every note is for Kit). Patterns read the song position, so they start in the middle of a bar if the song is there. Length 7 or 13 makes a short pattern wander. Pressing the pad harder, past about a third of its range, punches in an effect on everything; letting go returns to the pattern exactly where it would have been. While the song is stopped a pattern begins at its first step. For ordinary playing set Sequencer to Off. Kit names drums by the drawn pitch: 0 kick, 1 rim, 2 and 3 snares, 4 clap, 5 closed hat, 6 shaker, 7 open hat, 8 cowbell, 9 and 10 toms, 11 zap. Any key plays the same beat, one key at a time, and tunes it: C as it is, others up to six semitones up or down. With Sequencer off the drums lie on C to B.",
        params: PARAMS,
        presets: &[
            Preset { name: "Kit in a bag", desc: "Drum pattern from any one held pad; press for fills and rolls", values: &KIT },
            Preset { name: "Marble run", desc: "Thirteen bells that never line up with the bar", values: &MARBLES },
            Preset { name: "Rubber walk", desc: "Folding bass line with swing; press to drop the filter", values: &RUBBER },
            Preset { name: "Paper choir", desc: "Slow sung melody in eighths; press to drag it to half speed", values: &CHOIR },
            Preset { name: "Seven around", desc: "Plucked strings in a circle of seven steps", values: &CIRCLES },
            Preset { name: "Arcade ladder", desc: "Fast major chip arpeggio; press to crush it", values: &ARCADE },
            Preset { name: "Lean in", desc: "Distant swarm that pressure brings to the front", values: &LEAN },
            Preset { name: "Plain keys", desc: "Sequencer off: play the squelch as a small synth", values: &[("mode", 0.0), ("tone", 0.35), ("tail", 0.55), ("motion", 0.6), ("space", 0.3), ("press_to", 1.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "step", unit: "", desc: "Step of the pattern that sounds now, from 0, or -1 when the sequencer rests." },
            MeterSpec { slot: 1, id: "punch", unit: "", desc: "How far the punch-in effect is pressed, 0 to 1." },
            MeterSpec { slot: 3, id: "voices", unit: "", desc: "Voices sounding now, of 8." },
        ],
        sidechain: false,
        new: || Box::new(studio::Satchel::new()),
    },
    hero: picture::hero,
    hero_params: &[PITCH_1..PARAMS.len()],
};
