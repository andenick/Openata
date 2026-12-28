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
    assert_eq!(ui.editor.size(), ct_ui::vec2(768., 700.));
    ui.click(pos2(725., 23.));
    assert!(ui.editor.prefs.rack.classic);
    ui.click(pos2(86., 125.));
    assert_eq!(shared.plain(ORDER), 120.);
    assert_eq!(shared.plain(base(0)), 0.);
    ui.click(pos2(126., 191.));
    assert_eq!(shared.plain(base(0) + 1), 0.);
    assert_eq!(shared.plain(base(1) + 1), 1.);
    let was = shared.plain(base(0) + 2);
    ui.drag(pos2(361., 191.), pos2(361., 161.), Default::default());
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
    ui.click(pos2(126., 94.));
    ui.click(pos2(166., 365.));
    assert_eq!(shared.plain(base(0)), 7.);
    for (i, v) in before.iter().enumerate() {
        if i != base(0) {
            assert_eq!(shared.norm(i), *v);
        }
    }
}

fn board() -> (Headless, Arc<Shared>) {
    let sh = Arc::new(Shared::new(PLUGIN.def.params));
    let mut ui = Headless::new(&PLUGIN, sh.clone(), true, 1.);
    ui.frame(vec![]);
    (ui, sh)
}

#[test]
fn pad_play_preserves_the_studio_path_except_for_the_six_blends() {
    let mut r = Rig::new(&PLUGIN.def, SR);
    r.preset("Studio path");
    let before = r.shared.snapshot();
    r.preset("Pad play");
    assert_eq!(&r.shared.snapshot()[..6], &[0.1; 6]);
    assert_eq!(before[6..], r.shared.snapshot()[6..]);
}

#[test]
fn rack_edits_every_knob_and_footswitch_by_letter_and_reports_gestures() {
    use ct_core::Edit;
    let (mut ui, sh) = board();
    for row in 0..N {
        let y = 94. + row as f32 * 96.33;
        let button = pos2(664., y);
        ui.click(button);
        assert_eq!(sh.plain(base(row) + 1), 0.);
        while sh.edits.pop().is_some() {}
        // Even an off pedal remains editable.
        for (x, i) in [(379., base(row) + 2), (477., base(row) + 3), (575., row)] {
            let before = sh.snapshot();
            ui.drag(pos2(x, y), pos2(x, y - 20.), Default::default());
            let after = sh.snapshot();
            assert!(after[i] > before[i], "slot {row}, parameter {i}");
            assert_eq!(after.iter().zip(before.iter()).filter(|(a, b)| a != b).count(), 1);
            let mut edits = vec![];
            while let Some(e) = sh.edits.pop() {
                edits.push(e);
            }
            assert_eq!(edits.first(), Some(&Edit::Begin(i as u16)));
            assert_eq!(edits.last(), Some(&Edit::End(i as u16)));
            assert!(
                edits[1..edits.len() - 1]
                    .iter()
                    .all(|e| matches!(e,Edit::Set(k,_) if *k==i as u16))
            );
            assert!(!sh.is_held(i));
            sh.undo().unwrap();
            assert_eq!(sh.snapshot(), before);
        }
        sh.undo().unwrap();
        assert_eq!(sh.plain(base(row) + 1), 1.);
    }
    for (x, i) in [(295., MIX), (448., OUTPUT)] {
        let before = sh.norm(i);
        ui.drag(pos2(x, 650.), pos2(x, 675.), Default::default());
        assert!(sh.norm(i) < before);
        sh.undo().unwrap();
    }
}

