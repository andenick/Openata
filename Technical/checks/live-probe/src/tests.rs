//! The probes in a small CLAP host.

use crate::{
    entry::Entry,
    plugins::{all, probe::*},
    record::{N, Record, report},
    ruler::fill,
};
use clack_extensions::{audio_ports::*, latency::*, note_ports::*, params::*, state::*};
use clack_host::{
    events::{Match, event_types::*},
    prelude::*,
};
use std::{
    ffi::CString,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
};

#[derive(Default)]
struct Seen {
    callback: AtomicBool,
    restart: AtomicBool,
    latency: AtomicU32,
    rescans: AtomicU32,
    flags: AtomicU32,
}
struct Any(Arc<Seen>);
struct Here(Arc<Seen>);
impl SharedHandler<'_> for Any {
    fn request_restart(&self) {
        self.0.restart.store(true, Relaxed);
    }
    fn request_process(&self) {}
    fn request_callback(&self) {
        self.0.callback.store(true, Relaxed);
    }
}
impl HostParamsImplShared for Any {
    fn request_flush(&self) {}
}
impl MainThreadHandler<'_> for Here {}
impl HostParamsImplMainThread for Here {
    fn rescan(&self, flags: ParamRescanFlags) {
        self.0.rescans.fetch_add(1, Relaxed);
        self.0.flags.fetch_or(flags.bits(), Relaxed);
    }
    fn clear(&self, _: ClapId, _: ParamClearFlags) {}
}
impl HostLatencyImpl for Here {
    fn changed(&self) {
        self.0.latency.fetch_add(1, Relaxed);
    }
}
impl HostStateImpl for Here {
    fn mark_dirty(&self) {}
}
struct Daw;
impl HostHandlers for Daw {
    type Shared<'a> = Any;
    type MainThread<'a> = Here;
    type AudioProcessor<'a> = ();
    fn declare_extensions(b: &mut HostExtensions<Self>, _: &Any) {
        b.register::<HostParams>().register::<HostLatency>().register::<HostState>();
    }
}

/// One open plugin. A block is 512 samples unless the test says otherwise.
struct Open {
    plugin: PluginInstance<Daw>,
    params: PluginParams,
    seen: Arc<Seen>,
    record: Arc<Record>,
    audio: Option<StartedPluginAudioProcessor<Daw>>,
    song: u64,
}
fn open(which: usize) -> Open {
    let entry = PluginEntry::load_from_clack::<Entry>(c"").unwrap();
    let info = HostInfo::new("Test host", "Test", "https://example.com", "1.2").unwrap();
    let seen = Arc::new(Seen::default());
    let (a, b) = (seen.clone(), seen.clone());
    let id = CString::new(all()[which].id).unwrap();
    let mut plugin = PluginInstance::<Daw>::new(|_| Any(a), |_| Here(b), &entry, &id, &info).unwrap();
    let params = plugin.plugin_handle().get_extension().unwrap();
    Open { plugin, params, seen, record: Record::newest_here(), audio: None, song: 0 }
}
impl Open {
    fn start(&mut self) {
        let config = PluginAudioConfiguration { sample_rate: 48_000.0, min_frames_count: 1, max_frames_count: 1024 };
        self.audio = Some(self.plugin.activate(|_, _| (), config).unwrap().start_processing().unwrap());
    }
    fn stop(&mut self) {
        self.plugin.deactivate(self.audio.take().unwrap().stop_processing());
    }
    /// Plays one block of `input` on every input and returns the left output.
    fn play(&mut self, input: &[f32], events: &EventBuffer, sent: &mut EventBuffer) -> Vec<f32> {
        self.play_all::<1>(input, events, sent).swap_remove(0)
    }
    /// The left side of every output.
    fn play_all<const OUTS: usize>(&mut self, input: &[f32], events: &EventBuffer, sent: &mut EventBuffer) -> Vec<Vec<f32>> {
        let n = input.len();
        let (mut ins, mut outs) = (AudioPorts::with_capacity(2, 1), AudioPorts::with_capacity(2 * OUTS, OUTS));
        let (mut a, mut b) = ([input.to_vec(), input.to_vec()], [(); OUTS].map(|_| [vec![9.0; n], vec![9.0; n]]));
        let input = ins.with_input_buffers([AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f32_input_only(a.iter_mut().map(|c| InputChannel::variable(c.as_mut_slice()))),
        }]);
        let mut output = outs.with_output_buffers(b.iter_mut().map(|b| AudioPortBuffer {
            latency: 0,
            channels: AudioPortBufferType::f32_output_only(b.iter_mut().map(|c| c.as_mut_slice())),
        }));
        let audio = self.audio.as_mut().unwrap();
        audio.process(&input, &mut output, &events.as_input(), &mut sent.as_output(), Some(self.song), None).unwrap();
        self.song += n as u64;
        b.into_iter().map(|[left, _]| left).collect()
    }
    fn set(&mut self, id: u32, v: f64) {
        let mut e = EventBuffer::new();
        e.push(&ParamValueEvent::new(0, ClapId::new(id), Pckn::match_all(), v));
        self.play(&[0.0; 512], &e, &mut EventBuffer::new());
        self.idle();
    }
    fn idle(&mut self) {
        while self.seen.callback.swap(false, Relaxed) {
            self.plugin.call_on_main_thread_callback();
        }
    }
    fn info(&mut self, index: u32) -> (u32, String, ParamInfoFlags) {
        let mut buf = ParamInfoBuffer::new();
        let i = self.params.get_info(&self.plugin.plugin_handle(), index, &mut buf).unwrap();
        (i.id.get(), String::from_utf8(i.name.to_vec()).unwrap(), i.flags)
    }
    fn value(&mut self, id: u32) -> f64 {
        self.params.get_value(&self.plugin.plugin_handle(), ClapId::new(id)).unwrap()
    }
    fn text(&mut self, id: u32) -> String {
        let v = self.value(id);
        let mut buf = [0; 128];
        let t = self.params.value_to_text(&self.plugin.plugin_handle(), ClapId::new(id), v, &mut buf).unwrap();
        String::from_utf8(t.to_vec()).unwrap()
    }
    fn count(&mut self) -> u32 {
        self.params.count(&self.plugin.plugin_handle())
    }
}

