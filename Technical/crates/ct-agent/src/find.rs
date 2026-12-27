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

/// How well a plugin fits one word, by the place where it says it.
fn fit(d: &PluginDef, w: &str) -> f32 {
    // "compression" should find "compressor".
    let stem: String = if w.chars().count() > 5 { w.chars().take(5).collect() } else { w.into() };
    let has = |text: &str| text.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(&stem));
    if has(d.slug) || has(d.name) {
        12.0
    } else if has(d.tagline) || has(d.family.name()) || has(view::kind(d.kind)) {
        6.0
    } else if d.presets.iter().any(|p| has(p.name) || has(p.desc)) {
        3.0
    } else if has(d.guide) {
        2.0
    } else {
        d.params.iter().any(|p| has(p.name) || has(p.desc)) as u32 as f32
    }
}

/// The plugins that fit, best first. A word that few plugins mention counts for more, and hits far
/// behind the best are left out. No words: everything.
fn ranked(words: &[String]) -> Vec<&'static PluginDef> {
    let mut all: Vec<(f32, &PluginDef)> = ct_registry::all().iter().map(|p| (0.0, &p.def)).collect();
    for w in words {
        let fits: Vec<f32> = all.iter().map(|(_, d)| fit(d, w)).collect();
        let mentions = fits.iter().filter(|f| **f > 0.0).count().max(1);
        let rarity = (1.0 + all.len() as f32 / mentions as f32).ln();
        all.iter_mut().zip(fits).for_each(|(a, f)| a.0 += f * rarity);
    }
    if !words.is_empty() {
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        let best = all.first().map_or(0.0, |a| a.0);
        all.retain(|a| a.0 > 0.0 && a.0 >= 0.2 * best);
    }
    all.into_iter().map(|a| a.1).collect()
}

pub fn catalogue(query: &str, detailed: bool, from: usize) -> Value {
    let hits = ranked(&words(query));
    let show = |d: &PluginDef| {
        let mut v = view::catalogue_entry(d);
        if detailed {
            v["guide"] = d.guide.into();
            v["presets"] = d.presets.iter().map(|p| p.name).collect();
        }
        v
    };
    let mut v = page("plugins", hits.iter().map(|d| show(d)).collect(), from);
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
    let suited = ranked(&words);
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
        let top = |q: &str| -> Vec<Value> { catalogue(q, false, 0)["plugins"].as_array().unwrap().iter().take(3).map(|p| p["plugin"].clone()).collect() };
        for (q, p) in [("stereo width", "keel"), ("make the kick drum sound", "thud"), ("compression", "squeeze"), ("low-end mono", "keel")] {
            assert!(top(q).contains(&json!(p)), "{q}: {:?}", top(q));
        }
        assert_eq!(catalogue("", false, 0)["total"], ct_registry::all().len());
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
