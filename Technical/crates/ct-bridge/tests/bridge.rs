//! Real engines on a real thread, reached through the real socket.

use ct_bridge::{Error, Instance, client, place, settings, shutdown};
use ct_core::*;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

params! {
    GAIN = P::db("gain", "Gain", -60.0, 24.0, 0.0).desc("Output level.");
    CUTOFF = P::hz("cutoff", "Cutoff", 20.0, 20_000.0, 20_000.0).desc("One-pole low-pass.");
    HOLD = P::ms("hold", "Hold time", 1.0, 2000.0, 100.0).desc("Does nothing.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Does nothing.");
    MODE = P::choice("mode", "Mode", &["Clean", "Dirty"], 0).desc("Does nothing.");
}
#[derive(Default)]
struct Tone([f32; 2], f32);
impl Processor for Tone {
    fn prepare(&mut self, sr: f32) {
        self.1 = sr;
    }
    fn reset(&mut self) {
        self.0 = [0.0; 2];
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let k = 1.0 - (-std::f32::consts::TAU * c.get(CUTOFF) / self.1).exp();
        let mut g = c.ramp_db(GAIN);
        for (l, r) in l.iter_mut().zip(r) {
            let g = g.tick();
            for (x, z) in [l, r].into_iter().zip(&mut self.0) {
                *z += (*x - *z) * k;
                *x = *z * g;
            }
        }
    }
}
static DEF: PluginDef = PluginDef {
    slug: "tone",
    name: "Tone",
    kind: Kind::Effect,
    family: Family::Tone,
    tagline: "Test plugin",
    guide: "",
    params: PARAMS,
    presets: &[Preset { name: "Dull", desc: "Less treble", values: &[("cutoff", 500.0)] }],
    bank: r#"{"presets": [{"name": "Breathing", "group": "Moving", "desc": "Opens and closes over a bar", "tags": ["slow"],
        "values": {"cutoff": 2000, "mix": 0.5}, "movement": {"lfo1": {"shape": "Triangle"}, "routes": [{"from": "lfo1", "to": "cutoff", "depth": 0.2}]}}]}"#,
    meters: &[],
    sidechain: false,
    new: || Box::<Tone>::default(),
};

