//! Left: the table as twelve threads one behind the other, with every sounding voice where it is
//! now and the wave as it is really read in front. Right: the filter.

use crate::synth::VOICES;
use crate::voice::quality;
use crate::waves::{BANKS, FRAMES, Warp};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

const POINTS: usize = 180;

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let left = Rect::from_min_max(full.min, pos2(full.left() + 452.0, full.bottom()));
    table(h, left);
    filter(h, Rect::from_min_max(pos2(left.right() + 26.0, full.top()), full.max));
}

fn table(h: &mut Hero, r: Rect) {
    let bank = &BANKS[(h.p(BANK) as usize).min(BANKS.len() - 1)];
    let (position, amount) = (h.p(POSITION), h.p(WARP));
    let kind = h.p(WARP_TYPE) as usize;
    // Frame 0 stands in front, below left; the last far behind, above right.
    let tall = 36.0;
    let (w, dx, dy) = (300.0, r.width() - 300.0 - 6.0, r.height() - 2.0 * tall - 4.0);
    let base = pos2(r.left() + 2.0, r.bottom() - tall - 4.0);
    let origin = |t: f32| pos2(base.x + t * dx, base.y - t * dy);
    let wave = |t: f32, warp: &Warp| -> Vec<Pos2> {
        let o = origin(t);
        let wave: Vec<f32> = (0..=POINTS)
            .map(|i| {
                let (q, g) = warp.at((i as f32 / POINTS as f32).min(0.9999));
                bank.table.draw(t, q) * g
            })
            .collect();
        // A voice takes out what leans to one side, so the picture does too.
        let lean = if warp.kind == 0 { 0.0 } else { wave[..POINTS].iter().sum::<f32>() / POINTS as f32 };
        wave.iter()
            .enumerate()
            .map(|(i, y)| {
                let y = y - lean;
                pos2(o.x + i as f32 / POINTS as f32 * w, o.y - (y / (0.75 + 0.35 * y.abs())) * tall * 0.9)
            })
            .collect()
    };
    let plain = Warp::new(0, 0.0, 1e-4);
    for k in (0..FRAMES).rev() {
        let t = k as f32 / (FRAMES - 1) as f32;
        // The threads next to the chosen place stand out.
        let near = 1.0 - ((t - position).abs() * 3.0).min(1.0);
        let line = wave(t, &plain);
        h.line_a(line, 1.0, 0.2 + 0.25 * near);
    }
    let mut lead = None;
    for v in 0..VOICES {
        let level = h.slot(v * 4);
        if level > 0.01 {
            let (t, warp) = (h.slot(v * 4 + 1), h.slot(v * 4 + 3));
            let line = wave(t, &Warp::new(kind, warp, 1e-4));
            let end = line[POINTS];
            h.line_a(line, 1.2 + 1.6 * level, 0.35 + 0.5 * level);
            h.dot(end, 2.5 + 4.0 * level, 0.9);
            if lead.is_none_or(|l| level > l) {
                lead = Some(level);
            }
        }
    }
    // What the knobs say, unless voices already show it.
    let line = wave(position, &Warp::new(kind, amount, 1e-4));
    h.line_a(line, if lead.is_some() { 1.6 } else { 3.0 }, if lead.is_some() { 0.6 } else { 1.0 });

    // Rail along the depth of the table. Up is further in.
    let rail = |t: f32| origin(t) + vec2(w + 14.0, 0.0);
    h.segment(rail(0.0), rail(1.0), 1.5, 0.35);
    let to_position = |y: f32| ((base.y - y) / dy).clamp(0.0, 1.0);
    h.handle(rail(position), 8.0, None, Some((POSITION, &to_position)));
    let t = h.title(pos2(r.left(), r.top() - 2.0), Align2::LEFT_TOP, bank.name);
    let twist = if kind == 0 { "read straight".into() } else { format!("{} {:.0} %", crate::waves::WARPS[kind.min(6)], amount * 100.0) };
    h.note(pos2(r.left(), t.bottom() + 3.0), Align2::LEFT_TOP, twist);
    if kind > 0 {
        let (x0, long, y) = (r.left() + 8.0, 78.0, t.bottom() + 33.0);
        h.segment(pos2(x0, y), pos2(x0 + long, y), 1.5, 0.35);
        h.segment(pos2(x0, y), pos2(x0 + long * amount, y), 3.0, 1.0);
        h.handle(pos2(x0 + long * amount, y), 7.0, Some((WARP, &|x| ((x - x0) / long).clamp(0.0, 1.0))), None);
    }
}