#[test]
fn grip_drop_is_one_undoable_order_gesture_and_keeps_wet_and_ab_identity() {
    use ct_core::Edit;
    let (mut ui, sh) = board();
    let preset = PLUGIN.def.library().iter().find(|p| p.name == "Two clocks").unwrap();
    sh.apply_sound("Two clocks", &preset.sound, Some("Two clocks"));
    sh.toggle_ab();
    ui.frame(vec![]);
    let before = sh.snapshot();
    ui.drag(pos2(22., 383.), pos2(22., 287.), Default::default());
    assert_eq!(sh.plain(ORDER), 6.);
    let events: Vec<_> = std::iter::from_fn(|| sh.edits.pop()).collect();
    assert_eq!(events, vec![Edit::Begin(8), Edit::Set(8, sh.norm(8)), Edit::End(8)]);
    let after = sh.snapshot();
    assert_eq!(sh.undo().as_deref(), Some("Move effect"));
    assert_eq!(sh.snapshot(), before);
    sh.redo();
    assert_eq!(sh.snapshot(), after);
    ui.frame(vec![]);
    ui.drag(pos2(575., 287.), pos2(575., 252.), Default::default());
    assert!(sh.norm(3) > after[3]);
    assert_eq!(sh.norm(2), after[2]);
    sh.toggle_ab();
    assert_eq!(sh.snapshot(), before);
}

fn press(at: ct_ui::Pos2, pressed: bool) -> ct_ui::egui::Event {
    ct_ui::egui::Event::PointerButton {
        pos: at,
        button: ct_ui::egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}
fn key(key: ct_ui::egui::Key) -> ct_ui::egui::Event {
    ct_ui::egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }
}

#[test]
fn drag_preview_can_cancel_and_cannot_override_a_host_update() {
    use ct_ui::egui::{Event, Key};
    let (mut ui, sh) = board();
    let a = pos2(20., 94.);
    let b = pos2(20., 540.);
    for event in [Some(key(Key::Escape)), Some(Event::WindowFocused(false)), None] {
        sh.store_plain(ORDER, 0.);
        ui.frame(vec![Event::PointerMoved(a)]);
        ui.frame(vec![press(a, true)]);
        ui.frame(vec![Event::PointerMoved(b)]);
        assert_eq!(sh.plain(ORDER), 0.);
        let expected = if let Some(event) = event {
            ui.frame(vec![event]);
            0.
        } else {
            sh.store_plain(ORDER, 120.);
            ui.frame(vec![]);
            120.
        };
        ui.frame(vec![press(b, false)]);
        assert_eq!(sh.plain(ORDER), expected);
        assert!(sh.edits.is_empty());
    }
}

#[test]
fn arrow_grip_keyboard_and_classic_share_one_order() {
    let (mut ui, sh) = board();
    ui.click(pos2(22., 126.));
    assert_eq!(sh.plain(ORDER), 120.);
    ui.click(pos2(22., 190.));
    ui.frame(vec![key(ct_ui::egui::Key::ArrowUp)]);
    assert_eq!(sh.plain(ORDER), 0.);
    ui.click(pos2(725., 23.));
    assert!(ui.editor.prefs.rack.classic);
    ui.click(pos2(86., 125.));
    assert_eq!(sh.plain(ORDER), 120.);
    ui.click(pos2(674., 23.));
    assert!(!ui.editor.prefs.rack.classic);
    assert_eq!(sh.plain(ORDER), 120.);
    sh.undo().unwrap();
    assert_eq!(sh.plain(ORDER), 0.);
}

#[test]
fn view_zoom_and_rejected_resize_never_edit_sound_or_project() {
    let (mut ui, sh) = board();
    let old = PLUGIN.def.project_state(&sh);
    let first = ui.editor.size();
    ui.editor.request_size(1.25, true);
    assert_eq!(ui.editor.size(), first);
    assert_eq!(ui.editor.resize_to, Some(ct_ui::vec2(1325., 1105.)));
    ui.editor.acknowledge_resize(false);
    assert_eq!(ui.editor.size(), first);
    assert_eq!(ui.editor.prefs.zoom, 1.);
    ui.editor.request_size(1., true);
    ui.editor.acknowledge_resize(true);
    assert_eq!(ui.editor.size(), ct_ui::vec2(1060., 884.));
    ui.frame(vec![]);
    ui.click(pos2(1012., 29.));
    assert!(ui.editor.prefs.rack.classic);
    assert_eq!(ui.editor.size(), ct_ui::vec2(1060., 884.));
    ui.editor.set_moving(true);
    ui.frame(vec![]);
    ui.editor.set_moving(false);
    assert!(ui.editor.prefs.rack.classic);
    assert_eq!(PLUGIN.def.project_state(&sh), old);
    assert!(!sh.can_undo() && sh.edits.is_empty());
}