/// One test at a time, because the bridge and its folder belong to the whole process.
struct World {
    home: PathBuf,
    _alone: MutexGuard<'static, ()>,
}
static ALONE: Mutex<()> = Mutex::new(());
static COUNT: AtomicU32 = AtomicU32::new(0);
impl World {
    fn new(default_access: Option<u32>) -> Self {
        let alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
        let home = std::env::temp_dir().join(format!("ctb-{}-{}", std::process::id(), COUNT.fetch_add(1, Relaxed)));
        // SAFETY: tests hold the lock above and no bridge thread is alive between them.
        unsafe { std::env::set_var("COMMON_TONE_HOME", &home) };
        if let Some(a) = default_access {
            settings::set_default_access(a).unwrap();
        }
        Self { home, _alone: alone }
    }
    fn run(&self) -> PathBuf {
        self.home.join("run")
    }
    fn files(&self) -> usize {
        std::fs::read_dir(self.run()).map_or(0, |d| d.count())
    }
}
impl Drop for World {
    fn drop(&mut self) {
        shutdown();
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

/// A host that feeds noise to one plugin, several times faster than real time.
struct Host {
    shared: Arc<Shared>,
    instance: Option<Instance>,
    playing: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
    edits: Arc<Mutex<Vec<Edit>>>,
    thread: Option<JoinHandle<()>>,
}
impl Host {
    fn new() -> Self {
        let shared = Arc::new(Shared::new(DEF.params));
        let instance = Instance::register(&DEF, shared.clone(), "Test Host".into());
        let (playing, quit) = (Arc::new(AtomicBool::new(true)), Arc::new(AtomicBool::new(false)));
        let edits = Arc::new(Mutex::new(vec![]));
        let (sh, p, q, ed) = (shared.clone(), playing.clone(), quit.clone(), edits.clone());
        let thread = thread::spawn(move || {
            let mut e = Engine::new(&DEF, sh.clone());
            e.prepare(48_000.0);
            let (mut s, mut out) = (1u32, Vec::with_capacity(64));
            let mut noise = || {
                s ^= s << 13;
                s ^= s >> 17;
                s ^= s << 5;
                0.2 * (s as f32 / u32::MAX as f32 * 2.0 - 1.0)
            };
            while !q.load(Relaxed) {
                if p.load(Relaxed) {
                    let mut l: Vec<f32> = (0..256).map(|_| noise()).collect();
                    let mut r: Vec<f32> = (0..256).map(|_| noise()).collect();
                    e.process(&mut l, &mut r, None, &[], Transport { playing: true, ..Default::default() }, &mut out);
                }
                while let Some(x) = sh.edits.pop() {
                    ed.lock().unwrap().push(x);
                }
                thread::sleep(Duration::from_micros(700));
            }
        });
        if shared.agent.access.load(Relaxed) != access::OFF {
            wait("the bridge to open or complain", || {
                shared.agent.listening.load(Relaxed) || shared.agent.last.lock().unwrap().is_some()
            });
        }
        Self { shared, instance: Some(instance), playing, quit, edits, thread: Some(thread) }
    }
    fn id(&self) -> &str {
        self.instance.as_ref().unwrap().id()
    }
    fn access(&self, level: u32) {
        self.shared.agent.access.store(level, Relaxed);
        self.instance.as_ref().unwrap().poll();
    }
    fn ask(&self, method: &str, p: Value) -> Result<Value, Error> {
        client::call("Test", self.id(), method, p)
    }
    fn set(&self, id: &str, value: Value) -> Result<Value, Error> {
        self.ask("set", json!({ "changes": [{ "id": id, "value": value }], "reason": "test" }))
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        self.instance.take();
        self.quit.store(true, Relaxed);
        let _ = self.thread.take().unwrap().join();
    }
}
fn code(r: Result<Value, Error>) -> String {
    r.expect_err("a refusal").code
}
fn wait(what: &str, f: impl Fn() -> bool) {
    let t = Instant::now();
    while !f() {
        assert!(t.elapsed() < Duration::from_secs(5), "waited too long for {what}");
        thread::sleep(Duration::from_millis(2));
    }
}
#[cfg(target_os = "linux")]
fn bridge_threads() -> usize {
    let names = std::fs::read_dir("/proc/self/task").unwrap().flatten();
    names.filter(|t| std::fs::read_to_string(t.path().join("comm")).is_ok_and(|n| n.starts_with("common-tone-age"))).count()
}

#[test]
fn nothing_exists_until_the_user_opts_in() {
    let w = World::new(None);
    let h = Host::new();
    thread::sleep(Duration::from_millis(80));
    assert!(!w.run().exists() && !h.shared.agent.listening.load(Relaxed));
    #[cfg(target_os = "linux")]
    assert_eq!(bridge_threads(), 0);
    assert_eq!(code(h.ask("get", json!({}))), "no_instances");
}

#[test]
fn off_hides_and_the_last_one_out_turns_off_the_light() {
    let w = World::new(Some(access::READ));
    let (a, b) = (Host::new(), Host::new());
    a.instance.as_ref().unwrap().set_track_name(Some("Bass\u{202e}\n".into()));
    wait("two instances", || client::list("Test").len() == 2);
    assert!(client::list("Test").iter().any(|i| i["track"] == "Bass" && i["host"] == "Test Host" && i["access"] == "read"));
    assert!(a.shared.agent.listening.load(Relaxed));
    a.access(access::OFF);
    wait("one instance", || client::list("Test").len() == 1);
    assert_eq!(code(a.ask("get", json!({}))), "unknown_instance");
    assert!(b.ask("get", json!({})).is_ok());
    b.access(access::OFF);
    wait("an empty folder", || w.files() == 0);
    b.access(access::CONTROL);
    wait("the way back", || client::list("Test").len() == 1);
}

#[test]
fn read_access_cannot_write() {
    let _w = World::new(Some(access::READ));
    let h = Host::new();
    for (m, p) in [
        ("set", json!({ "changes": [{ "id": "gain", "value": -3 }] })),
        ("undo", json!({ "transaction": "all" })),
        ("preset", json!({ "action": "load", "name": "Dull" })),
        ("preset", json!({ "action": "save", "name": "X" })),
    ] {
        assert_eq!(code(h.ask(m, p)), "read_only");
    }
    assert!(h.ask("preset", json!({ "action": "list" })).is_ok());
    assert_eq!(h.shared.plain(GAIN), 0.0);
}

#[test]
fn set_lands_is_heard_and_can_be_undone() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let t = Instant::now();
    let r = h.ask("set", json!({ "changes": [{ "id": "gain", "value": "-12 dB" }, { "id": "cutoff", "value": "2 kHz" }], "reason": "softer" })).unwrap();
    println!("set, with level prediction, took {:?}", t.elapsed());
    assert_eq!((r["status"].as_str(), r["transaction"].as_str()), (Some("landed"), Some("tx-1")));
    assert_eq!(r["changes"][0], json!({ "id": "gain", "from": 0, "to": -12, "unit": "dB", "text": "-12.0 dB" }));
    assert!(h.shared.agent.touched[GAIN].load(Relaxed) > 0 && h.shared.agent.touched[MIX].load(Relaxed) == 0);
    let note = h.shared.agent.last.lock().unwrap().clone().unwrap().1;
    assert_eq!(note, "Test, softer: Gain -12.0 dB, Cutoff 2.00 kHz");
    wait("the meter to fall", || h.shared.viz.peak[2].get() < 0.1);
    // The host hears one closed gesture per parameter.
    wait("the host", || h.edits.lock().unwrap().len() == 6);
    let e = h.edits.lock().unwrap().clone();
    assert!(matches!((e[0], e[1], e[2]), (Edit::Begin(0), Edit::Set(0, _), Edit::End(0))));

    let got = h.ask("get", json!({ "params": ["gain", "mix"], "format": "detailed" })).unwrap();
    assert_eq!((&got["values"][0]["changed_by"], &got["values"][1]["changed_by"]), (&json!("tx-1"), &Value::Null));
    assert_eq!(got["values"][1]["value"], "100 %");

    // The user moves one of the two; undo leaves that one alone.
    h.shared.edit_plain(CUTOFF, 5000.0);
    let r = h.ask("undo", json!({ "transaction": "tx-1" })).unwrap();
    assert_eq!(h.shared.plain(GAIN), 0.0);
    assert!((h.shared.plain(CUTOFF) - 5000.0).abs() < 1.0);
    assert_eq!((&r["kept"][0]["id"], &r["kept"][0]["changed_by"]), (&json!("cutoff"), &json!("user or host")));
    let r = h.ask("undo", json!({ "transaction": "tx-1", "force": true })).unwrap();
    assert_eq!(r["status"], "landed");
    assert!((h.shared.plain(CUTOFF) - 20_000.0).abs() < 1.0);
    assert_eq!(h.ask("undo", json!({ "transaction": "tx-1" })).unwrap()["status"], "unchanged");
    // The same step is in the plugin's own undo history.
    assert!(h.shared.can_undo());
}

#[test]
fn a_bad_batch_changes_nothing_and_says_how_to_fix_it() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let before = h.shared.snapshot();
    let r = h.ask("set", json!({ "changes": [{ "id": "gain", "value": -6 }, { "id": "cutof", "value": 100 }, { "id": "hold", "value": "5 s" }] }));
    let e = r.unwrap_err();
    assert_eq!(e.code, "unknown_param");
    assert!(e.message.contains("Close matches: cutoff (20.0 Hz to 20.00 kHz)"), "{e}");
    assert!(e.message.contains("above the maximum 2.00 s"), "{e}");
    assert_eq!(code(h.set("hold", json!("100 Hz"))), "wrong_unit");
    assert_eq!(code(h.set("mode", json!("Loud"))), "bad_value");
    assert_eq!(code(h.set("gain", json!(null))), "bad_request");
    assert_eq!(code(h.ask("set", json!({ "changes": [] }))), "bad_request");
    assert_eq!(code(h.ask("set", json!({ "changes": [{ "id": "gain", "value": 1 }, { "id": "gain", "value": 2 }] }))), "bad_request");
    assert_eq!(h.shared.snapshot(), before);
    assert!(h.edits.lock().unwrap().is_empty());
}

