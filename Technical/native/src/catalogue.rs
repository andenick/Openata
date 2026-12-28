//! Resolve the mapping once at discovery time, outside the audio thread.
use super::*;
use ct_core::{HostParam, Source as Modulator};
use serde_json::json;

fn chain_id(src: &str, id: &'static str) -> &'static str {
    match (src, id) {
        ("contour", "match") => "level_match",
        ("contour", "scale") => "dyn_amount",
        ("balm", "depth") => "tame_depth",
        ("balm", "place") => "tame_place",
        ("breadth", "low") => "low_width",
        ("breadth", "mid") => "mid_width",
        ("breadth", "high") => "high_width",
        ("keel", "gain") => "output",
        _ => id,
    }
}
fn bind(p: &mut P, number: Option<u32>, modes: usize, automatable: bool, defaults: Vec<f32>, targets: Vec<Option<(&'static P, bool)>>) {
    p.host = Some(Box::leak(Box::new(HostParam {
        number,
        modes,
        automatable,
        defaults: defaults.leak(),
        targets: targets.leak(),
    })));
}
fn hidden(params: &mut Vec<P>, mut p: P) -> usize {
    let i = params.len();
    bind(&mut p, None, 0, false, vec![], vec![]);
    params.push(p);
    i
}
pub(super) fn build(t: &Value) -> Plan {
    let slug = field(t, "tool");
    let modes = t["shape"] == "modes";
    let chain = t["shape"] == "chain";
    let menu = t["modes"].as_array().unwrap();
    let sources = t["absorbed"].as_array().unwrap_or(menu);
    let mut children: Vec<_> = sources
        .iter()
        .filter_map(|m| {
            let def = &ct_registry::find(m["from"].as_str()?).unwrap().def;
            Some(Source {
                def,
                routes: vec![(usize::MAX, false); def.params.len()],
                enabled: None,
            })
        })
        .collect();
    let mut params = vec![];
    let mut selector = None;
    let mut serial = 1000;
    for (i, slot) in t["slots"].as_array().unwrap().iter().enumerate() {
        let id = field(slot, "id");
        let name = field(slot, "name");
        let mode =
            id == "mode" && i == 8 && (slot["to"].as_object().is_some_and(|o| o.values().any(|v| v == "(mode)")) || slug == "multi-fx");
        let number = if mode {
            990
        } else {
            serial += 10;
            serial - 10
        };
        let mut targets = vec![None; menu.len()];
        for (k, child) in children.iter_mut().enumerate() {
            let m = menu[k.min(menu.len() - 1)]["mode"].as_str().unwrap();
            let index = if chain {
                child.def.params.iter().position(|p| chain_id(child.def.slug, p.id) == id)
            } else if slug == "layer-synth" {
                None
            } else {
                child.def.params.iter().position(|p| slot["to"][m] == p.id)
            };
            if let Some(j) = index {
                if chain && targets.iter().any(Option::is_some) {
                    continue;
                }
                if chain && slug == "utility" && id == "output" && child.def.slug != "keel" {
                    continue;
                }
                let rev = slot["reversed"].as_array().is_some_and(|a| a.iter().any(|v| v == m));
                targets[k] = Some((&child.def.params[j], rev));
                child.routes[j] = (i, rev);
            }
        }
        let first = targets.iter().flatten().next().copied();
        let mut p = if mode {
            selector = Some(i);
            let mut names = menu.iter().map(|m| field(m, "name")).collect::<Vec<_>>();
            names.resize(if names.len() >= 6 { 16 } else { 8 }, "Reserved");
            P::choice(id, name, names.leak(), 0)
        } else if let Some((p, rev)) = first {
            let mut q = *p;
            q.id = id;
            q.name = name;
            if rev || matches!(slot["kind"].as_str(), Some("mixed" | "lists")) {
                q = P::pct(id, name, if rev { 1. - p.to_norm(p.default) } else { p.to_norm(p.default) }).desc(p.desc);
            }
            q.smooth(0.)
        } else {
            match slug {
                "multi-fx" => multi::param(id, name),
                "layer-synth" => layer::param(id, name),
                "fm-bass-drums" => super::fm::param(id, name),
                "sampler" => super::sampler::param(id, name),
                "guitar-fx" => super::guitar::param(id, name),
                _ => play::param(id, name),
            }
        };
        if i >= 8 {
            if mode {
                p.group = "Sound";
            } else if (16..24).contains(&i) && t["kind"] == "instrument" {
                p.group = "Touch";
            } else if matches!(id, "play" | "glide" | "chord" | "chord_spread" | "voicing" | "strum") {
                p.group = "Play";
            } else if p.group.is_empty() {
                p.group = slot["stage"].as_str().map(text).unwrap_or("Sound");
            }
        }
        let defaults = if menu.len() > 1 && !chain && !mode && !(slug == "reverb" && id == "mix") {
            targets
                .iter()
                .map(|target| {
                    target
                        .map(|(p, rev)| {
                            let v = p.to_norm(p.default);
                            if rev { 1. - v } else { v }
                        })
                        .unwrap_or_else(|| p.to_norm(p.default))
                })
                .collect()
        } else {
            vec![]
        };
        if !modes || first.is_none() {
            targets.clear();
        }
        bind(
            &mut p,
            Some(number),
            if mode { menu.len() } else { 0 },
            !mode || t["mode_automation"] != false,
            defaults,
            targets,
        );
        params.push(p);
    }
    for (k, child) in children.iter_mut().enumerate() {
        let group = sources[k]["name"].as_str().map(text).unwrap_or(child.def.name);
        for (j, p) in child.def.params.iter().enumerate() {
            if child.routes[j].0 != usize::MAX {
                continue;
            }
            let mut q = *p;
            q.id = text(format!("{}_{}", child.def.slug, p.id));
            q.name = text(format!("{} · {}", group, p.name));
            q.group = group;
            child.routes[j] = (hidden(&mut params, q.smooth(0.)), false);
        }
        if chain && slug != "guitar-fx" {
            child.enabled = Some(if child.def.slug == "balm" {
                params.iter().position(|p| p.id == "tame").unwrap()
            } else {
                hidden(
                    &mut params,
                    P::toggle(text(format!("{}_on", child.def.slug)), text(format!("{} on", group)), true).group(group),
                )
            });
        }
    }
    Plan {
        slug,
        params: params.leak(),
        sources: children,
        modes,
        chain,
        selector,
    }
}
pub(super) fn bank(plan: &Plan, t: &Value) -> &'static str {
    let mut presets = vec![];
    let mut names = std::collections::HashSet::new();
    for (m, source) in plan.sources.iter().enumerate() {
        for e in source.def.library() {
            let mut knobs: Vec<_> = plan.params.iter().map(|p| p.to_norm(p.default)).collect();
            if let Some(i) = plan.selector {
                knobs[i] = plan.params[i].to_norm(m as f32);
            }
            for (k, s) in plan.sources.iter().enumerate() {
                if let Some(i) = s.enabled {
                    knobs[i] = (m == k) as u8 as f32;
                }
            }
            if plan.slug == "layer-synth" {
                layer::solo(&mut knobs, m);
            }
            for (&v, &(j, rev)) in e.sound.knobs.iter().zip(&source.routes) {
                knobs[j] = if rev { 1. - v } else { v };
            }
            let mut movement = e.sound.movement;
            for route in &mut movement.routes {
                if route.source == Modulator::None {
                    continue;
                }
                let (i, rev) = source.routes[route.param as usize];
                route.param = i as u16;
                if rev {
                    route.depth = -route.depth;
                }
            }
            let mut name = e.name.clone();
            if !names.insert(name.to_lowercase()) {
                name = format!("{} · {}", name, source.def.name);
                names.insert(name.to_lowercase());
            }
            presets.push(json!({"name":name,"desc":e.desc,"group":e.group,"tags":e.tags,"positions":knobs,
                "movement":movement.save(plan.params),"origin":[source.def.slug,e.name]}));
        }
    }
    if plan.sources.is_empty() {
        for (i, m) in t["modes"].as_array().unwrap().iter().enumerate() {
            let mut values = json!({});
            if plan.selector.is_some() {
                values["mode"] = i.into();
            }
            presets.push(json!({"name":m["name"],"group":"Essentials","desc":t["about"],"values":values}));
        }
    }
    static ADDITIONS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../presets.json")).unwrap());
    if let Some(bank) = ADDITIONS[plan.slug].as_array() {
        presets.extend(bank.iter().cloned());
    }
    text(json!({"presets":presets}).to_string())
}
