//! Yardstick: compare a mix with a captured reference at equal loudness.

mod dsp;
mod picture;

use ct_core::*;
use ct_ui::Plugin;

params! {
    LISTEN = P::choice("listen", "Listen", &["Mix", "Captured", "Sidechain"], 0).desc("What you hear: your mix, a loop of the captured reference, or whatever arrives at the sidechain. Set back to Mix before you export. Without a reference you keep hearing the mix.");
    CAPTURE = P::toggle("capture", "Capture", false).transient().desc("While on, Yardstick learns the sound that plays: its tonal range, loudness, punch and width, and the last 20 seconds as a loop. Switching it on starts over in the chosen slot. A captured reference is lost when the project is closed.");
    SLOT = P::choice("slot", "Reference", &["A", "B", "C"], 0).desc("Which of three references to capture into and compare with. An empty slot shows a typical finished mix instead.");
    MATCH = P::toggle("match", "Level match", true).desc("Plays the reference as loud as your mix, so that you judge tone and not level. Your mix is never touched.");
    BAND = P::choice("band", "Band", &["Full", "Low", "Low mid", "Mid", "High mid", "High"], 0).desc("Solo one range of mix and reference alike: below 120 Hz, to 500, to 2000, to 6000, and above. The quickest way to hear why a low end differs.");
    CHANNEL = P::choice("channel", "Channel", &["Stereo", "Mono", "Side"], 0).desc("Hear both in stereo, summed to mono, or only what differs between left and right.");
    SMOOTH = P::log("smoothing", "Smoothing", 0.33, 2.0, 0.67).desc("Width in octaves over which the curves are averaged. Low shows single resonances, high shows overall balance.");
    SPEED = P::log("averaging", "Averaging", 1.0, 30.0, 6.0).unit(Unit::Sec).desc("How many seconds of your mix the thick line describes. Short follows a section, long describes the whole song.");
    FROM = P::choice("capture_from", "Capture from", &["This track", "Sidechain"], 0).group("Reference").desc("Where Capture listens. This track: solo the reference so that it runs through here. Sidechain: route the reference track to the sidechain input and leave it playing.");
    REF_TRIM = P::db("reference_trim", "Reference trim", -12.0, 12.0, 0.0).group("Reference").desc("Extra level for the reference, on top of Level match. Leave at 0 unless a master is so dense that it still feels louder.");
}

/// `Viz` slots; agents see the ids in `meters`.
pub mod slot {
    pub const MIX_LOUDNESS: usize = 0;
    pub const REF_LOUDNESS: usize = 1;
    pub const LOUDNESS_DIFF: usize = 2;
    pub const MATCH_GAIN: usize = 3;
    pub const PUNCH_DIFF: usize = 4;
    pub const WIDTH_DIFF: usize = 5;
    pub const OUTSIDE: usize = 6;
    pub const WORST_HZ: usize = 7;
    pub const WORST_DB: usize = 8;
    pub const SECONDS: usize = 9;
    pub const MIX_SECONDS: usize = 10;
    /// Ten octaves, 31 Hz to 16 kHz: mix minus reference.
    pub const DIFF: usize = 11;
    /// 1 while capturing. For the picture.
    pub const CAPTURING: usize = 30;
}

