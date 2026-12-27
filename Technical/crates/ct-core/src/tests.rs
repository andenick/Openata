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
    assert_eq!(PARAMS[FREQ].parse("2k"), Some(2000.0));
    assert_eq!(PARAMS[FREQ].to_plain(f32::NAN), PARAMS[FREQ].default);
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
