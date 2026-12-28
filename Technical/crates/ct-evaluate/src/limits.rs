//! Every test, its target and where the target comes from. Limits live here and nowhere else, and
//! change only with a written reason (`Technical/docs/EVALUATION.md`).

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Limit {
    AtMost(f32),
    AtLeast(f32),
    Between(f32, f32),
    /// Worth knowing, with no right or wrong.
    None,
}
impl Limit {
    pub fn holds(self, v: f32) -> bool {
        match self {
            Self::AtMost(m) => v <= m,
            Self::AtLeast(m) => v >= m,
            Self::Between(a, b) => (a..=b).contains(&v),
            Self::None => true,
        }
    }
    pub fn text(self, unit: &str) -> String {
        match self {
            Self::AtMost(m) => format!("at most {} {unit}", short(m)),
            Self::AtLeast(m) => format!("at least {} {unit}", short(m)),
            Self::Between(a, b) => format!("{} to {} {unit}", short(a), short(b)),
            Self::None => "none".into(),
        }
        .trim()
        .to_string()
    }
}
/// A number as short as it can be without hiding what matters.
pub fn short(v: f32) -> String {
    let a = v.abs();
    let s = if a >= 100.0 {
        format!("{v:.0}")
    } else if a >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    };
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" { "0".into() } else { s }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Theme {
    Quality,
    Consistency,
    Usefulness,
    Simulation,
    Modulation,
}
impl Theme {
    pub const ALL: [Theme; 5] = [Self::Quality, Self::Consistency, Self::Usefulness, Self::Simulation, Self::Modulation];
    pub fn name(self) -> &'static str {
        ["Quality", "Consistency", "Usefulness", "Simulation", "Modulation"][self as usize]
    }
}

pub struct Test {
    pub id: &'static str,
    pub theme: Theme,
    pub what: &'static str,
    pub unit: &'static str,
    pub limit: Limit,
    /// Where the target comes from. "Proposal" means our own choice.
    pub source: &'static str,
}

const fn t(id: &'static str, theme: Theme, what: &'static str, unit: &'static str, limit: Limit, source: &'static str) -> Test {
    Test { id, theme, what, unit, limit, source }
}

use Limit::{AtLeast, AtMost, Between};
use Theme::*;

