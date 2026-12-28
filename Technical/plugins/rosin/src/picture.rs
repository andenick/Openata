//! The string under the bow. It looks like an arc to the eye; slowed down it is two straight lines
//! with one sharp corner running round and round, as Helmholtz found in 1863.

use crate::voice::{SHOWN, place};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

pub fn hero(h: &mut Hero) {
    let live = h.slot(2) > 0.01;
    let r = h.rect;
    let mid = r.center().y + 14.0;
    let (x0, x1) = (r.left() + 14.0, r.right() - 34.0);
    // The bridge is on the right, where the bow is.
    let at = |x: f32| x1 - x * (x1 - x0);
    let (spot, force) = if live { (h.slot(3).clamp(0.02, 0.5), h.slot(4)) } else { (place(h.p(POSITION)), h.p(FORCE)) };
    let speed = if live { h.slot(2).min(1.4) } else { 0.0 };
    let (lo, hi) = (h.th.field_lo, h.th.field_hi);

    // Fingerboard and bridge.
    h.block(Rect::from_min_max(pos2(r.left(), mid + 74.0), pos2(at(0.36), mid + 82.0)), 0.0, lo);
    let b = pos2(x1, mid);
    let foot = vec![b + vec2(-3.0, 0.0), b + vec2(3.0, 0.0), b + vec2(11.0, 82.0), b + vec2(-11.0, 82.0)];
    h.ui.painter().add(ct_ui::egui::Shape::convex_polygon(foot, h.th.ink, ct_ui::egui::Stroke::NONE));

    // Slope of the string: what goes left minus what comes back, summed along it.
    let mut wave = [0.0f32; SHOWN];
    let mut sum = [0.0f32; SHOWN + 1];
    for (i, w) in wave.iter_mut().enumerate() {
        let t = i as f32 / SHOWN as f32;
        *w = if live { h.sh.viz.curve(0, i) } else { 0.5 - t };
    }
    let mean = wave.iter().sum::<f32>() / SHOWN as f32;
    for i in 0..SHOWN {
        sum[i + 1] = sum[i] + wave[i] - mean;
    }
    let read = |t: f32| {
        let p = t.rem_euclid(1.0) * SHOWN as f32;
        let i = (p as usize).min(SHOWN - 1);
        sum[i] + (sum[i + 1] - sum[i]) * p.fract()
    };
    let shape = |x: f32, t: f32| read(t + x / 2.0) - read(t - x / 2.0);
    let n = 200;
    let mut reach = vec![0.0f32; n + 1];
    for (k, m) in reach.iter_mut().enumerate() {
        for j in 0..64 {
            *m = m.max(shape(k as f32 / n as f32, j as f32 / 64.0).abs());
        }
    }
    let most = reach.iter().fold(1e-6f32, |a, x| a.max(*x));
    let tall = if live { 14.0 + 50.0 * speed.min(1.0).sqrt() } else { 14.0 + 50.0 * h.p(SPEED) };
    let edge = |s: f32| -> Vec<Pos2> { reach.iter().enumerate().map(|(k, m)| pos2(at(k as f32 / n as f32), mid + s * tall * m / most)).collect() };
    let (up, down) = (edge(-1.0), edge(1.0));
    strip(h, &up, &down, hi);

    // A few hundred times slower than the sound.
    let now = h.ui.input(|i| i.time) as f32 * 0.45 + 0.13;
    // Where the string was a moment ago; at rest, where the bow would take it.
    for j in 1..=6 {
        let ghost = (0..=n).map(|k| k as f32 / n as f32).map(|x| pos2(at(x), mid + tall * shape(x, now - j as f32 / if live { 24.0 } else { 6.0 }) / most)).collect();
        h.line_a(ghost, 1.0, if live { 0.6 - 0.08 * j as f32 } else { 0.4 });
    }
    let line: Vec<Pos2> = (0..=n).map(|k| k as f32 / n as f32).map(|x| pos2(at(x), mid + if live { tall * shape(x, now) / most } else { 0.0 })).collect();
    h.line(line, 4.0);
    h.dot(pos2(x0, mid), 5.0, 1.0);

    // The bow crosses the string; its weight shows as width.
    let x = at(spot);
    let wide = 5.0 + 9.0 * force;
    let travel = if live { 10.0 * (h.ui.input(|i| i.time) as f32 * 1.3).sin() } else { 0.0 };
    let (top, low) = (r.top() + 14.0 + travel, r.bottom() - 14.0 + travel);
    h.block(Rect::from_min_max(pos2(x - wide / 2.0, top), pos2(x + wide / 2.0, low)), 0.0, h.th.ink);
    let track = (mid + 58.0, mid - 58.0);
    let to_force = |y: f32| (track.0 - y) / (track.0 - track.1);
    let to_place = |x: f32| (((x1 - x) / (x1 - x0)).max(0.045) / 0.045).ln() / 3.8f32.ln();
    let p = pos2(at(place(h.p(POSITION))), track.0 + (track.1 - track.0) * h.p(FORCE));
    h.ui.painter().circle_filled(p, 15.0, h.th.field);
    h.handle(p, 9.0, Some((POSITION, &to_place)), Some((FORCE, &to_force)));

    let name = match spot {
        s if s < 0.055 => "At the bridge",
        s if s < 0.074 => "Near the bridge",
        s if s < 0.13 => "Ordinary",
        _ => "Over the board",
    };
    h.number(pos2(r.left(), r.top()), Align2::LEFT_TOP, 34.0, name);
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
