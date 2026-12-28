//! Factory sounds in groups. A plugin's `presets.json` holds
//! `{"presets": [{"name", "group", "desc", "tags": [..], "values": {id: number or choice}, "movement": {..}}]}`.
//! The few presets written in the plugin's code come first, as "Essentials".

use crate::{Movement, PluginDef, Sound};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub group: String,
    /// What it is for, in one phrase.
    pub desc: String,
    pub tags: Vec<String>,
    pub sound: Sound,
}

impl PluginDef {
    /// All factory sounds, groups together, in the order they were written. Read once per process.
    pub fn library(&self) -> &'static [Entry] {
        static ALL: OnceLock<Mutex<HashMap<String, &'static [Entry]>>> = OnceLock::new();
        let mut all = ALL.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = all.get(&self.clap_id()) {
            return v;
        }
        // A damaged bank must not cost the plugin; the standard battery reports it.
        let v: &'static [Entry] = Vec::leak(self.read_library().0);
        all.insert(self.clap_id(), v);
        v
    }
    /// The library and everything that is wrong with it.
    pub fn read_library(&self) -> (Vec<Entry>, Vec<String>) {
        self.read_library_with(self.bank)
    }
    /// The same with another `presets.json`, for people writing one.
    pub fn read_library_with(&self, bank: &str) -> (Vec<Entry>, Vec<String>) {
        let mut out: Vec<Entry> = self
            .presets
            .iter()
            .map(|p| Entry {
                name: p.name.into(),
                group: "Essentials".into(),
                desc: p.desc.into(),
                tags: vec![],
                sound: Sound { knobs: self.preset_snapshot(p), movement: Movement::default() },
            })
            .collect();
        let mut bad = vec![];
        if bank.trim().is_empty() {
            return (out, bad);
        }
        let v: Value = match serde_json::from_str(bank) {
            Ok(v) => v,
            Err(e) => return (out, vec![format!("presets.json is not valid JSON: {e}")]),
        };
        for p in v["presets"].as_array().into_iter().flatten() {
            let name = p["name"].as_str().unwrap_or_default().to_string();
            match self.read_entry(p) {
                Ok(e) if out.iter().any(|o| o.name.eq_ignore_ascii_case(&e.name)) => bad.push(format!("preset '{name}' exists twice")),
                Ok(e) => out.push(e),
                Err(e) => bad.push(format!("preset '{name}': {e}")),
            }
        }
        // Groups stay in order of first appearance.
        let mut order: Vec<String> = vec![];
        for e in &out {
            if !order.contains(&e.group) {
                order.push(e.group.clone());
            }
        }
        out.sort_by_key(|e| order.iter().position(|g| *g == e.group));
        (out, bad)
    }
    fn read_entry(&self, p: &Value) -> Result<Entry, String> {
        let text = |k: &str| p[k].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).ok_or(format!("needs '{k}'"));
        let mut knobs: Vec<f32> = self.params.iter().map(|s| s.to_norm(s.default)).collect();
        for (id, v) in p["values"].as_object().into_iter().flatten() {
            let i = self.params.iter().position(|s| s.id == id).ok_or(format!("no parameter '{id}'"))?;
            let s = &self.params[i];
            let plain = match v {
                // Numbers are plain units, as in the code: 0.3 is 30 %. Only text is read the way
                // people type into a knob, where "0.3" would be 0.3 %.
                Value::Number(n) if s.steps().is_none() => {
                    let x = n.as_f64().unwrap_or(f64::NAN) as f32;
                    let slack = 1e-5 * s.min().abs().max(s.max().abs());
                    if !(s.min() - slack..=s.max() + slack).contains(&x) {
                        return Err(format!("{id} = {n} is outside {} to {} (numbers are plain units: 0.3 is 30 %)", s.min(), s.max()));
                    }
                    Ok(x)
                }
                Value::Number(n) => s.parse_strict(&n.to_string()),
                Value::Bool(b) => s.parse_strict(if *b { "on" } else { "off" }),
                Value::String(t) => s.parse_strict(t),
                _ => return Err(format!("'{id}' needs a number or a choice")),
            };
            // Choices are also accepted by number, as in saved sessions.
            let plain = match (plain, v.as_f64(), s.steps()) {
                (Ok(x), _, _) => x,
                (Err(_), Some(x), Some(n)) if x >= 0.0 && x <= n as f64 && x.fract() == 0.0 => x as f32,
                (Err(e), _, _) => return Err(e.text().to_string()),
            };
            knobs[i] = s.to_norm(plain);
        }
        // Migrations carry exact knob positions to avoid rounding through engineering units.
        if let Some(v) = p["positions"].as_array() {
            if v.len() != knobs.len() { return Err("wrong position count".into()); }
            for (k, x) in knobs.iter_mut().zip(v) {
                *k = x.as_f64().filter(|x| (0.0..=1.0).contains(x)).ok_or("bad position")? as f32;
            }
        }
        let movement = Movement::load(&p["movement"], self.params)?;
        if let Some(r) = p["movement"]["routes"].as_array().into_iter().flatten().find(|r| !self.params.iter().any(|s| r["to"] == s.id)) {
            return Err(format!("no parameter {} to move", r["to"]));
        }
        Ok(Entry {
            name: text("name")?,
            group: text("group")?,
            desc: text("desc")?,
            tags: p["tags"].as_array().into_iter().flatten().filter_map(|t| t.as_str().map(str::to_string)).collect(),
            sound: Sound { knobs, movement },
        })
    }
}
