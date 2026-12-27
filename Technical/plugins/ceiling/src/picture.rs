//! Left: the last four seconds pressed against the ceiling, with the gain drawn as a line hanging
//! from it. Right: a loudness scale with the reading and a target to drag.

use crate::*;
use ct_ui::egui::{Id, Sense, Stroke, StrokeKind};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, theme, vec2};

/// Levels shown around the ceiling, in dB.
const OVER: f32 = 10.0;
/// Loudness scale.
const QUIET: f32 = -30.0;
const LOUD: f32 = -3.0;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let land = Rect::from_min_max(r.min, pos2(r.right() - 306.0, r.bottom() - 18.0));
    let y = |db: f32| land.top() + (OVER - db.clamp(-UNDER, OVER)) / (OVER + UNDER) * land.height();
    let lid = y(0.0);

    // Peaks before (pale, may stick out), after (solid, may not) and gain, all in dB.
    let live = h.slot(5) >= 1.0;
    let top = UNDER + OVER;
    let (before, after, gain) = if live {
        (h.history(land, 0, 0.0, top), h.history(land, 1, 0.0, top), h.history(land, 2, -UNDER, OVER))
    } else {
        example(h, land, &y)
    };
    let (pale, solid) = (h.th.ink_a(0.24), h.th.ink_a(0.82));
    let lo = h.th.field_lo;
    h.block(Rect::from_min_max(pos2(land.left(), lid), land.max), 0.0, lo);
    h.fill(&before, land.bottom(), pale);
    h.fill(&after, land.bottom(), solid);
    let light = h.th.field_hi;
    h.ui.painter().add(ct_ui::egui::Shape::line(gain, Stroke::new(2.5, light)));
    h.segment(pos2(land.left(), lid), pos2(land.right(), lid), 3.0, 1.0);
    let ceiling = h.p(CEILING);
    let what = if live { "last 4 seconds" } else { "example, nothing played yet" };
    h.note(pos2(land.left(), r.bottom() + 2.0), Align2::LEFT_BOTTOM, format!("Ceiling at {ceiling:.1} dB, {what}. The hanging line is the gain."));

    // The numbers.
    let left = land.right() + 22.0;
    let whole = h.slot(2);
    let peak = h.slot(1);
    let has = live && whole > -70.0;
    let rows = [
        ("Turned down", format!("{:.1} dB", h.slot(0).abs())),
        ("True peak", if has { format!("{peak:.1} dB") } else { "--".into() }),
        ("Loudness", if has { format!("{whole:.1}") } else { "--".into() }),
    ];
    for (k, (name, value)) in rows.into_iter().enumerate() {
        let y = r.top() + k as f32 * 68.0;
        h.title(pos2(left, y), Align2::LEFT_TOP, name);
        h.number(pos2(left, y + 18.0), Align2::LEFT_TOP, 24.0, value);
    }

    // Loudness scale.
    let scale = Rect::from_min_max(pos2(r.right() - 116.0, r.top() + 8.0), pos2(r.right() - 100.0, r.bottom() - 40.0));
    let sy = |lufs: f32| scale.bottom() - ((lufs - QUIET) / (LOUD - QUIET)).clamp(0.0, 1.0) * scale.height();
    let track = h.th.ink_a(0.14);
    h.block(scale, 2.0, track);
    let now = if live { h.slot(3) } else { QUIET };
    let ink = h.th.ink_a(0.45);
    h.block(Rect::from_min_max(pos2(scale.left(), sy(now)), scale.max), 2.0, ink);
    if has {
        h.segment(pos2(scale.left() - 5.0, sy(whole)), pos2(scale.right() + 5.0, sy(whole)), 4.0, 1.0);
    }
    let target = h.p(TARGET);
    let to = |py: f32| QUIET + (scale.bottom() - py) / scale.height() * (LOUD - QUIET);
    h.segment(pos2(scale.right(), sy(target)), pos2(scale.right() + 16.0, sy(target)), 1.5, 1.0);
    h.handle(pos2(scale.right() + 24.0, sy(target)), 7.0, None, Some((TARGET, &to)));
    h.note(pos2(scale.right() + 38.0, sy(target) - 7.0), Align2::LEFT_CENTER, "Target");
    h.note(pos2(scale.right() + 38.0, sy(target) + 7.0), Align2::LEFT_CENTER, format!("{target:.1}"));

    // One click does the sum.
    let b = Rect::from_min_max(pos2(r.right() - 122.0, r.bottom() - 26.0), r.max);
    let drive = h.p(DRIVE);
    let next = (drive + h.slot(4)).clamp(0.0, 24.0);
    let useful = has && (next - drive).abs() >= 0.2;
    let resp = h.ui.interact(b, Id::unique("set drive"), if useful { Sense::click() } else { Sense::hover() });
    if useful && resp.clicked() {
        h.sh.checkpoint("Drive to target");
        h.sh.edit_plain(DRIVE, next);
    }
    if useful {
        let ink = h.th.ink;
        let (fill, text) = if resp.hovered() { (h.th.field_hi, ink) } else { (ink, h.th.field_hi) };
        h.ui.painter().rect(b, 4.0, fill, Stroke::new(1.0, ink), StrokeKind::Inside);
        h.ui.painter().text(b.center(), Align2::CENTER_CENTER, format!("Drive {:+.1} dB", next - drive), theme::bold(13.0), text);
    } else {
        let text = match (has, h.slot(4)) {
            (false, _) => "Play to measure",
            (_, d) if d.abs() < 0.5 => "On target",
            (_, d) if d < 0.0 => "Already louder",
            _ => "Out of reach",
        };
        h.note(b.center() + vec2(0.0, 0.0), Align2::CENTER_CENTER, text);
    }
}

/// Eight falling hits at the current settings, worked out in dB, for when nothing has played.
fn example(h: &Hero, land: Rect, y: &dyn Fn(f32) -> f32) -> (Vec<Pos2>, Vec<Pos2>, Vec<Pos2>) {
    let (n, step_ms) = (512, SPAN_S * 1000.0 / 512.0);
    let push = h.p(DRIVE) - 3.0 - h.p(CEILING);
    let keep = 1.0 - h.p(CLIP);
    let back = 1.0 - (-step_ms / h.p(RELEASE)).exp();
    let mut g = 0.0f32;
    let mut out = (vec![], vec![], vec![]);
    for k in 0..n {
        let x = land.left() + k as f32 / (n - 1) as f32 * land.width();
        let beat = k as f32 * 8.0 / n as f32;
        let level = push - 20.0 * beat.fract() - if beat as usize % 2 == 1 { 3.0 } else { 0.0 };
        let need = -level.max(0.0) * keep;
        g = if need < g { need } else { g + back * (need - g) };
        out.0.push(pos2(x, y(level)));
        out.1.push(pos2(x, y((level + g).min(0.0))));
        out.2.push(pos2(x, y(g)));
    }
    out
}
