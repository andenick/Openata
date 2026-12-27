//! The original in the middle, its copies in orbit. Distance is lateness, height is pitch, left and
//! right are left and right.

use crate::*;
use ct_ui::theme::bold;
use ct_ui::{Align2, Hero, Pos2, pos2, vec2};

const NEAR_MS: f32 = 8.0;
const FAR_MS: f32 = 125.0;
/// Pitch at a steep climb.
const STEEP: f32 = 60.0;
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Share of the way to the outer ring.
fn distance(ms: f32) -> f32 {
    0.25 + 0.75 * (ms.max(NEAR_MS) / NEAR_MS).ln() / (FAR_MS / NEAR_MS).ln()
}
fn lateness(d: f32) -> f32 {
    NEAR_MS * ((d.max(0.25) - 0.25) / 0.75 * (FAR_MS / NEAR_MS).ln()).exp()
}
/// Angle above the horizon. Small detunings are spread out, since they are the ones in use.
fn elevation(cents: f32) -> f32 {
    1.25 * cents.signum() * (cents.abs() / STEEP).min(1.1).powf(0.6)
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let sun = pos2(full.left() + 282.0, full.center().y);
    let reach = vec2(276.0, 104.0);
    // Copies close to the middle hang above or below the original instead of beside it.
    let upright = |place: f32| smooth(1.0 - place.abs() / 0.25);
    let at = |ms: f32, rest: f32, cents: f32, place: f32| -> Pos2 {
        let (d, e, t) = (distance(ms), elevation(cents), upright(place));
        let beside = vec2(place * e.cos() * reach.x, -e.sin() * reach.y);
        let hanging = vec2(0.05 * (cents - rest) * reach.x / 9.0, if rest < 0.0 { reach.y } else { -reach.y });
        sun + (beside * (1.0 - t) + hanging * t) * d
    };

    for ms in [10.0f32, 20.0, 40.0, 80.0] {
        let d = distance(ms);
        let ring: Vec<Pos2> = (0..=90).map(|k| sun + vec2((k as f32 * 4f32.to_radians()).cos() * d * reach.x, (k as f32 * 4f32.to_radians()).sin() * d * reach.y)).collect();
        h.line_a(ring, 1.0, 0.25);
        let p = sun + vec2(0.5 * d * reach.x, 0.866 * d * reach.y);
        let field = h.th.field;
        h.ui.painter().rect_filled(ct_ui::Rect::from_center_size(p, vec2(38.0, 13.0)), 0.0, field);
        h.note(p, Align2::CENTER_CENTER, format!("{ms:.0} ms"));
    }
    h.segment(sun - vec2(reach.x, 0.0), sun + vec2(reach.x, 0.0), 1.0, 0.25);

    let voices = h.p(VOICES).round() as usize;
    let (detune, delay, width, lean) = (h.p(DETUNE), h.p(DELAY), h.p(WIDTH), h.p(LEAN) as usize);
    let wander = 2.0 * WANDER * h.p(DRIFT);
    let mix = h.p(MIX);
    let (dry, wet) = ((2.0 - 2.0 * mix).min(1.0), (2.0 * mix).min(1.0));
    let loud = |v: f32| ((20.0 * (v + 1e-5).log10() + 50.0) / 50.0).clamp(0.0, 1.0);

    // How far each copy may wander, then the copy itself.
    let mut dots = vec![];
    for k in 0..voices {
        let (ms, place) = (delay * LATE[k], place_of(k, voices, width));
        let rest = cents_of(k, detune, lean);
        let arc: Vec<Pos2> = (0..=16).map(|i| at(ms, rest, rest + wander * (i as f32 / 8.0 - 1.0), place)).collect();
        h.line_a(arc, 7.0, 0.3);
        dots.push((k, at(ms, rest, h.slot(k), place)));
    }
    let size = (9.0 + 12.0 * loud(h.slot(18)) * wet.sqrt()) / (voices as f32).powf(0.2);
    for (k, p) in dots.iter().rev() {
        h.segment(sun, *p, 1.5, 0.5);
        let r = if *k == 0 { size.max(13.0) } else { size };
        h.dot(*p, r, 1.0);
    }
    let sun_size = 12.0 + 12.0 * loud(h.slot(17)) * dry;
    let field = h.th.field;
    h.dot(sun, sun_size + 3.0, 1.0);
    if dry < 1.0 {
        // The original empties as Mix takes it away.
        h.ui.painter().circle_filled(sun, sun_size * (1.0 - dry).sqrt(), field);
    } else {
        h.ui.painter().text(sun, Align2::CENTER_CENTER, "Dry", bold(11.0), field);
    }

    // Dragging the first copy sets Delay and Detune.
    if let Some((_, p)) = dots.first().copied() {
        let place = place_of(0, voices, width);
        let e = elevation(cents_of(0, detune, lean));
        let d = distance(delay);
        if upright(place) > 0.5 {
            let ms_at = move |y: f32| lateness((y - sun.y).abs() / reach.y);
            h.handle(p, 9.0, None, Some((DELAY, &ms_at)));
        } else {
            let ms_at = move |x: f32| lateness((x - sun.x) / (place * e.cos() * reach.x));
            let up = if lean == 1 { -1.0 } else { 1.0 };
            let cents_at = move |y: f32| STEEP * ((up * (sun.y - y) / (d * reach.y)).clamp(0.0, 0.9).asin() / 1.25).powf(1.0 / 0.6);
            h.handle(p, 9.0, Some((DELAY, &ms_at)), Some((DETUNE, &cents_at)));
        }
    }

    let left = full.right() - 146.0;
    let far = h.slot(19);
    h.title(pos2(left, full.top()), Align2::LEFT_TOP, "Furthest copy");
    h.number(pos2(left, full.top() + 19.0), Align2::LEFT_TOP, 24.0, format!("{far:.0} ct"));
    let word = match far {
        v if v < 3.0 => "In tune",
        v if v < 14.0 => "Thickens",
        v if v < 28.0 => "Shimmers",
        _ => "Out of tune",
    };
    h.note(pos2(left, full.top() + 50.0), Align2::LEFT_TOP, word);
    let loss = (-h.slot(16)).max(0.0);
    let t = full.top() + 104.0;
    h.title(pos2(left, t), Align2::LEFT_TOP, "Lost in mono");
    h.number(pos2(left, t + 19.0), Align2::LEFT_TOP, 24.0, format!("{loss:.1} dB"));
    let word = match loss {
        _ if h.p(PROOF) > 0.5 => "Only the copies",
        v if v < 1.0 => "Safe",
        v if v < 3.0 => "Slightly thinner",
        v if v < 6.0 => "Clearly weaker",
        _ => "Falls apart",
    };
    h.note(pos2(left, t + 50.0), Align2::LEFT_TOP, word);
}
