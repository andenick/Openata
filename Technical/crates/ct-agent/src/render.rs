//! Plugins without a DAW: sound or notes in, a file and its measurements out.

use crate::{find, wav};
use ct_bridge::offline::{self, Audio};
use ct_bridge::{CAMERA_RESTS, Error, change, clean, movement, view};
use ct_core::{Kind, PluginDef, Sound, Timed};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub const MAX_SECONDS: f32 = 60.0;

pub struct Job {
    pub def: &'static PluginDef,
    pub sound: Sound,
    pub input: Audio,
    pub notes: Vec<Timed>,
    pub bpm: f32,
    /// Where the input came from, in words.
    pub from: String,
    /// The length was chosen, not given by a file, so the end needs a fade.
    pub cut: bool,
}

/// A preset, or the defaults, with changes on top.
pub fn sound(def: &PluginDef, preset: Option<&str>, changes: &Value, moving: &Value) -> Result<Sound, Error> {
    let base = match preset {
        Some(p) => change::load_preset(def, p)?.1,
        None => offline::defaults(def),
    };
    let none = changes.as_array().is_none_or(|c| c.is_empty());
    if none && moving.is_null() {
        return Ok(base);
    }
    Ok(change::apply(def, &base, if none { &Value::Null } else { changes }, moving)?.1)
}

pub struct Ask<'a> {
    pub plugin: &'a str,
    pub preset: Option<&'a str>,
    pub changes: &'a Value,
    pub movement: &'a Value,
    /// Recorded sound; otherwise `source` names a built-in one.
    pub audio: Option<(String, Audio)>,
    pub source: Option<&'a str>,
    pub notes: Option<&'a str>,
    pub bpm: f32,
    pub seconds: Option<f32>,
    pub sample_rate: f32,
}

pub fn prepare(a: Ask) -> Result<Job, Error> {
    let def = &find::plugin(a.plugin)?.def;
    let sound = sound(def, a.preset, a.changes, a.movement)?;
    if !(20.0..=999.0).contains(&a.bpm) {
        return Err(Error::new("out_of_range", "bpm must be 20 to 999."));
    }
    let cut = a.audio.is_none();
    let sr = a.audio.as_ref().map_or(a.sample_rate, |(_, x)| x.sr);
    let plays = def.kind != Kind::Effect;
    if plays && (a.audio.is_some() || a.source.is_some_and(|s| s != "notes")) {
        return Err(Error::new("wrong_input", format!("{} plays notes, not sound. Give it notes such as \"C3@0:1 E3@1:1\".", def.slug)));
    }
    let mut from = vec![];
    let notes = match a.notes {
        Some(t) => {
            from.push("the given notes".to_string());
            offline::parse_notes(t, a.bpm, sr)?
        }
        None if plays => {
            from.push("a built-in test phrase".into());
            offline::parse_notes(offline::default_notes(def), a.bpm, sr)?
        }
        None => vec![],
    };
    let last = notes.last().map_or(0.0, |t| t.at as f32 / sr);
    let input = match a.audio {
        Some((name, mut x)) => {
            from.insert(0, name);
            if let Some(s) = a.seconds {
                x.truncate((s * sr) as usize);
            }
            x
        }
        // Room for the last note to fade.
        None if plays => Audio::silence(a.seconds.unwrap_or((last + 1.0).min(MAX_SECONDS)), sr),
        None => {
            let name = a.source.unwrap_or_else(|| offline::default_source(def));
            from.insert(0, format!("the built-in test sound {name}"));
            offline::source(name, a.seconds.unwrap_or(6.0), sr, a.bpm).ok_or_else(|| {
                let all: Vec<&str> = offline::SOURCES.iter().map(|s| s.0).collect();
                Error::new("unknown_source", format!("No source \"{}\". Built in: {}. Or name a WAV file in the render folder.", clean(name, 64), all.join(", ")))
            })?
        }
    };
    Ok(Job { def, sound, input, notes, bpm: a.bpm, from: from.join(" and "), cut })
}