pub static TESTS: &[Test] = &[
    t("Q1", Quality, "False tones from digital fold-back, default sound, worst note", "dB", AtMost(-60.0), "Report 22, Q1: proposal"),
    t("Q1x", Quality, "The same with every drive knob at full", "dB", AtMost(-48.0), "Report 22, Q1: proposal"),
    t("Q2", Quality, "Noise with nothing playing", "dBFS A", AtMost(-100.0), "Report 22, Q2: proposal; 16-bit audio lies near -98"),
    t("Q2r", Quality, "What is left after the last note or the tail", "dBFS A", AtMost(-90.0), "Report 22, Q2: proposal"),
    t("Q3", Quality, "Loudest click when a knob jumps", "dB", AtMost(-60.0), "Report 22, 3.1: measured there, about the edge of hearing"),
    t("Q3c", Quality, "Loudest click when a switch or choice changes", "dB", AtMost(-45.0), "Report 22, Q3: proposal"),
    t("Q4", Quality, "Click when a note is released", "dB", AtMost(-60.0), "Report 22, 3.1"),
    t("Q4s", Quality, "Click when a note is struck again or its voice is taken over", "dB", AtMost(-60.0), "Report 22, 3.1"),
    t("Q4a", Quality, "Rise time of the default sound", "ms", Limit::None, "No published limit found"),
    t("Q5", Quality, "One note of the default sound, peak", "dBFS", Between(-18.0, -9.0), "Plugin guide"),
    t("Q5p", Quality, "Loudest preset, true peak", "dBTP", AtMost(4.0), "Plugin guide; report 22, Q5"),
    t("Q5h", Quality, "Four pads struck, pressed and slid to the end, loudest preset", "dBFS", AtMost(6.0), "Shared test battery"),
    t("Q6", Quality, "Constant offset of the worst preset", "dBFS", AtMost(-60.0), "Report 22, Q6: proposal"),
    t("Q7", Quality, "Reported delay against the real one, worst case", "samples", AtMost(0.0), "Hosts shift by whole samples (CLAP headers, read in report 22)"),
    t("Q7m", Quality, "Dry and wet apart at Mix 50 %", "samples", AtMost(0.5), "Report 22, Q7: a shift is heard as a comb"),
    t("Q8l", Quality, "Loudness at 44.1, 96 and 192 kHz against 48", "LU", AtMost(0.3), "One audible step, report 22, 2.1"),
    t("Q8b", Quality, "Brightness at the other sample rates", "octaves", AtMost(0.06), "One audible step, report 22, 2.1"),
    t("Q8p", Quality, "Pitch at the other sample rates", "cents", AtMost(1.0), "Report 22, 2.1"),
    t("Q8d", Quality, "Decay at the other sample rates", "%", AtMost(5.0), "Report 22, Q8"),
    t("Q9", Quality, "Blocks of 32, 64, 512 against 256: difference", "dBFS", AtMost(-120.0), "Report 22, Q9: proposal"),
    t("Q9o", Quality, "Blocks of 1, 100, 441: audible steps apart", "steps", AtMost(1.0), "Report 22, Q9: proposal"),
    t("Q10", Quality, "Broken numbers in everything rendered here", "times", AtMost(0.0), "Shared test battery"),
    t("Q10w", Quality, "Slowest block of 64 samples, share of its time", "%", AtMost(100.0), "Shared test battery"),
    t("Q10l", Quality, "Mean load of one core", "%", AtMost(15.0), "Plugin guide"),
    t("C1", Consistency, "Knob names used with another unit than in the dictionary", "names", AtMost(0.0), "Report 22, C1: proposal"),
    t("C2", Consistency, "Presets within 3 LU of the plugin's median", "%", AtLeast(90.0), "Report 22, C2: proposal"),
    t("C2m", Consistency, "Instrument: median loudness of its presets", "LUFS", Between(-21.0, -17.0), "Report 22, C2 and C5: proposal"),
    t("C3", Consistency, "Loudness between the entries of one choice", "LU", AtMost(2.0), "Report 22, C3: proposal"),
    t("C4d", Consistency, "Knobs that do nothing audible (under 3 steps)", "knobs", AtMost(0.0), "Report 22, 4.3: proposal"),
    t("C4p", Consistency, "Knobs with more than 40 % of dead travel", "knobs", AtMost(0.0), "Report 22, 4.3: proposal"),
    t("C4l", Consistency, "Knobs that do over 35 % of their work in one twentieth of the way", "knobs", AtMost(0.0), "Report 22, 4.3: proposal"),
    t("C4b", Consistency, "Knobs whose level or brightness turns back", "knobs", AtMost(0.0), "Report 22, 4.3: proposal"),
    t("C5", Consistency, "Instrument: loudness of the default sound", "LUFS", Between(-22.0, -16.0), "Report 22, C5: proposal"),
    t("C5e", Consistency, "Effect: louder than bypass as it opens", "LU", AtMost(1.0), "Report 22, C5: proposal"),
    t("C5s", Consistency, "Effect: audible as it opens", "steps", AtLeast(3.0), "Report 22, C5: proposal; correction tools may start neutral"),
    t("C5t", Consistency, "Time until the default sound is heard", "ms", AtMost(100.0), "Report 22, C5: proposal"),
    t("C5m", Consistency, "First eight knobs that do nothing audible", "knobs", AtMost(0.0), "Report 22, C5: proposal"),
    t("C6", Consistency, "Knobs that move the sound the other way than their name says", "knobs", AtMost(0.0), "Report 22, C6: proposal"),
    t("U1", Usefulness, "Presets that sound like another one of this plugin", "%", AtMost(0.0), "Report 22, U1: 3 steps beyond its own spread"),
    t("U2s", Usefulness, "Random settings that are silent", "%", AtMost(2.0), "Report 22, U2: proposal"),
    t("U2l", Usefulness, "Random settings above +6 dBFS", "%", AtMost(0.0), "Report 22, U2: proposal"),
    t("U2c", Usefulness, "Random settings that sound like another", "%", AtMost(10.0), "Report 22, U2: proposal"),
    t("U3k", Usefulness, "Octaves with even level and right pitch", "octaves", AtLeast(4.0), "Report 22, U3: proposal"),
    t("U3v", Usefulness, "Soft against hard touch, 1 = 6 dB or 0.15 octave", "times", AtLeast(1.0), "Report 22, U3: proposal"),
    t("U4p", Usefulness, "What pressing changes", "steps", AtLeast(4.0), "Report 22, U4: proposal"),
    t("U4s", Usefulness, "What sliding changes", "steps", AtLeast(4.0), "Report 22, U4: proposal"),
    t("U4b", Usefulness, "Pressing turns back on its way", "steps", AtMost(3.0), "Report 22, U4: proposal"),
    t("U5", Usefulness, "Presets that a plain backing hides", "%", AtMost(10.0), "Report 22, U5: under a quarter of its own cells; no source found"),
    t("U5m", Usefulness, "Presets that lose over 3 dB in mono", "%", AtMost(0.0), "Report 22, U5: proposal"),
    t("U5c", Usefulness, "Presets whose bass is unlike left and right", "%", AtMost(0.0), "Report 22, U5: correlation above 0.9 below 120 Hz"),
    t("U6", Usefulness, "Held pads that stand still for eight bars", "sounds", AtMost(0.0), "Report 22, U6: proposal, under 2 steps"),
    t("U6r", Usefulness, "Difference between eight equal notes", "steps", Limit::None, "Report 22, U6"),
    t("S", Simulation, "Against the reference named in the note", "", Limit::None, "See the note"),
    t("M3", Modulation, "Loudest click when built-in steps jump a knob, glide 0", "dB", AtMost(-45.0), "Report 22, M3: proposal"),
    t("M4", Modulation, "Note start against its place in the block", "samples", AtMost(0.0), "Our own design rule"),
    t("M6", Modulation, "Pitch bend, 7 and 19 half tones each way", "cents", AtMost(2.0), "Report 22, M6"),
    t("M6n", Modulation, "Pressing one of two notes: change of the other", "dB", AtMost(-80.0), "Report 22, M6: proposal"),
    // The shared engine, measured once for all plugins on a test plugin.
    t("M1r", Modulation, "LFO speed", "% off", AtMost(0.01), "Report 22, M1"),
    t("M1s", Modulation, "LFO shape against its formula, away from edges", "% of depth", AtMost(1.0), "Report 22, M1"),
    t("M1d", Modulation, "Movement arrives late by", "ms", AtMost(1.0), "Report 22, M2: 1 ms"),
    t("M2", Modulation, "Worst bar line after ten minutes in time", "ms", AtMost(1.0), "Report 22, M2: 6 ms is audible"),
    t("M3w", Modulation, "Notes on a grid line that get another step's value", "%", AtMost(0.0), "Report 22, M3"),
    t("M3g", Modulation, "Glide between steps against what is shown", "% of a step", AtMost(5.0), "Report 22, M3"),
    t("M5t", Modulation, "A knob jump is 90 % there after", "ms", Between(26.0, 30.0), "Report 22, M5: 12 ms time constant"),
    t("M6p", Modulation, "Half of a pressure jump after", "ms", Between(4.0, 8.0), "Report 22, M6: 8 ms time constant"),
    t("M8", Modulation, "Depth that arrives against depth as set", "% of travel", AtMost(2.0), "Report 22, M8: a change of 10 % is heard"),
];

