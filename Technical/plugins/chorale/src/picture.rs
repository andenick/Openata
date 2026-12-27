use crate::harmony::{Harmony, PARALLEL, choice, name, steps};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2};

/// A melody to look at while nothing is sung, as scale steps and lengths.
const EXAMPLE: [(i32, f32); 8] = [(0, 1.0), (1, 1.0), (2, 2.0), (4, 1.0), (3, 1.0), (2, 1.5), (1, 0.5), (0, 2.0)];
/// Remembered between frames: middle of the view, its height in semitones, the last lead note.
const MIDDLE: usize = 0;
const HEIGHT: usize = 1;
const LEAD: usize = 2;

/// Splits a history into stretches where something was sung.
fn stretches(v: &[f32], mut each: impl FnMut(usize, &[f32])) {
    let mut from = 0;
    for part in v.split(|x| *x <= 0.0) {
        if part.len() > 1 {
            each(from, part);
        }
        from += part.len() + 1;
    }
}

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let field = Rect::from_min_max(pos2(r.left() + 30.0, r.top() - 6.0), pos2(r.right() - 92.0, r.bottom() + 6.0));
    let harmony = Harmony { key: h.p(KEY) as i32, scale: h.p(SCALE) as usize };
    let picks = [VOICE1, VOICE2, VOICE3].map(|i| steps(h.p(i) as usize));
    let sung: Vec<Vec<f32>> = (0..4)
        .map(|k| {
            let mut v = vec![0.0; 512];
            h.sh.viz.history(k).latest(&mut v);
            v
        })
        .collect();
    // Too little to go by, silence or chords: show what the settings would do to a melody.
    let silent = sung[0].iter().filter(|x| **x > 0.0).count() < 40;

    // Where the lead is now, or was last.
    let none = vec![0.0; 512];
    let sung = if silent { vec![none; 4] } else { sung };
    if let Some(p) = sung[0].iter().rev().find(|x| **x > 0.0) {
        h.mem.store[LEAD] = *p;
    } else if h.mem.store[LEAD] == 0.0 {
        h.mem.store[LEAD] = 60.0 + harmony.key as f32;
    }
    let lead = if silent { 60.0 + harmony.key as f32 } else { h.mem.store[LEAD] };
    let at = harmony.lead(lead, i32::MIN / 2);
    let answers = picks.map(|s| s.map(|s| harmony.pair(at, s).1 as f32));

    // Keep everything in view, but move the view slowly.
    let (mut lo, mut hi) = (lead, lead);
    for v in answers.iter().flatten() {
        (lo, hi) = (lo.min(*v), hi.max(*v));
    }
    if silent {
        for s in picks.iter().flatten().chain([&0]) {
            for (e, _) in EXAMPLE {
                let v = harmony.pair(if harmony.scale == PARALLEL { at + [0, 2, 4, 5, 7][e as usize] } else { at + e }, *s).1 as f32;
                (lo, hi) = (lo.min(v), hi.max(v));
            }
        }
    }
    for v in sung.iter().flatten().filter(|v| **v > 0.0) {
        (lo, hi) = (lo.min(*v), hi.max(*v));
    }
    let (middle, height) = (0.5 * (lo + hi), (hi - lo + if silent { 8.0 } else { 5.0 }).clamp(17.0, 60.0));
    let blend = if h.mem.store[HEIGHT] == 0.0 { 1.0 } else { 0.12 };
    h.mem.store[MIDDLE] += blend * (middle - h.mem.store[MIDDLE]);
    h.mem.store[HEIGHT] += blend * (height - h.mem.store[HEIGHT]);
    let (middle, height) = (h.mem.store[MIDDLE], h.mem.store[HEIGHT]);
    let y = move |note: f32| field.center().y - (note - middle) / height * field.height();

    // The staff: one line for every note the scale allows, the key note strongest.
    for n in (middle - 0.5 * height).ceil() as i32..=(middle + 0.5 * height).floor() as i32 {
        let above = (n - harmony.key).rem_euclid(12);
        let allowed = harmony.scale == PARALLEL || harmony.note(harmony.nearest(n as f32)) == n;
        let (y, home) = (y(n as f32), above == 0 && harmony.scale != PARALLEL);
        if home {
            h.segment(pos2(field.left(), y), pos2(field.right(), y), 1.5, 0.75);
        } else if allowed {
            let faint = if harmony.scale == PARALLEL { 0.12 } else { 0.24 };
            h.segment(pos2(field.left(), y), pos2(field.right(), y), 1.0, faint);
        }
        if home || harmony.scale == PARALLEL && n.rem_euclid(12) == 0 || above == 7 && harmony.scale != PARALLEL {
            h.note(pos2(r.left(), y), Align2::LEFT_CENTER, name(n));
        }
    }

    if silent {
        let total: f32 = EXAMPLE.iter().map(|e| e.1).sum();
        let mut x = field.left() + 6.0;
        for (step, len) in EXAMPLE {
            let end = x + len / total * (field.width() - 12.0);
            let from = if harmony.scale == PARALLEL { at + [0, 2, 4, 5, 7][step as usize] } else { at + step };
            for (k, s) in [Some(0)].iter().chain(&picks).enumerate().filter_map(|(k, s)| s.map(|s| (k, s))) {
                let y = y(harmony.pair(from, s).1 as f32);
                h.segment(pos2(x, y), pos2(end - 5.0, y), if k == 0 { 7.0 } else { 3.0 }, if k == 0 { 0.5 } else { 0.7 });
            }
            x = end;
        }
        let at = pos2(field.left() + 8.0, field.bottom() - 13.0);
        let paper = h.th.field;
        h.block(Rect::from_min_max(at - ct_ui::vec2(5.0, 9.0), at + ct_ui::vec2(222.0, 9.0)), 0.0, paper);
        h.note(at, Align2::LEFT_CENTER, "Example. Sing or play one note at a time.");
    } else {
        for (k, v) in sung.iter().enumerate().rev() {
            stretches(v, |from, part| {
                let pts: Vec<Pos2> = part.iter().enumerate().map(|(i, p)| pos2(field.left() + (from + i) as f32 / 511.0 * field.width(), y(*p))).collect();
                h.line_a(pts, if k == 0 { 6.0 } else { 2.5 }, 1.0);
            });
        }
    }

    // Who sings what right now. Drag a ring to give that voice another interval.
    let x = field.right() + 14.0;
    let heard = !silent && h.slot(0) > 0.0;
    let mut labels: Vec<(f32, String, bool)> = vec![(y(lead), if silent { "Lead".into() } else { name(lead.round() as i32) }, true)];
    h.dot(pos2(x, y(lead)), 6.5, if heard || silent { 1.0 } else { 0.4 });
    // Voices that are off wait in the corner with more room.
    let (high, low) = answers.iter().flatten().fold((lead, lead), |(a, b), v| (a.max(*v), b.min(*v)));
    let top = field.bottom() - y(low) < 52.0 && y(high) - field.top() > field.bottom() - y(low);
    let (mut bench, down) = if top { (field.top() + 10.0, 18.0) } else { (field.bottom() - 12.0, -18.0) };
    for (k, i) in [VOICE1, VOICE2, VOICE3].into_iter().enumerate() {
        let place = match answers[k] {
            Some(n) => {
                labels.push((y(n), format!("{} {}", k + 1, name(n as i32)), false));
                y(n)
            }
            None => {
                bench += down;
                bench - down
            }
        };
        let floor = field.bottom() - 4.0;
        let to = move |py: f32| {
            if py > floor {
                return 0.0;
            }
            let pitch = middle - (py - field.center().y) / field.height() * height;
            let step = if harmony.scale == PARALLEL { (-7..=9).min_by_key(|s| ((harmony.pair(at, *s).1 as f32 - pitch).abs() * 100.0) as i32).unwrap_or(0) } else { harmony.nearest(pitch) - at };
            choice(step) as f32
        };
        let off = answers[k].is_none();
        let spot = pos2(if off { r.right() - 34.0 } else { x }, place);
        h.handle(spot, if off { 4.0 } else { 6.5 }, None, Some((i, &to)));
        if off {
            h.note(spot + ct_ui::vec2(10.0, 0.0), Align2::LEFT_CENTER, format!("{} off", k + 1));
        }
    }
    // Close notes: push the names apart, not the rings.
    labels.sort_by(|a, b| a.0.total_cmp(&b.0));
    for _ in 0..6 {
        for k in 1..labels.len() {
            let close = 15.0 - (labels[k].0 - labels[k - 1].0);
            if close > 0.0 {
                labels[k - 1].0 -= 0.5 * close;
                labels[k].0 += 0.5 * close;
            }
        }
    }
    for (y, text, bold) in labels {
        let p = pos2(x + 14.0, y);
        if bold { h.title(p, Align2::LEFT_CENTER, text) } else { h.note(p, Align2::LEFT_CENTER, text) };
    }
}
