//! Everything that can be put into Live: plugins, their sounds, the person's own sounds, and kits.
//! Each has a short key that the command line, favourites and the window share.

use crate::rack::{Rack, Slot};
use ct_bridge::change::nearest;
use ct_bridge::search::{preset_fit, ranked, says, words};
use ct_core::{Entry, Family, PluginDef, Sound, paths, serde_json};
use ct_kits::{Kit, Track};
use ct_ui::Plugin;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Clone)]
pub enum Item {
    Plugin(&'static Plugin),
    Preset(&'static Plugin, &'static Entry),
    /// A sound that the person saved in a plugin's window.
    Own(&'static Plugin, String, PathBuf),
    Kit(&'static Kit),
    Track(&'static Kit, usize),
}
use Item::*;

/// The group under which people find what they saved themselves.
pub const YOURS: &str = "Yours";

impl Item {
    /// "thud", "thud: Club kick", "kit: Four on the floor" or "kit: Four on the floor / Kick".
    pub fn key(&self) -> String {
        match self {
            Plugin(p) => p.def.slug.into(),
            Preset(p, e) => format!("{}: {}", p.def.slug, e.name),
            Own(p, n, _) => format!("{}: {n} (yours)", p.def.slug),
            Kit(k) => format!("kit: {}", k.name),
            Track(k, i) => format!("kit: {} / {}", k.name, k.tracks[*i].track),
        }
    }
    pub fn name(&self) -> &str {
        match self {
            Plugin(p) => p.def.name,
            Preset(_, e) => &e.name,
            Own(_, n, _) => n,
            Kit(k) => &k.name,
            Track(k, i) => &k.tracks[*i].track,
        }
    }
    pub fn group(&self) -> &str {
        match self {
            Plugin(p) => p.def.family.name(),
            Preset(_, e) => &e.group,
            Own(..) => YOURS,
            Kit(k) | Track(k, _) => &k.group,
        }
    }
    pub fn desc(&self) -> &str {
        match self {
            Plugin(p) => p.def.tagline,
            Preset(_, e) => &e.desc,
            Own(..) => "Your own sound",
            Kit(k) => &k.desc,
            Track(k, i) => &k.tracks[*i].play,
        }
    }
    pub fn tags(&self) -> &[String] {
        match self {
            Preset(_, e) => &e.tags,
            Kit(k) | Track(k, _) => &k.tags,
            _ => &[],
        }
    }
    /// The plugin whose colour and picture stand for this. For a kit, its first.
    pub fn plugin(&self) -> Option<&'static Plugin> {
        match self {
            Plugin(p) | Preset(p, _) | Own(p, ..) => Some(p),
            Kit(k) => k.tracks.iter().flat_map(|t| t.slots()).find_map(|(s, _)| ct_registry::find(s)),
            Track(k, i) => k.tracks[*i].slots().find_map(|(s, _)| ct_registry::find(s)),
        }
    }
    pub fn family(&self) -> Family {
        self.plugin().map_or(Family::Utility, |p| p.def.family)
    }
    fn what(&self) -> &'static str {
        match self {
            Plugin(_) => "plugin",
            Preset(..) => "preset",
            Own(..) => "your preset",
            Kit(_) => "kit",
            Track(..) => "kit track",
        }
    }
    pub fn json(&self) -> Value {
        let mut v = json!({ "key": self.key(), "type": self.what(), "name": self.name(), "group": self.group(), "for": self.desc() });
        if !self.tags().is_empty() {
            v["tags"] = json!(self.tags());
        }
        match self {
            Plugin(p) => {
                v["kind"] = ct_bridge::view::kind(p.def.kind).into();
                v["presets"] = p.def.library().len().into();
            }
            Preset(p, _) | Own(p, ..) => v["plugin"] = p.def.slug.into(),
            Kit(k) => {
                v["bpm"] = k.bpm.into();
                v["tracks"] = k.tracks.iter().map(|t| json!({ "track": t.track, "chain": t.chain, "fader_db": t.level, "play": t.play, "sidechain_from": t.sidechain })).collect();
            }
            Track(k, i) => v["chain"] = json!(k.tracks[*i].chain),
        }
        v
    }

    /// What goes into Live for this, as Racks: one for a sound, one for each track of a kit.
    pub fn racks(&self) -> Result<Vec<Rack>, String> {
        let one = |p: &'static ct_ui::Plugin, name: &str, note: String, sound: Sound| Rack { name: name.into(), note, chain: vec![Slot { plugin: p, sound }], level: 0.0 };
        Ok(match self {
            Plugin(p) => vec![one(p, p.def.name, p.def.tagline.into(), p.def.default_sound())],
            Preset(p, e) => vec![one(p, &e.name, format!("{}: {}", p.def.name, e.desc), e.sound.clone())],
            Own(p, n, path) => vec![one(p, n, format!("{}: your own sound", p.def.name), own_sound(&p.def, path)?)],
            Kit(k) => (0..k.tracks.len()).map(|i| track_rack(k, i)).collect::<Result<_, _>>()?,
            Track(k, i) => vec![track_rack(k, *i)?],
        })
    }
}

/// The sound a plugin starts with.
trait Starts {
    fn default_sound(&self) -> Sound;
}
impl Starts for PluginDef {
    fn default_sound(&self) -> Sound {
        Sound { knobs: self.params.iter().map(|p| p.to_norm(p.default)).collect(), movement: Default::default() }
    }
}

fn own_sound(def: &PluginDef, path: &Path) -> Result<Sound, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    def.load_sound(&serde_json::from_str(&text).map_err(|e| format!("{} is damaged: {e}", path.display()))?)
}

/// What a person must do by hand, because a Rack cannot hold it.
pub fn by_hand(t: &Track) -> Option<String> {
    match (t.part.as_str(), t.sidechain.values().next()) {
        (_, Some(from)) => Some(format!("choose {from} as sidechain")),
        ("return", _) => Some("return track".into()),
        ("master", _) => Some("Main track".into()),
        _ => None,
    }
}
fn track_rack(k: &'static Kit, i: usize) -> Result<Rack, String> {
    let t = &k.tracks[i];
    let mut chain = vec![];
    for (slug, preset) in t.slots() {
        let p = ct_registry::find(slug).ok_or(format!("{}: this version has no plugin {slug}", k.name))?;
        let e = p.def.library().iter().find(|e| e.name == preset).ok_or(format!("{}: {} has no preset {preset}", k.name, p.def.name))?;
        chain.push(Slot { plugin: p, sound: e.sound.clone() });
    }
    let mut note = vec![format!("{}, {} BPM.", k.name, k.bpm)];
    note.extend((!t.play.is_empty()).then(|| t.play.clone()));
    for (slug, from) in &t.sidechain {
        let name = ct_registry::find(slug).map_or(slug.as_str(), |p| p.def.name);
        note.push(format!("Open {name} in this Rack and choose the track {from} as its sidechain."));
    }
    let hand = by_hand(t).map(|h| format!(" ({h})")).unwrap_or_default();
    Ok(Rack { name: format!("{}{hand}", t.track), note: note.join(" "), chain, level: t.level })
}

/// Plugins, factory sounds and kits. They do not change while the program runs.
pub fn factory() -> &'static [Item] {
    static ALL: OnceLock<Vec<Item>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut v: Vec<Item> = ct_registry::all().iter().map(|p| Plugin(p)).collect();
        v.extend(ct_registry::all().iter().flat_map(|p| p.def.library().iter().map(|e| Preset(p, e))));
        for k in ct_kits::all() {
            v.push(Kit(k));
            v.extend((0..k.tracks.len()).map(|i| Track(k, i)));
        }
        v
    })
}
/// What the person saved in the plugins' windows. Read again each time.
pub fn own() -> Vec<Item> {
    ct_registry::all().iter().flat_map(|p| paths::user_presets(p.def.slug).into_iter().map(|(n, f)| Own(p, n, f))).collect()
}
pub fn all() -> Vec<Item> {
    factory().iter().cloned().chain(own()).collect()
}

