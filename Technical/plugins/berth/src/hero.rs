//! The picture: the sidechain as a tinted shape, the sound as a line, and solid ink where the
//! sound has stepped back to let the sidechain in.

use crate::bands::{BANDS, band_hz};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

const LO: f32 = -80.0;
const HI: f32 = -14.0;

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    h.rect = Rect::from_min_max(full.min + vec2(30.0, 26.0), pos2(full.right(), full.bottom() - 17.0));
    let r = h.rect;
    let faint = h.th.ink_a(0.8);
    let font = ct_ui::theme::regular(11.0);
    for (hz, name) in [(20.0, "20"), (50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k"), (2e4, "20k")] {
        let x = h.x_freq(hz);
        h.segment(pos2(x, r.top()), pos2(x, r.bottom()), 1.0, 0.1);
        let side = if hz == 20.0 { Align2::LEFT_BOTTOM } else if hz == 2e4 { Align2::RIGHT_BOTTOM } else { Align2::CENTER_BOTTOM };
        h.ui.painter().text(pos2(x, full.bottom() + 1.0), side, name, font.clone(), faint);
    }
    for db in [-20.0, -40.0, -60.0, -80.0] {
        let y = h.y_db(db, LO, HI);
        h.segment(pos2(r.left(), y), pos2(r.right(), y), 1.0, 0.1);
        h.ui.painter().text(pos2(r.left() - 7.0, y), Align2::RIGHT_CENTER, format!("{db:.0}"), font.clone(), faint);
    }

    let read = |h: &Hero, c: usize| -> Vec<f32> { (0..BANDS).map(|b| h.sh.viz.curve(c, b)).collect() };
    let (main, key, cut) = (read(h, 0), read(h, 1), read(h, 2));
    let live = main.iter().any(|v| *v != 0.0);
    let keyed = live && h.slot(4) > -90.0;
    let points = |h: &Hero, f: &dyn Fn(usize) -> f32| -> Vec<Pos2> {
        (0..BANDS).map(|b| pos2(h.x_freq(band_hz(b)), h.y_db(f(b), LO, HI).clamp(r.top(), r.bottom()))).collect()
    };
    let ink = h.th.ink;
    if keyed {
        let shape = points(h, &|b| key[b]);
        let tint = h.th.ink_a(0.2);
        h.fill(&shape, r.bottom(), tint);
    }
    if live {
        let (before, after) = (points(h, &|b| main[b]), points(h, &|b| main[b] - cut[b]));
        // One mesh, so that no seams show between the slices.
        let mut mesh = ct_ui::egui::Mesh::default();
        for (a, b) in before.windows(2).zip(after.windows(2)) {
            if b[0].y - a[0].y > 0.4 || b[1].y - a[1].y > 0.4 {
                let n = mesh.vertices.len() as u32;
                for p in [a[0], a[1], b[1], b[0]] {
                    mesh.colored_vertex(p, ink);
                }
                mesh.add_triangle(n, n + 1, n + 2);
                mesh.add_triangle(n, n + 2, n + 3);
            }
        }
        h.ui.painter().add(ct_ui::egui::Shape::mesh(mesh));
        visible(h, &after, 2.5);
    }

    // The threshold, from limit to limit.
    let reference = if h.p(FOLLOW) > 0.5 || !keyed { 0.0 } else { h.slot(3) };
    let line = h.y_db(reference + h.p(THRESH), LO, HI).clamp(r.top() + 2.0, r.bottom() - 2.0);
    let (xl, xh) = (h.x_freq(h.p(LOW)), h.x_freq(h.p(HIGH)));
    h.segment(pos2(xl.min(xh), line), pos2(xl.max(xh), line), 2.0, 1.0);
    for (at, moved) in [(xl, h.p(LOW) > 20.5), (xh, h.p(HIGH) < 19_500.0)] {
        if moved {
            h.segment(pos2(at, r.top()), pos2(at, r.bottom()), 1.5, 0.8);
        }
    }
    let freq = move |px: f32| 20.0 * 1000f32.powf(((px - r.left()) / r.width()).clamp(0.0, 1.0));
    let level = move |py: f32| HI + (py - r.top()) / r.height() * (LO - HI) - reference;
    let hold = |x: f32| x.clamp(r.left() + 7.0, r.right() - 7.0);
    h.handle(pos2(hold(xl), line), 6.0, Some((LOW, &freq)), None);
    h.handle(pos2(hold(xh), line), 6.0, Some((HIGH, &freq)), None);
    h.handle(pos2(0.5 * (xl + xh), line), 10.0, None, Some((THRESH, &level)));

    // Words above the field.
    let top = full.top() + 8.0;
    if live && !keyed {
        h.title(pos2(full.left(), top), Align2::LEFT_CENTER, "No sidechain yet. Route the track that needs room to this one.");
    } else {
        let mut x = full.left();
        for (k, name) in ["Sidechain", "Sound", "Steps back"].into_iter().enumerate() {
            let swatch = Rect::from_center_size(pos2(x + 8.0, top), vec2(16.0, 10.0));
            match k {
                0 => { let t = h.th.ink_a(0.25); h.block(swatch, 0.0, t) }
                1 => h.segment(swatch.left_center(), swatch.right_center(), 2.5, 1.0),
                _ => h.block(swatch, 0.0, ink),
            }
            x = h.note(pos2(x + 22.0, top), Align2::LEFT_CENTER, name).right() + 18.0;
        }
    }
    let at = h.slot(1);
    if keyed && at > 0.0 {
        let place = if at >= 1000.0 { format!("{:.1} kHz", at / 1000.0) } else { format!("{at:.0} Hz") };
        let n = h.number(pos2(full.right(), top), Align2::RIGHT_CENTER, 18.0, format!("-{:.1} dB", h.slot(0)));
        h.note(pos2(n.left() - 10.0, top), Align2::RIGHT_CENTER, format!("Most at {place}"));
    }
    h.rect = full;
}

/// A curve that ends where it leaves the scale, instead of crawling along the edge.
fn visible(h: &mut Hero, pts: &[Pos2], width: f32) {
    let floor = h.rect.bottom() - 0.5;
    for part in pts.split(|p| p.y >= floor).filter(|p| p.len() > 1) {
        h.line(part.to_vec(), width);
    }
}
