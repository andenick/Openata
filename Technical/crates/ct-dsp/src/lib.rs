//! `ct-dsp`: the shared DSP library of the Common Tone plugin suite.
//!
//! Read `API.md` next to this crate for a compact cheat-sheet.
//!
//! # Conventions
//!
//! * Audio crosses the API as `f32`; recursive state is `f64` wherever precision matters.
//! * Every stateful type has `new()`, `prepare(sample_rate, ..)`, `reset()` and `tick(..)`.
//!   `new()` and `prepare()` may allocate. `reset()`, setters and `tick()` never allocate, lock or
//!   panic, so they are safe on the audio thread.
//! * `prepare()` must be called before `tick()`. A type that has not been prepared behaves as if it
//!   ran at 48 kHz with minimal buffers; it will not panic.
//! * Frequencies are in Hz, times in the unit named by the parameter (`_ms`, `_s`), levels in dB
//!   where the name ends in `_db` and linear otherwise. Full scale is ±1.0.
//! * `latency()` is in samples at the outer sample rate.
//! * Implementations are written from papers and textbooks, which are cited where they are used.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
// DSP code indexes parallel arrays by position and passes many scalar parameters by nature.
#![allow(
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::new_without_default
)]

pub mod delay;
pub mod dynamics;
pub mod filter;
pub mod grain;
pub mod guard;
pub mod measure;
pub mod meter;
pub mod osc;
pub mod physical;
pub mod pitch;
pub mod reverb;
pub mod shape;
pub mod spectral;
pub mod synth;
pub mod util;

/// Complex sample type used by the spectral modules (re-exported from `realfft`).
pub use realfft::num_complex::Complex;

/// Compiles and runs the examples of the cheat-sheet.
#[cfg(doctest)]
#[doc = include_str!("../API.md")]
struct ApiExamples;
