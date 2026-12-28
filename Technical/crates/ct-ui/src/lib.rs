//! Common Tone's visual identity and everything a plugin needs to have a window.

pub mod clock;
pub mod controls;
pub mod editor;
pub mod hero;
mod movement;
pub mod raster;
pub mod theme;

pub use editor::{Editor, Prefs, RackPrefs, WIDTH, preferred_size, preferred_size_with_prefs};
pub use egui::{self, Align2, Color32, Pos2, Rect, Vec2, pos2, vec2};
pub use hero::{Hero, HeroFn, Source, default_hero};
pub use raster::Headless;
pub use theme::Theme;

/// A complete plugin: sound (`def`) and picture (`hero`).
pub struct Plugin {
    pub def: ct_core::PluginDef,
    pub hero: HeroFn,
    /// Parameter index ranges that the hero edits itself, such as step lanes. They stay
    /// automatable and visible to agents but get no knob.
    pub hero_params: &'static [std::ops::Range<usize>],
}
