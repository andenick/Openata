//! The landscape in rows from back to front, the orbits on it, and the wave one trip makes.

use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, egui, pos2, vec2};
use terrain::NAMES;

const ROWS: usize = 26;
const COLS: usize = 150;

pub fn hero(h: &mut Hero) {
    let kind = (h.p(TERRAIN) as usize).min(NAMES.len() - 1);
    let land = &terrains()[kind];
    let erosion = h.p(ERODE) * (LEVELS - 1) as f32;
    let map = Rect::from_min_max(h.rect.min + vec2(0.0, 56.0), pos2(h.rect.right() - 188.0, h.rect.bottom() - 30.0));
    const LIFT: f32 = 32.0;
    let height = |x: f32, y: f32| land.at(x, y, erosion);
    let flat = |x: f32, y: f32| pos2(map.left() + x * map.width(), map.bottom() - y * map.height());
    let spot = |x: f32, y: f32| {
        let (x, y) = (x.rem_euclid(1.0), y.rem_euclid(1.0));
        flat(x, y) - vec2(0.0, height(x, y) * LIFT)
    };

    // The land, each row hiding what lies behind it.
    let (field, base) = (h.th.field, h.rect.bottom());
    for row in (0..=ROWS).rev() {
        let y = row as f32 / ROWS as f32;
        let pts: Vec<Pos2> = (0..=COLS)
            .map(|c| {
                let x = c as f32 / COLS as f32;
                flat(x, y) - vec2(0.0, height(x, y) * LIFT)
            })
            .collect();
        h.fill(&pts, base, field);
        // Near rows are drawn firmer than far ones.
        h.line_a(pts, 1.5 - 0.5 * y, 0.55 - 0.25 * y);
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
        trace(h, &home, 1.0, 0.45);
        // The newest note is drawn boldly, the others thinly, so a chord stays readable.
        let newest = h.slot(NEWEST) as usize;
        for (v, p, level) in &voices {
            let loud = level.min(1.0).sqrt();
            let (width, alpha) = if *v == newest { (2.0 + 1.2 * loud, 1.0) } else { (1.0 + 0.5 * loud, 0.7) };
            trace(h, p, width, alpha);
        }
    }

    // Centre and size can be dragged on the land itself.
    let (east, north, size) = (h.p(EAST), h.p(NORTH), h.p(SIZE));
    let lift = height(east, north) * LIFT;
    let (left, width) = (map.left(), map.width());
    let rim = pos2((left + (east + size) * width).min(map.right() + 14.0), flat(east, north).y - lift);
    let centre = pos2(left + east * width, rim.y);
    drag(h, map, (EAST, &|p| (p.x - left) / width), (NORTH, &|p| (map.bottom() - p.y - lift) / map.height()));
    h.segment(centre, rim, 1.5, 0.8);
    h.handle(rim, 6.0, Some((SIZE, &|px| (px - left) / width - east)), None);
    h.handle(centre, 9.0, Some((EAST, &|px| (px - left) / width)), Some((NORTH, &|py| (map.bottom() - py - lift) / map.height())));
    h.title(h.rect.left_top(), Align2::LEFT_TOP, NAMES[kind]);

    // One trip, unrolled.
    let newest = h.slot(NEWEST) as usize;
    let (path, sounding) = voices.iter().find(|v| v.0 == newest).or(voices.last()).map_or((home, false), |v| (v.1, true));
    let panel = Rect::from_min_max(pos2(h.rect.right() - 160.0, h.rect.top() + 34.0), pos2(h.rect.right(), h.rect.bottom() - 40.0));
    let look = path.survey(land, petals, erosion);
    let (tone, _) = look.body(h.p(BODY));
    let wave: Vec<f32> = (0..=200)
        .map(|k| {
            let t = k as f32 / 200.0;
            let p = path.at(t, petals);
            (land.at(p[0], p[1], erosion) - look.mean) / look.dev + tone[0] * sin_turns(t + 0.25) + tone[1] * sin_turns(t)
        })
        .collect();
    let top = wave.iter().fold(1e-3f32, |a, v| a.max(v.abs()));
    let mid = panel.center().y;
    h.segment(pos2(panel.left(), mid), pos2(panel.right(), mid), 1.0, 0.35);
    let pts = wave.iter().enumerate().map(|(k, v)| pos2(panel.left() + k as f32 / 200.0 * panel.width(), mid - v / top * panel.height() * 0.48)).collect();
    h.line(pts, 3.0);
    h.title(pos2(panel.left(), h.rect.top()), Align2::LEFT_TOP, if sounding { "Newest note" } else { "One trip" });
    h.note(pos2(panel.left(), h.rect.bottom()), Align2::LEFT_BOTTOM, "height along the orbit");
}

type Knob<'a> = (usize, &'a dyn Fn(Pos2) -> f32);
/// Dragging anywhere in `r` moves both knobs, not only the handle.
fn drag(h: &mut Hero, r: Rect, a: Knob, b: Knob) {
    let resp = h.ui.interact(r, egui::Id::unique(("land", a.0)), egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Crosshair);
    if resp.hovered() || resp.dragged() {
        h.ctl.hover = Some(a.0);
    }
    if resp.drag_started() || resp.clicked() {
        h.sh.checkpoint("Place on the land");
    }
    for (i, value) in [a, b] {
        if resp.drag_started() || resp.clicked() {
            h.sh.begin(i);
        }
        if (resp.dragged() || resp.clicked())
            && let Some(p) = resp.interact_pointer_pos()
        {
            h.sh.set_norm(i, h.sh.specs[i].to_norm(value(p)));
        }
        if resp.drag_stopped() || resp.clicked() {
            h.sh.end(i);
        }
    }
}
