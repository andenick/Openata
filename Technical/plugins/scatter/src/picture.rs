use crate::pattern::*;
use crate::*;
use ct_ui::egui::{CursorIcon, Id, Sense, Stroke};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

/// A decaying hit: tall at the left, thin at the right, standing on `base`.
fn wedge(h: &mut Hero, r: Rect, from: f32, to: f32, alpha: f32) {
    let n = 10;
    let mut pts = vec![pos2(r.left(), r.bottom())];
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let env = (1.0 - (from + (to - from) * t)).max(0.0).powf(1.7);
        pts.push(pos2(r.left() + t * r.width(), r.bottom() - env * r.height()));
    }
    pts.push(r.right_bottom());
    let c = h.th.ink_a(alpha);
    // The curve is concave, so fill it as a strip, then draw its edge smooth.
    let top = pts[1..=n + 1].to_vec();
    h.fill(&top, r.bottom(), c);
    if r.width() > 5.0 && alpha == 1.0 {
        h.line(top, 1.0);
    }
}

/// Draws what an effect does to a sound, over `r`. `steps` is how many steps wide the block is.
#[allow(clippy::too_many_arguments)]
fn glyph(h: &mut Hero, r: Rect, fx: u8, amt: f32, steps: usize, repeats: &[(f32, f32, f32, f32)], a: f32) {
    let ink = h.th.ink_a(a);
    let (w, base) = (r.width(), r.bottom());
    match fx {
        REPEAT => {
            for &(x, width, level, lift) in repeats {
                let left = r.left() + x * w;
                let width = (width * w - 1.0).max(1.0);
                let up = lift * r.height() * 0.5;
                let height = (r.height() * (0.25 + 0.75 * level) * 0.86).min(r.height() - up).max(r.height() * 0.25);
                let bottom = base - up;
                let top = (bottom - height).max(r.top());
                wedge(h, Rect::from_min_max(pos2(left, top), pos2(left + width, bottom)), 0.0, 0.9, a);
            }
        }
        GATE => {
            for &(x, width, ..) in repeats {
                h.block(Rect::from_min_size(pos2(r.left() + x * w, r.top()), vec2((width * w).max(1.0), r.height())), 1.0, ink);
            }
        }
        REVERSE => {
            let flipped = Rect::from_min_max(pos2(r.right(), r.top()), pos2(r.left(), base));
            let n = 14;
            let pts: Vec<Pos2> = (0..=n)
                .map(|k| {
                    let t = k as f32 / n as f32;
                    pos2(r.left() + t * w, base - (0.06 + 0.94 * t.powf(1.7)) * flipped.height())
                })
                .collect();
            h.fill(&pts, base, ink);
            if a == 1.0 {
                h.line(pts, 1.0);
            }
        }
        SLOW | HALT => {
            // Cycles of a wave on a tape: evenly stretched, or running down.
            let small = w < 20.0;
            let n = if small { 4 } else if fx == SLOW { 3 * steps + 1 } else { 5 + 2 * steps };
            let reach = if fx == HALT { 1.0 - 0.55 * amt } else { 1.0 };
            for k in 0..n {
                let t = k as f32 / n as f32;
                let x = if fx == HALT { (1.0 - (1.0 - t).sqrt()) * 1.25 * reach } else { t + 0.5 / n as f32 };
                let level = if fx == HALT { 1.0 - 0.75 * t } else { 0.9 };
                if x < 0.99 {
                    let px = r.left() + 1.5 + x * (w - 3.0);
                    h.segment(pos2(px, base - level * r.height()), pos2(px, base), if small { 1.5 } else { 3.0 }, a);
                }
            }
        }
        JUMP => {
            wedge(h, Rect::from_min_max(pos2(r.left(), r.top() + r.height() * 0.4), r.max), 0.0, 0.9, a);
        }
        CRUSH => {
            let n = 4 * steps;
            for k in 0..n {
                let t = (k % 4) as f32 / 4.0;
                let level = (((1.0 - t).powf(1.4)) * 4.0).ceil() / 4.0;
                let c = Rect::from_min_max(pos2(r.left() + k as f32 / n as f32 * w, base - level * r.height()), pos2(r.left() + (k + 1) as f32 / n as f32 * w + 0.3, base));
                h.block(c, 0.0, ink);
            }
        }
        SWEEP => {
            let low = 0.35 - 0.3 * amt;
            let pts: Vec<Pos2> = (0..=20)
                .map(|k| {
                    let t = k as f32 / 20.0;
                    pos2(r.left() + t * w, base - (low + (1.0 - low) * (1.0 - t * t * (3.0 - 2.0 * t))) * r.height())
                })
                .collect();
            h.fill(&pts, base, ink);
            if a == 1.0 {
                h.line(pts, 1.0);
            }
        }
        MUTE => {
            let c = r.center();
            let d = (r.height() * 0.2).min(9.0);
            h.segment(c + vec2(-d, -d), c + vec2(d, d), 2.5, a);
            h.segment(c + vec2(-d, d), c + vec2(d, -d), 2.5, a);
        }
        _ => {
            let y = base - 1.0;
            h.segment(pos2(r.left(), y), pos2(r.right(), y), 2.0, a);
        }
    }
}

