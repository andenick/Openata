//! The network as it is. Each figure is one cycle of an oscillator drawn round a circle: a pure
//! sine gives a plain egg, and the more it is bent the more it buckles. Lines show who bends whom,
//! as thick as the push that arrives. The band round them all is the feedback loop.

use crate::net::{NODES, wire};
use crate::{CROSS, FEEDBACK, POINTS, PUBLISHED, SHAPE, VOICES, WIRING};
use ct_ui::{Align2, Color32, Hero, Pos2, Rect, egui, pos2, vec2};
use std::f32::consts::TAU;

fn note_name(hz: f32) -> String {
    let m = 69.0 + 12.0 * (hz.max(1.0) / 440.0).log2();
    let k = m.round() as i32;
    let names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", names[k.rem_euclid(12) as usize], k.div_euclid(12) - 2)
}

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let n = (h.p(VOICES) as usize).clamp(1, NODES);
    let c = r.center();
    let (rx, ry) = (r.width() * 0.40, r.height() * 0.35);
    let place = |i: usize| {
        let a = TAU * i as f32 / n as f32;
        if n == 1 { c } else { c + vec2(-a.cos() * rx, -a.sin() * ry) }
    };
    let playing = h.slot(1) > 1e-3;
    // The loop: a ring of dots at rest, a band as thick as the sound inside it when it runs.
    let (feedback, inside) = (h.p(FEEDBACK), h.slot(0).min(1.0));
    let outline: Vec<Pos2> = (0..=120)
        .map(|k| {
            // Starts in a flat part, where the two ends meet without a corner.
            let a = TAU * (k as f32 / 120.0 + 0.25);
            // A rounded box: between an ellipse and the edge of the field.
            let q = |v: f32| v.signum() * v.abs().powf(0.45);
            c + vec2(q(a.cos()) * (r.width() * 0.5 - 8.0), q(a.sin()) * (r.height() * 0.5 - 7.0))
        })
        .collect();
    if feedback > 0.005 {
        h.line_a(outline, 1.0 + 11.0 * inside.sqrt(), 0.28);
    }
    // Who bends whom.
    let wiring = h.p(WIRING) as usize;
    let level = |h: &Hero, i: usize| if playing { h.slot(PUBLISHED + 3 * i) } else { 0.7 };
    let bent = |h: &Hero, i: usize| if playing { h.slot(PUBLISHED + 3 * i + 2) } else { h.p(CROSS).powf(1.2) };
    for to in 0..n {
        for from in 0..n {
            let w = wire(wiring, n, from, to);
            let flow = w * bent(h, to) * level(h, from).min(1.0);
            if w == 0.0 {
                continue;
            }
            let (a, b) = (place(from), place(to));
            // Curved to its own side, so that both directions of a pair can be told apart.
            let d = b - a;
            let m = a + d * 0.5 + vec2(-d.y, d.x) * 0.16;
            let pts: Vec<Pos2> = (0..=20)
                .map(|k| {
                    let t = k as f32 / 20.0;
                    let (p, q) = (a + (m - a) * t, m + (b - m) * t);
                    p + (q - p) * t
                })
                .collect();
            h.line_a(pts, 1.0 + 26.0 * flow, 0.42);
        }
    }
    for i in 0..n {
        let at = place(i);
        let size = 22.0 + 11.0 * level(h, i).min(1.0).sqrt();
        let shape = 0.28 * h.p(SHAPE);
        let depth = 0.55 * bent(h, i);
        let pts: Vec<Pos2> = (0..POINTS)
            .map(|k| {
                let t = k as f32 / POINTS as f32;
                let y = if playing {
                    // A bent wave need not end where it began. The last points lead back.
                    let back = ((k as f32 - 33.0) / 7.0).max(0.0);
                    h.sh.viz.curve(0, i * POINTS + k) * (1.0 - back) + h.sh.viz.curve(0, i * POINTS) * back
                } else {
                    // At rest: the same formula, with a neighbour in step.
                    let p = t + depth * (TAU * t).sin();
                    (TAU * (p + shape * (2.0 * TAU * p).sin())).sin()
                };
                at + egui::Vec2::angled(TAU * t) * size * (0.82 + 0.34 * y)
            })
            .collect();
        blob(h, &pts, at);
        let middle = pts.iter().fold(vec2(0.0, 0.0), |s, p| s + p.to_vec2()) / POINTS as f32;
        let hz = if playing { h.slot(PUBLISHED + 3 * i + 1) } else { 0.0 };
        if hz > 0.0 {
            let field = h.th.field;
            h.ui.painter().text(middle.to_pos2(), Align2::CENTER_CENTER, note_name(hz), egui::FontId::new(12.0, egui::FontFamily::Proportional), field);
        }
    }
    if n == 1 {
        return;
    }
    // The two knobs that matter most, as a pad in the middle.
    let pad = Rect::from_center_size(c, vec2(150.0, 64.0));
    h.line_a(vec![pad.left_bottom(), pad.right_bottom()], 1.0, 0.6);
    h.line_a(vec![pad.left_bottom(), pad.left_top()], 1.0, 0.6);
    h.note(pad.right_bottom() - vec2(0.0, 2.0), Align2::RIGHT_BOTTOM, "Cross");
    h.note(pad.left_top() + vec2(5.0, -4.0), Align2::LEFT_TOP, "Feedback");
    let to_cross = |px: f32| (px - pad.left()) / pad.width();
    let to_feedback = |py: f32| (pad.bottom() - py) / pad.height();
    let at = pos2(pad.left() + h.p(CROSS) * pad.width(), pad.bottom() - feedback * pad.height());
    h.handle(at, 8.0, Some((CROSS, &to_cross)), Some((FEEDBACK, &to_feedback)));
}

/// A closed figure around `c`. Drawn as a fan, because it need not be convex.
fn blob(h: &mut Hero, pts: &[Pos2], c: Pos2) {
    let ink: Color32 = h.th.ink;
    let mut m = egui::Mesh::default();
    m.colored_vertex(c, ink);
    for p in pts {
        m.colored_vertex(*p, ink);
    }
    for k in 0..pts.len() as u32 {
        m.add_triangle(0, k + 1, (k + 1) % pts.len() as u32 + 1);
    }
    h.ui.painter().add(egui::Shape::mesh(m));
    // The edge again as a line, which is smoothed where a mesh is not.
    let mut edge = pts.to_vec();
    edge.push(pts[0]);
    edge.push(pts[1]);
    h.line(edge, 1.5);
}