#[test]
fn a_repeated_op_id_changes_nothing_twice() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let p = json!({ "changes": [{ "id": "gain", "value": -3 }], "op_id": "a" });
    let first = h.ask("set", p.clone()).unwrap();
    h.shared.edit_plain(GAIN, -20.0);
    assert_eq!(h.ask("set", p).unwrap(), first);
    assert_eq!(h.shared.plain(GAIN), -20.0);
    assert_eq!(code(h.ask("set", json!({ "changes": [{ "id": "gain", "value": -4 }], "op_id": "a" }))), "op_id_reused");
}

/// Automation elsewhere is no conflict; a change to the same control is.
#[test]
fn if_revision_guards_only_what_is_being_written() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let rev = h.ask("get", json!({})).unwrap()["revision"].clone();
    h.shared.edit_plain(HOLD, 50.0);
    let set = |v: i32| h.ask("set", json!({ "changes": [{ "id": "gain", "value": v }], "if_revision": rev }));
    assert_eq!(set(-3).unwrap()["status"], "landed");
    h.shared.edit_plain(GAIN, -9.0);
    let e = set(-6).unwrap_err();
    assert_eq!(e.code, "conflict");
    assert!(e.message.contains("gain was 0.0 dB and is now -9.0 dB"), "{e}");
    assert_eq!(code(h.ask("set", json!({ "changes": [{ "id": "gain", "value": 0 }], "if_revision": 999_999 }))), "conflict");
}

#[test]
fn the_users_hand_wins() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    h.shared.begin(GAIN);
    assert_eq!(code(h.set("gain", json!(-3))), "user_holding");
    h.shared.end(GAIN);
    assert!(h.set("gain", json!(-3)).is_ok());
}

#[test]
fn big_level_jumps_are_refused_with_the_numbers() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let e = h.set("gain", json!(15)).unwrap_err();
    assert_eq!(e.code, "level_jump");
    assert!(e.message.contains("LU, limit +6") || e.message.contains("true peak"), "{e}");
    assert_eq!(h.shared.plain(GAIN), 0.0);
    assert!(h.set("gain", json!(4)).is_ok());
}

/// The prediction heard quiet input; then the music got loud.
#[test]
fn a_change_that_turns_out_too_loud_is_put_back() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let before = h.shared.snapshot();
    for change in ["set", "preset"] {
        match change {
            "set" => h.set("gain", json!("5 dB")),
            _ => h.ask("preset", json!({ "action": "load", "name": "Dull" })),
        }
        .unwrap();
        // Stands in for a resonance that only the live signal excites.
        let burst = h.shared.clone();
        wait("the safety net", || {
            burst.viz.peak[2].set(4.0);
            burst.snapshot().iter().zip(&before).all(|(a, b)| (a - b).abs() < 1e-4)
        });
        let t = h.ask("get", json!({})).unwrap()["transactions"].clone();
        assert_eq!((&t[0]["reason"], &t[1]["reverted_for_level"]), (&json!("too loud, put back"), &json!(true)), "{change}");
    }
}