#[test]
fn audio_is_identical_with_either_layout_or_editor_closed() {
    for rate in [44100., 48000., 96000.] {
        let (a, b) = ct_test::music(rate, 0.56, 4);
        let mut r = Rig::new(&PLUGIN.def, rate);
        r.preset("Two clocks");
        let mut ui = Headless::new(&PLUGIN, r.shared.clone(), false, 1.);
        for n in [64, 256, 1024, 127] {
            let mut render = |display: Option<bool>| {
                r.engine.reset();
                r.block = n;
                r.transport.beat = 0.;
                let (mut left, mut right) = (vec![], vec![]);
                for (x, y) in a.chunks(4067).zip(b.chunks(4067)) {
                    let (l, rr) = r.run(x, y, None, &[]);
                    left.extend(l);
                    right.extend(rr);
                    if let Some(classic) = display {
                        if ui.editor.prefs.rack.classic != classic {
                            ui.click(pos2(if classic { 725. } else { 674. }, 23.));
                        }
                        ui.frame(vec![]);
                        assert_eq!(ui.editor.prefs.rack.classic, classic);
                    }
                }
                (left, right)
            };
            let reference = render(None);
            assert!(render(Some(false)) == reference, "rack {rate}/{n}");
            assert!(render(Some(true)) == reference, "classic {rate}/{n}");
        }
    }
}

#[test]
fn short_view_scrolls_pedals_with_fixed_master_controls() {
    use ct_ui::egui::{Event, MouseWheelUnit};
    let sh = Arc::new(Shared::new(PLUGIN.def.params));
    let mut prefs = ct_ui::Prefs::default();
    prefs.rack.short = true;
    let mut ui = Headless::with_prefs(&PLUGIN, sh.clone(), prefs, 1.);
    ui.frame(vec![]);
    assert_eq!(ui.editor.size(), ct_ui::vec2(768., 510.));
    let scroll = Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        source: ct_ui::egui::MouseWheelSource::Unknown,
        phase: ct_ui::egui::TouchPhase::Move,
        delta: ct_ui::vec2(0., -380.),
        modifiers: Default::default(),
    };
    ui.frame(vec![Event::PointerMoved(pos2(170., 220.)), scroll]);
    for _ in 0..40 {
        ui.frame(vec![]);
    }
    ui.click(pos2(652., 386.));
    assert_eq!(sh.plain(base(5) + 1), 0.);
    assert_eq!(sh.plain(base(3) + 1), 1.);
    ui.drag(pos2(302., 456.), pos2(302., 493.), Default::default());
    assert!(sh.norm(MIX) < 0.99);
}

#[test]
fn movement_returns_keyboard_focus_to_the_edited_knob() {
    let (mut ui, sh) = board();
    ui.drag(pos2(378., 94.), pos2(378., 84.), Default::default());
    let start = sh.norm(base(0) + 2);
    ui.editor.set_moving(true);
    ui.frame(vec![]);
    ui.editor.set_moving(false);
    ui.frame(vec![]);
    ui.frame(vec![key(ct_ui::egui::Key::ArrowUp)]);
    assert!(sh.norm(base(0) + 2) > start);
}

#[test]
fn staged_automation_does_not_change_which_repeated_effect_is_edited() {
    let (mut ui, sh) = board();
    sh.store_plain(base(0), 3.);
    sh.store_plain(base(1), 3.);
    sh.store_plain(ORDER, 120.);
    ui.frame(vec![]);
    let a = sh.norm(base(0) + 2);
    let b = sh.norm(base(1) + 2);
    ui.drag(pos2(378., 94.), pos2(378., 68.), Default::default());
    assert_eq!(sh.norm(base(0) + 2), a);
    assert!(sh.norm(base(1) + 2) > b);
    // Changing slot A externally while B has focus is visible on the next frame.
    sh.store_plain(base(0), 5.);
    ui.frame(vec![]);
    ui.frame(vec![key(ct_ui::egui::Key::ArrowDown)]);
    assert_eq!(sh.norm(base(0) + 2), a);
    assert_eq!(sh.plain(base(1)), 3.);
    assert_eq!(sh.plain(base(0)), 5.);
}
