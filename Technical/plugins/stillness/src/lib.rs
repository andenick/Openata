//! Stillness: hold, blur and smear the spectrum of whatever plays.

mod dsp;
mod picture;

use ct_core::*;
use ct_ui::Plugin;

params! {
    FREEZE = P::toggle("freeze", "Freeze", false).desc("Holds the sound of this moment for as long as it is on, at its pitch and without a loop. Play over it with Mix below 100 %. If nothing sounds yet, it waits for the next note.");
    BLUR = P::skew("blur", "Blur", 0.0, 30.0, 3.0, 2.0).unit(Unit::Sec).desc("How long every partial lingers after it stops, down to -60 dB. Short values soften, 2 to 6 s make pads out of notes, above that chords pile up into a haze. 0 is off.");
    SMEAR = P::pct("smear", "Smear", 0.0).desc("Spreads each partial over its neighbours, from a slight breath to a cloud of tuned noise. Pitch fades as it rises.");
    TILT = P::lin("tilt", "Tilt", -6.0, 6.0, -1.0).unit(Unit::Db).desc("Balance of the held sound in dB per octave around 1 kHz. Left is darker and sits behind the mix, right is glassy.");
    LOW = P::hz("low", "Low", 20.0, 2000.0, 150.0).desc("Only what lies above this is held. Everything below passes as it is, so bass and kick stay clean.");
    HIGH = P::hz("high", "High", 500.0, 20000.0, 12000.0).desc("Only what lies below this is held. Everything above passes as it is.");
    DRIFT = P::pct("drift", "Drift", 0.25).desc("Lets held partials wander. At 0 a frozen sound stands perfectly still; 20 to 40 % keeps it alive like an ensemble; 100 % shimmers.");
    MIX = P::pct("mix", "Mix", 0.5).desc("Up to 50 % the held sound rises under the original; above that the original gives way, until at 100 % only the held sound is left.");
    FADE_IN = P::skew("fade_in", "Fade in", 0.0, 3000.0, 300.0, 60.0).unit(Unit::Ms).group("Held sound").desc("How slowly new notes enter the held sound. At 0 attacks come through; 300 ms and more turn picked notes into swells.");
    SPREAD = P::pct("spread", "Spread", 0.6).group("Held sound").desc("How differently Drift and Smear move left and right. 0 keeps the image as it is, 100 % fills the room.");
    OUTPUT = P::db("output", "Output", -24.0, 12.0, 0.0).group("Held sound").desc("Level of everything that leaves the plugin.");
}

pub mod slot {
    pub const FROZEN: usize = 0;
    pub const HELD: usize = 1;
    pub const HELD_DB: usize = 2;
    pub const LIVE_DB: usize = 3;
    pub const SECONDS: usize = 4;
    /// 1 while Freeze is on but has found nothing to hold yet. For the picture.
    pub const WAITING: usize = 5;
}

macro_rules! meter {
    ($slot:expr, $id:literal, $unit:literal, $desc:literal) => {
        MeterSpec { slot: $slot, id: $id, unit: $unit, desc: $desc }
    };
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "stillness",
        name: "Stillness",
        kind: Kind::Effect,
        family: Family::Space,
        tagline: "Spectral freeze, blur and smear",
        guide: "Use Stillness to turn notes into pads, to hold a chord under a transition, or as a reverb without a room. Start with Blur: 0.5 to 1.5 s softens, 2 to 6 s sustains, more becomes a drone. Raise Low to 200 to 400 Hz so that the bass does not pile up; whatever is outside Low and High passes untouched. Smear 10 to 30 % adds breath, above 60 % it dissolves pitch. Switch Freeze on while the chord you want is sounding: it takes the last tenth of a second, so do it after the attack. Keep Drift at 20 to 40 % for long holds, 0 for an exact drone. On an insert, Mix 30 to 50 %; on a send, 100 %. Below about 100 Hz close notes merge, because the analysis window is 85 ms long. The plugin delays the track by that amount, and the host compensates; live playing through it feels late.",
        params: PARAMS,
        presets: &[
            Preset { name: "Notes into pads", desc: "Keys or guitar with a long, soft tail that follows the harmony", values: &[("blur", 5.0), ("smear", 0.08), ("low", 220.0), ("tilt", -1.5), ("mix", 0.4)] },
            Preset { name: "Vocal halo", desc: "A short glow behind a voice, nothing below 400 Hz", values: &[("blur", 1.2), ("smear", 0.2), ("low", 400.0), ("high", 9000.0), ("drift", 0.35), ("mix", 0.3)] },
            Preset { name: "Hold this chord", desc: "Freeze is on and catches the next thing you play; dry stays on top", values: &[("freeze", 1.0), ("drift", 0.3), ("low", 120.0), ("mix", 0.6)] },
            Preset { name: "Slow swell", desc: "Attacks vanish and notes breathe in over half a second", values: &[("fade_in", 600.0), ("blur", 4.0), ("low", 100.0), ("drift", 0.3), ("mix", 1.0)] },
            Preset { name: "Drums into weather", desc: "Loops become a moving bed of air, for transitions", values: &[("blur", 3.0), ("smear", 0.75), ("low", 300.0), ("tilt", -2.0), ("mix", 0.7), ("spread", 1.0)] },
            Preset { name: "Endless haze", desc: "Everything played in the last half minute, at once", values: &[("blur", 24.0), ("smear", 0.15), ("low", 200.0), ("high", 7000.0), ("tilt", -2.5), ("drift", 0.5), ("mix", 0.5)] },
            Preset { name: "Glass drone", desc: "Bright, still drone from any chord, exact in pitch", values: &[("freeze", 1.0), ("drift", 0.0), ("tilt", 2.0), ("low", 300.0), ("mix", 1.0), ("output", -3.0)] },
            Preset { name: "Just soften", desc: "Takes the edge off a stiff part without an audible tail", values: &[("blur", 0.35), ("low", 60.0), ("drift", 0.1), ("tilt", 0.0), ("mix", 0.6)] },
            Preset { name: "Whispered double", desc: "The part as tuned breath in the background", values: &[("blur", 0.5), ("smear", 0.45), ("low", 500.0), ("tilt", 1.0), ("spread", 1.0), ("mix", 0.35)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            meter!(slot::FROZEN, "frozen", "", "1 while a sound is held by Freeze. 0 with Freeze on means it is still waiting for sound."),
            meter!(slot::SECONDS, "frozen_for", "s", "How long the present freeze has lasted."),
            meter!(slot::HELD, "held_share", "%", "Share of the held band's energy that is lingering rather than arriving now."),
            meter!(slot::HELD_DB, "held_level", "dB", "Level of the held sound inside Low and High, before Mix."),
            meter!(slot::LIVE_DB, "live_level", "dB", "Level of the input inside Low and High. If held_level stays far above it, the tail covers the part."),
        ],
        sidechain: false,
        new: || Box::new(dsp::Stillness::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
