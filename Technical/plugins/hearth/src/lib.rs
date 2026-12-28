//! Hearth: a string machine. Twelve clocks divided down to every key, fixed registers, and an
//! ensemble of three bucket-brigade delays that never agree.

mod bucket;
mod guard;
mod machine;
mod picture;
mod tones;

use ct_core::*;
use ct_ui::Plugin;

params! {
    LOW = P::pct("low", "Cello 16'", 0.4).desc("The register an octave below the key: dark, woody, close.");
    MIDDLE = P::pct("middle", "Strings 8'", 0.8).desc("The register at the pitch of the key: the body of the sound.");
    HIGH = P::pct("high", "Violin 4'", 0.45).desc("The register an octave above the key: air and shine.");
    TONE = P::pct("tone", "Tone", 0.5).desc("Opens or closes all registers together, from a blanket to bare wires.");
    ATTACK = P::ms("attack", "Attack", 2.0, 4000.0, 140.0).desc("Time each key takes to swell. Harder strokes start a little sooner.");
    RELEASE = P::ms("release", "Release", 20.0, 8000.0, 900.0).desc("Time each key takes to die away after it is let go.");
    ENSEMBLE = P::pct("ensemble", "Ensemble", 0.7).desc("The three moving delays that turn one buzzing clock into a section. 0 % is the naked machine, 40 % gentle, 70 % classic, 100 % seasick.");
    AGE = P::pct("age", "Age", 0.25).desc("How worn the machine is: its twelve clocks drift out of tune with each other, the delays get darker and hiss, and loud chords thicken.");
    BRASS = P::pct("brass", "Brass", 0.0).group("Colour").desc("A fourth register that blares: each key opens a filter of its own as it swells.");
    BODY = P::pct("body", "Body", 0.6).group("Colour").desc("How strongly each register is coloured by its fixed resonances. 0 % leaves plain saws.");
    DYNAMICS = P::pct("dynamics", "Dynamics", 0.4).group("Colour").desc("How much a hard stroke is louder, brighter and quicker than a soft one. 0 % is the all-or-nothing key of the originals.");
    SLOW_RATE = P::log("slow_rate", "Slow swing", 0.05, 3.0, 0.6).unit(Unit::Hz).group("Ensemble").desc("Speed of the wide, slow movement of the three delays.");
    FAST_RATE = P::log("fast_rate", "Fast swing", 3.0, 12.0, 5.9).unit(Unit::Hz).group("Ensemble").desc("Speed of the small, quick movement on top.");
    FLUTTER = P::pct("flutter", "Flutter", 0.5).group("Ensemble").desc("Size of the quick movement: silk at 30 %, nervous above 70 %.");
    SPREAD = P::pct("spread", "Spread", 0.75).group("Ensemble").desc("Moves the three delays from the middle to left, centre and right. The sum of both sides stays the same.");
    PHASER = P::pct("phaser", "Phaser", 0.0).group("Phaser").desc("A slow six-stage phaser after the ensemble, a quarter turn apart on the two sides.");
    PHASE_RATE = P::log("phase_rate", "Phaser rate", 0.02, 4.0, 0.16).unit(Unit::Hz).group("Phaser").desc("Speed of the phaser. 0.16 Hz takes six seconds for one round.");
    PRESS_TO = P::choice("press_to", "Press to", &["Brightness", "Octave", "Swell", "Vibrato", "Tremolo"], 0).group("Touch").desc("What pressing one key harder does to that key alone: brightens it, brings in the octave above, swells it from a whisper, or makes it shake in pitch or under a trembling bow.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. With Swell, 80 % leaves a whisper for keyboards without pressure and 100 % almost nothing. Negative values darken instead of brightening.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Brightness", "Octave", "Vibrato", "Tremolo"], 1).group("Touch").desc("What moving the finger up the pad does to that key, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
    SPACE = P::pct("space", "Space", 0.18).group("Output").desc("A plate reverb after everything.");
    LEVEL = P::db("level", "Level", -24.0, 6.0, 0.0).group("Output").desc("Output level. The registers are balanced, so adding one changes the colour more than the level. Chords too loud for 0 dBFS are held just below it.");
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "hearth",
        name: "Hearth",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "String machine with three delays that never agree",
        guide: "Use Hearth for the wide, silky, slightly seasick string pads of the 1970s, for brass-and-strings layers and for bass-heavy drones. Every key sounds, however many are held. Mix the four registers first (Cello 16', Strings 8', Violin 4', Brass), then set Attack and Release, then Ensemble: 70 % is the classic sound, 0 % shows the bare clocks. Age adds the disagreement of old hardware; above 60 % chords audibly beat. Pressure acts on one key at a time: Brightness lifts a melody out of a held chord, Octave adds a violin above it, Swell lets the hand play the whole dynamic (a depth of 80 % keeps a whisper for keyboards without pressure), Tremolo trembles the bow. For a wide verse that still works in mono leave Spread at 75 %. With Phaser at 50 % and Ensemble at 70 % it makes the slow sweeping pads of electronic music from around 1976.",
        params: PARAMS,
        presets: &[
            Preset { name: "Cellos at dusk", desc: "Low register, slow bow; press a key to let it sing", values: &[("low", 0.9), ("middle", 0.45), ("high", 0.0), ("tone", 0.42), ("attack", 420.0), ("release", 1600.0), ("space", 0.35), ("body", 0.85), ("press", 0.8), ("level", 1.5)] },
            Preset { name: "Silver ceiling", desc: "High, thin and wide, for the top of a mix", values: &[("low", 0.0), ("middle", 0.45), ("high", 0.95), ("tone", 0.62), ("attack", 300.0), ("release", 2400.0), ("space", 0.4), ("flutter", 0.4), ("spread", 1.0), ("ensemble", 0.8), ("level", 1.5)] },
            Preset { name: "Slow orbit", desc: "Strings through a very slow phaser", values: &[("phaser", 0.65), ("phase_rate", 0.09), ("attack", 700.0), ("release", 3200.0), ("space", 0.4), ("low", 0.55), ("high", 0.55), ("press_to", 1.0), ("press", 0.8), ("level", 1.0)] },
            Preset { name: "Brass quilt", desc: "Brass over strings; velocity and pressure make it blare", values: &[("brass", 0.85), ("middle", 0.5), ("low", 0.4), ("high", 0.2), ("attack", 45.0), ("release", 350.0), ("dynamics", 0.7), ("ensemble", 0.55), ("press", 0.7), ("space", 0.22), ("level", 3.0)] },
            Preset { name: "Out of a whisper", desc: "A whisper until you press; every key has its own bow", values: &[("press_to", 2.0), ("press", 0.8), ("attack", 25.0), ("release", 1100.0), ("space", 0.4), ("low", 0.6), ("high", 0.5), ("slide_to", 1.0), ("slide", 0.7)] },
            Preset { name: "Left in the attic", desc: "A machine nobody has serviced: drifting, dark and hissing", values: &[("age", 0.95), ("tone", 0.4), ("ensemble", 0.85), ("low", 0.5), ("high", 0.3), ("release", 1500.0), ("space", 0.28), ("flutter", 0.7)] },
            Preset { name: "Trembling bows", desc: "Pressure sets single keys trembling", values: &[("press_to", 4.0), ("press", 1.0), ("attack", 60.0), ("release", 500.0), ("tone", 0.58), ("high", 0.6), ("space", 0.35), ("ensemble", 0.6)] },
            Preset { name: "Clocks only", desc: "No ensemble, short and dry: a buzzing organ", values: &[("ensemble", 0.0), ("attack", 3.0), ("release", 60.0), ("space", 0.0), ("low", 0.6), ("middle", 0.7), ("high", 0.6), ("age", 0.0), ("body", 0.4)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 3, id: "keys", unit: "", desc: "Keys that sound now, released ones included, of 32." },
        ],
        sidechain: false,
        new: || Box::new(machine::Hearth::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
