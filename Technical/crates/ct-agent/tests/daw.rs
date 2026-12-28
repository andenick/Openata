//! The finished plugin library in a small CLAP host, and the real program talking to it.
//!
//! Needs `Technical/scripts/bundle.py` first, so it only runs when asked:
//! `cargo test -p ct-agent --test daw -- --ignored`. `COMMON_TONE_CLAP` names another library.
#![cfg(target_os = "linux")]

use clack_extensions::state::{HostState, HostStateImpl};
use clack_extensions::track_info::{HostTrackInfo, HostTrackInfoImpl, PluginTrackInfo, TrackInfo, TrackInfoWriter};
use clack_host::prelude::*;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Flags {
    callback: AtomicBool,
    renamed: AtomicBool,
    unsaved: AtomicBool,
    quit: AtomicBool,
}
struct OnAnyThread(Arc<Flags>);
impl SharedHandler<'_> for OnAnyThread {
    fn request_restart(&self) {}
    fn request_process(&self) {}
    fn request_callback(&self) {
        self.0.callback.store(true, Relaxed);
    }
}
struct OnMainThread(Arc<Flags>);
impl MainThreadHandler<'_> for OnMainThread {}
impl HostTrackInfoImpl for OnMainThread {
    fn get<'a>(&'a self, w: &mut TrackInfoWriter<'_, 'a>) {
        let name: &[u8] = if self.0.renamed.load(Relaxed) { b"Sub bass" } else { b"Bass" };
        w.set(&TrackInfo::new().with_name(Some(name)));
    }
}
impl HostStateImpl for OnMainThread {
    fn mark_dirty(&self) {
        self.0.unsaved.store(true, Relaxed);
    }
}
struct Daw;
impl HostHandlers for Daw {
    type Shared<'a> = OnAnyThread;
    type MainThread<'a> = OnMainThread;
    type AudioProcessor<'a> = ();
    fn declare_extensions(b: &mut HostExtensions<Self>, _: &OnAnyThread) {
        b.register::<HostTrackInfo>().register::<HostState>();
    }
}

fn library() -> PathBuf {
    let built = || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Outputs/plugins/CommonTone.clap");
    std::env::var_os("COMMON_TONE_CLAP").map_or_else(built, PathBuf::from)
}
fn threads() -> usize {
    let all = std::fs::read_dir("/proc/self/task").unwrap().flatten();
    all.filter(|t| std::fs::read_to_string(t.path().join("comm")).is_ok_and(|n| n.starts_with("common-tone"))).count()
}
fn run(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_common-tone")).args(args).arg("--json").env("COMMON_TONE_HOME", home).output().unwrap()
}
fn ask(home: &Path, args: &[&str]) -> Value {
    let o = run(home, args);
    assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stdout));
    serde_json::from_slice(&o.stdout).unwrap()
}

/// Plays a sine through the plugin in about real time, as a DAW's audio thread would.
fn play(p: StoppedPluginAudioProcessor<Daw>, flags: &Flags) -> StoppedPluginAudioProcessor<Daw> {
    const N: usize = 480;
    let mut p = p.start_processing().unwrap();
    let (mut ins, mut outs) = (AudioPorts::with_capacity(2, 1), AudioPorts::with_capacity(2, 1));
    let start = Instant::now();
    let mut n = 0usize;
    while !flags.quit.load(Relaxed) {
        let wave: [f32; N] = std::array::from_fn(|i| 0.25 * ((n * N + i) as f32 * 0.02).sin());
        let (mut a, mut b) = ([wave; 2], [[0.0f32; N]; 2]);
        let input = ins.with_input_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f32_input_only(a.iter_mut().map(InputChannel::variable)),
        }]);
        let mut output = outs.with_output_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f32_output_only(b.iter_mut().map(|c| c.as_mut_slice())),
        }]);
        let mut sent = EventBuffer::new();
        p.process(&input, &mut output, &InputEvents::empty(), &mut OutputEvents::from_buffer(&mut sent), None, None).unwrap();
        n += 1;
        std::thread::sleep((start + Duration::from_millis(10) * n as u32).saturating_duration_since(Instant::now()));
    }
    p.stop_processing()
}