#[test]
fn stopped_audio_means_pending_and_no_measurement() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    h.playing.store(false, Relaxed);
    thread::sleep(Duration::from_millis(20));
    assert_eq!(h.set("gain", json!(-3)).unwrap()["status"], "pending");
    assert_eq!(code(h.ask("measure", json!({ "seconds": 1 }))), "not_processing");
    // Trying still works, on a test sound, and says so.
    let r = h.ask("try", json!({ "seconds": 1, "candidates": [{ "changes": [{ "id": "gain", "value": -9 }] }] })).unwrap();
    assert!(r["heard_on"].as_str().unwrap().contains("built-in test sound"), "{r}");
    h.playing.store(true, Relaxed);
    assert!(h.ask("measure", json!({ "seconds": 0.5 })).is_ok());
}

#[test]
fn measure_and_try_agree_on_what_the_plugin_does() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let first = h.ask("measure", json!({ "seconds": 2 })).unwrap();
    assert!(first["effect"]["loudness_lu"].as_f64().unwrap().abs() < 1.5, "{first}");
    let t = Instant::now();
    let tried = h
        .ask("try", json!({ "seconds": 2, "candidates": [
            { "changes": [{ "id": "gain", "value": "-6 dB" }] },
            { "changes": [{ "id": "cutoff", "value": "1 kHz" }] },
            { "changes": [{ "id": "gain", "value": 20 }] },
        ]}))
        .unwrap();
    println!("three candidates over 2 s took {:?}", t.elapsed());
    assert!(tried["heard_on"].as_str().unwrap().contains("real input"));
    let c = &tried["candidates"];
    assert!((c[0]["against_current"]["loudness_lu"].as_f64().unwrap() + 6.0).abs() < 0.05, "{tried}");
    assert!(c[1]["against_current"]["observations"].as_array().unwrap().iter().any(|o| o.as_str().unwrap().contains("dB less at")), "{tried}");
    assert!(c[2]["would_be_refused"].is_string());
    assert_eq!(h.shared.plain(GAIN), 0.0, "try is silent");

    let tx = h.set("gain", json!("-6 dB")).unwrap()["transaction"].clone();
    let second = h.ask("measure", json!({ "seconds": 2, "since_transaction": tx, "compare_to": first["measurement"] })).unwrap();
    let change = &second["compared_to"];
    assert_eq!(change["comparable"], true, "{second}");
    assert!((change["output_change"]["loudness_lu"].as_f64().unwrap() + 6.0).abs() < 0.3, "{second}");
}

#[test]
fn presets_load_as_one_step_and_names_are_not_paths() {
    let w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let r = h.ask("preset", json!({ "action": "load", "name": "dull" })).unwrap();
    assert_eq!((&r["status"], &r["changes"][0]["to"]), (&json!("landed"), &json!(500)));
    for bad in ["../../evil", "/etc/passwd", "a/b", "..\\x", ".hidden", "", "a\nb"] {
        assert_eq!(code(h.ask("preset", json!({ "action": "save", "name": bad }))), "bad_name", "{bad}");
    }
    assert_eq!(code(h.ask("preset", json!({ "action": "save", "name": "DULL" }))), "exists");
    h.ask("preset", json!({ "action": "save", "name": "Mine" })).unwrap();
    assert!(w.home.join("Presets/tone/Mine.json").exists());
    assert_eq!(code(h.ask("preset", json!({ "action": "save", "name": "mine" }))), "exists");
    h.ask("undo", json!({ "transaction": "all" })).unwrap();
    assert!((h.shared.plain(CUTOFF) - 20_000.0).abs() < 1.0);
    h.ask("preset", json!({ "action": "load", "name": "Mine" })).unwrap();
    assert!((h.shared.plain(CUTOFF) - 500.0).abs() < 0.1);
    let e = h.ask("preset", json!({ "action": "load", "name": "../Mine" })).unwrap_err();
    assert_eq!(e.code, "unknown_preset");
}

#[test]
fn library_presets_bring_their_movement() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let list = |q: &str| h.ask("preset", json!({ "action": "list", "query": q })).unwrap()["factory"].clone();
    assert_eq!(list("").as_array().unwrap().len(), 2);
    assert_eq!(list("something slow"), json!([{ "name": "Breathing", "group": "Moving", "for": "Opens and closes over a bar", "tags": ["slow"] }]));
    let read = h.ask("preset", json!({ "action": "read", "name": "breathing" })).unwrap();
    assert_eq!((&read["settings"]["mix"], &read["movement"]["routes"][0]["depth"]), (&json!("50 %"), &json!(0.2)));

    let r = h.ask("preset", json!({ "action": "load", "name": "Breathing" })).unwrap();
    assert_eq!((&r["status"], &r["movement_changed"]), (&json!("landed"), &json!(["lfo1", "lfo1 to cutoff"])));
    assert_eq!(h.shared.movement().routes().count(), 1);
    let got = h.ask("get", json!({})).unwrap();
    assert_eq!(got["movement"], read["movement"]);
    assert!(got["moved_to"]["cutoff"].is_string() && got["preset"] == "Breathing", "{got}");
    // What an agent saves is what it gets back.
    h.ask("preset", json!({ "action": "save", "name": "Mine" })).unwrap();
    h.ask("undo", json!({ "transaction": "all" })).unwrap();
    assert!(h.shared.movement() == Movement::default());
    h.ask("preset", json!({ "action": "load", "name": "Mine" })).unwrap();
    assert_eq!(h.ask("get", json!({})).unwrap()["movement"], read["movement"]);
}

