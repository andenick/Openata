//! Across is time, down is lateness. The original runs straight along zero, the copies sway under
//! it (or right through it, in the flanger), and each is as thick as it is loud.

use crate::*;
use ct_core::viz::HIST;
use ct_ui::egui::{Color32, Mesh, Shape};
use ct_ui::theme::bold;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

/// A band of varying thickness, measured across its own direction.
fn rope(h: &mut Hero, pts: &[(Pos2, f32)], colour: Color32) {
    let mut m = Mesh::default();
    for (k, (p, w)) in pts.iter().enumerate() {
        let (a, b) = (pts[k.saturating_sub(1)].0, pts[(k + 1).min(pts.len() - 1)].0);
        let d = (b - a).normalized();
        let side = vec2(-d.y, d.x) * (*w / 2.0);
        m.colored_vertex(*p - side, colour);
        m.colored_vertex(*p + side, colour);
        if k > 0 {
            let b = 2 * k as u32;
            m.add_triangle(b - 2, b - 1, b);
            m.add_triangle(b - 1, b, b + 1);
        }
    }
    h.ui.painter().add(Shape::mesh(m));
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let r = Rect::from_min_max(full.min + vec2(78.0, 12.0), full.max - vec2(200.0, 12.0));
    let beat = h.p(BEAT) as usize;
    let hz = if beat > 0 { h.sh.viz.bpm.get() as f64 / 60.0 / sync::in_meter(beat - 1, h.sh.clock.beats_per_bar.get() as f64) } else { h.p(RATE) as f64 };
    let m = Motion { voice: h.p(VOICE) as usize, centre: h.p(DELAY) as f64, depth: h.p(DEPTH) as f64, width: h.p(WIDTH) as f64, hz };
    let flanger = m.voice == FLANGER;
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for k in 0..200 {
        for line in 0..m.lines() {
            let v = m.at(line, k as f64 / 200.0);
            (lo, hi) = (lo.min(v), hi.max(v));
        }
    }
    // The scale fits the sweep, but holds still while something is being dragged.
    const SCALE: usize = 0;
    let steps: &[f32] = if flanger { &[1.0, 2.5, 5.0] } else { &[3.0, 6.0, 12.0, 20.0, 40.0] };
    let fits = |s: &f32| *s as f64 >= lo.abs().max(hi) * 0.999;
    if h.mem.store[SCALE] == 0.0 || !h.ui.input(|i| i.pointer.any_down()) {
        h.mem.store[SCALE] = *steps.iter().find(|s| fits(s)).unwrap_or(&steps[steps.len() - 1]);
    }
    let scale = h.mem.store[SCALE];
    let zero = if flanger { r.center().y } else { r.top() };
    let span = r.bottom() - zero;
    let y = |ms: f64| zero + (ms as f32 / scale).clamp(-1.0, 1.0) * span;
    let late = |py: f32| (py - zero) / span * scale;

    let ticks: Vec<f32> = if flanger { vec![-1.0, -0.5, 0.0, 0.5, 1.0] } else { vec![0.0, 0.25, 0.5, 0.75, 1.0] };
    for t in ticks {
        let py = zero + t * span;
        h.segment(pos2(r.left(), py), pos2(r.right(), py), 1.0, 0.14);
        let ms = t * scale;
        let name = match t == 0.0 {
            true => "Original".to_string(),
            _ if ms < 0.0 => format!("{} ms early", -ms),
            _ if flanger => format!("{ms} ms late"),
            _ => format!("{ms} ms"),
        };
        h.note(pos2(r.left() - 20.0, py), Align2::RIGHT_CENTER, name);
    }

    // Two swings, newest at the right.
    const SWINGS: f64 = 2.0;
    let n = (SWINGS * COLUMNS) as usize;
    let mut ring = vec![0.0; HIST];
    let mut level = |k: usize| {
        h.sh.viz.history(k).latest(&mut ring);
        // Averaged a little: thickness should read as loudness, not as waveform.
        (0..n).map(|i| ring[HIST - n + i.saturating_sub(3)..=HIST - n + i].iter().sum::<f32>() / 4.0).collect::<Vec<f32>>()
    };
    let (dry, wet) = (level(0), level(1));
    let top = dry.iter().chain(&wet).fold(0.05f32, |a, b| a.max(*b));
    let angle = h.p(MIX) * std::f32::consts::FRAC_PI_2;
    let now = h.slot(0) as f64;
    let x = |k: usize| r.left() + 14.0 + k as f32 / (n - 1) as f32 * (r.width() - 24.0);
    let thick = |v: f32, gain: f32| 1.0 + (1.5 + 13.0 * (v / top).sqrt()) * gain.powf(0.7);
    let pts: Vec<_> = (0..n).map(|k| (pos2(x(k), zero), thick(dry[k], angle.cos()))).collect();
    let c = h.th.ink_a(0.32);
    rope(h, &pts, c);
    let names: &[&str] = if m.voice == ENSEMBLE { &["L", "C", "R"] } else { &["L", "R"] };
    let mut heads = vec![];
    for (line, name) in names.iter().enumerate() {
        let at = |k: usize| y(m.at(line, now - SWINGS * (1.0 - k as f64 / (n - 1) as f64)));
        let pts: Vec<_> = (0..n).map(|k| (pos2(x(k), at(k)), thick(wet[k], angle.sin()))).collect();
        // Opaque, so that the folds inside tight bends do not show.
        let c = h.th.field.lerp_to_gamma(h.th.ink, 0.84);
        rope(h, &pts, c);
        heads.push((pos2(r.right() - 4.0, at(n - 1)), *name));
    }
    // Copies that move as one get one head.
    if heads.len() == 2 && (heads[0].0.y - heads[1].0.y).abs() < 12.0 {
        heads = vec![(heads[0].0.lerp(heads[1].0, 0.5), "LR")];
    }
    // Letters that would cover each other step aside.
    heads.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    let mut last = f32::MIN;
    for (mut p, name) in heads {
        p.y = p.y.max(last + 19.0);
        last = p.y;
        h.dot(p, 9.0, 1.0);
        let field = h.th.field;
        h.ui.painter().text(p, Align2::CENTER_CENTER, name, bold(11.0), field);
    }

    // The reach of the sweep, which can be dragged.
    let bar = r.left();
    h.segment(pos2(bar, y(lo)), pos2(bar, y(hi)), 3.0, 1.0);
    let centre = m.centre.min(if flanger { 5.0 } else { 99.0 });
    // Far end of the sweep with Depth at 0 and at 100 %: a straight line lies between.
    let end = |depth: f64| {
        let m = Motion { depth, ..m };
        (0..200).flat_map(|k| (0..m.lines()).map(move |l| m.at(l, k as f64 / 200.0))).fold(0.0, f64::max)
    };
    let (still, whole) = (end(0.0), end(1.0));
    if flanger {
        // The near end sits at centre * s |s|^0.5 with s = 1 - 2 depth.
        let depth_at = |py: f32| {
            let v = late(py) / centre as f32;
            0.5 * (1.0 - v.signum() * v.abs().powf(1.0 / 1.5))
        };
        h.handle(pos2(bar, y(lo)), 7.0, None, Some((DEPTH, &depth_at)));
        h.handle(pos2(bar, y(hi)), 7.0, None, Some((DELAY, &late)));
    } else {
        let depth_at = |py: f32| ((late(py) as f64 - still) / (whole - still).max(1e-3)) as f32;
        // Side by side when the sweep is too small for one above the other.
        let aside = if y(hi) - y(centre) < 16.0 { 18.0 } else { 0.0 };
        h.handle(pos2(bar + aside, y(hi)), 7.0, None, Some((DEPTH, &depth_at)));
        h.handle(pos2(bar, y(centre)), 7.0, None, Some((DELAY, &late)));
    }

    // The two numbers that say whether it is too much.
    let left = full.right() - 146.0;
    let cents = h.slot(1);
    h.title(pos2(left, full.top()), Align2::LEFT_TOP, "Pitch wobble");
    h.number(pos2(left, full.top() + 19.0), Align2::LEFT_TOP, 24.0, format!("{cents:.0} ct"));
    let word = match cents {
        v if v < 1.0 => "Still",
        v if v < 5.0 => "Barely there",
        v if v < 14.0 => "Natural",
        v if v < 30.0 => "Strong",
        _ => "Seasick",
    };
    h.note(pos2(left, full.top() + 50.0), Align2::LEFT_TOP, word);
    let loss = (-h.slot(2)).max(0.0);
    let t = full.top() + 104.0;
    h.title(pos2(left, t), Align2::LEFT_TOP, "Lost in mono");
    h.number(pos2(left, t + 19.0), Align2::LEFT_TOP, 24.0, format!("{loss:.1} dB"));
    let word = match loss {
        v if v < 1.0 => "Safe",
        v if v < 3.0 => "Slightly thinner",
        v if v < 6.0 => "Clearly weaker",
        _ => "Falls apart",
    };
    h.note(pos2(left, t + 50.0), Align2::LEFT_TOP, word);
}
