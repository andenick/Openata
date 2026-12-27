//! Slowtime: half-time, reverse, tape stop and varispeed, locked to the bar.
//!
//! The sound is written to a loop of tape and read by heads that move at another speed. At the
//! start of every window the read head returns to the present, so the groove never drifts away.

mod dsp;
mod picture;
mod tape;

use ct_core::*;
use ct_ui::Plugin;

pub const WINDOWS: &[&str] = &["1/8", "1/4", "1/2", "1 bar", "2 bars", "4 bars"];
const STOPS: &[&str] = &["1/16", "1/8", "1/4", "1/2", "1 bar", "2 bars"];
const STARTS: &[&str] = &["Instant", "1/16", "1/8", "1/4", "1/2"];
const AUTO: &[&str] = &["Off", "1 bar", "2 bars", "4 bars", "8 bars"];

params! {
    SPEED = P::log("speed", "Speed", 0.25, 2.0, 0.5).unit(Unit::Percent).smooth(0.0).desc("Playback speed. 50 % is half-time, an octave down. 200 % plays the last window twice, an octave up. 100 % leaves the sound alone.");
    WINDOW = P::choice("window", "Window", WINDOWS, 3).desc("How often the tape catches up with the song. One bar keeps a groove recognisable; 1/8 or 1/4 turns it into a stutter.");
    REVERSE = P::toggle("reverse", "Reverse", false).desc("Plays each window backwards, starting from the beat it has just heard.");
    STOP = P::toggle("stop", "Stop", false).desc("Brakes the tape to a standstill. Switch it off and the tape spins up again from the present.");
    FADE = P::skew("crossfade", "Crossfade", 1.0, 250.0, 25.0, 20.0).unit(Unit::Ms).desc("Blend where the tape jumps back to the present. It ends exactly on the beat, so attacks stay sharp. Raise it for pads.");
    TONE = P::bipolar("tone", "Tone", 0.0).desc("Tilts the slowed sound darker or brighter around 800 Hz. Slowed material often wants a little more top.");
    LOW = P::hz("low_bypass", "Low bypass", 20.0, 500.0, 20.0).desc("Below this frequency the original plays on, so a kick and bass keep driving under the effect. 20 Hz is off.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Balance between the original and the tape. At 0 % the sound is untouched.");
    STOP_TIME = P::choice("stop_time", "Stop time", STOPS, 3).group("Tape stop").desc("How long the brake takes, as a note length.");
    START_TIME = P::choice("start_time", "Start time", STARTS, 2).group("Tape stop").desc("How long the tape takes to reach speed when Stop is released.");
    AUTO_STOP = P::choice("auto_stop", "Auto stop", AUTO, 0).group("Tape stop").desc("Brakes by itself at the end of every 1, 2, 4 or 8 bars, reaching standstill on the last beat's end and starting clean on the next bar.");
    SNAP = P::choice("snap", "Snap speed", &["Free", "Semitones", "Ratios"], 2).group("Speed").desc("Pulls Speed to musical values. Ratios (1/4, 1/3, 1/2, 2/3, 3/4, 1, 4/3, 3/2, 2) keep both the pitch and the rhythm related to the song.");
    GLIDE = P::skew("glide", "Glide", 0.0, 2000.0, 200.0, 60.0).unit(Unit::Ms).group("Speed").desc("How long the tape takes to change speed when you move the knob. Long glides sound like a hand on the reel.");
}

