use super::*;
use ct_core::{Engine, Note, Shared, Sound, Timed, Transport};
use std::{collections::HashSet, sync::Arc};

#[test]
fn catalogue_matches_map_and_every_source_control_is_addressable() {
    let doc: Value = serde_json::from_str(include_str!("../../docs/tools.json")).unwrap();
    let mut originals = HashSet::new();
    let mut controls = 0;
    let mut presets = 0;
    for ((plan, plugin), t) in CATALOGUE.0.iter().zip(plugins()).zip(doc["tools"].as_array().unwrap()) {
        let d = &plugin.def;
        assert_eq!(d.clap_id(), t["id"]);
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        let slots = t["slots"].as_array().unwrap();
        for (i, p) in d.params.iter().enumerate() {
            assert!(names.insert(p.id), "{} {}", d.slug, p.id);
            assert!(p.to_norm(p.default).is_finite(), "{} {}", d.slug, p.id);
            if i < slots.len() {
                assert_eq!(p.id, slots[i]["id"]);
                assert!(ids.insert(p.host_id(i).unwrap()));
                if p.is_selector() {
                    assert_eq!(i, 8);
                    assert_eq!(p.host_id(i), Some(990));
                }
            } else {
                assert_eq!(p.host_id(i), None);
            }
        }
        let (bank, bad) = d.read_library();
        assert!(bad.is_empty(), "{} {bad:?}", d.slug);
        assert!(!bank.is_empty());
        for s in &plan.sources {
            assert!(originals.insert(s.def.slug));
            controls += s.def.params.len();
            presets += s.def.library().len();
            let mut dest = HashSet::new();
            for &(j, _) in &s.routes {
                assert!(j < d.params.len() && dest.insert(j), "{} {}", d.slug, j);
            }
        }
    }
    assert_eq!(plugins().len(), 54);
    assert_eq!(originals.len(), 70);
    assert_eq!(controls, 1573);
    assert_eq!(presets, 2277);
}
fn get(slug: &str) -> &'static PluginDef {
    &plugins().iter().find(|p| p.def.slug == slug).unwrap().def
}
#[test]
fn modes_save_independently_and_reverb_shares_mix() {
    for slug in ["synth", "ducker", "reverb", "sampler", "multi-fx"] {
        let d = get(slug);
        let sh = Shared::new(d.params);
        let p = usize::from(d.params[0].id == "mix");
        sh.store_norm(p, 0.31);
        sh.checkpoint("Mode");
        sh.store_plain(8, 1.);
        sh.store_norm(p, 0.82);
        sh.store_plain(8, 7.);
        if slug != "multi-fx" {
            assert_eq!(sh.mode(), 1);
        } else {
            sh.store_plain(8, 1.);
        }
        let state = d.save(&sh);
        let fresh = Shared::new(d.params);
        fresh.restore(&d.load(&state).unwrap());
        assert_eq!(fresh.snapshot(), sh.snapshot());
        fresh.store_plain(8, 0.);
        assert_eq!(fresh.norm(p), 0.31);
        assert!(sh.undo().is_some());
        assert_eq!(sh.mode(), 0);
        assert!(sh.redo().is_some());
        assert_eq!(sh.mode(), 1);
        if slug == "reverb" {
            let i = sh.index_of("mix").unwrap();
            sh.store_norm(i, 1.);
            sh.store_plain(8, 2.);
            assert_eq!(sh.norm(i), 1.);
        }
    }
}
#[test]
fn capture_never_rearms_on_load() {
    for d in [get("meter"), &ct_registry::find("yardstick").unwrap().def] {
        let sh = Shared::new(d.params);
        if d.slug == "meter" {
            sh.store_plain(8, 1.);
        }
        let i = d.params.iter().position(|s| s.transient).unwrap();
        sh.store_plain(i, 1.);
        let v = d.save(&sh);
        assert_eq!(sh.plain(i), 1.);
        let restore = Shared::new(d.params);
        restore.restore(&d.load(&v).unwrap());
        assert_eq!(restore.plain(i), 0.);
    }
}
fn render(d: &'static PluginDef, sound: &Sound, n: usize) -> (Vec<f32>, usize) {
    let sh = Arc::new(Shared::new(d.params));
    sh.apply_sound("test", sound, None);
    let mut e = Engine::new(d, sh.clone());
    e.prepare(48000.);
    let mut l = vec![0.; n];
    if d.kind == Kind::Effect {
        for (i, x) in l.iter_mut().enumerate() {
            *x = 0.15 * (i as f32 * 0.115).sin() + if i % 509 == 0 { 0.31 } else { 0. };
        }
    }
    let mut r = l.iter().map(|x| x * 0.57).collect::<Vec<_>>();
    let side = vec![0.18; n];
    let notes = [
        Timed {
            at: 0,
            note: Note::On { key: 60, ch: 1, vel: 0.78 },
        },
        Timed {
            at: 97,
            note: Note::On { key: 36, ch: 2, vel: 0.5 },
        },
        Timed {
            at: 340,
            note: Note::Pressure {
                key: Some(60),
                ch: 1,
                v: 0.4,
            },
        },
        Timed {
            at: (n - 320) as u32,
            note: Note::AllOff,
        },
    ];
    e.process(
        &mut l,
        &mut r,
        d.sidechain.then_some((&side, &side)),
        &notes,
        Transport {
            playing: true,
            ..Default::default()
        },
        &mut vec![],
    );
    assert_eq!(sh.viz.faults.load(std::sync::atomic::Ordering::Relaxed), 0, "{}", d.slug);
    l.extend(r);
    assert!(l.iter().all(|v| v.is_finite()));
    (l, e.latency())
}
#[test]
fn render_every_mode_and_reopen_every_preset() {
    for p in plugins() {
        let d = &p.def;
        let sh = Shared::new(d.params);
        for preset in d.library() {
            sh.apply_sound("Select", &preset.sound, None);
            let state = d.save(&sh);
            let new = Shared::new(d.params);
            new.apply_sound("Load", &d.load_sound(&state).unwrap(), None);
            assert_eq!(d.save(&new), state, "{} {}", d.slug, preset.name);
        }
        for m in 0..d
            .params
            .iter()
            .find_map(|p| p.host.filter(|h| h.modes > 0).map(|h| h.modes))
            .unwrap_or(1)
        {
            let state = Shared::new(d.params);
            if d.params[8].is_selector() {
                state.store_plain(8, m as f32);
            }
            let (out, _) = render(d, &state.sound(), 16384);
            if d.kind == Kind::Instrument {
                assert!(out.iter().any(|v| v.abs() > 1e-6), "{} mode {m} silent", d.slug);
            }
        }
    }
}

