//! The reach of the hand from left to right, and the pitch it gives from bottom to top. Without Snap
//! that is a ramp; with it, stairs whose treads are the notes of the scale.

use crate::scale::Scale;
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

fn name(note: f32) -> String {
    let near = (note + 1e-3).round() as i32;
    let cents = ((note - near as f32) * 100.0).round() as i32;
    let sign = if cents == 0 { String::new() } else { format!(" {cents:+}") };
    format!("{}{}{}", ROOTS[near.rem_euclid(12) as usize], near.div_euclid(12) - 1, sign)
}

pub fn hero(h: &mut Hero) {
    let live = h.slot(0) > 0.0;
    let full = h.rect;
    let r = Rect::from_min_max(full.min + vec2(44.0, 8.0), full.max - vec2(8.0, 10.0));
    let scale = Scale::new(h.p(ROOT) as usize, h.p(SCALE) as usize);
    let (snap, span) = (h.p(SNAP), 12.0 * h.p(SPAN));
    let (raw, pitch, key) = (h.slot(2), h.slot(3), h.slot(6));
    // The window follows a key outside the hand's reach by whole octaves.
    let mut lo = h.p(LOW);
    if live && key >= 0.0 {
        while key < lo {
            lo -= 12.0;
        }
        while key > lo + span {
            lo += 12.0;
        }
    }
    let x = |note: f32| r.left() + (note - lo) / span * r.width();
    let y = |note: f32| r.bottom() - (note - lo) / span * r.height();

    // Notes of the scale. Names only where there is room for them.
    let first = scale.below(lo - 0.01) + 1;
    let steps = scale.steps.len() as i32;
    let notes: Vec<(f32, bool)> = (first..).map(|k| (scale.pitch(k), k.rem_euclid(steps) == 0)).take_while(|n| n.0 <= lo + span + 0.01).collect();
    let mut taken: Vec<f32> = vec![];
    for roots in [true, false] {
        for (note, root) in notes.iter().filter(|n| n.1 == roots) {
            let at = y(*note);
            h.segment(pos2(r.left(), at), pos2(r.right(), at), 1.0, if *root { 0.55 } else { 0.22 });
            if taken.iter().all(|t| (t - at).abs() > 12.5) {
                h.note(pos2(full.left(), at), Align2::LEFT_CENTER, name(*note));
                taken.push(at);
            }
        }
    }

    // Ramp or stairs, as solid ground.
    let own = (live && key >= 0.0).then_some(key);
    let n = 520;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let p = lo + span * i as f32 / n as f32;
            let s = scale.snap(p, snap, own, None);
            pos2(x(p), y(s.clamp(lo, lo + span)))
        })
        .collect();
    let shade = h.th.field_lo;
    h.fill(&pts, r.bottom(), shade);
    h.line(pts, 4.0);

    // Other parts, then the one that is played. Loud is big.
    let size = 7.0 + 15.0 * h.slot(1).min(1.2);
    if live {
        let at = pos2(x(raw.clamp(lo, lo + span)), y(pitch.clamp(lo, lo + span)));
        for i in 4..6 {
            let p = h.slot(i);
            if p >= 0.0 && p >= lo && p <= lo + span {
                let q = pos2(at.x, y(p));
                h.segment(at, q, 2.0, 0.8);
                h.dot(q, size * 0.6, 1.0);
            }
        }
        h.dot(at, size, 1.0);
    }
    let to_hand = |v: f32| (v - r.left()) / r.width();
    let rest = scale.snap(h.p(LOW) + span * h.p(HAND), snap, None, None);
    // The hand rests on the stairs of its own reach.
    let q = pos2(r.left() + h.p(HAND) * r.width(), r.bottom() - (rest - h.p(LOW)) / span * r.height());
    if !(live && key < 0.0) {
        h.ui.painter().circle_filled(q, 13.0, h.th.field);
    }
    h.handle(q, 9.0, Some((HAND, &to_hand)), None);

    // The ground below the stairs is always free here.
    let shown = if live { h.slot(7) } else { rest + h.p(TUNE) };
    h.number(pos2(r.right() - 12.0, r.bottom() - 6.0), Align2::RIGHT_BOTTOM, 34.0, name(shown));
}
