//! Turns what an agent asked for into parameter values, or into an error that helps it ask better.

use crate::Error;
use crate::{movement, view};
use ct_core::{ParamSpec, PluginDef, Refusal, Sound, Unit};
use serde_json::Value;

/// A validated change, in the engine's 0..=1 domain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub index: usize,
    pub norm: f32,
}

/// "threshold (dB, -60 to 0)": enough to use the parameter correctly.
pub fn signature(s: &ParamSpec) -> String {
    match s.range {
        ct_core::Range::Choice(o) => format!("{} ({})", s.id, o.join(", ")),
        ct_core::Range::Toggle => format!("{} (on or off)", s.id),
        _ => format!("{} ({} to {})", s.id, s.format(s.min()), s.format(s.max())),
    }
}

/// Edit distance that counts two swapped neighbours as one slip.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let swap = if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] { d[i - 2][j - 2] + 1 } else { usize::MAX };
                (d[i - 1][j - 1] + (a[i - 1] != b[j - 1]) as usize).min(d[i][j - 1] + 1).min(d[i - 1][j] + 1).min(swap)
            };
        }
    }
    d[a.len()][b.len()]
}

/// Up to `max` candidates that resemble `wanted`, best first. Each candidate may have several names.
pub fn nearest<'a, T>(wanted: &str, all: impl Iterator<Item = (T, Vec<&'a str>)>, max: usize) -> Vec<T> {
    let w: String = wanted.to_lowercase().chars().take(64).collect();
    let score = |name: &str| {
        let n = name.to_lowercase();
        let shares_word = || w.split(['_', ' ', '-']).any(|p| p.len() >= 3 && n.contains(p));
        if n == w {
            0
        } else if w.len() >= 2 && (n.contains(&w) || (n.len() >= 3 && w.contains(&n))) {
            1
        } else if distance(&n, &w) <= (w.chars().count() / 3).max(1) {
            1 + distance(&n, &w)
        } else if shares_word() {
            8
        } else {
            usize::MAX
        }
    };
    let mut v: Vec<(usize, T)> = all
        .map(|(t, names)| (names.into_iter().map(score).min().unwrap_or(usize::MAX), t))
        .filter(|(s, _)| *s < usize::MAX)
        .collect();
    v.sort_by_key(|(s, _)| *s);
    v.into_iter().take(max).map(|(_, t)| t).collect()
}

pub fn find_param(def: &PluginDef, id: &str) -> Result<usize, Error> {
    if let Some(i) = def.params.iter().position(|s| s.id == id) {
        return Ok(i);
    }
    let near = nearest(id, def.params.iter().map(|s| (s, vec![s.id, s.name])), 3);
    let hint = if near.is_empty() {
        format!("Parameters: {}.", def.params.iter().take(12).map(|s| s.id).collect::<Vec<_>>().join(", "))
    } else {
        format!("Close matches: {}.", near.iter().map(|s| signature(s)).collect::<Vec<_>>().join("; "))
    };
    Err(Error::new("unknown_param", format!("No parameter \"{}\" on {}. {hint}", crate::clean(id, 64), def.slug)))
}

/// A bare 0.3 is 30 % in `presets.json` and 0.3 % when typed into a knob, and nobody notices which
/// of the two happened. So percent and pan are only taken with their unit.
fn ambiguous(s: &ParamSpec, text: &str) -> Option<Error> {
    let x = text.trim().parse::<f32>().ok().filter(|x| *x != 0.0)?;
    if !matches!(s.unit, Unit::Percent | Unit::Pan) || s.steps().is_some() {
        return None;
    }
    let slack = 1e-4;
    let mut meant: Vec<String> = [x, x / s.read_scale()]
        .into_iter()
        .filter(|p| (s.min() - slack..=s.max() + slack).contains(p))
        .map(|p| view::value(s, p).to_string())
        .collect();
    meant.dedup();
    if meant.is_empty() {
        return None;
    }
    let unit = if s.unit == Unit::Pan { "a side" } else { "%" };
    Some(Error::new("ambiguous", format!("{} = {} needs {unit}: write {}.", s.id, crate::clean(text, 24), meant.join(" or "))))
}

/// A number in the unit people read, a string with a unit, or a boolean for switches.
fn value_text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        // `f64` prints without an exponent, which is what the parser expects.
        Value::Number(n) => n.as_f64().map(|x| x.to_string()),
        Value::Bool(b) => Some(if *b { "on" } else { "off" }.into()),
        _ => None,
    }
}