#[test]
fn the_host_sees_what_the_readme_says() {
    let mut p = open(0);
    assert_eq!(p.count(), 32);
    let all: Vec<_> = (0..32).map(|i| p.info(i)).collect();
    assert_eq!((all[7].1.as_str(), all[8].0, all[8].1.as_str(), all[9].0), ("Knob 8", MODE_ID, "Mode", 8));
    let hand: Vec<_> = all.iter().filter(|p| !p.2.contains(ParamInfoFlags::IS_AUTOMATABLE)).map(|p| p.1.as_str()).collect();
    assert_eq!(hand, ["Not automatable"]);
    for (i, n) in [(24, 16), (25, 24), (26, 32), (27, 48), (28, 64)] {
        assert_eq!(all[i].1, fill("Name ", n));
    }
    assert_eq!([31, 32, 33].map(|i| p.text(i - 3)), ["-6.5 dB", "1.25 kHz", "12.5 ms"]);
    assert_eq!(open(1).count(), 64);
    let mut many = open(2);
    assert_eq!(many.count(), 128);
    assert_eq!([62, 63, 64].map(|i| many.info(i).1), ["Control 63 one below", "Control 64 the limit", "Control 65 one above"]);
    assert_eq!(crate::plugins::all()[2].plugin.def.name.len(), 60);
}

#[test]
fn a_mode_change_gives_new_texts_and_names_only_when_asked() {
    use ParamRescanFlags as F;
    let mut p = open(0);
    p.start();
    let lengths = MODES.map(|m| m.1);
    for (m, n) in lengths.into_iter().enumerate().rev() {
        p.set(MODE_ID, m as f64);
        assert_eq!((p.text(MODE_ID), p.text(3)), (MODES[m].0.into(), fill("40 ", n)));
    }
    assert_eq!(p.seen.flags.swap(0, Relaxed), (F::VALUES | F::TEXT).bits());
    assert_eq!(p.info(0).1, "Knob 1");
    p.set(AFTER as u32, 1.0);
    p.set(MODE_ID, 2.0);
    assert_eq!(p.seen.flags.swap(0, Relaxed), (F::VALUES | F::TEXT | F::INFO).bits());
    assert_eq!(p.info(0).1, "Twelve 1");
    p.set(AFTER as u32, 3.0);
    p.set(MODE_ID, 1.0);
    assert_eq!((p.seen.flags.swap(0, Relaxed), p.info(0).1), (0, "Twelve 1".into()));
    // "Texts, move knobs" also sends every knob, at the place where it is.
    p.set(AFTER as u32, 2.0);
    p.set(MODE_ID, 0.0);
    let mut sent = EventBuffer::new();
    p.play(&[0.0; 512], &EventBuffer::new(), &mut sent);
    let moved = sent.iter().filter_map(|e| e.as_event::<ParamValueEvent>()).filter_map(|e| Some(e.param_id()?.get()));
    assert_eq!(moved.collect::<Vec<_>>(), [0, 1, 2, 3, 4, 5, 6, 7]);
}

