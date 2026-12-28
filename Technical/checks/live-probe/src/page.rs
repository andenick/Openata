//! The picture in the window: what the host did, as text.

use crate::{
    frame::{knob_text, outputs},
    plugins::probe::{KNOBS, MODES},
    record::{N, Record, report},
};
use ct_ui::{Align2, Hero, Rect, controls::button, egui, pos2, vec2};
use std::sync::atomic::Ordering::Relaxed;

const LINE: f32 = 13.5;

fn lines(h: &mut Hero, x: f32, y: f32, all: &[String]) {
    let font = egui::FontId::new(11.0, ct_ui::theme::mono(11.0).family);
    for (i, t) in all.iter().enumerate() {
        h.ui.painter().text(pos2(x, y + i as f32 * LINE), Align2::LEFT_TOP, t, font.clone(), h.th.ink);
    }
}

pub fn show(h: &mut Hero) {
    let Some(r) = Record::of(h.sh) else { return };
    let (area, th) = (h.rect, h.th);
    let row = |k: usize, w: f32| Rect::from_min_size(area.left_top() + vec2(k as f32 * (w + 6.0), 0.0), vec2(w, 22.0));
    let modes = h.def.slug == "probe";
    let now = r.mode.load(Relaxed) as usize;
    if modes {
        for (m, (name, _)) in MODES.iter().enumerate() {
            if button(h.ui, row(m, 86.0), &format!("mode {m}"), name, &th, m == now, true).clicked() {
                r.picked.store(m as u32 + 1, Relaxed);
                h.sh.unsaved.store(true, Relaxed);
                h.sh.wake();
            }
        }
    }
    let right = |k: f32, w: f32| Rect::from_min_size(pos2(area.right() - k, area.top()), vec2(w, 22.0));
    if button(h.ui, right(200.0, 104.0), "copy", "Copy report", &th, false, true).clicked() {
        let text = report();
        let path = std::env::temp_dir().join("openata-probe-report.txt");
        let said = match std::fs::write(&path, &text) {
            Ok(()) => format!("Copied, and written to {}", path.display()),
            Err(e) => format!("Copied. Writing {} failed: {e}", path.display()),
        };
        h.ui.ctx().copy_text(text);
        *r.said.lock().unwrap_or_else(|e| e.into_inner()) = said;
    }
    if button(h.ui, right(90.0, 90.0), "clear", "Count anew", &th, false, true).clicked() {
        r.clear();
    }

    let g = |n: N| r.get(n);
    let pair = |name: &str, main: N, other: N| format!("{name:<11}{:>4} main {:>4} other", g(main), g(other));
    let life = [
        pair("activate", N::ActivateMain, N::ActivateOther),
        pair("deactivate", N::DeactivateMain, N::DeactivateOther),
        pair("start", N::StartMain, N::StartOther),
        pair("stop", N::StopMain, N::StopOther),
        pair("reset", N::ResetMain, N::ResetOther),
        format!("{} Hz, told {} to {}", g(N::Rate), g(N::ToldMin), g(N::ToldMax)),
        format!("blocks {} to {}, {} uneven", g(N::Smallest), g(N::Largest), g(N::Uneven)),
        format!("process {}, while stopped {}", g(N::Blocks), g(N::Stopped)),
        format!("refused blocks (flush) {}", g(N::FlushAudio)),
        format!("most events in a block {}", g(N::MostEvents)),
    ];
    let gap = [
        format!("gap {}, worst {:.1} ms", r.gap_text(), g(N::WorstGapUs) as f64 / 1000.0),
        format!("song jumped {} samples", g(N::JumpSamples)),
        format!("longest pause {:.1} ms", g(N::PauseUs) as f64 / 1000.0),
        format!("drags in {}, drops {}", g(N::DragsIn), g(N::Drops)),
        format!("drop target {}", ["not set", "ready", "refused"][g(N::DropOwner).min(2) as usize]),
    ];
    let notes = [
        format!("notes {}, with id {}", g(N::Notes), g(N::NotesWithId)),
        format!("last: id {}, channel {}, key {}", g(N::LastId) as i64 - 1, g(N::LastChannel), g(N::LastKey)),
        format!("channels {:016b}", g(N::NoteChannels)),
        format!("per note: bend {} press {} slide {}", g(N::Tuning), g(N::Pressure), g(N::Brightness)),
        format!("  with id {}", g(N::ExpressionWithId)),
        format!("MIDI: bend {} press {} slide {}", g(N::MidiBend), g(N::MidiPressure) + g(N::MidiPoly), g(N::MidiSlide)),
        format!("  channels {:016b}", g(N::MidiChannels)),
        format!("sidechain blocks {}", g(N::SideBlocks)),
        format!("  loudest {:.1} dB", 20.0 * r.side_peak.get().max(1e-5).log10()),
        format!("outputs {}, no address {}", outputs(g(N::OutsGiven)), outputs(g(N::OutsNull))),
    ];
    let top = area.top() + 30.0;
    let columns = [area.left(), area.left() + 300.0, area.left() + 530.0];
    if modes {
        let knob = |k: usize| {
            let (n, last) = (r.knobs[k].since_mode.load(Relaxed), r.knobs[k].last.get());
            let last = if last < 0.0 { "-".into() } else { format!("{last:.2}") };
            format!("{} {:<24} {n:>4} {last:>5}", k + 1, knob_text(h.sh.norm(k) as f64, now))
        };
        let mut left = vec![format!("{:<26} from host", "knob and its text")];
        left.extend((0..KNOBS).map(knob));
        left.push(format!("texts asked {}, pulled back {} of 8", g(N::TextsAsked), r.pulled_back()));
        lines(h, columns[0], top, &left);
    } else {
        lines(h, columns[0], top, &notes);
    }
    lines(h, columns[1], top, &life);
    lines(h, columns[2], top, &gap);
    lines(h, columns[2], top + 6.0 * LINE, &r.calls(4));
    let text = |m: &std::sync::Mutex<String>| m.lock().unwrap_or_else(|e| e.into_inner()).clone();
    lines(h, columns[0], area.bottom() - LINE * 2.0, &[text(&r.dropped), text(&r.said)]);
}
