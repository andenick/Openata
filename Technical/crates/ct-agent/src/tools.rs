//! The nine tools. The MCP server and the command line both run these.

use crate::render::{self, Ask};
use crate::{find, wav};
use ct_bridge::{Error, clean, client, offline, view};
use ct_core::paths;
use serde_json::{Value, json};
use std::path::PathBuf;

pub struct Session {
    /// Shown to the user in the plugin window.
    pub client: String,
    /// The only folder that `ct_render` writes to.
    pub out_dir: PathBuf,
}

pub struct Tool {
    pub name: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub read_only: bool,
    /// May replace something that already exists.
    pub destructive: bool,
    pub idempotent: bool,
    schema: fn() -> Value,
    run: fn(&Session, &Value) -> Result<Value, Error>,
}

impl Tool {
    /// The input schema, with what every tool has in common added.
    pub fn schema(&self) -> Value {
        let mut s = (self.schema)();
        s["type"] = "object".into();
        s["additionalProperties"] = false.into();
        s["properties"]["format"] =
            json!({ "type": "string", "enum": ["concise", "detailed"], "default": "concise", "description": "detailed adds every field; ask for it only when concise lacks something" });
        s
    }
    pub fn call(&self, s: &Session, args: &Value) -> Result<Value, Error> {
        check(&self.schema(), args, "")?;
        (self.run)(s, args)
    }
}

pub fn find(name: &str) -> Option<&'static Tool> {
    ALL.iter().find(|t| t.name == name)
}

fn instance() -> Value {
    json!({ "type": "string", "maxLength": 64, "description": "Handle from ct_find, e.g. keel-3fa2c1" })
}
fn changes() -> Value {
    json!({ "type": "array", "minItems": 1, "maxItems": 64, "items": {
        "type": "object", "additionalProperties": false, "required": ["id", "value"], "properties": {
            "id": { "type": "string", "description": "Exact id from ct_describe" },
            "value": { "type": ["number", "string", "boolean"], "description": "Absolute value as text with its unit: \"-6 dB\", \"2 kHz\", \"30 %\", \"20 L\". Choices by name, switches true or false. A bare number counts in the parameter's unit, but is refused for percent and pan, where 0.3 could mean 0.3 % or 30 %" } } } })
}
fn movement(text: &str) -> Value {
    json!({ "type": "object", "description": text })
}

