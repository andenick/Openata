use super::*;
use crate::voice::{pickup, swing_mm};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

/// Two cycles of what the pickup gives for a steady swing of `mm`.
fn wave(h: &Hero, r: Rect, mm: f32) -> Vec<Pos2> {
    let (reed, distance, offset) = (h.p(TYPE), h.p(DISTANCE), h.p(OFFSET));
    let v: Vec<f32> = (0..=240)
        .map(|k| (k as f32 / 120.0 * std::f32::consts::TAU).sin_cos())
        .map(|(s, c)| pickup(reed, mm * s, mm * c, distance, offset))
        .collect();
    let mean = v.iter().sum::<f32>() / v.len() as f32;
    v.iter().enumerate().map(|(k, y)| pos2(r.left() + k as f32 / 240.0 * r.width(), r.center().y - ((y - mean) * 0.62).clamp(-1.0, 1.0) * r.height() * 0.5)).collect()
}

pub fn hero(h: &mut Hero) {
    let left = Rect::from_min_max(h.rect.min, pos2(h.rect.left() + 440.0, h.rect.bottom()));
    let right = Rect::from_min_max(pos2(h.rect.left() + 500.0, h.rect.top() + 14.0), h.rect.max - vec2(0.0, 24.0));
    let (distance, offset, reed) = (h.p(DISTANCE), h.p(OFFSET), h.on(TYPE));
    // One millimetre is this many points, both ways.
    let mm = 27.0;
    let mid = left.center().y;
    let tip = left.right() - 6.2 * mm;
    let root = left.left() + 26.0;
    let hz = if h.slot(1) > 0.0 { h.slot(1) } else { 261.6 };
    let (full, now) = (swing_mm(hz), h.slot(0));
    // Shape of a clamped bar in its lowest mode, 0 at the clamp and 1 at the tip.
    let bent = |u: f32| u * u * (3.0 - u) * 0.5;
    let rod = |swing: f32| -> Vec<Pos2> { (0..=40).map(|k| k as f32 / 40.0).map(|u| pos2(root + u * (tip - root), mid - swing * mm * bent(u))).collect() };
    let ink = h.th.ink;

    // How well the pickup hears at each height: a lobe beside it.
    let pole = pos2(tip + distance * mm, mid - offset * mm);
    let lobe: Vec<Pos2> = (0..=90)
        .map(|k| k as f32 / 90.0 * 7.4 - 3.7)
        .map(|y| {
            let v = if reed { pickup(1.0, y, 0.0, distance, offset).abs() * 0.8 } else { pickup(0.0, y, 1.0, distance, offset).abs() };
            pos2(tip - v.min(1.6) * 1.6 * mm, mid - y * mm)
        })
        .collect();
    let foot = lobe[lobe.len() - 1];
    h.line_a(lobe, 1.0, 0.55);
    h.note(pos2(foot.x - 8.0, h.rect.top() - 4.0), Align2::RIGHT_TOP, "where the pickup hears best");

    for s in [-full, full] {
        let r = rod(s);
        h.line_a(r, 1.0, 0.5);
    }
    if now > 0.01 {
        // The space the tine sweeps right now.
        let shade = h.th.ink_a(0.3);
        let (up, down) = (rod(now), rod(-now));
        h.fill(&up, mid, shade);
        h.fill(&down, mid, shade);
    }
    let rest = rod(0.0);
    h.line(rest, if reed { 7.0 } else { 4.0 });
    h.block(Rect::from_min_max(pos2(left.left(), mid - 30.0), pos2(root, mid + 30.0)), 2.0, ink);

    // The hammer waits below; higher is harder.
    let (hard, under) = (h.p(HARDNESS), root + 0.34 * (tip - root));
    let y = |v: f32| mid + 74.0 - v * 44.0;
    h.block(Rect::from_min_max(pos2(under - 11.0, y(hard) - 9.0), pos2(under + 11.0, y(hard) + 9.0)), 3.0 + 6.0 * (1.0 - hard), ink);
    h.segment(pos2(root + 6.0, y(hard) + 4.0), pos2(under, y(hard) + 4.0), 3.0, 1.0);
    h.handle(pos2(under, y(hard)), 6.0, None, Some((HARDNESS, &|py| (mid + 74.0 - py) / 44.0)));

    // The pickup: drag it.
    let (w, tall) = (left.right() + 34.0 - pole.x, 15.0);
    let body = Rect::from_min_max(pole - vec2(0.0, tall), pole + vec2(w.max(20.0), tall));
    if reed {
        h.block(Rect::from_min_max(pole - vec2(0.0, 26.0), pole + vec2(6.0, 26.0)), 1.0, ink);
        h.segment(pos2(pole.x + 6.0, pole.y), pos2(body.right(), pole.y), 3.0, 1.0);
    } else {
        h.block(Rect::from_min_max(pole + vec2(10.0, -tall), body.max), 2.0, ink);
        h.block(Rect::from_min_max(pole - vec2(0.0, 5.0), pole + vec2(12.0, 5.0)), 1.0, ink);
    }
    h.handle(pole + vec2(24.0, 0.0), 8.0, Some((DISTANCE, &|x| (x - 24.0 - tip) / mm)), Some((OFFSET, &|y| (mid - y) / mm)));

    // What comes out, for a soft and a hard key.
    let (soft, hard) = (wave(h, right, full * 0.18), wave(h, right, full));
    h.segment(pos2(right.left(), right.center().y), pos2(right.right(), right.center().y), 1.0, 0.25);
    h.line_a(soft, 1.5, 0.5);
    h.line(hard, 3.0);
    h.note(pos2(right.left(), h.rect.bottom() + 2.0), Align2::LEFT_BOTTOM, "Soft key thin, hard key thick");
    h.note(pos2(left.left(), h.rect.bottom() + 2.0), Align2::LEFT_BOTTOM, format!("{distance:.1} mm away, {:.1} mm {}", offset.abs(), if offset >= 0.0 { "above" } else { "below" }));
}