macro_rules! meter {
    ($slot:expr, $id:literal, $unit:literal, $desc:literal) => {
        MeterSpec { slot: $slot, id: $id, unit: $unit, desc: $desc }
    };
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "yardstick",
        name: "Yardstick",
        kind: Kind::Effect,
        family: Family::Utility,
        tagline: "Compare your mix with a reference at equal loudness",
        guide: "Use Yardstick last on the master to find out how a mix differs from a song that already sounds right. Solo the reference so it runs through this plugin (or route it to the sidechain and set Capture from), switch Capture on for 20 to 60 s of its loudest section, then off. Play the same kind of section of your mix for at least as long as Averaging. The pale band is where the reference spends its time; the thick line is the mix; dark areas are where the mix leaves the band. Read worst_hz and worst_db first, then the diff meters: +4 at 250 means the mix has 4 dB more there relative to its own loudness. Correct broad differences of 2 dB or more, on the tracks that cause them, and ignore single narrow ones. Switch Listen between Mix and Captured to hear it; they are level matched. reference_seconds at 0 means nothing is captured and the curve is only a generic finished mix. Captures are not saved with the session. Set Listen, Band and Channel back before exporting.",
        params: PARAMS,
        presets: &[
            Preset { name: "Master check", desc: "Overall balance of a whole song against the reference, broadly smoothed", values: &[("smoothing", 1.0), ("averaging", 12.0)] },
            Preset { name: "Hunt resonances", desc: "Fine detail to find single notes and rings that stick out", values: &[("smoothing", 0.33), ("averaging", 4.0)] },
            Preset { name: "Section by section", desc: "The line follows a verse or drop within two seconds", values: &[("averaging", 2.0), ("smoothing", 0.8)] },
            Preset { name: "Compare low end", desc: "Hear only what is below 120 Hz in mix and reference", values: &[("band", 1.0), ("averaging", 8.0)] },
            Preset { name: "Compare voices", desc: "Hear only 500 Hz to 2 kHz, where vocals and leads compete", values: &[("band", 3.0)] },
            Preset { name: "Compare air", desc: "Hear only what is above 6 kHz: hats, breath and sheen", values: &[("band", 5.0)] },
            Preset { name: "Compare width", desc: "Hear only the side signal of both", values: &[("channel", 2.0)] },
            Preset { name: "Live sidechain", desc: "Reference track routed to the sidechain, heard live and level matched", values: &[("listen", 2.0), ("capture_from", 1.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            meter!(slot::WORST_DB, "worst_db", "dB", "Largest difference between mix and reference after smoothing, 40 Hz to 16 kHz. Positive: the mix has more."),
            meter!(slot::WORST_HZ, "worst_hz", "Hz", "Where that largest difference is."),
            meter!(slot::OUTSIDE, "outside", "%", "Share of the spectrum where the mix leaves the reference's normal range. Under 15 is close."),
            meter!(slot::DIFF, "diff_31", "dB", "Mix minus reference in the octave around 31 Hz, both at equal loudness."),
            meter!(slot::DIFF + 1, "diff_63", "dB", "Mix minus reference around 63 Hz."),
            meter!(slot::DIFF + 2, "diff_125", "dB", "Mix minus reference around 125 Hz."),
            meter!(slot::DIFF + 3, "diff_250", "dB", "Mix minus reference around 250 Hz."),
            meter!(slot::DIFF + 4, "diff_500", "dB", "Mix minus reference around 500 Hz."),
            meter!(slot::DIFF + 5, "diff_1k", "dB", "Mix minus reference around 1 kHz."),
            meter!(slot::DIFF + 6, "diff_2k", "dB", "Mix minus reference around 2 kHz."),
            meter!(slot::DIFF + 7, "diff_4k", "dB", "Mix minus reference around 4 kHz."),
            meter!(slot::DIFF + 8, "diff_8k", "dB", "Mix minus reference around 8 kHz."),
            meter!(slot::DIFF + 9, "diff_16k", "dB", "Mix minus reference around 16 kHz."),
            meter!(slot::MIX_LOUDNESS, "mix_loudness", "LUFS", "K-weighted loudness of the mix over the averaging time. -70 until something was heard."),
            meter!(slot::REF_LOUDNESS, "reference_loudness", "LUFS", "Gated loudness of the captured reference. -70 when nothing is captured."),
            meter!(slot::LOUDNESS_DIFF, "loudness_difference", "LU", "Mix minus reference before level matching. 0 when nothing is captured."),
            meter!(slot::MATCH_GAIN, "match_gain", "dB", "Gain applied to the reference right now when you listen to it."),
            meter!(slot::PUNCH_DIFF, "punch_difference", "dB", "Peak above loudness, mix minus reference. Negative: the mix is more squashed."),
            meter!(slot::WIDTH_DIFF, "width_difference", "dB", "Side level relative to mid, mix minus reference. Positive: the mix is wider."),
            meter!(slot::SECONDS, "reference_seconds", "s", "Sound captured into the current slot. 0 means none: the curve shown is a generic finished mix."),
            meter!(slot::MIX_SECONDS, "mix_seconds", "s", "How much of the mix the readings are based on, up to three times the averaging time."),
        ],
        sidechain: true,
        new: || Box::new(dsp::Yardstick::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
