//! Every possible note at once: how far out each turn reaches, for every setting of Edge. One line
//! splits in two, four, and then into a thicket. Sounding notes are dots that dance on its branches.

use crate::*;
use chaos::{COLUMNS, diagram, portrait};
use ct_ui::{Align2, Hero, Pos2, Rect, egui, pos2, vec2};

/// Turns of the past that stay visible for each note.
const ECHOES: usize = 10;
/// Smallest reach that is drawn, as a share of `c`. A few turns in the wildest corner fall below it.
const LOW: f32 = 0.35;

pub fn hero(h: &mut Hero) {
    let edge = h.p(EDGE);
    let side = 176.0;
    let map = Rect::from_min_max(h.rect.min + vec2(0.0, 26.0), pos2(h.rect.right() - side - 26.0, h.rect.bottom() - 24.0));
    let x_of = |e: f32| map.left() + e * map.width();
    let y_of = |p: f32| map.bottom() - ((p - LOW) / (2.12 - LOW)).clamp(0.0, 1.0) * map.height();

    // The thicket, darker where turns gather.
    let mut mesh = egui::Mesh::default();
    let w = map.width() / COLUMNS as f32;
    for (k, col) in diagram().iter().enumerate() {
        let e = k as f32 / (COLUMNS - 1) as f32;
        let x = x_of(e);
        // Near the knob the drawing is at full strength.
        let near = (1.0 - (e - edge).abs() * 5.0).max(0.0);
        let ink = h.th.ink.gamma_multiply(0.30 + 0.30 * near);
        let mut tops = *col;
        tops.sort_by(f32::total_cmp);
        let mut last = f32::MIN;
        for p in tops {
            let y = y_of(p);
            // Turns that land on the same spot are drawn once, as one firm mark.
            if (y - last).abs() > 0.9 && p > LOW {
                mesh.add_colored_rect(Rect::from_min_size(pos2(x - w * 0.5, y - 0.8), vec2(w, 1.6)), ink);
                last = y;
            }
        }
    }
    h.ui.painter().add(mesh);

    // The chosen edge, and each note at its own.
    let rail = map.bottom() + 6.0;
    h.segment(pos2(map.left(), rail), pos2(map.right(), rail), 1.5, 0.45);
    h.segment(pos2(x_of(edge), map.top()), pos2(x_of(edge), rail), 1.5, 0.9);
    if h.mem.store.len() != VOICES * ECHOES {
        h.mem.store = vec![0.0; VOICES * ECHOES];
    }
    for v in 0..VOICES {
        let q = |k: usize| h.slot(v * PER_VOICE + k);
        let (at, loud, reach) = (q(0), q(1).min(1.0).sqrt(), q(2));
        let past = &mut h.mem.store[v * ECHOES..(v + 1) * ECHOES];
        if loud < 0.05 {
            past.fill(0.0);
            continue;
        }
        past.rotate_right(1);
        past[0] = reach;
        let past = past.to_vec();
        let x = x_of(at);
        h.segment(pos2(x_of(edge), rail), pos2(x, rail), 4.0, 0.9);
        h.segment(pos2(x, map.top()), pos2(x, rail), 1.0, 0.35);
        for (k, p) in past.iter().enumerate().rev().filter(|(_, p)| **p > 0.0) {
            let fade = 1.0 - k as f32 / ECHOES as f32;
            h.dot(pos2(x, y_of(*p)), (1.5 + 4.0 * loud) * (0.45 + 0.55 * fade), 0.35 + 0.65 * fade);
        }
    }
    let (left, wide) = (map.left(), map.width());
    drag(h, map, (EDGE, &|p| (p.x - left) / wide));
    h.handle(pos2(x_of(edge), rail), 9.0, Some((EDGE, &|px| (px - left) / wide)), None);
    h.title(h.rect.left_top(), Align2::LEFT_TOP, "How far each turn reaches");
    let foot = h.rect.bottom() + 4.0;
    for (e, name) in [(0.08, "purr"), (0.44, "growl"), (0.8, "storm")] {
        if (e - edge).abs() > 0.07 {
            h.note(pos2(x_of(e), foot), Align2::CENTER_BOTTOM, name);
        }
    }

    // The path itself: live for the newest note, computed while nothing sounds.
    let box_ = Rect::from_min_max(pos2(h.rect.right() - side, h.rect.top() + 26.0), h.rect.max);
    let sounding = h.slot(SOUNDING) > 0.0;
    let mut path = vec![[0.0f32; 2]; if sounding { 400 } else { 800 }];
    if sounding {
        let (mut x, mut y) = (vec![0.0; 400], vec![0.0; 400]);
        h.sh.viz.history(TRACE_X).latest(&mut x);
        h.sh.viz.history(TRACE_Y).latest(&mut y);
        path = x.into_iter().zip(y).map(|(x, y)| [x, y]).collect();
    } else {
        portrait(edge, &mut path);
    }
    let scale = (box_.width() / 3.9).min(box_.height() / 3.7);
    let mid = box_.center() + vec2(-0.12 * scale, -0.1 * scale);
    let pts: Vec<Pos2> = path.iter().map(|p| mid + vec2(p[0], -p[1]) * scale).collect();
    // Older turns fade, so the newest one can be followed.
    for (k, part) in pts.windows(2).collect::<Vec<_>>().chunks(pts.len() / 8).enumerate() {
        let age = (k + 1) as f32 / 8.0;
        let line: Vec<Pos2> = part.iter().map(|w| w[0]).chain(part.last().map(|w| w[1])).collect();
        h.line_a(line, 1.0 + 1.5 * age * age, 0.25 + 0.65 * age * age);
    }
    if sounding && let Some(p) = pts.last() {
        h.dot(*p, 5.0, 1.0);
    }
    h.title(pos2(box_.left(), h.rect.top()), Align2::LEFT_TOP, if sounding { "Newest note" } else { "Its path" });
}

/// Dragging anywhere in `r` moves a knob, not only its handle.
fn drag(h: &mut Hero, r: Rect, (i, value): (usize, &dyn Fn(Pos2) -> f32)) {
    let resp = h.ui.interact(r, egui::Id::unique(("map", i)), egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Crosshair);
    if resp.hovered() || resp.dragged() {
        h.ctl.hover = Some(i);
    }
    if resp.drag_started() || resp.clicked() {
        h.sh.checkpoint(h.sh.specs[i].name);
        h.sh.begin(i);
    }
    if (resp.dragged() || resp.clicked())
        && let Some(p) = resp.interact_pointer_pos()
    {
        h.sh.set_norm(i, h.sh.specs[i].to_norm(value(p)));
    }
    if resp.drag_stopped() || resp.clicked() {
        h.sh.end(i);
    }
}
