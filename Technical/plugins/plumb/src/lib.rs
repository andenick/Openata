//! Plumb: a loudness, true-peak, balance and stereo meter that also publishes every number for agents.

mod dsp;
mod picture;

use ct_core::*;
use ct_ui::Plugin;

pub const SPANS: [f32; 5] = [10.0, 30.0, 60.0, 180.0, 600.0];

params! {
    TARGET = P::lin("target", "Target LUFS", -36.0, -6.0, -14.0).desc("The loudness you are aiming for, in LUFS. Streaming services play music at about -14, European broadcast asks for -23, club masters often sit near -8. Only the reading changes, never the sound.");
    LIMIT = P::db("peak_limit", "Peak limit", -6.0, 0.0, -1.0).desc("The highest true peak you accept, in dBTP. Peaks above it are counted and marked along the top of the picture. -1 leaves room for MP3 and AAC encoding.");
    SPAN = P::choice("span", "Time span", &["10 s", "30 s", "1 min", "3 min", "10 min"], 1).desc("How much time the loudness picture covers. Short spans show phrases, long ones show how verse and chorus compare.");
    SLOPE = P::lin("slope", "Slope", 0.0, 6.0, 4.5).desc("Tilts the spectrum display, in dB per octave. At 3 pink noise looks flat, at 4.5 most finished mixes do. Only the drawing changes.");
    SPEED = P::ms("speed", "Averaging", 50.0, 3000.0, 400.0).desc("How slowly the thin live spectrum line moves. Low values follow single hits, high values show the balance of a phrase.");
    MEASURE = P::toggle("measure", "Measure", true).desc("Off holds every reading where it is. Switching it on again starts a new measurement from zero.");
    LISTEN = P::choice("listen", "Listen", &["Stereo", "Mono", "Side", "Bass", "Phone"], 0).desc("Changes only what you hear, not what is measured. Mono, Side, everything below 150 Hz, or the band a phone speaker plays. Set back to Stereo before you export.");
    TRIM = P::db("trim", "Trim", -24.0, 24.0, 0.0).desc("Output level. All readings follow it at once, as if the whole measured passage had been played at this level, so you can dial it in after listening.");
    AUTO = P::toggle("restart_on_play", "Fresh on play", true).group("Measurement").desc("Starts a new measurement each time the host starts playing. Switch it off to measure a song in several passes.");
    TOLERANCE = P::lin("tolerance", "Tolerance LU", 0.1, 3.0, 1.0).group("Measurement").desc("How far from the target still counts as on target, in LU either way. Broadcasters allow 0.5 to 1.");
}

/// `Viz` slots. The order is private; agents see the ids in `meters`.
pub mod slot {
    pub const INTEGRATED: usize = 0;
    pub const SHORT: usize = 1;
    pub const MOMENTARY: usize = 2;
    pub const MAX_SHORT: usize = 3;
    pub const MAX_MOMENTARY: usize = 4;
    pub const RANGE: usize = 5;
    pub const TRUE_PEAK: usize = 6;
    pub const OVERS: usize = 7;
    pub const TO_TARGET: usize = 8;
    pub const PLR: usize = 9;
    pub const CORRELATION: usize = 10;
    pub const CORRELATION_AVG: usize = 11;
    pub const CORRELATION_LOW: usize = 12;
    pub const MONO_CHANGE: usize = 13;
    pub const BALANCE: usize = 14;
    pub const SECONDS: usize = 15;
    pub const TILT: usize = 16;
    /// Ten octave bands, 31 Hz to 16 kHz.
    pub const OCTAVES: usize = 17;
    /// Seconds the history curves cover right now, for the picture only.
    pub const SHOWN: usize = 40;
}

