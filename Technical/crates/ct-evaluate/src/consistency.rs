//! Consistency: one word one meaning, even loudness, honest first impression.

use crate::case::{Case, is_drum, is_effect, is_tool};
use crate::limits::short;
use crate::measure::{LEVEL_HOP, Profile, median};
use crate::report::{Row, names, row, skip};
use crate::stage::{Phrase, SR, Setting};
use crate::words::clashes;

pub fn run(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let d = st.def();
    let bad = clashes(d);
    let mut rows = vec![row("C1", bad.len() as f32, names(&bad, 4))];

    // Instruments by their loudness; effects by what they do to the loudness of the music.
    let through = |s: &Setting, p: &Phrase| {
        // The music itself, through nothing: the phrase played into a plugin that is not there.
        let _ = s;
        let (l, r) = ct_test::music(SR, p.sounding, 11);
        let pad = |mut x: Vec<f32>| {
            x.resize((p.secs * SR) as usize, 0.0);
            x
        };
        Profile::of(&(pad(l), pad(r)), SR, p.marks)
    };
    let loud: Vec<(f32, &str)> = c.presets.iter().map(|h| (h.profile.lufs, h.setting.name.as_str())).collect();
    let m = median(&loud.iter().map(|x| x.0).collect::<Vec<_>>());
    if loud.len() >= 3 {
        let mut far: Vec<_> = loud.iter().filter(|x| (x.0 - m).abs() > 3.0).collect();
        far.sort_by(|a, b| (b.0 - m).abs().total_cmp(&(a.0 - m).abs()));
        let near = 100.0 * (1.0 - far.len() as f32 / loud.len() as f32);
        let list: Vec<String> = far.iter().map(|x| format!("{} {:+.0}", x.1, x.0 - m)).collect();
        rows.push(row("C2", near, format!("{} presets, median {} LUFS{}{}", loud.len(), short(m), if far.is_empty() { "" } else { "; furthest: " }, names(&list, 4))));
        if !is_effect(st) {
            rows.push(row("C2m", m, "Each preset with the phrase of its use: chords, a held chord, a bass line or a beat"));
        }
    } else {
        rows.push(skip("C2", "Fewer than three presets"));
    }

    if is_effect(st) {
        let p = Phrase::for_use(d, "");
        let (dry, wet) = (through(&c.start, &p), st.profile(&c.start, &p));
        let s = dry.steps_to(&wet);
        rows.push(row("C5e", wet.lufs - dry.lufs, "With the test music at -6 dBFS peak"));
        rows.push(if is_tool(st) && s.size() < 3.0 {
            skip("C5s", format!("{} steps ({}). A correction tool may start neutral", short(s.size()), s.largest()))
        } else {
            row("C5s", s.size(), format!("Mostly {}", s.largest()))
        });
    } else {
        let x = st.profile(&c.start, &Phrase::for_use(d, ""));
        rows.push(row("C5", x.lufs, if is_drum(st) { "A beat" } else { "Chords" }));
        let x = st.profile(&c.start, &Phrase::note(if is_drum(st) { 36 } else { 60 }, 0.8, 1.0, 1.2));
        rows.push(match x.level.iter().position(|v| *v > -50.0) {
            Some(k) => row("C5t", k as f32 * LEVEL_HOP * 1000.0, "Until -50 dBFS is passed"),
            None => skip("C5t", "Silent"),
        });
    }
    rows
}