const BRUSH: usize = 0;
const PAINT: usize = 1;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let sh = h.sh;
    let get = move |i: usize| sh.plain(i);
    let cycle = h.slot(3) as i64;
    let pattern = Pattern::resolve(&get, cycle);
    let beat = h.slot(0) - 1.0;
    let playing = h.sh.viz.peak[0].get() + h.sh.viz.peak[2].get() > 1e-4;
    if h.mem.store[BRUSH] == 0.0 {
        h.mem.store[BRUSH] = 1.0 + REPEAT as f32;
    }

    // Palette: pick an effect, then paint it. It doubles as the key to the picture.
    let cw = r.width() / FX.len() as f32;
    for (k, name) in FX.iter().enumerate() {
        let c = Rect::from_min_size(pos2(r.left() + k as f32 * cw, r.top() - 4.0), vec2(cw - 4.0, 24.0));
        let resp = h.ui.interact(c, Id::unique(("brush", k)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if resp.clicked() {
            h.mem.store[BRUSH] = 1.0 + k as f32;
        }
        let chosen = h.mem.store[BRUSH] as usize == k + 1;
        let (hi, ink) = (h.th.field_hi, h.th.ink);
        if chosen {
            h.block(c, 4.0, hi);
            h.ui.painter().rect_stroke(c, 4.0, Stroke::new(2.0, ink), ct_ui::egui::StrokeKind::Inside);
        } else if resp.hovered() {
            h.block(c, 4.0, hi);
        }
        let g = Rect::from_center_size(pos2(c.left() + 14.0, c.center().y), vec2(14.0, 12.0));
        let demo = [(0.0, 0.5, 1.0, 0.0), (0.5, 0.5, 0.8, 0.0)];
        let bars = [(0.0, 0.28, 1.0, 0.0), (0.5, 0.28, 1.0, 0.0)];
        glyph(h, g, k as u8, 0.5, 1, if k as u8 == GATE { &bars } else { &demo }, 1.0);
        h.note(pos2(c.left() + 26.0, c.center().y), Align2::LEFT_CENTER, *name);
    }

    // Tiles.
    let left = r.left() + 58.0;
    let lane = Rect::from_min_max(pos2(left, r.top() + 30.0), pos2(r.right(), r.top() + 126.0));
    let w = lane.width() / 16.0;
    let n = pattern.n;
    let cell = |a: usize, len: usize| Rect::from_min_max(pos2(lane.left() + a as f32 * w + 1.5, lane.top()), pos2(lane.left() + (a + len) as f32 * w - 1.5, lane.bottom()));
    let mut k = 0;
    while k < 16 {
        if k >= n {
            let (c, lo) = (cell(k, 1), h.th.field_lo);
            h.block(Rect::from_min_max(pos2(c.left(), c.bottom() - 4.0), c.max), 2.0, lo);
            k += 1;
            continue;
        }
        let s = pattern.step[k];
        let (joined, fx) = (s.fx != THRU, s.fx);
        let len = if joined { s.len } else { 1 };
        let c = cell(k, len);
        let now = playing && beat >= k as f32 && beat < (k + len) as f32;
        let bg = if fx == THRU { h.th.ink_a(if k % 4 == 0 { 0.13 } else { 0.07 }) } else { h.th.field_hi };
        h.block(c, 4.0, bg);
        let a = if s.fired || fx == THRU { 1.0 } else { 0.22 };
        if fx != THRU {
            let inner = c.shrink2(vec2(5.0, 0.0));
            let inner = Rect::from_min_max(pos2(inner.left(), c.top() + 10.0), pos2(inner.right(), c.bottom() - 9.0));
            // Repeats and gates come from the same function that plays them.
            let mut parts = vec![];
            if fx == REPEAT || fx == GATE {
                let (from, to) = (pattern.at(k), pattern.at(k + len));
                let mut p = pattern;
                p.step[k..k + len].iter_mut().for_each(|s| s.fired = true);
                let mut at = from;
                let mut count = 0;
                while at < to - 1e-6 && parts.len() < 200 {
                    let g = p.segment(at + 1e-6);
                    let open = get(LENGTH) as f64 * if fx == GATE { 0.5 } else { 1.0 };
                    let part = ((at - from) / (to - from), (g.end - at) * open / (to - from));
                    parts.push((part.0 as f32, part.1 as f32, g.gain, p.climb(count) / 24.0));
                    count += 1;
                    at = g.end.max(at + 1e-4);
                }
                // Falling staircases start high.
                let lowest = parts.iter().fold(0.0f32, |m, p| m.min(p.3));
                parts.iter_mut().for_each(|p| p.3 -= lowest);
            }
            let inner = if fx == JUMP { Rect::from_min_max(inner.min + vec2(0.0, 8.0), inner.max) } else { inner };
            glyph(h, inner, fx, s.amt, len, &parts, a);
            if s.mutated && s.fired {
                h.dot(pos2(c.right() - 7.0, c.top() + 6.0), 2.5, 1.0);
            }
        }
        if now {
            let ink = h.th.ink;
            h.ui.painter().rect_stroke(c, 4.0, Stroke::new(2.0, ink), ct_ui::egui::StrokeKind::Inside);
        }
        k += len;
    }
    // Where a Jump takes its sound from.
    for k in 0..n {
        let s = pattern.step[k];
        if s.fx == JUMP {
            let a = if s.fired { 1.0 } else { 0.25 };
            let mid = |k: f32| lane.left() + (k + 0.5) * w;
            let (to, from) = (mid(k as f32), mid(k as f32 - s.back as f32));
            let (top, foot) = (lane.top() + 5.0, lane.top() + 27.0);
            let gone = from < lane.left();
            let x0 = if gone { lane.left() - 6.0 } else { from };
            let mut pts = if gone { vec![] } else { vec![pos2(x0, foot - 6.0)] };
            // Rounded elbows along the top, clear of the shapes below.
            let turn = |a: Pos2, b: Pos2, c: Pos2| (0..=6).map(move |i| {
                let t = i as f32 / 6.0;
                let (p, q) = (a + (b - a) * t, b + (c - b) * t);
                p + (q - p) * t
            });
            if gone {
                pts.push(pos2(x0, top));
            } else {
                pts.extend(turn(pos2(x0, top + 6.0), pos2(x0, top), pos2(x0 + 6.0, top)));
            }
            pts.extend(turn(pos2(to - 6.0, top), pos2(to, top), pos2(to, top + 6.0)));
            pts.push(pos2(to, foot));
            h.line_a(pts, 2.0, a);
            h.line_a(vec![pos2(to - 4.5, foot - 5.0), pos2(to, foot), pos2(to + 4.5, foot - 5.0)], 2.0, a);
            if !gone {
                h.dot(pos2(x0, foot - 5.0), 3.5, a);
            }
        }
    }
    paint(h, lane, w, n);

    // What came out, on the same time axis.
    let strip = Rect::from_min_max(pos2(left, lane.bottom() + 6.0), pos2(r.right(), lane.bottom() + 34.0));
    let peak = (0..n * 16).fold(0.1f32, |m, k| m.max(h.sh.viz.curve(0, k)));
    for k in 0..n * 16 {
        let v = h.sh.viz.curve(0, k) / peak * strip.height() * 0.5;
        let x = strip.left() + (k as f32 + 0.5) * w / 16.0;
        let y = strip.center().y;
        h.segment(pos2(x, y - v.max(0.5)), pos2(x, y + v.max(0.5)), w / 16.0 * 0.7, 0.6);
    }

    for (y, name) in [(lane.center().y, "Steps"), (strip.center().y, "Out"), (strip.bottom() + 6.0 + (r.bottom() - 2.0 - strip.bottom()) * 0.5, "Amount")] {
        h.note(pos2(r.left(), y), Align2::LEFT_CENTER, name);
    }
    // Amounts.
    let amounts = Rect::from_min_max(pos2(left, strip.bottom() + 6.0), pos2(r.right(), r.bottom() + 4.0));
    let current = playing.then_some(beat as usize);
    h.steps(amounts, AMT1, 16, current, |k| k < n && pattern.step[k].fx != THRU && pattern.step[k].fx != MUTE);
    if playing {
        let x = lane.left() + beat.min(n as f32) * w;
        h.segment(pos2(x, lane.top() - 3.0), pos2(x, strip.bottom() + 2.0), 2.5, 1.0);
    }
}

/// Click a tile to set the chosen effect, click again to clear it, drag to paint across.
fn paint(h: &mut Hero, lane: Rect, w: f32, n: usize) {
    let resp = h.ui.interact(lane, Id::unique("tiles"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
    if let Some(p) = resp.hover_pos() {
        let k = (((p.x - lane.left()) / w).max(0.0) as usize).min(15);
        h.ctl.hover = Some(FX1 + k);
        if k < n {
            let c = Rect::from_min_size(pos2(lane.left() + k as f32 * w + 1.5, lane.top()), vec2(w - 3.0, lane.height()));
            let ink = h.th.ink_a(0.5);
            h.ui.painter().rect_stroke(c, 4.0, Stroke::new(1.5, ink), ct_ui::egui::StrokeKind::Inside);
        }
    }
    let Some(p) = resp.interact_pointer_pos() else { return };
    let k = (((p.x - lane.left()) / w).max(0.0) as usize).min(15);
    let i = FX1 + k;
    if resp.drag_started() || resp.clicked() {
        let brush = h.mem.store[BRUSH] - 1.0;
        h.sh.checkpoint("Pattern");
        h.mem.store[PAINT] = if h.sh.plain(i) == brush { THRU as f32 } else { brush };
    }
    if (resp.dragged() || resp.clicked()) && h.sh.plain(i) != h.mem.store[PAINT] {
        h.sh.begin(i);
        h.sh.set_norm(i, h.sh.specs[i].to_norm(h.mem.store[PAINT]));
        h.sh.end(i);
    }
}
