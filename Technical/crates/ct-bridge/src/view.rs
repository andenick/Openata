//! The JSON that agents see. Every number is in the unit people read, next to its unit.

use ct_analysis::{Difference, Report};
use ct_core::{Kind, Note, ParamSpec, PluginDef, Range, Shared, Timed, Unit};
use serde_json::{Map, Value, json};

/// Four significant digits, so an f32 does not arrive as 0.30000001192.
pub fn tidy(x: f32) -> Value {
    if x == 0.0 || !x.is_finite() {
        return json!(0);
    }
    let scale = 10f64.powi(3 - (x.abs() as f64).log10().floor() as i32);
    let v = (x as f64 * scale).round() / scale;
    if v.fract() == 0.0 && v.abs() < 1e9 { json!(v as i64) } else { json!(v) }
}

pub fn unit(s: &ParamSpec) -> &'static str {
    match (s.range, s.unit) {
        (Range::Choice(_), _) => "choice",
        (Range::Toggle, _) => "on/off",
        (_, Unit::None) => "",
        (_, Unit::Db) => "dB",
        (_, Unit::Hz) => "Hz",
        (_, Unit::Ms) => "ms",
        (_, Unit::Sec) => "s",
        (_, Unit::Percent) => "%",
        (_, Unit::Semi) => "semitones",
        (_, Unit::Cents) => "cents",
        (_, Unit::Ratio) => ":1",
        (_, Unit::Degrees) => "degrees",
        (_, Unit::Pan) => "pan, -50 left to 50 right",
        (_, Unit::Bpm) => "bpm",
    }
}
/// A plain value as an agent would write it: a number in the read unit, a choice name or a boolean.
pub fn value(s: &ParamSpec, plain: f32) -> Value {
    match s.range {
        Range::Choice(_) => s.format(plain).into(),
        Range::Toggle => (plain >= 0.5).into(),
        _ => tidy(plain * s.read_scale()),
    }
}

fn param(def: &PluginDef, i: usize, detailed: bool) -> Value {
    let s = &def.params[i];
    let mut v = json!({ "id": s.id, "unit": unit(s), "default": value(s, s.default), "desc": s.desc });
    match s.range {
        Range::Choice(o) => v["choices"] = json!(o),
        Range::Toggle => {}
        _ => {
            v["min"] = value(s, s.min());
            v["max"] = value(s, s.max());
        }
    }
    if detailed {
        v["name"] = s.name.into();
        v["group"] = s.group.into();
        v["macro"] = (i < 8).into();
        v["scale"] = match s.range {
            Range::Log { .. } => "logarithmic",
            Range::Skew { .. } => "curved",
            Range::Int { .. } => "whole numbers",
            Range::Lin { .. } => "linear",
            _ => "steps",
        }
        .into();
    }
    v
}

pub fn kind(k: Kind) -> &'static str {
    match k {
        Kind::Effect => "effect",
        Kind::Instrument => "instrument",
        Kind::Midi => "midi",
    }
}

/// Everything needed to use a plugin. `only` restricts the parameters.
pub fn describe(def: &PluginDef, only: Option<&[usize]>, detailed: bool) -> Value {
    let all: Vec<usize> = (0..def.params.len()).collect();
    let presets: Vec<Value> = def
        .presets
        .iter()
        .map(|p| {
            let mut v = json!({ "name": p.name, "for": p.desc });
            if detailed {
                let get = |id: &str| def.params.iter().find(|s| s.id == id);
                v["values"] = p.values.iter().filter_map(|(id, x)| Some((id.to_string(), value(get(id)?, *x)))).collect::<Map<_, _>>().into();
            }
            v
        })
        .collect();
    let mut v = json!({
        "plugin": def.slug, "name": def.name, "kind": kind(def.kind), "family": def.family.name(),
        "tagline": def.tagline, "guide": def.guide,
        "params": only.unwrap_or(&all).iter().map(|&i| param(def, i, detailed)).collect::<Vec<_>>(),
        "presets": presets,
    });
    if !def.meters.is_empty() {
        v["meters"] = def.meters.iter().map(|m| json!({ "id": m.id, "unit": m.unit, "desc": m.desc })).collect();
    }
    if def.sidechain {
        v["sidechain"] = true.into();
    }
    v
}

pub fn catalogue_entry(def: &PluginDef) -> Value {
    json!({ "plugin": def.slug, "name": def.name, "kind": kind(def.kind), "family": def.family.name(), "tagline": def.tagline })
}

