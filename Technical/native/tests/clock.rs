//! A project owns sync preferences independently of sounds and the audio driver.
use ct_core::{Shared, clock::LocalTime};
use ct_ui::Headless;
use std::sync::{Arc, atomic::Ordering::Relaxed};

#[test]
fn every_tool_defaults_to_the_host_and_restores_only_its_own_override() {
    let local = LocalTime {
        bpm: 87.5,
        numerator: 7,
        denominator: 8,
    };
    for plugin in openata::plugins() {
        let d = &plugin.def;
        let sh = Shared::new(d.params);
        let legacy = d.save(&sh);
        assert_eq!(d.project_state(&sh), legacy, "{}", d.slug);
        sh.clock.activate(1024);
        sh.clock.frames.store(37, Relaxed);
        sh.clock.report(Some(131.75), Some((5, 4)));
        assert!(sh.set_clock(Some(local)));
        assert!(sh.unsaved.load(Relaxed));
        assert_eq!(d.save(&sh), legacy);
        let session = d.project_state(&sh);
        let next = Shared::new(d.params);
        next.clock.activate(512);
        next.clock.report(Some(109.), Some((3, 4)));
        d.restore_project(&next, &session).unwrap();
        assert_eq!(next.clock.local(), Some(local));
        assert_eq!(next.clock.maximum.load(Relaxed), 512);
        assert_eq!(next.clock.frames.load(Relaxed), 0);
        assert_eq!(next.clock.host_bpm(), Some(109.));
        assert_eq!(next.clock.host_meter(), Some((3, 4)));
        assert!(!next.unsaved.load(Relaxed));
        d.restore_project(&next, &legacy).unwrap();
        assert_eq!(next.clock.local(), None);
        assert_eq!(sh.clock.local(), Some(local));
    }
}

#[test]
fn open_clock_in_editor() {
    let p = openata::plugins()
        .iter()
        .find(|p| p.def.slug == "volume-shaper")
        .unwrap();
    let sh = Arc::new(Shared::new(p.def.params));
    sh.viz.sample_rate.set(44100.);
    sh.clock.activate(1024);
    sh.clock.frames.store(128, Relaxed);
    sh.clock.report(Some(137.25), Some((7, 8)));
    let mut gui = Headless::new(p, sh.clone(), true, 1.);
    gui.frame(vec![]);
    let size = gui.editor.size();
    gui.click(ct_ui::pos2(size.x - 110., size.y - 15.));
    gui.frame(vec![]);
    if let Some(path) = std::env::var_os("OPENATA_CLOCK_PREVIEW") {
        gui.save(std::path::Path::new(&path)).unwrap();
    }
    assert!(ct_ui::egui::Popup::is_any_open(&gui.ctx));
    gui.click(ct_ui::pos2(480., size.y - 160.));
    assert_eq!(
        sh.clock.local(),
        Some(LocalTime {
            bpm: 137.25,
            numerator: 7,
            denominator: 8
        })
    );
    assert!(sh.unsaved.load(Relaxed));
    assert_eq!(sh.clock.maximum.load(Relaxed), 1024);
    assert_eq!(sh.clock.frames.load(Relaxed), 128);
    if let Some(path) = std::env::var_os("OPENATA_CLOCK_PREVIEW") {
        gui.save(&std::path::Path::new(&path).with_extension("manual.png"))
            .unwrap();
    }
    let tempo = ct_ui::pos2(495., size.y - 167.);
    gui.drag(tempo, tempo + ct_ui::vec2(30., 0.), Default::default());
    assert!(sh.clock.local().unwrap().bpm > 137.25);
    gui.click(ct_ui::pos2(480., size.y - 210.));
    assert_eq!(sh.clock.local(), None);
    assert_eq!(sh.clock.host_bpm(), Some(137.25));
}
