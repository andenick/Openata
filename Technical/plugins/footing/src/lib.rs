//! Footing: line up kick and bass, and shape the octave that carries them.

mod dsp;
mod picture;

use ct_core::*;
use ct_ui::Plugin;

params! {
    DELAY = P::lin("delay", "Delay", 0.0, 20.0, 0.0).unit(Unit::Ms).desc("Moves this track later, so that its low waves rise together with the kick's. A few milliseconds are enough. The picture marks the value that adds up best.");
    PHASE = P::lin("phase", "Phase", 0.0, 180.0, 0.0).unit(Unit::Degrees).desc("Turns the phase of the lows without moving the attack, for when the delay fits the first wave but not the following ones. Read at the Phase at frequency.");
    FLIP = P::toggle("flip", "Flip", false).desc("Inverts polarity. Try it first: if the low end gets bigger, leave it on.");
    MONO = P::hz("mono_below", "Mono below", 20.0, 300.0, 20.0).desc("Centres everything under this frequency, so that big systems and vinyl get a solid low end. 20 Hz is off.");
    SUB = P::pct("sub", "Sub", 0.0).desc("Adds a clean tone one octave under the bass or kick, following its level. For parts that sound thin on big speakers. 30 % is already a lot.");
    HARMONICS = P::pct("harmonics", "Harmonics", 0.0).desc("Adds the second to fourth harmonic of the low notes, so that small speakers let you hear a bass they cannot play.");
    TIGHTEN = P::pct("tighten", "Tighten", 0.0).desc("Makes low notes and kicks die away faster after their peak, up to three times. Held notes keep their level. Clears boom without thinning the hit.");
    OUTPUT = P::db("output", "Output", -24.0, 12.0, 0.0).desc("Level after everything else. Sub and Harmonics add energy; take it back here.");
    CROSS = P::hz("low_band", "Low band", 60.0, 250.0, 120.0).group("Low end").desc("Where the low end stops: Tighten works below it, Harmonics are made from it, and the picture and the fit reading look at it.");
    LISTEN = P::choice("listen", "Listen", &["Full", "Low end", "With kick"], 0).group("Low end").desc("Low end: only what is under Low band. With kick: the same with the sidechain added, which is what you are lining up. Set back to Full before you export.");
    PHASE_AT = P::hz("phase_at", "Phase at", 30.0, 150.0, 55.0).group("Low end").desc("The frequency at which Phase turns by the angle shown. Set it to the note the kick and bass share.");
    SUB_BELOW = P::hz("sub_below", "Sub below", 30.0, 80.0, 50.0).group("Low end").desc("Highest frequency the added sub may reach. It is made from the octave above: at 50 Hz, notes up to 100 Hz get a sub.");
}

pub mod slot {
    pub const FIT: usize = 0;
    pub const BEST_DELAY: usize = 1;
    pub const BEST_FLIP: usize = 2;
    pub const BEST_FIT: usize = 3;
    pub const CONFIDENCE: usize = 4;
    pub const TIGHTEN: usize = 5;
    pub const SUB: usize = 6;
    pub const LOW_CORRELATION: usize = 7;
    pub const KICK: usize = 8;
    /// Counts published waveforms, for the picture.
    pub const SHOTS: usize = 9;
}

macro_rules! meter {
    ($slot:expr, $id:literal, $unit:literal, $desc:literal) => {
        MeterSpec { slot: $slot, id: $id, unit: $unit, desc: $desc }
    };
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "footing",
        name: "Footing",
        kind: Kind::Effect,
        family: Family::Utility,
        tagline: "Lines up kick and bass, tightens and extends the low end",
        guide: "Use Footing when kick and bass are each fine alone but weak or boomy together. Put it on the bass and route the kick to the sidechain. Play both, then read fit: +3 dB means the two add up fully, 0 that they ignore each other, below 0 that they cancel. best_delay and best_flip are what the plugin measures as the best setting for this material and best_fit what it would give; copy them into Delay and Flip when confidence is above 0.3, then fine-tune with Phase. If confidence is low the bass line changes notes too much for one setting to help. Without a sidechain the plugin still works on a bass, kick or bus: Mono below 100 to 150 Hz, Tighten 20 to 50 % against boom, Harmonics 20 to 40 % for small speakers, Sub 15 to 30 % for thin sources. Turn Output down by what Sub adds. Everything is transparent at defaults.",
        params: PARAMS,
        presets: &[
            Preset { name: "Bass foundation", desc: "Centred, slightly tighter bass that still reads on small speakers", values: &[("mono_below", 120.0), ("tighten", 0.3), ("harmonics", 0.22), ("output", -0.5)] },
            Preset { name: "Boomy kick", desc: "Shortens a kick or tom that rings into the next beat", values: &[("tighten", 0.6), ("low_band", 150.0)] },
            Preset { name: "Thin bass", desc: "An octave of clean sub under a bass that has none", values: &[("sub", 0.35), ("sub_below", 50.0), ("mono_below", 100.0), ("output", -1.5)] },
            Preset { name: "Phone speaker bass", desc: "Strong harmonics so that an 808 is audible on a phone", values: &[("harmonics", 0.6), ("low_band", 100.0), ("output", -1.5)] },
            Preset { name: "Half a wave later", desc: "Quick check at a 50 Hz kick: 10 ms later, for a bass that starts early", values: &[("delay", 10.0)] },
            Preset { name: "Opposite polarity", desc: "Flip only: the first thing to try when the low end vanishes with both playing", values: &[("flip", 1.0)] },
            Preset { name: "Bus clean-up", desc: "Mono lows and a little less ring on a drum and bass bus", values: &[("mono_below", 140.0), ("tighten", 0.2)] },
            Preset { name: "Huge and slow", desc: "Heavy sub and harmonics for half-time and dub", values: &[("sub", 0.6), ("sub_below", 45.0), ("harmonics", 0.35), ("mono_below", 150.0), ("output", -3.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            meter!(slot::FIT, "fit", "dB", "Low-end level of kick and bass together against the two apart: +3 adds fully, 0 unrelated, negative cancels. 0 without a sidechain."),
            meter!(slot::BEST_DELAY, "best_delay", "ms", "Delay at which this track and the sidechain add up best."),
            meter!(slot::BEST_FLIP, "best_flip", "", "1 if Flip should be on together with best_delay."),
            meter!(slot::BEST_FIT, "best_fit", "dB", "The fit that best_delay and best_flip would give."),
            meter!(slot::CONFIDENCE, "confidence", "", "How alike the two lows are at the best setting, 0 to 1. Under 0.3, alignment will not help."),
            meter!(slot::TIGHTEN, "tighten_reduction", "dB", "How far Tighten holds the lows down right now."),
            meter!(slot::SUB, "sub_level", "dBFS", "Level of the added sub tone, -120 when silent."),
            meter!(slot::LOW_CORRELATION, "low_correlation", "", "Stereo correlation under Low band at the output. 1 is mono."),
            meter!(slot::KICK, "sidechain_level", "dBFS", "Low-end level of the sidechain, -120 when nothing arrives."),
        ],
        sidechain: true,
        new: || Box::new(dsp::Footing::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
