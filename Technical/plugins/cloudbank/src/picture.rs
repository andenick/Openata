//! The recording is the land, the present at its right edge. Every grain is a puff above the moment
//! it plays; together they make the cloud. Higher puffs are higher in pitch.

use crate::*;
use ct_ui::egui::Stroke;
use ct_ui::{Align2, Hero, Pos2, pos2};

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let sh = h.sh;
    let frozen = h.on(FREEZE);
    let ground = r.bottom() - 18.0;
    let land = 52.0;
    // The recent past gets more room.
    let right = r.right() - 14.0;
    let wide = right - r.left();
    let x_of = move |back: f32| right - (back.max(0.0) / VIEW_S).cbrt().min(1.0) * wide;
    let back_of = move |x: f32| ((right - x) / wide).clamp(0.0, 1.0).powi(3) * VIEW_S;
    let sky = ground - land;
    let mid = r.top() + (sky - r.top()) * 0.5;
    let per_semi = (sky - r.top()) * 0.42 / 24.0;
    let y_of = move |semis: f32| mid - semis * per_semi;
    let (ink, hi, field) = (h.th.ink, h.th.field_hi, h.th.field);

    // Pitch lines.
    for (s, name) in [(24.0, "+24"), (12.0, "+12"), (0.0, "0"), (-12.0, "-12")] {
        let y = y_of(s);
        h.segment(pos2(r.left() + 26.0, y), pos2(r.right(), y), 1.0, 0.13);
        h.note(pos2(r.left(), y), Align2::LEFT_CENTER, name);
    }
    // Where new grains start.
    let (from, to) = (h.p(POSITION) * 0.001, (h.p(POSITION) + h.p(SPRAY)) * 0.001);
    let zone = ct_ui::Rect::from_min_max(pos2(x_of(to) - 1.0, sky), pos2(x_of(from) + 1.0, ground));
    let tint = h.th.field_lo;
    h.block(zone, 0.0, tint);
    // The land.
    let mut past = [0.0f32; viz::HIST];
    sh.viz.history(0).latest(&mut past);
    let n = 260;
    let ridge: Vec<Pos2> = (0..=n)
        .map(|k| {
            let x = r.left() + wide * k as f32 / n as f32;
            let at = back_of(x) / COLUMN_S;
            let i = viz::HIST - 1 - (at as usize).min(viz::HIST - 2);
            // Several columns share a point far back; show the loudest.
            let many = ((back_of(x) - back_of(x + wide / n as f32)) / COLUMN_S).ceil().max(1.0) as usize;
            let v = past[i.saturating_sub(many - 1)..=i].iter().fold(0.0f32, |m, v| m.max(*v));
            pos2(x, ground - v * v * land)
        })
        .collect();
    h.fill(&ridge, ground, if frozen { ink } else { hi });
    h.line(ridge, 1.5);
    h.segment(pos2(r.left(), ground), pos2(right, ground), 1.5, 1.0);

    // The cloud: one outline round all puffs.
    let reach = 11.0 + 27.0 * (h.p(SIZE) / 1500.0).powf(0.35);
    let puffs: Vec<(Pos2, f32)> = (0..POOL)
        .filter_map(|k| {
            let back = sh.viz.curve(0, k);
            let level = sh.viz.curve(1, k);
            (back >= 0.0 && level > 0.02).then(|| {
                let y = y_of(sh.viz.curve(2, k)) + 38.0 * sh.viz.curve(3, k);
                (pos2(x_of(back), y.clamp(r.top() + 4.0, sky - 2.0)), reach * level.sqrt())
            })
        })
        .collect();
    for &(p, _) in &puffs {
        h.segment(pos2(p.x, p.y), pos2(p.x, ground), 1.0, 0.28);
    }
    let paint = h.ui.painter().clone();
    for &(p, q) in &puffs {
        paint.circle_filled(p, q + 1.0, ink);
    }
    for &(p, q) in &puffs {
        paint.circle_filled(p, (q - 1.0).max(0.0), hi);
    }
    for &(p, q) in &puffs {
        paint.circle_filled(p, (0.16 * q).max(1.2), ink);
    }
    // Drag to choose the moment and the pitch.
    let c = pos2(x_of(from), y_of(h.p(PITCH)));
    h.ui.painter().line_segment([pos2(c.x, c.y), pos2(c.x, ground)], Stroke::new(2.0, ink));
    h.ui.painter().circle_filled(c, 8.5, field);
    h.handle(c, 7.0, Some((POSITION, &move |x| (back_of(x) * 1000.0).min(6000.0))), Some((PITCH, &move |y| ((mid - y) / per_semi).round().clamp(-24.0, 24.0))));

    for t in [0.0, 0.01, 0.1, 0.5, 1.0, 2.0, 4.0, 8.0f32] {
        let x = x_of(t);
        h.segment(pos2(x, ground), pos2(x, ground + 4.0), 1.0, 0.8);
        let text = if t == 0.0 { "now".to_string() } else if t < 1.0 { format!("{:.0} ms", t * 1000.0) } else { format!("{t:.0} s") };
        let anchor = if t == 0.0 { Align2::RIGHT_BOTTOM } else if t == 8.0 { Align2::LEFT_BOTTOM } else { Align2::CENTER_BOTTOM };
        h.note(pos2(if t == 0.0 { r.right() } else { x }, r.bottom() + 2.0), anchor, text);
    }
    let count = sh.viz.get(slot::GRAINS);
    let text = format!("{count:.0} grain{}", if count == 1.0 { "" } else { "s" });
    let t = h.title(pos2(r.right(), r.top() + 2.0), Align2::RIGHT_CENTER, text);
    if frozen {
        h.note(pos2(t.left() - 12.0, r.top() + 2.0), Align2::RIGHT_CENTER, "frozen");
    }
}
