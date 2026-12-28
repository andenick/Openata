//! The air inside the tube. Every line is a slice of air; where they crowd, the pressure is high.

use crate::voice::SHOWN;
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

/// Half the width of the bore in points, `x` from 0 at the mouth to 1 at the bell.
fn bore(kind: usize, x: f32) -> f32 {
    match kind {
        0 => 25.0 + 26.0 * ((x - 0.82) / 0.18).max(0.0).powi(2),
        1 => 9.0 + 45.0 * x + 14.0 * ((x - 0.86) / 0.14).max(0.0).powi(2),
        2 => 24.0,
        _ => 11.0 + 0.9 * (4.35 * ((x - 0.35) / 0.65).max(0.0).powf(1.5)).exp(),
    }
}

/// Pressure at `x` when the mouth wave has turned by `t`. What travels out and what comes back
/// from the open end, upside down, are added.
fn pressure(kind: usize, x: f32, t: f32, wave: &dyn Fn(f32) -> f32) -> f32 {
    match kind {
        // Open at the bell only: a quarter of a wave.
        0 => wave(t + (1.0 - x) / 4.0) - wave(t - (1.0 - x) / 4.0),
        // Open at both ends: half a wave.
        2 => wave(t + x / 2.0) - wave(t - x / 2.0),
        // A cone: the same, but squeezed towards the tip.
        _ => (wave(t + (1.0 - x) / 2.0) - wave(t - (1.0 - x) / 2.0)) / (0.35 + x),
    }
}

pub fn hero(h: &mut Hero) {
    let live = h.slot(2) > 0.02;
    let kind = if live { h.slot(3) as usize } else { h.p(KIND) as usize }.min(3);
    let r = h.rect;
    let mid = r.center().y + 12.0;
    let (x0, x1) = (r.left() + 112.0, r.right() - 40.0);
    let at = |x: f32| x0 + x * (x1 - x0);

    // Shell.
    let n = 160;
    let edge = |s: f32| -> Vec<Pos2> { (0..=n).map(|k| k as f32 / n as f32).map(|x| pos2(at(x), mid + s * bore(kind, x))).collect() };
    let (up, down) = (edge(-1.0), edge(1.0));
    let (lo, hi) = (h.th.field_lo, h.th.field_hi);
    strip(h, &up, &down, hi);

    // One period of the real wave, or a plain sine while nobody plays.
    let mut shape = [0.0f32; SHOWN];
    for (i, s) in shape.iter_mut().enumerate() {
        *s = if live { h.sh.viz.curve(0, i) } else { 0.0 };
    }
    let mean = shape.iter().sum::<f32>() / SHOWN as f32;
    let top = shape.iter().fold(1e-3f32, |a, s| a.max((s - mean).abs()));
    let wave = |t: f32| {
        let p = t.rem_euclid(1.0) * SHOWN as f32;
        let i = p as usize % SHOWN;
        (shape[i] + (shape[(i + 1) % SHOWN] - shape[i]) * p.fract() - mean) / top
    };
    let loud = if live { 0.35 + 0.65 * h.slot(2).min(1.0) } else { 0.0 };
    // A few hundred times slower than the sound.
    let now = h.ui.input(|i| i.time) as f32 * 0.6;

    // Slices of air: each is moved by the sum of the pressure up to it.
    let steps = 480;
    let mut press = vec![0.0f32; steps + 1];
    let mut most = 1e-6f32;
    for (k, p) in press.iter_mut().enumerate() {
        *p = pressure(kind, k as f32 / steps as f32, now, &wave);
        most = most.max(p.abs());
    }
    // Density 1 is still air. Walk along and put a line whenever one slice has gone by.
    let slices = 92.0;
    let mut sum = 0.5;
    for (k, p) in press.iter().enumerate() {
        let was = sum;
        sum += (1.0 + 0.92 * loud * (p / most.max(0.8))) * slices / steps as f32;
        if sum.floor() > was.floor() {
            let x = (k as f32 - 1.0 + (sum.floor() - was) / (sum - was)) / steps as f32;
            let b = bore(kind, x.clamp(0.0, 1.0)) - 4.0;
            if x > 0.004 && x < 0.996 {
                h.segment(pos2(at(x), mid - b), pos2(at(x), mid + b), 2.0, 1.0);
            }
        }
    }
    h.line(up, 3.0);
    h.line(down, 3.0);
    if kind != 2 {
        // Closed at the mouth.
        let b = bore(kind, 0.0);
        h.segment(pos2(x0, mid - b), pos2(x0, mid + b), 3.0, 1.0);
    }
    mouth(h, kind, pos2(x0, mid), lo);

    h.number(pos2(r.left(), r.top()), Align2::LEFT_TOP, 34.0, NAMES[kind]);
    if live {
        h.note(pos2(r.right(), r.top() + 8.0), Align2::RIGHT_TOP, format!("{:.0} Hz", h.slot(0)));
    }

    // Lip at the mouth, bell at the bell.
    let track = Rect::from_min_max(pos2(r.left() + 12.0, mid - 52.0), pos2(r.left() + 58.0, mid + 52.0));
    let to_lip = |y: f32| (track.bottom() - y) / track.height();
    let to_breath = |x: f32| (x - track.left()) / track.width();
    let p = pos2(track.left() + h.p(BREATH) * track.width(), track.bottom() - h.p(LIP) * track.height());
    h.note(pos2(track.left() - 12.0, r.bottom()), Align2::LEFT_BOTTOM, "Lip, breath");
    h.note(pos2(r.right(), r.bottom()), Align2::RIGHT_BOTTOM, "Bell");
    h.handle(p, 9.0, Some((BREATH, &to_breath)), Some((LIP, &to_lip)));
    let (top, low) = (mid - 60.0, mid + 60.0);
    let to_bell = |y: f32| (low - y) / (low - top);
    h.handle(pos2(r.right() - 12.0, low - h.p(BELL) * (low - top)), 9.0, None, Some((BELL, &to_bell)));
}