/// Compares both channels of the converted bank to the original implementation.
/// Run separately so normal unit tests stay fast.
#[test]
#[ignore]
fn compare_source_audio() {
    let mut count = 0;
    let mut bad = vec![];
    let mut peak = 0f32;
    for (plan, plugin) in CATALOGUE.0.iter().zip(plugins()) {
        let d = &plugin.def;
        let bank: Value = serde_json::from_str(d.bank).unwrap();
        for p in bank["presets"].as_array().unwrap() {
            let Some(src) = p["origin"][0].as_str() else {
                continue;
            };
            let a = plan.sources.iter().find(|s| s.def.slug == src).unwrap().def;
            let old = a.library().iter().find(|e| e.name == p["origin"][1]).unwrap();
            let new = d.library().iter().find(|e| e.name == p["name"]).unwrap();
            let (x, old_wait) = render(a, &old.sound, 4096);
            let (y, new_wait) = render(d, &new.sound, 4096);
            let delta = x.iter().zip(y).fold(0f32, |acc, (x, y)| acc.max((x - y).abs()));
            peak = peak.max(delta);
            if delta > 1e-5 || old_wait != new_wait {
                eprintln!("MISS {} {src} {} err={delta:.6} latency={old_wait}/{new_wait}", d.slug, old.name);
                bad.push(old.name.clone());
            }
            count += 1;
        }
        eprintln!("{}  {count} checked, {} outside tolerance", d.slug, bad.len());
    }
    eprintln!("Peak absolute difference {peak}");
    assert_eq!(count, 2277);
    assert!(bad.is_empty());
}

