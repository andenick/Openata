//! Left: the ladder a note climbs, from the pitch that is playing. Right: the tail itself as rows of
//! lights on the same pitch axis, newest next to the ladder.

use crate::*;
use ct_ui::{Align2, Hero, pos2};

const SIDE: f32 = 196.0;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let sh = h.sh;
    let (top, bottom) = (r.top() + 2.0, r.bottom() - 18.0);
    let row = (bottom - top) / ROWS as f32;
    let y_hz = |hz: f32| bottom - (hz / FLOOR_HZ).log2() * 4.0 * row;
    let x0 = r.left() + SIDE;
    // Octaves of A, numbered as Live does (A3 is 440 Hz).
    for k in 0..8 {
        let y = y_hz(FLOOR_HZ * 2f32.powi(k));
        h.segment(pos2(r.left() + 24.0, y), pos2(r.right(), y), 1.0, 0.14);
        h.note(pos2(r.left(), y), Align2::LEFT_CENTER, format!("A{}", k - 1));
    }
    // The tail.
    let per = ROWS / viz::HISTS;
    let mut grid = vec![vec![0.0f32; viz::HIST]; viz::HISTS];
    for (k, g) in grid.iter_mut().enumerate() {
        sh.viz.history(k).latest(g);
    }
    let step = (r.right() - x0 - 10.0) / COLUMNS as f32;
    for col in 0..COLUMNS {
        let start = viz::HIST - (col + 1) * per;
        for k in 0..ROWS {
            let v = grid[k / per][start + k % per];
            let v = v * v.sqrt();
            if v > 0.02 {
                let c = pos2(x0 + 10.0 + (col as f32 + 0.5) * step, bottom - (k as f32 + 0.5) * row);
                h.dot(c, 0.8 + v * (row.min(step) * 0.66 - 0.8), 1.0);
            }
        }
    }
    for s in 0..=3 {
        let x = x0 + 10.0 + s as f32 / COLUMN_S * step;
        let text = if s == 0 { "now".to_string() } else { format!("{s} s") };
        h.note(pos2(x, r.bottom() + 2.0), if s == 0 { Align2::LEFT_BOTTOM } else { Align2::CENTER_BOTTOM }, text);
    }
    // The ladder.
    let heard = sh.viz.get(slot::ROOT);
    let root = if heard > 0.0 { heard } else { 220.0 };
    let (amount, climb) = (h.p(AMOUNT), 0.92 * h.p(CLIMB));
    let cut = top_hz(h.p(DAMP));
    let two = second_semis(h.p(SECOND) as usize).filter(|t| *t != SEMIS[(h.p(INTERVAL) as usize).min(6)]);
    let blend = if two.is_some() { h.p(BLEND) } else { 0.0 };
    let (keep, add) = ct_dsp::util::mix_equal_power(amount);
    let wide = 34.0;
    let at = |k: usize, hz: f32| pos2(r.left() + 46.0 + k as f32 * wide, y_hz(hz));
    let size = |g: f32| 2.0 + 13.0 * g.min(1.0).powf(0.7);
    for (semis, share) in [(two.unwrap_or(0.0), blend.sqrt()), (SEMIS[(h.p(INTERVAL) as usize).min(6)], (1.0 - blend).sqrt())] {
        if share < 0.02 {
            continue;
        }
        let mut hz = root;
        let mut level = share;
        let mut from = at(0, root);
        for k in 1..5 {
            // What the loop's lowpass leaves of the partial before it is raised again.
            level *= 1.0 / (1.0 + (hz / cut).powi(8)).sqrt() * if k > 1 { climb } else { 1.0 };
            hz *= 2f32.powf(semis / 12.0);
            let to = at(k, hz);
            let g = level * add;
            if g < 0.04 || to.y < top - 1.0 || to.y > bottom {
                break;
            }
            h.segment(from, to, 2.0, 0.8);
            let (ink, hi) = (h.th.ink, h.th.field_hi);
            let radius = size(g);
            h.ui.painter().circle(to, radius, hi, ct_ui::egui::Stroke::new(2.0, ink));
            from = to;
        }
    }
    // The note itself: an outline as large as its share, filled as far as Swell has let it in.
    let p = at(0, root);
    let ink = h.th.ink;
    let radius = size(keep);
    h.ui.painter().circle(p, radius, h.th.field, ct_ui::egui::Stroke::new(2.0, ink));
    h.ui.painter().circle_filled(p, radius * sh.viz.get(slot::SWELL).clamp(0.0, 1.0).sqrt(), ink);
    // Drag the first rung to choose the interval.
    let nearest = move |y: f32| {
        let want = (p.y - y) / (4.0 * row) * 12.0;
        (0..SEMIS.len()).min_by(|&a, &b| (SEMIS[a] - want).abs().total_cmp(&(SEMIS[b] - want).abs())).unwrap_or(4) as f32
    };
    let rung = at(1, root * 2f32.powf(SEMIS[(h.p(INTERVAL) as usize).min(6)] / 12.0));
    if rung.y > top && rung.y < bottom {
        h.handle(rung, 5.0, None, Some((INTERVAL, &nearest)));
    }
    // Drag the ceiling to set Damping: nothing above it is raised again.
    let y = y_hz(cut).max(top);
    h.segment(pos2(x0, y), pos2(r.right(), y), 1.5, 0.7);
    let to_damp = move |y: f32| ((FLOOR_HZ * 2f32.powf((bottom - y) / (4.0 * row)) / 15_000.0).ln() / 0.075f32.ln()).clamp(0.0, 1.0);
    h.handle(pos2(r.right() - 6.0, y), 6.0, None, Some((DAMP, &to_damp)));
}
