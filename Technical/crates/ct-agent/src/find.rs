//! Looking things up: which plugins exist, which are running, and what a word might have meant.

use ct_bridge::search::{self, ranked, says, words};
use ct_bridge::{Error, change, clean, client, view};
use ct_core::{Entry, PluginDef};
use ct_kits::Kit;
use serde_json::{Value, json};

const PAGE: usize = 50;
/// Presets are long to read and the good ones come first.
const PRESETS: usize = 20;

/// A plugin by its short name, its printed name or the handle of a running instance.
pub fn plugin(name: &str) -> Result<&'static ct_ui::Plugin, Error> {
    let n = name.trim().to_lowercase();
    let slug = n.rsplit_once('-').map_or(n.as_str(), |(s, _)| s);
    let named = |p: &&&ct_ui::Plugin| p.def.slug == n || p.def.name.to_lowercase() == n;
    if let Some(p) = ct_registry::all().iter().find(named).copied().or_else(|| ct_registry::find(slug)) {
        return Ok(p);
    }
    let near = change::nearest(&n, ct_registry::all().iter().map(|p| (p.def.slug, vec![p.def.slug, p.def.name])), 3);
    let hint = if near.is_empty() { String::new() } else { format!("Close matches: {}. ", near.join(", ")) };
    Err(Error::new("unknown_plugin", format!("No plugin \"{}\". {hint}Search the catalogue by purpose, for example \"kick punch\".", clean(name, 64))))
}

/// How well a plugin fits one word, by the place where it says it.
fn fit(d: &PluginDef, w: &str) -> f32 {
    if says(d.slug, w) || says(d.name, w) {
        12.0
    } else if says(d.tagline, w) || says(d.family.name(), w) || says(view::kind(d.kind), w) {
        6.0
    } else if d.library().iter().any(|p| search::preset_fit(p, w) > 0.0) {
        3.0
    } else if says(d.guide, w) {
        2.0
    } else {
        d.params.iter().any(|p| says(p.name, w) || says(p.desc, w)) as u32 as f32
    }
}

fn suited(words: &[String]) -> Vec<&'static PluginDef> {
    ranked(ct_registry::all().iter().map(|p| &p.def).collect(), words, |d, w| fit(d, w))
}

pub fn catalogue(query: &str, detailed: bool, from: usize) -> Value {
    let hits = suited(&words(query));
    let show = |d: &PluginDef| {
        let mut v = view::catalogue_entry(d);
        if detailed {
            v["guide"] = d.guide.into();
            v["presets"] = d.library().iter().map(|p| p.name.as_str()).collect();
        }
        v
    };
    let mut v = page("plugins", hits.iter().map(|d| show(d)).collect(), from, PAGE);
    if hits.is_empty() {
        v["why"] = "Nothing matches. Try other words, or no query to see everything.".into();
    }
    v
}

pub fn running(client: &str, query: &str, detailed: bool, from: usize) -> Value {
    let all = client::list(client);
    let words = words(query);
    let named = |i: &Value| {
        let text = |k: &str| i[k].as_str().unwrap_or("").to_lowercase();
        let hay = [text("instance"), text("name"), text("track"), text("host")].join(" ");
        words.is_empty() || words.iter().any(|w| hay.contains(w.as_str()))
    };
    let suited = suited(&words);
    let useful = |i: &Value| suited.iter().any(|d| i["plugin"] == d.slug);
    // "bass" means the bass track, and only without one a plugin that is good for bass.
    let by_name = all.iter().any(named);
    let open = all.len();
    let shown: Vec<Value> = all
        .into_iter()
        .filter(|i| if by_name { named(i) } else { useful(i) })
        .map(|mut i| {
            if !detailed && let Some(o) = i.as_object_mut() {
                o.retain(|k, _| matches!(k.as_str(), "instance" | "plugin" | "track" | "access" | "processing" | "playing"));
            }
            i
        })
        .collect();
    let none = shown.is_empty();
    let mut v = page("instances", shown, from, PAGE);
    if open == 0 {
        v["why"] = client::NONE_RUNNING.into();
        v["meanwhile"] = "The catalogue, descriptions and offline renders work without a DAW.".into();
    } else if none {
        v["why"] = format!("Nothing running matches. {open} instances are open to agents; leave out the query to see them.").into();
    }
    v
}

/// Factory presets of every plugin.
pub fn presets(query: &str, from: usize) -> Value {
    let words = words(query);
    let all: Vec<(&PluginDef, &Entry)> = ct_registry::all().iter().flat_map(|p| p.def.library().iter().map(|e| (&p.def, e))).collect();
    let near = |d: &PluginDef, w: &str| if says(d.slug, w) || says(d.tagline, w) || says(view::kind(d.kind), w) || says(d.family.name(), w) { 4.0 } else { 0.0 };
    let hits = ranked(all, &words, |(d, e), w| search::preset_fit(e, w).max(near(d, w)));
    let show = |(d, e): &(&PluginDef, &Entry)| json!({ "plugin": d.slug, "preset": e.name, "group": e.group, "for": e.desc, "tags": e.tags });
    let mut v = page("presets", hits.iter().map(show).collect(), from, PRESETS);
    if hits.is_empty() {
        v["why"] = "No preset matches. Try an instrument, a mood or a genre, such as \"warm pad\".".into();
    }
    v
}

