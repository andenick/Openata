//! Left: how wide the sound is at each pitch, mirrored around the centre line, bass to treble. The
//! height is tied to what mono loses there. Right: the losses as numbers.

use crate::*;
use ct_ui::egui::{Shape, Stroke};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2};

const FROM: f32 = 30.0;
const TO: f32 = 18_000.0;

/// Height 0..1 for a loss in dB: 0 is mono, half is 3 dB, 1 is nothing left.
fn height(loss: f32) -> f32 {
    let ratio = 10f32.powf(loss / 10.0) - 1.0;
    ratio.max(0.0).sqrt().atan() / std::f32::consts::FRAC_PI_2
}
/// Gain the knobs give the sides at `hz`, from the same filters as the sound.
fn gain(hz: f32, x: [f32; 2], g: [f32; 3]) -> f32 {
    let mul = |a: [f32; 2], b: [f32; 2]| [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
    let low = |w: f32| [1.0 / (1.0 + w * w), -w / (1.0 + w * w)];
    let cube = |a: [f32; 2]| mul(a, mul(a, a));
    let p = low(hz / (x[0] / INSET));
    let (hp, lp) = (cube([1.0 - p[0], -p[1]]), cube(low(hz / (x[1] * INSET))));
    let part = |k: usize| g[1] * if k == 0 { 1.0 } else { 0.0 } + (g[0] - g[1]) * (if k == 0 { 1.0 } else { 0.0 } - hp[k]) + (g[2] - g[1]) * (if k == 0 { 1.0 } else { 0.0 } - lp[k]);
    part(0).hypot(part(1))
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let live = h.slot(9) >= 1.0;
    let (width, x) = (h.p(WIDTH), [h.p(LOW_X), h.p(HIGH_X)]);
    let part = [h.p(LOW), h.p(MID), h.p(HIGH)];
    let view = Rect::from_min_max(pos2(full.left(), full.top() + 20.0), pos2(full.right() - 196.0, full.bottom() - 18.0));
    let span = (TO / FROM).ln();
    let px = |hz: f32| view.left() + (hz / FROM).ln() / span * view.width();
    let to_hz = |p: f32| FROM * ((p - view.left()) / view.width() * span).exp();
    let (mid, half) = (view.center().y, view.height() / 2.0);

    // Smooth outline through the analysis bands. An example until something has played.
    let shape = |h: &Hero, curve: usize| -> Vec<f32> {
        let at: Vec<f32> = (0..BANDS)
            .map(|k| {
                if live {
                    return height(h.sh.viz.curve(curve, k));
                }
                let hz = FIRST_HZ * 2f32.powf(k as f32 * STEP_OCT);
                let was = 0.08 + 0.4 * k as f32 / (BANDS - 1) as f32;
                let now = (was * std::f32::consts::FRAC_PI_2).tan() * gain(hz, x, part.map(|p| p * width));
                if curve == 0 { was } else { now.atan() / std::f32::consts::FRAC_PI_2 }
            })
            .collect();
        (0..=160)
            .map(|i| {
                let hz = to_hz(view.left() + i as f32 / 160.0 * view.width());
                let t = ((hz / FIRST_HZ).log2() / STEP_OCT).clamp(0.0, (BANDS - 1) as f32);
                let (k, f) = (t as usize, t.fract());
                let f = f * f * (3.0 - 2.0 * f);
                at[k] * (1.0 - f) + at[(k + 1).min(BANDS - 1)] * f
            })
            .collect()
    };
    let outline = |v: &[f32], sign: f32| -> Vec<Pos2> { v.iter().enumerate().map(|(i, v)| pos2(view.left() + i as f32 / 160.0 * view.width(), mid - sign * v * half)).collect() };
    let (before, after) = (shape(h, 0), shape(h, 1));
    let lo = h.th.field_lo;
    h.block(view, 0.0, lo);
    let (solid, thin, faint, ink) = (h.th.ink_a(0.5), h.th.ink_a(0.6), h.th.ink_a(0.3), h.th.ink);
    for sign in [1.0, -1.0] {
        h.fill(&outline(&after, sign), mid, solid);
        h.ui.painter().add(Shape::line(outline(&before, sign), Stroke::new(1.25, thin)));
        let y = mid - sign * 0.5 * half;
        h.ui.painter().extend(Shape::dashed_line(&[pos2(view.left(), y), pos2(view.right(), y)], Stroke::new(1.0, faint), 3.0, 4.0));
    }
    h.segment(pos2(view.left(), mid), pos2(view.right(), mid), 1.0, 0.7);

    // Knob settings: gain of the sides in the upper half, 0 % on the centre line, 200 % just
    // under the top.
    let reach = 0.88 * half;
    let knob_y = |v: f32| mid - v / 2.0 * reach;
    let line: Vec<Pos2> = (0..=160)
        .map(|i| {
            let p = view.left() + i as f32 / 160.0 * view.width();
            pos2(p, knob_y(gain(to_hz(p), x, part).min(2.0)))
        })
        .collect();
    h.ui.painter().add(Shape::line(line, Stroke::new(2.0, ink)));
    for f in x {
        h.segment(pos2(px(f), view.top()), pos2(px(f), view.bottom()), 1.0, 0.45);
    }
    let edges = [view.left(), px(x[0]), px(x[1]), view.right()];
    let to_width = |p: f32| ((mid - p) / reach * 2.0).clamp(0.0, 2.0);
    for (k, name) in ["Low", "Mid", "High"].into_iter().enumerate() {
        let cx = (edges[k] + edges[k + 1]) / 2.0;
        h.handle(pos2(cx, knob_y(part[k])), 7.0, None, Some(([LOW, MID, HIGH][k], &to_width)));
        h.title(pos2(cx.clamp(view.left() + 38.0, view.right() - 42.0), full.top()), Align2::CENTER_TOP, format!("{name} {:.0} %", part[k] * 100.0));
    }
    for (k, id) in [LOW_X, HIGH_X].into_iter().enumerate() {
        let hz = x[k];
        h.handle(pos2(px(hz), view.bottom() - 9.0), 6.0, Some((id, &to_hz)), None);
        let text = if hz < 1000.0 { format!("{hz:.0} Hz") } else { format!("{:.1} kHz", hz / 1000.0) };
        // Aligned away from each other, so that they never meet.
        let (shift, anchor) = if k == 0 { (8.0, Align2::RIGHT_BOTTOM) } else { (-8.0, Align2::LEFT_BOTTOM) };
        h.note(pos2(px(hz) + shift, full.bottom() + 2.0), anchor, text);
    }
    if px(x[1]) - px(x[0]) > 250.0 {
        let text = if live { "Thin line: before. Dashes: 3 dB lost." } else { "Example, nothing played yet" };
        h.note(pos2((px(x[0]) + px(x[1])) / 2.0, full.bottom() + 2.0), Align2::CENTER_BOTTOM, text);
    }

    // Losses.
    let left = view.right() + 26.0;
    h.title(pos2(left, full.top()), Align2::LEFT_TOP, "Lost in mono");
    let total = h.slot(3);
    let text = if !live { "--".into() } else if total >= MAX_LOSS { "all".into() } else { format!("{total:.1} dB") };
    h.number(pos2(left, full.top() + 20.0), Align2::LEFT_TOP, 30.0, text);
    let was = if live { format!("{:.1} dB before", h.slot(4)) } else { "Play to measure".into() };
    h.note(pos2(left, full.top() + 60.0), Align2::LEFT_TOP, was);
    let deep = h.slot(8);
    for (k, name) in ["Low", "Mid", "High"].into_iter().enumerate() {
        let y = full.top() + 92.0 + k as f32 * 32.0;
        let (now, was) = if live { (h.slot(k), h.slot(5 + k)) } else { (0.0, 0.0) };
        h.note(pos2(left, y), Align2::LEFT_CENTER, name);
        let bar = Rect::from_min_max(pos2(left + 36.0, y - 6.0), pos2(full.right() - 40.0, y + 6.0));
        let track = h.th.ink_a(0.14);
        h.block(bar, 2.0, track);
        // Square-root scale: 12 dB fills the bar, 3 dB is in the middle.
        let to = |db: f32| bar.left() + (db / 12.0).clamp(0.0, 1.0).sqrt() * bar.width();
        h.block(Rect::from_min_max(bar.min, pos2(to(now), bar.bottom())), 2.0, ink);
        h.segment(pos2(to(was), bar.top() - 4.0), pos2(to(was), bar.bottom() + 4.0), 1.5, if live { 0.8 } else { 0.0 });
        h.note(pos2(full.right(), y), Align2::RIGHT_CENTER, if live { format!("{now:.1}") } else { "--".into() });
    }
    let text = if !h.on(GUARD) {
        "Guard is off".into()
    } else if deep < -0.1 {
        format!("Guard {deep:.1} dB")
    } else {
        "Guard is ready".to_string()
    };
    h.note(pos2(left, full.bottom() + 2.0), Align2::LEFT_BOTTOM, text);
}