#[test]
fn a_mode_picked_in_the_window_reaches_the_host_once() {
    let mut p = open(0);
    p.start();
    p.record.picked.store(4, Relaxed);
    let mut sent = EventBuffer::new();
    p.play(&[0.0; 512], &EventBuffer::new(), &mut sent);
    let got: Vec<_> = sent.iter().filter_map(|e| e.as_event::<ParamValueEvent>()).map(|e| (e.param_id().unwrap().get(), e.value())).collect();
    assert_eq!((got, p.value(MODE_ID)), (vec![(MODE_ID, 3.0)], 3.0));
    assert_eq!((p.record.get(N::ModeByWindow), p.record.get(N::ModeByHost)), (1, 0));
}

#[test]
fn a_macro_that_pulls_a_knob_back_is_seen() {
    let mut p = open(0);
    p.start();
    p.set(OWN as u32, 1.0);
    p.set(0, 0.77);
    p.set(1, 0.66);
    p.set(MODE_ID, 1.0);
    let other = p.value(0);
    assert!((other - 0.77).abs() > 0.1, "a mode has positions of its own");
    assert_eq!(p.record.pulled_back(), 0);
    p.set(0, 0.77);
    assert_eq!((p.record.pulled_back(), p.text(READOUTS.start as u32 + 5)), (1, "1 of 8".into()));
    // Turning a knob to a new place is no pull back.
    p.set(1, 0.2);
    assert_eq!(p.record.pulled_back(), 1);
    p.set(MODE_ID, 0.0);
    assert!((p.value(1) - 0.66).abs() < 1e-6 && p.record.pulled_back() == 0);
}

/// Where a click comes out, in samples.
fn delay_of(p: &mut Open) -> usize {
    let mut click = vec![0.0; 512];
    click[0] = 0.5;
    let mut out = p.play(&click, &EventBuffer::new(), &mut EventBuffer::new());
    for _ in 0..10 {
        out.extend(p.play(&[0.0; 512], &EventBuffer::new(), &mut EventBuffer::new()));
    }
    out.iter().position(|x| x.abs() > 0.4).unwrap()
}
fn latency(p: &mut Open) -> usize {
    let l: PluginLatency = p.plugin.plugin_handle().get_extension().unwrap();
    l.get(&p.plugin.plugin_handle()) as usize
}

#[test]
fn the_delay_is_real_and_is_told_both_ways() {
    let mut p = open(0);
    p.start();
    assert_eq!((delay_of(&mut p), latency(&mut p)), (0, 0));
    for (c, n) in [(1, 82), (2, 1024), (3, 4096), (0, 0)] {
        p.set(DELAY as u32, c as f64);
        for _ in 0..40 {
            p.play(&[0.0; 512], &EventBuffer::new(), &mut EventBuffer::new());
        }
        assert!(p.seen.restart.swap(false, Relaxed), "no restart was asked for {n}");
        p.stop();
        std::thread::sleep(std::time::Duration::from_millis(30));
        p.start();
        assert_eq!((delay_of(&mut p), latency(&mut p)), (n, n));
        let gap = p.record.get(N::GapUs);
        assert!((30_000..10_000_000).contains(&gap), "{gap}");
    }
    assert_eq!((p.record.get(N::DelayByRestart), p.record.activates()), (4, 5));
    p.set(VIA as u32, 1.0);
    p.set(DELAY as u32, 2.0);
    assert_eq!((delay_of(&mut p), latency(&mut p), p.seen.latency.load(Relaxed)), (1024, 1024, 1));
    for _ in 0..40 {
        p.play(&[0.0; 512], &EventBuffer::new(), &mut EventBuffer::new());
    }
    assert!(!p.seen.restart.load(Relaxed));
}

