//! Every partial as a line at its frequency, and sixteen bars to draw on.

use crate::bank::{MAX, formant_db, height, place};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, egui, pos2, vec2};

pub fn hero(h: &mut Hero) {
    let s = sound(&|i| h.p(i), 0.0);
    let r = h.rect;
    let live = h.slot(0) > 0.0 && h.slot(1) > 0.0;
    // At rest the picture shows a middle C.
    let key = if live { h.slot(1) } else { 60.0 };
    let note = 440.0 * ((key - 69.0) / 12.0).exp2();
    let f = Rect::from_min_max(r.min + vec2(0.0, 22.0), pos2(r.left() + 474.0, r.bottom() - 18.0));
    let (lo, hi) = (60.0f32, 16_000.0f32);
    let x = |hz: f32| f.left() + (hz / lo).ln() / (hi / lo).ln() * f.width();
    let hz_at = |px: f32| lo * (hi / lo).powf(((px - f.left()) / f.width()).clamp(0.0, 1.0));
    const FLOOR: f32 = 60.0;
    let y = |db: f32| f.bottom() - ((db + FLOOR) / (FLOOR + 6.0)).clamp(0.0, 1.0) * f.height();
    let base = f.bottom();

    // The formant's own curve, behind the partials.
    let c = h.th.field_lo;
    let hill: Vec<Pos2> = (0..=120).map(|i| f.left() + f.width() * i as f32 / 120.0).map(|px| pos2(px, y(formant_db(hz_at(px), s.formant, s.depth) - 44.0))).collect();
    h.fill(&hill, base, c);

    let power: f32 = (1..=MAX).map(|k| height(&s, k).powi(2)).sum::<f32>().max(1e-6);
    let norm = power.powf(-0.4);
    let db = |v: f32| 20.0 * v.max(1e-6).log10();
    let ink = h.th.ink;
    let mut last = -10.0f32;
    for k in 1..=MAX {
        let hz = note * place(k as f32, s.stretch);
        let px = x(hz);
        if px > f.right() || px < f.left() {
            continue;
        }
        // Partials crowd together at the top; thinner lines keep them apart.
        let next = x(note * place(k as f32 + 1.0, s.stretch));
        let w = ((next - px) * 0.55).clamp(1.0, 9.0);
        let start = y(db(height(&s, k) * norm) + formant_db(hz, s.formant, s.depth));
        let now = if live {
            y(db(h.sh.viz.curve(0, k - 1)))
        } else {
            // What Fade leaves after a second.
            let lost = 60.0 / (s.env[2] * (-1.1 * s.fade * (k as f32).log2()).exp2()) * 1000.0;
            let rest = db(s.env[3] * (-s.fade * (1.0 - s.env[3]) * (k as f32).log2()).exp2());
            y(db(height(&s, k) * norm) + formant_db(hz, s.formant, s.depth) + (-lost).max(rest))
        };
        if start < base - 1.0 {
            let c = h.th.ink_a(0.3);
            h.block(Rect::from_min_max(pos2(px - w * 0.5, start), pos2(px + w * 0.5, base)), 0.0, c);
        }
        if now < base - 1.0 {
            h.block(Rect::from_min_max(pos2(px - w * 0.5, now), pos2(px + w * 0.5, base)), 0.0, ink);
        }
        // Where a harmonic of the note would be: short ticks that Stretch leaves behind.
        if k <= 32 {
            let t = x(note * k as f32);
            if t < f.right() && t - last > 3.0 {
                h.segment(pos2(t, base + 1.0), pos2(t, base + 5.0), 1.0, 0.7);
                last = t;
            }
        }
    }
    h.segment(pos2(f.left(), base), pos2(f.right(), base), 1.5, 1.0);
    for (hz, name) in [(100.0, "100 Hz"), (1000.0, "1 kHz"), (10_000.0, "10 kHz")] {
        h.note(pos2(x(hz), r.bottom() + 3.0), Align2::CENTER_BOTTOM, name);
    }
    h.title(pos2(f.left(), r.top() - 2.0), Align2::LEFT_TOP, if live { "Newest note" } else { "Partials of a middle C" });
    let t = h.note(pos2(f.right(), r.top()), Align2::RIGHT_TOP, if live { "now" } else { "after a second" });
    let q = |x: f32| Rect::from_min_size(pos2(x, r.top() + 3.0), vec2(9.0, 9.0));
    h.block(q(t.left() - 14.0), 0.0, ink);
    let t = h.note(pos2(t.left() - 26.0, r.top()), Align2::RIGHT_TOP, "at the start");
    let c = h.th.ink_a(0.3);
    h.block(q(t.left() - 14.0), 0.0, c);

    // Formant: left and right for pitch, up and down for strength.
    let top = pos2(x(s.formant), y(formant_db(s.formant, s.formant, s.depth) - 44.0));
    let to_db = move |py: f32| ((f.bottom() - py) / f.height() * (FLOOR + 6.0) - FLOOR + 44.0) / 0.9;
    h.handle(top, 9.0, Some((FORMANT, &hz_at)), Some((DEPTH, &to_db)));

    // The drawn spectrum, as strong as Morph makes it.
    let d = Rect::from_min_max(pos2(r.left() + 504.0, f.top()), pos2(r.right(), f.bottom()));
    h.steps(d, D1, DRAWN, None, |_| true);
    if s.morph < 0.02 {
        // Not in use yet: veil it, but leave it readable.
        let c = egui::Color32::from_rgba_unmultiplied(h.th.field.r(), h.th.field.g(), h.th.field.b(), 120);
        h.block(d.expand(1.0), 0.0, c);
    }
    h.title(pos2(d.left(), r.top() - 2.0), Align2::LEFT_TOP, "Drawn");
    h.note(pos2(d.right(), r.top()), Align2::RIGHT_TOP, if s.morph < 0.02 { "turn up Morph to hear it".to_string() } else { format!("{:.0} % in the sound", s.morph * 100.0) });
    let w = d.width() / DRAWN as f32;
    for k in [1, 4, 8, 12, 16] {
        h.note(pos2(d.left() + (k as f32 - 0.5) * w, r.bottom() + 3.0), Align2::CENTER_BOTTOM, k);
    }
}
