use crate::*;
use std::sync::Arc;

params! {
    GAIN = P::db("gain", "Gain", -60.0, 12.0, 0.0);
    FREQ = P::hz("freq", "Freq", 20.0, 20_000.0, 1000.0);
    TIME = P::skew("time", "Time", 0.0, 10.0, 1.0, 1.0).unit(Unit::Sec);
    MODE = P::choice("mode", "Mode", &["A", "B", "C"], 1);
    ON = P::toggle("on", "On", true);
    OCT = P::int("oct", "Octave", -3, 3, 0);
    PAN = P::lin("pan", "Pan", -1.0, 1.0, 0.0).unit(Unit::Pan);
    MIX = P::pct("mix", "Mix", 0.5);
}

struct Gain {
    seen: Vec<(usize, Note)>,
}
impl Processor for Gain {
    fn prepare(&mut self, _: f32) {}
    fn reset(&mut self) {}
    fn process(&mut self, ctx: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        assert!(ctx.n <= CHUNK && l.len() == ctx.n);
        for n in ctx.notes {
            self.seen.push((ctx.n, *n));
            ctx.midi_out.push(Timed { at: 0, note: *n });
        }
        let mut g = ctx.ramp_db(GAIN);
        for (l, r) in l.iter_mut().zip(r) {
            let g = g.tick();
            *l *= g;
            *r *= g;
        }
    }
}
static DEF: PluginDef = PluginDef {
    slug: "t",
    name: "T",
    kind: Kind::Effect,
    family: Family::Utility,
    tagline: "",
    guide: "",
    params: PARAMS,
    presets: &[Preset { name: "p", desc: "", values: &[("gain", -6.0)] }],
    bank: r#"{"presets": [
        {"name": "Second", "group": "Moving", "desc": "Sweeps", "values": {"mode": "A", "freq": 500, "on": false, "mix": 0.3, "pan": -0.5, "gain": "-6 dB"},
         "movement": {"lfo1": {"shape": "Triangle", "length": "2 bars"}, "routes": [{"from": "lfo1", "to": "freq", "depth": 0.3}]}},
        {"name": "Broken", "group": "Moving", "desc": "x", "values": {"freq": 900000}},
        {"name": "Thirty", "group": "Moving", "desc": "x", "values": {"mix": 30}}]}"#,
    meters: &[],
    sidechain: false,
    new: || Box::new(Gain { seen: vec![] }),
};

#[test]
fn norm_plain_round_trip_and_parse() {
    for s in PARAMS {
        for k in 0..=20 {
            let p = s.to_plain(k as f32 / 20.0);
            assert!((s.to_plain(s.to_norm(p)) - p).abs() <= 1e-3 * (1.0 + p.abs()), "{} {p}", s.id);
            let q = s.parse(&s.format(p)).unwrap_or_else(|| panic!("{} cannot parse {}", s.id, s.format(p)));
            assert!((q - p).abs() <= 0.011 * p.abs().max(1.0), "{}: {p} -> {} -> {q}", s.id, s.format(p));
        }
    }
    assert!((PARAMS[TIME].to_plain(0.5) - 1.0).abs() < 1e-3);
    assert_eq!(PARAMS[FREQ].to_plain(f32::NAN), PARAMS[FREQ].default);
}

/// What a value looks like must not change when a host reads its own text back.
#[test]
fn shown_values_read_back_the_same() {
    static MORE: &[ParamSpec] = &[
        P::ms("a", "A", 0.05, 20_000.0, 1.0),
        P::skew("b", "B", 0.0, 8000.0, 600.0, 10.0).unit(Unit::Ms),
        P::hz("c", "C", 0.01, 20_000.0, 1.0),
        P::skew("d", "D", 0.0005, 40.0, 1.0, 1.0).unit(Unit::Sec),
        P::lin("e", "E", -24.0, 24.0, 0.0).unit(Unit::Semi),
        P::log("f", "F", 1.0, 200.0, 4.0).unit(Unit::Ratio),
        P::lin("g", "G", -200.0, 200.0, 0.0),
        P::lin("h", "H", 0.0, 1.0, 0.1).unit(Unit::Semi),
    ];
    for s in PARAMS.iter().chain(MORE) {
        for k in 0..=20_000 {
            let text = s.format(s.to_plain(k as f32 / 20_000.0));
            for p in [s.parse(&text), s.parse_strict(&text).ok()] {
                let p = p.unwrap_or_else(|| panic!("{} cannot read {text}", s.id));
                assert_eq!(s.format(s.to_plain(s.to_norm(p))), text, "{}", s.id);
            }
        }
    }
    let ms = P::ms("a", "A", 1.0, 5000.0, 1.0);
    assert_eq!([9.996, 99.96, 999.6].map(|v| ms.format(v)), ["10.0 ms", "100 ms", "1.00 s"]);
}

