//! The picture: a running spectrogram where what passes is dark and what was held back is only a
//! breath of ink, and beside it the present moment turned on its side, with the threshold to hold.

use crate::gate::ROWS;
use crate::*;
use ct_ui::{Align2, Hero, Rect, egui, pos2, vec2};

const COLUMNS: usize = 128;
const FLOOR: f32 = -90.0;

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let field = Rect::from_min_max(full.min + vec2(34.0, 0.0), pos2(full.right() - 190.0, full.bottom() - 17.0));
    let side = Rect::from_min_max(pos2(full.right() - 172.0, full.top()), pos2(full.right(), full.bottom() - 17.0));
    let faint = h.th.ink_a(0.8);
    let font = ct_ui::theme::regular(11.0);
    let y = move |hz: f32| field.bottom() - (hz / 20.0).log10() / 3.0 * field.height();
    for (hz, name) in [(100.0, "100"), (1e3, "1k"), (1e4, "10k")] {
        h.ui.painter().text(pos2(field.left() - 7.0, y(hz)), Align2::RIGHT_CENTER, name, font.clone(), faint);
        h.segment(pos2(field.left() - 4.0, y(hz)), pos2(field.left(), y(hz)), 1.0, 0.6);
        h.segment(pos2(side.left(), y(hz)), pos2(side.right(), y(hz)), 1.0, 0.1);
    }

    let track = h.th.ink_a(0.045);
    h.block(field, 0.0, track);
    if let Some(cells) = columns(h) {
        spectrogram(h, field, &cells);
    }

    // Now: level to the right, pitch upwards.
    let base = h.th.ink_a(0.045);
    h.block(side, 0.0, base);
    let x = move |db: f32| side.left() + ((db - FLOOR) / -FLOOR).clamp(0.0, 1.0) * side.width();
    let row = field.height() / ROWS as f32;
    let live = h.sh.viz.history(0).total() > 0;
    if live {
        let (before, after) = (h.th.ink_a(0.16), h.th.ink);
        for k in 0..ROWS {
            let bottom = field.bottom() - k as f32 * row;
            for (curve, colour) in [(0, before), (1, after)] {
                let to = x(h.sh.viz.curve(curve, k));
                if to > side.left() + 0.5 {
                    h.block(Rect::from_min_max(pos2(side.left(), bottom - row + 0.6), pos2(to, bottom)), 0.0, colour);
                }
            }
        }
    }

    // Where the gate works.
    let (low, high) = (h.p(LOW), h.p(HIGH).max(20.0));
    let (top, bottom) = (y(high.max(low)), y(low.min(high)));
    for (limit, at) in [(high < 19_500.0, y(high)), (low > 20.5, y(low))] {
        if limit {
            h.segment(pos2(field.left(), at), pos2(side.right(), at), 1.5, 0.9);
        }
    }
    let line = x(h.p(THRESH));
    let (ink, paper) = (h.th.ink, h.th.field);
    // The line runs over dark bars, so it gets a light edge.
    h.block(Rect::from_min_max(pos2(line - 3.0, top), pos2(line + 3.0, bottom)), 0.0, paper);
    h.block(Rect::from_min_max(pos2(line - 1.25, top), pos2(line + 1.25, bottom)), 0.0, ink);
    let hz = move |py: f32| 20.0 * 1000f32.powf(((field.bottom() - py) / field.height()).clamp(0.0, 1.0));
    let level = move |px: f32| FLOOR + ((px - side.left()) / side.width()).clamp(0.0, 1.0) * -FLOOR;
    // The limits are held in the gap between the two pictures.
    let gap = 0.5 * (field.right() + side.left());
    let at = |v: f32| v.clamp(field.top() + 8.0, field.bottom() - 8.0);
    h.handle(pos2(gap, at(y(high))), 6.0, None, Some((HIGH, &hz)));
    h.handle(pos2(gap, at(y(low))), 6.0, None, Some((LOW, &hz)));
    h.handle(pos2(line, 0.5 * (at(top) + at(bottom))), 10.0, Some((THRESH, &level)), None);

    let under = full.bottom() + 1.0;
    let ago = if live { "Earlier" } else { "" };
    h.ui.painter().text(pos2(field.left(), under), Align2::LEFT_BOTTOM, ago, font.clone(), faint);
    let share = if live { format!("{:.0} % of the spectrum passes", 100.0 * h.slot(0)) } else { "Play something: what passes turns dark".into() };
    h.note(pos2(field.right(), under), Align2::RIGHT_BOTTOM, share);
    let zero = if h.p(FOLLOW) < 0.5 { "loudest" } else { "0 dBFS" };
    h.ui.painter().text(pos2(side.left(), under), Align2::LEFT_BOTTOM, "-90", font.clone(), faint);
    h.ui.painter().text(pos2(side.right(), under), Align2::RIGHT_BOTTOM, zero, font, faint);
}

/// Newest columns from the history lanes, oldest first. `None` while one is being written.
fn columns(h: &Hero) -> Option<Vec<[f32; 512]>> {
    let lanes = |h: &Hero| -> [usize; 4] { std::array::from_fn(|k| h.sh.viz.history(k).total()) };
    for _ in 0..4 {
        let before = lanes(h);
        if before[0] == 0 {
            return None;
        }
        let data: Vec<[f32; 512]> = (0..4)
            .map(|k| {
                let mut d = [0.0; 512];
                h.sh.viz.history(k).latest(&mut d);
                d
            })
            .collect();
        if before == lanes(h) && before.iter().all(|n| *n == before[0] && n % 4 == 0) {
            return Some(data);
        }
    }
    None
}

fn spectrogram(h: &mut Hero, r: Rect, lanes: &[[f32; 512]]) {
    let (w, tall) = (r.width() / COLUMNS as f32, r.height() / ROWS as f32);
    // Flat tones: faint for what came in, strong for what went out.
    let tone = |cell: u32| {
        let (before, after) = (cell >> 3, cell & 7);
        if after >= 2 { [0.0, 0.0, 0.32, 0.46, 0.62, 0.78, 0.9, 1.0][after as usize] } else { [0.0, 0.0, 0.05, 0.08, 0.11, 0.14, 0.17, 0.2][before as usize] }
    };
    let mut mesh = egui::Mesh::default();
    for c in 0..COLUMNS {
        let left = r.left() + c as f32 * w;
        let cell = |k: usize| {
            let word = lanes[k / 16][c * 4 + (k % 16) / 4] as u32;
            word >> (6 * (3 - k % 4)) & 63
        };
        let mut start = 0;
        while start < ROWS {
            let t = tone(cell(start));
            let mut end = start + 1;
            while end < ROWS && tone(cell(end)) == t {
                end += 1;
            }
            if t > 0.0 {
                let area = Rect::from_min_max(pos2(left, r.bottom() - end as f32 * tall), pos2(left + w, r.bottom() - start as f32 * tall));
                mesh.add_colored_rect(area, h.th.ink_a(t));
            }
            start = end;
        }
    }
    h.ui.painter().add(egui::Shape::mesh(mesh));
}