fn response(x: f32, q: f32, mode: usize) -> f32 {
    let one = |q: f32| {
        let den = ((1.0 - x * x).powi(2) + (x / q).powi(2)).sqrt().max(1e-6);
        match mode {
            2 => x / q / den,
            3 => x * x / den,
            _ => 1.0 / den,
        }
    };
    if mode == 0 { one(0.56) * one(q) } else { one(q) }
}

fn filter(h: &mut Hero, r: Rect) {
    let (cutoff, res, mode) = (h.p(CUTOFF), h.p(RESONANCE), h.p(FILTER) as usize);
    let x = |hz: f32| r.left() + (hz / 30.0).max(0.8).ln() / 600f32.ln() * r.width();
    let hz_at = |x: f32| 30.0 * 600f32.powf(((x - r.left()) / r.width()).clamp(0.0, 1.0));
    let (lo, hi) = (-36.0f32, 30.0f32);
    let bottom = r.bottom() - 18.0;
    let y = |db: f32| bottom - ((db - lo) / (hi - lo)).clamp(0.0, 1.0) * (bottom - r.top());
    for (hz, name) in [(100.0, "100"), (1000.0, "1k"), (10_000.0, "10k")] {
        h.segment(pos2(x(hz), r.top()), pos2(x(hz), bottom), 1.0, 0.12);
        h.note(pos2(x(hz), r.bottom()), Align2::CENTER_BOTTOM, name);
    }
    let curve = |fc: f32, res: f32| -> Vec<Pos2> {
        let q = quality(res);
        (0..=150)
            .map(|k| r.left() + r.width() * k as f32 / 150.0)
            .map(|px| (px, 20.0 * response(hz_at(px) / fc, q, mode).max(1e-6).log10()))
            .filter(|(_, db)| *db > lo)
            .map(|(px, db)| pos2(px, y(db)))
            .collect()
    };
    for v in 0..VOICES {
        let level = h.slot(v * 4);
        if level > 0.01 {
            let line = curve(h.slot(v * 4 + 2).exp2(), res);
            h.line_a(line, 1.25, 0.2 + 0.5 * level);
        }
    }
    let main = curve(cutoff, res);
    h.line(main, 3.0);
    let peak = |res: f32| 20.0 * response(1.0, quality(res), mode).log10();
    let from_y = |py: f32| {
        let db = lo + (bottom - py) / (bottom - r.top()) * (hi - lo);
        let (mut a, mut b) = (0.0f32, 1.0f32);
        for _ in 0..12 {
            let m = 0.5 * (a + b);
            if peak(m) < db { a = m } else { b = m }
        }
        0.5 * (a + b)
    };
    // A band filter's peak does not rise with resonance; its handle moves on a scale instead.
    if mode == 2 {
        let flat = |py: f32| ((bottom - py) / (bottom - r.top())).clamp(0.0, 1.0);
        h.handle(pos2(x(cutoff), bottom - res * (bottom - r.top())), 9.0, Some((CUTOFF, &hz_at)), Some((RESONANCE, &flat)));
    } else {
        h.handle(pos2(x(cutoff), y(peak(res))), 9.0, Some((CUTOFF, &hz_at)), Some((RESONANCE, &from_y)));
    }
}