pub static ALL: &[Tool] = &[
    Tool {
        name: "ct_find",
        title: "Find plugins",
        desc: "Start here. Lists Common Tone plugins running in the user's DAW (scope running), with the instance handle the other tools need. Without a DAW it searches all \
               plugins by name or purpose (catalogue), all factory presets by use, mood, genre or tag (presets), or kits: presets of several plugins that make up a track (kits). \
               A handle is valid until the plugin is removed. An empty list says why and what to ask the user.",
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: || {
            json!({ "properties": {
                "scope": { "type": "string", "enum": ["running", "catalogue", "presets", "kits"], "default": "running" },
                "query": { "type": "string", "maxLength": 100, "description": "Name, purpose or track, e.g. \"tighten bass\" or \"warm pad\"" },
                "cursor": { "type": "string", "maxLength": 12, "description": "next_cursor from the previous page" } } })
        },
        run: |s, a| {
            let from = match a["cursor"].as_str() {
                None => 0,
                Some(c) => c.parse().map_err(|_| Error::new("bad_cursor", "cursor must be a next_cursor from ct_find. Leave it out to start again."))?,
            };
            let q = a["query"].as_str().unwrap_or("");
            Ok(match a["scope"].as_str() {
                Some("catalogue") => find::catalogue(q, detailed(a), from),
                Some("presets") => find::presets(q, from),
                Some("kits") => find::kits(q, from),
                _ => find::running(&s.client, q, detailed(a), from),
            })
        },
    },
    Tool {
        name: "ct_describe",
        title: "Read a plugin's manual",
        desc: "How to use one plugin: a guide, every parameter with id, unit, range, default and what it does to the sound, factory presets by group with their purpose, \
               meters, and what movement (LFOs, steps and so on) can do. Read it before changing anything, because ids and units differ between plugins. \
               With kit instead of plugin: the tracks, plugins and presets of a kit. Works without a DAW.",
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: || {
            json!({ "properties": {
                "plugin": { "type": "string", "maxLength": 64, "description": "Short name from ct_find, e.g. keel" },
                "kit": { "type": "string", "maxLength": 64, "description": "Name from ct_find with scope kits" },
                "params": { "type": "array", "items": { "type": "string" }, "maxItems": 64, "description": "Only these ids; leave out for all" } } })
        },
        run: |_, a| {
            match (a["plugin"].as_str(), a["kit"].as_str()) {
                (None, Some(k)) => return find::kit(k),
                (Some(_), None) => {}
                _ => return Err(Error::new("bad_request", "Give either plugin or kit.")),
            }
            let def = &find::plugin(text(a, "plugin"))?.def;
            let ids = a["params"].as_array().filter(|p| !p.is_empty());
            let only = ids.map(|p| p.iter().map(|id| ct_bridge::change::find_param(def, id.as_str().unwrap_or(""))).collect::<Result<Vec<_>, _>>()).transpose()?;
            Ok(view::describe(def, only.as_deref(), detailed(a)))
        },
    },
    Tool {
        name: "ct_get",
        title: "Read current settings",
        desc: "What a running instance is set to right now: values, movement, live meters, the loaded preset, recent agent transactions and the revision number. \
               detailed also says who last changed each value, the user or a transaction.",
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: || {
            json!({ "required": ["instance"], "properties": {
                "instance": instance(),
                "params": { "type": "array", "items": { "type": "string" }, "maxItems": 64, "description": "Only these ids; leave out for all" } } })
        },
        run: |s, a| ask(s, "get", a),
    },
    Tool {
        name: "ct_measure",
        title: "Measure live audio",
        desc: "Records what is really playing through an instance and measures it: loudness, peaks, dynamics, stereo, ten bands from low to high, pitch, hits, for input and output, \
               and the effect of the plugin between them. The transport must be playing. Takes as long as seconds. \
               After ct_set, pass since_transaction so the change has settled. compare_to holds two live measurements side by side and says if the music itself differed; ct_try is exact.",
        read_only: true,
        destructive: false,
        idempotent: false,
        schema: || {
            json!({ "required": ["instance"], "properties": {
                "instance": instance(),
                "seconds": { "type": "number", "minimum": 0.4, "maximum": 30, "default": 8, "description": "Cover a musical phrase; loudness needs at least 3" },
                "since_transaction": { "type": "string", "maxLength": 40, "description": "Wait until this change has settled, e.g. tx-3" },
                "compare_to": { "type": "string", "maxLength": 40, "description": "Earlier measurement of this instance, e.g. m-1, kept for 30 minutes" } } })
        },
        run: |s, a| ask(s, "measure", a),
    },
    Tool {
        name: "ct_try",
        title: "Test settings silently",
        desc: "Renders the current settings and one to four alternatives over the same recorded input and compares them. The user hears nothing and nothing changes, so use it before ct_set. \
               Needs music playing once; without it a test sound is used and the result says so. Differences are also given loudness-matched: judge tone by those, since louder always seems better.",
        read_only: true,
        destructive: false,
        idempotent: true,
        schema: || {
            json!({ "required": ["instance", "candidates"], "properties": {
                "instance": instance(),
                "candidates": { "type": "array", "minItems": 1, "maxItems": 4, "items": {
                    "type": "object", "additionalProperties": false, "properties": { "changes": changes(), "movement": movement("As in ct_set") } } },
                "seconds": { "type": "number", "minimum": 1, "maximum": 20, "default": 6 } } })
        },
        run: |s, a| ask(s, "try", a),
    },
    Tool {
        name: "ct_set",
        title: "Change parameters and movement",
        desc: "Changes parameters, movement or both of a running instance as one step the user can see and undo. All changes are checked first: if one is wrong, none is applied and the error says how to fix it. \
               Refused when the user allows reading only, is moving that control, or the result would be much louder. status landed means it is audible; pending means the DAW is not processing audio.",
        read_only: false,
        destructive: false,
        idempotent: true,
        schema: || {
            json!({ "required": ["instance", "reason"], "properties": {
                "instance": instance(),
                "changes": changes(),
                "movement": movement("Form as in ct_describe: {\"lfo1\": {\"length\": \"1 bar\"}, \"routes\": [{\"from\": \"lfo1\", \"to\": \"id\", \"depth\": 0.2}]}. What you leave out stays. depth -1 to 1 is a share of the knob's travel, 0 removes the route. null resets a section; \"routes\": null stops everything"),
                "reason": { "type": "string", "maxLength": 120, "description": "Shown to the user in the plugin window, e.g. \"less boom around 200 Hz\"" },
                "if_revision": { "type": "integer", "minimum": 0, "description": "Refuse if the user changed these parameters after this revision" },
                "op_id": { "type": "string", "maxLength": 64, "description": "Any unique text. Repeating a call with the same op_id cannot apply it twice" } } })
        },
        run: |s, a| {
            let mut v = ask(s, "set", a)?;
            if v["status"] == "landed" {
                v["next"] = format!("Check it with ct_measure since_transaction {0}, or take it back with ct_undo {0}.", v["transaction"].as_str().unwrap_or("")).into();
            }
            Ok(v)
        },
    },
    Tool {
        name: "ct_undo",
        title: "Undo agent changes",
        desc: "Takes back one transaction, or all agent changes to an instance. Anything the user has moved since is left alone and listed under kept. An undo is a transaction too, so it can be undone.",
        read_only: false,
        destructive: false,
        idempotent: true,
        schema: || {
            json!({ "required": ["instance", "transaction"], "properties": {
                "instance": instance(),
                "transaction": { "type": "string", "maxLength": 40, "description": "E.g. tx-3, or all" },
                "force": { "type": "boolean", "default": false, "description": "Also overwrite what the user changed since. Only if the user asks for that" } } })
        },
        run: |s, a| ask(s, "undo", a),
    },
    Tool {
        name: "ct_preset",
        title: "Presets",
        desc: "Lists, reads, loads or saves presets. read shows what one preset sets, without loading it. Loading replaces all settings and the movement of the instance in one transaction that ct_undo can take back. \
               Saving stores the current sound under a new name and never overwrites. list and read need instance or plugin; load and save need instance and name.",
        read_only: false,
        destructive: true,
        idempotent: false,
        schema: || {
            json!({ "required": ["action"], "properties": {
                "action": { "type": "string", "enum": ["list", "read", "load", "save"] },
                "instance": instance(),
                "plugin": { "type": "string", "maxLength": 64, "description": "For list and read without a DAW, e.g. keel" },
                "query": { "type": "string", "maxLength": 100, "description": "For list: only what fits, e.g. \"snare\"" },
                "name": { "type": "string", "maxLength": 128 } } })
        },
        run: |s, a| {
            if a["action"] != "list" && a["name"].is_null() {
                return Err(Error::new("bad_request", "read, load and save need name."));
            }
            if matches!(text(a, "action"), "list" | "read") && a["instance"].is_null() {
                let Some(p) = a["plugin"].as_str() else { return Err(Error::new("bad_request", "list and read need instance or plugin.")) };
                let def = &find::plugin(p)?.def;
                return if a["action"] == "read" { ct_bridge::read_preset(def, text(a, "name")) } else { Ok(view::presets(def, text(a, "query"))) };
            }
            if a["instance"].is_null() {
                return Err(Error::new("bad_request", "load and save need instance. To hear a preset without a DAW use ct_render."));
            }
            ask(s, "preset", a)
        },
    },
    Tool {
        name: "ct_render",
        title: "Render without a DAW",
        desc: "Runs a plugin offline on a test sound, a WAV file or notes, measures the result and saves a WAV the user can listen to. Use it to explore a plugin or compare settings with no DAW open. \
               The same arguments always give the same sound. Several plugins in a row: pass the file from one render as source of the next.",
        read_only: false,
        destructive: true,
        idempotent: true,
        schema: || {
            json!({ "required": ["plugin"], "properties": {
                "plugin": { "type": "string", "maxLength": 64 },
                "preset": { "type": "string", "maxLength": 128, "description": "Start from this instead of the defaults" },
                "changes": changes(),
                "movement": movement("As in ct_set, on top of the preset"),
                "source": { "type": "string", "maxLength": 80, "description": format!(
                    "For effects. Built in: {}. Or the name of a WAV file in the render folder or in \"Agent Audio\" next to it", offline::SOURCES.iter().map(|s| s.0).collect::<Vec<_>>().join(", ")) },
                "notes": { "type": "string", "maxLength": 16000, "description": "KEY@START:LENGTH[:VELOCITY 1-127] in beats, separated by spaces: \"C3@0:1 E3@1:0.5:90\". C3 is middle C" },
                "bpm": { "type": "number", "minimum": 20, "maximum": 999, "default": 120 },
                "seconds": { "type": "number", "minimum": 0.1, "maximum": render::MAX_SECONDS },
                "sample_rate": { "type": "integer", "enum": [44100, 48000, 88200, 96000, 176400, 192000], "default": 48000, "description": "A source file keeps its own rate" },
                "write_wav": { "type": "boolean", "default": true, "description": "false only measures" },
                "file": { "type": "string", "maxLength": 80, "description": "Name for the WAV; a numbered one is chosen if left out" },
                "overwrite": { "type": "boolean", "default": false, "description": "Replace an existing file of that name" } } })
        },
        run: render,
    },
];

