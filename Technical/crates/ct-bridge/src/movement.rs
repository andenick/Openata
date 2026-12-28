//! Movement as agents read and write it: the `movement` object of `presets.json`.

use crate::{Error, change, view};
use ct_core::movement::{LENGTHS, SHAPES};
use ct_core::{Kind, Movement, PluginDef, Source};
use serde_json::{Map, Value, json};

/// The pieces of a movement that are changed, compared and taken back on their own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Lfo(usize),
    Steps,
    Envelope,
    Follow,
    Loop,
    CameraHold,
    Route(Source, u16),
}
impl Part {
    pub fn name(self, def: &PluginDef) -> String {
        match self {
            Self::Lfo(k) => format!("lfo{}", k + 1),
            Self::Steps => "steps".into(),
            Self::Envelope => "envelope".into(),
            Self::Follow => "follow".into(),
            Self::Loop => "loop".into(),
            Self::CameraHold => "camera_hold".into(),
            Self::Route(s, p) => format!("{} to {}", s.id(), def.params[p as usize].id),
        }
    }
    pub fn same(self, a: &Movement, b: &Movement) -> bool {
        match self {
            Self::Lfo(k) => a.lfo[k] == b.lfo[k],
            Self::Steps => (a.steps, a.step_count, a.step_length, a.step_glide) == (b.steps, b.step_count, b.step_length, b.step_glide),
            Self::Envelope => (a.env_attack, a.env_decay) == (b.env_attack, b.env_decay),
            Self::Follow => (a.follow_attack, a.follow_release) == (b.follow_attack, b.follow_release),
            Self::Loop => (a.looped, a.loop_beats, a.loop_bars) == (b.looped, b.loop_beats, b.loop_bars),
            Self::CameraHold => a.camera_hold == b.camera_hold,
            Self::Route(s, p) => (a.depth(s, p as usize) - b.depth(s, p as usize)).abs() < 1e-4,
        }
    }
    /// False if all routes are taken.
    pub fn copy(self, from: &Movement, to: &mut Movement) -> bool {
        match self {
            Self::Lfo(k) => to.lfo[k] = from.lfo[k],
            Self::Steps => (to.steps, to.step_count, to.step_length, to.step_glide) = (from.steps, from.step_count, from.step_length, from.step_glide),
            Self::Envelope => (to.env_attack, to.env_decay) = (from.env_attack, from.env_decay),
            Self::Follow => (to.follow_attack, to.follow_release) = (from.follow_attack, from.follow_release),
            Self::Loop => (to.looped, to.loop_beats, to.loop_bars) = (from.looped, from.loop_beats, from.loop_bars),
            Self::CameraHold => to.camera_hold = from.camera_hold,
            Self::Route(s, p) => return to.connect(s, p as usize, from.depth(s, p as usize)),
        }
        true
    }
}

/// What differs, each part once. Routes that `b` lacks come before those it adds, so that copying
/// in this order never runs out of room.
pub fn changed(a: &Movement, b: &Movement) -> Vec<Part> {
    let mut v: Vec<Part> = (0..a.lfo.len()).map(Part::Lfo).chain([Part::Steps, Part::Envelope, Part::Follow, Part::Loop, Part::CameraHold]).collect();
    for r in a.routes().chain(b.routes()) {
        let p = Part::Route(r.source, r.param);
        if !v.contains(&p) {
            v.push(p);
        }
    }
    v.retain(|p| !p.same(a, b));
    v
}

const LFO: &[&str] = &["shape", "sync", "length", "hz", "phase", "retrigger"];
fn fields(section: &str) -> Option<&'static [&'static str]> {
    Some(match section {
        "lfo1" | "lfo2" | "lfo3" => LFO,
        "steps" => &["values", "length", "glide"],
        "envelope" => &["attack", "decay"],
        "follow" => &["attack", "release"],
        "loop" => &["beats", "values"],
        _ => return None,
    })
}
/// Every number that `Movement::load` keeps inside limits, as it ended up.
fn numbers(m: &Movement) -> Vec<(String, &'static str, f32)> {
    let mut v = vec![
        ("steps".to_string(), "glide", m.step_glide),
        ("envelope".into(), "attack", m.env_attack),
        ("envelope".into(), "decay", m.env_decay),
        ("follow".into(), "attack", m.follow_attack),
        ("follow".into(), "release", m.follow_release),
        ("loop".into(), "beats", m.loop_beats),
    ];
    for (k, l) in m.lfo.iter().enumerate() {
        v.push((format!("lfo{}", k + 1), "hz", l.hz));
        v.push((format!("lfo{}", k + 1), "phase", l.phase));
    }
    v
}

