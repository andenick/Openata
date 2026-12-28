//! Above: the last hit, input as a pale shape and output as a dark line. Below: the gain that makes
//! the difference, with handles.

use crate::*;
use ct_ui::egui::{Mesh, Shape};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2};

const LO: f32 = -24.0;
const HI: f32 = 19.0;
const RANGE: f32 = 18.0;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let right = r.right() - 62.0;
    let top = Rect::from_min_max(r.min, pos2(right, r.top() + 112.0));
    let lane = Rect::from_min_max(pos2(r.left(), top.bottom() + 12.0), pos2(right, r.bottom() - 26.0));
    let x = |ms: f32| r.left() + (ms / SPAN_MS).clamp(0.0, 1.0).sqrt() * (right - r.left());
    let ms_at = |px: f32| ((px - r.left()) / (right - r.left())).clamp(0.0, 1.0).powi(2) * SPAN_MS;
    let y = |db: f32| top.bottom() - ((db - LO) / (HI - LO)).clamp(0.0, 1.0) * top.height();
    let (attack, sustain, length) = (h.p(ATTACK), h.p(SUSTAIN), h.p(LENGTH));
    let (tail, thresh) = (h.p(TAIL), h.p(THRESH));
    let n = 256;
    // Drawn with the real detector, which takes a while, so it is kept until a knob moves.
    let key = [attack, sustain, length, tail, thresh];
    let keep = &mut h.mem.store;
    if keep[..5] != key {
        keep[..5].copy_from_slice(&key);
        // How far Sustain gets by the end of the picture, so that its handle sits on the line.
        keep[5] = model(0.0, 10.0, length, tail, thresh, 2)[1][2].max(1.0) / 10.0;
        for (to, m) in keep[6..].chunks_exact_mut(3).zip(model(attack, sustain, length, tail, thresh, n)) {
            to.copy_from_slice(&m);
        }
    }
    let reach = keep[5];
    let model: Vec<[f32; 3]> = keep[6..].as_chunks().0[..n].to_vec();

    // The last hit, or the drawn example while nothing has played.
    let live = h.slot(3) >= 1.0;
    let raw = |h: &Hero, c: usize| -> Vec<f32> { (0..n).map(|k| h.sh.viz.curve(c, k)).collect() };
    let (a, b): (Vec<f32>, Vec<f32>) = if live {
        let (a, b) = (raw(h, 0), raw(h, 1));
        let top = a.iter().fold(1e-5f32, |m, v| m.max(*v));
        (a.iter().map(|v| lin_to_db(v / top)).collect(), b.iter().map(|v| lin_to_db(v / top)).collect())
    } else {
        model.iter().map(|m| (m[0], m[1])).unzip()
    };
    let col = |k: usize| r.left() + k as f32 / (n - 1) as f32 * (right - r.left());
    let pts = |v: &[f32]| -> Vec<Pos2> { v.iter().enumerate().map(|(k, d)| pos2(col(k), y(*d))).collect() };
    let pale = h.th.ink_a(0.2);
    h.fill(&pts(&a), top.bottom(), pale);
    // What was added, in solid ink; what was taken away stays pale above the line.
    let (pa, pb) = (pts(&a), pts(&b));
    let mut m = Mesh::default();
    let dark = h.th.ink_a(0.6);
    for (k, (p, q)) in pa.iter().zip(&pb).enumerate() {
        m.colored_vertex(pos2(p.x, q.y.min(p.y)), dark);
        m.colored_vertex(*p, dark);
        if k > 0 {
            let v = 2 * k as u32;
            m.add_triangle(v - 2, v - 1, v);
            m.add_triangle(v - 1, v, v + 1);
        }
    }
    h.ui.painter().add(Shape::mesh(m));
    h.line(pb, 2.5);
    let now = h.slot(4);
    if live && now < SPAN_MS {
        h.segment(pos2(x(now), top.top()), pos2(x(now), top.bottom()), 1.0, 0.5);
    }
    let peak = |v: &[f32]| v.iter().fold(-90.0f32, |m, d| m.max(*d));
    let change = peak(&b) - peak(&a);
    h.number(pos2(r.right(), r.top()), Align2::RIGHT_TOP, 30.0, format!("{:+.1} dB", if change.abs() < 0.05 { 0.0 } else { change }));
    h.note(pos2(r.right(), r.top() + 36.0), Align2::RIGHT_TOP, if live { "peak of the last hit, out against in" } else { "peak of an example hit, out against in" });

    // Gain against time.
    let gy = |db: f32| lane.center().y - db / RANGE * lane.height() * 0.5;
    let at_gy = |py: f32| (lane.center().y - py) / (lane.height() * 0.5) * RANGE;
    h.segment(pos2(r.left(), gy(0.0)), pos2(right, gy(0.0)), 1.0, 0.35);
    let pts: Vec<Pos2> = model.iter().enumerate().map(|(k, m)| pos2(col(k), gy(m[2]))).collect();
    let tint = h.th.ink_a(0.14);
    h.fill(&pts, gy(0.0), tint);
    h.line(pts, 3.0);
    for (db, t) in [(RANGE, "+18 dB"), (0.0, "Gain"), (-RANGE, "-18 dB")] {
        h.note(pos2(r.right(), gy(db)), Align2::RIGHT_CENTER, t);
    }
    for ms in [5.0, 20.0, 50.0, 100.0, 200.0, 300.0] {
        h.segment(pos2(x(ms), r.bottom() - 18.0), pos2(x(ms), r.bottom() - 14.0), 1.0, 0.6);
        h.note(pos2(x(ms), r.bottom() + 2.0), Align2::CENTER_BOTTOM, format!("{ms}"));
    }
    h.note(pos2(r.left(), r.bottom() + 2.0), Align2::LEFT_BOTTOM, "ms");
    let at = |ms: f32| model[((ms / SPAN_MS).sqrt() * (n - 1) as f32) as usize][2];
    // Names go on the empty side of the zero line.
    let side = |v: f32| if v >= 0.0 { (gy(0.0) + 4.0, Align2::LEFT_TOP) } else { (gy(0.0) - 4.0, Align2::LEFT_BOTTOM) };
    let (ty, anchor) = side(attack);
    h.note(pos2(r.left(), ty), anchor, "Attack");
    let (ty, anchor) = side(at(SPAN_MS));
    h.note(pos2(right - 68.0, ty), anchor, "Sustain");
    h.handle(pos2(right - 8.0, gy(at(SPAN_MS))), 8.0, None, Some((SUSTAIN, &|p| at_gy(p) / reach)));
    h.handle(pos2(x(length), gy(at(length))), 6.0, Some((LENGTH, &ms_at)), None);
    h.handle(pos2(r.left() + 8.0, gy(attack)), 8.0, None, Some((ATTACK, &at_gy)));
}
