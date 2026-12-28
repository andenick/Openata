//! The pattern as it sounds, movement included: a pill per step, as high as its pitch, as long as
//! its gate, as thick as its accent. Draw on it.

use crate::engines::ENGINES;
use crate::punch::LOOPS;
use crate::seq::{STEPS, snap};
use crate::studio::REST;
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};
use egui_bits::*;

/// The few interaction types needed beyond what [`Hero`] offers.
mod egui_bits {
    pub use ct_ui::egui::{Id, Sense};
}

const LEFT: f32 = 50.0;
/// Named as in Live, where key 60 is C3.
const NOTES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const DRUMS: [&str; 12] = ["kick", "rim", "snare", "tight", "clap", "hat", "shake", "open", "bell", "low", "high", "zap"];

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let engine = &ENGINES[h.p(ENGINE) as usize % 8];
    let x0 = r.left() + LEFT;
    let w = (r.right() - x0) / STEPS as f32;
    let step = h.slot(0);
    let running = h.p(MODE) > 0.0;
    let length = h.p(LENGTH) as usize;

    // Heading: what the four knobs mean here, and what the hand is doing.
    let t = h.title(pos2(r.left(), r.top() - 2.0), Align2::LEFT_TOP, engine.name);
    h.note(pos2(t.right() + 14.0, r.top()), Align2::LEFT_TOP, format!("Shape: {}.  Motion: {}.", engine.shape, engine.motion));
    let (punch, weight) = (h.slot(1), h.slot(5).clamp(0.0, 1.0));
    let what = h.p(PRESS_TO) as usize;
    let name = ["Stutter", "Dive", "Half speed", "Crush", "Swell"][what.min(4)];
    let active = punch > 0.04;
    let text = match what {
        0 if active => format!("{name} {}", LOOPS[(h.slot(2) as usize).min(3)].1),
        _ => format!("Press: {name}"),
    };
    let tag = Rect::from_min_max(pos2(r.right() - 150.0, r.top() - 5.0), pos2(r.right(), r.top() + 17.0));
    let track = h.th.ink_a(0.12);
    h.block(tag, 4.0, track);
    // The lower edge fills from the left with the weight of the finger. A punch-in begins at the mark.
    let edge = |t: f32| tag.left() + 4.0 + (tag.width() - 8.0) * t;
    let foot = tag.bottom() - 3.0;
    let rest = if what == 4 { 0.0 } else { REST };
    if weight > 0.01 {
        h.segment(pos2(edge(0.0), foot), pos2(edge(weight.min(rest)), foot), 3.0, 0.45);
    }
    if weight > rest {
        h.segment(pos2(edge(rest), foot), pos2(edge(weight), foot), 3.0, 1.0);
    }
    if rest > 0.0 {
        h.segment(pos2(edge(rest), foot - 3.0), pos2(edge(rest), foot + 2.0), 1.5, 1.0);
    }
    if active {
        h.title(tag.center() - vec2(0.0, 2.0), Align2::CENTER_CENTER, text);
    } else {
        h.note(tag.center() - vec2(0.0, 2.0), Align2::CENTER_CENTER, text);
    }

    let roll = Rect::from_min_max(pos2(x0, r.top() + 28.0), pos2(r.right(), r.bottom() - 74.0));
    let gates = Rect::from_min_max(pos2(x0, roll.bottom() + 9.0), pos2(r.right(), roll.bottom() + 39.0));
    let accents = Rect::from_min_max(pos2(x0, gates.bottom() + 7.0), pos2(r.right(), gates.bottom() + 35.0));

    // Beats, and the part of the pattern that is not played.
    for k in 0..STEPS {
        let cell = Rect::from_min_max(pos2(x0 + k as f32 * w, roll.top()), pos2(x0 + (k + 1) as f32 * w, roll.bottom())).shrink2(vec2(2.0, 0.0));
        let now = running && step == k as f32;
        let c = if now {
            h.th.field_hi
        } else if k >= length {
            h.th.ink_a(0.0)
        } else {
            h.th.ink_a(if k / 4 % 2 == 0 { 0.1 } else { 0.055 })
        };
        h.block(cell, 3.0, c);
    }
    let y = |s: f32| roll.center().y - s / 12.0 * (roll.height() * 0.5 - 10.0);
    let kit = h.p(ENGINE) as usize == 7;
    // The middle line is the pad that is held, or drums by name whatever the pad.
    let key = h.slot(6) as usize;
    let middle = match (kit, running && step >= 0.0) {
        (true, _) => "kick".to_string(),
        (_, true) => format!("{}{}", NOTES[key % 12], key as i32 / 12 - 2),
        _ => "key".to_string(),
    };
    for (s, name) in [(12.0, "+12"), (0.0, middle.as_str()), (-12.0, "-12")] {
        if kit && s < 0.0 {
            // The drum names stand here.
            continue;
        }
        h.segment(pos2(x0, y(s)), pos2(r.right(), y(s)), 1.0, if s == 0.0 { 0.45 } else { 0.12 });
        h.note(pos2(r.left(), y(s)), Align2::LEFT_CENTER, name);
    }
    let scale = if kit { 0 } else { h.p(SCALE) as usize };
    // Movement can redraw the pattern while it plays: show the steps as they are now.
    let moving = !h.sh.movement().is_idle();
    for k in 0..STEPS {
        let now = |h: &Hero, i: usize| if moving { h.sh.specs[i].to_plain(h.sh.live(i)) } else { h.p(i) };
        let pitch = snap(now(h, PITCH_1 + k).round() as i32, scale) as f32;
        let (gate, accent) = (now(h, GATE_1 + k), now(h, ACCENT_1 + k));
        let left = x0 + k as f32 * w + 4.0;
        let c = pos2(left, y(pitch));
        let faint = if k >= length { 0.25 } else { 1.0 };
        if gate < 0.02 {
            h.ring(c + vec2(4.0, 0.0), 3.0, 1.5, 0.45 * faint);
            continue;
        }
        let tall = 7.0 + 15.0 * accent;
        if kit {
            let at = if pitch < -4.0 { pos2(c.x - 2.0 + w * 0.5 - 2.0, roll.top() + 3.0) } else { pos2(c.x - 2.0 + w * 0.5 - 2.0, roll.bottom() - 16.0) };
            h.note(at, Align2::CENTER_TOP, DRUMS[(pitch as i32).rem_euclid(12) as usize]);
        }
        let size = vec2((w - 7.0) * gate, tall).max(vec2(5.0, tall));
        let colour = h.th.ink_a(faint);
        h.block(Rect::from_min_size(c - vec2(0.0, tall * 0.5), size), (tall * 0.5).min(size.x * 0.5).min(6.0), colour);
        if running && step == k as f32 {
            h.ring(pos2(c.x + size.x * 0.5, c.y), tall * 0.5 + 8.0, 1.5, 0.8);
        }
    }
    paint(h, roll, w);
    let on = |k: usize| k < length;
    let active = (running && step >= 0.0).then_some(step as usize);
    h.steps(gates, GATE_1, STEPS, active, on);
    h.steps(accents, ACCENT_1, STEPS, active, on);
    h.note(pos2(r.left(), gates.center().y), Align2::LEFT_CENTER, "Gate");
    h.note(pos2(r.left(), accents.center().y), Align2::LEFT_CENTER, "Accent");
}