fn fit(i: &Item, w: &str) -> f32 {
    let near = |d: &PluginDef| says(d.slug, w) || says(d.name, w) || says(d.tagline, w) || says(ct_bridge::view::kind(d.kind), w) || says(d.family.name(), w);
    match i {
        Plugin(p) if says(p.def.name, w) => 20.0,
        Plugin(p) if near(&p.def) => 18.0,
        Plugin(p) if says(p.def.guide, w) => 2.0,
        Plugin(_) => 0.0,
        // A sound that makes a kick comes before one that works on kicks.
        Preset(p, e) => match (preset_fit(e, w), near(&p.def)) {
            (0.0, near) => near as u8 as f32 * 4.0,
            (fit, near) => {
                let makes = p.def.kind == ct_core::Kind::Instrument;
                fit + near as u8 as f32 * 1.5 + makes as u8 as f32 * 0.5 + says(&e.name, w) as u8 as f32
            }
        },
        Own(p, n, _) if says(n, w) || says(YOURS, w) => 14.0 + near(&p.def) as u8 as f32,
        Own(p, ..) => near(&p.def) as u8 as f32 * 4.0,
        Kit(k) if says(&k.name, w) || k.tags.iter().any(|t| says(t, w)) => 13.0,
        Kit(k) if says(&k.group, w) || says(&k.desc, w) || says("kit", w) => 6.0,
        Kit(k) => k.tracks.iter().any(|t| says(&t.track, w) || t.slots().any(|(s, _)| says(s, w))) as u8 as f32 * 2.0,
        // Found through their kit, not on their own: the same words would show each track.
        Track(..) => 0.0,
    }
}
/// Best first. Without words, everything as it is; kit tracks only with their kit.
pub fn search(items: Vec<Item>, query: &str) -> Vec<Item> {
    let items: Vec<Item> = items.into_iter().filter(|i| !matches!(i, Track(..))).collect();
    ranked(items, &words(query), fit)
}

