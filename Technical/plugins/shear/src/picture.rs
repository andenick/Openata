//! Left: a close-up of the last clipped moment. Right: the transfer curve, with its corner to drag.

use crate::*;
use ct_ui::egui::{Mesh, Shape};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2};

/// Curve axis, in dB.
const LO: f32 = -30.0;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let (drive, ceiling, knee) = (h.p(DRIVE), h.p(CEILING), h.p(KNEE));
    let curve = Curve::new(knee);
    let clip = |x: f32| x + curve.f(x as f64) as f32;

    // ---- the wave ----
    let side = r.height() - 18.0;
    let wave = Rect::from_min_max(r.min, pos2(r.right() - side - 148.0, r.bottom()));
    let live = h.slot(4) >= 1.0;
    let n = POINTS;
    let (full, cut): (Vec<f32>, Vec<f32>) = if live {
        let get = |h: &Hero, c: usize| (0..n).map(|k| h.sh.viz.curve(c + k / 256, k % 256)).collect();
        (get(h, 0), get(h, 2))
    } else {
        // Two partials at the level Drive would lift a -1 dBFS peak to.
        let top = db_to_lin(drive - 1.0 - ceiling);
        (0..n)
            .map(|k| {
                let t = k as f32 / n as f32 * std::f32::consts::TAU;
                let x = top * (0.72 * (3.0 * t).sin() + 0.34 * (11.0 * t + 0.6).sin()) * (0.35 + 0.65 * (0.5 - 0.5 * t.cos()));
                (x, clip(x))
            })
            .unzip()
    };
    let most = full.iter().fold(1.2f32, |m, v| m.max(v.abs()));
    let y = |v: f32| wave.center().y - v / most * wave.height() * 0.5;
    let x = |k: usize| wave.left() + k as f32 / (n - 1) as f32 * wave.width();
    let mut m = Mesh::default();
    let (pale, solid) = (h.th.ink_a(0.16), h.th.ink_a(0.62));
    let mut strip = |a: &dyn Fn(usize) -> f32, b: &dyn Fn(usize) -> f32, c| {
        for k in 0..n {
            let v = m.vertices.len() as u32;
            m.colored_vertex(pos2(x(k), y(a(k))), c);
            m.colored_vertex(pos2(x(k), y(b(k))), c);
            if k > 0 {
                m.add_triangle(v - 2, v - 1, v);
                m.add_triangle(v - 1, v, v + 1);
            }
        }
    };
    strip(&|_| 0.0, &|k| cut[k], pale);
    strip(&|k| cut[k], &|k| if full[k].abs() > cut[k].abs() { full[k] } else { cut[k] }, solid);
    h.ui.painter().add(Shape::mesh(m));
    for s in [1.0, -1.0] {
        h.segment(pos2(wave.left(), y(s)), pos2(wave.right(), y(s)), 1.0, 0.45);
    }
    h.line(cut.iter().enumerate().map(|(k, v)| pos2(x(k), y(*v))).collect(), 2.0);

    if !live {
        h.note(pos2(wave.left(), wave.bottom() + 2.0), Align2::LEFT_BOTTOM, "Example, nothing clipped yet");
    }

    // ---- the curve ----
    let g = Rect::from_min_max(pos2(r.right() - side, r.top()), pos2(r.right(), r.bottom() - 18.0));
    let lo_fill = h.th.field_lo;
    h.block(g, 3.0, lo_fill);
    let gx = |db: f32| g.left() + (db - LO) / -LO * g.width();
    let gy = |db: f32| g.bottom() - (db - LO) / (3.0 - LO) * g.height();
    h.segment(pos2(gx(LO), gy(LO)), pos2(gx(0.0), gy(0.0)), 1.0, 0.35);
    let pts: Vec<Pos2> = (0..=120)
        .map(|k| {
            let i = LO * (1.0 - k as f32 / 120.0);
            let o = lin_to_db(clip(db_to_lin(i + drive - ceiling))) + ceiling;
            pos2(gx(i), gy(o).clamp(g.top(), g.bottom()))
        })
        .collect();
    h.line(pts, 3.0);
    h.note(pos2(g.center().x, r.bottom() + 2.0), Align2::CENTER_BOTTOM, "In, -30 to 0 dB");
    let corner = pos2(gx(ceiling - drive), gy(ceiling));
    h.handle(corner, 8.0, Some((DRIVE, &|px| ceiling - (LO + (px - g.left()) / g.width() * -LO))), Some((CEILING, &|py| LO + (g.bottom() - py) / g.height() * (3.0 - LO))));

    // ---- the numbers ----
    let left = g.left() - 130.0;
    // Of the close-up itself, so that number and picture agree.
    let peak_cut = lin_to_db(full.iter().fold(1e-3f32, |m, v| m.max(v.abs())) / cut.iter().fold(1e-3f32, |m, v| m.max(v.abs()))).max(0.0);
    let into = if live { h.slot(0) } else { drive };
    let rows = [
        ("Shaved", format!("{:.1} dB", peak_cut)),
        ("Louder by", format!("{:+.1} LU", h.slot(2))),
        ("False tones under", format!("{:.0} dB", alias_db(h.p(QUALITY) as usize, into))),
    ];
    for (k, (name, value)) in rows.into_iter().enumerate() {
        let y = r.top() + k as f32 * 68.0;
        h.title(pos2(left, y), Align2::LEFT_TOP, name);
        h.number(pos2(left, y + 18.0), Align2::LEFT_TOP, 22.0, value);
    }
}
