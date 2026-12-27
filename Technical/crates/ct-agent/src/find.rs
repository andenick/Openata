//! Looking things up: which plugins exist, which are running, and what a word might have meant.

use ct_bridge::{Error, change, clean, client, view};
use ct_core::PluginDef;
use serde_json::{Value, json};

const PAGE: usize = 50;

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

/// Words people put in a request that say nothing about which plugin is meant.
const FILLER: &[&str] = &["the", "and", "for", "with", "that", "this", "make", "more", "less", "some", "sound", "sounds", "plugin", "effect", "want", "into", "from"];

fn words(query: &str) -> Vec<String> {
    let q = query.to_lowercase();
    let all: Vec<String> = q.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1).map(str::to_string).collect();
    let useful: Vec<String> = all.iter().filter(|w| w.len() > 2 && !FILLER.contains(&w.as_str())).cloned().collect();
    if useful.is_empty() { all } else { useful }
}

/// How well a plugin fits a query: each word counts once, where it matters most.
fn score(d: &PluginDef, words: &[String]) -> u32 {
    let has = |text: &str, w: &str| {
        let stem = if w.len() > 5 { &w[..w.char_indices().nth(5).map_or(w.len(), |c| c.0)] } else { w };
        text.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(stem))
    };
    words
        .iter()
        .map(|w| {
            if has(d.slug, w) || has(d.name, w) {
                12
            } else if has(d.tagline, w) || has(d.family.name(), w) || has(view::kind(d.kind), w) {
                6
            } else if d.presets.iter().any(|p| has(p.name, w) || has(p.desc, w)) {
                3
            } else if has(d.guide, w) {
                2
            } else {
                d.params.iter().any(|p| has(p.name, w) || has(p.desc, w)) as u32
            }
        })
        .sum()
}

pub fn catalogue(query: &str, detailed: bool, from: usize) -> Value {
    let words = words(query);
    let mut hits: Vec<(u32, &PluginDef)> = ct_registry::all().iter().map(|p| (score(&p.def, &words), &p.def)).collect();
    if !query.trim().is_empty() {
        hits.retain(|h| h.0 > 0);
        hits.sort_by_key(|h| std::cmp::Reverse(h.0));
    }
    let show = |d: &PluginDef| {
        let mut v = view::catalogue_entry(d);
        if detailed {
            v["guide"] = d.guide.into();
            v["presets"] = d.presets.iter().map(|p| p.name).collect();
        }
        v
    };
    let mut v = page("plugins", hits.iter().map(|h| show(h.1)).collect(), from);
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
    let useful = |i: &Value| ct_registry::find(i["plugin"].as_str().unwrap_or("")).is_some_and(|p| score(&p.def, &words) > 1);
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
    let mut v = page("instances", shown, from);
    if open == 0 {
        v["why"] = client::NONE_RUNNING.into();
        v["meanwhile"] = "The catalogue, descriptions and offline renders work without a DAW.".into();
    } else if none {
        v["why"] = format!("Nothing running matches. {open} instances are open to agents; leave out the query to see them.").into();
    }
    v
}

fn page(key: &str, items: Vec<Value>, from: usize) -> Value {
    let total = items.len();
    let shown: Vec<Value> = items.into_iter().skip(from).take(PAGE).collect();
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
        let first = |q: &str| catalogue(q, false, 0)["plugins"][0]["plugin"].clone();
        assert_eq!(first("stereo width"), "keel");
        assert_eq!(first("make the kick drum sound"), "thud");
        assert_eq!(catalogue("zzqx", false, 0)["total"], 0);
    }
    #[test]
    fn pages_cover_everything_once() {
        let items: Vec<Value> = (0..120).map(|i| json!(i)).collect();
        let (mut seen, mut from) = (vec![], 0);
        loop {
            let p = page("x", items.clone(), from);
            seen.extend(p["x"].as_array().unwrap().clone());
            let Some(c) = p["next_cursor"].as_str() else { break };
            from = c.parse().unwrap();
        }
        assert_eq!(seen, items);
    }
}