/// Puts `patch` on top of `now`. What it does not mention stays; `null` puts a section back to its
/// default, and a route with depth 0 is removed. The core's own reader is forgiving because old
/// sessions must open; an agent is told about every slip instead.
pub fn patch(def: &PluginDef, now: &Movement, patch: &Value) -> Result<Movement, Error> {
    let bad = |m: String| Error::new("bad_movement", format!("movement: {m} Nothing was changed."));
    let Some(sections) = patch.as_object() else { return Err(bad("must be an object like {\"lfo1\": {\"length\": \"1 bar\"}, \"routes\": [{\"from\": \"lfo1\", \"to\": \"id\", \"depth\": 0.2}]}.".into())) };
    let mut all = now.save(def.params);
    let all = all.as_object_mut().expect("a movement is saved as an object");
    for (key, v) in sections {
        let known = fields(key);
        if known.is_none() && !matches!(key.as_str(), "routes" | "camera_hold") {
            return Err(bad(format!("there is no \"{}\". Sections: lfo1, lfo2, lfo3, steps, envelope, follow, loop, camera_hold, routes.", crate::clean(key, 40))));
        }
        if v.is_null() {
            all.remove(key);
            continue;
        }
        if key == "routes" {
            let list = v.as_array().ok_or_else(|| bad("routes must be a list.".into()))?;
            let routes = all.entry("routes").or_insert_with(|| json!([])).as_array_mut().expect("saved as a list");
            for r in list {
                merge_route(def, routes, r)?;
            }
            continue;
        }
        let Some(known) = known else {
            all.insert(key.clone(), v.clone());
            continue;
        };
        let new = v.as_object().ok_or_else(|| bad(format!("{key} must be an object or null.")))?;
        for (f, x) in new {
            if !known.contains(&f.as_str()) {
                return Err(bad(format!("{key} has no \"{}\". Fields: {}.", crate::clean(f, 40), known.join(", "))));
            }
            if matches!(f.as_str(), "sync" | "retrigger") && !x.is_boolean() {
                return Err(bad(format!("{key} {f} must be true or false.")));
            }
            if f == "values" {
                let ok = x.as_array().is_some_and(|a| !a.is_empty() && a.iter().all(|x| x.as_f64().is_some_and(|x| x.abs() <= 1.0)));
                if !ok {
                    return Err(bad(format!("{key} values must be a list of numbers from -1 to 1.")));
                }
            }
        }
        let old = all.entry(key.clone()).or_insert_with(|| json!({})).as_object_mut().expect("saved as an object");
        // Naming a length or a rate says which of the two counts, whatever counted before.
        if known == LFO && !new.contains_key("sync") {
            if new.contains_key("length") {
                old.insert("sync".into(), true.into());
            } else if new.contains_key("hz") {
                old.insert("sync".into(), false.into());
            }
        }
        old.extend(new.clone());
    }
    let m = Movement::load(&Value::Object(all.clone()), def.params).map_err(|e| bad(format!("{}.", crate::clean(&e, 400))))?;
    for (section, field, kept) in numbers(&m) {
        if let Some(x) = patch[&section][field].as_f64()
            && (x as f32 - kept).abs() > 1e-4 * kept.abs().max(1.0)
        {
            return Err(Error::new("out_of_range", format!("movement: {section} {field} = {x} is beyond the limit, {}. Nothing was changed.", view::tidy(kept))));
        }
    }
    Ok(m)
}