#[test]
fn movement_is_changed_in_parts_and_taken_back() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let set = |m: Value| h.ask("set", json!({ "movement": m, "reason": "test" }));
    let r = set(json!({ "lfo1": { "length": "2 bars" }, "routes": [{ "from": "lfo1", "to": "cutoff", "depth": -0.3 }] })).unwrap();
    assert_eq!((&r["transaction"], &r["changes"]), (&json!("tx-1"), &json!([])));
    assert!(h.shared.agent.touched[CUTOFF].load(Relaxed) > 0);
    let note = h.shared.agent.last.lock().unwrap().clone().unwrap().1;
    assert_eq!(note, "Test, test: movement lfo1, lfo1 to cutoff");
    // The user adds a route of their own; what the agent does next leaves it alone.
    h.shared.edit_movement("mine", |m| assert!(m.connect(Source::Follow, HOLD, 0.5)));
    set(json!({ "lfo1": { "hz": 0.5 }, "routes": [{ "from": "steps", "to": "mix", "depth": 0.1 }] })).unwrap();
    let m = h.shared.movement();
    assert_eq!((m.routes().count(), m.lfo[0].sync, m.lfo[0].length), (3, false, 2));
    set(json!({ "routes": [{ "from": "steps", "to": "mix", "depth": 0 }] })).unwrap();
    assert_eq!(h.shared.movement().routes().count(), 2);

    let t = h.ask("get", json!({})).unwrap()["transactions"].clone();
    assert_eq!(t[0]["movement"], json!(["steps to mix"]));
    let r = h.ask("undo", json!({ "transaction": "all" })).unwrap();
    let m = h.shared.movement();
    assert_eq!((m.routes().count(), m.depth(Source::Follow, HOLD), m.lfo[0]), (1, 0.5, Movement::default().lfo[0]), "{r}");
    // One step in the plugin's own history too.
    assert!(h.shared.undo().is_some());
    assert_eq!(h.shared.movement().routes().count(), 2);

    assert_eq!(set(json!({ "routes": null })).unwrap()["status"], "landed");
    assert!(h.shared.movement().is_idle());
    h.shared.record_move(HOLD, 4.0);
    assert_eq!(code(set(json!({ "camera_hold": true }))), "user_holding");
    h.shared.recorder.state.store(recording::IDLE, Relaxed);
    h.access(access::READ);
    assert_eq!(code(set(json!({ "camera_hold": true }))), "read_only");
}

#[test]
fn a_movement_slip_changes_nothing_and_is_explained() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    for (m, code, says) in [
        (json!([]), "bad_movement", "must be an object"),
        (json!({ "lfo4": {} }), "bad_movement", "lfo1, lfo2, lfo3"),
        (json!({ "lfo1": { "rate": 2 } }), "bad_movement", "shape, sync, length, hz"),
        (json!({ "lfo1": { "shape": "Wobble" } }), "bad_movement", "Triangle"),
        (json!({ "lfo1": { "length": "3 bars" } }), "bad_movement", "4 bars"),
        (json!({ "lfo1": { "hz": 99 } }), "out_of_range", "limit, 30"),
        (json!({ "lfo1": { "sync": "yes" } }), "bad_movement", "true or false"),
        (json!({ "steps": { "values": [30, -30] } }), "bad_movement", "from -1 to 1"),
        (json!({ "routes": [{ "from": "lfo1", "to": "cutof", "depth": 0.2 }] }), "unknown_param", "Close matches: cutoff"),
        (json!({ "routes": [{ "from": "lfo9", "to": "cutoff", "depth": 0.2 }] }), "bad_movement", "lfo1, lfo2"),
        (json!({ "routes": [{ "from": "lfo1", "to": "cutoff", "depth": 30 }] }), "out_of_range", "0.3 is 30 %"),
        (json!({ "routes": [{ "from": "lfo1", "to": "cutoff" }] }), "bad_movement", "needs a depth"),
    ] {
        let e = h.ask("set", json!({ "movement": m, "changes": [{ "id": "gain", "value": -3 }] })).unwrap_err();
        assert!(e.code == code && e.message.contains(says) && e.message.contains("Nothing was changed"), "{m}: {e}");
    }
    assert!(h.shared.movement() == Movement::default() && h.shared.plain(GAIN) == 0.0);
}

