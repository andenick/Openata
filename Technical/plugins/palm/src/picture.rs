//! Two skins from above, their overtones between them, and the velocities that choose the stroke.

use crate::*;
use ct_ui::{Align2, Hero, Pos2, pos2, vec2};
use std::sync::LazyLock;

static SHAPES: LazyLock<Shapes> = LazyLock::new(Shapes::new);
const RINGS: usize = 9;

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let size = (full.height() - 18.0) * 0.5;
    let centres = [pos2(full.left() + size, full.top() + size), pos2(full.right() - size, full.top() + size)];
    let place = h.p(PLACE);
    let kind = h.slot(KIND) as usize % 4;
    let ringing = [0, 1].map(|d| (0..12).any(|k| h.slot(d * SEEN + k).abs() > 0.004));

    for (d, c) in centres.into_iter().enumerate() {
        // At rest the skins show the dent of an open stroke at Place; ringing, their real shape.
        let mut amp = [0.0f32; 12];
        for (k, a) in amp.iter_mut().enumerate() {
            *a = if ringing[d] { 0.9 * h.slot(d * SEEN + k) } else { 0.13 * SHAPES.hit(k, place, 0.1) };
        }
        h.ring(c, size - 1.5, 3.0, 1.0);
        for ring in 0..RINGS {
            let r = ring as f32 / RINGS as f32;
            let count = (ring * 6).max(1);
            let heights: [f32; 12] = std::array::from_fn(|k| amp[k] * SHAPES.at(k, r));
            for i in 0..count {
                // Struck from below, where the player sits.
                let turn = i as f32 / count as f32;
                let a = turn * std::f32::consts::TAU;
                let up: f32 = heights.iter().enumerate().map(|(k, v)| v * (SKIN[k].0 as f32 * a).cos()).sum();
                let p = c + vec2(a.sin(), a.cos()) * r * (size - 6.0);
                let up = up.clamp(-1.0, 1.0);
                h.dot(p, 2.4 + if up > 0.0 { 3.4 * up } else { 1.6 * up }, if up > 0.0 { 0.45 + 0.55 * up } else { 0.45 + 0.25 * up });
            }
        }
    }
    let foot = full.bottom() + 4.0;
    let names = if h.p(LAYOUT) > 0.5 { ["Low drum".to_string(), "High drum".to_string()] } else { [format!("Below {}", key_name(h.p(SPLIT) as i32)), format!("From {}", key_name(h.p(SPLIT) as i32))] };
    for (c, n) in centres.iter().zip(names) {
        h.note(pos2(c.x, foot), Align2::CENTER_BOTTOM, n);
    }
    for c in centres.into_iter().take(1) {
        let at = |y: f32| (y - c.y) / (size - 6.0);
        h.handle(pos2(c.x, c.y + place * (size - 6.0)), 7.0, None, Some((PLACE, &at)));
    }

    // Overtones: how high against the note, and how long they ring.
    let (x0, x1) = (full.left() + 2.0 * size + 44.0, full.right() - 2.0 * size - 36.0);
    let (top, base) = (full.top() + 24.0, full.top() + 118.0);
    let x_of = |q: f32| x0 + (q - 1.0) / 6.0 * (x1 - x0);
    let (skin, ring) = (h.p(TUNED), h.p(RING));
    let y_of = |t: f32| base - ((t / 0.12).log2() / 4.5).clamp(0.03, 1.0) * (base - top);
    h.segment(pos2(x0 - 8.0, base), pos2(x1 + 8.0, base), 1.0, 0.5);
    h.note(pos2(x0 - 8.0, full.top() - 4.0), Align2::LEFT_TOP, "Overtones, and how long they ring");
    for q in 1..=7 {
        h.segment(pos2(x_of(q as f32), base), pos2(x_of(q as f32), base + 5.0), 1.5, 0.7);
        h.note(pos2(x_of(q as f32), base + 6.0), Align2::CENTER_TOP, q);
    }
    for k in 0..12 {
        let x = x_of(ratio(k, skin));
        let strength = SHAPES.hit(k, place, 0.1).abs().min(1.0);
        let live = (0..2).fold(0.0f32, |a, d| a.max(h.slot(d * SEEN + k).abs()));
        h.segment(pos2(x, base), pos2(x, y_of(ring * ring_of(k, skin))), 3.0 + 9.0 * live.min(1.0), 0.3 + 0.7 * strength);
    }
    // The second overtone travels from 1.59 to 2 and shows the way.
    let tip: Pos2 = pos2(x_of(ratio(1, skin)), y_of(ring * ring_of(1, skin)));
    let plain = ratio(1, 0.0);
    let to_skin = |x: f32| ((1.0 + 6.0 * (x - x0) / (x1 - x0)) / plain).ln() / (2.0 / plain).ln();
    let to_ring = |y: f32| 0.12 * ((base - y) / (base - top) * 4.5).exp2() / ring_of(1, skin);
    h.handle(tip, 7.0, Some((TUNED, &to_skin)), Some((RING, &to_ring)));

    // Velocity from left to right, and the stroke it plays.
    let y = full.top() + 184.0;
    let vx = |v: f32| x0 - 8.0 + v * (x1 - x0 + 16.0);
    let to_v = |x: f32| (x - x0 + 8.0) / (x1 - x0 + 16.0);
    let (mute, slap) = (h.p(MUTE_BELOW), h.p(SLAP_FROM));
    let fixed = h.p(STROKE) as usize;
    let live = ringing[0] || ringing[1];
    for (a, b, name, k) in [(0.0, mute, "Mute", MUTE), (mute, slap, "Open", OPEN), (slap, 1.0, "Slap", CRACK)] {
        let now = if fixed > 0 { fixed - 1 == k } else { live && kind == k };
        let width = if now { 12.0 } else { 5.0 };
        let alpha = if fixed > 0 && fixed - 1 != k { 0.15 } else { [0.4, 0.65, 1.0][[MUTE, OPEN, CRACK].iter().position(|s| *s == k).unwrap_or(0)] };
        if b > a {
            h.segment(pos2(vx(a), y), pos2(vx(b), y), width, alpha);
        }
        if vx(b) - vx(a) > 34.0 {
            h.note(pos2(0.5 * (vx(a) + vx(b)), y + 12.0), Align2::CENTER_TOP, name);
        }
    }
    h.handle(pos2(vx(mute), y), 7.0, Some((MUTE_BELOW, &to_v)), None);
    h.handle(pos2(vx(slap), y), 7.0, Some((SLAP_FROM, &to_v)), None);
    let say = if fixed == 1 || (fixed == 0 && live && kind == BASS) { "Bass stroke" } else { "Stroke, from soft to hard" };
    h.note(pos2(x0 - 8.0, y - 13.0), Align2::LEFT_BOTTOM, say);
}

fn key_name(k: i32) -> String {
    let n = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][k.rem_euclid(12) as usize];
    // Live's octaves: middle C is C3.
    format!("{n}{}", k / 12 - 2)
}
