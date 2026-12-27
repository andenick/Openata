//! Left: where the sound is turned down. Right: how much ess there was over the last seconds, with
//! the part above the threshold inked solid and what was done about it underneath.

use crate::*;
use ct_ui::egui::{Shape, Stroke};
use ct_ui::{Align2, Hero, Pos2, Rect, Source, pos2};

/// Deepest cut drawn.
const DEEP: f32 = 24.0;
/// Left end of the frequency view.
const FROM_HZ: f32 = 400.0;

/// Gain in dB at `hz` with `down` dB of reduction, from the same filters as the sound.
fn curve(hz: f32, freq: f32, width: f32, mode: usize, down: f32) -> f32 {
    let g = db_to_lin(-down);
    let (f0, k) = if mode == 1 { (corner(freq, width), std::f32::consts::SQRT_2) } else { (freq, 1.0 / band_q(width)) };
    let w = hz / f0;
    // (a - w^2 b + j c w) / (1 - w^2 + j k w)
    let (b, c) = match mode {
        0 => (1.0, k * g),
        1 => (g, k * g.sqrt()),
        _ => return -down,
    };
    let size = |b: f32, c: f32| ((1.0 - w * w * b).powi(2) + (c * w).powi(2)).max(1e-12);
    10.0 * (size(b, c) / size(1.0, k)).log10()
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let (freq, width, amount, thresh) = (h.p(FREQ), h.p(WIDTH), h.p(AMOUNT), h.p(THRESH));
    let mode = h.p(MODE) as usize;
    let live = h.slot(3) >= 1.0;

    // Frequency view from 400 Hz up. The shared axis runs from 20 Hz across `rect`, so for a
    // moment `rect` reaches further left than what is shown.
    let view = Rect::from_min_max(pos2(full.left(), full.top() + 20.0), pos2(full.left() + 330.0, full.bottom()));
    let hidden = (FROM_HZ / 20.0).ln() / 1000f32.ln();
    let wide = view.width() / (1.0 - hidden);
    h.rect = Rect::from_min_max(pos2(view.right() - wide, view.top()), view.max);
    let (axis, clip) = (h.rect, h.ui.clip_rect());
    h.ui.set_clip_rect(clip.intersect(Rect::from_min_max(pos2(view.left(), clip.top()), pos2(view.right() + 0.5, clip.bottom()))));
    h.grid_freq();
    h.spectrum(Source::In, -78.0, 0.0, 0.16, true);
    let y = |db: f32| view.top() + 12.0 - db / DEEP * (view.height() - 46.0);
    let line = |down: f32| -> Vec<Pos2> {
        (0..=220)
            .map(|k| {
                let hz = FROM_HZ * (20_000.0 / FROM_HZ).powf(k as f32 / 220.0);
                pos2(view.left() + k as f32 / 220.0 * view.width(), y(curve(hz, freq, width, mode, down)))
            })
            .collect()
    };
    let zero = y(0.0);
    // The reach of Amount as an outline, recent work as solid ink.
    let recent = h.slot(1);
    let ink = h.th.ink;
    h.fill(&line(recent), zero, ink);
    let faint = h.th.ink_a(0.55);
    h.ui.painter().add(Shape::line(line(amount), Stroke::new(1.5, faint)));
    h.segment(pos2(view.left(), zero), pos2(view.right(), zero), 1.5, 1.0);
    h.ui.set_clip_rect(clip);
    let spot = pos2(h.x_freq(freq), y(-amount));
    let to_hz = |x: f32| 20.0 * 1000f32.powf(((x - axis.left()) / axis.width()).clamp(0.0, 1.0));
    let to_amount = |py: f32| ((py - view.top() - 12.0) / (view.height() - 46.0) * DEEP).clamp(0.0, 24.0);
    h.handle(spot, 8.0, Some((FREQ, &to_hz)), Some((AMOUNT, &to_amount)));
    h.rect = full;
    h.title(full.min, Align2::LEFT_TOP, "Turned down");
    let what = if live { format!("{recent:.1} dB of {amount:.1}") } else { format!("up to {amount:.1} dB") };
    h.note(pos2(view.right(), full.top() + 1.0), Align2::RIGHT_TOP, what);

    // Ess share over time.
    let land = Rect::from_min_max(pos2(view.right() + 34.0, full.top() + 20.0), pos2(full.right() - 74.0, full.bottom() - 46.0));
    let top = -LOWEST;
    let ty = |db: f32| land.bottom() - (db - LOWEST) / top * land.height();
    let lo = h.th.field_lo;
    h.block(land, 0.0, lo);
    let deep = amount.max(3.0);
    let (points, work) = if live { (h.history(land, 0, 0.0, top), h.history(land, 1, 0.0, deep)) } else { example(land, amount, thresh, &ty) };
    let pale = h.th.ink_a(0.26);
    h.fill(&points, land.bottom(), pale);
    let limit = ty(thresh);
    let over: Vec<Pos2> = points.iter().map(|p| pos2(p.x, p.y.min(limit))).collect();
    h.fill(&over, limit, ink);
    h.segment(pos2(land.left(), limit), pos2(land.right() + 6.0, limit), 1.5, 1.0);
    let to_db = |py: f32| (LOWEST + (land.bottom() - py) / land.height() * top).clamp(LOWEST, 0.0);
    h.handle(pos2(land.right() + 14.0, limit), 7.0, None, Some((THRESH, &to_db)));
    h.note(pos2(land.right() + 27.0, limit), Align2::LEFT_CENTER, format!("{thresh:.0} dB"));
    h.title(pos2(land.left(), full.top()), Align2::LEFT_TOP, "Share of ess in the sound");

    // Reduction, hanging under it on the same clock.
    let shelf = Rect::from_min_max(pos2(land.left(), land.bottom() + 8.0), pos2(land.right(), full.bottom()));
    let work: Vec<Pos2> = if live {
        work.iter().map(|p| pos2(p.x, shelf.top() + (land.bottom() - p.y) / land.height() * shelf.height())).collect()
    } else {
        work.iter().map(|p| pos2(p.x, shelf.top() + p.y / deep * shelf.height())).collect()
    };
    h.segment(shelf.left_top(), shelf.right_top(), 1.0, 0.5);
    h.fill(&work, shelf.top(), ink);
    h.note(pos2(shelf.right() + 7.0, shelf.top() - 1.0), Align2::LEFT_TOP, "Turned");
    h.note(pos2(shelf.right() + 7.0, shelf.top() + 13.0), Align2::LEFT_TOP, "down");
}

/// Four words with an ess each, for when nothing has played.
fn example(land: Rect, amount: f32, thresh: f32, ty: &dyn Fn(f32) -> f32) -> (Vec<Pos2>, Vec<Pos2>) {
    let n = 400;
    let mut down = 0.0f32;
    (0..n)
        .map(|k| {
            let t = k as f32 / (n - 1) as f32;
            let word = (t * 4.0).fract();
            let bump = (1.0 - ((word - 0.3) / 0.09).powi(2)).max(0.0);
            let share = -27.0 + 3.0 * (t * 40.0).sin() + 24.0 * bump.sqrt() * if t < 0.5 { 1.0 } else { 0.8 };
            let want = reduction(share - thresh, amount);
            down += if want > down { 1.0 } else { 0.3 } * (want - down);
            let x = land.left() + t * land.width();
            (pos2(x, ty(share.min(0.0))), pos2(x, down))
        })
        .unzip()
}
