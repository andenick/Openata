//! The tail as a surface: frequency across, time towards you, level up.

use crate::*;
use ct_ui::egui::{Shape, Stroke};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

const PEAK: f32 = 84.0;

/// Where a point of the surface lands on the field.
struct View {
    r: Rect,
}
impl View {
    /// `x` 0..1 across, `t` 0 (now, far) to 1 (later, near), `v` 0..1 up.
    fn at(&self, x: f32, t: f32, v: f32) -> Pos2 {
        let left = self.r.left() + 56.0 * (1.0 - t);
        let right = self.r.right() - 56.0 * t;
        let y = self.r.top() + PEAK + t * (self.r.height() - PEAK);
        pos2(left + x * (right - left), y - v * PEAK)
    }
}
fn x_of(hz: f32) -> f32 {
    (hz / 40.0).ln() / 400f32.ln()
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let view = View { r: Rect::from_min_max(full.min + vec2(0.0, 2.0), full.max - vec2(132.0, 20.0)) };
    let bpm = h.sh.viz.bpm.get() as f64;
    let shape = shape_in(|i| h.p(i), bpm, h.sh.clock.beats_per_bar.get() as f64);
    let frozen = h.on(FREEZE);
    let depth = depth_s(shape.decay_s);
    let (lc, hc) = (h.p(LOWCUT), h.p(HIGHCUT));
    let eq = |hz: f32| -10.0 * (1.0 + (lc / hz).powi(4)).log10() - 10.0 * (1.0 + (hz / hc).powi(4)).log10();
    let level = |hz: f32, t: f32| {
        let fall = if frozen { 0.0 } else { 60.0 * t * depth / shape.rt60(hz) };
        ((eq(hz) - fall) / 60.0 + 1.0).clamp(0.0, 1.0)
    };
    let head = h.slot(slot::HEAD) as usize;
    let phase = h.slot(slot::PHASE).clamp(0.0, 1.0);
    let (paper, ink) = (h.th.field, h.th.ink);
    for s in 0..SLICES {
        // What the settings predict: a sound now, and what is left of it later.
        let t = s as f32 / (SLICES - 1) as f32;
        let pts: Vec<Pos2> = (0..=96).map(|k| k as f32 / 96.0).map(|x| view.at(x, t, level(40.0 * 400f32.powf(x), t))).collect();
        let base = view.at(0.0, t, 0.0).y;
        h.fill(&pts, base + 1.0, paper);
        h.line_a(pts, 1.0, 0.5);
    }
    for s in 0..SLICES {
        // What the reverb really played that long ago, moving forward as it ages.
        let age = if s == 0 { 0.0 } else { (s as f32 - 1.0 + phase) / (SLICES - 1) as f32 };
        if age > 1.0 {
            continue;
        }
        let row = (head + SLICES - s) % SLICES;
        let v = |k: usize| h.sh.viz.curve((row * POINTS + k) / viz::CURVE, (row * POINTS + k) % viz::CURVE);
        let pts: Vec<Pos2> = (0..POINTS).map(|k| view.at(k as f32 / (POINTS - 1) as f32, age, v(k))).collect();
        h.fill(&pts, view.at(0.0, age, 0.0).y, ink);
        h.ui.painter().add(Shape::line(pts, Stroke::new(1.2, paper)));
    }
    for hz in [100.0, 300.0, 1000.0, 3000.0, 10000.0] {
        let p = view.at(x_of(hz), 1.0, 0.0);
        h.segment(p, p + vec2(0.0, 4.0), 1.0, 0.6);
        h.note(pos2(p.x, full.bottom() + 2.0), Align2::CENTER_BOTTOM, if hz < 1000.0 { format!("{hz}") } else { format!("{}k", hz / 1000.0) });
    }
    for t in [0.0, 0.5, 1.0] {
        let p = view.at(1.0, t, 0.0);
        h.segment(p, p + vec2(5.0, 0.0), 1.0, 0.6);
        let s = t * depth;
        h.note(p + vec2(9.0, 0.0), Align2::LEFT_CENTER, if t == 0.0 { "now".into() } else { format!("{s:.1} s") });
    }
    let x = full.right();
    h.title(pos2(x, full.top()), Align2::RIGHT_TOP, "Ducked");
    let d = h.slot(slot::DUCK);
    h.number(pos2(x, full.top() + 18.0), Align2::RIGHT_TOP, 26.0, format!("{:.1} dB", d.min(0.0) + 0.0));
    // The same by band: bars hang down by the reduction, against the depth the knob allows.
    let bars = Rect::from_min_max(pos2(x - 92.0, full.top() + 62.0), pos2(x, full.bottom() - 18.0));
    let (track, ink) = (h.th.ink_a(0.14), h.th.ink);
    for k in 0..4 {
        let cell = Rect::from_min_size(bars.min + vec2(k as f32 * 24.0, 0.0), vec2(20.0, bars.height()));
        let y = |db: f32| cell.top() + (db / 24.0).clamp(0.0, 1.0) * cell.height();
        h.block(cell, 2.0, track);
        let g = -h.slot(slot::BAND + k);
        h.block(Rect::from_min_max(cell.min, pos2(cell.right(), y(g).max(cell.top() + 2.0))), 2.0, ink);
        let limit = y(h.p(DUCK));
        h.segment(pos2(cell.left(), limit), pos2(cell.right(), limit), 1.5, 0.7);
    }
    h.note(pos2(bars.left(), full.bottom() + 2.0), Align2::LEFT_BOTTOM, "Low");
    h.note(pos2(x, full.bottom() + 2.0), Align2::RIGHT_BOTTOM, "High");
    let w = |x: f32| (x - view.r.left() - 56.0) / (view.r.width() - 56.0);
    let hz_far = |x: f32| 40.0 * 400f32.powf(w(x).clamp(0.0, 1.0));
    let y_v = |p: Pos2, v: f32, y: f32| v + (p.y - y) / PEAK;
    let p = view.at(x_of(lc.max(42.0)), 0.0, level(lc.max(42.0), 0.0));
    h.handle(p, 7.0, Some((LOWCUT, &|x| if w(x) < 0.01 { 20.0 } else { hz_far(x) })), None);
    // Grab the surface where the highs begin to sink: sideways for the corner, down for more damping.
    let (t, hz) = (4.0 / (SLICES - 1) as f32, shape.damp_hz);
    let v = level(hz, t);
    let p = view.at(x_of(hz), t, v);
    let shift = view.at(0.0, 0.0, 0.0).x - view.at(0.0, t, 0.0).x;
    let damping = |y: f32| {
        let rt = 60.0 * t * depth / (60.0 * (1.0 - y_v(p, v, y)) + eq(hz)).max(0.5);
        let ratio = 1.0 / (2.0 * shape.decay_s / rt - 1.0).max(1.0);
        ratio.ln() / 0.06f32.ln()
    };
    h.handle(p, 7.0, Some((DAMP_HZ, &|x| hz_far(x + shift))), Some((DAMP, &damping)));
}