impl Job {
    /// The rendered sound, or `None` for a plugin that sends notes, and everything measured.
    pub fn run(&self, detailed: bool) -> (Option<Audio>, Value) {
        let mut done = offline::render(self.def, &self.sound, &self.input, &self.notes, self.bpm, &|| true).expect("nothing asks to stop");
        done.audio.fade(false, self.cut);
        let mut v = json!({ "plugin": self.def.slug, "heard_on": self.from, "seconds": view::tidy(done.audio.len() as f32 / done.audio.sr) });
        v.as_object_mut().expect("just made").extend(view::sound(self.def, &self.sound).as_object().cloned().unwrap_or_default());
        if let Some(m) = view::rendered_meters(self.def, &done.meters) {
            v["meters"] = m;
        }
        if self.def.kind == Kind::Midi {
            v["notes"] = view::notes(&done.notes, done.audio.sr, self.bpm);
            return (None, v);
        }
        let out = done.audio.report();
        v["output"] = view::report(&out, detailed);
        if self.def.kind == Kind::Effect {
            let i = self.input.report();
            v["input"] = view::report(&i, detailed);
            v["effect"] = view::difference(&ct_analysis::compare(&i, &out), detailed);
        }
        let mut warnings = vec![];
        if self.def.sidechain {
            warnings.push("Rendered without a sidechain signal.");
        }
        if movement::uses_camera(&self.sound.movement) {
            warnings.push(CAMERA_RESTS);
        }
        if !warnings.is_empty() {
            v["warnings"] = json!(warnings);
        }
        (Some(done.audio), v)
    }
}

/// A bare file name ending in .wav. Refuses anything that could point elsewhere.
pub fn file_name(name: &str) -> Result<String, Error> {
    let t = name.trim();
    let stem = t.strip_suffix(".wav").or_else(|| t.strip_suffix(".WAV")).unwrap_or(t);
    match ct_core::paths::safe_name(stem) {
        // Windows drops trailing dots and treats these names as devices.
        Some(s) if s == stem && !s.ends_with('.') && !reserved(&s) => Ok(format!("{s}.wav")),
        _ => Err(Error::new(
            "bad_name",
            "file is 1 to 64 letters, digits, spaces and - _ . ( ), not starting with a dot. It is a name inside the render folder, not a path.",
        )),
    }
}
fn reserved(stem: &str) -> bool {
    let s = stem.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    matches!(s.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (s.len() == 4 && (s.starts_with("COM") || s.starts_with("LPT")) && s.as_bytes()[3].is_ascii_digit())
}

/// Saves under `name`, or under the first free `<plugin>-<number>.wav`.
pub fn save(dir: &Path, name: Option<&str>, slug: &str, a: &Audio, overwrite: bool) -> Result<PathBuf, Error> {
    std::fs::create_dir_all(dir).map_err(|e| Error::new("not_written", format!("Cannot create {}: {e}.", dir.display())))?;
    if let Some(n) = name {
        let path = dir.join(file_name(n)?);
        wav::write(&path, a, overwrite)?;
        return Ok(path);
    }
    for n in 1..100_000 {
        let path = dir.join(format!("{slug}-{n}.wav"));
        match wav::write(&path, a, false) {
            Err(e) if e.code == "exists" => {}
            r => return r.map(|_| path),
        }
    }
    Err(Error::new("not_written", format!("{} is full of renders.", dir.display())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_cannot_be_paths() {
        assert_eq!(file_name("take 1").unwrap(), "take 1.wav");
        assert_eq!(file_name("take 1.wav").unwrap(), "take 1.wav");
        for bad in ["../x", "a/b", "a\\b", "/etc/x", "C:x", "..", ".hidden", "", " ", "x\0y", "~/x", "NUL", "com1.a", "a.", &"x".repeat(65)] {
            assert_eq!(file_name(bad).err().map(|e| e.code), Some("bad_name".into()), "{bad:?}");
        }
    }

    #[test]
    fn a_preset_carries_changes_on_top() {
        let def = &ct_registry::find("keel").unwrap().def;
        let moving = def.library().iter().find(|e| !e.sound.movement.is_idle()).expect("a preset that moves");
        let s = sound(def, Some(&moving.name), &json!([{ "id": "gain", "value": "-6 dB" }]), &Value::Null).unwrap();
        assert!((def.params[0].to_plain(s.knobs[0]) + 6.0).abs() < 1e-3 && s.movement == moving.sound.movement);
        let s = sound(def, Some(&moving.name), &Value::Null, &json!({ "routes": null })).unwrap();
        assert!(s.movement.is_idle() && s.knobs == moving.sound.knobs);
        assert_eq!(sound(def, Some("nope"), &Value::Null, &Value::Null).unwrap_err().code, "unknown_preset");
    }
}
