//! Reopen projects after removing their WAVs. Keep exported settings free of recordings.
use ct_core::{Engine, Note, Shared, Timed, Transport, media::Sample};
use ct_ui::{Headless, Plugin, egui};
use std::sync::{Arc, atomic::Ordering::Relaxed};

#[global_allocator]
static COUNT: ct_test::CountingAlloc = ct_test::CountingAlloc;

fn plugin(slug: &str) -> &'static Plugin {
    openata::plugins()
        .iter()
        .find(|p| p.def.slug == slug)
        .unwrap()
}

fn fixture(amplitude: i16) -> Vec<u8> {
    let mut bytes = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0".to_vec();
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(48000u32.to_le_bytes());
    bytes.extend(96000u32.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"LIST\x08\0\0\0recorder");
    bytes.extend(b"cue \x1c\0\0\0");
    bytes.extend(1u32.to_le_bytes());
    bytes.extend(1u32.to_le_bytes());
    bytes.extend(4096u32.to_le_bytes());
    bytes.extend(b"data\0\0\0\0\0\0\0\0");
    bytes.extend(4096u32.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(16384u32.to_le_bytes());
    for i in 0..8192 {
        bytes.extend(((amplitude as f32 * (i as f32 * 0.053).sin()) as i16).to_le_bytes());
    }
    let size = bytes.len() as u32 - 8;
    bytes[4..8].copy_from_slice(&size.to_le_bytes());
    bytes
}

fn active(shared: &Arc<Shared>) -> Engine {
    let mut e = Engine::new(&plugin("sampler").def, shared.clone());
    e.prepare(48000.);
    e
}

fn play(e: &mut Engine) -> [f32; 2048] {
    let mut l = [0.; 2048];
    let mut r = [0.; 2048];
    let event = Timed {
        at: 0,
        note: Note::On {
            key: 60,
            ch: 2,
            vel: 0.8,
        },
    };
    let before = ct_test::allocations();
    e.process(
        &mut l,
        &mut r,
        None,
        &[event],
        Transport::default(),
        &mut vec![],
    );
    assert_eq!(
        before,
        ct_test::allocations(),
        "memory work on sample handoff"
    );
    assert!(l.iter().chain(&r).all(|x| x.is_finite()));
    l
}

#[test]
fn embedded_audio_and_cues_survive_file_removal_and_restart() {
    let plugin = plugin("sampler");
    let d = &plugin.def;
    let sh = Arc::new(Shared::new(d.params));
    sh.store_plain(30, 3.);
    let file = std::env::temp_dir().join(format!("Openata test {}.wav", std::process::id()));
    let mut f = std::fs::File::create_new(&file).unwrap();
    std::io::Write::write_all(&mut f, &fixture(17000)).unwrap();
    drop(f);
    let mut gui = Headless::new(plugin, sh.clone(), true, 1.);
    gui.frame(vec![]);
    gui.click(egui::pos2(100., 220.));
    gui.frame(vec![egui::Event::Paste(format!("\"{}\"", file.display()))]);
    gui.click(egui::pos2(350., 220.));
    std::fs::remove_file(&file).unwrap();
    let sample = sh.media.current().expect("editor should embed pasted WAV");
    assert!(sh.unsaved.load(Relaxed));
    assert_eq!(sh.plain(30), 0.);
    assert_eq!(sample.cues, [4096]);
    assert!(!sample.bytes().windows(8).any(|b| b == b"recorder"));
    let project = d.project_state(&sh);
    assert!(d.save(&sh).get("embedded_wav").is_none());
    assert!(!project.to_string().contains("Openata test"));
    let before = play(&mut active(&sh));
    assert!(before.iter().any(|s| s.abs() > 0.01));
    let fresh = Arc::new(Shared::new(d.params));
    d.restore_project(&fresh, &project).unwrap();
    assert_eq!(fresh.media.current().unwrap().cues, [4096]);
    assert!(!fresh.unsaved.load(Relaxed));
    assert_eq!(play(&mut active(&fresh)), before);
    assert_eq!(d.project_state(&fresh), project);
    gui.click(egui::pos2(360., 220.));
    assert!(sh.media.current().is_some());
    gui.click(egui::pos2(360., 220.));
    assert!(sh.media.current().is_none());
    assert!(fresh.media.current().is_some());
}

#[test]
fn changing_recordings_during_playback_retires_buffers_off_thread() {
    let d = &plugin("sampler").def;
    let sh = Arc::new(Shared::new(d.params));
    let mut e = active(&sh);
    let other = Arc::new(Shared::new(d.params));
    other.set_recording(Some(Sample::wav(&fixture(0)).unwrap()));
    let blank = d.project_state(&other);
    for _ in 0..5 {
        sh.set_recording(Some(Sample::wav(&fixture(0)).unwrap()));
        sh.set_recording(Some(Sample::wav(&fixture(24000)).unwrap()));
        let waveform = play(&mut e);
        assert!(waveform[256..].iter().any(|y| y.abs() > 0.01));
        d.restore_project(&sh, &blank).unwrap();
        let silence = play(&mut e);
        assert!(silence[256..].iter().all(|x| *x == 0.));
    }
    let older = d.save(&sh);
    d.restore_project(&sh, &older).unwrap();
    assert!(sh.media.current().is_none());
    assert_eq!(d.project_state(&sh), older);
}

#[test]
fn invalid_or_cross_device_state_cannot_replace_a_good_recording() {
    let d = &plugin("sampler").def;
    let sh = Shared::new(d.params);
    sh.set_recording(Some(Sample::wav(&fixture(8000)).unwrap()));
    let good = d.project_state(&sh);
    for bad in [
        serde_json::json!(123),
        serde_json::json!("a"),
        serde_json::json!("52494646"),
        serde_json::json!("../local.wav"),
    ] {
        let mut v = good.clone();
        v["embedded_wav"] = bad;
        v["params"]["start"] = 0.75.into();
        assert!(d.restore_project(&sh, &v).is_err());
        assert_eq!(d.project_state(&sh), good);
    }
    let synth = &plugin("synth").def;
    let mut v = good.clone();
    v["plugin"] = "synth".into();
    assert!(
        synth
            .restore_project(&Shared::new(synth.params), &v)
            .is_err()
    );
}

#[test]
fn incomplete_cue_count_is_not_an_empty_marker_list() {
    // This file already has one marker. A broken second chunk must not be ignored.
    for n in 0u32..=4 {
        let mut bytes = fixture(1000);
        bytes.extend(b"cue ");
        bytes.extend(n.to_le_bytes());
        bytes.extend(vec![0; (n + n % 2) as usize]);
        let size = bytes.len() as u32 - 8;
        bytes[4..8].copy_from_slice(&size.to_le_bytes());
        if n < 4 {
            assert_eq!(Sample::wav(&bytes).err(), Some("truncated cue markers"));
        } else {
            assert_eq!(Sample::wav(&bytes).unwrap().cues, [4096]);
        }
    }
}

#[test]
fn embedded_wav_recomputes_byte_rate_without_changing_audio_or_markers() {
    let expected = Sample::wav(&fixture(1000)).unwrap();
    for bad_rate in [0u32, 1, 96000, u32::MAX] {
        let mut bytes = fixture(1000);
        bytes[28..32].copy_from_slice(&bad_rate.to_le_bytes());
        let decoded = Sample::wav(&bytes).unwrap();
        assert_eq!(&decoded.bytes()[28..32], &96000u32.to_le_bytes());
        assert_eq!(decoded.bytes(), expected.bytes());
        assert_eq!(Sample::wav(decoded.bytes()).unwrap().bytes(), expected.bytes());
    }
}

#[test]
fn cue_limit_counts_unique_in_range_positions_across_chunks() {
    let mut bytes = fixture(1000);
    let mut offsets = vec![0u32, 90_000];
    offsets.extend([123; 70]);
    offsets.extend((1..=80).rev());
    bytes.extend(b"cue ");
    bytes.extend((4 + offsets.len() as u32 * 24).to_le_bytes());
    bytes.extend((offsets.len() as u32).to_le_bytes());
    for offset in offsets {
        bytes.extend([0u8; 20]);
        bytes.extend(offset.to_le_bytes());
    }
    let size = bytes.len() as u32 - 8;
    bytes[4..8].copy_from_slice(&size.to_le_bytes());
    let decoded = Sample::wav(&bytes).unwrap();
    assert_eq!(decoded.cues, (1..=63).collect::<Vec<_>>());
    assert_eq!(Sample::wav(decoded.bytes()).unwrap().cues, decoded.cues);
}

#[test]
fn legacy_sessions_cannot_inherit_inactive_controls_or_reserved_modes() {
    let d = &plugin("sampler").def;
    let shared = Arc::new(Shared::new(d.params));
    let mode = d.params.iter().position(|p| p.is_selector()).unwrap();
    let start = shared.index_of("start").unwrap();
    for selector in [None, Some(11)] {
        shared.store_plain(mode, 1.);
        shared.store_norm(start, 0.77);
        shared.set_recording(Some(Sample::wav(&fixture(17000)).unwrap()));
        drop(active(&shared));
        let mut state = serde_json::json!({"plugin":"sampler","params":{}});
        if let Some(value) = selector {
            state["params"][d.params[mode].id] = value.into();
        }
        d.restore_project(&shared, &state).unwrap();
        assert_eq!(shared.mode(), 0);
        assert!(shared.media.current().is_none());
        let clean = Shared::new(d.params);
        for i in 0..=1 {
            shared.store_plain(mode, i as f32);
            clean.store_plain(mode, i as f32);
            assert_eq!(shared.norm(start), clean.norm(start));
        }
    }
}
