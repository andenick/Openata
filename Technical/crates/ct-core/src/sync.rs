//! Tempo-synced note divisions shared by every plugin with a synced time.

pub const NAMES: &[&str] = &[
    "1/64", "1/32T", "1/32", "1/16T", "1/32D", "1/16", "1/8T", "1/16D", "1/8", "1/4T", "1/8D", "1/4", "1/2T", "1/4D",
    "1/2", "1/1T", "1/2D", "1 bar", "2 bars", "4 bars", "8 bars",
];

/// Length in quarter-note beats (4/4 bars), index-aligned with [`NAMES`].
pub const BEATS: &[f64] = &[
    0.0625,
    1.0 / 12.0,
    0.125,
    1.0 / 6.0,
    0.1875,
    0.25,
    1.0 / 3.0,
    0.375,
    0.5,
    2.0 / 3.0,
    0.75,
    1.0,
    4.0 / 3.0,
    1.5,
    2.0,
    8.0 / 3.0,
    3.0,
    4.0,
    8.0,
    16.0,
    32.0,
];

pub const D_1_16: usize = 5;
pub const D_1_8: usize = 8;
pub const D_1_8D: usize = 10;
pub const D_1_4: usize = 11;
pub const D_1_2: usize = 14;
pub const D_1_BAR: usize = 17;

pub fn beats(choice: usize) -> f64 {
    BEATS[choice.min(BEATS.len() - 1)]
}
/// Only entries explicitly labelled in bars stretch with the project meter.
pub fn in_meter(choice: usize, beats_per_bar: f64) -> f64 {
    let length = beats(choice);
    if choice >= D_1_BAR { length * 0.25 * beats_per_bar } else { length }
}
pub fn seconds(choice: usize, bpm: f64) -> f64 {
    beats(choice) * 60.0 / bpm.max(1.0)
}
