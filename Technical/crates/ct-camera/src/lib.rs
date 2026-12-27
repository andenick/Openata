//! Turns a webcam into modulation. Pictures stay in this process; only numbers leave it.
//!
//! `capture` gets pictures, `palm` + `hand` + `track` find hands (`nets` runs the two networks),
//! `scene` measures movement and light without any network, `channels` turns landmarks into the
//! numbers of [`ct_core::camera::CHANNELS`], `shape` steadies and scales them, `output` sends them.
//! `engine` ties it together on background threads and `ui` shows it.

pub mod capture;
pub mod channels;
pub mod engine;
pub mod frame;
pub mod geometry;
pub mod hand;
pub mod nets;
pub mod output;
pub mod palm;
pub mod scene;
pub mod settings;
pub mod shape;
pub mod synth;
pub mod track;
pub mod ui;

pub const COUNT: usize = ct_core::camera::CHANNELS.len();
/// Channels 0 to 5 belong to the right hand, 6 to 11 to the left, 12 needs both.
pub const PER_HAND: usize = 6;
pub const SPREAD: usize = 12;
/// First of the channels that need no hand: movement, light, warmth.
pub const SCENE: usize = 13;

/// Where a channel rests when nothing is seen: a hand that is not there is not tilted either way.
pub fn rest(channel: usize) -> f32 {
    if channel == channels::TILT || channel == PER_HAND + channels::TILT { 0.5 } else { 0.0 }
}
