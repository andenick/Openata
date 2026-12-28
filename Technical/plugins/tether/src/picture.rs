use super::*;
use crate::string::{WAVES, bump, path, rest};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

type Shape = Vec<(f32, f32)>;

fn height(waves: &Shape, u: f32) -> f32 {
    let (s, c) = (std::f32::consts::TAU * u).sin_cos();
    let (mut x, mut y, mut sum) = (1.0f32, 0.0f32, 0.0);
    for w in waves {
        (x, y) = (x * c - y * s, x * s + y * c);
        sum += w.0 * x + w.1 * y;
    }
    sum
}

pub fn hero(h: &mut Hero) {
    let top = Rect::from_min_max(h.rect.min + vec2(10.0, 0.0), pos2(h.rect.right() - 10.0, h.rect.top() + 112.0));
    let low = Rect::from_min_max(pos2(top.left(), h.rect.top() + 158.0), pos2(top.right(), h.rect.bottom()));
    let (kind, level, place, narrow) = (h.p(REST_KIND) as usize, h.p(REST_LEVEL), h.p(PLACE), h.p(HAMMER));
    let calm: Shape = (1..=WAVES).map(|k| rest(kind, k)).map(|r| (r.0 * level, r.1 * level)).collect();
    let b = bump(place, narrow);
    let struck: Shape = calm.iter().zip(&b).map(|(c, b)| (c.0 + b.0 * 0.87, c.1 + b.1 * 0.87)).collect();
    let live = h.slot(0) > 0.5;
    let now: Shape = if live { (0..WAVES).map(|i| (h.sh.viz.curve(0, i), h.sh.viz.curve(0, i + WAVES))).collect() } else { struck.clone() };

    // One scale for both rows, chosen so that the taller of blow and present shape just fits.
    let tall = |s: &Shape| (0..128).map(|k| height(s, k as f32 / 128.0).abs()).fold(0.7f32, f32::max);
    let peak = tall(&struck).max(tall(&now));
    let gain = 50.0 / peak;
    let mid = top.center().y + 4.0;
    let x = |u: f32| top.left() + u * top.width();
    let y = |v: f32| mid - (v * gain).clamp(-52.0, 52.0);
    let line = |s: &Shape| -> Vec<Pos2> { (0..=256).map(|k| k as f32 / 256.0).map(|u| pos2(x(u), y(height(s, u)))).collect() };

    // The scan path: which place of the string each moment of the wave comes from.
    let (amount, kind) = (h.p(PATH), h.p(PATH_KIND) as usize);
    let wave_y = |v: f32| low.center().y - (v * 30.0 / peak).clamp(-30.0, 30.0);
    for k in 0..=32 {
        let t = k as f32 / 32.0;
        let from = path(kind, amount, t);
        // The string is a ring: a path that leaves on one side comes back on the other.
        let u = if from > 1.0 { from - 1.0 } else if from < 0.0 { from + 1.0 } else { from };
        h.segment(pos2(x(u), top.bottom() + 8.0), pos2(x(t), low.top() - 8.0), 1.0, 0.45);
    }

    let rest_line = line(&calm);
    h.line_a(rest_line, 1.0, 0.55);
    if live {
        let was = line(&struck);
        h.line_a(was, 1.0, 0.3);
    }
    let string = line(&now);
    h.line(string.clone(), 2.0);
    for k in (0..=256).step_by(8) {
        h.dot(string[k], 3.6, 1.0);
    }

    // What the ear gets.
    let heard: Vec<Pos2> = (0..=255)
        .map(|k| {
            let t = k as f32 / 255.0;
            let v = if live { h.sh.viz.curve(1, k) } else { height(&struck, path(kind, amount, t).rem_euclid(1.0)) };
            pos2(x(t), wave_y(v))
        })
        .collect();
    h.line(heard, 3.0);

    // The hammer: along the string is Place, up is Hammer (narrower).
    let (floor, roof) = (mid + 50.0, mid - 50.0);
    let at = pos2(x(place), floor - narrow * (floor - roof));
    h.handle(at, 8.0, Some((PLACE, &|px| (px - top.left()) / top.width())), Some((HAMMER, &|py| (floor - py) / (floor - roof))));

    let names = [(h.rect.top() - 4.0, "String"), (h.rect.bottom() + 4.0, "Wave")];
    h.note(pos2(h.rect.right(), names[0].0), Align2::RIGHT_TOP, names[0].1);
    h.note(pos2(h.rect.right(), names[1].0), Align2::RIGHT_BOTTOM, names[1].1);
}
