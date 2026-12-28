//! The loop from left to right: input in light ink, output in dark, and the line that made the
//! difference on top. Draw anywhere to change it.

use crate::curve::{Curve, Join, swing, window};
use crate::*;
use ct_ui::egui::{CursorIcon, Id, Sense};
use ct_ui::theme::{mono, regular};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

/// Where in the loop point position `q` is heard, before Offset.
fn unswing(q: f64, s: f64, n: usize) -> f64 {
    let pairs = n as f64 / 2.0;
    let (whole, y) = ((q * pairs).floor(), q * pairs - (q * pairs).floor());
    (whole + if y < 0.5 { 2.0 * s * y } else { s + 2.0 * (1.0 - s) * (y - 0.5) }) / pairs
}

/// Drawing with the pointer. Returns the point under it.
fn paint(h: &mut Hero, r: Rect, n: usize, join: Join) -> Option<usize> {
    // Slots of the picture's memory: is a stroke running, its start, the previous position.
    const DOWN: usize = 0;
    let (offset, shuffle) = (h.p(OFFSET) as f64, h.p(SWING) as f64);
    let resp = h.ui.interact(r.expand2(vec2(4.0, 6.0)), Id::unique("line"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Crosshair);
    let pointer = resp.interact_pointer_pos().or(resp.hover_pos());
    let index = |x: f32| -> f32 {
        let p = ((x - r.left()) / r.width()).clamp(0.0, 0.9999) as f64 - offset;
        (swing(p - p.floor(), shuffle, n) * n as f64) as f32
    };
    let nearest = |x: f32| (if join == Join::Steps { index(x) as usize } else { index(x).round() as usize }) % n;
    let at = nearest(pointer?.x);
    h.ctl.hover = Some(P1 + at);
    let down = resp.is_pointer_button_down_on() || resp.clicked();
    if !down {
        h.mem.store[DOWN] = 0.0;
        return Some(at);
    }
    let p = pointer?;
    if h.mem.store[DOWN] == 0.0 {
        h.sh.checkpoint("Drawn line");
        if h.p(SHAPE) != 0.0 {
            let (now, _) = points(|i| h.p(i));
            for (k, v) in now.iter().enumerate().take(n) {
                h.sh.edit_plain(P1 + k, *v);
            }
            h.sh.edit_plain(SHAPE, 0.0);
        }
        h.mem.store[DOWN..DOWN + 5].copy_from_slice(&[1.0, p.x, p.y, p.x, p.y]);
    }
    // Shift draws a straight line from where the stroke began.
    let straight = h.ui.input(|i| i.modifiers.shift);
    let from = if straight { pos2(h.mem.store[1], h.mem.store[2]) } else { pos2(h.mem.store[3], h.mem.store[4]) };
    let steps = ((p.x - from.x).abs() / 2.0).ceil().max(1.0) as usize;
    let mut value = [None; MAX];
    for k in 0..=steps {
        let q = from + (p - from) * (k as f32 / steps as f32);
        value[nearest(q.x)] = Some(((r.bottom() - q.y) / r.height()).clamp(0.0, 1.0));
    }
    for (k, v) in value.iter().enumerate() {
        if let Some(v) = v
            && (h.p(P1 + k) - v).abs() > 1e-4
        {
            h.sh.edit_plain(P1 + k, *v);
        }
    }
    (h.mem.store[3], h.mem.store[4]) = (p.x, p.y);
    Some(at)
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let r = Rect::from_min_max(full.min + vec2(4.0, 6.0), full.max - vec2(150.0, 22.0));
    let join = Join::of(h.p(JOIN) as usize);
    let n = POINT_COUNTS[h.p(POINTS) as usize];
    let hover = paint(h, r, n, join);

    let run = h.p(RUN) as usize;
    let once = run >= 2 && h.on(ONCE);
    let beats = sync::in_meter(h.p(LENGTH) as usize, h.sh.clock.beats_per_bar.get() as f64);
    let bpm = h.sh.viz.bpm.get().max(1.0) as f64;
    let seconds = if run == 1 { 1.0 / h.p(RATE) as f64 } else { beats * 60.0 / bpm };
    let x = |p: f64| r.left() + p as f32 * r.width();
    let y = |v: f32| r.bottom() - v * r.height();

    // Time. Beats for short loops, bars for long ones, seconds when free.
    let (unit, count) = if run == 1 { (0.0, 0) } else if beats > 4.0 { (4.0 / beats, (beats / 4.0) as usize) } else { (1.0 / beats, beats.ceil() as usize) };
    let low = r.bottom();
    h.segment(pos2(r.left(), low), pos2(r.right(), low), 1.0, 0.5);
    for k in 0..count.max(1) {
        let px = x(k as f64 * unit);
        if k > 0 {
            h.segment(pos2(px, r.top()), pos2(px, low), 1.0, 0.16);
        }
        let label = if count > 1 { format!("{}{}", if beats > 4.0 { "Bar " } else { "" }, k + 1) } else { String::new() };
        h.note(pos2(px + if k == 0 { 0.0 } else { -3.0 }, full.bottom() + 2.0), Align2::LEFT_BOTTOM, label);
    }
    let length = if seconds >= 1.0 { format!("{seconds:.1} s") } else { format!("{:.0} ms", seconds * 1000.0) };
    h.note(pos2(r.right(), full.bottom() + 2.0), Align2::RIGHT_BOTTOM, if count > 1 { length } else { format!("One pass, {length}") });

    // The last pass of the loop: what came in, what went out.
    let v = &h.sh.viz;
    let wave = |c: usize| (0..256).map(|i| v.curve(c, i)).collect::<Vec<f32>>();
    let (came, went) = (wave(0), wave(1));
    let top = came.iter().chain(&went).fold(0.03f32, |a, b| a.max(*b));
    for (data, colour) in [(came, h.th.ink_a(0.13)), (went, h.th.ink_a(0.3))] {
        let pts: Vec<Pos2> = data.iter().enumerate().map(|(i, a)| pos2(x((i as f64 + 0.5) / 256.0), y((a / top).sqrt() * 0.96))).collect();
        h.fill(&pts, low, colour);
    }

    // The line itself, from the same curve the sound uses.
    let (points, _) = points(|i| h.p(i));
    let curve = Curve::new(&points[..n], join, !once);
    let win = window(h.p(SMOOTH)).max(0.001 / seconds).min(0.5);
    let (offset, shuffle) = (h.p(OFFSET) as f64, h.p(SWING) as f64);
    // A drop where the loop closes belongs to the edge of the picture, so short windows stop there.
    let short = win < 0.03 && offset == 0.0 && shuffle < 0.501;
    let height = |p: f64| {
        if short {
            let (a, b) = ((p - win / 2.0).max(0.0), (p + win / 2.0).min(0.999_999));
            return curve.mean((a + b) / 2.0, b - a);
        }
        let p = p - offset;
        curve.mean(if once { swing(p.clamp(0.0, 1.0), shuffle, n) } else { swing(p - p.floor(), shuffle, n) }, win)
    };
    let line: Vec<Pos2> = (0..=900).map(|k| k as f64 / 900.0 * 0.9999).map(|p| pos2(x(p), y(height(p)))).collect();
    h.line(line, 3.0);
    for k in 0..n {
        let q = (k as f64 + if join == Join::Steps { 0.5 } else { 0.0 }) / n as f64;
        let p = unswing(q, shuffle, n) + offset;
        let c = pos2(x(p - p.floor()), y(points[k]));
        if hover == Some(k) {
            let field = h.th.field_hi;
            h.ui.painter().circle_filled(c, 7.0, field);
            h.ring(c, 7.0, 2.5, 1.0);
        } else {
            h.dot(c, 3.5, 1.0);
        }
    }

    // Where the line is now.
    let (now, place) = (h.slot(0), h.slot(1) as f64);
    h.segment(pos2(x(place), r.top()), pos2(x(place), low), 1.5, 0.7);
    h.dot(pos2(x(place), y(now)), 6.0, 1.0);

    // What that means for the sound, in numbers.
    let left = r.right() + 26.0;
    let gain = h.slot(2);
    let pan = (h.slot(4) * 50.0).round();
    let cut = h.slot(3);
    let rows = [
        (VOLUME, if gain <= -59.0 { "silent".into() } else { format!("{gain:.1} dB") }),
        (FILTER, if cut >= 1000.0 { format!("{:.1} kHz", cut / 1000.0) } else { format!("{cut:.0} Hz") }),
        (PAN, if pan == 0.0 { "centre".into() } else { format!("{:.0} {}", pan.abs(), if pan < 0.0 { "L" } else { "R" }) }),
        (DRIVE, format!("{:.1} dB", h.slot(5))),
    ];
    let row = full.height() / 4.0;
    for (k, (param, text)) in rows.into_iter().enumerate() {
        let top = full.top() + row * k as f32;
        let on = h.p(param) != 0.0;
        let c = h.th.ink_a(if on { 1.0 } else { 0.55 });
        let p = h.ui.painter();
        p.text(pos2(left, top), Align2::LEFT_TOP, h.sh.specs[param].name, regular(12.0), c);
        p.text(pos2(left, top + 15.0), Align2::LEFT_TOP, if on { text } else { "off".into() }, mono(if on { 19.0 } else { 14.0 }), c);
    }
}