#[test]
fn sixty_additional_sounds_have_audible_output() {
    let bank: Value = serde_json::from_str(include_str!("../presets.json")).unwrap();
    let mut count = 0;
    for (slug, entries) in bank.as_object().unwrap() {
        let d = get(slug);
        for p in entries.as_array().unwrap() {
            let e = d.library().iter().find(|e| e.name == p["name"]).unwrap();
            let (x, _) = render(d, &e.sound, 24000);
            let peak = x.iter().map(|x| x.abs()).fold(0., f32::max);
            assert!(peak > 0.00001 && peak < 4., "{} {} peak={peak}", slug, e.name);
            count += 1;
        }
    }
    assert_eq!(count, 60);
}
#[test]
fn host_automation_ids_and_menu_lengths_are_frozen() {
    let file: Value = serde_json::from_str(include_str!("../ids.lock")).unwrap();
    for (p, t) in plugins().iter().zip(file["tools"].as_array().unwrap()) {
        assert_eq!(t["id"], p.def.clap_id());
        for (i, s) in t["slots"].as_array().unwrap().iter().enumerate() {
            let p = &p.def.params[i];
            assert_eq!(p.id, s["id"]);
            assert_eq!(p.name, s["name"]);
            assert_eq!(p.host_id(i), s["number"].as_u64().map(|k| k as u32));
            assert_eq!(p.steps().map(|n| n + 1), s["entries"].as_u64().map(|n| n as u32));
        }
    }
}

#[global_allocator]
static COUNT: ct_test::CountingAlloc = ct_test::CountingAlloc;

#[test]
fn held_keys_across_all_mode_transitions_do_not_allocate() {
    for p in plugins() {
        let d = &p.def;
        let state = Arc::new(Shared::new(d.params));
        let mut engine = Engine::new(d, state.clone());
        engine.prepare(48000.);
        let modes = d
            .params
            .iter()
            .find_map(|p| p.host.filter(|h| h.modes > 0).map(|h| h.modes))
            .unwrap_or(1);
        let mut out = Vec::with_capacity(1024);
        let mut block = |notes: &[Timed]| {
            let mut l = [0.02; 2048];
            let mut r = [0.015; 2048];
            let before = ct_test::allocations();
            engine.process(&mut l, &mut r, None, notes, Transport::default(), &mut out);
            let after = ct_test::allocations();
            assert_eq!(after, before, "{} mode {}", d.slug, state.mode());
            assert!(l.iter().chain(&r).all(|x| x.is_finite()));
            assert_eq!(state.viz.faults.load(std::sync::atomic::Ordering::Relaxed), 0, "{}", d.slug);
            out.clear();
        };
        for a in 0..modes {
            if modes > 1 {
                state.store_plain(8, a as f32);
            }
            block(&[
                Timed {
                    at: 11,
                    note: Note::On { key: 60, ch: 1, vel: 0.8 },
                },
                Timed {
                    at: 40,
                    note: Note::On { key: 64, ch: 2, vel: 0.7 },
                },
                Timed {
                    at: 94,
                    note: Note::Pressure {
                        key: Some(60),
                        ch: 1,
                        v: 0.55,
                    },
                },
                Timed {
                    at: 110,
                    note: Note::Timbre {
                        key: Some(64),
                        ch: 2,
                        v: 0.5,
                    },
                },
            ]);
            for b in 0..modes {
                if a != b {
                    state.store_plain(8, b as f32);
                    block(&[]);
                    state.store_plain(8, a as f32);
                    block(&[]);
                }
            }
            block(&[Timed {
                at: 91,
                note: Note::AllOff,
            }]);
            assert!(!state.viz.key_down(60) && !state.viz.key_down(64));
        }
    }
}