pub fn test(id: &str) -> &'static Test {
    TESTS.iter().find(|t| t.id == id).unwrap_or_else(|| panic!("no test '{id}' in limits.rs"))
}

// Audible steps: the smallest change a listener notices, from report 22, section 2.1.
/// About 1 dB outside the best case.
pub const STEP_LEVEL_LU: f32 = 1.0;
/// 4.5 % of the centre of the spectrum.
pub const STEP_BRIGHT_OCT: f32 = 0.064;
/// Between 3 cents at 3 kHz and 17 at 250 Hz for plain tones; 1 for rich ones.
pub const STEP_PITCH_CENTS: f32 = 5.0;
/// Decays 25 % apart go unnoticed.
pub const STEP_DECAY_OCT: f32 = 0.322;
/// Proposal: no limit for attack was found. A quarter, and never finer than 5 ms.
pub const STEP_ATTACK_SHARE: f32 = 0.25;
pub const STEP_ATTACK_MS: f32 = 5.0;
/// Proposal: half a dB, or a fifth of the smaller of two wobbles, rms.
pub const STEP_SWAY_DB: f32 = 0.5;
pub const STEP_SWAY_SHARE: f32 = 0.2;
/// Proposal: the same between left and right, 1 dB rms.
pub const STEP_PAN_DB: f32 = 1.0;
/// Proposal: about 4 cents each way.
pub const STEP_VIBRATO_CENTS: f32 = 3.0;
/// Proposal. In a mix of ten overtones trained listeners find 1 to 2 dB on one of them [memory].
pub const STEP_BAND_DB: f32 = 3.0;
/// Proposal. The same for a twenty-fifth of a second instead of a fifth.
pub const STEP_BAND_SHORT_DB: f32 = 6.0;
/// Proposal. Share of the sides in the whole.
pub const STEP_WIDTH: f32 = 0.05;
/// Mean difference of the mel picture. Between "hardly" (0.7) and "yes" (1.06) in the trial of
/// report 22, section 2.2; repeated with this code in `tests/measures.rs`.
pub const STEP_TIMBRE_DB: f32 = 1.0;