/// The gain itself stays; only its slow movement reaches far up.
#[test]
fn movement_that_would_get_too_loud_is_refused() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let set = |depth: f32| h.ask("set", json!({ "movement": { "lfo1": { "length": "8 bars" }, "routes": [{ "from": "lfo1", "to": "gain", "depth": depth }] } }));
    let e = set(0.25).unwrap_err();
    assert!(e.code == "level_jump" && e.message.contains("where its movement is loudest"), "{e}");
    assert!(h.shared.movement().is_idle());
    set(0.03).unwrap();
}

#[test]
fn percent_needs_its_unit() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    for (v, says) in [(json!(0.3), "write \"30 %\" or \"0.3 %\""), (json!("0.3"), "\"30 %\" or"), (json!(80), "write \"80 %\"."), (json!(1), "\"100 %\" or \"1 %\"")] {
        let e = h.set("mix", v).unwrap_err();
        assert!(e.code == "ambiguous" && e.message.contains(says), "{e}");
    }
    assert_eq!(h.shared.plain(MIX), 1.0);
    h.set("mix", json!("30 %")).unwrap();
    assert!((h.shared.plain(MIX) - 0.3).abs() < 1e-6);
    // Nothing is nothing in either reading, and what is read can be written back.
    h.set("mix", json!(0)).unwrap();
    let was = h.set("mix", json!("12.5%")).unwrap()["changes"][0]["to"].clone();
    assert_eq!(was, "12.5 %");
    h.set("mix", json!("1 %")).unwrap();
    h.set("mix", was).unwrap();
    assert!((h.shared.plain(MIX) - 0.125).abs() < 1e-6);
}

#[test]
fn candidates_may_move() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let r = h
        .ask("try", json!({ "seconds": 3, "candidates": [{ "movement": { "lfo1": { "shape": "Square", "length": "1/4" }, "routes": [{ "from": "lfo1", "to": "gain", "depth": -0.2 }] } }] }))
        .unwrap();
    let c = &r["candidates"][0];
    assert_eq!(c["movement"]["routes"][0]["to"], "gain");
    assert!(c["against_current"]["loudness_lu"].as_f64().unwrap().abs() > 3.0, "{r}");
    assert!(h.shared.movement().is_idle(), "try is silent");
}

/// Run alone with `--ignored`: how long an agent waits for each kind of call.
#[test]
#[ignore]
fn call_times() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    let time = |what: &str, f: &dyn Fn(usize)| {
        let mut all: Vec<f64> = (0..15).map(|k| {
            // Agents think between calls, long enough for the bridge to go back to sleep.
            thread::sleep(Duration::from_millis(2300));
            let t = Instant::now();
            f(k);
            t.elapsed().as_secs_f64() * 1e3
        }).collect();
        let first = all[0];
        all.sort_by(f64::total_cmp);
        println!("{what}: first {first:.0} ms, middle {:.0} ms, worst {:.0} ms", all[all.len() / 2], all[all.len() - 1]);
    };
    time("connect and list", &|_| drop(client::list("Test")));
    time("get", &|_| drop(h.ask("get", json!({})).unwrap()));
    time("set one knob", &|k| drop(h.set("gain", json!(-1.0 - k as f32 * 0.1)).unwrap()));
    time("set with movement", &|k| {
        drop(h.ask("set", json!({ "movement": { "routes": [{ "from": "lfo1", "to": "cutoff", "depth": -0.1 - k as f32 * 0.01 }] } })).unwrap())
    });
}

#[test]
fn too_many_writes_are_slowed_down() {
    let _w = World::new(Some(access::CONTROL));
    let _h = Host::new();
    let e = place::discover().pop().unwrap();
    let mut c = client::Connection::open(&e, "Test").unwrap();
    let id = c.instances[0]["instance"].clone();
    let mut limited = None;
    for _ in 0..80 {
        // Refused by validation, but still counted.
        let r = c.call("set", json!({ "instance": id, "changes": [] }), Duration::from_secs(2)).unwrap_err();
        if r.code == "rate_limited" {
            limited = r.retry_ms;
            break;
        }
    }
    assert!(limited.is_some_and(|ms| ms <= 50));
}

#[test]
fn a_stale_token_is_refused() {
    let _w = World::new(Some(access::CONTROL));
    let _h = Host::new();
    let file = place::discover().pop().unwrap().file;
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    v["token"] = "0".repeat(64).into();
    std::fs::write(&file, v.to_string()).unwrap();
    let e = client::Connection::open(&place::discover().pop().unwrap(), "Test").err().unwrap();
    assert_eq!(e.code, "denied");
}

#[test]
fn many_instances_share_one_thread_and_leave_nothing_behind() {
    let w = World::new(Some(access::READ));
    for round in 0..30 {
        let all: Vec<Instance> =
            (0..40).map(|_| Instance::register(&DEF, Arc::new(Shared::new(DEF.params)), "Test".into())).collect();
        if round % 10 == 0 {
            wait("forty", || client::list("Test").len() == 40);
        }
        #[cfg(target_os = "linux")]
        assert!(bridge_threads() <= 2, "one, plus at most one on its way out");
        drop(all);
    }
    wait("the folder to empty", || w.files() == 0);
    #[cfg(target_os = "linux")]
    wait("the thread to end", || bridge_threads() == 0);
}

