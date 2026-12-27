//! Twelve tiles to choose from, and a pad covered with the waves you would hear at each place.

use crate::*;
use ct_ui::{Align2, Color32, Hero, Pos2, Rect, egui, pos2, vec2};
use engines::MEANING;
use std::cell::RefCell;

/// Points per small wave.
const DOTS: usize = 72;
const COLS: usize = 5;
const ROWS: usize = 4;
/// Store layout: engine, texture, the pad's waves, the tiles' waves.
const PAD: usize = 2;
const TILES: usize = PAD + COLS * ROWS * DOTS;
const ALL: usize = TILES + 12 * DOTS;

thread_local!(static SKETCH: RefCell<Option<Engine>> = const { RefCell::new(None) });

/// Two cycles of what the real engine plays with these knobs.
fn wave(kind: usize, knobs: [f32; 3], out: &mut [f32]) {
    SKETCH.with_borrow_mut(|e| {
        let e = e.get_or_insert_with(|| {
            let mut e = Engine::new(3);
            e.prepare(24_000.0);
            e
        });
        e.reset(kind);
        let (mut l, mut r) = ([0.0f32; 1024], [0.0f32; 1024]);
        let hz = 24_000.0 / (DOTS as f32 * 2.0);
        for k in 0..32 {
            let turn = Turn {
                n: 32,
                sr: 24_000.0,
                hz: (hz, hz),
                structure: (knobs[0], knobs[0]),
                bright: (knobs[1], knobs[1]),
                texture: (knobs[2], knobs[2]),
                strike: (k == 0).then_some(0.8),
                ring: 1.0,
            };
            let at = k * 32..(k + 1) * 32;
            e.render(&turn, &[1.0; 32], &mut l[at.clone()], &mut r[at]);
        }
        // Start where the wave rises through its middle, so that neighbours line up.
        let tail = &l[560..];
        let mean = tail.iter().sum::<f32>() / tail.len() as f32;
        let from = (1..144).find(|&k| tail[k - 1] < mean && tail[k] >= mean).unwrap_or(0);
        let part = &tail[from..from + DOTS * 4];
        let top = part.iter().fold(1e-4f32, |a, v| a.max((v - mean).abs()));
        for (k, o) in out.iter_mut().enumerate() {
            *o = (part[k * 4] - mean) / top;
        }
    });
}

