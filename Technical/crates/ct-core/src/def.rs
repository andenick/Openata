use crate::{ParamSpec, Processor, Shared};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Effect,
    Instrument,
    /// Receives notes and sends notes. Audio passes through.
    Midi,
}

/// Family decides the colour field and where a plugin is listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Family {
    Dynamics,
    Tone,
    Colour,
    Space,
    Motion,
    Pitch,
    Utility,
    Synth,
    Drum,
    Midi,
}
impl Family {
    pub const ALL: [Family; 10] = [
        Self::Dynamics,
        Self::Tone,
        Self::Colour,
        Self::Space,
        Self::Motion,
        Self::Pitch,
        Self::Utility,
        Self::Synth,
        Self::Drum,
        Self::Midi,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Dynamics => "Dynamics",
            Self::Tone => "Tone",
            Self::Colour => "Colour",
            Self::Space => "Space",
            Self::Motion => "Motion",
            Self::Pitch => "Pitch & Spectrum",
            Self::Utility => "Utility",
            Self::Synth => "Synth",
            Self::Drum => "Drum",
            Self::Midi => "MIDI",
        }
    }
}

/// Values not listed keep their defaults, so a preset only states what makes it special.
#[derive(Clone, Copy, Debug)]
pub struct Preset {
    pub name: &'static str,
    /// What it is for, in one phrase. Agents search this.
    pub desc: &'static str,
    /// `(parameter id, plain value)`.
    pub values: &'static [(&'static str, f32)],
}

#[derive(Clone, Copy, Debug)]
pub struct MeterSpec {
    /// Index into `Viz::set`.
    pub slot: usize,
    pub id: &'static str,
    pub unit: &'static str,
    pub desc: &'static str,
}

pub struct PluginDef {
    /// Lowercase, no spaces. Used for file names and as the agent-facing name.
    pub slug: &'static str,
    pub name: &'static str,
    pub kind: Kind,
    pub family: Family,
    /// Under 60 characters.
    pub tagline: &'static str,
    /// A paragraph for people and agents: what it is for, how to approach it, what to watch for.
    pub guide: &'static str,
    /// The first eight are the macros: big knobs in the GUI and Push's eight encoders.
    /// Keep to 64 or fewer, or Live opens the device with no parameters visible.
    pub params: &'static [ParamSpec],
    /// A handful of starting points. The large collection is in `bank`.
    pub presets: &'static [Preset],
    /// Contents of the plugin's `presets.json`, or empty. Read through [`PluginDef::library`].
    pub bank: &'static str,
    pub meters: &'static [MeterSpec],
    pub sidechain: bool,
    pub new: fn() -> Box<dyn Processor>,
}

impl PluginDef {
    pub fn clap_id(&self) -> String {
        if self.params.first().is_some_and(|p| p.host.is_some()) {
            format!("org.openata.{}", self.slug)
        } else {
            format!("org.common-tone.{}", self.slug)
        }
    }
    /// Full normalised snapshot for a preset.
    pub fn preset_snapshot(&self, p: &Preset) -> Vec<f32> {
        let mut v: Vec<f32> = self.params.iter().map(|s| s.to_norm(s.default)).collect();
        for (id, plain) in p.values {
            if let Some(i) = self.params.iter().position(|s| s.id == *id) {
                v[i] = self.params[i].to_norm(*plain);
            }
        }
        v
    }
    pub fn save(&self, shared: &Shared) -> serde_json::Value {
        let params: serde_json::Map<_, _> =
            self.params.iter().enumerate().map(|(i, s)| (s.id.to_string(), (if s.transient { s.default } else { shared.plain(i) }).into())).collect();
        // `params` is for people and agents. Going back from a unit to a position rounds, so the exact
        // positions go along.
        let mut positions = shared.snapshot();
        for (i, value) in positions.iter_mut().enumerate() {
            let s = self.params[i % self.params.len()];
            if s.transient { *value = s.to_norm(s.default); }
        }
        let mut v = serde_json::json!({ "format": 1, "plugin": self.slug, "params": params, "positions": positions });
        let movement = shared.movement().save(self.params);
        if movement.as_object().is_some_and(|o| !o.is_empty()) {
            v["movement"] = movement;
        }
        v
    }
    /// Reads what [`Self::save`] wrote. Unknown parameters are ignored and missing ones take their
    /// default, so sessions survive upgrades in both directions.
    pub fn load(&self, v: &serde_json::Value) -> Result<Vec<f32>, String> {
        if v["plugin"] != self.slug {
            return Err(format!("this preset is for {}, not {}", v["plugin"], self.slug));
        }
        let p = v["params"].as_object().ok_or("preset has no params object")?;
        let number = |x: &serde_json::Value| x.as_f64().map(|x| x as f32);
        let selector = self.params.iter().find(|s| s.is_selector());
        let mode = selector.map_or(0, |s| {
            p.get(s.id).and_then(number)
                .filter(|x| x.is_finite() && *x >= 0. && x.round() < s.host.unwrap().modes as f32)
                .map_or(s.default as usize, |x| x.round() as usize)
        });
        let read = |(i, s): (usize, &ParamSpec)| {
            if s.is_selector() { return s.to_norm(mode as f32); }
            if s.transient { return s.to_norm(s.default); }
            let Some(plain) = p.get(s.id).and_then(number) else { return s.default_in(mode) };
            // A position counts only if it still means the value: people edit files, and ranges change.
            // Two systems may work out the value a hair apart.
            let same = |n: &f32| (0.0..=1.0).contains(n) && (s.to_plain(*n) - plain).abs() <= 1e-6 * plain.abs().max(s.min().abs());
            v["positions"].get(i).and_then(number).filter(same).unwrap_or_else(|| s.to_norm(plain))
        };
        let mut positions: Vec<_> = self.params.iter().enumerate().map(read).collect();
        if let Some(s) = selector {
            let len = self.params.len();
            let count = len * s.host.unwrap().modes;
            // Earlier sessions stored the visible controls only. Reset every
            // inactive bank, even if the host reuses the plugin instance.
            let saved = v["positions"].as_array().filter(|v| v.len() == len + count);
            for i in 0..count {
                let p = &self.params[i % len];
                let value = saved.filter(|_| !p.transient).and_then(|a| number(&a[len + i]));
                positions.push(value.filter(|n| (0.0..=1.0).contains(n)).unwrap_or_else(|| p.default_in(i / len)));
            }
        }
        Ok(positions)
    }
    /// Knobs and movement of what [`Self::save`] wrote.
    pub fn load_sound(&self, v: &serde_json::Value) -> Result<crate::Sound, String> {
        Ok(crate::Sound { knobs: self.load(v)?, movement: crate::Movement::load(&v["movement"], self.params)? })
    }
}
