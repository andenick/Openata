//! A barber's pole lying on its side. Along it runs frequency; the dark stripes are the notches,
//! drawn from the true response. The top edge is the left side and the bottom edge the right one,
//! so Spread is what twists the stripes.

use crate::*;
use ct_ui::egui::{Mesh, Shape};
use ct_ui::{Align2, Hero, Rect, pos2, vec2};

type C = (f32, f32);
fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn div(a: C, b: C) -> C {
    let n = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / n, (a.1 * b.0 - a.0 * b.1) / n)
}

/// The chain at one moment for one point between left and right.
struct Slice {
    corner: f32,
    notch: Vec<(f32, f32)>,
    k: f32,
}
impl Slice {
    fn new(m: &Motion, turn: f64) -> Self {
        Self { corner: m.swing(turn), notch: (0..if m.endless { m.notches() } else { 0 }).map(|k| m.climb(turn, k)).collect(), k: m.damping() }
    }
    /// What the chain does to `f`, before Mix. `top` is what holds the level against feedback.
    fn chain(&self, m: &Motion, f: f32, fb: f32, top: f32) -> C {
        let one = (1.0, 0.0);
        let loop_gain = if m.endless {
            self.notch.iter().fold(one, |p, (hz, fade)| {
                let w = f / hz;
                let (re, im) = (1.0 - w * w, self.k * w);
                // 1 - fade * k s / (s^2 + k s + 1)
                let band = div((0.0, im), (re, im));
                mul(p, (1.0 - fade * band.0, -fade * band.1))
            })
        } else {
            let (s, c) = (-2.0 * m.stages as f32 * (f / self.corner).atan()).sin_cos();
            (c, s)
        };
        let back = (1.0 - fb * loop_gain.0, -fb * loop_gain.1);
        let through = if m.endless { loop_gain } else { (0.5 * (1.0 + loop_gain.0), 0.5 * loop_gain.1) };
        div((through.0 * top, through.1 * top), back)
    }
}
/// How dark the picture gets for the chain `p` at `mix`: black at -15 dB.
fn depth(p: C, mix: f32) -> f32 {
    let (re, im) = (1.0 - mix + mix * (2.0 * p.0 - 1.0), mix * 2.0 * p.1);
    (-10.0 * (re * re + im * im).max(1e-6).log10() / 15.0).clamp(0.0, 1.0)
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let r = Rect::from_min_max(full.min + vec2(44.0, 8.0), full.max - vec2(8.0, 46.0));
    let (lo, hi) = (30.0f32, 18_000.0f32);
    let x_of = |f: f32| r.left() + (f / lo).log2() / (hi / lo).log2() * r.width();
    let f_of = |x: f32| lo * ((x - r.left()) / r.width() * (hi / lo).log2()).exp2();
    let sr = h.slot(3).max(44_100.0);
    let m = Motion::read(|i| h.p(i), STAGE_COUNT[(h.p(STAGES) as usize).min(8)], h.slot(1), sr);
    let place = h.slot(0) as f64 * WRAP;
    let (fb, mix) = (h.p(FEEDBACK), h.p(MIX));

    // The surface, row by row round the pole.
    const COLS: usize = 360;
    const ROWS: usize = 18;
    let mut mesh = Mesh::default();
    let (field, ink) = (h.th.field, h.th.ink);
    let cap = 16.0f32;
    let mut rim = vec![];
    let top = chain::hold(fb, if m.endless { chain::CLIMB_FLAT } else { chain::SWING_FLAT });
    let straight: Vec<f32> = (0..=COLS).map(|col| f_of(r.left() + col as f32 / COLS as f32 * r.width())).collect();
    for row in 0..=ROWS {
        let v = row as f32 / ROWS as f32 * 2.0 - 1.0;
        let round = v.asin() / std::f32::consts::PI;
        let slice = Slice::new(&m, m.turn(place, 0.5 + round));
        let y = r.center().y + v * r.height() / 2.0;
        // Rounded ends.
        let inset = cap * (1.0 - (1.0 - v.abs().powi(6)).max(0.0).sqrt());
        rim.push(pos2(r.left() + inset, y));
        for col in 0..=COLS {
            let x = r.left() + inset + col as f32 / COLS as f32 * (r.width() - 2.0 * inset);
            // Only the rows near the rim are shorter than the rest.
            let p = slice.chain(&m, if inset == 0.0 { straight[col] } else { f_of(x) }, fb, top);
            // Where Mix leaves no notches, a shadow still shows where they would be.
            let dark = if mix >= 0.5 { depth(p, mix) } else { depth(p, mix).max(0.2 * depth(p, 0.5)) };
            mesh.colored_vertex(pos2(x, y), field.lerp_to_gamma(ink, 0.05 + 0.92 * smooth(dark)));
            if row > 0 && col > 0 {
                let b = (row * (COLS + 1) + col) as u32;
                let a = b - (COLS + 1) as u32;
                mesh.add_triangle(a - 1, a, b);
                mesh.add_triangle(a - 1, b, b - 1);
            }
        }
    }
    h.ui.painter().add(Shape::mesh(mesh));
    for k in 1..rim.len() {
        let (a, b) = (rim[k - 1], rim[k]);
        h.segment(a, b, 1.5, 1.0);
        let turned = |p: ct_ui::Pos2| pos2(r.left() + r.right() - p.x, p.y);
        h.segment(turned(a), turned(b), 1.5, 1.0);
    }
    for y in [r.top(), r.bottom()] {
        h.segment(pos2(r.left() + cap, y), pos2(r.right() - cap, y), 1.5, 1.0);
    }
    h.title(pos2(full.left(), r.top() + 2.0), Align2::LEFT_TOP, "Left");
    h.title(pos2(full.left(), r.bottom() - 2.0), Align2::LEFT_BOTTOM, "Right");

    // The travelled range, which can be dragged.
    let reach = if m.endless { m.octaves() / 2.0 } else { 3.0 * m.depth };
    let y = r.bottom() + 17.0;
    let lift = m.lift.exp2();
    let (from, to) = (m.centre * (-reach).exp2(), m.centre * reach.exp2());
    let inside = |f: f32| x_of(f.clamp(lo, hi));
    for f in [50.0f32, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0] {
        h.segment(pos2(x_of(f), r.bottom() + 6.0), pos2(x_of(f), y + 6.0), 1.0, 0.3);
        let name = if f < 1000.0 { format!("{f:.0}") } else { format!("{:.0}k", f / 1000.0) };
        h.note(pos2(x_of(f), full.bottom() + 2.0), Align2::CENTER_BOTTOM, name);
    }
    h.segment(pos2(inside(from), y), pos2(inside(to), y), 3.0, 1.0);
    // Where the envelope follower has pushed the middle to.
    if m.lift.abs() > 0.02 {
        let (a, b) = (pos2(x_of(m.centre), y - 11.0), pos2(inside(m.centre * lift), y - 11.0));
        h.segment(a, b, 2.0, 1.0);
        h.dot(b, 4.0, 1.0);
    }
    let endless = m.endless;
    let centre = m.centre;
    let depth_at = move |x: f32| {
        let octaves = (f_of(x) / centre).log2();
        if endless { (2.0 * octaves - 2.0) / 8.0 } else { octaves / 3.0 }
    };
    h.handle(pos2(inside(to).max(x_of(centre) + 18.0), y), 7.0, Some((DEPTH, &depth_at)), None);
    h.handle(pos2(x_of(centre), y), 7.0, Some((CENTRE, &f_of)), None);
}
