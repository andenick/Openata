//! The picture: a curtain hangs from the top of the spectrum and falls exactly where, and exactly
//! as far as, sound is being taken away. The thin line under it is as far as it may fall.

use crate::spot::{BANDS, Settings, band_hz};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

/// Room for 24 dB of curtain.
const DROP: f32 = 24.0;
/// Small reductions matter most, so they get more of the height.
const BEND: f32 = 0.65;

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    // Frequency labels under the field, the decibel scale of the curtain left of it.
    h.rect = Rect::from_min_max(full.min + vec2(30.0, 24.0), pos2(full.right(), full.bottom() - 17.0));
    let r = h.rect;
    let faint = h.th.ink_a(0.8);
    let font = ct_ui::theme::regular(11.0);
    for (hz, name) in [(20.0, "20"), (50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k"), (2e4, "20k")] {
        let x = h.x_freq(hz);
        h.segment(pos2(x, r.top()), pos2(x, r.bottom()), 1.0, 0.1);
        let side = if hz == 20.0 { Align2::LEFT_BOTTOM } else if hz == 2e4 { Align2::RIGHT_BOTTOM } else { Align2::CENTER_BOTTOM };
        h.ui.painter().text(pos2(x, full.bottom() + 1.0), side, name, font.clone(), faint);
    }
    // The curtain uses the upper two thirds, the sound stands on the floor.
    let reach = r.height() * 0.66;
    let hang = move |db: f32| r.top() + (db.clamp(0.0, DROP) / DROP).powf(BEND) * reach;
    for db in [0.0, 3.0, 6.0, 12.0, 24.0] {
        let y = hang(db);
        h.segment(pos2(r.left(), y), pos2(r.right(), y), 1.0, if db == 0.0 { 0.6 } else { 0.12 });
        let text = if db == 0.0 { "0".to_string() } else { format!("-{db:.0}") };
        h.ui.painter().text(pos2(r.left() - 7.0, y), Align2::RIGHT_CENTER, text, font.clone(), faint);
    }

    let viz = &h.sh.viz;
    let read = |c: usize| -> Vec<f32> { (0..BANDS).map(|b| viz.curve(c, b)).collect() };
    let (level, cut) = (read(0), read(1));
    let live = level.iter().any(|v| *v != 0.0);
    let x: Vec<f32> = (0..BANDS).map(|b| h.x_freq(band_hz(b))).collect();
    if live {
        // Tilted by 4.5 dB per octave, as the analysis hears it.
        let tilt = |b: usize| 4.5 * (band_hz(b) * 0.001).log2();
        let y = |b: usize, db: f32| r.bottom() - ((db + tilt(b) + 84.0) / 70.0).clamp(0.0, 1.0) * r.height() * 0.8;
        let before: Vec<Pos2> = (0..BANDS).map(|b| pos2(x[b], y(b, level[b]))).collect();
        let after: Vec<Pos2> = (0..BANDS).map(|b| pos2(x[b], y(b, level[b] - cut[b]))).collect();
        let (light, dark) = (h.th.ink_a(0.12), h.th.ink_a(0.2));
        h.fill(&before, r.bottom(), light);
        h.fill(&after, r.bottom(), dark);
        let curtain: Vec<Pos2> = (0..BANDS).map(|b| pos2(x[b], hang(cut[b]))).collect();
        let ink = h.th.ink;
        h.fill(&curtain, r.top(), ink);
    }

    // How far it may fall: the focus range and Depth.
    let set = Settings { depth: h.p(DEPTH), sharp: 0.0, select: 0.0, recovery: 100.0, focus: h.p(FOCUS), width: h.p(WIDTH) };
    let limit: Vec<Pos2> = (0..=240)
        .map(|k| {
            let x = r.left() + r.width() * k as f32 / 240.0;
            pos2(x, hang(set.depth * set.allowed(h.freq_x(x))))
        })
        .collect();
    h.line_a(limit, 2.0, 0.75);

    let freq = move |px: f32| 20.0 * 1000f32.powf(((px - r.left()) / r.width()).clamp(0.0, 1.0));
    let depth = move |py: f32| ((py - r.top()) / reach).clamp(0.0, 1.0).powf(1.0 / BEND) * DROP;
    let centre = pos2(h.x_freq(set.focus), hang(set.depth));
    // The two ends open and close the range evenly around its centre.
    let focus = set.focus;
    let width = move |px: f32| (freq(px) / focus).log2().abs() * 2.0;
    for (side, key) in [(-1.0f32, 0usize), (1.0, 1)] {
        let hz = focus * (side * 0.5 * set.width).exp2();
        if (24.0..17_000.0).contains(&hz) {
            let at = pos2(h.x_freq(hz), hang(set.depth * 0.5));
            end(h, at, key, &width);
        }
    }
    h.handle(centre, 11.0, Some((FOCUS, &freq)), Some((DEPTH, &depth)));

    // One line of words above the rail.
    let top = full.top() + 8.0;
    let left = if h.on(DELTA) { "Delta: you hear only what the curtain covers" } else { "" };
    if !left.is_empty() {
        h.title(pos2(full.left(), top), Align2::LEFT_CENTER, left);
    }
    let (most, at) = (h.slot(0), h.slot(1));
    if live && at > 0.0 {
        let place = if at >= 1000.0 { format!("{:.1} kHz", at / 1000.0) } else { format!("{at:.0} Hz") };
        let n = h.number(pos2(full.right(), top), Align2::RIGHT_CENTER, 18.0, format!("-{most:.1} dB"));
        h.note(pos2(n.left() - 10.0, top), Align2::RIGHT_CENTER, format!("Most at {place}"));
    } else if live {
        h.note(pos2(full.right(), top), Align2::RIGHT_CENTER, "Nothing stands out");
    }
    h.rect = full;
}

/// A small grip on one end of the range. Both ends drive the same width.
fn end(h: &mut Hero, at: Pos2, key: usize, width: &dyn Fn(f32) -> f32) {
    use ct_ui::egui::{CursorIcon, Id, Sense};
    let area = Rect::from_center_size(at, vec2(18.0, 34.0));
    let resp = h.ui.interact(area, Id::unique(("balm end", key)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
    if resp.hovered() || resp.dragged() {
        h.ctl.hover = Some(WIDTH);
    }
    if resp.drag_started() {
        h.sh.checkpoint(h.sh.specs[WIDTH].name);
        h.sh.begin(WIDTH);
    }
    if resp.dragged()
        && let Some(p) = resp.interact_pointer_pos()
    {
        h.sh.set_norm(WIDTH, h.sh.specs[WIDTH].to_norm(width(p.x)));
    }
    if resp.drag_stopped() {
        h.sh.end(WIDTH);
    }
    let ink = h.th.ink;
    let grow = if resp.hovered() || resp.dragged() { 2.0 } else { 0.0 };
    h.block(Rect::from_center_size(at, vec2(5.0 + grow, 20.0 + grow)), 2.5, ink);
}
