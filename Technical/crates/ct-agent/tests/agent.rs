//! The real program against real engines that process sound in this process, and its commands
//! with no engine at all.

use ct_bridge::{Instance, offline, settings};
use ct_core::{Engine, Shared, Transport, access};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const EXE: &str = env!("CARGO_BIN_EXE_common-tone");

fn new_home(name: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("cta-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    home
}

/// One Keel in a pretend DAW track, playing a drum loop at about real time.
struct Track {
    shared: Arc<Shared>,
    instance: Option<Instance>,
    quit: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}
impl Track {
    fn new(name: &str) -> Self {
        let def = &ct_registry::find("keel").unwrap().def;
        let shared = Arc::new(Shared::new(def.params));
        let instance = Instance::register(def, shared.clone(), "Test DAW".into());
        instance.set_track_name(Some(name.into()));
        let quit = Arc::new(AtomicBool::new(false));
        let (sh, q) = (shared.clone(), quit.clone());
        let thread = thread::spawn(move || {
            let mut engine = Engine::new(def, sh.clone());
            engine.prepare(48_000.0);
            let sound = offline::source("drum_loop", 4.0, 48_000.0, 120.0).unwrap();
            let start = Instant::now();
            let (mut n, mut sent) = (0usize, Vec::with_capacity(64));
            while !q.load(Relaxed) {
                let at = n * 480 % (sound.len() - 480);
                let (mut l, mut r) = (sound.l[at..at + 480].to_vec(), sound.r[at..at + 480].to_vec());
                engine.process(&mut l, &mut r, None, &[], Transport { playing: true, bpm: 120.0, ..Default::default() }, &mut sent);
                while sh.edits.pop().is_some() {}
                n += 1;
                thread::sleep((start + Duration::from_millis(10) * n as u32).saturating_duration_since(Instant::now()));
            }
        });
        Self { shared, instance: Some(instance), quit, thread: Some(thread) }
    }
    fn plain(&self, id: &str) -> f32 {
        let def = &ct_registry::find("keel").unwrap().def;
        self.shared.plain(def.params.iter().position(|p| p.id == id).unwrap())
    }
}
impl Drop for Track {
    fn drop(&mut self) {
        self.instance.take();
        self.quit.store(true, Relaxed);
        let _ = self.thread.take().unwrap().join();
    }
}

/// An MCP client that reads every line the server prints.
struct Mcp {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: mpsc::Receiver<String>,
    next: u64,
    /// Sent with every request by clients of the 2026-07-28 generation.
    meta: Option<Value>,
}
impl Mcp {
    fn start(home: &Path, modern: bool) -> Self {
        let mut child = Command::new(EXE).arg("mcp").env("COMMON_TONE_HOME", home).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (tx, lines) = mpsc::channel();
        let out = BufReader::new(child.stdout.take().unwrap());
        thread::spawn(move || out.lines().map_while(Result::ok).try_for_each(|l| tx.send(l)));
        let info = json!({ "name": "test-agent", "version": "1" });
        let meta = modern.then(|| {
            json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientInfo": info,
                    "io.modelcontextprotocol/clientCapabilities": {} })
        });
        let mut m = Self { stdin: child.stdin.take(), child, lines, next: 1, meta };
        if !modern {
            let r = m.request("initialize", json!({ "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": info })).unwrap();
            assert_eq!(r["protocolVersion"], "2025-11-25");
            assert!(r["instructions"].as_str().unwrap().contains("You cannot hear"));
            m.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        }
        m
    }
    fn send(&mut self, v: Value) {
        writeln!(self.stdin.as_mut().unwrap(), "{v}").unwrap();
    }
    fn request(&mut self, method: &str, mut params: Value) -> Result<Value, Value> {
        let id = self.next;
        self.next += 1;
        if let Some(m) = &self.meta {
            params["_meta"] = m.clone();
        }
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let line = self.lines.recv_timeout(Duration::from_secs(60)).expect("an answer");
            let v: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("not JSON-RPC on stdout: {e}: {line}"));
            assert_eq!(v["jsonrpc"], "2.0");
            if v["id"] == id {
                return v.get("result").cloned().ok_or_else(|| v["error"].clone());
            }
        }
    }
    /// The structured result, or the error a model would read.
    fn call(&mut self, tool: &str, args: Value) -> Result<Value, Value> {
        let r = self.request("tools/call", json!({ "name": tool, "arguments": args })).expect("a tool result, not a protocol error");
        let v = r["structuredContent"].clone();
        assert_eq!(serde_json::from_str::<Value>(r["content"][0]["text"].as_str().unwrap()).unwrap(), v, "text and data agree");
        if r["isError"] == true { Err(v) } else { Ok(v) }
    }
    /// Closes stdin and returns how long the program took to end.
    fn hang_up(mut self) -> Duration {
        self.stdin.take();
        let t = Instant::now();
        assert!(self.child.wait().unwrap().success());
        t.elapsed()
    }
}