#[test]
#[ignore = "needs the library from bundle.py"]
fn a_loaded_plugin_answers_the_program() {
    let home = std::env::temp_dir().join(format!("ctd-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    // SAFETY: the only test in this process, and no other thread runs yet.
    unsafe { std::env::set_var("COMMON_TONE_HOME", &home) };
    let info = HostInfo::new("Test DAW", "Test", "https://example.com", "1").unwrap();
    let open = |entry: &PluginEntry, flags: &Arc<Flags>| {
        let (a, b) = (flags.clone(), flags.clone());
        PluginInstance::<Daw>::new(|_| OnAnyThread(a), |_| OnMainThread(b), entry, c"org.common-tone.keel", &info).unwrap()
    };
    // SAFETY: our own library, built from this checkout.
    let entry = unsafe { PluginEntry::load(library()) }.expect("run Technical/scripts/bundle.py first");

    // Off until the user says otherwise: no thread, no folder, no answer.
    let quiet = Arc::new(Flags::default());
    let closed = open(&entry, &quiet);
    std::thread::sleep(Duration::from_millis(100));
    assert!(threads() == 0 && !home.join("run").exists());
    assert_eq!(ask(&home, &["list"])["total"], 0);
    drop(closed);

    ask(&home, &["agent", "enable"]);
    let flags = Arc::new(Flags::default());
    let mut plugin = open(&entry, &flags);
    let config = PluginAudioConfiguration { sample_rate: 48_000.0, min_frames_count: 1, max_frames_count: 480 };
    let audio = plugin.activate(|_, _| (), config).unwrap();
    let f = flags.clone();
    let audio = std::thread::spawn(move || play(audio, &f));
    let id = {
        let t = Instant::now();
        loop {
            let v = ask(&home, &["list", "--detailed"]);
            if v["instances"][0]["processing"] == true {
                assert_eq!((&v["instances"][0]["host"], &v["instances"][0]["track"]), (&"Test DAW".into(), &"Bass".into()), "{v}");
                break v["instances"][0]["instance"].as_str().unwrap().to_string();
            }
            assert!(t.elapsed() < Duration::from_secs(10), "{v}");
        }
    };
    // The host announces a new track name.
    flags.renamed.store(true, Relaxed);
    let track: PluginTrackInfo = plugin.plugin_shared_handle().get_extension().unwrap();
    track.changed(&plugin.plugin_handle());
    assert_eq!(ask(&home, &["list"])["instances"][0]["track"], "Sub bass");

    let before = ask(&home, &["measure", &id, "--seconds", "1"]);
    let v = ask(&home, &["set", &id, "gain=-6 dB", "--reason", "test"]);
    assert_eq!(v["status"], "landed", "{v}");
    let after = ask(&home, &["measure", &id, "--seconds", "1", "--since", v["transaction"].as_str().unwrap()]);
    let level = |v: &Value| v["output"]["true_peak_dbtp"].as_f64().unwrap();
    let change = level(&after) - level(&before);
    assert!((change + 6.0).abs() < 0.3, "{change} dB");
    // Movement is not a host parameter, so the plugin has to ask for the session to be saved.
    flags.callback.store(false, Relaxed);
    let v = ask(&home, &["set", &id, "--movement", r#"{"routes": [{"from": "lfo1", "to": "gain", "depth": -0.1}]}"#]);
    assert_eq!(v["movement_changed"][0], "lfo1 to gain", "{v}");
    assert!(flags.callback.load(Relaxed), "the host was not woken");
    plugin.call_on_main_thread_callback();
    assert!(flags.unsaved.load(Relaxed), "the session does not know it changed");
    let v = ask(&home, &["undo", &id, v["transaction"].as_str().unwrap()]);
    assert_eq!(v["status"], "landed", "{v}");
    assert_eq!(ask(&home, &["get", &id, "gain"])["values"]["gain"], "-6.0 dB", "only the last step went back");
    ask(&home, &["undo", &id]);
    assert_eq!(ask(&home, &["get", &id, "gain"])["values"]["gain"], "0.0 dB");

    // Closing and unloading leaves nothing behind, although access is still on.
    assert_eq!(threads(), 1);
    flags.quit.store(true, Relaxed);
    plugin.deactivate(audio.join().unwrap());
    drop(plugin);
    drop(entry);
    assert_eq!(threads(), 0);
    assert_eq!(std::fs::read_dir(home.join("run")).map_or(0, |d| d.count()), 0);
    assert_eq!(ask(&home, &["list"])["total"], 0);
    std::fs::remove_dir_all(&home).unwrap();
}