/// Speed after snapping.
pub fn snapped(speed: f32, mode: usize) -> f32 {
    match mode {
        1 => 2f32.powf((speed.log2() * 12.0).round() / 12.0),
        2 => {
            const R: [f32; 9] = [0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 0.75, 1.0, 4.0 / 3.0, 1.5, 2.0];
            let far = |r: f32| (r / speed).log2().abs();
            R.into_iter().min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(1.0)
        }
        _ => speed,
    }
}
/// Lengths in quarter notes.
pub fn window_beats(choice: usize, per_bar: f64) -> f64 {
    [0.5, 1.0, 2.0, per_bar, 2.0 * per_bar, 4.0 * per_bar][choice.min(5)]
}
pub fn stop_beats(choice: usize, per_bar: f64) -> f64 {
    [0.25, 0.5, 1.0, 2.0, per_bar, 2.0 * per_bar][choice.min(5)]
}
pub fn auto_beats(choice: usize, per_bar: f64) -> Option<f64> {
    (choice > 0).then(|| per_bar * (1 << (choice - 1)) as f64)
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "slowtime",
        name: "Slowtime",
        kind: Kind::Effect,
        family: Family::Motion,
        tagline: "Half-time, reverse, tape stop and varispeed in time",
        guide: "Use Slowtime to turn a loop into its half-time version, to play bars backwards, or to brake to a tape stop. Set Speed first (50 % is half-time, an octave lower), then Window: 1 bar for grooves, 1/4 to 1/8 for stutters. At speeds up to 100 % the first part of each window is stretched over the whole of it and the rest is skipped; above 100 % or in Reverse the previous window is used. If the low end turns to mud, raise Low bypass to about 120 Hz so the original bass keeps playing. Speed at 100 % with Reverse off is transparent, which makes the plugin ready for automating Stop, or for Auto stop at the end of a phrase. Pitch follows speed: check the semitones shown against the key of the song. The host must report its tempo; windows start on bar lines counted from the start of the song.",
        params: PARAMS,
        presets: &[
            Preset { name: "Half-time bar", desc: "The classic: every bar at half speed, an octave down", values: &[("crossfade", 12.0), ("tone", 0.15)] },
            Preset { name: "Half-time, bass stays", desc: "Melodies and hats slow down while kick and bass keep driving", values: &[("low_bypass", 140.0), ("tone", 0.2), ("window", 4.0)] },
            Preset { name: "Reverse every beat", desc: "Each beat answered by itself backwards, for fills and vocals", values: &[("speed", 1.0), ("window", 1.0), ("reverse", 1.0), ("crossfade", 8.0)] },
            Preset { name: "Phrase end tape stop", desc: "Leaves the sound alone, then brakes over the last beat of every 2 bars", values: &[("speed", 1.0), ("auto_stop", 2.0), ("stop_time", 2.0)] },
            Preset { name: "Two-thirds sway", desc: "Two thirds speed, a fifth down: turns straight beats into triplets", values: &[("speed", 0.6667), ("window", 2.0), ("crossfade", 10.0)] },
            Preset { name: "Double-time lift", desc: "The previous half bar twice as fast, for builds", values: &[("speed", 2.0), ("window", 2.0), ("crossfade", 6.0), ("tone", -0.2)] },
            Preset { name: "Backwards and under", desc: "Slow reverse blended below a pad or vocal", values: &[("reverse", 1.0), ("window", 4.0), ("crossfade", 180.0), ("tone", -0.35), ("mix", 0.45)] },
            Preset { name: "Eighth stutter drop", desc: "Quarter speed in tiny windows: gritty and broken", values: &[("speed", 0.25), ("window", 0.0), ("crossfade", 3.0), ("tone", 0.4)] },
            Preset { name: "Brake every bar", desc: "Half-time that also stops dead at the end of each bar", values: &[("auto_stop", 1.0), ("stop_time", 3.0), ("tone", 0.15)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "speed_now", unit: "", desc: "Tape speed right now, 1 is normal, negative is backwards, 0 is stopped." },
            MeterSpec { slot: 1, id: "pitch_shift", unit: "st", desc: "Pitch change at the set speed after snapping, in semitones." },
            MeterSpec { slot: 2, id: "behind", unit: "ms", desc: "How far the read head is behind the present." },
        ],
        sidechain: false,
        new: || Box::new(dsp::Slowtime::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
