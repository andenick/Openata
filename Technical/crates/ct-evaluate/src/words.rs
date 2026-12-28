//! The dictionary of knob names in `words.txt`: one meaning, one unit and one direction per word.

use ct_core::{ParamSpec, PluginDef, Range, Unit};

#[derive(Clone, Debug)]
pub struct Word {
    pub name: &'static str,
    /// One of the words [`kind`] returns.
    pub kind: &'static str,
    /// What turning it up does, if every plugin must agree: one of [`Way`], or empty.
    pub up: &'static str,
    pub meaning: &'static str,
}
/// The same knob name with another unit, on purpose.
#[derive(Clone, Debug)]
pub struct Exception {
    pub slug: &'static str,
    pub name: &'static str,
    pub reason: &'static str,
}

static TEXT: &str = include_str!("../words.txt");

pub fn words() -> Vec<Word> {
    lines("word").filter_map(|c| Some(Word { name: c.first()?, kind: c.get(1)?, up: c.get(2)?, meaning: c.get(3)? })).collect()
}
pub fn exceptions() -> Vec<Exception> {
    lines("except").filter_map(|c| Some(Exception { slug: c.first()?, name: c.get(1)?, reason: c.get(2)? })).collect()
}
fn lines(what: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    TEXT.lines().filter(|l| !l.starts_with('#')).filter_map(move |l| Some(l.strip_prefix(what)?.trim_start_matches(':').split('|').map(str::trim).collect()))
}

/// What sort of quantity a knob sets.
pub fn kind(p: &ParamSpec) -> &'static str {
    if let Range::Choice(o) = p.range {
        // A list of note lengths is a time.
        return if o == ct_core::sync::NAMES { "time" } else { "choice" };
    }
    match (p.range, p.unit) {
        (Range::Toggle, _) => "switch",
        (_, Unit::Db) => "level",
        (_, Unit::Hz) => "frequency",
        (_, Unit::Ms | Unit::Sec) => "time",
        (_, Unit::Percent | Unit::Pan) => "share",
        (_, Unit::Semi | Unit::Cents) => "pitch",
        (_, Unit::Degrees) => "angle",
        (_, Unit::Ratio) => "ratio",
        (_, Unit::Bpm) => "tempo",
        // Factors around 1 are read as a share.
        (Range::Int { .. }, Unit::None) => "number",
        (_, Unit::None) => "factor",
    }
}

/// Names in `d` that mean another quantity than in the dictionary.
pub fn clashes(d: &PluginDef) -> Vec<String> {
    let (all, ok) = (words(), exceptions());
    d.params
        .iter()
        .filter_map(|p| {
            let w = all.iter().find(|w| w.name.eq_ignore_ascii_case(p.name))?;
            let k = kind(p);
            let allowed = w.kind.split('/').any(|x| x.trim() == k) || ok.iter().any(|e| e.slug == d.slug && e.name.eq_ignore_ascii_case(p.name));
            (!allowed).then(|| format!("{} is a {k} here, a {} elsewhere", p.name, w.kind))
        })
        .collect()
}
/// What turning a knob up must do, by its name.
pub fn way(p: &ParamSpec) -> Option<&'static str> {
    words().iter().find(|w| w.name.eq_ignore_ascii_case(p.name) && !w.up.is_empty()).map(|w| w.up)
}