/// The item with this key or, if only one fits, this name.
pub fn find(key: &str) -> Result<Item, String> {
    let k = key.trim().to_lowercase();
    let all = all();
    if let Some(i) = all.iter().find(|i| i.key().to_lowercase() == k) {
        return Ok(i.clone());
    }
    let named: Vec<&Item> = all.iter().filter(|i| !matches!(i, Track(..)) && i.name().to_lowercase() == k).collect();
    match named.as_slice() {
        [one] => return Ok((*one).clone()),
        [] => {}
        many => {
            let some: Vec<String> = many.iter().take(5).map(|i| format!("\"{}\"", i.key())).collect();
            return Err(format!("\"{}\" fits several: {}", ct_bridge::clean(key, 64), some.join(", ")));
        }
    }
    // "thud: Clubkick" is compared with Thud's sounds only.
    let (slug, name) = k.split_once(':').filter(|(s, _)| *s == "kit" || ct_registry::find(s).is_some()).unwrap_or(("", &k));
    let near = nearest(name.trim(), all.iter().filter(|i| i.key().starts_with(slug)).map(|i| (i.key(), vec![i.name()])), 3);
    let hint = if near.is_empty() {
        "Try: common-tone-loader search \"warm pad\"".into()
    } else {
        format!("Close: {}", near.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", "))
    };
    Err(format!("Nothing is called \"{}\". {hint}", ct_bridge::clean(key, 64)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_leads_back() {
        let all = factory();
        assert!(all.len() > 1000);
        let mut keys: Vec<String> = all.iter().map(|i| i.key().to_lowercase()).collect();
        keys.sort();
        let n = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), n, "two things have the same key");
        for i in all.iter().step_by(97) {
            assert_eq!(find(&i.key()).unwrap().key(), i.key());
        }
    }
    #[test]
    fn finds_across_everything() {
        let hits = search(factory().to_vec(), "kick");
        assert!(hits.iter().take(5).any(|i| i.key() == "thud"), "{:?}", hits.iter().take(5).map(Item::key).collect::<Vec<_>>());
        let sounds: Vec<String> = hits.iter().filter(|i| matches!(i, Preset(..))).take(3).map(Item::key).collect();
        assert!(sounds.iter().all(|k| k.starts_with("thud:")), "{sounds:?}");
        let hits = search(factory().to_vec(), "house");
        assert!(hits.iter().any(|i| matches!(i, Kit(_))) && hits.iter().any(|i| matches!(i, Preset(..))));
        assert!(search(factory().to_vec(), "zzqx").is_empty());
        assert!(search(factory().to_vec(), "thud").iter().take(1).all(|i| matches!(i, Plugin(_))));
    }
    #[test]
    fn a_near_miss_gets_a_hint() {
        let e = find("thud: Clubkick").err().unwrap();
        assert!(e.contains("\"thud: Club kick\""), "{e}");
        assert!(find("THUD: club KICK").is_ok());
        assert!(find("kit: Four on the floor / Kick").is_ok());
        assert!(find("").is_err());
    }
    /// All 28 kits, with their chains, levels and the notes for what a Rack cannot hold.
    #[test]
    fn every_kit_becomes_racks() {
        let frames = crate::rack::Frames::built_in();
        let mut hand = 0;
        for k in ct_kits::all().iter().filter(|k| k.missing().is_empty()) {
            let racks = Kit(k).racks().unwrap();
            assert_eq!(racks.len(), k.tracks.len());
            for (r, t) in racks.iter().zip(&k.tracks) {
                let c = crate::rack::check(&r.file(&frames, true).unwrap()).unwrap();
                assert_eq!(c.chain.iter().map(|d| d.0.slug).collect::<Vec<_>>(), t.slots().map(|s| s.0).collect::<Vec<_>>());
                assert!((c.level - t.level).abs() < 0.01, "{} {}", r.name, c.level);
                hand += !t.sidechain.is_empty() as usize;
                assert_eq!(r.name.contains("as sidechain"), !t.sidechain.is_empty());
            }
        }
        assert!(hand >= 1);
    }
}