/// Settings as `{id: "text with unit"}`.
pub fn settings(def: &PluginDef, norms: &[f32], only: Option<&[usize]>) -> Value {
    let one = |i: usize| (def.params[i].id.to_string(), Value::from(def.params[i].format(def.params[i].to_plain(norms[i]))));
    match only {
        Some(v) => v.iter().map(|&i| one(i)).collect::<Map<_, _>>().into(),
        None => (0..def.params.len()).map(one).collect::<Map<_, _>>().into(),
    }
}

pub fn meters(def: &PluginDef, sh: &Shared) -> Value {
    let db = |x: f32| if x > 1e-5 { tidy(20.0 * x.log10()) } else { Value::Null };
    let mut m: Map<String, Value> =
        def.meters.iter().map(|m| (m.id.to_string(), json!({ "value": tidy(sh.viz.get(m.slot)), "unit": m.unit }))).collect();
    let peak = |a: usize| sh.viz.peak[a].get().max(sh.viz.peak[a + 1].get());
    if def.kind == Kind::Effect {
        m.insert("input_peak".into(), json!({ "value": db(peak(0)), "unit": "dBFS" }));
    }
    if def.kind != Kind::Midi {
        m.insert("output_peak".into(), json!({ "value": db(peak(2)), "unit": "dBFS" }));
    }
    m.into()
}

/// Readings over a whole render, or `None` if the plugin has no meters.
pub fn rendered_meters(def: &PluginDef, all: &[[f32; 3]]) -> Option<Value> {
    let one = |(m, x): (&ct_core::MeterSpec, &[f32; 3])| {
        (m.id.to_string(), json!({ "mean": tidy(x[0]), "min": tidy(x[1]), "max": tidy(x[2]), "unit": m.unit }))
    };
    (!all.is_empty()).then(|| def.meters.iter().zip(all).map(one).collect::<Map<_, _>>().into())
}

fn band_key(low: f64, high: f64) -> String {
    let k = |f: f64| if f >= 1000.0 { format!("{}k", f / 1000.0) } else { f.to_string() };
    format!("{}-{}", k(low), k(high))
}

pub fn report(r: &Report, detailed: bool) -> Value {
    let mut v = if detailed {
        json!(r)
    } else {
        json!({
            "seconds": r.seconds, "integrated_lufs": r.integrated_lufs, "true_peak_dbtp": r.true_peak_dbtp,
            "crest_db": r.crest_db, "correlation": r.correlation, "centroid_hz": r.centroid_hz,
            "bands_db": r.bands.iter().map(|b| (band_key(b.low_hz, b.high_hz), json!(b.db))).collect::<Map<_, _>>(),
        })
    };
    if !detailed && let Some(p) = &r.pitch {
        v["pitch"] = json!(p);
    }
    let w = r.warnings();
    if !w.is_empty() {
        v["warnings"] = json!(w);
    }
    v
}

pub fn difference(d: &Difference, detailed: bool) -> Value {
    if detailed {
        return json!(d);
    }
    json!({
        "observations": d.observations, "loudness_lu": d.loudness_lu, "crest_db": d.crest_db,
        "bands_db_loudness_matched":
            d.bands.iter().map(|b| (band_key(b.low_hz, b.high_hz), json!(b.matched_db))).collect::<Map<_, _>>(),
    })
}

/// What a MIDI plugin sent, since its audio says nothing.
pub fn notes(sent: &[Timed], sr: f32, bpm: f32) -> Value {
    let beat = |at: u32| (at as f64 / sr as f64 * bpm as f64 / 60.0 * 1000.0).round() / 1000.0;
    let ons: Vec<(u32, u8, f32)> = sent
        .iter()
        .filter_map(|t| match t.note {
            Note::On { key, vel, .. } => Some((t.at, key, vel)),
            _ => None,
        })
        .collect();
    let name = |k: u8| ct_analysis::note_name(k as i32);
    json!({
        "count": ons.len(),
        "lowest": ons.iter().map(|n| n.1).min().map(name),
        "highest": ons.iter().map(|n| n.1).max().map(name),
        "first": ons.iter().take(32).map(|&(at, k, v)| format!("{}@{} vel {:.0}", name(k), beat(at), v * 127.0)).collect::<Vec<_>>(),
        "at": "beats",
    })
}