pub fn kits(query: &str, from: usize) -> Value {
    let fit = |k: &&Kit, w: &str| {
        if says(&k.name, w) || k.tags.iter().any(|t| says(t, w)) {
            12.0
        } else if says(&k.group, w) || says(&k.desc, w) {
            6.0
        } else {
            k.tracks.iter().any(|t| says(&t.track, w) || says(&t.part, w) || t.slots().any(|(s, _)| says(s, w))) as u32 as f32 * 2.0
        }
    };
    let hits = ranked(ct_kits::all().iter().collect(), &words(query), fit);
    let show = |k: &&Kit| json!({ "kit": k.name, "group": k.group, "for": k.desc, "bpm": k.bpm, "tags": k.tags });
    let mut v = page("kits", hits.iter().map(show).collect(), from, PAGE);
    if hits.is_empty() {
        v["why"] = "No kit matches. Leave out the query to see them all.".into();
    }
    v
}

/// One kit, ready to be built: a track per row, plugins in signal order.
pub fn kit(name: &str) -> Result<Value, Error> {
    let all = ct_kits::all();
    let Some(k) = all.iter().find(|k| k.name.eq_ignore_ascii_case(name.trim())) else {
        let near = change::nearest(name, all.iter().map(|k| (k.name.as_str(), vec![k.name.as_str()])), 3);
        let hint = if near.is_empty() { "ct_find with scope kits lists them.".into() } else { format!("Close matches: {}.", near.join(", ")) };
        return Err(Error::new("unknown_kit", format!("No kit \"{}\". {hint}", clean(name, 64))));
    };
    let tracks: Vec<Value> = k
        .tracks
        .iter()
        .map(|t| {
            let chain: Vec<Value> = t.slots().map(|(plugin, preset)| json!({ "plugin": plugin, "preset": preset })).collect();
            let mut v = json!({ "track": t.track, "part": t.part, "chain": chain, "fader_db": t.level });
            if !t.play.is_empty() {
                v["play"] = t.play.as_str().into();
            }
            if !t.sidechain.is_empty() {
                v["sidechain_from"] = json!(t.sidechain);
            }
            v
        })
        .collect();
    let mut v = json!({ "kit": k.name, "group": k.group, "for": k.desc, "bpm": k.bpm, "tags": k.tags, "tracks": tracks,
        "how": "The user makes the tracks and loads the plugins from left to right. Then load each preset with ct_preset and leave faders, sends and sidechain routing to the user." });
    let missing = k.missing();
    if !missing.is_empty() {
        v["not_in_this_version"] = json!(missing);
    }
    Ok(v)
}

fn page(key: &str, items: Vec<Value>, from: usize, size: usize) -> Value {
    let total = items.len();
    let shown: Vec<Value> = items.into_iter().skip(from).take(size).collect();
    let end = from + shown.len();
    let mut v = json!({ key: shown, "total": total });
    if end < total {
        v["next_cursor"] = end.to_string().into();
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_name_handle_and_near_miss() {
        for n in ["keel", "Keel", " KEEL ", "keel-0a1b2c"] {
            assert_eq!(plugin(n).unwrap().def.slug, "keel", "{n}");
        }
        let e = plugin("keal").err().unwrap();
        assert!(e.message.contains("Close matches: keel"), "{}", e.message);
    }
    #[test]
    fn finds_by_purpose() {
        let top = |q: &str| -> Vec<Value> { catalogue(q, false, 0)["plugins"].as_array().unwrap().iter().take(3).map(|p| p["plugin"].clone()).collect() };
        for (q, p) in [("stereo width", "keel"), ("make the kick drum sound", "thud"), ("compression", "squeeze"), ("low-end mono", "keel")] {
            assert!(top(q).contains(&json!(p)), "{q}: {:?}", top(q));
        }
        assert_eq!(catalogue("", false, 0)["total"], ct_registry::all().len());
        assert_eq!(catalogue("zzqx", false, 0)["total"], 0);
    }
    #[test]
    fn finds_presets_and_kits() {
        let v = presets("snare", 0);
        assert!(v["presets"].as_array().unwrap().iter().all(|p| p.to_string().to_lowercase().contains("snare")), "{v}");
        let v = presets("", 0);
        assert!(v["total"].as_u64().unwrap() > 200 && v["next_cursor"] == "20");
        let v = kits("house", 0);
        let name = v["kits"][0]["kit"].as_str().unwrap();
        let k = kit(name).unwrap();
        assert!(k["tracks"][0]["chain"][0]["preset"].is_string(), "{k}");
        assert_eq!(kits("", 0)["total"], ct_kits::all().len());
        assert!(kit("Four on the flor").unwrap_err().message.contains("Four on the floor"));
    }
    #[test]
    fn pages_cover_everything_once() {
        let items: Vec<Value> = (0..120).map(|i| json!(i)).collect();
        let (mut seen, mut from) = (vec![], 0);
        loop {
            let p = page("x", items.clone(), from, PAGE);
            seen.extend(p["x"].as_array().unwrap().clone());
            let Some(c) = p["next_cursor"].as_str() else { break };
            from = c.parse().unwrap();
        }
        assert_eq!(seen, items);
    }
}