/// Checks the whole batch before anything happens and reports every problem at once.
/// `changes` is `[{"id": .., "value": ..}, ..]`.
pub fn resolve(def: &PluginDef, changes: &Value) -> Result<Vec<Change>, Error> {
    let list = changes
        .as_array()
        .filter(|l| !l.is_empty() && l.len() <= 64)
        .ok_or_else(|| Error::new("bad_request", "changes must be a list of 1 to 64 items like {\"id\": \"gain\", \"value\": \"-3 dB\"}."))?;
    let mut out: Vec<Change> = vec![];
    let mut bad: Vec<Error> = vec![];
    for c in list {
        let one = || {
            let id = c["id"].as_str().ok_or_else(|| Error::new("bad_request", "Every change needs an \"id\"."))?;
            let text = value_text(&c["value"])
                .ok_or_else(|| Error::new("bad_request", format!("{id} needs a \"value\": a number, text or true/false.")))?;
            let index = find_param(def, id)?;
            let spec = &def.params[index];
            if let Some(e) = ambiguous(spec, &text) {
                return Err(e);
            }
            let plain = spec.parse_strict(&text).map_err(|r| {
                let code = match r {
                    Refusal::OutOfRange(_) => "out_of_range",
                    Refusal::WrongUnit(_) => "wrong_unit",
                    Refusal::NotAValue(_) => "bad_value",
                };
                Error::new(code, crate::clean(r.text(), 600))
            })?;
            if out.iter().any(|c| c.index == index) {
                return Err(Error::new("bad_request", format!("{id} appears twice.")));
            }
            Ok(Change { index, norm: spec.to_norm(plain) })
        };
        match one() {
            Ok(c) => out.push(c),
            Err(e) => bad.push(e),
        }
    }
    match bad.len() {
        0 => Ok(out),
        _ => {
            let text = bad.iter().take(8).map(|e| e.message.as_str()).collect::<Vec<_>>().join(" ");
            Err(Error::new(&bad[0].code, format!("{text} Nothing was changed.")))
        }
    }
}

/// `base` with `changes` and `movement` on top. Either may be null, not both.
pub fn apply(def: &PluginDef, base: &Sound, changes: &Value, moving: &Value) -> Result<(Vec<Change>, Sound), Error> {
    let mut to = base.clone();
    let list = if changes.is_null() && !moving.is_null() { vec![] } else { resolve(def, changes)? };
    list.iter().for_each(|c| to.knobs[c.index] = c.norm);
    if !moving.is_null() {
        to.movement = movement::patch(def, &base.movement, moving)?;
    }
    Ok((list, to))
}

/// A preset name as an agent may use it. Unlike the plugin window, which quietly drops odd
/// characters, this refuses them, so nothing is written under a name nobody asked for.
pub fn preset_name(name: &str) -> Result<String, Error> {
    let t = name.trim();
    match ct_core::paths::safe_name(t) {
        Some(s) if s == t => Ok(s),
        _ => Err(Error::new(
            "bad_name",
            "A preset name is 1 to 64 letters, digits, spaces and - _ . ( ), not starting with a dot. It is a name, not a path.",
        )),
    }
}

/// Factory or user preset with its proper name.
pub fn load_preset(def: &PluginDef, name: &str) -> Result<(String, Sound), Error> {
    if let Some(p) = def.library().iter().find(|p| p.name.eq_ignore_ascii_case(name.trim())) {
        return Ok((p.name.clone(), p.sound.clone()));
    }
    let user = ct_core::paths::user_presets(def.slug);
    if let Some((n, path)) = user.iter().find(|(n, _)| n.eq_ignore_ascii_case(name.trim())) {
        let read = || -> Result<Sound, String> {
            if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > 1 << 20 {
                return Err("the file is too large".into());
            }
            let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
            def.load_sound(&serde_json::from_str(&text).map_err(|e| e.to_string())?)
        };
        return match read() {
            Ok(v) => Ok((n.clone(), v)),
            Err(e) => Err(Error::new("bad_preset", format!("The preset \"{}\" cannot be loaded: {}.", crate::clean(n, 64), crate::clean(&e, 200)))),
        };
    }
    let names = || def.library().iter().map(|p| p.name.as_str()).chain(user.iter().map(|(n, _)| n.as_str()));
    let near = nearest(name, names().map(|n| (n, vec![n])), 3);
    let shown: Vec<String> = if near.is_empty() { names().take(12).map(|n| crate::clean(n, 64)).collect() } else { near.iter().map(|n| crate::clean(n, 64)).collect() };
    Err(Error::new("unknown_preset", format!("No preset \"{}\" for {}. Try: {}.", crate::clean(name, 64), def.slug, shown.join(", "))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_slips_are_recognised() {
        let ids = ["gain", "width", "mono_below", "release"];
        let near = |w: &str| nearest(w, ids.iter().map(|i| (*i, vec![*i])), 3);
        for (typed, meant) in [("gian", "gain"), ("Widht", "width"), ("mono", "mono_below"), ("relese", "release"), ("release_ms", "release")] {
            assert_eq!(near(typed), [meant], "{typed}");
        }
        assert!(near("feedback").is_empty());
        assert!(near(&"x".repeat(1 << 20)).is_empty());
    }
}