/// Drag across the roll to draw pitches. A click on a rest wakes it; a double click makes a rest.
fn paint(h: &mut Hero, roll: Rect, w: f32) {
    let resp = h.ui.interact(roll, Id::unique("roll"), Sense::click_and_drag());
    if resp.drag_started() || resp.clicked() {
        h.sh.checkpoint("Pattern");
    }
    let at = |p: Pos2| (((p.x - roll.left()) / w).max(0.0) as usize).min(STEPS - 1);
    if let Some(p) = resp.hover_pos() {
        h.ctl.hover = Some(PITCH_1 + at(p));
    }
    let Some(p) = resp.interact_pointer_pos() else { return };
    let k = at(p);
    let edit = |i: usize, v: f32| {
        h.sh.begin(i);
        h.sh.set_norm(i, h.sh.specs[i].to_norm(v));
        h.sh.end(i);
    };
    if resp.double_clicked() {
        edit(GATE_1 + k, 0.0);
    } else if resp.dragged() || resp.clicked() {
        let semis = (roll.center().y - p.y) / (roll.height() * 0.5 - 10.0) * 12.0;
        edit(PITCH_1 + k, semis.clamp(-12.0, 12.0).round());
        if h.p(GATE_1 + k) < 0.02 {
            edit(GATE_1 + k, 0.5);
        }
    }
}