#[test]
fn the_tone_is_steady() {
    let mut p = open(0);
    p.start();
    p.set(TONE as u32, 1.0);
    (0..20).for_each(|_| drop(p.play(&[0.0; 512], &EventBuffer::new(), &mut EventBuffer::new())));
    let out = p.play(&[0.0; 960], &EventBuffer::new(), &mut EventBuffer::new());
    let rms = (out.iter().map(|x| x * x).sum::<f32>() / 960.0).sqrt();
    assert!((rms - 0.0707).abs() < 0.002, "{rms}");
}

#[test]
fn the_instrument_hears_its_sidechain_and_tells_the_host() {
    let mut p = open(1);
    p.start();
    p.idle();
    assert_eq!(p.text(0), "silent");
    let loud: Vec<_> = (0..512).map(|i| 0.5 * (i as f32 * 0.1).sin()).collect();
    for _ in 0..60 {
        p.play(&loud, &EventBuffer::new(), &mut EventBuffer::new());
        p.idle();
    }
    assert_eq!(p.text(0), "-6 dB");
    assert_eq!((p.text(1), p.seen.rescans.load(Relaxed)), ("60".into(), 1));
}

#[test]
fn a_chord_that_starts_at_once_is_a_chord() {
    let mut p = open(1);
    p.start();
    let mut e = EventBuffer::new();
    for key in [48u16, 60, 72, 84] {
        e.push(&NoteOnEvent::new(0, Pckn::new(0u16, 1u16, key, Match::All), 1.0));
    }
    p.play(&[0.0; 512], &e, &mut EventBuffer::new());
    (0..10).for_each(|_| drop(p.play(&[0.0; 512], &EventBuffer::new(), &mut EventBuffer::new())));
    let out = p.play(&[0.0; 1024], &EventBuffer::new(), &mut EventBuffer::new());
    let rms = (out.iter().map(|x| x * x).sum::<f32>() / 1024.0).sqrt();
    assert!((rms - 0.08 * 2f32.sqrt()).abs() < 0.01, "{rms}");
}

#[test]
fn calls_blocks_and_notes_are_counted() {
    let mut p = open(1);
    p.start();
    let mut e = EventBuffer::new();
    let note = |ch: u16, id: u32| Pckn::new(0u16, ch, 60u16, id);
    e.push(&NoteOnEvent::new(0, note(2, 7), 0.8));
    e.push(&NoteExpressionEvent::new(0, note(2, 7), NoteExpressionType::Tuning, 0.5));
    e.push(&NoteExpressionEvent::new(0, note(2, 7), NoteExpressionType::Pressure, 0.5));
    e.push(&NoteOnEvent::new(1, Pckn::new(0u16, 3u16, 64u16, Match::All), 0.8));
    e.push(&MidiEvent::new(2, 0, [0xe4, 0, 80]));
    p.play(&[0.0; 500], &e, &mut EventBuffer::new());
    let out = p.play(&[0.0; 64], &EventBuffer::new(), &mut EventBuffer::new());
    assert!(out.iter().any(|x| x.abs() > 1e-3), "the notes make a sound");
    let r = p.record.clone();
    let get = |all: &[N]| all.iter().map(|n| r.get(*n)).collect::<Vec<_>>();
    assert_eq!(get(&[N::Notes, N::NotesWithId, N::NoteChannels, N::LastChannel, N::LastKey, N::MostEvents]), [2, 1, 0b1100, 4, 64, 5]);
    assert_eq!([3, 4, 5, 6].map(|i| p.text(i)), ["2", "1", "0000000000001100", "1"]);
    assert_eq!(get(&[N::Tuning, N::Pressure, N::ExpressionWithId, N::MidiBend, N::MidiChannels]), [1, 1, 2, 1, 0b10000]);
    assert_eq!(get(&[N::Smallest, N::Largest, N::Uneven, N::Blocks, N::Stopped, N::Rate, N::ToldMax]), [64, 500, 1, 2, 0, 48_000, 1024]);
    // Another thread takes over, as in a real host.
    let mut audio = p.audio.take().unwrap();
    p.audio = Some(
        std::thread::spawn(move || {
            audio.reset();
            audio.stop_processing().start_processing().unwrap()
        })
        .join()
        .unwrap(),
    );
    p.stop();
    assert_eq!(get(&[N::ActivateMain, N::ActivateOther, N::DeactivateMain, N::ResetOther, N::StartMain, N::StartOther]), [1, 0, 1, 1, 1, 1]);
    let calls = r.calls(64).iter().map(|c| c.split_once("ms ").unwrap().1.to_string()).collect::<Vec<_>>();
    let expected = "activate (main), start (main), first block (main), reset (other), stop (other), start (other), stop (main), deactivate (main)";
    assert_eq!(calls.join(", "), expected);
    r.clear();
    assert_eq!(get(&[N::Notes, N::Blocks, N::ActivateMain, N::Rate]), [0, 0, 0, 48_000]);
}