macro_rules! meter {
    ($slot:expr, $id:literal, $unit:literal, $desc:literal) => {
        MeterSpec { slot: $slot, id: $id, unit: $unit, desc: $desc }
    };
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "plumb",
        name: "Plumb",
        kind: Kind::Effect,
        family: Family::Utility,
        tagline: "Loudness, true peak, spectrum and stereo in one view",
        guide: "Use Plumb to measure instead of guessing. Put it last on the master, or after anything you want to compare before and after. Set Target (-14 for streaming, -23 for broadcast), play the loudest part or the whole song, then read integrated, true_peak and range. Readings need at least 3 s of sound; seconds says how much was heard, and loudness reads -70 until there is any. to_target is the gain in dB that would land on the target: add it to Trim, then check that true_peak stays under Peak limit. To compare two versions, switch Measure off and on before each pass so neither contaminates the other. mono_change below -3 means the mix loses a lot on a mono speaker. tilt and the octave meters describe tonal balance: pink noise reads tilt 0, most mixes fall between -2 and -6 dB per octave. The sound passes through untouched while Trim is 0 and Listen is Stereo.",
        params: PARAMS,
        presets: &[
            Preset { name: "Streaming master", desc: "-14 LUFS with 1 dB of peak room, for Spotify, YouTube and similar services", values: &[("target", -14.0), ("peak_limit", -1.0), ("span", 3.0)] },
            Preset { name: "Apple Music", desc: "-16 LUFS and -1 dBTP, the level Sound Check plays at", values: &[("target", -16.0), ("span", 3.0)] },
            Preset { name: "Broadcast R 128", desc: "European television and radio: -23 LUFS within half a LU, peaks under -1 dBTP", values: &[("target", -23.0), ("tolerance", 0.5), ("span", 4.0)] },
            Preset { name: "Podcast", desc: "Spoken word at -16 LUFS, watching single sentences", values: &[("target", -16.0), ("span", 1.0), ("tolerance", 1.0), ("slope", 3.0)] },
            Preset { name: "Club master", desc: "-8 LUFS for loud electronic music; the peak limit is close to full scale", values: &[("target", -8.0), ("peak_limit", -0.3), ("span", 2.0)] },
            Preset { name: "Mix headroom", desc: "Leave space for mastering: -20 LUFS with peaks under -6 dBTP", values: &[("target", -20.0), ("peak_limit", -6.0), ("tolerance", 2.0)] },
            Preset { name: "Phone check", desc: "Hear the band a phone speaker plays while the readings stay on the full mix", values: &[("listen", 4.0)] },
            Preset { name: "Mono check", desc: "Hear both channels summed, to catch parts that vanish", values: &[("listen", 1.0), ("span", 0.0)] },
            Preset { name: "Bass check", desc: "Hear only what is below 150 Hz, with a slow spectrum", values: &[("listen", 3.0), ("speed", 1500.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            meter!(slot::INTEGRATED, "integrated", "LUFS", "Gated loudness of everything since the measurement started (EBU R 128). The number streaming services use. -70 means nothing measured yet."),
            meter!(slot::TO_TARGET, "to_target", "dB", "Gain that would bring integrated to the target. Add it to Trim. 0 until something was measured."),
            meter!(slot::TRUE_PEAK, "true_peak", "dBTP", "Highest peak between samples since the start, after Trim. Keep it under Peak limit. -120 means silence."),
            meter!(slot::OVERS, "overs", "", "Number of 50 ms moments whose true peak exceeded Peak limit."),
            meter!(slot::RANGE, "range", "LU", "Loudness range (LRA). Under 5 is dense pop, 10 and more is dynamic. Needs about 10 s."),
            meter!(slot::SHORT, "short_term", "LUFS", "Loudness of the last 3 s."),
            meter!(slot::MOMENTARY, "momentary", "LUFS", "Loudness of the last 400 ms."),
            meter!(slot::MAX_SHORT, "max_short_term", "LUFS", "Loudest 3 s so far: how loud the loudest section is."),
            meter!(slot::MAX_MOMENTARY, "max_momentary", "LUFS", "Loudest 400 ms so far."),
            meter!(slot::PLR, "peak_to_loudness", "dB", "true_peak minus integrated. Under 8 is heavily limited, 12 and more is open."),
            meter!(slot::CORRELATION, "correlation", "", "Stereo correlation now, -1 to 1. Below 0 cancels in mono."),
            meter!(slot::CORRELATION_AVG, "correlation_average", "", "Stereo correlation of the whole measurement."),
            meter!(slot::CORRELATION_LOW, "correlation_low", "", "Correlation below 150 Hz over the whole measurement. Should stay above 0.8 for clubs and vinyl."),
            meter!(slot::MONO_CHANGE, "mono_change", "LU", "Loudness change when summed to mono. 0 for a mono mix, about -3 for unrelated channels, lower means cancellation."),
            meter!(slot::BALANCE, "balance", "dB", "Right level minus left level over the measurement. 0 is centred."),
            meter!(slot::TILT, "tilt", "dB/oct", "Slope of the average spectrum from 63 Hz to 8 kHz, measured in octave bands. Pink noise is 0, more negative is darker."),
            meter!(slot::SECONDS, "seconds", "s", "Length of the current measurement."),
            meter!(slot::OCTAVES, "octave_31", "dB", "Average RMS level of the octave around 31 Hz (sub)."),
            meter!(slot::OCTAVES + 1, "octave_63", "dB", "Average RMS level around 63 Hz (kick, bass fundamentals)."),
            meter!(slot::OCTAVES + 2, "octave_125", "dB", "Average RMS level around 125 Hz (bass, warmth)."),
            meter!(slot::OCTAVES + 3, "octave_250", "dB", "Average RMS level around 250 Hz (body, mud)."),
            meter!(slot::OCTAVES + 4, "octave_500", "dB", "Average RMS level around 500 Hz (boxiness)."),
            meter!(slot::OCTAVES + 5, "octave_1k", "dB", "Average RMS level around 1 kHz (presence of melody)."),
            meter!(slot::OCTAVES + 6, "octave_2k", "dB", "Average RMS level around 2 kHz (attack, consonants)."),
            meter!(slot::OCTAVES + 7, "octave_4k", "dB", "Average RMS level around 4 kHz (clarity, harshness)."),
            meter!(slot::OCTAVES + 8, "octave_8k", "dB", "Average RMS level around 8 kHz (sibilance, sparkle)."),
            meter!(slot::OCTAVES + 9, "octave_16k", "dB", "Average RMS level around 16 kHz (air)."),
        ],
        sidechain: false,
        new: || Box::new(dsp::Plumb::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
