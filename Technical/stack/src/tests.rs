use super::*;
use ct_core::{Shared, clock::LocalTime};
use ct_test::{CountingAlloc, Rig, allocations, peak};
use ct_ui::{Headless, pos2};
use std::{collections::HashSet, sync::Arc};
#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48000.;

fn single(kind: usize, x: f32, y: f32) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.preset("Blank canvas");
    r.set(&[
        ("a_on", 1.),
        ("a_effect", kind as f32),
        ("a_x", x),
        ("a_y", y),
        ("a_mix", 1.),
    ]);
    r
}
fn impulse(n: usize) -> Vec<f32> {
    let mut x = vec![0.; n];
    x[0] = 0.5;
    x
}
fn diff(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).fold(0f32, |m, (a, b)| m.max((a - b).abs()))
}

#[test]
fn all_permutations_are_reachable_by_one_integer_and_stable_on_restore() {
    let mut seen = HashSet::new();
    let d = &PLUGIN.def;
    assert_eq!(d.clap_id(), "org.openata.fx-stack");
    assert_eq!(d.params.len(), 33);
    for (i, p) in d.params.iter().enumerate() {
        assert_eq!(p.host_id(i), Some(1000 + i as u32 * 10));
    }
    let sh = Shared::new(d.params);
    sh.store_plain(base(2), 3.);
    sh.store_plain(base(2) + 2, 0.5);
    for code in 0..720 {
        let order = decode(code);
        assert!(seen.insert(order));
        assert_eq!(encode(order), code);
        sh.store_plain(ORDER, code as f32);
        let state = d.save(&sh);
        let knobs = d.load_sound(&state).unwrap().knobs;
        assert_eq!(knobs, sh.snapshot());
        assert_eq!(d.params[ORDER].to_plain(knobs[ORDER]) as usize, code);
    }
    let mut bad = d.save(&sh);
    bad["params"]["order"] = serde_json::json!(500000);
    assert_eq!(d.load(&bad).unwrap()[ORDER], 1.);
    bad["plugin"] = "other".into();
    assert!(d.load_sound(&bad).is_err());
    let mut errors = vec![];
    ct_test::settings(&PLUGIN, &mut errors);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn bypass_dry_mix_and_output_gain() {
    let (a, b) = ct_test::music(SR, 0.25, 17);
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.preset("Blank canvas");
    assert_eq!(r.run(&a, &b, None, &[]), (a.clone(), b.clone()));
    r.preset("Studio path").set(&[("mix", 0.)]);
    assert_eq!(r.run(&a, &b, None, &[]), (a.clone(), b));
    r.set(&[("output", -6.)]);
    let y = r.mono(&a);
    // A snapped change after playback starts still ramps for one DSP chunk.
    let target = 10f32.powf(-6. / 20.);
    for (i, (&out, &input)) in y.iter().zip(&a).enumerate() {
        let t = ((i + 1) as f32 / ct_core::CHUNK as f32).min(1.);
        let expected = input * (1. + (target - 1.) * t);
        assert!((out - expected).abs() < 1e-5, "sample {i}: {out} vs {expected}");
    }
    let mut s = single(0, 1., 1.);
    s.set(&[("a_mix", 0.)]);
    assert_eq!(s.mono(&a), a);
}

#[test]
fn repeated_echoes_are_serial_and_keep_independent_delays() {
    let mut r = single(3, 0.5, 0.);
    r.set(&[("b_on", 1.), ("b_effect", 3.), ("b_x", 0.), ("b_y", 0.), ("b_mix", 1.)]);
    assert_eq!(r.engine.tail(), 240.);
    let y = r.mono(&impulse(31000));
    assert_eq!(r.engine.tail(), 9.);
    assert!(peak(&y[..29999]) < 1e-6);
    assert!((y[30000] - 0.5).abs() < 1e-6);
}

#[test]
fn host_or_local_meter_sets_bar_echo_and_pulse() {
    let mut r = single(3, 1., 0.);
    r.transport.bpm = 90.;
    r.transport.beats_per_bar = 3.;
    assert_eq!(r.mono(&impulse(97000))[96000], 0.5);
    let mut r = single(3, 1., 0.);
    r.transport.bpm = 90.;
    r.shared.set_clock(Some(LocalTime {
        bpm: 120.,
        numerator: 7,
        denominator: 8,
    }));
    assert_eq!(r.mono(&impulse(85000))[84000], 0.5);
    let mut r = single(5, 1., 1.);
    r.transport.beats_per_bar = 3.;
    let y = r.mono(&vec![0.2; 73000]);
    assert!(y[36000] < 0.001 && y[72000] > 0.199);
}

#[test]
fn order_is_audible_but_slot_parameters_and_echo_tails_stay_with_the_letter() {
    let x = ct_test::sine(515., 0.45, SR, 0.2);
    let render = |order| {
        let mut r = single(0, 0.85, 1.);
        r.set(&[
            ("b_on", 1.),
            ("b_mix", 1.),
            ("b_effect", 1.),
            ("b_x", 0.32),
            ("order", order),
        ]);
        r.mono(&x)
    };
    assert!(diff(&render(0.), &render(120.)) > 0.02);
    let mut r = single(3, 0.5, 0.);
    r.mono(&impulse(8000));
    r.set(&[("order", 120.)]);
    let y = r.mono(&vec![0.; 17000]);
    assert_eq!(y[16000], 0.5);
    r.engine.reset();
    assert_eq!(peak(&r.mono(&vec![0.; 25000])), 0.);
}

#[test]
fn all_effects_both_controls_and_all_slot_blends_change_audio() {
    let (l, r) = ct_test::music(SR, 0.9, 8);
    let render = |kind, x, y| {
        let mut s = single(kind, x, y);
        let waves = s.run(&l, &r, None, &[]);
        assert!(waves.0.iter().chain(&waves.1).all(|v| v.is_finite()));
        waves.0
    };
    for (kind, name) in FX.iter().enumerate() {
        let normal = render(kind, 0.2, 0.23);
        assert!(diff(&normal, &l) > 1e-4, "{name} idle");
        assert!(diff(&normal, &render(kind, 0.65, 0.23)) > 1e-4, "{name} x");
        assert!(diff(&normal, &render(kind, 0.2, 0.8)) > 1e-4, "{name} y");
    }
    let reference = Rig::new(&PLUGIN.def, SR).run(&l, &r, None, &[]).0;
    for i in 0..N {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.shared.store_plain(i, 0.);
        let mut bypassed = Rig::new(&PLUGIN.def, SR);
        bypassed.shared.store_plain(base(i) + 1, 0.);
        let a = rig.run(&l, &r, None, &[]).0;
        assert_eq!(a, bypassed.run(&l, &r, None, &[]).0);
        assert!(diff(&a, &reference) > 1e-5, "{}", SLOT[i]);
    }
}

#[test]
fn processing_does_not_allocate_even_while_switching() {
    let mut rig = Rig::new(&PLUGIN.def, SR);
    let mut out = Vec::with_capacity(8192);
    for k in 0..300 {
        if k % 11 == 0 {
            rig.shared.store_plain(ORDER, ((k * 37) % 720) as f32);
        }
        if k % 17 == 0 {
            rig.shared.store_plain(base(k % N), (k % FX.len()) as f32);
        }
        let mut l = [0.13; 127];
        let mut r = [-0.09; 127];
        let n = allocations();
        rig.engine.process(&mut l, &mut r, None, &[], rig.transport, &mut out);
        assert_eq!(allocations(), n);
        assert!(l.iter().chain(&r).all(|v| v.is_finite()));
    }
}

#[test]
fn compact_editor_reorders_bypasses_and_edits_the_moved_slot() {
    let shared = Arc::new(Shared::new(PLUGIN.def.params));
    let mut ui = Headless::new(&PLUGIN, shared.clone(), true, 1.);
    ui.frame(vec![]);
    assert_eq!(ui.editor.size(), ct_ui::vec2(768., 438.));
    ui.click(pos2(86., 93.));
    assert_eq!(shared.plain(ORDER), 120.);
    assert_eq!(shared.plain(base(0)), 0.);
    ui.click(pos2(126., 125.));
    assert_eq!(shared.plain(base(0) + 1), 0.);
    assert_eq!(shared.plain(base(1) + 1), 1.);
    let was = shared.plain(base(0) + 2);
    ui.drag(pos2(361., 125.), pos2(361., 95.), Default::default());
    assert!(shared.plain(base(0) + 2) > was);
}

#[test]
fn all_presets_and_repeated_effects_are_finite_across_rates() {
    let (bank, errors) = PLUGIN.def.read_library();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(bank.len(), PRESETS.len());
    for sr in [44100., 48000., 96000., 192000.] {
        let mut r = Rig::new(&PLUGIN.def, sr);
        r.block = 127;
        let (a, b) = ct_test::music(sr, 0.33, 19);
        for preset in &bank {
            r.engine.reset();
            r.preset(&preset.name);
            let (l, r) = r.run(&a, &b, None, &[]);
            assert!(l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 1.201));
            assert!(peak(&l) > 0.01 && peak(&r) > 0.01);
        }
        for k in 0..FX.len() {
            r.engine.reset();
            for s in 0..N {
                let i = base(s);
                r.shared.store_plain(s, 1.);
                r.shared.store_plain(i, k as f32);
                r.shared.store_plain(i + 1, 1.);
                r.shared.store_plain(i + 2, 0.95);
                r.shared.store_plain(i + 3, 1.);
            }
            let (l, r) = r.run(&a, &b, None, &[]);
            assert!(
                l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 1.201),
                "{}",
                FX[k]
            );
        }
    }
}

