//! Two low waves and their sum, drawn from the moment of the hit.

use crate::dsp::{LEAD, SHOT};
use crate::*;
use ct_ui::egui::{Id, Sense};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, theme, vec2};

/// Milliseconds across the picture, before and after the hit.
const BEFORE: f32 = LEAD as f32 / 4.0;
const SPAN: f32 = SHOT as f32 / 4.0;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let kick = h.slot(slot::KICK) > -100.0;
    let plot = Rect::from_min_max(pos2(r.left(), r.top() + 22.0), pos2(r.right() - 196.0, r.bottom() - 34.0));
    waves(h, plot, kick);
    ruler(h, plot, kick);
    verdict(h, Rect::from_min_max(pos2(r.right() - 168.0, r.top()), r.max), kick);
}

fn waves(h: &mut Hero, r: Rect, kick: bool) {
    let back = h.th.field_lo;
    h.block(r, 3.0, back);
    let get = |h: &Hero, k: usize| -> Vec<f32> { (0..SHOT).map(|i| h.sh.viz.curve(k, i)).collect() };
    let (own, other, before) = (get(h, 0), get(h, 1), get(h, 2));
    let sum: Vec<f32> = own.iter().zip(&other).map(|(a, b)| a + b).collect();
    let top = own.iter().chain(&other).chain(&sum).chain(&before).fold(0.0f32, |a, x| a.max(x.abs()));
    let x = |ms: f32| r.left() + (ms + BEFORE) / SPAN * r.width();
    let mid = r.center().y;
    h.segment(pos2(r.left(), mid), pos2(r.right(), mid), 1.0, 0.3);
    for ms in [0.0, 10.0, 20.0, 30.0, 40.0, 50.0] {
        h.segment(pos2(x(ms), r.top()), pos2(x(ms), r.bottom()), 1.0, 0.12);
    }
    let words = if kick { ["pale: sidechain", "thin: this track", "thick: both"] } else { ["", "thin: before", "thick: after"] };
    h.title(pos2(r.left(), h.rect.top() - 3.0), Align2::LEFT_TOP, if kick { "Low end from the hit on" } else { "Low end of this track" });
    let mut at = r.right();
    for w in words.iter().rev().filter(|w| !w.is_empty()) {
        at = h.note(pos2(at, h.rect.top() - 1.0), Align2::RIGHT_TOP, *w).left() - 14.0;
    }
    if top < 1e-4 {
        h.note(pos2(r.center().x, mid - 6.0), Align2::CENTER_BOTTOM, "Play the bass here, with the kick on the sidechain");
        return;
    }
    let y = |v: f32| mid - v / top * r.height() * 0.47;
    let pts = |v: &[f32]| -> Vec<Pos2> { v.iter().enumerate().map(|(i, a)| pos2(r.left() + i as f32 / (SHOT - 1) as f32 * r.width(), y(*a))).collect() };
    if kick {
        let pale = h.th.field_hi;
        h.fill(&pts(&other), mid, pale);
        h.line_a(pts(&own), 1.5, 0.75);
        h.line(pts(&sum), 3.5);
    } else {
        h.line_a(pts(&before), 1.5, 0.6);
        h.line(pts(&own), 3.5);
    }
}

/// Delay on the same time scale as the waves, so that dragging the dot moves the thin wave by just
/// as much.
fn ruler(h: &mut Hero, r: Rect, kick: bool) {
    let y = r.bottom() + 11.0;
    let per_ms = r.width() / SPAN;
    let zero = r.left() + BEFORE * per_ms;
    let x = |ms: f32| zero + ms * per_ms;
    h.segment(pos2(zero, y), pos2(x(20.0), y), 2.0, 0.5);
    for ms in [0.0, 5.0, 10.0, 15.0, 20.0] {
        h.segment(pos2(x(ms), y - 4.0), pos2(x(ms), y + 4.0), 1.5, 0.5);
        let c = h.th.ink_a(0.8);
        h.ui.painter().text(pos2(x(ms), h.rect.bottom() + 3.0), Align2::CENTER_BOTTOM, format!("{ms:.0}"), theme::regular(11.0), c);
    }
    h.note(pos2(x(20.0) + 14.0, y), Align2::LEFT_CENTER, "ms delay: drag the dot");
    if kick && h.slot(slot::CONFIDENCE) >= 0.3 {
        // Where the dot should go.
        let bx = x(h.slot(slot::BEST_DELAY));
        let ink = h.th.ink;
        h.ui.painter().add(ct_ui::egui::Shape::convex_polygon(vec![pos2(bx, y - 3.0), pos2(bx - 5.0, y - 11.0), pos2(bx + 5.0, y - 11.0)], ink, ct_ui::egui::Stroke::NONE));
    }
    h.handle(pos2(x(h.p(DELAY)), y), 6.5, Some((DELAY, &|px| (px - zero) / per_ms)), None);
}