#[test]
fn a_saved_set_brings_the_mode_back() {
    let mut p = open(0);
    p.start();
    p.set(OWN as u32, 1.0);
    p.set(2, 0.9);
    p.set(MODE_ID, 3.0);
    p.set(2, 0.12);
    p.stop();
    let state: PluginState = p.plugin.plugin_handle().get_extension().unwrap();
    let mut saved = vec![];
    state.save(&p.plugin.plugin_handle(), &mut saved).unwrap();
    let mut q = open(0);
    let state: PluginState = q.plugin.plugin_handle().get_extension().unwrap();
    state.load(&q.plugin.plugin_handle(), &mut saved.as_slice()).unwrap();
    assert_eq!((q.text(MODE_ID), q.text(2)), ("Sixteen".into(), fill("12 ", 16)));
    q.start();
    q.set(MODE_ID, 0.0);
    assert!((q.value(2) - 0.9).abs() < 1e-6);
}

#[test]
fn texts_can_be_typed_back_in() {
    for which in 0..5 {
        let mut p = open(which);
        for i in 0..p.count() {
            let id = p.info(i).0;
            let t = p.text(id);
            let v = p.params.text_to_value(&p.plugin.plugin_handle(), ClapId::new(id), &CString::new(t.clone()).unwrap());
            assert!((v.unwrap() - p.value(id)).abs() < 0.02, "{which} {id} {t}");
        }
    }
}

#[test]
fn the_report_is_complete_and_private() {
    let p = open(0);
    *p.record.dropped.lock().unwrap() = "Dropped, 1 files: C:\\Users\\Somebody\\a.wav".into();
    *p.record.said.lock().unwrap() = "Copied, and written to C:\\Users\\Somebody\\t.txt".into();
    let text = report();
    for part in ["== Openata Probe\n", "host: Test host 1.2", "knob 8: ", "last gap", "reset, other thread", "last calls: "] {
        assert!(text.contains(part), "{part} is missing");
    }
    assert!(!text.contains("Somebody"));
}

/// Draws the windows without a screen. `PROBE_PICTURES` names a folder to keep the pictures in.
#[test]
fn the_window_shows_and_picks() {
    for which in 0..5 {
        let mut p = open(which);
        p.start();
        p.play(&[0.1; 512], &EventBuffer::new(), &mut EventBuffer::new());
        let mut w = ct_ui::Headless::new(&all()[which].plugin, p.record.state.clone(), true, 1.0);
        w.frame(vec![]);
        assert!(w.editor.size().y < 700.0, "{which} is {} high", w.editor.size().y);
        if which == 0 {
            // The third mode, then "Copy report".
            w.click(ct_ui::pos2(18.0 + 2.5 * 92.0, 70.0));
            assert_eq!(p.record.picked.load(Relaxed), 3);
            p.play(&[0.0; 512], &EventBuffer::new(), &mut EventBuffer::new());
            assert_eq!(p.value(MODE_ID), 2.0);
            w.click(ct_ui::pos2(ct_ui::WIDTH - 18.0 - 150.0, 70.0));
            let file = std::env::temp_dir().join("openata-probe-report.txt");
            assert!(std::fs::read_to_string(&file).unwrap().starts_with("Openata Probe "));
            std::fs::remove_file(file).unwrap();
        }
        w.frame(vec![]);
        if let Some(dir) = std::env::var_os("PROBE_PICTURES") {
            w.save(&std::path::Path::new(&dir).join(format!("window-{which}.png"))).unwrap();
        }
    }
}