pub fn hero(h: &mut Hero) {
    let kind = (h.p(ENGINE) as usize).min(NAMES.len() - 1);
    let (s, b, x) = (h.p(STRUCTURE), h.p(BRIGHT), h.p(TEXTURE));
    if h.mem.store.len() != ALL {
        h.mem.store = vec![0.0; ALL];
        h.mem.store[0] = -1.0;
        for k in 0..12 {
            wave(k, [0.45, 0.5, 0.12], &mut h.mem.store[TILES + k * DOTS..TILES + (k + 1) * DOTS]);
        }
    }
    if h.mem.store[0] != kind as f32 || (h.mem.store[1] - x).abs() > 0.004 {
        (h.mem.store[0], h.mem.store[1]) = (kind as f32, x);
        for row in 0..ROWS {
            for col in 0..COLS {
                let k = PAD + (row * COLS + col) * DOTS;
                let at = [(col as f32 + 0.5) / COLS as f32, (row as f32 + 0.5) / ROWS as f32, x];
                wave(kind, at, &mut h.mem.store[k..k + DOTS]);
            }
        }
    }
    let trace = |h: &Hero, from: usize, mid: Pos2, size: egui::Vec2| -> Vec<Pos2> {
        h.mem.store[from..from + DOTS].iter().enumerate().map(|(k, v)| mid + vec2((k as f32 / (DOTS - 1) as f32 - 0.5) * size.x, -v * size.y * 0.5)).collect()
    };

    // The tiles.
    let (gap, left) = (6.0, h.rect.left());
    let tile = vec2(86.0, (h.rect.height() - 2.0 * gap) / 3.0);
    let (ink, field, high) = (h.th.ink, h.th.field, h.th.field_hi);
    for k in 0..12 {
        let min = pos2(left + (k % 4) as f32 * (tile.x + gap), h.rect.top() + (k / 4) as f32 * (tile.y + gap));
        let r = Rect::from_min_size(min, tile);
        let resp = h.ui.interact(r, egui::Id::unique(("tile", k)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.hovered() {
            h.ctl.hover = Some(ENGINE);
        }
        if resp.clicked() {
            h.sh.checkpoint("Engine");
            h.sh.edit_plain(ENGINE, k as f32);
        }
        let on = k == kind;
        let fill = if on { ink } else if resp.hovered() { high } else { ink.gamma_multiply(0.10) };
        h.block(r, 5.0, fill);
        let pen: Color32 = if on { field } else { ink };
        let pts = trace(h, TILES + k * DOTS, pos2(r.center().x, r.top() + 24.0), vec2(tile.x - 20.0, 24.0));
        h.ui.painter().line(pts, egui::Stroke::new(if on { 2.5 } else { 1.5 }, pen));
        h.ui.painter().text(pos2(r.center().x, r.bottom() - 7.0), Align2::CENTER_BOTTOM, NAMES[k], ct_ui::theme::bold(12.0), pen);
    }

    // The pad: Structure across, Brightness up.
    let pad = Rect::from_min_max(pos2(left + 4.0 * (tile.x + gap) + 14.0, h.rect.top()), pos2(h.rect.right() - 54.0, h.rect.bottom() - 20.0));
    h.block(pad, 5.0, ink.gamma_multiply(0.07));
    let cell = vec2(pad.width() / COLS as f32, pad.height() / ROWS as f32);
    for row in 0..ROWS {
        for col in 0..COLS {
            let mid = pos2(pad.left() + (col as f32 + 0.5) * cell.x, pad.bottom() - (row as f32 + 0.5) * cell.y);
            // Waves near the point are what you hear.
            let far = (((mid.x - pad.left()) / pad.width() - s).powi(2) + ((pad.bottom() - mid.y) / pad.height() - b).powi(2)).sqrt();
            let near = (1.0 - far * 2.6).max(0.0);
            let pts = trace(h, PAD + (row * COLS + col) * DOTS, mid, vec2(cell.x - 14.0, cell.y - 16.0));
            h.line_a(pts, 1.0 + 1.2 * near, 0.35 + 0.5 * near);
        }
    }
    let spot = |s: f32, b: f32| pos2(pad.left() + s * pad.width(), pad.bottom() - b * pad.height());
    let bar = pos2(h.rect.right() - 20.0, 0.0).x;
    let up = |v: f32| pad.bottom() - 9.0 - v * (pad.height() - 9.0);
    h.segment(pos2(bar, pad.top()), pos2(bar, up(0.0)), 1.5, 0.45);
    for v in 0..VOICES {
        let q = |k: usize| h.slot(v * PER_VOICE + k);
        let loud = q(3).min(1.0).sqrt();
        if loud > 0.05 {
            let (p, t) = (spot(q(0), q(1)), up(q(2)));
            h.segment(spot(s, b), p, 1.0, 0.5);
            h.dot(p, 2.5 + 3.5 * loud, 1.0);
            h.segment(pos2(bar - 9.0, t), pos2(bar + 9.0, t), 2.5, 0.4 + 0.6 * loud);
        }
    }
    let (l, w, y, tall) = (pad.left(), pad.width(), pad.bottom(), pad.height());
    drag(h, pad, (STRUCTURE, &|p| (p.x - l) / w), (BRIGHT, &|p| (y - p.y) / tall));
    h.handle(spot(s, b), 9.0, Some((STRUCTURE, &|px| (px - l) / w)), Some((BRIGHT, &|py| (y - py) / tall)));
    h.handle(pos2(bar, up(x)), 7.0, None, Some((TEXTURE, &|py| (y - 9.0 - py) / (tall - 9.0))));
    // What the three knobs turn in this engine.
    let mean = MEANING[kind];
    h.note(pos2(pad.left(), h.rect.bottom() + 2.0), Align2::LEFT_BOTTOM, format!("Structure: {}", mean[0]));
    h.note(pos2(pad.right(), h.rect.bottom() + 2.0), Align2::RIGHT_BOTTOM, format!("Brightness: {}", mean[1]));
    h.note(pos2(bar, h.rect.bottom() + 2.0), Align2::CENTER_BOTTOM, mean[2]);
}

type Knob<'a> = (usize, &'a dyn Fn(Pos2) -> f32);
/// Dragging anywhere in `r` moves both knobs, not only the handle.
fn drag(h: &mut Hero, r: Rect, a: Knob, b: Knob) {
    let resp = h.ui.interact(r, egui::Id::unique(("pad", a.0)), egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Crosshair);
    if resp.hovered() || resp.dragged() {
        h.ctl.hover = Some(a.0);
    }
    if resp.drag_started() || resp.clicked() {
        h.sh.checkpoint("Structure and Brightness");
    }
    for (i, value) in [a, b] {
        if resp.drag_started() || resp.clicked() {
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
}