#[test]
fn switching_bypass_and_type_clears_delayed_audio() {
    let mut r = single(3, 0.5, 1.);
    r.mono(&impulse(1000));
    r.shared.store_plain(base(0) + 1, 0.);
    r.mono(&vec![0.; 2000]);
    r.shared.store_plain(base(0) + 1, 1.);
    assert_eq!(peak(&r.mono(&vec![0.; 26000])), 0.);
    r.mono(&impulse(1000));
    r.shared.store_plain(base(0), 1.);
    r.mono(&vec![0.; 2000]);
    r.shared.store_plain(base(0), 3.);
    assert_eq!(peak(&r.mono(&vec![0.; 26000])), 0.);
}

#[test]
fn transitions_avoid_abrupt_gain_jumps() {
    let mut r = single(0, 0.9, 0.75);
    let _ = r.mono(&vec![0.25; 1600]);
    for &(id, v) in &[
        ("a_effect", 7.),
        ("a_on", 0.),
        ("a_on", 1.),
        ("order", 235.),
        ("a_effect", 1.),
    ] {
        let input = [0.25; 2048];
        r.shared.store_plain(r.shared.index_of(id).unwrap(), v);
        let out = r.mono(&input);
        let jump = out.windows(2).map(|p| (p[1] - p[0]).abs()).fold(0f32, f32::max);
        assert!(jump < 0.005, "{id}: {jump}");
    }
}

#[test]
fn effect_menu_can_repeat_the_next_effect_without_replacing_its_controls() {
    let shared = Arc::new(Shared::new(PLUGIN.def.params));
    let mut ui = Headless::new(&PLUGIN, shared.clone(), true, 1.);
    ui.frame(vec![]);
    let before = shared.snapshot();
    ui.click(pos2(212., 93.));
    ui.click(pos2(212., 284.));
    assert_eq!(shared.plain(base(0)), 7.);
    for (i, v) in before.iter().enumerate() {
        if i != base(0) {
            assert_eq!(shared.norm(i), *v);
        }
    }
}