fn detailed(a: &Value) -> bool {
    a["format"] == "detailed"
}
fn text<'a>(a: &'a Value, key: &str) -> &'a str {
    a[key].as_str().unwrap_or("")
}
fn ask(s: &Session, method: &str, a: &Value) -> Result<Value, Error> {
    client::call(&s.client, text(a, "instance"), method, a.clone())
}

fn render(s: &Session, a: &Value) -> Result<Value, Error> {
    let f = |k: &str| a[k].as_f64().map(|x| x as f32);
    // Refuse a bad name before spending time on the sound.
    let file = a["file"].as_str().map(render::file_name).transpose()?;
    let source = a["source"].as_str();
    let audio = match source.filter(|n| n.to_lowercase().ends_with(".wav")) {
        None => None,
        Some(n) => {
            let name = render::file_name(n)?;
            let places = [s.out_dir.clone(), paths::home().join("Agent Audio")];
            let Some(path) = places.iter().map(|d| d.join(&name)).find(|p| p.is_file()) else {
                let dirs: Vec<String> = places.iter().map(|d| d.display().to_string()).collect();
                return Err(Error::new("no_such_file", format!("No {name} in {}.", dirs.join(" or in "))));
            };
            if path.metadata().is_ok_and(|m| m.len() > 512 << 20) {
                return Err(Error::new("bad_file", format!("{name} is larger than 512 MB.")));
            }
            let mut x = wav::read(&path)?;
            x.truncate((render::MAX_SECONDS * x.sr) as usize);
            Some((name, x))
        }
    };
    let job = render::prepare(Ask {
        plugin: text(a, "plugin"),
        preset: a["preset"].as_str(),
        changes: &a["changes"],
        movement: &a["movement"],
        audio,
        source,
        notes: a["notes"].as_str(),
        bpm: f("bpm").unwrap_or(120.0),
        seconds: f("seconds"),
        sample_rate: f("sample_rate").unwrap_or(48_000.0),
    })?;
    let (sound, mut v) = job.run(detailed(a));
    if let Some(sound) = sound.filter(|_| a["write_wav"] != false) {
        let path = render::save(&s.out_dir, file.as_deref(), job.def.slug, &sound, a["overwrite"] == true)?;
        v["path"] = path.display().to_string().into();
    }
    Ok(v)
}