/// What the player's mouth meets.
fn mouth(h: &mut Hero, kind: usize, p: Pos2, lo: ct_ui::Color32) {
    let ink = h.th.ink;
    let poly = |h: &mut Hero, pts: &[(f32, f32)], colour| {
        let pts = pts.iter().map(|(x, y)| p + vec2(*x, *y)).collect();
        h.ui.painter().add(ct_ui::egui::Shape::convex_polygon(pts, colour, ct_ui::egui::Stroke::NONE));
    };
    match kind {
        0 | 1 => {
            let b = bore(kind, 0.0);
            poly(h, &[(0.0, -b), (0.0, b), (-38.0, b - 1.0), (-38.0, b - 5.0)], lo);
            poly(h, &[(0.0, b), (0.0, b + 5.0), (-40.0, b + 2.0), (-40.0, b)], ink);
        }
        2 => poly(h, &[(26.0, -31.0), (52.0, -31.0), (47.0, -23.0), (31.0, -23.0)], ink),
        _ => {
            let cup = [(0.0, 12.0), (-9.0, 13.0), (-17.0, 19.0), (-24.0, 27.0), (-29.0, 27.0)];
            let side = |s: f32| cup.iter().map(|(x, y)| p + vec2(*x, s * y)).collect::<Vec<_>>();
            strip(h, &side(-1.0), &side(1.0), ink);
        }
    }
}

/// Fill between two lines with the same number of points.
fn strip(h: &mut Hero, a: &[Pos2], b: &[Pos2], colour: ct_ui::Color32) {
    let mut m = ct_ui::egui::Mesh::default();
    for (k, (p, q)) in a.iter().zip(b).enumerate() {
        m.colored_vertex(*p, colour);
        m.colored_vertex(*q, colour);
        if k > 0 {
            let i = 2 * k as u32;
            m.add_triangle(i - 2, i - 1, i);
            m.add_triangle(i - 1, i, i + 1);
        }
    }
    h.ui.painter().add(ct_ui::egui::Shape::mesh(m));
}
