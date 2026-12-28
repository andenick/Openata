//! The three delays as threads: where each has been, where it is now. Below, the keys that
//! sound, as tall as they are loud and as heavy as they are pressed.

use crate::machine::{CENTRE, SLOW, delay_ms, ensemble};
use crate::*;
use ct_ui::{Align2, Hero, Rect, pos2, vec2};

/// Seconds of past shown.
const SPAN: f32 = 3.2;
const REACH: f32 = 2.9;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let loom = Rect::from_min_max(r.min + vec2(0.0, 4.0), pos2(r.right() - 112.0, r.bottom() - 62.0));
    let (through, depth) = ensemble(h.p(ENSEMBLE));
    let (slow, fast) = (h.p(SLOW_RATE), h.p(FAST_RATE));
    let flutter = h.p(FLUTTER);
    let wide = h.p(SPREAD);
    let (ps, pf) = (h.slot(0), h.slot(1));
    let open = h.slot(2);
    let y = |ms: f32| loom.center().y - (ms - CENTRE) / REACH * loom.height() * 0.5;

    for ms in [CENTRE - 2.0, CENTRE, CENTRE + 2.0] {
        h.segment(pos2(loom.left(), y(ms)), pos2(loom.right(), y(ms)), 1.0, if ms == CENTRE { 0.35 } else { 0.13 });
    }
    // Behind the threads the straight path, as strong as it is heard.
    if through < 1.0 {
        h.segment(pos2(loom.left(), y(CENTRE)), pos2(loom.right(), y(CENTRE)), 6.0, 0.9 * (1.0 - through));
    }
    for k in 0..3 {
        // Newest at the right. The threads get thicker while something sounds.
        let pts = (0..=260)
            .map(|i| {
                let t = i as f32 / 260.0;
                let ago = (1.0 - t) * SPAN;
                pos2(loom.left() + t * loom.width(), y(delay_ms(k, ps - slow * ago, pf - fast * ago, depth, flutter)))
            })
            .collect::<Vec<_>>();
        // The ends stand side by side, so that the letters stay readable when threads meet.
        let end = pts[260] + vec2(8.0 + 23.0 * k as f32, 0.0);
        let mut pts = pts;
        pts.push(end);
        h.line_a(pts, 1.6 + 2.6 * open, (0.12 + 0.88 * through) * [1.0, 0.72, 0.5][k]);
        if through > 0.05 {
            h.dot(end, 10.5, 1.0);
            // Where in the room this line is heard.
            let side = (k as f32 - 1.0) * wide;
            let name = if side < -0.2 { "L" } else if side > 0.2 { "R" } else { "C" };
            let c = h.th.field;
            h.ui.painter().text(end, Align2::CENTER_CENTER, name, ct_ui::theme::bold(12.0), c);
        }
    }
    if through > 0.05 {
        // One full swing back from now: drag sideways for its length, up and down for its height.
        let shown = loom.width() / SPAN;
        let at = pos2((loom.right() - shown / slow).max(loom.left() + 10.0), y(CENTRE + depth * SLOW));
        let to_rate = |x: f32| shown / (loom.right() - x).max(4.0);
        let to_ensemble = |py: f32| {
            let depth = (CENTRE - (py - loom.center().y) / (loom.height() * 0.5) * REACH - CENTRE) / SLOW;
            // The inverse of `ensemble`.
            ((0.09 + 3.4 * (depth - 0.35).max(0.0)).sqrt() - 0.3) / 1.7
        };
        let text = format!("one swing: {:.1} s", 1.0 / slow);
        h.note(pos2(at.x + 13.0, (at.y - 9.0).min(y(CENTRE + 2.0) - 10.0)), Align2::LEFT_CENTER, text);
        h.handle(at, 7.0, Some((SLOW_RATE, &to_rate)), Some((ENSEMBLE, &to_ensemble)));
    } else {
        h.note(pos2(loom.left(), y(CENTRE + 2.0) - 12.0), Align2::LEFT_CENTER, "Ensemble is off: every key goes straight through.");
    }
    h.note(pos2(r.right(), y(CENTRE + 2.0)), Align2::RIGHT_CENTER, "+2 ms");
    h.note(pos2(r.right(), y(CENTRE - 2.0)), Align2::RIGHT_CENTER, "-2 ms");

    keys(h, Rect::from_min_max(pos2(r.left(), r.bottom() - 50.0), r.max));
}

fn keys(h: &mut Hero, r: Rect) {
    let (lo, hi) = (24.0f32, 108.0f32);
    let w = r.width() / (hi - lo + 1.0);
    let x = |key: f32| r.left() + (key - lo + 0.5) * w;
    let base = r.bottom() - 15.0;
    for k in 24..=108 {
        let black = matches!(k % 12, 1 | 3 | 6 | 8 | 10);
        // A tick leans as far as its clock is out of tune.
        let lean = h.slot(4 + k as usize % 12) * 0.35;
        let tall = if black { 5.0 } else { 10.0 };
        h.segment(pos2(x(k as f32), base), pos2(x(k as f32) + lean, base - tall), 1.5, if black { 0.3 } else { 0.5 });
        if k % 12 == 0 {
            h.note(pos2(x(k as f32), r.bottom()), Align2::CENTER_BOTTOM, format!("C{}", k / 12 - 1));
        }
    }
    for i in 0..16 {
        let (key, level, press) = (h.slot(16 + 3 * i), h.slot(17 + 3 * i), h.slot(18 + 3 * i));
        if key >= 0.0 && level > 0.0 {
            let c = x(key.clamp(lo, hi));
            let half = 2.5 + 4.5 * press;
            let colour = h.th.ink;
            h.block(Rect::from_min_max(pos2(c - half, base - 4.0 - 30.0 * level), pos2(c + half, base)), 2.0, colour);
        }
    }
}
