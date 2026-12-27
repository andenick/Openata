use super::*;
use ct_ui::{Align2, Hero, Rect, pos2, vec2};

pub fn hero(h: &mut Hero) {
    let top = Rect::from_min_max(h.rect.min + vec2(0.0, 4.0), pos2(h.rect.right(), h.rect.top() + 128.0));
    let low = Rect::from_min_max(pos2(h.rect.left(), top.bottom() + 6.0), h.rect.max - vec2(0.0, 16.0));
    let (shape, position, hard) = (h.p(SHAPE), h.p(POSITION), h.p(HARDNESS));
    let ln = log_ratios(shape, h.p(STRETCH));
    let hz = h.slot(0);
    let hz = if hz > 0.0 { hz } else { 130.81 };
    // How much of each mode the mallet reaches: its position, and how brief its touch is.
    let contact = 7.0 * (-4.2 * hard).exp() * (hz / 130.81).powf(-0.6) * 0.001;
    let struck: Vec<f32> = (0..MODES)
        .map(|i| {
            // Spectrum of the blow, without its nulls.
            let x = hz * ln[i].exp() * contact;
            let pulse = 1.0 / (1.0 + (1.2 * x).powi(3));
            (weight(i, position) * pulse * (ln[i].max(-0.7) * (0.4 * h.p(BRIGHT) - 0.65)).exp()).abs()
        })
        .collect();
    let live: Vec<f32> = (0..MODES).map(|i| h.sh.viz.curve(0, i)).collect();
    let biggest = struck.iter().fold(1e-3f32, |a, b| a.max(*b));

    // The object, seen from the side: how thick it is, how high its rims are and how it curves.
    let k = ((shape * 4.0) as usize).min(3);
    let blend = |t: [f32; 5]| t[k] + (t[k + 1] - t[k]) * (shape * 4.0 - k as f32);
    let (thick, rim, dome) = (blend([1.5, 9.0, 2.5, 4.0, 6.0]), blend([9.0, 0.0, 24.0, 0.0, 0.0]), blend([0.0, 0.0, 0.0, 0.0, 34.0]));
    let mid = top.center().y + 14.0 + dome * 0.5;
    let x = |u: f32| top.left() + 10.0 + u * (top.width() - 20.0);
    let rest = |u: f32| mid - dome * (1.0 - (2.0 * u - 1.0).powi(4)) + dome * 0.4 * (2.0 * u - 1.0).abs().powi(9);
    let phi = |i: usize, u: f32| (std::f32::consts::PI * (i + 1) as f32 * u).sin();
    let us = || (0..=200).map(|k| k as f32 / 200.0);
    // The strongest modes, each in its own shape, as the next blow will set them going.
    let mut order: Vec<usize> = (0..MODES).filter(|&i| hz * ln[i].exp() < 19_000.0).collect();
    order.sort_by(|a, b| struck[*b].total_cmp(&struck[*a]));
    for &i in order.iter().take(5) {
        let a = 42.0 * (struck[i] / biggest).sqrt();
        for sign in [-1.0, 1.0] {
            let pts = us().map(|u| pos2(x(u), rest(u) + sign * a * phi(i, u))).collect();
            h.line_a(pts, 1.0, 0.4);
        }
    }
    // The space it swings through right now.
    let swing = |u: f32| (0..MODES).map(|i| (live[i] * phi(i, u)).powi(2)).sum::<f32>().sqrt().sqrt() * 40.0;
    let ink = h.th.ink;
    let body: Vec<(f32, f32, f32)> = us().map(|u| (x(u), rest(u), (0.5 * thick + swing(u)).min(48.0))).collect();
    for w in body.windows(2) {
        let up = [pos2(w[0].0, w[0].1 - w[0].2), pos2(w[1].0, w[1].1 - w[1].2)];
        h.fill(&up, w[0].1.max(w[1].1), ink);
        let down = [pos2(w[0].0, w[0].1 + w[0].2), pos2(w[1].0, w[1].1 + w[1].2)];
        h.fill(&down, w[0].1.min(w[1].1), ink);
    }
    for sign in [-1.0, 1.0] {
        let edge = body.iter().map(|b| pos2(b.0, b.1 + sign * b.2)).collect();
        h.line(edge, 1.5);
    }
    if rim > 0.5 {
        for u in [0.0, 1.0] {
            h.segment(pos2(x(u), mid - 0.3 * rim), pos2(x(u), mid + rim), 4.0, 1.0);
        }
    }

    // Its partials.
    let base = low.bottom();
    let xf = |h: &Hero, f: f32| h.x_freq(f);
    h.segment(pos2(low.left(), base), pos2(low.right(), base), 1.0, 0.5);
    h.note(pos2(low.left(), h.rect.bottom() + 2.0), Align2::LEFT_BOTTOM, "Hz");
    for (f, name) in [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k")] {
        h.note(pos2(xf(h, f), h.rect.bottom() + 2.0), Align2::CENTER_BOTTOM, name);
    }
    let tall = |a: f32| ((20.0 * a.max(1e-6).log10() + 54.0) / 54.0).clamp(0.0, 1.0) * low.height();
    for i in 0..MODES {
        let f = hz * ln[i].exp();
        if f > 19_000.0 {
            continue;
        }
        let px = xf(h, f);
        h.segment(pos2(px, base), pos2(px, base - tall(struck[i] / biggest)), 1.0, 0.5);
        h.segment(pos2(px, base), pos2(px, base - tall(live[i])), 3.5, 1.0);
    }

    // The mallet: along the bar is Position, height is Hardness.
    let ground = rest(position) - 16.0;
    let ceiling = top.top() + 6.0;
    let at = pos2(x(position), ground - hard * (ground - ceiling));
    h.segment(pos2(at.x, at.y + 9.0), pos2(at.x, rest(position) - 0.5 * thick), 1.5, 1.0);
    let (left, width) = (x(0.0), x(1.0) - x(0.0));
    h.handle(at, 8.0, Some((POSITION, &|px| (px - left) / width)), Some((HARDNESS, &|py| (ground - py) / (ground - ceiling))));

    let near = (shape * 4.0).round() as usize;
    let name = if (shape * 4.0 - near as f32).abs() < 0.13 { NAMES[near].to_string() } else { format!("{} to {}", NAMES[k], NAMES[k + 1]) };
    h.title(pos2(top.right(), top.top() - 4.0), Align2::RIGHT_TOP, name);
}
