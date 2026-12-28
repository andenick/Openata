//! Resolve chain settings through the same per-mode curves and save/load path as Openata.
//! This stays outside the audio plugin and works on the native registry's static definitions.
use ct_core::{
    P, PluginDef, Range, Shared,
    serde_json::{self, Value, json},
};
use std::io;

fn plugin(slug: &str) -> &'static PluginDef {
    &openata::plugins()
        .iter()
        .find(|p| p.def.slug == slug)
        .unwrap_or_else(|| panic!("unknown tool {slug}"))
        .def
}

fn resolve(spec: &Value) -> Value {
    let d = plugin(spec["tool"].as_str().unwrap());
    let mode = spec["mode"].as_u64().unwrap() as usize;
    let sh = Shared::new(d.params);
    if let Some(i) = d.params.iter().position(P::is_selector) {
        sh.store_plain(i, mode as f32);
    }
    assert_eq!(sh.mode(), mode, "mode of {}", d.slug);
    let mut mappings = vec![];
    for (key, value) in spec["settings"].as_object().unwrap() {
        let (i, p, reversed) = d
            .params
            .iter()
            .enumerate()
            .find_map(|(i, s)| {
                let h = s.host?;
                h.number?;
                let (p, reversed) = if h.targets.is_empty() {
                    (s, false)
                } else {
                    h.targets[mode]?
                };
                (p.id == key).then_some((i, p, reversed))
            })
            .unwrap_or_else(|| panic!("{} mode {mode} has no visible {key}", d.slug));
        assert!(!d.params[i].is_selector() && !p.transient);
        let norm = |v: &Value| {
            let plain = match (p.range, v.as_str()) {
                (Range::Choice(options), Some(s)) => options
                    .iter()
                    .position(|name| name.eq_ignore_ascii_case(s))
                    .unwrap_or_else(|| panic!("{}.{}: {s:?} missing in {options:?}", d.slug, key))
                    as f32,
                _ => v
                    .as_f64()
                    .unwrap_or_else(|| panic!("{}.{} expects a number, got {v}", d.slug, key))
                    as f32,
            };
            assert!(
                plain >= p.min() && plain <= p.max(),
                "{}.{}: {plain} outside {:?}",
                d.slug,
                key,
                p.range
            );
            let n = p.to_norm(plain);
            if reversed { 1.0 - n } else { n }
        };
        let n = if let Some(range) = value.as_array() {
            let slot = range[0].as_u64().unwrap() as usize;
            let (lo, hi) = (norm(&range[1]), norm(&range[2]));
            assert_ne!(lo, hi, "{}.{} has an empty range", d.slug, key);
            mappings.push(json!([i, slot, lo, hi]));
            lo + (hi - lo) * spec["starts"][slot].as_f64().unwrap() as f32
        } else {
            norm(value)
        };
        sh.store_norm(i, n);
    }
    json!({"state":d.save(&sh), "mappings":mappings})
}

fn check(v: &Value) {
    let d = plugin(v["plugin"].as_str().unwrap());
    let sound = d.load_sound(v).unwrap();
    let sh = Shared::new(d.params);
    sh.apply_sound("Rack", &sound, None);
    let saved = d.save(&sh);
    // The engine stores f32. JSON readers can disagree on the last f64 digit
    // after decoding that same f32, so compare the engine values bit for bit.
    let before = v["positions"].as_array().unwrap();
    let after = saved["positions"].as_array().unwrap();
    assert_eq!(before.len(), after.len(), "{} incomplete state", d.slug);
    let bits = |value: &Value| (value.as_f64().unwrap() as f32).to_bits();
    for (i, (a, b)) in before.iter().zip(after).enumerate() {
        assert_eq!(
            bits(a),
            bits(b),
            "{} slot {i} changed during recall ({a} to {b})",
            d.slug
        );
    }
    assert_eq!(
        d.load_sound(&saved).unwrap().movement,
        sound.movement,
        "{} movement changed",
        d.slug
    );
}

fn main() {
    let request: Value = serde_json::from_reader(io::stdin()).unwrap();
    let slots = request["stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(resolve)
        .collect::<Vec<_>>();
    for state in request["validate"].as_array().unwrap() {
        check(state);
    }
    println!("{}", Value::Array(slots));
}
