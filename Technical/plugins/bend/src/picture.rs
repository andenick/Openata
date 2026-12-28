//! How each line reads its sine, and the wave that comes out.

use crate::line::{self, TOP, read, wave};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

fn ear(d: f32) -> f32 {
    let d = d.clamp(0.0, 1.0);
    (d * (2.0 - d)).min(0.985)
}
/// Where the first bend of a shape sits, 0..=1 of the cycle, and the distortion that puts it there.
fn knee(s: usize, d: f32) -> f32 {
    match s {
        0 | 3 | 1 => 0.5 * (1.0 - d),
        2 => 1.0 - d,
        4 => 1.0 - 0.5 * d,
        // Halfway up the first tooth, clear of the title.
        _ => 0.5 / (1.0 + d * TOP),
    }
}
fn unknee(s: usize, x: f32) -> f32 {
    let d = match s {
        0 | 3 | 1 => 1.0 - 2.0 * x,
        2 => 1.0 - x,
        4 => 2.0 - 2.0 * x,
        _ => (0.5 / x.max(0.02) - 1.0) / TOP,
    };
    // Undo the curve of the knob.
    1.0 - (1.0 - d.clamp(0.0, 1.0)).sqrt()
}

/// One line's reading curve. `d` settles, `peak` is the start of the note.
fn curve(h: &mut Hero, r: Rect, s: usize, d: f32, width: f32, alpha: f32) {
    let at = |p: f32, f: f32| pos2(r.left() + p * r.width(), r.bottom() - f * r.height());
    let (mut run, mut turn): (Vec<Pos2>, f32) = (vec![], 0.0);
    let n = 400;
    for i in 0..=n {
        let p = i as f32 / n as f32;
        let f = read(s, p, d);
        if f > turn + 1.0 {
            // A comb starts over at the top of the square.
            run.push(at(p, 1.0));
            h.line_a(std::mem::take(&mut run), width, alpha);
            turn += 1.0;
            run.push(at(p, 0.0));
        }
        run.push(at(p, f - turn));
    }
    h.line_a(run, width, alpha);
}

pub fn hero(h: &mut Hero) {
    let k = sound(&|i| h.p(i), 0.0);
    let r = h.rect;
    let live = h.slot(0) > 0.0;
    let rest = [ear(k.dist), ear(k.dist + k.offset)];
    let start = [ear(k.dist + k.sweep), ear(k.dist + k.sweep + k.offset)];
    let now = if live { [h.slot(1), h.slot(2)] } else { start };

    let side = r.height() - 46.0;
    let y0 = r.top() + 24.0;
    let mut knob = None;
    for (i, name) in ["A", "B"].into_iter().enumerate() {
        let q = Rect::from_min_size(pos2(r.left() + i as f32 * (side + 34.0), y0), vec2(side, side));
        let lo = h.th.field_lo;
        h.block(q, 3.0, lo);
        // A plain sine reads straight through.
        h.segment(q.left_bottom(), q.right_top(), 1.0, 0.5);
        // Teeth stand close together, so they are drawn finer.
        let comb = k.shape[i] >= 5;
        curve(h, q, k.shape[i], rest[i], if comb { 1.0 } else { 1.5 }, if comb { 0.45 } else { 0.6 });
        curve(h, q, k.shape[i], now[i], if comb { 2.0 } else { 3.0 }, 1.0);
        h.title(pos2(q.left(), r.top() - 2.0), Align2::LEFT_TOP, format!("{name}  {}", NAMES[k.shape[i]]));
        if i == 0 {
            knob = Some(q);
        }
    }
    h.note(pos2(r.left(), r.bottom() + 2.0), Align2::LEFT_BOTTOM, "How each line reads its sine: straight is pure, bent is bright");

    if let Some(q) = knob {
        let s = k.shape[0];
        let x = knee(s, rest[0]);
        let c = pos2(q.left() + x * q.width(), q.bottom() - read(s, x, rest[0]).min(1.0) * q.height());
        h.handle(c, 7.0, Some((DIST, &move |px| unknee(s, ((px - q.left()) / q.width()).clamp(0.0, 1.0)))), None);
    }

    // Two cycles of both lines together.
    let w = Rect::from_min_max(pos2(r.left() + 2.0 * side + 70.0, y0), pos2(r.right(), y0 + side));
    h.title(pos2(w.left(), r.top() - 2.0), Align2::LEFT_TOP, "What comes out");
    h.segment(pos2(w.left(), w.center().y), pos2(w.right(), w.center().y), 1.0, 0.25);
    let res = if live { h.slot(3) } else { k.res };
    let mix = |d: [f32; 2], res: f32| -> Vec<f32> {
        let m = line::mix(k.shape, d, [res; 2], k.blend, k.ring);
        let v: Vec<[f32; 2]> = (0..=560)
            .map(|i| {
                let p = i as f32 / 280.0;
                let b = p * 2f32.powf(k.interval / 12.0);
                // Starting at a quarter shows the wave the way the note begins: from zero.
                [wave(k.shape[0], (p + 0.25).fract(), d[0], res) - m.mean[0], wave(k.shape[1], (b + 0.25).fract(), d[1], res) - m.mean[1]]
            })
            .collect();
        let still = v.iter().map(|v| v[0] * v[1]).sum::<f32>() / v.len() as f32;
        v.iter().map(|v| v[0] * m.gain[0] + v[1] * m.gain[1] + (v[0] * v[1] - still) * m.ring).collect()
    };
    let (thin, thick) = (mix(rest, k.res), mix(now, res));
    let top = thin.iter().chain(&thick).fold(0.3f32, |a, b| a.max(b.abs()));
    for (v, width, alpha) in [(thin, 1.5, 0.6), (thick, 3.0, 1.0)] {
        let pts = v.iter().enumerate().map(|(i, v)| pos2(w.left() + w.width() * i as f32 / 560.0, w.center().y - v / top * 0.48 * w.height())).collect();
        h.line_a(pts, width, alpha);
    }
    let y = r.bottom() + 2.0;
    let x = w.left() + 18.0;
    h.segment(pos2(x, y - 7.0), pos2(x + 22.0, y - 7.0), 3.0, 1.0);
    let word = h.note(pos2(x + 28.0, y), Align2::LEFT_BOTTOM, if live { "newest note, now" } else { "as the note starts" });
    h.segment(pos2(word.right() + 18.0, y - 7.0), pos2(word.right() + 40.0, y - 7.0), 1.5, 0.6);
    h.note(pos2(word.right() + 46.0, y), Align2::LEFT_BOTTOM, "where it settles");
}