/// Checks arguments against the small part of JSON Schema used above, so the schema a model reads
/// and the errors it gets cannot disagree.
fn check(schema: &Value, v: &Value, at: &str) -> Result<(), Error> {
    let name = if at.is_empty() { "The arguments" } else { at };
    let no = |m: String| Err(Error::new("bad_request", format!("{name} {m}")));
    let types: Vec<&str> = match &schema["type"] {
        Value::Array(t) => t.iter().filter_map(Value::as_str).collect(),
        t => t.as_str().into_iter().collect(),
    };
    let fits = |t: &str| match t {
        "string" => v.is_string(),
        "number" => v.is_number(),
        "integer" => v.is_u64() || v.is_i64() || v.as_f64().is_some_and(|x| x.fract() == 0.0),
        "boolean" => v.is_boolean(),
        "array" => v.is_array(),
        _ => v.is_object(),
    };
    if !types.iter().any(|t| fits(t)) {
        return no(format!("must be {}, not {}.", types.join(" or "), clean(&v.to_string(), 60)));
    }
    if let Some(all) = schema["enum"].as_array()
        && !all.iter().any(|e| e == v || e.as_f64().is_some_and(|x| v.as_f64() == Some(x)))
    {
        let all: Vec<String> = all.iter().map(|e| e.as_str().map_or(e.to_string(), str::to_string)).collect();
        return no(format!("must be one of: {}.", all.join(", ")));
    }
    if let Some(x) = v.as_f64() {
        let (min, max) = (schema["minimum"].as_f64(), schema["maximum"].as_f64());
        if min.is_some_and(|m| x < m) || max.is_some_and(|m| x > m) {
            return no(format!("is {x}, outside {} to {}.", min.unwrap_or(f64::MIN), max.map_or("any".into(), |m| m.to_string())));
        }
    }
    if let (Some(s), Some(max)) = (v.as_str(), schema["maxLength"].as_u64())
        && s.chars().count() as u64 > max
    {
        return no(format!("is longer than {max} characters."));
    }
    if let Some(list) = v.as_array() {
        let (min, max) = (schema["minItems"].as_u64().unwrap_or(0), schema["maxItems"].as_u64().unwrap_or(u64::MAX));
        if !(min..=max).contains(&(list.len() as u64)) {
            return no(format!("must have {min} to {max} items, not {}.", list.len()));
        }
        for (i, x) in list.iter().enumerate() {
            check(&schema["items"], x, &format!("{at}[{i}]"))?;
        }
    }
    if let Some(o) = v.as_object() {
        // Movement is checked where its form is known.
        let Some(fields) = schema["properties"].as_object() else { return Ok(()) };
        let known = || fields.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
        let path = |k: &str| if at.is_empty() { k.to_string() } else { format!("{at}.{k}") };
        if let Some(k) = o.keys().find(|k| !fields.contains_key(*k)) {
            return no(format!("have no field \"{}\". Fields: {}.", clean(k, 40), known()));
        }
        for k in schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if !o.contains_key(k) {
                return no(format!("need \"{k}\". Fields: {}.", known()));
            }
        }
        for (k, x) in o {
            check(&fields[k], x, &path(k))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn why(tool: &str, args: Value) -> String {
        check(&find(tool).unwrap().schema(), &args, "").unwrap_err().message
    }

    #[test]
    fn wrong_arguments_say_what_is_right() {
        assert_eq!(why("ct_find", json!({ "scope": "all" })), "scope must be one of: running, catalogue, presets, kits.");
        assert_eq!(why("ct_get", json!({})), "The arguments need \"instance\". Fields: instance, params, format.");
        assert!(why("ct_describe", json!({ "slug": "keel" })).contains("no field \"slug\""));
        assert!(why("ct_measure", json!({ "instance": "x", "seconds": 99 })).contains("is 99, outside 0.4 to 30"));
        assert!(why("ct_set", json!({ "instance": "x", "reason": "", "changes": [] })).contains("1 to 64 items"));
        assert!(why("ct_set", json!({ "instance": "x", "reason": "", "changes": [{ "id": "a", "value": null }] })).starts_with("changes[0].value must be number or string or boolean"));
        assert!(why("ct_set", json!({ "instance": "x", "reason": "", "changes": [{ "id": "a" }] })).contains("changes[0] need \"value\""));
        assert!(why("ct_get", json!([])).contains("must be object"));
    }

    #[test]
    fn texts_are_complete_and_short() {
        for t in ALL {
            assert!(t.desc.len() < 700, "{} is {} long", t.name, t.desc.len());
            assert!(!t.desc.contains("  "), "{}", t.name);
            assert!(check(&t.schema(), &json!({ "format": "loud" }), "").is_err());
        }
        let all: usize = ALL.iter().map(|t| t.desc.len() + t.schema().to_string().len()).sum();
        assert!(all < 12_000, "tool texts take {all} characters of every conversation");
    }
}