fn merge_route(def: &PluginDef, routes: &mut Vec<Value>, r: &Value) -> Result<(), Error> {
    let no = |code: &str, m: String| Err(Error::new(code, format!("movement: {m} Nothing was changed.")));
    let Some(o) = r.as_object().filter(|o| o.keys().all(|k| matches!(k.as_str(), "from" | "to" | "depth"))) else {
        return no("bad_movement", "a route is {\"from\": \"lfo1\", \"to\": \"parameter id\", \"depth\": 0.2}.".into());
    };
    let from = o.get("from").and_then(Value::as_str).unwrap_or("");
    if Source::parse(from).is_none() {
        return no("bad_movement", format!("nothing called \"{}\" can move a knob. There are: {}.", crate::clean(from, 40), sources(def.kind).join(", ")));
    }
    let to = o.get("to").and_then(Value::as_str).unwrap_or("");
    change::find_param(def, to).map_err(|e| Error::new(&e.code, format!("movement: {} Nothing was changed.", e.message)))?;
    let depth = match o.get("depth").map(|d| d.as_f64().filter(|d| d.abs() <= 1.0)) {
        Some(None) => return no("out_of_range", format!("the depth of {from} to {to} must be a number from -1 to 1. 0.3 is 30 % of the knob's travel.")),
        Some(Some(d)) => d,
        None => return no("bad_movement", format!("the route {from} to {to} needs a depth from -1 to 1, or 0 to remove it.")),
    };
    routes.retain(|x| x["from"] != from || x["to"] != to);
    if depth != 0.0 {
        routes.push(json!({ "from": from, "to": to, "depth": depth }));
    }
    Ok(())
}

fn sources(kind: Kind) -> Vec<String> {
    Source::all().filter(|s| kind != Kind::Effect || !s.is_played()).map(|s| s.id()).collect()
}

/// What can move and how it is written, for a plugin's description.
pub fn manual(def: &PluginDef) -> Value {
    json!({
        "what": "LFOs, steps and other movers can turn any knob: a route adds mover x depth to the knob's 0 to 1 travel, so 0.2 to 0.4 is a lot. Knobs keep their own value.",
        "from": sources(def.kind),
        "shapes": SHAPES,
        "lengths": LENGTHS.iter().map(|l| l.0).collect::<Vec<_>>(),
        "example": { "lfo1": { "shape": "Triangle", "length": "2 bars" }, "routes": [{ "from": "lfo1", "to": def.params.first().map_or("", |p| p.id), "depth": 0.2 }] },
    })
}

/// The `presets.json` form, empty if everything is at its default. Concise shortens a recorded loop.
pub fn show(def: &PluginDef, m: &Movement, detailed: bool) -> Value {
    fn tidy(v: &mut Value) {
        match v {
            Value::Number(n) if n.is_f64() => *v = view::tidy(n.as_f64().unwrap_or(0.0) as f32),
            Value::Array(a) => a.iter_mut().for_each(tidy),
            Value::Object(o) => o.values_mut().for_each(tidy),
            _ => {}
        }
    }
    let mut v = m.save(def.params);
    if !detailed && let Some(a) = v.get_mut("loop").and_then(|l| l["values"].as_array_mut()) {
        *a = a.iter().step_by(8).cloned().collect();
    }
    tidy(&mut v);
    v
}

/// Where the knobs that something moves are at this moment.
pub fn positions(def: &PluginDef, sh: &ct_core::Shared) -> Value {
    let one = |r: &ct_core::Route| {
        let (i, s) = (r.param as usize, def.params.get(r.param as usize)?);
        Some((s.id.to_string(), Value::from(s.format(s.to_plain(sh.live(i))))))
    };
    sh.movement().routes().filter_map(one).collect::<Map<_, _>>().into()
}

pub fn uses_camera(m: &Movement) -> bool {
    m.uses(|s| matches!(s, Source::Camera(_)))
}

/// Seconds until the slowest mover in use has been everywhere.
pub fn cycle(m: &Movement, bpm: f32, bar: f64) -> f32 {
    let beats = |b: f64| b as f32 * 60.0 / bpm.max(1.0);
    let length = |i| ct_core::movement::cycle_beats(i, bar);
    m.routes()
        .map(|r| match r.source {
            Source::Lfo(k) => {
                let l = &m.lfo[k as usize];
                if l.sync { beats(length(l.length)) } else { 1.0 / l.hz.max(0.001) }
            }
            Source::Steps => beats(length(m.step_length) * m.step_count as f64),
            Source::Loop => beats(m.loop_length(bar)),
            _ => 0.0,
        })
        .fold(0.0, f32::max)
}

/// Knob positions with every mover at its top, and with every mover at its bottom.
pub fn extremes(knobs: &[f32], m: &Movement) -> [Vec<f32>; 2] {
    [1.0, -1.0].map(|end: f32| {
        let mut k = knobs.to_vec();
        for r in m.routes() {
            let v = if r.source.is_bipolar() { end } else { end.max(0.0) };
            if let Some(k) = k.get_mut(r.param as usize) {
                *k += v * r.depth;
            }
        }
        k.iter_mut().for_each(|x| *x = x.clamp(0.0, 1.0));
        k
    })
}

