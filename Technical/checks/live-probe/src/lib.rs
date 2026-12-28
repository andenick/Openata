//! A test plugin for the first day with a real Live. What it asks and how to use it: README.md.
//!
//! The frame around all our plugins is compiled in here file by file, unchanged, so that the
//! answers are about it. `frame` stands between the host and that frame, counts what the host
//! does, and adds what ours cannot do yet: texts and names that follow a mode, a control that is
//! not for automation, a latency change without a restart.

#[allow(dead_code)]
#[path = "../../../crates/ct-plugin/src/audio.rs"]
mod audio;
#[allow(dead_code)]
#[path = "../../../crates/ct-plugin/src/main_thread.rs"]
mod main_thread;
#[path = "../../../crates/ct-plugin/src/pace.rs"]
#[cfg_attr(not(windows), allow(dead_code))]
mod pace;
#[path = "../../../crates/ct-plugin/src/window.rs"]
mod window;

#[cfg(windows)]
mod drop;
mod entry;
mod frame;
mod page;
mod plugins;
mod record;
mod ruler;
mod sound;
#[cfg(test)]
mod tests;

use clack_plugin::clack_export_entry;
clack_export_entry!(entry::Entry);
clap_wrapper::export_vst3!();
