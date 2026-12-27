//! Filters. Every linear filter has `magnitude_at(freq)` so that an editor can draw its true curve.

mod biquad;
mod crossover;
mod formant;
mod ladder;
mod svf;

pub use biquad::{Biquad, BiquadCoeffs};
pub use crossover::{Crossover, LinkwitzRiley4, TiltEq};
pub use formant::{FormantBank, VOWELS, Vowel};
pub use ladder::{DiodeSvf, DiodeSvfMode, Ladder, LadderMode};
pub use svf::{Comb, OnePole, Svf, SvfMode, SvfOut};

/// Keeps a frequency inside the range where the filters are well behaved.
#[inline]
pub(crate) fn clamp_freq(freq: f32, sample_rate: f64) -> f64 {
    crate::util::limit64(freq as f64, 1.0, 0.49 * sample_rate)
}

/// Pre-warped integrator gain `tan(π f / sr)`.
#[inline]
pub(crate) fn warp(freq: f32, sample_rate: f64) -> f64 {
    (std::f64::consts::PI * clamp_freq(freq, sample_rate) / sample_rate).tan()
}

/// `tan(π f / sr)` for drawing responses, valid up to just below Nyquist.
#[inline]
pub(crate) fn warp_probe(freq: f32, sample_rate: f64) -> f64 {
    (std::f64::consts::PI * (freq as f64 / sample_rate).clamp(0.0, 0.499_999)).tan()
}
