//! The strings, moving with the partials they really have, and how long those partials last.

use crate::dsp::{MOST, PARTIALS, decay_at, partial_decays};
use crate::*;
use ct_ui::egui::{Color32, Mesh, Shape};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, theme};
use std::f32::consts::{PI, TAU};

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let side = 204.0;
    harp(h, Rect::from_min_max(r.min, pos2(r.right() - side - 30.0, r.bottom())));
    decays(h, Rect::from_min_max(pos2(r.right() - side, r.top()), r.max));
}

fn name(note: i32) -> String {
    format!("{}{}", ROOTS[note.rem_euclid(12) as usize], note.div_euclid(12) - 1)
}

fn harp(h: &mut Hero, r: Rect) {
    let n = (h.slot(slot::COUNT) as usize).min(MOST);
    let root = h.p(ROOT) as i32;
    let ringing = h.slot(slot::RINGING);
    let loud = h.slot(slot::LOUDEST) as i32;
    if n == 0 {
        h.note(r.center(), Align2::CENTER_CENTER, "The strings appear when audio runs");
        return;
    }
    let (top, bottom) = (r.top() + 30.0, r.bottom() - 6.0);
    let gap = if n > 1 { (bottom - top) / (n - 1) as f32 } else { 0.0 };
    let reach = if n > 1 { gap.min(17.0) } else { 17.0 };
    let left = r.left() + 34.0;
    let notes: Vec<i32> = (0..n).map(|i| h.sh.viz.curve(1, i) as i32).collect();
    let (lowest, highest) = (notes[0], notes[n - 1].max(notes[0] + 1));
    h.title(pos2(r.left(), r.top() - 3.0), Align2::LEFT_TOP, format!("{n} strings"));
    let now = if loud > 0 { format!("{} ring, most of all {}", ringing as i32, name(loud)) } else { "Silent: play something".into() };
    h.note(pos2(r.right(), r.top() - 1.0), Align2::RIGHT_TOP, now);

    let ink = h.th.ink;
    let mut veil = Mesh::default();
    let mut lines = vec![];
    for i in 0..n {
        let y = bottom - i as f32 * gap;
        // High strings are shorter, as on a harp.
        let high = (notes[i] - lowest) as f32 / (highest - lowest) as f32;
        let right = r.right() - 8.0 - high * r.width() * 0.42;
        let a: [f32; PARTIALS] = std::array::from_fn(|k| h.sh.viz.curve(0, i * PARTIALS + k));
        let total = a.iter().sum::<f32>();
        // A tenth of full scale moves a string by its distance to the next.
        let size = if total > 1e-5 { (total * 10.0).powf(0.45).min(1.6) * reach / total } else { 0.0 };
        let live = ((20.0 * total.max(1e-6).log10() + 80.0) / 50.0).clamp(0.0, 1.0);
        // Slowed down as if by a strobe: higher partials move faster, as they do.
        let turn = (h.time as f32 * (4.0 + 0.37 * i as f32)) % TAU;
        let shape = |s: f32, still: bool| -> f32 {
            (0..PARTIALS)
                .map(|k| {
                    let v = a[k] * ((k + 1) as f32 * PI * s).sin();
                    if still { v.abs() } else { v * ((k + 1) as f32 * turn).cos() }
                })
                .sum::<f32>()
                * size
        };
        let points = 72;
        let wash = Color32::from_rgba_unmultiplied(ink.r(), ink.g(), ink.b(), (50.0 * live) as u8);
        let mut line: Vec<Pos2> = Vec::with_capacity(points + 1);
        for j in 0..=points {
            let s = j as f32 / points as f32;
            let x = left + s * (right - left);
            let e = shape(s, true);
            let v = veil.vertices.len() as u32;
            veil.colored_vertex(pos2(x, y - e), wash);
            veil.colored_vertex(pos2(x, y + e), wash);
            if j > 0 {
                veil.add_triangle(v - 2, v - 1, v);
                veil.add_triangle(v - 1, v, v + 1);
            }
            line.push(pos2(x, y - shape(s, false)));
        }
        lines.push((line, 2.6 - 1.4 * high, 0.35 + 0.65 * live));
        h.dot(pos2(left, y), 2.0, 0.9);
        h.dot(pos2(right, y), 2.0, 0.9);
        // Every root gets a name, and every string if there is room.
        if gap >= 13.0 || notes[i].rem_euclid(12) == root {
            let c = h.th.ink_a(if notes[i].rem_euclid(12) == root { 1.0 } else { 0.75 });
            h.ui.painter().text(pos2(left - 9.0, y), Align2::RIGHT_CENTER, name(notes[i]), theme::regular(11.0), c);
        }
    }
    h.ui.painter().add(Shape::mesh(veil));
    for (line, width, alpha) in lines {
        h.line_a(line, width, alpha);
    }
}

