//! Nine drawbars to pull, and the speaker seen from above.

use crate::wheels::{FEET, reach};
use crate::*;
use ct_ui::{Align2, Color32, Hero, Pos2, Rect, egui, pos2, vec2};
use std::f32::consts::TAU;

fn blob(h: &Hero, c: Pos2, colour: Color32, radius: impl Fn(f32) -> f32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(c, colour);
    let n = 96;
    for i in 0..=n {
        let a = i as f32 / n as f32 * TAU;
        m.colored_vertex(c + vec2(a.sin(), a.cos()) * radius(a), colour);
        if i > 0 {
            m.add_triangle(0, i, i + 1);
        }
    }
    h.ui.painter().add(m);
}

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let (ink, lo, hi) = (h.th.ink, h.th.field_lo, h.th.field_hi);
    let playing = h.slot(4) > 0.0;

    // Drawbars hang from the top edge; the further out, the louder.
    let bars = Rect::from_min_max(pos2(r.left() - 6.0, r.top() + 11.0), pos2(r.left() + 474.0, r.bottom() - 30.0));
    let w = bars.width() / 9.0;
    let step = bars.height() / 8.0;
    let tilt = h.p(BRILLIANCE);
    let open = if playing { h.slot(6) } else { 0.0 };
    for i in 0..9 {
        let x = bars.left() + (i as f32 + 0.5) * w;
        h.title(pos2(x, r.bottom() + 3.0), Align2::CENTER_BOTTOM, FEET[i]);
        let track = Rect::from_min_max(pos2(x - 15.0, bars.top()), pos2(x + 15.0, bars.top() + 8.0 * step));
        h.block(track, 3.0, lo);
        let pulled = h.p(BAR1 + i);
        let heard = reach(i, pulled, tilt + open);
        if heard > 0.02 {
            h.block(Rect::from_min_max(track.min, pos2(track.right(), bars.top() + heard * step)), 3.0, ink);
        }
        for k in 1..8 {
            let y = bars.top() + k as f32 * step;
            let c = if (k as f32) < heard { hi } else { h.th.ink_a(0.35) };
            h.ui.painter().line_segment([pos2(x - 5.0, y), pos2(x + 5.0, y)], egui::Stroke::new(1.0, c));
        }
        let top = bars.top();
        h.handle(pos2(x, top + pulled * step), 11.0, None, Some((BAR1 + i, &move |y| (y - top) / step)));
    }

    // The speaker from above. Down is towards the listener.
    let live = h.sh.viz.sample_rate.get() > 0.0 && (h.slot(2) != 0.0 || h.slot(3) != 0.0);
    let want = SPEEDS[(h.p(ROTOR) as usize).min(2)];
    let rpm = if live { [h.slot(0), h.slot(1)] } else { want };
    let turn = if live { [h.slot(2), h.slot(3)] } else { [0.6, 2.4] };
    let c = pos2(r.right() - 100.0, r.top() + 82.0);
    let to = |a: f32| vec2(a.sin(), a.cos());
    h.block(Rect::from_center_size(c, vec2(164.0, 164.0)), 8.0, lo);
    blob(h, c, hi, |a| 76.0 * rotor::horn_beam(a - turn[0], 1.0));
    let mouth = 0.55;
    let ring: Vec<Pos2> = (0..=64).map(|i| c + to(turn[1] + mouth + (TAU - 2.0 * mouth) * i as f32 / 64.0) * 64.0).collect();
    h.line(ring, 6.0);
    let d = to(turn[0]);
    let s = vec2(-d.y, d.x);
    let bell = |sign: f32| vec![c + s * 3.5, c + d * sign * 30.0 + s * 5.0, c + d * sign * 50.0 + s * 14.0, c + d * sign * 50.0 - s * 14.0, c + d * sign * 30.0 - s * 5.0, c - s * 3.5];
    h.line(bell(-1.0), 2.0);
    let mut horn = egui::Mesh::default();
    bell(1.0).into_iter().for_each(|p| horn.colored_vertex(p, ink));
    for (a, b, e) in [(0, 1, 4), (0, 4, 5), (1, 2, 3), (1, 3, 4)] {
        horn.add_triangle(a, b, e);
    }
    h.ui.painter().add(horn);
    h.dot(c, 7.0, 1.0);
    let y = r.bottom() + 2.0;
    let line = |k: usize| format!("{} {:.0} rpm", ["Horn", "Drum"][k], rpm[k]);
    let left = c.x - 82.0;
    h.note(pos2(left, y), Align2::LEFT_BOTTOM, line(0));
    h.note(pos2(c.x + 82.0, y), Align2::RIGHT_BOTTOM, line(1));

    // Percussion shows as a dot that shrinks while it rings, with its bar's length beside it.
    let amount = h.p(PERC);
    let x = bars.right() + 34.0;
    if amount > 0.01 {
        let level = if playing { h.slot(5) } else { 0.0 };
        let at = pos2(x, r.bottom() - 34.0);
        h.ring(at, 9.0 * amount.sqrt(), 1.5, 0.8);
        h.note(pos2(x, r.bottom() + 2.0), Align2::CENTER_BOTTOM, "Ping");
        if level > 0.01 {
            h.dot(at, 9.0 * level.min(1.0).sqrt(), 1.0);
        }
    }
}