#[test]
fn values_are_read_the_way_people_type_them() {
    let read = |i: usize, t: &str| PARAMS[i].parse(t).unwrap_or_else(|| panic!("cannot read {t}"));
    for t in ["2k", "2 K", "2 kHz", "2000", "2,000.0 hz", "2.000,0", "2,0k"] {
        assert_eq!(read(FREQ, t), 2000.0, "{t}");
    }
    assert!((read(FREQ, "a3") - 440.0).abs() < 0.01 && (read(FREQ, "Bb2") - 233.08).abs() < 0.01 && read(FREQ, "c-2") == 20.0);
    for t in ["1,5", "1.5 s", "1500ms", "1,5 sec"] {
        assert_eq!(read(TIME, t), 1.5, "{t}");
    }
    for t in ["-6", "\u{2212}6 dB", "-6,0db"] {
        assert_eq!(read(GAIN, t), -6.0, "{t}");
    }
    for t in ["25 L", "25l", "L25", "-25", "25 left"] {
        assert_eq!(read(PAN, t), -0.5, "{t}");
    }
    assert_eq!((read(PAN, "C"), read(PAN, "12,5 r"), read(MIX, "50"), read(MIX, "12,5 %")), (0.0, 0.25, 0.5, 0.125));
    let root = P::choice("root", "Root", &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"], 0);
    for (t, k) in [("c#", 1.0), ("Db", 1.0), ("e♭", 3.0), ("B", 11.0), ("G♯", 8.0)] {
        assert_eq!((root.parse(t), root.parse_strict(t).ok()), (Some(k), Some(k)), "{t}");
    }
    let key = P::int("lowest", "Lowest note", 24, 84, 45);
    assert_eq!((key.parse("C3"), key.parse("47"), key.parse("C7")), (Some(60.0), Some(47.0), None));
    let sync = P::sync("rate", "Rate", 0);
    assert_eq!(sync.parse(" 1 BAR"), sync.parse("1bar"));
    assert_eq!((PARAMS[GAIN].parse("loud"), PARAMS[FREQ].parse(""), PARAMS[OCT].parse("C3")), (None, None, None));
}

#[test]
fn engine_splits_at_notes_and_ramps_without_steps() {
    let sh = Arc::new(Shared::new(PARAMS));
    let mut e = Engine::new(&DEF, sh.clone());
    e.prepare(48_000.0);
    let (mut l, mut r) = (vec![1.0; 256], vec![1.0; 256]);
    let on = Note::On { key: 60, vel: 1.0, ch: 0 };
    let mut out = Vec::with_capacity(16);
    e.process(&mut l, &mut r, None, &[Timed { at: 5, note: on }, Timed { at: 40, note: on }], Transport::default(), &mut out);
    assert_eq!(out.iter().map(|t| t.at).collect::<Vec<_>>(), [5, 40]);
    assert!(l.iter().all(|x| (*x - 1.0).abs() < 1e-6));
    assert!(sh.viz.key_down(60));
    // A 60 dB jump must glide: no sample-to-sample step above 1 percent of full scale.
    sh.store_plain(GAIN, -60.0);
    let mut last = 1.0;
    for _ in 0..40 {
        let (mut l, mut r) = (vec![1.0; 100], vec![1.0; 100]);
        e.process(&mut l, &mut r, None, &[], Transport::default(), &mut out);
        for x in l {
            assert!((x - last as f32).abs() < 0.01, "step {last} -> {x}");
            last = x;
        }
    }
    assert!((last - 0.001).abs() < 1e-4);
}

#[test]
fn state_round_trips_and_rejects_other_plugins() {
    let sh = Shared::new(PARAMS);
    sh.store_plain(FREQ, 440.0);
    let v = DEF.save(&sh);
    let snap = DEF.load(&v).unwrap();
    assert!((PARAMS[FREQ].to_plain(snap[FREQ]) - 440.0).abs() < 0.1);
    assert!(DEF.load(&serde_json::json!({"plugin": "x", "params": {}})).is_err());
    assert_eq!(PARAMS[GAIN].to_plain(DEF.preset_snapshot(&DEF.presets[0])[GAIN]).round(), -6.0);
}

#[test]
fn saving_twice_gives_the_same_bytes_and_positions() {
    let sh = Shared::new(PARAMS);
    let mut m = Movement::default();
    m.lfo[0].hz = 0.1 + 0.2;
    m.looped = std::array::from_fn(|k| (k as f32 * 0.37).sin() / 3.0);
    m.loop_beats = 4.0;
    m.connect(Source::Loop, FREQ, 1.0 / 3.0);
    sh.set_movement(m);
    let mut x = 0.123_456_79f32;
    for _ in 0..5000 {
        for i in 0..PARAMS.len() {
            x = (x * 997.0 + 0.1).fract();
            sh.store_norm(i, x);
        }
        let first = DEF.save(&sh).to_string();
        let back = DEF.load_sound(&serde_json::from_str(&first).unwrap()).unwrap();
        assert!(back.knobs.iter().zip(sh.snapshot()).all(|(a, b)| a.to_bits() == b.to_bits()) && back.movement == m);
        let other = Shared::new(PARAMS);
        back.knobs.iter().enumerate().for_each(|(i, v)| other.store_norm(i, *v));
        other.set_movement(back.movement);
        assert_eq!(DEF.save(&other).to_string(), first);
    }
}

#[test]
fn older_and_edited_states_load() {
    // Written before positions were saved.
    let old = r#"{"format":1,"movement":{"routes":[{"depth":0.25,"from":"lfo1","to":"mix"}]},"params":{"freq":645.7089843750,"gain":-6.0,"mix":0.25,"mode":2.0,"oct":-1.0,"on":0.0,"pan":0.5,"time":1.5},"plugin":"t"}"#;
    let s = DEF.load_sound(&serde_json::from_str(old).unwrap()).unwrap();
    let plain: Vec<f32> = PARAMS.iter().zip(&s.knobs).map(|(p, n)| p.to_plain(*n)).collect();
    for (a, b) in plain.iter().zip([-6.0, 645.709, 1.5, 2.0, 0.0, -1.0, 0.5, 0.25]) {
        assert!((a - b).abs() < 1e-3, "{plain:?}");
    }
    assert_eq!(s.movement.depth(Source::Lfo(0), MIX), 0.25);
    // Someone changed a value by hand: that counts, not the position from before.
    let mut v = DEF.save(&Shared::new(PARAMS));
    v["params"]["freq"] = 1000.1.into();
    v["params"].as_object_mut().unwrap().remove("mix");
    let k = DEF.load(&v).unwrap();
    assert!((PARAMS[FREQ].to_plain(k[FREQ]) - 1000.1).abs() < 1e-2 && k[MIX] == 0.5);
}

#[test]
fn sync_tables_match() {
    assert_eq!(sync::NAMES.len(), sync::BEATS.len());
    assert!(sync::BEATS.windows(2).all(|w| w[0] < w[1]));
    assert_eq!((sync::NAMES[sync::D_1_4], sync::NAMES[sync::D_1_8D], sync::NAMES[sync::D_1_BAR]), ("1/4", "1/8D", "1 bar"));
}

#[test]
fn undo_redo_and_ab() {
    let sh = Shared::new(PARAMS);
    sh.checkpoint("gain");
    sh.edit_plain(GAIN, 6.0);
    sh.checkpoint("freq");
    sh.edit_plain(FREQ, 100.0);
    assert!(sh.can_undo() && !sh.can_redo());
    assert_eq!(sh.undo().as_deref(), Some("freq"));
    assert!((sh.plain(FREQ) - 1000.0).abs() < 0.5 && (sh.plain(GAIN) - 6.0).abs() < 1e-3);
    sh.undo();
    assert!(sh.plain(GAIN).abs() < 1e-3 && !sh.can_undo());
    sh.redo();
    sh.redo();
    assert!((sh.plain(FREQ) - 100.0).abs() < 0.1);
    sh.toggle_ab();
    sh.edit_plain(GAIN, -12.0);
    sh.toggle_ab();
    assert!((sh.plain(GAIN) - 6.0).abs() < 1e-3);
    sh.toggle_ab();
    assert!((sh.plain(GAIN) + 12.0).abs() < 1e-3);
}

#[test]
fn preset_names_cannot_escape_their_folder() {
    assert_eq!(paths::safe_name("../../etc/passwd").as_deref(), Some("etcpasswd"));
    assert_eq!(paths::safe_name(" / "), None);
    assert_eq!(paths::safe_name("Warm Bus (2)").as_deref(), Some("Warm Bus (2)"));
}

#[test]
fn strict_parse_reads_units_and_everything_format_prints() {
    let ok = |i: usize, t: &str| PARAMS[i].parse_strict(t).unwrap_or_else(|e| panic!("{t}: {e:?}"));
    assert_eq!(ok(GAIN, "-6 dB"), -6.0);
    assert_eq!(ok(GAIN, "\u{2212}6"), -6.0);
    assert_eq!(ok(FREQ, "2 kHz"), 2000.0);
    assert_eq!(ok(FREQ, "2k"), 2000.0);
    assert_eq!(ok(TIME, "250 ms"), 0.25);
    assert_eq!(ok(MIX, "50"), 0.5);
    assert_eq!(ok(MIX, "0.5"), 0.005);
    assert_eq!(ok(PAN, "25 L"), -0.5);
    assert_eq!(ok(PAN, "-25"), -0.5);
    assert_eq!(ok(MODE, "c"), 2.0);
    assert_eq!(ok(ON, "false"), 0.0);
    for s in PARAMS {
        for k in 0..=20 {
            let p = s.to_plain(k as f32 / 20.0);
            let q = s.parse_strict(&s.format(p)).unwrap_or_else(|e| panic!("{} {e:?}", s.id));
            assert!((q - p).abs() <= 0.011 * p.abs().max(1.0), "{}: {p} -> {q}", s.id);
        }
    }
}

#[test]
fn strict_parse_refuses_instead_of_guessing() {
    let no = |i: usize, t: &str| PARAMS[i].parse_strict(t).expect_err(t);
    assert!(matches!(no(GAIN, "13 dB"), Refusal::OutOfRange(m) if m.contains("12.0 dB")));
    assert!(matches!(no(FREQ, "5"), Refusal::OutOfRange(_)));
    assert!(matches!(no(TIME, "100 Hz"), Refusal::WrongUnit(m) if m.contains("ms or s")));
    assert!(matches!(no(MIX, "3 dB"), Refusal::WrongUnit(_)));
    assert!(matches!(no(GAIN, "loud"), Refusal::NotAValue(_)));
    assert!(matches!(no(GAIN, "nan"), Refusal::NotAValue(_)));
    assert!(matches!(no(GAIN, "1-2"), Refusal::NotAValue(_)));
    assert!(matches!(no(GAIN, ""), Refusal::NotAValue(_)));
    assert!(matches!(no(OCT, "1.5"), Refusal::NotAValue(_)));
    assert!(matches!(no(MODE, "2"), Refusal::NotAValue(m) if m.contains("A, B, C")));
    assert!(matches!(no(ON, "maybe"), Refusal::NotAValue(_)));
}

#[test]
fn a_control_is_held_between_begin_and_end() {
    let sh = Shared::new(PARAMS);
    sh.begin(GAIN);
    sh.set_norm(GAIN, 0.3);
    assert!(sh.is_held(GAIN) && !sh.is_held(FREQ));
    sh.end(GAIN);
    assert!(!sh.is_held(GAIN));
}

#[test]
fn a_preset_asks_the_host_to_read_all_again() {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    let sh = Shared::new(PARAMS);
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    sh.set_waker(Some(Box::new(move || _ = c.fetch_add(1, Relaxed))));
    let e = &DEF.library()[1];
    for again in [true, false] {
        sh.apply_sound(&e.name, &e.sound, None);
        sh.wake();
        assert!(sh.edits.is_empty(), "no gesture for a knob nobody touched");
        assert_eq!(sh.reread.swap(false, Relaxed), again, "only when something changed");
        sh.unsaved.store(false, Relaxed);
    }
    sh.undo();
    assert!(sh.edits.is_empty() && sh.reread.load(Relaxed) && sh.unsaved.load(Relaxed));
    sh.wake();
    assert_eq!(calls.load(Relaxed), 2);
    // A hand on a knob is still a gesture.
    sh.edit_plain(GAIN, 3.0);
    assert_eq!(std::iter::from_fn(|| sh.edits.pop()).count(), 3);
}

// ---- movement ----

fn rig() -> (Engine, Arc<Shared>) {
    let shared = Arc::new(Shared::new(DEF.params));
    let mut e = Engine::new(&DEF, shared.clone());
    e.prepare(48_000.0);
    (e, shared)
}
fn run(e: &mut Engine, n: usize, beat: f64, notes: &[Timed]) {
    let (mut l, mut r) = (vec![0.5; n], vec![0.5; n]);
    let t = Transport { playing: true, beat, ..Default::default() };
    e.process(&mut l, &mut r, None, notes, t, &mut Vec::with_capacity(4096));
}

#[test]
fn lfo_moves_the_knob_and_lets_go() {
    let (mut e, sh) = rig();
    let mut m = Movement::default();
    assert!(m.connect(Source::Lfo(0), FREQ, 0.25));
    m.lfo[0].shape = 4;
    sh.set_movement(m);
    run(&mut e, 64, 0.0, &[]);
    let base = sh.norm(FREQ);
    assert!((sh.live(FREQ) - base - 0.25).abs() < 1e-4, "{}", sh.live(FREQ));
    run(&mut e, 64, 2.0, &[]);
    assert!((sh.live(FREQ) - base + 0.25).abs() < 1e-4);
    assert_eq!(sh.norm(FREQ), base, "the knob itself must not move");
    assert!(sh.edits.is_empty(), "the host must hear nothing");
    sh.set_movement(Movement::default());
    run(&mut e, 64, 2.1, &[]);
    assert!((sh.live(FREQ) - base).abs() < 1e-6);
}

/// A host makes a new engine when it restarts the plugin, for instance because the latency changed.
#[test]
fn movement_goes_on_in_a_new_engine() {
    let (mut e, sh) = rig();
    let mut m = Movement::default();
    m.connect(Source::Lfo(0), FREQ, 0.25);
    m.lfo[0].shape = 4;
    sh.set_movement(m);
    run(&mut e, 64, 0.0, &[]);
    let (moved, base) = (sh.live(FREQ), sh.norm(FREQ));
    drop(e);
    let mut e = Engine::new(&DEF, sh.clone());
    e.prepare(96_000.0);
    run(&mut e, 64, 0.0, &[]);
    assert_eq!(sh.live(FREQ), moved);
    assert!(moved > base + 0.2);
}

#[test]
fn synced_movers_repeat_exactly() {
    for kind in 0..movement::SHAPES.len() as u8 {
        for c in [0.1, 7.3, 1001.9] {
            assert_eq!(movement::shape(kind, 1, c), movement::shape(kind, 1, c));
            assert!(movement::shape(kind, 1, c).abs() <= 1.0);
        }
    }
}

#[test]
fn hardest_pressed_key_counts() {
    let (mut e, sh) = rig();
    let mut m = Movement::default();
    m.connect(Source::Pressure, FREQ, 1.0);
    sh.set_movement(m);
    sh.store_norm(FREQ, 0.0);
    let on = |key| Timed { at: 0, note: Note::On { key, vel: 0.8, ch: 0 } };
    let press = |key, v| Timed { at: 0, note: Note::Pressure { v, ch: 0, key: Some(key) } };
    run(&mut e, 9600, 0.0, &[on(60), on(64), press(60, 0.3), press(64, 0.7)]);
    assert!((sh.live(FREQ) - 0.7).abs() < 0.01, "{}", sh.live(FREQ));
    run(&mut e, 9600, 0.0, &[Timed { at: 0, note: Note::Off { key: 64, vel: 0.0, ch: 0 } }]);
    assert!((sh.live(FREQ) - 0.3).abs() < 0.01);
}

#[test]
fn movement_survives_saving() {
    let mut m = Movement::default();
    m.lfo[1] = movement::Lfo { shape: 6, sync: false, length: 2, hz: 1.5, phase: 0.25, retrigger: true };
    m.steps[2] = 0.5;
    m.step_count = 7;
    m.camera_hold = true;
    m.connect(Source::Camera(3), MIX, -0.5);
    m.connect(Source::Steps, OCT, 1.0);
    let v = m.save(DEF.params);
    let q = Movement::load(&v, DEF.params).unwrap();
    assert_eq!(q.lfo, m.lfo);
    assert_eq!((q.step_count, q.depth(Source::Camera(3), MIX), q.depth(Source::Steps, OCT)), (7, -0.5, 1.0));
    assert_eq!(Movement::default().save(DEF.params), serde_json::json!({}));
    let bad = Movement::load(&serde_json::json!({ "routes": [{ "from": "banana", "to": "mix" }] }), DEF.params).unwrap_err();
    assert!(bad.contains("pressure"), "{bad}");
}

#[test]
fn a_recorded_move_plays_back() {
    let (mut e, sh) = rig();
    sh.store_norm(MIX, 0.5);
    run(&mut e, 480, 0.0, &[]);
    sh.record_move(MIX, 1.0);
    // One beat at 120 bpm is 24,000 samples. Turn the knob up in a straight line.
    let mut pos = 0;
    while sh.recorder.state.load(std::sync::atomic::Ordering::Relaxed) != recording::DONE {
        sh.store_norm(MIX, 0.5 + 0.4 * (pos as f32 / 24_000.0));
        run(&mut e, 96, pos as f64 / 24_000.0, &[]);
        pos += 96;
        assert!(pos < 60_000, "never finished");
    }
    assert_eq!(sh.finish_recording(), Some(MIX));
    assert_eq!(sh.norm(MIX), 0.5, "the knob returns");
    run(&mut e, 2400, 8.5, &[]);
    assert!((sh.live(MIX) - 0.72).abs() < 0.04, "{}", sh.live(MIX));
    assert_eq!(sh.undo().as_deref(), Some("Recorded move"));
    assert!(sh.movement().is_idle());
}

#[test]
fn camera_bus_reaches_the_engine() {
    let path = std::env::temp_dir().join(format!("ct-camera-{}", std::process::id())).join("camera.bus");
    let bus = camera::Bus::open_at(&path).unwrap();
    let mut v = [0.0; camera::VALUES];
    v[0] = 0.8;
    bus.write(&v);
    let reader = camera::Bus::open_at(&path).unwrap();
    assert!(reader.is_live() && (reader.value(0) - 0.8).abs() < 1e-6);
    let (mut e, sh) = rig();
    let mut m = Movement::default();
    m.connect(Source::Camera(0), MIX, 0.5);
    sh.store_norm(MIX, 0.0);
    sh.movement_in.force_push((m, Some(Arc::new(reader))));
    run(&mut e, 19_200, 0.0, &[]);
    assert!((sh.live(MIX) - 0.4).abs() < 0.01, "{}", sh.live(MIX));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn grouped_presets_are_read_and_checked() {
    let (all, bad) = DEF.read_library();
    let e = all.iter().find(|e| e.name == "Second").unwrap();
    assert_eq!((e.group.as_str(), e.sound.knobs[MODE], e.sound.knobs[ON]), ("Moving", 0.0, 0.0));
    assert!((DEF.params[FREQ].to_plain(e.sound.knobs[FREQ]) - 500.0).abs() < 0.5);
    assert_eq!(e.sound.movement.depth(Source::Lfo(0), FREQ), 0.3);
    // Numbers are plain units: 0.3 is 30 %, not 0.3 %.
    let plain = |i: usize| DEF.params[i].to_plain(e.sound.knobs[i]);
    assert!((plain(MIX) - 0.3).abs() < 1e-3 && (plain(PAN) + 0.5).abs() < 1e-3 && (plain(GAIN) + 6.0).abs() < 1e-2);
    assert_eq!(bad.len(), 2, "{bad:?}");
    assert!(bad[0].contains("Broken") && bad[1].contains("Thirty"));
}

#[test]
fn fingers_are_told_apart() {
    let mut t = Touch::default();
    for (key, ch) in [(60, 2), (64, 3)] {
        t.note(&Note::On { key, vel: 0.8, ch });
    }
    t.note(&Note::Pressure { v: 0.9, ch: 2, key: None }); // MPE
    t.note(&Note::Pressure { v: 0.4, ch: 0, key: Some(64) }); // polyphonic
    t.note(&Note::Bend { semis: 2.0, ch: 3, key: None });
    t.note(&Note::Bend { semis: -1.0, ch: 0, key: None }); // everyone
    assert_eq!((t.pressure(60), t.pressure(64)), (0.9, 0.4));
    assert_eq!((t.bend(60), t.bend(64)), (-1.0, 1.0));
    let mut f = Finger::default();
    f.start(&t, 60);
    let mut last = 0.0;
    for _ in 0..200 {
        f.follow(&t, 60, true, 32, 48_000.0);
        assert!(f.pressure - last < 0.08, "a step of {}", f.pressure - last);
        last = f.pressure;
    }
    assert!((last - 0.9).abs() < 0.01);
}

#[test]
fn a_quiet_effect_rests_and_wakes_in_the_same_block() {
    static EFFECT: PluginDef = PluginDef { family: Family::Space, ..DEF };
    let start = |def| {
        let sh = Arc::new(Shared::new(PARAMS));
        let mut e = Engine::new(def, sh.clone());
        e.prepare(48_000.0);
        let mut m = Movement::default();
        (m.lfo[0].sync, m.lfo[0].hz) = (false, 0.7);
        m.connect(Source::Lfo(0), GAIN, 0.2);
        sh.set_movement(m);
        (sh, e)
    };
    // As the host wrapper does it. Returns whether the engine rested.
    let block = |e: &mut Engine, x: f32, side: Option<f32>, playing: bool| {
        let (mut l, mut r) = ([x; 64], [x; 64]);
        let key = side.map(|v| [v; 64]);
        let (side, t) = (key.as_ref().map(|k| (&k[..], &k[..])), Transport { playing, ..Default::default() });
        let rested = e.rest(&mut l, &mut r, side, t);
        if !rested {
            e.process(&mut l, &mut r, side, &[], t, &mut Vec::new());
        }
        (rested, l[63])
    };
    let ((sh, mut e), (awake_sh, mut awake)) = (start(&EFFECT), start(&EFFECT));
    block(&mut e, 0.5, None, false);
    awake.process(&mut [0.5; 64], &mut [0.5; 64], None, &[], Transport::default(), &mut Vec::new());
    let quiet = (0..40 * 750).filter(|_| block(&mut e, 0.0, None, false).0).count();
    (0..40 * 750).for_each(|_| awake.process(&mut [0.0; 64], &mut [0.0; 64], None, &[], Transport::default(), &mut Vec::new()));
    assert!((9 * 750..=10 * 750).contains(&quiet), "rested for {quiet} blocks of 40 s of silence");
    assert_eq!(sh.blocks.load(std::sync::atomic::Ordering::Relaxed), 40 * 750 + 1);
    assert!(sh.viz.peak[0].get() < 1e-6 && (sh.viz.beat.get() - awake_sh.viz.beat.get()).abs() < 1e-3);
    // The movers kept their place, and the first loud sample gets through.
    let mut l = [0.5; 64];
    awake.process(&mut l, &mut [0.5; 64], None, &[], Transport::default(), &mut Vec::new());
    let (rested, x) = block(&mut e, 0.5, None, false);
    assert!(!rested && (x - l[63]).abs() < 1e-3 && x != 0.5, "{x} instead of {}", l[63]);

    let quieten = |e: &mut Engine| {
        (0..31 * 750).for_each(|_| _ = block(e, 0.0, None, false));
        assert!(block(e, 0.0, None, false).0);
    };
    quieten(&mut e);
    assert!(!block(&mut e, 1e-7, None, false).0, "faint input wakes it");
    quieten(&mut e);
    assert!(!block(&mut e, 0.0, Some(0.1), false).0, "so does the sidechain");
    quieten(&mut e);
    assert!(!block(&mut e, 0.0, None, true).0, "and the transport starting");
    quieten(&mut e);
    sh.store_plain(MIX, 0.9);
    assert!(!block(&mut e, 0.0, None, false).0, "and a knob");
    quieten(&mut e);
    let _ = sh.capture.push(Capture::new(100));
    assert!((0..2).all(|_| !block(&mut e, 0.0, None, false).0), "and a recording, until it is full");
    assert!(block(&mut e, 0.0, None, false).0 && sh.captured.pop().unwrap().is_full());
    // And movement that goes where it has not been: here the camera, after more than half a minute.
    let path = std::env::temp_dir().join(format!("ct-wake-{}", std::process::id())).join("camera.bus");
    let bus = camera::Bus::open_at(&path).unwrap();
    let mut m = Movement::default();
    m.connect(Source::Camera(0), MIX, 0.5);
    sh.movement_in.force_push((m, Some(Arc::new(camera::Bus::open_at(&path).unwrap()))));
    sh.store_plain(MIX, 0.2);
    quieten(&mut e);
    let before = sh.live(MIX);
    let mut v = [0.0; camera::VALUES];
    v[0] = 1.0;
    let woke = (0..750).any(|_| {
        bus.write(&v);
        !block(&mut e, 0.0, None, false).0
    });
    assert!(woke && sh.live(MIX) > before + 0.01, "the hand in front of the camera went unnoticed");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    // What measures must hear silence too.
    let (_, mut e) = start(&DEF);
    assert!((0..40 * 750).all(|_| !block(&mut e, 0.0, None, false).0));
}

#[test]
fn rings_wrap_and_keep_the_newest() {
    let (a, b) = (viz::Ring::<16>::default(), viz::Ring::<16>::default());
    let mut next = 0.0;
    for n in [3, 16, 7, 40, 0, 15, 1, 33] {
        let x: Vec<f32> = (0..n).map(|k| next + k as f32).collect();
        next += n as f32;
        a.extend(&x);
        x.iter().for_each(|v| b.push(*v));
        let (mut p, mut q) = ([0.0; 16], [0.0; 16]);
        a.latest(&mut p);
        b.latest(&mut q);
        assert_eq!((p, a.total()), (q, b.total()), "after {n} values");
    }
}

#[test]
fn expression_flood_preserves_releases_without_growing_the_buffer() {
    use crate::engine::{admit, MAX_NOTES_PER_BLOCK as LIMIT};
    for n in [LIMIT - 1, LIMIT, LIMIT + 1] {
        for end in [Note::Off { key: 60, vel: 0.0, ch: 1 }, Note::Cc { cc: 64, v: 0., ch: 1 }, Note::AllOff, Note::SoundOff] {
            let mut notes = Vec::with_capacity(LIMIT);
            let on = Note::On { key: 60, vel: 1., ch: 1 };
            notes.push(on);
            for _ in 1..n {
                if let Some(note) = admit(&mut notes, Note::Pressure { v: 1., ch: 1, key: Some(60) }, |n| *n) { notes.push(note); }
            }
            let note = admit(&mut notes, end, |n| *n).unwrap();
            notes.push(note);
            assert_eq!(notes[0], on);
            assert_eq!(notes.last(), Some(&end));
            assert_eq!(notes.capacity(), LIMIT);
        }
    }
}

#[test]
fn host_clock_overrides_are_project_local_and_survive_reopen() {
    use crate::clock::LocalTime;
    let sh = Arc::new(Shared::new(PARAMS));
    let mut engine = Engine::new(&DEF, sh.clone());
    let local = LocalTime { bpm: 93.5, numerator: 7, denominator: 8 };
    let original = DEF.project_state(&sh);
    assert!(original.get("clock").is_none());
    assert!(sh.set_clock(Some(local)));
    assert_eq!(DEF.save(&sh), original);
    let project = DEF.project_state(&sh);
    assert!(!sh.set_clock(Some(LocalTime { bpm: f32::NAN, ..local })));
    let mut broken = project.clone();
    broken["clock"]["denominator"] = 3.into();
    broken["params"]["gain"] = (-30.).into();
    assert!(DEF.restore_project(&sh, &broken).is_err());
    assert_eq!(DEF.project_state(&sh), project);
    let fresh = Shared::new(PARAMS);
    DEF.restore_project(&fresh, &project).unwrap();
    assert_eq!(fresh.clock.local(), Some(local));
    let host = Transport { beat: 8.5, bpm: 156., beats_per_bar: 3., playing: true };
    for sr in [44100., 48000., 96000.] {
        engine.prepare(sr);
        for n in [1, 31, 64, 173, 1024] {
            let mut l = vec![0.; n];
            let mut r = vec![0.; n];
            engine.process(&mut l, &mut r, None, &[], host, &mut vec![]);
            assert_eq!(sh.viz.sample_rate.get(), sr);
            assert_eq!(sh.viz.bpm.get(), 93.5);
            assert_eq!(sh.clock.beats_per_bar.get(), 3.5);
        }
    }
    DEF.restore_project(&sh, &original).unwrap();
    engine.process(&mut [0.; 32], &mut [0.; 32], None, &[], host, &mut vec![]);
    assert_eq!(sh.viz.beat.get(), 8.5);
    assert_eq!(sh.viz.bpm.get(), 156.);
    assert_eq!(sh.clock.beats_per_bar.get(), 3.);
}

#[test]
fn bars_use_the_meter_but_notes_and_legacy_loops_keep_their_beats() {
    for bar in [3., 3.5, 4., 5.] {
        for i in 0..4 {
            assert_eq!(sync::in_meter(sync::D_1_BAR+i, bar), bar * (1 << i) as f64);
            assert_eq!(movement::cycle_beats(3-i as u8, bar), bar * (1 << i) as f64);
        }
        assert_eq!(sync::in_meter(sync::D_1_8, bar), 0.5);
        assert_eq!(movement::cycle_beats(11, bar), 0.5);
    }
    let mut m = Movement { loop_beats: 4., ..Default::default() };
    assert_eq!(Movement::load(&m.save(PARAMS), PARAMS).unwrap().loop_length(3.), 4.);
    m.loop_bars = 1;
    let reopened = Movement::load(&m.save(PARAMS), PARAMS).unwrap();
    assert_eq!(reopened.loop_length(3.), 3.);
    assert_eq!(reopened.loop_length(3.5), 3.5);
}
