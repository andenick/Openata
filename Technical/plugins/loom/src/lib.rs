//! Loom: a wavetable polysynth. Eight computed tables, six ways to bend a wave while it is read,
//! up to seven readers per note, and a hand that moves through the table.

mod picture;
mod synth;
mod voice;
pub mod waves;

use ct_core::*;
use ct_ui::Plugin;

params! {
    POSITION = P::pct("position", "Position", 0.24).desc("Place in the table, from its first wave to its twelfth. This is the main timbre control; pressure moves it by default.");
    WARP = P::pct("warp", "Warp", 0.0).desc("How far the wave is bent while it is read. Warp type says in which way; with Off it does nothing.");
    DETUNE = P::skew("detune", "Detune", 0.0, 60.0, 14.0, 13.0).unit(Unit::Cents).desc("Distance of the outermost readers from the pitch. Does nothing with Unison at 1.");
    CUTOFF = P::log("cutoff", "Cutoff", 30.0, 18000.0, 1500.0).unit(Unit::Hz).desc("Where the filter bends, before envelope, velocity and keyboard move it.");
    RESONANCE = P::pct("resonance", "Resonance", 0.22).desc("Peak at the cutoff. A soft ceiling keeps it from running away.");
    FILTER_ENV = P::bipolar("filter_env", "Filter env", 0.3).desc("How far the envelope opens the filter, up to seven octaves; negative values close it.");
    MOTION = P::pct("motion", "Motion", 0.35).desc("Each voice wanders through the table on its own, so held chords never stand still.");
    SPACE = P::pct("space", "Space", 0.24).desc("A large, slightly moving plate reverb.");
    BANK = P::choice("table", "Table", waves::NAMES, 0).group("Wave").desc("Daybreak: a filter opening on a saw. Reeds: square to thin pulse. Throat: vowels. Glass: few, far partials. Stairs: a sine on fewer and fewer steps. Metal: deepening modulation. Tide: travelling notches. Moss: partials that come and go.");
    WARP_TYPE = P::choice("warp_type", "Warp type", waves::WARPS, 1).group("Wave").desc("Bend leans the wave to one side. Sync restarts it faster and faster. Pinch squeezes it into a pulse. Feedback and Ripple modulate it with one or five cycles of a sine. Steps reads it on stairs. With Off, pressure or slide sent to Warp has nothing to act on.");
    UNISON = P::int("unison", "Unison", 1, 7, 3).group("Wave").desc("Readers per note, spread by Detune and Spread.");
    SPREAD = P::pct("spread", "Spread", 0.8).group("Wave").desc("How far apart the readers stand between the speakers.");
    ATTACK = P::ms("attack", "Attack", 0.5, 6000.0, 6.0).group("Envelope").desc("Time to reach full level. The envelope also moves filter, position and warp.");
    DECAY = P::ms("decay", "Decay", 5.0, 12000.0, 1400.0).group("Envelope").desc("Time to fall to the sustain level.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.55).group("Envelope").desc("Level held while the key is down.");
    RELEASE = P::ms("release", "Release", 5.0, 12000.0, 480.0).group("Envelope").desc("Time to die away after the key is let go.");
    GLIDE = P::skew("glide", "Glide", 0.0, 1500.0, 150.0, 0.0).unit(Unit::Ms).group("Envelope").desc("Time to slide from the last note played to the new one.");
    FILTER = P::choice("filter", "Filter", &["Low 24 dB", "Low 12 dB", "Band", "High"], 0).group("Filter").desc("Slope and kind of the filter.");
    DRIVE = P::db("drive", "Drive", 0.0, 24.0, 3.0).group("Filter").desc("Pushes the waves into a soft limit before the filter. Loudness stays close.");
    KEY_FOLLOW = P::pct("key_follow", "Key follow", 0.4).group("Filter").desc("How much higher notes open the filter. 100 % keeps the timbre the same over the keyboard.");
    MOTION_RATE = P::log("motion_rate", "Motion rate", 0.02, 8.0, 0.22).unit(Unit::Hz).group("Movement").desc("Speed at which the voices wander.");
    ENV_POSITION = P::bipolar("env_position", "Env to position", 0.12).group("Movement").desc("Moves through the table with the envelope: a strike that settles, or a swell.");
    ENV_WARP = P::bipolar("env_warp", "Env to warp", 0.0).group("Movement").desc("Moves the warp with the envelope.");
    SUB = P::pct("sub", "Sub", 0.15).group("Output").desc("A sine an octave below, before the filter.");
    VELOCITY = P::pct("velocity", "Velocity", 0.5).group("Output").desc("How much a hard stroke is louder, brighter and further into the table.");
    LEVEL = P::db("level", "Level", -24.0, 6.0, 0.0).group("Output").desc("Output level. Loud chords are rounded off gently above half scale.");
    PRESS_TO = P::choice("press_to", "Press to", &["Position", "Warp", "Brightness", "Swell", "Vibrato"], 0).group("Touch").desc("What pressing one key harder does to that note alone: moves it through the table, warps it (choose a Warp type), opens its filter, swells it, or shakes it. Swell at 100 % is all but silent until you press; at 80 % a keyboard without pressure can still play it.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. Negative values go the other way.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Position", "Warp", "Resonance"], 1).group("Touch").desc("What moving the finger up the pad does to that note, on controllers that send it (MPE). Warp needs a Warp type other than Off.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "loom",
        name: "Loom",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Wavetable synth you press your way through",
        guide: "Use Loom when a sound should change its shape and not only its brightness: evolving pads, talking leads, glassy plucks, growling basses. Choose Table, then sweep Position to hear what it holds. Warp bends the wave on top: Sync and Pinch are vocal and sharp, Bend adds harmonics quietly, Steps is harsh. Pressure travels through the table note by note, so one finger of a held chord can open while the others rest. For a bass use Unison 1, Sub 40 % and Low 24 dB; for a pad Unison 5 to 7, Attack above 300 ms and Motion above 50 %. Motion moves each voice separately; Motion rate below 0.3 Hz is a drift, above 4 Hz a flutter. Env to position gives plucks that fall back through the table. Lower Level by 3 dB for dense chords with seven readers.",
        params: PARAMS,
        presets: &[
            Preset { name: "First light", desc: "Slow pad that opens where you press", values: &[("position", 0.12), ("unison", 5.0), ("attack", 520.0), ("release", 2600.0), ("sustain", 0.85), ("motion", 0.6), ("space", 0.45), ("cutoff", 2600.0), ("filter_env", 0.15), ("press", 0.6)] },
            Preset { name: "Says something", desc: "Vowels under the finger; hold one note and lean", values: &[("table", 2.0), ("warp_type", 3.0), ("position", 0.05), ("unison", 2.0), ("detune", 7.0), ("press", 0.75), ("cutoff", 5200.0), ("filter_env", 0.1), ("filter", 1.0), ("motion", 0.15), ("glide", 60.0), ("sustain", 0.9), ("sub", 0.25), ("key_follow", 0.6)] },
            Preset { name: "Glass harbour", desc: "Struck glass that falls back through its partials", values: &[("table", 3.0), ("position", 0.18), ("env_position", 0.6), ("unison", 2.0), ("detune", 6.0), ("decay", 1500.0), ("sustain", 0.0), ("release", 1300.0), ("cutoff", 6000.0), ("filter_env", 0.1), ("motion", 0.3), ("space", 0.5), ("sub", 0.1), ("drive", 0.0), ("velocity", 0.75)] },
            Preset { name: "Root growl", desc: "Bass that snarls under pressure", values: &[("table", 5.0), ("position", 0.25), ("unison", 1.0), ("sub", 0.45), ("cutoff", 420.0), ("filter_env", 0.42), ("resonance", 0.3), ("decay", 420.0), ("sustain", 0.5), ("release", 110.0), ("drive", 11.0), ("space", 0.0), ("motion", 0.1), ("press", 0.7), ("key_follow", 0.25), ("glide", 25.0)] },
            Preset { name: "Hard edge", desc: "Sync lead; pressure tears it, slide closes the table", values: &[("table", 0.0), ("position", 0.7), ("warp_type", 2.0), ("warp", 0.18), ("press_to", 1.0), ("press", 0.6), ("slide_to", 0.0), ("unison", 2.0), ("detune", 9.0), ("cutoff", 6500.0), ("sustain", 0.85), ("release", 260.0), ("glide", 45.0), ("space", 0.25), ("filter_env", 0.1), ("slide", -0.6)] },
            Preset { name: "Wide tide", desc: "Seven readers, notches drifting through a wide chord", values: &[("table", 6.0), ("position", 0.45), ("unison", 7.0), ("detune", 19.0), ("spread", 1.0), ("motion", 0.8), ("motion_rate", 0.12), ("attack", 90.0), ("release", 1500.0), ("sustain", 0.8), ("cutoff", 3800.0), ("space", 0.4), ("level", -2.0)] },
            Preset { name: "Stair pluck", desc: "Short, blocky and bright, for fast patterns", values: &[("table", 4.0), ("position", 0.55), ("env_position", -0.35), ("unison", 2.0), ("detune", 8.0), ("decay", 260.0), ("sustain", 0.0), ("release", 220.0), ("cutoff", 900.0), ("filter_env", 0.5), ("resonance", 0.4), ("space", 0.2), ("velocity", 0.8), ("motion", 0.15)] },
            Preset { name: "Breath in moss", desc: "Soft until pressed: every note swells under its own finger", values: &[("table", 7.0), ("position", 0.4), ("press_to", 3.0), ("press", 0.8), ("slide_to", 0.0), ("slide", 0.8), ("unison", 5.0), ("detune", 11.0), ("attack", 40.0), ("release", 1800.0), ("sustain", 1.0), ("motion", 0.7), ("cutoff", 5000.0), ("filter", 1.0), ("space", 0.5)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 32, id: "voices", unit: "", desc: "Voices sounding now, of 8." },
            MeterSpec { slot: 1, id: "position", unit: "", desc: "Place in the table of the first voice, 0 to 1, with every movement included." },
        ],
        sidechain: false,
        new: || Box::new(synth::Loom::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
