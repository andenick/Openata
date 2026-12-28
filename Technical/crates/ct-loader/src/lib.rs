//! Common Tone Loader: finds plugins, sounds and kits, puts them into Ableton Live as Racks, and
//! checks the installation. `docs/LOADER.md` explains it for people; `main.rs` is the program.

pub mod catalog;
pub mod computer;
pub mod doctor;
pub mod drag;
pub mod frame;
pub mod library;
pub mod pictures;
pub mod probe;
pub mod rack;
pub mod shelf;
pub mod store;
pub mod ui;
pub mod vstpreset;
mod widgets;
pub mod xml;