#[test]
fn an_effect_can_hear_notes() {
    let mut p = open(3);
    let ports = |p: &mut Open| {
        let h = p.plugin.plugin_handle();
        let (a, n) = (h.get_extension::<PluginAudioPorts>().unwrap(), h.get_extension::<PluginNotePorts>().unwrap());
        [a.count(&h, true), a.count(&h, false), n.count(&h, true), n.count(&h, false)]
    };
    assert_eq!(ports(&mut p), [1, 1, 1, 0]);
    assert!(open(0).plugin.plugin_handle().get_extension::<PluginNotePorts>().is_none());
    p.start();
    let mut e = EventBuffer::new();
    e.push(&NoteOnEvent::new(0, Pckn::new(0u16, 2u16, 69u16, 7u32), 1.0));
    p.play(&[0.25; 512], &e, &mut EventBuffer::new());
    let wave = |p: &mut Open, x| (0..60).fold(0f32, |_, _| p.play(&[x; 512], &EventBuffer::new(), &mut EventBuffer::new()).iter().fold(0.0, |m, x| m.max(*x)));
    // The sound that comes in goes through, with the note on top. The note also sounds alone.
    assert!((wave(&mut p, 0.25) - 0.33).abs() < 0.001);
    assert!((wave(&mut p, 0.0) - 0.08).abs() < 0.001);
    assert_eq!([0, 1, 2, 3].map(|i| p.text(i)), ["1", "69", "1", "0000000000000100"]);
    // The number moves, so a host that asks only for values that moved asks for this one.
    p.idle();
    assert_eq!((p.value(0), p.seen.flags.load(Relaxed)), (0.01f32 as f64, ParamRescanFlags::VALUES.bits()));
}

#[test]
fn every_output_has_its_own_tone() {
    let mut p = open(4);
    let h = p.plugin.plugin_handle();
    let ports = h.get_extension::<PluginAudioPorts>().unwrap();
    assert_eq!([ports.count(&h, true), ports.count(&h, false)], [0, 5]);
    let mut buf = AudioPortInfoBuffer::new();
    let names: Vec<_> = (0..5).map(|i| ports.get(&h, i, false, &mut buf).map(|p| (String::from_utf8_lossy(p.name).into_owned(), p.id.get())).unwrap()).collect();
    assert_eq!((names[0].0.as_str(), names[1].0.as_str(), names[4].0.as_str()), ("Main", "Out 2", "Out 5"));
    assert_eq!(names.iter().map(|n| n.1).collect::<std::collections::HashSet<_>>().len(), 5);
    p.start();
    let mut peaks = |on: Option<u32>| {
        let mut e = EventBuffer::new();
        on.into_iter().for_each(|i| e.push(&ParamValueEvent::new(0, ClapId::new(i), Pckn::match_all(), 1.0)));
        (0..30).for_each(|_| drop(p.play_all::<5>(&[0.0; 512], &e, &mut EventBuffer::new())));
        p.play_all::<5>(&[0.0; 512], &EventBuffer::new(), &mut EventBuffer::new()).iter().map(|o| (o.iter().fold(0f32, |m, x| m.max(x.abs())) * 100.0).round()).collect::<Vec<_>>()
    };
    assert_eq!(peaks(None), [0.0; 5]);
    assert_eq!(peaks(Some(1)), [0.0, 0.0, 5.0, 0.0, 0.0]);
    assert_eq!(peaks(Some(3)), [0.0, 0.0, 5.0, 0.0, 5.0]);
    assert_eq!([4, 5].map(|i| p.text(i)), ["1 2 3 4 5", "none"]);
}

#[test]
fn a_port_without_addresses_is_closed() {
    use clap_sys::audio_buffer::clap_audio_buffer;
    let (mut sound, null) = ([0f32; 4], std::ptr::null_mut());
    let real = sound.as_mut_ptr();
    let closed = |mut list: Vec<*mut f32>| {
        let (data32, channel_count) = (list.as_mut_ptr(), list.len() as u32);
        let b = clap_audio_buffer { data32, data64: std::ptr::null_mut(), channel_count, latency: 0, constant_mask: 0 };
        crate::frame::close(b).data32.is_null()
    };
    assert_eq!([closed(vec![real, real]), closed(vec![real, null]), closed(vec![null, null])], [false, true, true]);
}

#[test]
fn makers_and_names() {
    let entry = PluginEntry::load_from_clack::<Entry>(c"").unwrap();
    let factory = entry.get_plugin_factory().unwrap();
    let all: Vec<_> = factory.plugin_descriptors().map(|d| [d.id(), d.vendor()].map(|t| t.unwrap().to_str().unwrap().to_string())).collect();
    assert_eq!(all.len(), 5);
    let more: Vec<_> = all.iter().filter(|d| d[1] != "Openata").collect();
    assert_eq!(more, [&["org.openata.probe-outs".to_string(), "Openata More".to_string()]]);
}
