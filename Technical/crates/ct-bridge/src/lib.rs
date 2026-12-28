//! Lets an agent on this computer read, measure and change running plugins, once the user allows it.
//!
//! * [`Instance`] and [`shutdown`] are for the plugin wrapper. One background thread per loaded
//!   binary serves every instance in it, and exists only while at least one of them has access on.
//! * [`client`] is the other end, used by the `common-tone` program.
//! * [`offline`], [`view`], [`change`], [`movement`] and [`search`] work without a running plugin and
//!   are shared by both ends.
//!
//! The transport is a Unix socket or a Windows named pipe that only the current user can open, plus
//! a random token in a file that only the current user can read. There is no network port.

pub mod change;
pub mod client;
mod error;
mod instance;
mod journal;
pub mod movement;
pub mod offline;
pub mod place;
mod record;
pub mod search;
mod server;
pub mod settings;
pub mod view;
mod wire;

pub use error::Error;
pub use instance::{CAMERA_RESTS, Instance, read_preset};
pub use server::shutdown;

/// Oldest and newest bridge protocol this build speaks.
pub const PROTOCOL: [u64; 2] = [1, 1];
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Text that came from a project, a preset or another program: shown as data, so control and
/// direction characters go and the length is bounded.
pub fn clean(text: &str, max: usize) -> String {
    let hidden = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    text.chars().filter(|c| !hidden(*c)).take(max).collect::<String>().trim().to_string()
}
