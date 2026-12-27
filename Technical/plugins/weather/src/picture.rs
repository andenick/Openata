//! A landscape made of the sound. The hills are the wind: how loud it is at each frequency right
//! now. Each stroke is one real drop: it lands at its pitch and sinks as it dies away.

use crate::rain::DROPS;
use crate::wind::{HARMONICS, ratio, share, skirt, width};
use crate::{COLOUR, FOCUS, NOTES, OCTAVE, PUBLISHED, RAIN, RAIN_FULL, SETS, VOICES, WIND, WIND_FULL};
use ct_ui::{Align2, Hero, Pos2, Rect, egui::Stroke, pos2, vec2};

const LOW: f32 = 50.0;
const HIGH: f32 = 14_000.0;
/// Decibels from top to bottom.
const DEPTH: f32 = 66.0;

pub fn hero(h: &mut Hero) {
    let r = Rect::from_min_max(h.rect.min + vec2(0.0, 2.0), h.rect.max - vec2(0.0, 18.0));
    let x = |hz: f32| r.left() + (hz.clamp(LOW, HIGH) / LOW).ln() / (HIGH / LOW).ln() * r.width();
    let y = |db: f32| r.top() + 10.0 - db.clamp(-DEPTH, 0.0) / DEPTH * (r.height() - 10.0);
    let note = if h.slot(0) > 0.0 { h.slot(0) } else { 261.6 };
    let hill = |f: f32, hz: f32, level: f32, focus: f32, bright: f32| -> f32 {
        (0..HARMONICS)
            .map(|k| {
                let db = skirt(f, hz * ratio(k), width(focus)) + 20.0 * (share(k, bright) * level).max(1e-6).log10();
                10f32.powf(db / 10.0)
            })
            .sum()
    };
    let points = 384;
    let freq = |i: usize| LOW * (HIGH / LOW).powf(i as f32 / points as f32);
    // A little under the crest, or the curve would leave the field when gusts are strong.
    let scale = 0.85 / WIND_FULL;
    // Thin: what the knobs ask for, in calm air on one note.
    let blow = h.p(WIND);
    let calm: Vec<Pos2> = (0..=points)
        .map(|i| pos2(x(freq(i)), y(10.0 * (hill(freq(i), note, WIND_FULL * blow * blow * scale, h.p(FOCUS), h.p(COLOUR)) + 1e-9).log10())))
        .collect();
    // Solid: what blows right now, one range of hills for each note.
    let mut any = false;
    for v in 0..VOICES {
        let s = |j: usize| h.slot(PUBLISHED + 4 * v + j);
        let (hz, level, focus, bright) = (s(0), s(1), s(2), s(3));
        if level > 1e-4 {
            any = true;
            let now: Vec<Pos2> = (0..=points).map(|i| pos2(x(freq(i)), y(10.0 * (hill(freq(i), hz, level * scale, focus, bright) + 1e-9).log10()))).collect();
            let c = h.th.ink_a(0.20);
            h.fill(&now, r.bottom(), c);
            h.line_a(now, 1.5, 0.9);
        }
    }
    if any {
        h.line_a(calm, 1.0, 0.45);
    } else {
        let c = h.th.ink_a(0.20);
        h.fill(&calm, r.bottom(), c);
        h.line(calm, 2.5);
    }
    // Rain.
    let ink = h.th.ink;
    let drop_full = 0.4 * RAIN_FULL;
    for k in 0..DROPS {
        let v = |c: usize| h.sh.viz.curve(c, k);
        let (hz, level, peak) = (v(0), v(1), v(2));
        if level < 3e-3 {
            continue;
        }
        let db = |a: f32| 20.0 * (a / drop_full).max(1e-6).log10();
        let (top, at) = (pos2(x(hz), y(db(peak))), pos2(x(hz), y(db(level))));
        h.ui.painter().line_segment([top, at], Stroke::new(1.5, h.th.ink_a(0.55)));
        h.dot(at, 2.0 + 3.5 * (level / drop_full).sqrt().min(1.0), 1.0);
    }
    // Where drops may land, as marks on the ground.
    h.segment(pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom()), 1.5, 0.9);
    let kind = h.p(NOTES) as usize;
    if kind < SETS.len() && h.p(RAIN) > 0.01 {
        for st in SETS[kind] {
            let hz = note * 2f32.powf(h.p(OCTAVE) + *st as f32 / 12.0);
            if hz < HIGH {
                let tip = pos2(x(hz), r.bottom());
                h.ui.painter().line_segment([tip, tip - vec2(0.0, 7.0)], Stroke::new(3.0, ink));
            }
        }
    }
    for (hz, name) in [(100.0, "100"), (300.0, "300"), (1_000.0, "1k"), (3_000.0, "3k"), (10_000.0, "10k")] {
        h.note(pos2(x(hz), h.rect.bottom() + 3.0), Align2::CENTER_BOTTOM, name);
    }
    h.note(pos2(r.left(), h.rect.bottom() + 3.0), Align2::LEFT_BOTTOM, "Hz");
    let crest = y(20.0 * (WIND_FULL * blow * blow * scale).max(1e-6).log10());
    let to_wind = |py: f32| (10f32.powf(-(py - r.top() - 10.0) / (r.height() - 10.0) * DEPTH / 20.0) / (WIND_FULL * scale)).max(0.0).sqrt();
    if blow > 0.02 {
        h.note(pos2(x(note) + 15.0, crest - 2.0), Align2::LEFT_BOTTOM, "Wind");
    }
    h.handle(pos2(x(note), crest), 8.0, None, Some((WIND, &to_wind)));
}