/// The whole conversation of the guide, over both protocol generations. One test, because the
/// bridge and its folder belong to the process.
#[test]
fn an_agent_works_on_running_plugins() {
    let home = new_home("live");
    // SAFETY: the only test in this process that reads or writes the environment.
    unsafe { std::env::set_var("COMMON_TONE_HOME", &home) };

    let closed = Track::new("Private");
    let mut m = Mcp::start(&home, false);
    let v = m.call("ct_find", json!({})).unwrap();
    assert_eq!(v["total"], 0);
    assert!(v["why"].as_str().unwrap().contains("Ask the user"));

    settings::set_default_access(access::CONTROL).unwrap();
    let (bass, voice) = (Track::new("Bass"), Track::new("Voice"));
    let start = Instant::now();
    while !(bass.shared.agent.listening.load(Relaxed) && voice.shared.agent.listening.load(Relaxed)) {
        assert!(start.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(5));
    }

    let tools = m.request("tools/list", json!({})).unwrap();
    let names: Vec<&str> = tools["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["ct_find", "ct_describe", "ct_get", "ct_measure", "ct_try", "ct_set", "ct_undo", "ct_preset", "ct_render"]);
    for t in tools["tools"].as_array().unwrap() {
        let a = &t["annotations"];
        assert!(["readOnlyHint", "destructiveHint", "idempotentHint", "openWorldHint"].iter().all(|h| a[h].is_boolean()), "{t}");
        assert_eq!(t["inputSchema"]["additionalProperties"], false);
    }

    let v = m.call("ct_find", json!({})).unwrap();
    assert_eq!(v["total"], 2, "the closed one stays hidden: {v}");
    let v = m.call("ct_find", json!({ "query": "bass" })).unwrap();
    assert_eq!((&v["total"], &v["instances"][0]["track"]), (&json!(1), &json!("Bass")), "{v}");
    assert_eq!(m.call("ct_find", json!({ "query": "stereo width" })).unwrap()["total"], 2, "both are good for that");
    let id = v["instances"][0]["instance"].as_str().unwrap().to_string();

    let v = m.call("ct_describe", json!({ "plugin": "keel", "params": ["gain", "width"] })).unwrap();
    assert_eq!((&v["params"][0]["unit"], &v["params"][0]["max"]), (&json!("dB"), &json!(36)));

    let before = m.call("ct_measure", json!({ "instance": id, "seconds": 2 })).unwrap();
    let lufs = |v: &Value| v["output"]["integrated_lufs"].as_f64().unwrap_or_else(|| panic!("no level in {v}"));
    assert!(before["effect"]["loudness_lu"].as_f64().unwrap().abs() < 0.1);

    let v = m.call("ct_try", json!({ "instance": id, "seconds": 2, "candidates": [
        { "changes": [{ "id": "gain", "value": "-6 dB" }] }, { "changes": [{ "id": "gain", "value": -12 }] }] })).unwrap();
    let tried = |k: usize| v["candidates"][k]["against_current"]["loudness_lu"].as_f64().unwrap();
    assert!((tried(0) + 6.0).abs() < 0.1 && (tried(1) + 12.0).abs() < 0.1, "{v}");
    assert_eq!(bass.plain("gain"), 0.0, "trying changes nothing");

    // Mistakes come back as text a model can act on, and nothing moves.
    for (id_, value, code, says) in [
        ("gian", json!(-6), "unknown_param", "gain (-36.0 dB to"),
        ("gain", json!("-6 Hz"), "wrong_unit", "dB"),
        ("gain", json!(-99), "out_of_range", "-36"),
        ("listen", json!("Middle"), "bad_value", "Mid"),
        ("gain", json!("30 dB"), "level_jump", "limit"),
        ("width", json!(0.3), "ambiguous", "30 %"),
    ] {
        let e = m.call("ct_set", json!({ "instance": id, "reason": "test", "changes": [{ "id": "width", "value": "50 %" }, { "id": id_, "value": value }] })).unwrap_err();
        assert_eq!(e["code"], code, "{e}");
        assert!(e["message"].as_str().unwrap().contains(says), "{e}");
    }
    assert_eq!(bass.plain("width"), 1.0);

    let v = m.call("ct_set", json!({ "instance": id, "reason": "make room for the voice", "changes": [{ "id": "gain", "value": "-6 dB" }, { "id": "width", "value": "50 %" }] })).unwrap();
    assert_eq!(v["status"], "landed", "{v}");
    let tx = v["transaction"].as_str().unwrap().to_string();
    assert!((bass.plain("gain") + 6.0).abs() < 1e-3 && (bass.plain("width") - 0.5).abs() < 1e-3);
    assert_eq!(voice.plain("gain"), 0.0, "the other track is untouched");
    let shown = bass.shared.agent.last.lock().unwrap().clone();
    assert!(format!("{shown:?}").contains("test-agent"), "the window names the agent: {shown:?}");

    let after = m.call("ct_measure", json!({ "instance": id, "seconds": 2, "since_transaction": tx, "compare_to": before["measurement"] })).unwrap();
    let change = after["effect"]["loudness_lu"].as_f64().unwrap();
    assert!((-7.5..-5.5).contains(&change), "the sound is quieter: {change}");
    assert!(lufs(&after) < lufs(&before) - 4.0);
    eprintln!("live: {} LUFS before, {} after -6 dB and half width", lufs(&before), lufs(&after));

    // A second client of the newer protocol generation sees the same state.
    let mut n = Mcp::start(&home, true);
    let d = n.request("server/discover", json!({})).unwrap();
    assert!(d["supportedVersions"].as_array().unwrap().contains(&json!("2026-07-28")), "{d}");
    let t = n.request("tools/list", json!({})).unwrap();
    assert!(t["resultType"].is_string() && t["ttlMs"].is_number() && t["cacheScope"].is_string(), "{:?}", t.as_object().unwrap().keys());
    let v = n.call("ct_get", json!({ "instance": id, "params": ["gain"], "format": "detailed" })).unwrap();
    assert_eq!(v["values"][0]["changed_by"], tx.as_str());
    let v = n.call("ct_undo", json!({ "instance": id, "transaction": tx })).unwrap();
    assert_eq!(v["status"], "landed", "{v}");
    assert!(bass.plain("gain").abs() < 1e-3 && (bass.plain("width") - 1.0).abs() < 1e-3);
    let v = n.call("ct_measure", json!({ "instance": id, "seconds": 2, "since_transaction": v["transaction"] })).unwrap();
    assert!(v["effect"]["loudness_lu"].as_f64().unwrap().abs() < 0.1, "{v}");

    // Movement is a change like any other.
    let slow = json!({ "lfo1": { "length": "1 bar" }, "routes": [{ "from": "lfo1", "to": "gain", "depth": -0.05 }] });
    let v = n.call("ct_set", json!({ "instance": id, "reason": "breathe", "movement": slow })).unwrap();
    assert_eq!(v["status"], "landed", "{v}");
    assert!(!bass.shared.movement().is_idle() && voice.shared.movement().is_idle());
    let got = n.call("ct_get", json!({ "instance": id })).unwrap();
    assert_eq!(got["movement"]["routes"], slow["routes"], "{got}");
    let v = n.call("ct_undo", json!({ "instance": id, "transaction": v["transaction"] })).unwrap();
    assert!(v["status"] == "landed" && bass.shared.movement().is_idle(), "{v}");

    // The user takes control back.
    bass.shared.agent.access.store(access::READ, Relaxed);
    let e = n.call("ct_set", json!({ "instance": id, "reason": "test", "changes": [{ "id": "gain", "value": -1 }] })).unwrap_err();
    assert_eq!(e["code"], "read_only");
    let e = n.call("ct_preset", json!({ "action": "save", "instance": id, "name": "../../evil" })).unwrap_err();
    assert_eq!(e["code"], "read_only");
    bass.shared.agent.access.store(access::CONTROL, Relaxed);
    let e = n.call("ct_preset", json!({ "action": "save", "instance": id, "name": "../../evil" })).unwrap_err();
    assert_eq!(e["code"], "bad_name");

    // Hanging up in the middle of a long measurement does not leave the program running.
    n.send(json!({ "jsonrpc": "2.0", "id": 99, "method": "tools/call", "params": { "name": "ct_measure", "arguments": { "instance": id, "seconds": 20 }, "_meta": n.meta } }));
    thread::sleep(Duration::from_millis(300));
    let t = n.hang_up();
    assert!(t < Duration::from_secs(8), "{t:?}");
    let t = m.hang_up();
    assert!(t < Duration::from_secs(3), "nothing was in progress: {t:?}");
    drop((closed, bass, voice));
    ct_bridge::shutdown();
    assert_eq!(std::fs::read_dir(home.join("run")).map_or(0, |d| d.count()), 0, "nothing left behind");
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn everything_offline_works_without_a_daw() {
    let home = new_home("offline");
    let mut m = Mcp::start(&home, true);
    let v = m.call("ct_find", json!({ "scope": "catalogue", "query": "stereo width" })).unwrap();
    assert!(v["plugins"].as_array().unwrap().iter().any(|p| p["plugin"] == "keel"), "{v}");

    // Every preset a search or a kit names can be read under that name.
    let v = m.call("ct_find", json!({ "scope": "presets", "query": "vocals" })).unwrap();
    let hit = &v["presets"][0];
    let r = m.call("ct_preset", json!({ "action": "read", "plugin": hit["plugin"], "name": hit["preset"] })).unwrap();
    assert!(r["settings"].is_object() || r["settings"].is_string(), "{r}");
    let v = m.call("ct_find", json!({ "scope": "kits" })).unwrap();
    let k = m.call("ct_describe", json!({ "kit": v["kits"][0]["kit"] })).unwrap();
    assert!(k["tracks"][0]["chain"][0]["plugin"].is_string(), "{k}");
    assert_eq!(m.call("ct_describe", json!({})).unwrap_err()["code"], "bad_request");

    let r = m.request("tools/call", json!({ "name": "ct_render", "arguments": { "plugin": "keel", "source": "pink", "seconds": 2, "changes": [{ "id": "gain", "value": "-6 dB" }] } })).unwrap();
    let v = &r["structuredContent"];
    assert_eq!(v["effect"]["loudness_lu"], -6.0, "{v}");
    let path = PathBuf::from(v["path"].as_str().unwrap());
    assert_eq!(path, home.join("Renders/keel-1.wav"));
    let link = r["content"].as_array().unwrap().last().unwrap();
    assert_eq!((&link["type"], &link["name"]), (&json!("resource_link"), &json!("keel-1.wav")));

    let v = m.call("ct_render", json!({ "plugin": "squeeze", "write_wav": false, "changes": [{ "id": "threshold", "value": "-30 dB" }] })).unwrap();
    assert!(v["meters"]["average_reduction"]["max"].as_f64().unwrap() > 2.0, "{}", v["meters"]);

    // The file of one render feeds the next.
    let v = m.call("ct_render", json!({ "plugin": "keel", "source": "keel-1.wav", "changes": [{ "id": "gain", "value": 6 }], "file": "back up" })).unwrap();
    assert_eq!((&v["heard_on"], &v["effect"]["loudness_lu"]), (&json!("keel-1.wav"), &json!(6.0)));

    let kept = std::fs::read(&path).unwrap();
    let mut again = json!({ "plugin": "keel", "source": "sine_1k", "seconds": 1, "file": "keel-1.wav" });
    assert_eq!(m.call("ct_render", again.clone()).unwrap_err()["code"], "exists");
    assert_eq!(std::fs::read(&path).unwrap(), kept);
    again["overwrite"] = true.into();
    m.call("ct_render", again).unwrap();
    assert_ne!(std::fs::read(&path).unwrap(), kept);

    for name in ["../out.wav", "/tmp/out.wav", "a/../../b", "..", "C:\\x.wav"] {
        let e = m.call("ct_render", json!({ "plugin": "keel", "seconds": 0.5, "file": name, "overwrite": true })).unwrap_err();
        assert_eq!(e["code"], "bad_name", "{name}");
    }
    let e = m.call("ct_render", json!({ "plugin": "keel", "source": "../../etc/x.wav" })).unwrap_err();
    assert_eq!(e["code"], "bad_name");
    // A link planted in the folder is replaced, not followed.
    #[cfg(unix)]
    {
        let outside = home.join("precious");
        std::fs::write(&outside, "keep").unwrap();
        std::os::unix::fs::symlink(&outside, home.join("Renders/link.wav")).unwrap();
        m.call("ct_render", json!({ "plugin": "keel", "seconds": 0.5, "file": "link", "overwrite": true })).unwrap();
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "keep");
    }

    let v = m.call("ct_render", json!({ "plugin": "thud", "notes": "C1@0:1 C1@1:1", "write_wav": false })).unwrap();
    assert!(v["path"].is_null() && v["output"]["integrated_lufs"].is_number(), "{v}");
    let e = m.call("ct_render", json!({ "plugin": "thud", "notes": "H1@0:1" })).unwrap_err();
    assert_eq!(e["code"], "bad_notes");
    let e = m.call("ct_describe", json!({ "plugin": "keal" })).unwrap_err();
    assert!(e["message"].as_str().unwrap().contains("keel"));
    let e = m.request("tools/call", json!({ "name": "ct_delete", "arguments": {} })).unwrap_err();
    assert_eq!(e["code"], -32602);
    m.hang_up();
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn the_command_line_does_the_same() {
    let home = new_home("cli");
    let run = |args: &[&str]| {
        let o = Command::new(EXE).args(args).env("COMMON_TONE_HOME", &home).output().unwrap();
        (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    };
    let json = |args: &[&str]| -> Value {
        let (code, out, err) = run(&[args, &["--json"]].concat());
        assert_eq!(code, 0, "{args:?}: {out}{err}");
        serde_json::from_str(&out).unwrap()
    };
    let file = |n: &str| home.join(n).display().to_string();

    assert_eq!(json(&["agent", "status"])["default_access"], "off");
    assert_eq!(json(&["agent", "enable", "--read-only"])["default_access"], "read");
    assert_eq!(json(&["agent", "enable"])["default_access"], "control");
    assert_eq!(json(&["agent", "disable"])["default_access"], "off");

    let (a, b) = (file("a.wav"), file("b.wav"));
    json(&["render", "--plugin", "keel", "--source", "chord", "--seconds", "3", "--out", &a]);
    json(&["render", "--plugin", "keel", "--in", &a, "--set", "gain=-3 dB", "--set", "width=0", "--out", &b]);
    let v = json(&["compare", &a, &b]);
    assert_eq!(v["after"]["correlation"], 1.0);
    let l = v["difference"]["loudness_lu"].as_f64().unwrap();
    assert!((-6.5..-5.5).contains(&l), "-3 dB of gain, and as much again because the sides are gone: {l}");
    assert_eq!(json(&["analyse", &b])["seconds"], 3.0);
    let (code, _, err) = run(&["render", "--plugin", "keel", "--in", &a, "--out", &b]);
    assert!(code == 1 && err.contains("exists already"), "{err}");
    json(&["render", "--plugin", "thud", "--notes", "C1@0:1 D1@0.5:1", "--out", &file("drum.wav")]);

    let (code, out, _) = run(&["render", "--plugin", "keel", "--set", "gian=1", "--json"]);
    assert_eq!(code, 1);
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap()["error"]["code"], "unknown_param");
    let (code, out, _) = run(&["render", "--plugin", "keel", "--set", "width=80", "--json"]);
    assert_eq!((code, &serde_json::from_str::<Value>(&out).unwrap()["error"]["code"]), (1, &json!("ambiguous")));
    let v = json(&["render", "--plugin", "keel", "--seconds", "1", "--set", "width=80%", "--out", &file("moving.wav"), "--movement",
        r#"{"routes": [{"from": "lfo1", "to": "gain", "depth": -0.1}]}"#]);
    assert_eq!((&v["settings"]["width"], &v["movement"]["routes"][0]["to"]), (&json!("80 %"), &json!("gain")), "{v}");
    let name = json(&["kits", "house"])["kits"][0]["kit"].as_str().unwrap().to_string();
    assert!(json(&["kit", &name])["tracks"].is_array());
    assert!(json(&["presets", "drums"])["total"].as_u64().unwrap() > 0);
    let (code, out, _) = run(&["describe", "keel"]);
    assert!(code == 0 && out.contains("mono_below"), "{out}");
    let (code, out, err) = run(&["mcp"]);
    assert!(code == 0 && out.is_empty() && err.is_empty(), "a closed stdin is not an error: {err}");
    let (code, _, err) = run(&["get", "keel-000000"]);
    assert!(code == 1 && err.contains("No running plugin"), "{err}");

    json(&["screenshot", "--plugin", "keel", "--out", &file("keel.png")]);
    assert!(std::fs::read(file("keel.png")).unwrap().starts_with(b"\x89PNG"));
    std::fs::remove_dir_all(&home).unwrap();
}