/// Run alone with `--ignored`: prints what an idle bridge costs.
#[cfg(target_os = "linux")]
#[test]
#[ignore]
fn idle_cost() {
    let _w = World::new(Some(access::READ));
    let _all: Vec<Instance> = (0..40).map(|_| Instance::register(&DEF, Arc::new(Shared::new(DEF.params)), "Test".into())).collect();
    client::list("Test");
    thread::sleep(Duration::from_secs(3));
    let tasks = || std::fs::read_dir("/proc/self/task").unwrap().flatten().map(|t| t.path());
    let bridge = tasks().find(|t| std::fs::read_to_string(t.join("comm")).unwrap().starts_with("common-tone-age")).unwrap();
    let ran = || std::fs::read_to_string(bridge.join("schedstat")).unwrap().split(' ').next().unwrap().parse::<f64>().unwrap() / 1e9;
    let before = ran();
    thread::sleep(Duration::from_secs(5));
    println!("40 idle instances: {:.3} % of one core", (ran() - before) / 5.0 * 100.0);
}

#[test]
fn shutdown_does_not_wait_for_long_work() {
    let _w = World::new(Some(access::CONTROL));
    let h = Host::new();
    // With no input the renders start as soon as that is certain, after one second.
    h.playing.store(false, Relaxed);
    let id = h.id().to_string();
    let busy = thread::spawn(move || {
        let c = json!({ "changes": [{ "id": "gain", "value": -1 }] });
        client::call("Test", &id, "try", json!({ "seconds": 20, "candidates": [c, c, c, c] }))
    });
    thread::sleep(Duration::from_millis(1400));
    assert!(!busy.is_finished());
    let t = Instant::now();
    shutdown();
    let took = t.elapsed();
    println!("shutdown during a try took {took:?}");
    assert!(took < Duration::from_millis(250));
    assert!(busy.join().unwrap().is_err());
}

// ---- what strangers may try, on the systems where a socket is a file ---------------------------

#[cfg(unix)]
mod hostile {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::os::unix::{fs::PermissionsExt, net::UnixStream};

    fn dial() -> (UnixStream, BufReader<UnixStream>, String) {
        let e = place::discover().pop().expect("a bridge");
        let s = UnixStream::connect(e.dir.join(&e.name)).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let token = serde_json::from_str::<Value>(&std::fs::read_to_string(&e.file).unwrap()).unwrap()["token"].as_str().unwrap().to_string();
        (s.try_clone().unwrap(), BufReader::new(s), token)
    }
    fn say(s: &mut UnixStream, line: &str) {
        // The bridge may hang up while we are still talking.
        let _ = s.write_all(line.as_bytes()).and_then(|_| s.write_all(b"\n"));
    }
    fn closed(r: &mut BufReader<UnixStream>) -> bool {
        let mut rest = vec![];
        match r.read_to_end(&mut rest) {
            Ok(_) => true,
            Err(e) => e.kind() == std::io::ErrorKind::ConnectionReset,
        }
    }
    fn hello(token: &str) -> String {
        json!({ "id": 1, "method": "hello", "params": { "token": token, "protocol": [1, 1], "client": "x" } }).to_string()
    }

    #[test]
    fn only_the_right_token_gets_in() {
        let _w = World::new(Some(access::CONTROL));
        let _h = Host::new();
        let (_, _, token) = dial();
        let mut nearly = token.clone();
        nearly.replace_range(63.., if token.ends_with('0') { "1" } else { "0" });
        for opening in [hello("wrong"), hello(""), hello(&nearly), r#"{"id":1,"method":"list"}"#.into(), "not json".into(), "x".repeat(10_000)] {
            let (mut s, mut r, _) = dial();
            say(&mut s, &opening);
            assert!(closed(&mut r), "still open after {:.40}", opening);
        }
        let (mut s, mut r, token) = dial();
        say(&mut s, &hello(&token));
        let mut line = String::new();
        r.read_line(&mut line).unwrap();
        assert!(line.contains("\"instances\"") && !line.contains(&token));
    }

    /// Rust programs ignore SIGPIPE, hosts written in C++ may not.
    #[test]
    fn hanging_up_early_does_not_kill_the_host() {
        let _w = World::new(Some(access::READ));
        let h = Host::new();
        // SAFETY: restores the system's default for one signal, and back.
        let old = unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
        let get = json!({ "id": 2, "method": "get", "params": { "instance": h.id() } }).to_string();
        for _ in 0..20 {
            let (mut s, r, token) = dial();
            let all = [hello(&token), get.clone(), get.clone(), String::new()].join("\n");
            s.write_all(all.as_bytes()).unwrap();
            drop((s, r));
        }
        assert!(h.ask("get", json!({})).is_ok());
        unsafe { libc::signal(libc::SIGPIPE, old) };
    }

    #[test]
    fn silence_is_not_tolerated_forever() {
        let _w = World::new(Some(access::READ));
        let _h = Host::new();
        let (_s, mut r, _) = dial();
        assert!(closed(&mut r));
    }