/// How long the first partials of the root string in the middle ring. The first one's end is Decay,
/// the last one's Brightness.
fn decays(h: &mut Hero, r: Rect) {
    const N: usize = 10;
    let hz = 440.0 * 2f32.powf((h.p(ROOT) + 60.0 - 69.0) / 12.0);
    let t = decay_at(hz, h.p(DECAY));
    let all: [f32; N] = partial_decays(hz, t, h.p(BRIGHTNESS), h.sr());
    h.title(pos2(r.left(), r.top() - 3.0), Align2::LEFT_TOP, format!("How long {} rings", name(60 + h.p(ROOT) as i32)));
    let plot = Rect::from_min_max(pos2(r.left(), r.top() + 30.0), pos2(r.right() - 8.0, r.bottom() - 40.0));
    let (lo, hi) = (0.02f32, 40.0f32);
    let x = |s: f32| plot.left() + ((s / lo).ln() / (hi / lo).ln()).clamp(0.0, 1.0) * plot.width();
    for (s, text) in [(0.1, "0.1"), (1.0, "1"), (10.0, "10 s")] {
        h.segment(pos2(x(s), plot.top() - 6.0), pos2(x(s), plot.bottom() + 6.0), 1.0, 0.25);
        let c = h.th.ink_a(0.85);
        h.ui.painter().text(pos2(x(s), plot.bottom() + 8.0), Align2::CENTER_TOP, text, theme::regular(11.0), c);
    }
    let step = plot.height() / (N - 1) as f32;
    for (k, s) in all.iter().enumerate() {
        let y = plot.bottom() - k as f32 * step;
        let bar = Rect::from_min_max(pos2(plot.left(), y - 3.0), pos2(x(*s).max(plot.left() + 2.0), y + 3.0));
        let c = h.th.ink_a(if k == 0 { 1.0 } else { 0.55 });
        h.block(bar, 1.0, c);
    }
    h.note(pos2(r.left(), r.bottom()), Align2::LEFT_BOTTOM, "overtones above, pitch below");
    let from_x = move |px: f32| lo * (hi / lo).powf((px - plot.left()) / plot.width());
    let ratio = t / h.p(DECAY);
    h.handle(pos2(x(t), plot.bottom()), 6.5, Some((DECAY, &|px| from_x(px) / ratio)), None);
    // Brightness that lets the top partial ring for as long as the pointer says.
    let sr = h.sr();
    let find = move |px: f32| {
        let want = from_x(px);
        let (mut a, mut b) = (0.0f32, 1.0f32);
        for _ in 0..14 {
            let m = 0.5 * (a + b);
            let end: [f32; N] = partial_decays(hz, t, m, sr);
            if end[N - 1] < want { a = m } else { b = m }
        }
        0.5 * (a + b)
    };
    h.handle(pos2(x(all[N - 1]), plot.top()), 6.5, Some((BRIGHTNESS, &find)), None);
}
