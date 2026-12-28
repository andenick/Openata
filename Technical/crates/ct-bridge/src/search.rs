//! Matching a request in plain words against names, purposes and tags.

use ct_core::Entry;

/// Words people put in a request that say nothing about what is meant.
const FILLER: &[&str] = &["the", "and", "for", "with", "that", "this", "make", "more", "less", "some", "sound", "sounds", "plugin", "effect", "preset", "kit", "want", "into", "from"];

pub fn words(query: &str) -> Vec<String> {
    let q = query.to_lowercase();
    let all: Vec<String> = q.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 1).map(str::to_string).collect();
    let useful: Vec<String> = all.iter().filter(|w| w.len() > 2 && !FILLER.contains(&w.as_str())).cloned().collect();
    if useful.is_empty() { all } else { useful }
}

/// Whether a word of `text` begins like `word`: "compression" should find "compressor".
pub fn says(text: &str, word: &str) -> bool {
    let stem: String = if word.chars().count() > 5 { word.chars().take(5).collect() } else { word.into() };
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(&stem))
}

/// The items that fit, best first. A word that few items mention counts for more, and hits far
/// behind the best are left out. No words: everything, as it was.
pub fn ranked<T>(items: Vec<T>, words: &[String], fit: impl Fn(&T, &str) -> f32) -> Vec<T> {
    let mut all: Vec<(f32, T)> = items.into_iter().map(|t| (0.0, t)).collect();
    for w in words {
        let fits: Vec<f32> = all.iter().map(|(_, t)| fit(t, w)).collect();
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

/// How well a factory preset fits one word, by the place where it says it.
pub fn preset_fit(e: &Entry, word: &str) -> f32 {
    if says(&e.name, word) || e.tags.iter().any(|t| says(t, word)) {
        12.0
    } else if says(&e.group, word) || says(&e.desc, word) {
        6.0
    } else {
        0.0
    }
}
