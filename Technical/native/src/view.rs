//! Input monitor for Push and other expressive controllers. A channel number with
//! a count above one means channel-wide gestures will reach several held keys.
use ct_core::Kind;
use ct_ui::{Align2, Hero, Rect, Source, vec2};
use std::sync::atomic::Ordering::Relaxed;

pub fn draw(h: &mut Hero) {
    let title = h
        .def
        .params
        .iter()
        .position(|p| p.is_selector())
        .map(|i| h.def.params[i].format(h.p(i)))
        .unwrap_or_else(|| h.def.family.name().to_string());
    if h.def.kind != Kind::Instrument {
        ct_ui::default_hero(h);
        h.title(h.at(0.01, 0.98), Align2::LEFT_TOP, title);
        let meter = h.sh.viz.peak[2].get().max(h.sh.viz.peak[3].get());
        let reading = if h.def.slug == "guitar-fx" && h.on(16) {
            let midi = h.slot(14);
            let n = midi.round().clamp(0., 127.) as usize;
            format!(
                "{}{}  {:+.0} ct",
                ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"][n % 12],
                (n / 12) as i32 - 1,
                (midi - n as f32) * 100.
            )
        } else if meter > 1e-6 {
            format!("Peak  {:.1} dB", 20. * meter.log10())
        } else {
            "Waiting for audio".into()
        };
        h.note(h.at(0.99, 0.98), Align2::RIGHT_TOP, reading);
        return;
    }
    if h.def.slug == "sampler" {
        recording(h, title);
    } else {
        h.title(h.at(0., 1.), Align2::LEFT_TOP, title);
        h.note(h.at(0.52, 1.), Align2::RIGHT_TOP, "Output");
        h.scope(
            Rect::from_two_pos(h.at(0., 0.21), h.at(0.52, 0.84)),
            Source::Out,
            0.025,
            2.,
            1.7,
            0.96,
        );
        h.segment(h.at(0., 0.52), h.at(0.52, 0.52), 1., 0.17);
        h.keyboard(Rect::from_two_pos(h.at(0., 0.), h.at(0.52, 0.19)), 36, 96);
    }
    h.segment(h.at(0.54, 0.), h.at(0.54, 1.), 1., 0.21);
    let mut held = 0;
    let mut shared = 0;
    for ch in 0..16 {
        let x = 0.575 + 0.0269 * ch as f32;
        let keys = h.sh.viz.channels[ch]
            .iter()
            .map(|v| v.load(Relaxed).count_ones())
            .sum::<u32>();
        held += keys;
        if keys > 1 {
            shared += 1;
        }
        let active = keys > 0;
        let a = if active { 1. } else { 0.22 };
        for (lane, v) in h.sh.viz.expression[ch].iter().enumerate() {
            let n = v.get();
            let (y, z) = if lane == 2 {
                (0.285, 0.285 + (n / 12.).clamp(-1., 1.) * 0.083)
            } else {
                let base = 0.44;
                (base, base + n.clamp(0., 1.) * 0.38)
            };
            let sx = x + (lane as f32 - 0.5) * if lane == 2 { 0. } else { 0.01 };
            h.segment(h.at(sx, y), h.at(sx, if lane == 2 { 0.37 } else { 0.82 }), 4., 0.08);
            h.segment(h.at(sx, y), h.at(sx, z), 4., a * if lane == 1 { 0.55 } else { 1. });
            if lane == 2 {
                h.dot(h.at(x, z), 2., a);
            }
        }
        if active {
            h.block(
                Rect::from_center_size(h.at(x, 0.089), vec2(17., 19.)),
                3.,
                h.th.ink_a(0.15),
            );
        }
        h.note(h.at(x, 0.089), Align2::CENTER_CENTER, ch + 1);
    }
    h.title(h.at(0.56, 1.), Align2::LEFT_TOP, "Press · Slide · Bend");
    let status = if shared > 0 {
        format!("{held} held · {shared} shared")
    } else {
        format!("{held} held")
    };
    h.note(h.at(1., 1.), Align2::RIGHT_TOP, status);
}

#[derive(Clone, Default)]
struct FileEntry {
    path: String,
    error: Option<&'static str>,
    confirm: bool,
}

