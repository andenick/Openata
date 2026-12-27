//! Left: one swing, to be shaped by hand. Right: the last three swings of the sound, left channel
//! up and right channel down, so tremolo breathes and auto-pan snakes.

use crate::*;
use ct_core::viz::HIST;
use std::sync::atomic::Ordering::Relaxed;
use ct_ui::egui::{CursorIcon, Id, Sense};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

fn paint(h: &mut Hero, r: Rect) -> Option<usize> {
    let resp = h.ui.interact(r.expand(5.0), Id::unique("wave"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Crosshair);
    let p = resp.interact_pointer_pos().or(resp.hover_pos())?;
    let index = |x: f32| ((x - r.left()) / r.width() * POINTS as f32).round().max(0.0) as usize % POINTS;
    h.ctl.hover = Some(P1 + index(p.x));
    if !(resp.is_pointer_button_down_on() || resp.clicked()) {
        h.mem.store[0] = 0.0;
        return Some(index(p.x));
    }
    if h.mem.store[0] == 0.0 {
        h.sh.checkpoint("Drawn wave");
        h.mem.store[..3].copy_from_slice(&[1.0, p.x, p.y]);
    }
    let from = pos2(h.mem.store[1], h.mem.store[2]);
    let steps = ((p.x - from.x).abs() / 2.0).ceil().max(1.0) as usize;
    for k in 0..=steps {
        let q = from + (p - from) * (k as f32 / steps as f32);
        let (i, v) = (P1 + index(q.x), ((r.bottom() - q.y) / r.height()).clamp(0.0, 1.0));
        if (h.p(i) - v).abs() > 1e-4 {
            h.sh.edit_plain(i, v);
        }
    }
    (h.mem.store[1], h.mem.store[2]) = (p.x, p.y);
    Some(index(p.x))
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let wave = Wave::new(|i| h.p(i));
    let (depth, pan, against) = (h.p(DEPTH), h.p(PAN), h.p(HARMONIC));
    let now = h.slot(0) - h.p(OFFSET);

    // One swing.
    let r = Rect::from_min_max(full.min + vec2(6.0, 10.0), pos2(full.left() + 220.0, full.bottom() - 22.0));
    let y = |v: f32| r.bottom() - (1.0 - depth * (1.0 - v)) * r.height();
    let hover = if wave.drawn { paint(h, r) } else { None };
    // Shaped waves are shown from trough to trough, drawn ones from beat to beat.
    let from = if wave.drawn { 0.0 } else { wave.peak };
    let x = |p: f32| r.left() + (p + from - (p + from).floor()) * r.width();
    let lo = h.th.field_lo;
    h.block(Rect::from_min_max(r.min - vec2(0.0, 6.0), r.max), 0.0, lo);
    let pts: Vec<Pos2> = (0..=200)
        .map(|k| k as f32 / 200.0 * 0.9999)
        .map(|q| pos2(r.left() + q * r.width(), y(if wave.drawn { wave.at(q) } else { wave.shaped(q) })))
        .collect();
    let tint = h.th.ink_a(0.16);
    h.fill(&pts, r.bottom(), tint);
    h.line(pts, 3.0);
    if wave.drawn {
        for k in 0..POINTS {
            let c = pos2(r.left() + k as f32 / POINTS as f32 * r.width(), y(wave.y[k]));
            if hover == Some(k) { h.ring(c, 6.0, 2.0, 1.0) } else { h.dot(c, 3.5, 1.0) }
        }
    } else {
        let bottom = pos2(r.left(), y(0.0));
        h.handle(pos2(r.left() + wave.peak * r.width(), r.top()), 7.0, Some((PEAK, &|px| (px - r.left()) / r.width())), None);
        h.handle(bottom, 7.0, None, Some((DEPTH, &|py| 1.0 - (r.bottom() - py) / r.height())));
    }
    // Everyone reads the same wave from their own place.
    let mut readers = vec![(0.0, "L")];
    if pan > 0.01 {
        readers.push((0.5 * pan, "R"));
    }
    for (shift, name) in readers {
        let p = now + shift;
        let c = pos2(x(p), y(wave.at(p)));
        h.dot(c, 8.5, 1.0);
        let field = h.th.field;
        let who = if pan > 0.01 { name } else { "" };
        h.ui.painter().text(c, Align2::CENTER_CENTER, who, ct_ui::theme::bold(11.0), field);
    }
    h.note(pos2(r.left(), full.bottom() + 2.0), Align2::LEFT_BOTTOM, if wave.drawn { "Draw one swing" } else { "One swing" });
    let hz = h.slot(1).max(0.001);
    let speed = if hz >= 1.0 { format!("{hz:.1} Hz") } else { format!("{:.1} s", 1.0 / hz) };
    h.note(pos2(r.right(), full.bottom() + 2.0), Align2::RIGHT_BOTTOM, speed);

    // Three swings of sound, newest at the right.
    let s = Rect::from_min_max(pos2(r.right() + 60.0, full.top() + 4.0), pos2(full.right(), full.bottom() - 22.0));
    let mid = s.center().y;
    let half = s.height() / 2.0 - 2.0;
    let n = 3 * COLUMNS as usize;
    let mut ring = vec![0.0; HIST];
    let mut lanes: Vec<Vec<f32>> = vec![];
    for k in 0..4 {
        h.sh.viz.history(k).latest(&mut ring);
        lanes.push(ring[HIST - n..].to_vec());
    }
    let top = lanes.iter().flatten().fold(0.03f32, |a, b| a.max(*b));
    // One scale for sound and gain, a little taller for quiet parts, so out is in times gain.
    let tall = |v: f32| v.powf(0.7);
    let sx = |k: f32| s.left() + k / (n - 1) as f32 * s.width();
    for (lane, sign, a) in [(0, -1.0, 0.13), (1, 1.0, 0.13), (2, -1.0, 0.34), (3, 1.0, 0.34)] {
        let pts: Vec<Pos2> = lanes[lane].iter().enumerate().map(|(k, v)| pos2(sx(k as f32), mid + sign * tall(v / top) * half)).collect();
        let c = h.th.ink_a(a);
        h.fill(&pts, mid, c);
    }
    // The gains that did it: lows and highs, left above and right below.
    let b = bend(pan);
    // With Touch, the depth is whatever the playing makes it.
    let swing = if h.p(TOUCH) == 0.0 || h.sh.blocks.load(Relaxed) == 0 { depth } else { h.slot(4) };
    let gain = |p: f32| (1.0 - swing * (1.0 - wave.at(p))).max(0.0).powf(b);
    let bands: &[(f32, f32)] = if against > 0.01 { &[(0.0, 3.0), (0.5, 1.5)] } else { &[(0.0, 3.0)] };
    for (sign, side) in [(-1.0, 0.0), (1.0, 0.5 * pan)] {
        for (band, width) in bands {
            let shift = side + band * against;
            let pts = (0..=360).map(|k| k as f32 / 360.0).map(|t| pos2(s.left() + t * s.width(), mid + sign * half * tall(gain(now + shift - 3.0 * (1.0 - t))))).collect();
            h.line_a(pts, *width, if *width > 2.0 { 1.0 } else { 0.8 });
        }
    }
    h.segment(pos2(s.left(), mid), pos2(s.right(), mid), 1.0, 0.6);
    h.note(pos2(s.left() - 8.0, mid - half * 0.5), Align2::RIGHT_CENTER, "Left");
    h.note(pos2(s.left() - 8.0, mid + half * 0.5), Align2::RIGHT_CENTER, "Right");
    let legend = match (against > 0.01, h.p(BEAT) as usize) {
        (true, _) => "Thick line lows, thin line highs".to_string(),
        (_, 0) => "Last three swings".to_string(),
        (_, b) => format!("Last three swings, {} each", BEATS[b]),
    };
    h.note(pos2(s.left(), full.bottom() + 2.0), Align2::LEFT_BOTTOM, legend);
    h.note(pos2(s.right(), full.bottom() + 2.0), Align2::RIGHT_BOTTOM, "now");
}