    #[test]
    fn nonsense_after_hello_is_answered_and_endless_lines_end_it() {
        let _w = World::new(Some(access::CONTROL));
        let h = Host::new();
        let (mut s, mut r, token) = dial();
        say(&mut s, &hello(&token));
        let mut ask = |t: &str| {
            say(&mut s, t);
            let mut l = String::new();
            r.read_line(&mut l).unwrap();
            serde_json::from_str::<Value>(&l).unwrap()
        };
        ask("[1,2");
        // The first answer read was the greeting; from here on they line up.
        assert_eq!(ask("null")["error"]["code"], "bad_json");
        for (t, code) in [
            (r#"{"id":5}"#.to_string(), "unknown_instance"),
            (json!({ "id": 5, "method": "rm -rf", "params": { "instance": h.id() } }).to_string(), "unknown_instance"),
            (json!({ "id": 5, "method": "rm -rf", "params": { "instance": h.id() } }).to_string(), "unknown_method"),
            (json!({ "id": 5, "method": "set", "params": { "instance": h.id(), "changes": { "id": 3 } } }).to_string(), "unknown_method"),
            ("{}".into(), "bad_request"),
        ] {
            assert_eq!(ask(&t)["error"]["code"], code, "{t}");
        }
        let _ = s.write_all(&vec![b'a'; 3 << 20]);
        assert!(closed(&mut r));
        assert_eq!(h.set("gain", json!(-1)).unwrap()["status"], "landed", "others are unaffected");
    }

    #[test]
    fn files_that_others_could_have_planted_are_ignored() {
        let w = World::new(Some(access::READ));
        let _h = Host::new();
        wait("the bridge", || place::discover().len() == 1);
        let real = place::discover().pop().unwrap().file;
        let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&real), mode(&w.run()), mode(&real.with_extension("sock"))), (0o600, 0o700, 0o600));

        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o640)).unwrap();
        assert!(place::discover().is_empty(), "group-readable");
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();

        let text = std::fs::read_to_string(&real).unwrap();
        let plant = |name: &str, text: &str| {
            let p = w.run().join(name);
            std::fs::write(&p, text).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
        };
        std::os::unix::fs::symlink(&real, w.run().join("abcdef01.json")).unwrap();
        plant("abcdef02.json", &text);
        plant("abcdef03.json", &text.replace(real.file_stem().unwrap().to_str().unwrap(), "../../tmp/x"));
        plant("abcdef04.json", &format!("{text}{}", " ".repeat(20_000)));
        plant("abcdef05.json", "{");
        assert_eq!(place::discover().len(), 1, "only the genuine one");
    }

    #[test]
    fn traces_of_a_crashed_host_are_removed() {
        let w = World::new(Some(access::READ));
        let _h = Host::new();
        wait("the bridge", || w.files() == 2);
        let dead = std::process::Command::new("true").spawn().and_then(|mut c| c.wait().map(|_| c.id())).unwrap();
        let file = w.run().join("deadbeef.json");
        let write = |pid: u32| {
            let body = json!({ "schema": 1, "endpoint": "deadbeef.sock", "token": "x", "pid": pid, "protocol": [1, 1] });
            std::fs::write(&file, body.to_string()).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
        };
        // Not answering but alive: maybe just slow, so it stays.
        write(std::process::id());
        assert_eq!(client::list("Test").len(), 1);
        assert!(file.exists());
        write(dead);
        std::fs::write(w.run().join("deadbeef.sock"), "").unwrap();
        assert_eq!(client::list("Test").len(), 1);
        assert_eq!(w.files(), 2);
    }

    #[test]
    fn a_blocked_folder_is_reported_in_the_window() {
        let w = World::new(Some(access::READ));
        std::fs::write(w.run(), "a file where the folder should be").unwrap();
        let h = Host::new();
        let last = || h.shared.agent.last.lock().unwrap().clone().map(|l| l.1).unwrap_or_default();
        wait("a message", || last().contains("blocks agent access"));
        assert!(!h.shared.agent.listening.load(Relaxed));
    }

    /// Requests as fast as one client can write them must not disturb the audio.
    #[test]
    fn a_flood_does_not_reach_the_audio_thread() {
        let _w = World::new(Some(access::READ));
        let h = Host::new();
        let (mut s, r, token) = dial();
        say(&mut s, &hello(&token));
        let drain = thread::spawn(move || r.lines().map_while(Result::ok).count());
        let get = json!({ "id": 2, "method": "get", "params": { "instance": h.id() } }).to_string();
        let (blocks, t) = (h.shared.blocks.load(Relaxed), Instant::now());
        while t.elapsed() < Duration::from_secs(1) {
            say(&mut s, &get);
        }
        let ran = h.shared.blocks.load(Relaxed) - blocks;
        s.shutdown(std::net::Shutdown::Both).unwrap();
        println!("{} answers and {ran} audio blocks in one second", drain.join().unwrap());
        assert!(ran as f32 * 256.0 / 48_000.0 > 1.0, "fell behind real time");
    }
}