fn verdict(h: &mut Hero, r: Rect, kick: bool) {
    if !kick {
        h.note(r.min + vec2(0.0, -1.0), Align2::LEFT_TOP, "Low-end correlation");
        let c = h.slot(slot::LOW_CORRELATION);
        h.number(r.min + vec2(-1.0, 13.0), Align2::LEFT_TOP, 32.0, format!("{c:+.2}"));
        h.note(r.min + vec2(0.0, 52.0), Align2::LEFT_TOP, if c > 0.95 { "Centred" } else if c > 0.5 { "Some width in the bass" } else { "Bass will weaken in mono" });
        h.note(pos2(r.left(), r.top() + 88.0), Align2::LEFT_TOP, "No kick on the sidechain.");
        h.note(pos2(r.left(), r.top() + 104.0), Align2::LEFT_TOP, "Route one there to line up.");
        return;
    }
    let fit = h.slot(slot::FIT);
    h.note(r.min + vec2(0.0, -1.0), Align2::LEFT_TOP, "Together, the lows gain");
    h.number(r.min + vec2(-1.0, 13.0), Align2::LEFT_TOP, 32.0, format!("{fit:+.1} dB"));
    // -6 to +3 dB, with nothing gained in between.
    let bar = Rect::from_min_size(r.min + vec2(0.0, 58.0), vec2(r.width(), 8.0));
    let track = h.th.ink_a(0.14);
    h.block(bar, 2.0, track);
    let x = |d: f32| bar.left() + (d.clamp(-6.0, 3.0) + 6.0) / 9.0 * bar.width();
    let ink = h.th.ink;
    h.block(Rect::from_x_y_ranges(x(fit.min(0.0))..=x(fit.max(0.0)).max(x(fit.min(0.0)) + 2.0), bar.y_range()), 2.0, ink);
    h.segment(pos2(x(0.0), bar.top() - 3.0), pos2(x(0.0), bar.bottom() + 3.0), 1.5, 0.8);
    let word = match fit {
        f if f < -1.0 => "They cancel each other",
        f if f < 0.8 => "They ignore each other",
        f if f < 2.0 => "They partly add up",
        _ => "They pull together",
    };
    h.note(pos2(r.left(), bar.bottom() + 6.0), Align2::LEFT_TOP, word);

    let (best, flip, sure) = (h.slot(slot::BEST_DELAY), h.slot(slot::BEST_FLIP) > 0.5, h.slot(slot::CONFIDENCE) >= 0.3);
    let y = r.top() + 108.0;
    if !sure {
        h.note(pos2(r.left(), y), Align2::LEFT_TOP, "No single delay fits:");
        h.note(pos2(r.left(), y + 16.0), Align2::LEFT_TOP, "their pitches differ.");
        return;
    }
    h.note(pos2(r.left(), y), Align2::LEFT_TOP, format!("Best measured: {:+.1} dB", h.slot(slot::BEST_FIT)));
    let b = Rect::from_min_size(pos2(r.left(), y + 20.0), vec2(r.width(), 28.0));
    let done = (h.p(DELAY) - best).abs() < 0.15 && h.on(FLIP) == flip;
    let resp = h.ui.interact(b, Id::unique("use the best"), Sense::click());
    let text = if done { "In use".into() } else { format!("Use {best:.1} ms{}", if flip { ", flipped" } else { ", not flipped" }) };
    if done {
        let c = h.th.ink_a(0.14);
        h.block(b, 4.0, c);
        h.title(b.center(), Align2::CENTER_CENTER, text);
        return;
    }
    let c = if resp.hovered() { h.th.ink_a(0.85) } else { h.th.ink };
    h.block(b, 4.0, c);
    let pale = h.th.field_hi;
    h.ui.painter().text(b.center(), Align2::CENTER_CENTER, text, theme::bold(14.0), pale);
    if resp.clicked() {
        h.sh.checkpoint("Best alignment");
        h.sh.edit_plain(DELAY, best);
        h.sh.edit_plain(FLIP, flip as u8 as f32);
    }
}