/// Keep the path in temporary editor memory. A host project stores audio only.
fn recording(h: &mut Hero, mode: String) {
    use ct_core::media::Sample;
    use ct_ui::egui::{Button, TextEdit};
    let id = h.ui.scope_id().with("wav");
    let mut entry = h.ui.data_mut(|d| d.get_temp::<FileEntry>(id)).unwrap_or_default();
    let loaded = h.sh.media.current();
    let source = h.sh.index_of("recording").unwrap();
    let own = h.sh.mode() != 0 || h.p(source) == 0.;
    h.title(h.at(0., 1.), Align2::LEFT_TOP, mode);
    let caption = match loaded.as_ref() {
        Some(_) if !own => "Embedded · select Own sound to play".into(),
        Some(w) => format!("Embedded · {:.2} s · {} Hz", w.frames.len() as f32 / w.rate, w.rate),
        None => "Output".into(),
    };
    h.note(h.at(0.52, 1.), Align2::RIGHT_TOP, caption);
    if let Some(wav) = loaded.as_ref() {
        let peak = wav.peaks.iter().copied().fold(0.0001f32, f32::max);
        for (i, v) in wav.peaks.iter().enumerate() {
            let x = (i as f32 + 0.5) * 0.52 / wav.peaks.len() as f32;
            let y = 0.21 * v / peak;
            h.segment(
                h.at(x, 0.645 - y),
                h.at(x, 0.645 + y),
                1.35,
                if own { 0.92 } else { 0.42 },
            );
        }
        for frame in &wav.cues {
            let x = 0.52 * *frame as f32 / wav.frames.len() as f32;
            h.segment(h.at(x, 0.4), h.at(x, 0.89), 1., 0.45);
        }
    } else {
        h.scope(
            Rect::from_two_pos(h.at(0., 0.4), h.at(0.52, 0.9)),
            Source::Out,
            0.025,
            2.,
            1.7,
            0.96,
        );
    }
    h.segment(h.at(0., 0.645), h.at(0.52, 0.645), 1., 0.25);
    let box_at = |x: f32, w: f32| Rect::from_min_size(h.rect.left_bottom() + vec2(x, -63.), vec2(w, 29.));
    let button_x = if loaded.is_some() { 224. } else { 300. };
    let input = h.ui.place(
        box_at(0., button_x - 6.),
        TextEdit::singleline(&mut entry.path)
            .char_limit(4096)
            .hint_text("Paste a WAV file path"),
    );
    if input.changed() {
        entry.confirm = false;
        entry.error = None;
    }
    let import =
        h.ui.place(box_at(button_x, 79.), Button::new("Embed"))
            .on_hover_text("Store the recording with this project and play it on new notes.")
            .clicked();
    if loaded.is_some()
        && h.ui
            .place(
                box_at(309., 70.),
                Button::new(if entry.confirm { "Confirm" } else { "Clear" }),
            )
            .clicked()
    {
        if entry.confirm {
            h.sh.set_recording(None);
            entry = FileEntry::default();
        } else {
            entry.confirm = true;
            entry.error = None;
        }
    }
    let dropped = h.ui.input(|i| i.raw.dropped_files.first().cloned());
    let selected = if let Some(file) = dropped {
        Some(Sample::file(file.path()))
    } else if import {
        Some(Sample::file(std::path::Path::new(entry.path.trim().trim_matches('"'))))
    } else {
        None
    };
    match selected {
        Some(Ok(wav)) => {
            h.sh.set_recording(Some(wav));
            h.sh.begin(source);
            h.sh.set_norm(source, 0.);
            h.sh.end(source);
            entry = FileEntry::default();
        }
        Some(Err(err)) => {
            entry.error = Some(err);
            entry.confirm = false;
        }
        None => {}
    }
    let help = if entry.confirm {
        "Confirm to remove the recording from this project."
    } else {
        entry
            .error
            .unwrap_or("Audio saves with this project · PCM or float WAV · 32 MiB")
    };
    h.note(h.at(0., 0.05), Align2::LEFT_CENTER, help);
    h.ui.data_mut(|d| d.insert_temp(id, entry));
}
