//! Kits: named sets of presets, across several plugins, that were made to be used together.
//! `kits.json` is the source; `examples/kits.rs` plays and measures them and writes docs/KITS.md.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The groups, in the order they are shown.
pub const GROUPS: [&str; 4] = ["Start a track", "Play it live", "Finish a mix", "Make it strange"];
/// What a track plays. The first six are instruments.
pub const PARTS: [&str; 10] = ["kick", "bass", "chords", "lead", "pad", "drone", "hits", "audio", "return", "master"];
/// Kits in "Play it live" stay under this delay per track, at 48 kHz.
pub const LIVE_LATENCY: usize = 480;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    pub name: String,
    pub group: String,
    pub bpm: f32,
    pub desc: String,
    pub tags: Vec<String>,
    pub tracks: Vec<Track>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub track: String,
    pub part: String,
    /// "slug: Preset name", in signal order. An instrument comes first.
    pub chain: Vec<String>,
    /// How to use it, in one sentence. May be empty.
    pub play: String,
    /// Plugin slug to the track that feeds its sidechain.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sidechain: BTreeMap<String, String>,
    /// Starting position of the track's fader in dB.
    pub level: f32,
}

impl Track {
    pub fn slots(&self) -> impl Iterator<Item = (&str, &str)> {
        self.chain.iter().map(|c| c.split_once(": ").unwrap_or((c, "")))
    }
}

pub fn read(text: &str) -> Result<Vec<Kit>, String> {
    #[derive(Deserialize)]
    struct File {
        kits: Vec<Kit>,
    }
    serde_json::from_str::<File>(text).map(|f| f.kits).map_err(|e| e.to_string())
}

pub fn all() -> &'static [Kit] {
    static ALL: OnceLock<Vec<Kit>> = OnceLock::new();
    ALL.get_or_init(|| read(include_str!("../kits.json")).unwrap_or_default())
}

impl Kit {
    /// Plugins this kit needs that this build does not have.
    pub fn missing(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.tracks.iter().flat_map(|t| t.slots()).map(|(s, _)| s).filter(|s| ct_registry::find(s).is_none()).collect();
        v.sort();
        v.dedup();
        v
    }

    /// Everything that is wrong with the kit, apart from missing plugins.
    pub fn problems(&self) -> Vec<String> {
        let mut bad = vec![];
        let mut say = |what: String| bad.push(format!("{}: {what}", self.name));
        if !GROUPS.contains(&self.group.as_str()) {
            say(format!("unknown group {}", self.group));
        }
        if self.name.len() > 28 || !(10..=110).contains(&self.desc.len()) {
            say("name over 28 characters, or description not 10 to 110".into());
        }
        if !(40.0..=200.0).contains(&self.bpm) {
            say(format!("tempo {}", self.bpm));
        }
        for (i, t) in self.tracks.iter().enumerate() {
            if self.tracks[..i].iter().any(|o| o.track == t.track) {
                say(format!("two tracks called {}", t.track));
            }
            if !PARTS.contains(&t.part.as_str()) {
                say(format!("unknown part {}", t.part));
            }
            let plays = PARTS[..7].contains(&t.part.as_str());
            for (k, (slug, preset)) in t.slots().enumerate() {
                let Some(p) = ct_registry::find(slug) else { continue };
                if !p.def.library().iter().any(|e| e.name == preset) {
                    say(format!("{slug} has no preset {preset}"));
                }
                if (p.def.kind == ct_core::Kind::Instrument) != (plays && k == 0) {
                    say(format!("{slug} is in the wrong place on {}", t.track));
                }
            }
            for (slug, from) in &t.sidechain {
                if !t.slots().any(|(s, _)| s == slug) || !self.tracks[..i].iter().any(|o| &o.track == from) {
                    say(format!("sidechain of {slug} from {from}"));
                }
                if ct_registry::find(slug).is_some_and(|p| !p.def.sidechain) {
                    say(format!("{slug} has no sidechain"));
                }
            }
        }
        bad
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kit_is_sound() {
        let kits = read(include_str!("../kits.json")).unwrap();
        let bad: Vec<String> = kits.iter().flat_map(|k| k.problems()).collect();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        for g in GROUPS {
            assert!(kits.iter().filter(|k| k.group == g).count() >= 4, "{g}");
        }
        for (i, k) in kits.iter().enumerate() {
            assert!(!kits[..i].iter().any(|o| o.name == k.name), "{} twice", k.name);
        }
        // Not in this build is allowed while the suite grows; a plugin nobody knows is not.
        let plugins = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins");
        for s in kits.iter().flat_map(|k| k.missing()) {
            assert!(plugins.join(s).is_dir(), "no plugin {s}");
        }
    }
}
