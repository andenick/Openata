//! The landscape in rows from back to front, the orbits on it, and the wave one trip makes.

use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};
use terrain::NAMES;

const ROWS: usize = 26;
const COLS: usize = 150;

pub fn hero(h: &mut Hero) {
    let kind = (h.p(TERRAIN) as usize).min(NAMES.len() - 1);
    let land = &terrains()[kind];
    let erosion = h.p(ERODE) * (LEVELS - 1) as f32;
    let map = Rect::from_min_max(h.rect.min + vec2(0.0, 34.0), pos2(h.rect.right() - 188.0, h.rect.bottom() - 12.0));
    const LIFT: f32 = 24.0;
    let height = |x: f32, y: f32| land.at(x, y, erosion);
    let flat = |x: f32, y: f32| pos2(map.left() + x * map.width(), map.bottom() - y * map.height());
    let spot = |x: f32, y: f32| {
        let (x, y) = (x.rem_euclid(1.0), y.rem_euclid(1.0));
        flat(x, y) - vec2(0.0, height(x, y) * LIFT)
    };

    // The land, each row hiding what lies behind it.
    let (field, base) = (h.th.field, h.rect.bottom() + 4.0);
    for row in (0..=ROWS).rev() {
        let y = row as f32 / ROWS as f32;
        let pts: Vec<Pos2> = (0..=COLS)
            .map(|c| {
                let x = c as f32 / COLS as f32;
                flat(x, y) - vec2(0.0, height(x, y) * LIFT)
            })
            .collect();
        h.fill(&pts, base, field);
        h.line_a(pts, 1.0, 0.38);
    }

    // Orbits. Pieces that leave the land on one side come back on the other.
    let (petals, round) = (h.p(PETALS) as i32, h.p(STRETCH));
    let home = Path::new([h.p(EAST), h.p(NORTH)], h.p(SIZE), round, h.p(ANGLE) / 360.0, h.p(LOOPS));
    let trace = |h: &mut Hero, p: &Path, width: f32, alpha: f32| {
        let mut piece: Vec<Pos2> = vec![];
        for k in 0..=260 {
            let [x, y] = p.at(k as f32 / 260.0, petals);
            let q = spot(x, y);
            if piece.last().is_some_and(|b| (*b - q).length() > 60.0) {
                h.line_a(std::mem::take(&mut piece), width, alpha);
            }
            piece.push(q);
        }
        h.line_a(piece, width, alpha);
    };
    let mut voices = vec![];
    for v in 0..VOICES {
        let s = |k: usize| h.slot(v * PER_VOICE + k);
        if s(5) > 0.004 {
            voices.push((v, Path::new([s(0), s(1)], s(2), round, s(4), s(3)), s(5)));
        }
    }
    if voices.is_empty() {
        trace(h, &home, 3.0, 1.0);
    } else {
        trace(h, &home, 1.5, 0.55);
        for (_, p, level) in &voices {
            trace(h, p, 1.5 + 2.0 * level.min(1.0).sqrt(), 0.9);
        }
    }

    // Centre and size can be dragged on the land itself.
    let (east, north, size) = (h.p(EAST), h.p(NORTH), h.p(SIZE));
    let lift = height(east, north) * LIFT;
    let (left, width) = (map.left(), map.width());
    let rim = pos2((left + (east + size) * width).min(map.right() + 14.0), flat(east, north).y - lift);
    let centre = pos2(left + east * width, rim.y);
    h.segment(centre, rim, 1.5, 0.8);
    h.handle(rim, 6.0, Some((SIZE, &|px| (px - left) / width - east)), None);
    h.handle(centre, 9.0, Some((EAST, &|px| (px - left) / width)), Some((NORTH, &|py| (map.bottom() - py - lift) / map.height())));
    h.title(h.rect.left_top(), Align2::LEFT_TOP, NAMES[kind]);

    // One trip, unrolled.
    let newest = h.slot(NEWEST) as usize;
    let (path, sounding) = voices.iter().find(|v| v.0 == newest).or(voices.last()).map_or((home, false), |v| (v.1, true));
    let panel = Rect::from_min_max(pos2(h.rect.right() - 160.0, h.rect.top() + 34.0), pos2(h.rect.right(), h.rect.bottom() - 40.0));
    let body = h.p(BODY);
    let z: Vec<f32> = (0..=200)
        .map(|k| {
            let p = path.at(k as f32 / 200.0, petals);
            land.at(p[0], p[1], erosion)
        })
        .collect();
    let mean = z.iter().sum::<f32>() / z.len() as f32;
    let dev = (z.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / z.len() as f32).sqrt().max(0.02);
    let wave: Vec<f32> = z.iter().enumerate().map(|(k, v)| (v - mean) / dev + 1.6 * body * sin_turns(k as f32 / 200.0)).collect();
    let top = wave.iter().fold(1e-3f32, |a, v| a.max(v.abs()));
    let mid = panel.center().y;
    h.segment(pos2(panel.left(), mid), pos2(panel.right(), mid), 1.0, 0.35);
    let pts = wave.iter().enumerate().map(|(k, v)| pos2(panel.left() + k as f32 / 200.0 * panel.width(), mid - v / top * panel.height() * 0.48)).collect();
    h.line(pts, 3.0);
    h.title(pos2(panel.left(), h.rect.top()), Align2::LEFT_TOP, if sounding { "Newest note" } else { "One trip" });
    h.note(pos2(panel.left(), h.rect.bottom()), Align2::LEFT_BOTTOM, "height along the orbit");
}
