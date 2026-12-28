//! What the program remembers: favourites and a few choices. Two small files in Common Tone's own
//! folder, which agents may read and write as well.

use crate::computer::Computer;
use crate::library::Maker;
use crate::rack::Frames;
use crate::shelf::put;
use ct_core::paths;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub dark: bool,
    /// The User Library, if the person chose one instead of the one Live names.
    pub library: Option<PathBuf>,
    /// Whether a Rack's macros turn the plugin's first eight knobs.
    pub macros: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self { dark: ct_ui::Prefs::load().dark, library: None, macros: true }
    }
}
impl Settings {
    fn path() -> PathBuf {
        paths::home().join("loader.json")
    }
    pub fn load() -> Self {
        read(Self::path()).unwrap_or_default()
    }
    pub fn save(&self) -> Result<(), String> {
        write(Self::path(), self)
    }
    pub fn computer(&self) -> Computer {
        let mut c = Computer::this();
        c.chosen = self.library.clone();
        c
    }
    pub fn maker(&self) -> Maker {
        Maker { frames: Frames::load(&frames()), macros: self.macros }
    }
}
/// Racks from the person's own Live, whose layout is used for new ones.
pub fn frames() -> PathBuf {
    paths::home().join("Rack frames")
}
/// Files that a person drags out of the window. Live may read them again later, so they stay.
pub fn dragged() -> PathBuf {
    paths::home().join("Dragged Racks")
}

/// Keys of favourites, in the order in which they were added.
#[derive(Clone, Default)]
pub struct Favourites(pub Vec<String>);
impl Favourites {
    fn path() -> PathBuf {
        paths::home().join("favourites.json")
    }
    pub fn load() -> Self {
        Self(read(Self::path()).unwrap_or_default())
    }
    pub fn has(&self, key: &str) -> bool {
        self.0.iter().any(|k| k == key)
    }
    /// Adds or removes, starting from what the file says now: an agent may have changed it.
    pub fn set(&mut self, key: &str, on: bool) -> Result<(), String> {
        *self = Self::load();
        self.0.retain(|k| k != key);
        if on {
            self.0.push(key.into());
        }
        write(Self::path(), &self.0)
    }
}

fn read<T: for<'a> Deserialize<'a>>(p: PathBuf) -> Option<T> {
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}
fn write(p: PathBuf, v: &impl Serialize) -> Result<(), String> {
    let text = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(paths::home()).map_err(|e| crate::shelf::trouble("make", &paths::home(), e))?;
    put(&p, text.as_bytes())
}
