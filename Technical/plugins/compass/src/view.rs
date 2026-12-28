//! The map: every place shows the wave you would hear there, with the path and the notes on top.

use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, egui, pos2, vec2};

const COLS: usize = 9;
const ROWS: usize = 3;
const PTS: usize = 64;

pub fn hero(h: &mut Hero) {
    let map = Rect::from_min_max(h.rect.min + vec2(8.0, 24.0), h.rect.max - vec2(8.0, 24.0));
    let at = |x: f32, y: f32| pos2(map.left() + x * map.width(), map.bottom() - y * map.height());
    let set = h.p(SET) as usize;
    let corner: [(usize, f32); 4] = std::array::from_fn(|k| waves::corner(set, k, h.p(SW + k) as usize, h.p(SW_TUNE + k)));

    // Mixtures on a grid, drawn with the same shares the voices use. Those near a sounding note
    // are darker.
    let cycle: [Vec<f32>; 4] = corner.map(|(w, t)| {
        let ratio = 2f32.powf(t / 12.0);
        (0..=PTS).map(|i| waves::tables()[w].sample(i as f32 / PTS as f32 * ratio)).collect()
    });
    let voices: Vec<(f32, f32, f32)> = (0..VOICES).map(|v| (h.slot(v * 3), h.slot(v * 3 + 1), h.slot(v * 3 + 2))).filter(|v| v.2 > 0.003).collect();
    let blend = Blend::new(corner);
    let (cw, ch) = (map.width() / COLS as f32, map.height() / ROWS as f32);
    for row in 0..ROWS {
        for col in 0..COLS {
            let (x, y) = ((col as f32 + 0.5) / COLS as f32, (row as f32 + 0.5) / ROWS as f32);
            let near = voices.iter().map(|v| (-((v.0 - x) / 0.09).powi(2) - ((v.1 - y) / 0.22).powi(2)).exp() * v.2.sqrt()).fold(0.0f32, f32::max);
            let w = blend.shares(x, y);
            let c = at(x, y);
            let line: Vec<Pos2> = (0..=PTS)
                .map(|i| {
                    let v: f32 = (0..4).map(|k| w[k] * cycle[k][i]).sum();
                    pos2(c.x + (i as f32 / PTS as f32 - 0.5) * cw * 0.8, c.y - (v * 0.75).clamp(-1.1, 1.1) * ch * 0.42)
                })
                .collect();
            // The four corners are the pure sounds; everything between is made of them.
            let pure = (col == 0 || col == COLS - 1) && row != 1;
            let (width, ink) = if pure { (2.0, 0.6) } else { (1.25, 0.25) };
            h.line_a(line, width + near, (ink + 0.6 * near).min(0.95));
        }
    }

    // The path: thin at full size, thick for the part that is walked.
    let home = [h.p(X), h.p(Y)];
    let mut pts = [[0.0; 2]; 5];
    for k in 0..4 {
        pts[k + 1] = [h.p(P1X + 2 * k), h.p(P1Y + 2 * k)];
    }
    let (size, closed) = (h.p(PATH), h.p(MODE) as usize == 0);
    let place = |t: f32, size: f32| {
        let o = along(&pts, t, closed);
        at((home[0] + size * o[0]).clamp(0.0, 1.0), (home[1] + size * o[1]).clamp(0.0, 1.0))
    };
    let trace = |size: f32| (0..=120).map(|i| place(i as f32 / 120.0, size)).collect::<Vec<_>>();
    if size < 0.97 {
        h.line_a(trace(1.0), 1.0, 0.5);
    }
    h.line(trace(size), 3.0);
    // Which way round: a solid arrow head on the far side of the walk.
    let (a, b) = (place(0.29, size), place(0.31, size));
    let d = b - a;
    if d.length() > 1.0 {
        let d = d / d.length() * 9.0;
        let side = vec2(-d.y, d.x) * 0.75;
        let ink = h.th.ink;
        h.ui.painter().add(egui::Shape::convex_polygon(vec![b - d + side, b + d, b - d - side], ink, egui::Stroke::NONE));
    }
    for k in 0..4 {
        let c = at((home[0] + pts[k + 1][0]).clamp(0.0, 1.0), (home[1] + pts[k + 1][1]).clamp(0.0, 1.0));
        let x = |px: f32| ((px - map.left()) / map.width()).clamp(0.0, 1.0) - home[0];
        let y = |py: f32| ((map.bottom() - py) / map.height()).clamp(0.0, 1.0) - home[1];
        h.handle(c, 6.0, Some((P1X + 2 * k, &x)), Some((P1Y + 2 * k, &y)));
    }
    h.handle(at(home[0], home[1]), 11.0, Some((X, &|px| (px - map.left()) / map.width())), Some((Y, &|py| (map.bottom() - py) / map.height())));
    for v in &voices {
        h.dot(at(v.0, v.1), 4.0 + 5.0 * v.2.min(1.0), 1.0);
    }

    // Corner names, in the margins above and below the map.
    for (k, (x, y)) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].into_iter().enumerate() {
        let (w, t) = corner[k];
        let name = waves::CHOICES[w + 1];
        let tune = if t == 0.0 { String::new() } else { format!("  {t:+.0} st") };
        let align = match k {
            0 => Align2::LEFT_BOTTOM,
            1 => Align2::RIGHT_BOTTOM,
            2 => Align2::LEFT_TOP,
            _ => Align2::RIGHT_TOP,
        };
        h.title(h.at(x, y), align, format!("{name}{tune}"));
    }
    h.note(h.at(0.5, 1.0), Align2::CENTER_TOP, "bright");
    let (secs, beats) = lap_time(h.p(TIME), h.on(SYNC), h.sh.viz.bpm.get() as f64);
    let time = match beats {
        Some(b) if b >= 4.0 => format!("{} bar{}", b / 4.0, if b > 4.0 { "s" } else { "" }),
        Some(b) => format!("1/{}", 4.0 / b),
        None => format!("{secs:.1} s"),
    };
    h.note(h.at(0.5, 0.0), Align2::CENTER_BOTTOM, format!("mellow, one walk {time}"));
}
