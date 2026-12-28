use super::*;
use ct_dsp::util::hz_to_midi;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

const NOTES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

pub fn hero(h: &mut Hero) {
    let r = Rect::from_min_max(h.rect.min + vec2(30.0, 2.0), h.rect.max - vec2(8.0, 2.0));
    let keys: Vec<f32> = (0..HALO).map(|i| halo_key(h.p(SCALE) as usize, h.p(ROOT) as usize, 36 + 12 * h.p(LOW) as i32, i)).collect();
    let mut sorted = keys.clone();
    sorted.sort_by(f32::total_cmp);
    let (low, high) = (sorted[0], sorted[HALO - 1]);
    // Low strings at the bottom. Played notes sit between their neighbours in the scale.
    let step = r.height() / HALO as f32;
    let row = |key: f32| {
        let k = sorted.iter().filter(|s| **s <= key).count();
        let at = if k == 0 { -0.45 } else if k == HALO { HALO as f32 - 1.0 + if key > high { 0.45 } else { 0.0 } } else { (k - 1) as f32 + (key - sorted[k - 1]) / (sorted[k] - sorted[k - 1]).max(0.1) };
        r.bottom() - (at + 0.5) * step
    };
    // The movable bridge of each string: a shorter free length for a higher note.
    let bridge = |key: f32| r.left() + 120.0 + ((key - low) / (high - low).max(1.0)).clamp(-0.1, 1.1) * 210.0;
    let (from, to) = (r.left(), r.right());
    let ink = h.th.ink;

    for (i, key) in keys.iter().enumerate() {
        let (y, x) = (row(*key), bridge(*key));
        h.segment(pos2(from, y), pos2(to, y), 1.0, 0.45);
        let swing = (h.sh.viz.curve(0, i).max(0.0).sqrt() * 7.5).min(0.48 * step);
        if swing > 0.2 {
            lens(h, x, to, y, swing, 0.55);
        }
        h.block(Rect::from_center_size(pos2(x, y), vec2(4.0, step * 0.72)), 1.0, ink);
        let name = NOTES[(*key as i32).rem_euclid(12) as usize];
        h.ui.painter().text(pos2(h.rect.left(), y), Align2::LEFT_CENTER, name, ct_ui::theme::regular(11.0), ink);
    }

    // Played strings.
    for v in 0..VOICES {
        let loud = h.sh.viz.curve(1, v);
        if loud < 0.002 {
            continue;
        }
        let bent = h.sh.viz.curve(3, v);
        let key = hz_to_midi(h.sh.viz.curve(2, v)) - bent;
        let (y, x) = (row(key), bridge(key));
        // The hand behind the bridge pushes the string down, or lifts it.
        let hand = pos2(from + 0.55 * (x - from), y + (bent * 7.0).clamp(-18.0, 18.0));
        h.line(vec![pos2(from, y), hand, pos2(x, y), pos2(to, y)], 2.0);
        if bent.abs() > 0.05 {
            h.dot(hand, 5.0, 1.0);
        }
        lens(h, x, to, y, (loud.sqrt() * 13.0).min(1.1 * step), 0.9);
        h.block(Rect::from_center_size(pos2(x, y), vec2(6.0, step * 1.1)), 1.0, ink);
    }

    // Where the pick meets the strings: the same share of every string's length.
    let place = h.p(PLACE);
    let pick = |key: f32, place: f32| to - place * (to - bridge(key));
    let line: Vec<Pos2> = [low, high].map(|k| pos2(pick(k, place), row(k))).to_vec();
    let mid = 0.5 * (low + high);
    let at = pos2(0.5 * (line[0].x + line[1].x), 0.5 * (line[0].y + line[1].y));
    h.line_a(line, 2.0, 1.0);
    h.handle(at, 8.0, Some((PLACE, &|x| (to - x) / (to - bridge(mid)))), None);
}

/// The space a string swings through between two points, pointed at both ends.
fn lens(h: &mut Hero, a: f32, b: f32, y: f32, swing: f32, alpha: f32) {
    let c = h.th.ink_a(alpha);
    for sign in [-1.0, 1.0] {
        let edge: Vec<Pos2> = (0..=48).map(|k| k as f32 / 48.0).map(|u| pos2(a + u * (b - a), y + sign * swing * (std::f32::consts::PI * u).sin())).collect();
        h.fill(&edge, y, c);
        // Filled meshes have hard edges; a line on top smooths them.
        h.line_a(edge, 1.0, alpha);
    }
}
