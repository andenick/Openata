//! Left: the bowls from above, one per note, low ones large. The dark band is where each rim
//! swings right now, enlarged, from the modes that sound; the dot is the mallet. Right: how the
//! lowest tone will ring out after a stroke, with its beats.

use crate::rim::MODES;
use crate::{BEAT, FACTS, RING, SWING, VOICES};
use ct_ui::{Align2, Hero, Pos2, Rect, Vec2, egui, pos2, vec2};
use std::f32::consts::TAU;

const STEPS: usize = 120;
/// Seconds and dB across the graph.
const SPAN: f32 = 24.0;
const DEEP: f32 = 60.0;

fn radius(hz: f32) -> f32 {
    (74.0 * (130.0 / hz.max(20.0)).powf(0.45)).clamp(13.0, 82.0)
}

pub fn hero(h: &mut Hero) {
    let r = h.rect.shrink2(vec2(18.0, 10.0));
    let table = Rect::from_min_max(r.min, pos2(r.left() + r.width() * 0.68, r.bottom()));
    let last = h.slot(3) as usize;
    let mut any = false;
    for i in 0..VOICES {
        let fact = |k: usize| h.sh.viz.curve(1, i * FACTS + k);
        let (on, hz, angle, contact, rub) = (fact(0), fact(1), fact(2), fact(3), fact(4));
        if on <= 0.0 {
            continue;
        }
        any = true;
        let v: [f32; SWING] = std::array::from_fn(|k| h.sh.viz.curve(0, i * SWING + k));
        bowl(h, table, hz, Some(&v), i == last);
        if contact > 0.02 {
            let (c, size) = place(table, hz);
            let at = c + Vec2::angled(TAU * angle) * size;
            h.ui.painter().circle_filled(at, 3.5 + 5.0 * rub, h.th.ink);
        }
    }
    if !any {
        let hz = if h.slot(0) > 0.0 { h.slot(0) } else { 220.0 };
        bowl(h, table, hz, None, true);
    }

    let g = Rect::from_min_max(pos2(r.left() + r.width() * 0.73, r.top() + 14.0), pos2(r.right(), r.bottom() - 16.0));
    let x = |s: f32| g.left() + (s / SPAN).sqrt() * g.width();
    let y = |db: f32| (g.top() - db / DEEP * g.height()).min(g.bottom());
    let (ring, beat) = (h.p(RING), h.p(BEAT));
    let level = |s: f32| -DEEP * s / ring;
    h.line_a((0..=60).map(|k| k as f32 / 60.0 * SPAN).map(|s| pos2(x(s), y(level(s)))).collect(), 1.0, 0.55);
    // Two equal tones add up and cancel in turn. The dips are deeper than the picture.
    let steps = 700;
    let mut pts: Vec<Pos2> = Vec::with_capacity(steps + 3);
    for k in 0..=steps {
        let s = (k as f32 / steps as f32).powi(2) * SPAN;
        let dip = 20.0 * (0.5 * TAU * beat * s).cos().abs().max(0.02).log10();
        pts.push(pos2(x(s), y(level(s) + dip)));
    }
    let end = pts.iter().position(|p| p.y >= g.bottom() && p.x >= x(ring)).unwrap_or(pts.len() - 1);
    pts.truncate(end + 1);
    let wash = h.th.ink_a(0.28);
    h.fill(&pts, g.bottom(), wash);
    h.line(pts, 1.8);
    h.line_a(vec![g.left_bottom(), g.right_bottom()], 1.5, 1.0);
    for (s, name) in [(1.0, "1"), (5.0, "5"), (20.0, "20 s")] {
        h.note(pos2(x(s), r.bottom() + 5.0), Align2::CENTER_BOTTOM, name);
    }
    let to_ring = |px: f32| ((px - g.left()) / g.width()).max(0.0).powi(2) * SPAN;
    h.handle(pos2(x(ring.min(SPAN)), g.bottom()), 8.0, Some((RING, &to_ring)), None);
}

/// Low notes stand on the left.
fn place(table: Rect, hz: f32) -> (Pos2, f32) {
    let size = radius(hz);
    let t = ((hz / 100.0).max(1.0).log2() / 3.4).clamp(0.0, 1.0);
    let x = table.left() + size + 8.0 + (table.width() - 2.0 * size - 16.0) * t;
    (pos2(x, table.center().y), size)
}

fn bowl(h: &mut Hero, table: Rect, hz: f32, v: Option<&[f32; SWING]>, main: bool) {
    let (c, size) = place(table, hz);
    let ring = |f: &dyn Fn(f32) -> f32| -> Vec<Pos2> {
        (0..=STEPS).map(|k| k as f32 / STEPS as f32 * TAU).map(|a| c + Vec2::angled(a) * size * (1.0 + f(a))).collect()
    };
    let Some(v) = v else {
        h.line(ring(&|_| 0.0), 2.5);
        h.line_a(ring(&|_| -0.45), 1.0, 0.5);
        return;
    };
    // Largest distance from rest at each angle. The two halves of a pair need not swing together.
    let reach = |a: f32| {
        let mut sum = 0.0;
        for k in 0..MODES {
            let m = (k + 2) as f32;
            let (s, q) = (m * a).sin_cos();
            let (re, im) = (v[k] * q + v[k + MODES] * s, v[k + 2 * MODES] * q + v[k + 3 * MODES] * s);
            sum += (re * re + im * im).sqrt() / (1.0 + 0.6 * k as f32);
        }
        // Softened, so that a quiet ring still shows.
        0.30 * (1.6 * sum).tanh().sqrt()
    };
    let (outer, inner) = (ring(&|a| reach(a)), ring(&|a| -reach(a)));
    let ink = h.th.ink_a(if main { 0.75 } else { 0.4 });
    let mut m = egui::Mesh::default();
    for (o, i) in outer.iter().zip(&inner) {
        m.colored_vertex(*o, ink);
        m.colored_vertex(*i, ink);
    }
    for k in 0..STEPS as u32 {
        m.add_triangle(2 * k, 2 * k + 1, 2 * k + 2);
        m.add_triangle(2 * k + 1, 2 * k + 2, 2 * k + 3);
    }
    h.ui.painter().add(egui::Shape::mesh(m));
    let w = if main { 2.0 } else { 1.2 };
    h.line(outer, w);
    h.line(inner, w);
}
