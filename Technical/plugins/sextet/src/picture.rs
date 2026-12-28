//! The operators as circles that feed each other downwards, and the wave that comes out.

use crate::fm::{Sound, portrait};
use crate::recipes::RECIPES;
use crate::{L1, sound};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

/// Row of each operator, 0 at the bottom, and its place from left to right in 0..=1.
fn places(recipe: usize) -> ([usize; 6], [f32; 6]) {
    let op = &RECIPES[recipe].op;
    let (mut row, mut x) = ([0usize; 6], [0.0f32; 6]);
    let heard: Vec<usize> = (0..6).filter(|&i| op[i].to == 0).collect();
    for (k, &i) in heard.iter().enumerate() {
        x[i] = (k as f32 + 0.5) / heard.len() as f32;
    }
    for i in 0..6 {
        if op[i].to == 0 {
            continue;
        }
        let fed: Vec<usize> = (0..i).filter(|t| op[i].to & (1 << t) != 0).collect();
        row[i] = 1 + fed.iter().map(|&t| row[t]).max().unwrap_or(0);
        // Brothers feeding the same operator share the room above it.
        let brothers: Vec<usize> = (0..6).filter(|&j| op[j].to == op[i].to).collect();
        let at = brothers.iter().position(|&j| j == i).unwrap_or(0) as f32 - (brothers.len() - 1) as f32 * 0.5;
        x[i] = fed.iter().map(|&t| x[t]).sum::<f32>() / fed.len() as f32 + at * 0.8 / heard.len() as f32 / brothers.len() as f32;
    }
    (row, x)
}

fn wave(h: &mut Hero, r: Rect, k: &Sound, vel: f32, scale: f32, width: f32, alpha: f32) {
    let w = portrait(k, vel, 2.0, 280);
    let pts = w.iter().enumerate().map(|(i, v)| pos2(r.left() + r.width() * i as f32 / 279.0, r.center().y - v * scale * r.height() * 0.5)).collect();
    h.line_a(pts, width, alpha);
}

pub fn hero(h: &mut Hero) {
    let k = sound(&|i| h.p(i));
    let r = h.rect;
    let op = &RECIPES[k.recipe].op;
    let (row, x) = places(k.recipe);
    let rows = row.iter().max().unwrap_or(&1) + 1;
    let field = Rect::from_min_max(r.min + vec2(0.0, 24.0), pos2(r.left() + 452.0, r.bottom() - 46.0));
    let gap = field.height() / (rows - 1).max(1) as f32;
    const PULL: f32 = 18.0;
    let home: [Pos2; 6] = std::array::from_fn(|i| pos2(field.left() + x[i] * field.width(), field.bottom() - row[i] as f32 * gap));
    let at: [Pos2; 6] = std::array::from_fn(|i| home[i] - vec2(0.0, (h.p(L1 + i) - 1.0) * PULL));
    let sounding = h.slot(6) > 0.0;

    let levels = k.levels(k.harmonics);
    // How strongly each operator feeds the next is the weight of the line between them.
    for i in 0..6 {
        if op[i].to == 0 {
            // Heard: down to the ground.
            let (foot, line) = (pos2(at[i].x, r.bottom() - 18.0), |v: f32| (1.0 + 26.0 * v).min(24.0));
            h.segment(at[i], foot, line(levels[i] * 0.6), 0.26);
            if sounding {
                h.segment(at[i], foot, line(h.slot(i)), 0.9);
            }
        }
        for t in (0..i).filter(|t| op[i].to & (1 << t) != 0) {
            let still = levels[i];
            let line = |v: f32| (1.0 + 6.0 * v).min(24.0);
            h.segment(at[i], at[t], line(still), 0.26);
            if sounding {
                h.segment(at[i], at[t], line(h.slot(i)), 0.9);
            }
        }
        let fb = k.feedback_of(i);
        if fb > 0.02 {
            h.ring(at[i] + vec2(-13.0, -13.0), 11.0, 1.0 + 2.5 * fb, 0.7);
        }
    }
    h.segment(pos2(field.left(), r.bottom() - 17.0), pos2(field.right(), r.bottom() - 17.0), 2.5, 1.0);
    h.note(pos2(field.left(), r.bottom() + 2.0), Align2::LEFT_BOTTOM, "Each circle bends the one below it. The bottom row is what you hear.");
    for i in 0..6 {
        let y0 = home[i].y;
        h.handle(at[i], 13.0, None, Some((L1 + i, &move |y| 1.0 + (y0 - y) / PULL)));
        let ratio = k.ratio_of(i, k.clang) / (1.0 + op[i].cents * k.width * 5.777e-4);
        let text = if (ratio - ratio.round()).abs() < 0.005 { format!("{ratio:.0}") } else { format!("{ratio:.2}") };
        h.title(at[i] + vec2(20.0, 1.0), Align2::LEFT_BOTTOM, format!("x {text}"));
        h.note(at[i] + vec2(20.0, 1.0), Align2::LEFT_TOP, format!("op {}", i + 1));
    }

    // Two periods: a soft touch thin, a hard one thick.
    let w = Rect::from_min_max(pos2(r.left() + 484.0, r.top() + 24.0), pos2(r.right(), r.bottom() - 26.0));
    h.segment(pos2(w.left(), w.center().y), pos2(w.right(), w.center().y), 1.0, 0.25);
    let top = portrait(&k, 1.0, 2.0, 280).iter().fold(0.05f32, |a, b| a.max(b.abs()));
    wave(h, w, &k, 0.35, 0.96 / top, 1.5, 0.6);
    wave(h, w, &k, 1.0, 0.96 / top, 3.0, 1.0);
    h.note(pos2(w.left(), r.top() - 2.0), Align2::LEFT_TOP, "Wave after the attack");
    let y = r.bottom() + 2.0;
    h.segment(pos2(w.left(), y - 7.0), pos2(w.left() + 22.0, y - 7.0), 1.5, 0.6);
    h.note(pos2(w.left() + 28.0, y), Align2::LEFT_BOTTOM, "soft");
    h.segment(pos2(w.left() + 70.0, y - 7.0), pos2(w.left() + 92.0, y - 7.0), 3.0, 1.0);
    h.note(pos2(w.left() + 98.0, y), Align2::LEFT_BOTTOM, "hard");
}
