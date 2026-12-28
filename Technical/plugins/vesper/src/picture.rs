//! Left: the twelve voices between the speakers, each a pair of oscillators at their real tuning.
//! Right: the filter as set, and the filters of the voices that sound.

use crate::synth::{TUNE_CT, arrangement};
use crate::voice::{Taps, fan, nature, response, seat};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

const SCALE: f32 = 9.0;
/// Cents to -1..=1: fine around zero, and nothing falls off the edge.
fn squash(ct: f32) -> f32 {
    ct / (SCALE + ct.abs())
}
fn unsquash(y: f32) -> f32 {
    let y = y.clamp(-0.92, 0.92);
    SCALE * y / (1.0 - y.abs())
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let stage = Rect::from_min_max(full.min, pos2(full.left() + 300.0, full.bottom()));
    let plot = Rect::from_min_max(pos2(stage.right() + 34.0, full.top()), full.max);
    voices(h, stage);
    tune(h, Rect::from_min_max(pos2(stage.right() - 4.0, full.top()), pos2(stage.right() + 20.0, full.bottom())));
    filter(h, plot);
}

fn voices(h: &mut Hero, r: Rect) {
    let (stack, solo) = arrangement(h.p(VOICING) as usize);
    let (detune, drift, width) = (h.p(DETUNE), h.p(DRIFT), h.p(WIDTH));
    let mid = pos2(r.center().x + 6.0, r.center().y - 8.0);
    let (half_w, half_h) = (r.width() * 0.5 - 34.0, r.height() * 0.5 - 14.0);
    let at = |pan: f32, ct: f32| pos2(mid.x + pan * half_w, mid.y - squash(ct) * half_h);
    // In tune is the line; the marks are where it starts to be heard.
    h.segment(at(-1.0, 0.0) - vec2(8.0, 0.0), at(1.0, 0.0) + vec2(8.0, 0.0), 1.0, 0.45);
    for ct in [-20.0, 20.0f32] {
        h.segment(at(-1.0, ct) - vec2(8.0, 0.0), at(1.0, ct) + vec2(8.0, 0.0), 1.0, 0.14);
        h.note(pos2(r.left(), at(0.0, ct).y), Align2::LEFT_CENTER, format!("{ct:+.0}"));
    }
    h.note(pos2(r.left(), mid.y), Align2::LEFT_CENTER, "ct");
    h.note(pos2(at(-1.0, 0.0).x, r.bottom()), Align2::CENTER_BOTTOM, "L");
    h.note(pos2(at(1.0, 0.0).x, r.bottom()), Align2::CENTER_BOTTOM, "R");
    let used = if solo { stack } else { 12 };
    for k in 0..12 {
        let level = h.slot(k * 4);
        let nat = nature(k);
        let rest = |i: usize| detune * (fan(k, stack) + i as f32 - 0.5) + drift * TUNE_CT * nat.tune[i];
        let pan = seat(k) * width;
        let ct = if level > 0.0 { [h.slot(k * 4 + 1), h.slot(k * 4 + 2)] } else { [rest(0), rest(1)] };
        let p = ct.map(|c| at(pan, c));
        if level > 0.002 {
            let size = level.sqrt();
            h.segment(p[0], p[1], 1.5 + 5.0 * size, 0.85);
            p.iter().for_each(|p| h.dot(*p, 3.5 + 8.0 * size, 1.0));
        } else {
            let a = if k < used { 0.6 } else { 0.18 };
            h.segment(p[0], p[1], 1.25, a);
            p.iter().for_each(|p| h.ring(*p, 4.5, 1.5, a));
        }
    }
    let busy = h.slot(48) as i32;
    let text = match busy {
        0 => "12 voices".to_string(),
        1 => "1 voice".to_string(),
        n => format!("{n} voices"),
    };
    h.note(pos2(mid.x, r.bottom()), Align2::CENTER_BOTTOM, text);
    let reach = if stack > 1 { 1.5 } else { 0.5 };
    h.handle(
        at(width, detune * reach),
        8.0,
        Some((WIDTH, &|x| ((x - mid.x) / half_w).clamp(0.0, 1.0))),
        Some((DETUNE, &|y| unsquash((mid.y - y) / half_h).max(0.0) / reach)),
    );
}

/// A rail for Tune, two octaves each way, in whole semitones when dragged.
fn tune(h: &mut Hero, r: Rect) {
    let st = h.p(TUNE);
    let (x, mid, half) = (r.left() + 6.0, r.center().y - 8.0, r.height() * 0.5 - 14.0);
    let y = |st: f32| mid - st / 24.0 * half;
    h.segment(pos2(x, y(-24.0)), pos2(x, y(24.0)), 2.0, 0.3);
    for k in [-24, -12, 0, 12, 24] {
        h.segment(pos2(x - 5.0, y(k as f32)), pos2(x + 5.0, y(k as f32)), if k == 0 { 2.0 } else { 1.0 }, 0.6);
    }
    let text = if st.abs() < 0.05 { "Tune".to_string() } else if (st - st.round()).abs() < 0.05 { format!("{st:+.0} st") } else { format!("{st:+.1} st") };
    h.note(pos2(x, r.bottom()), Align2::CENTER_BOTTOM, text);
    h.handle(pos2(x, y(st)), 7.0, None, Some((TUNE, &|py| ((mid - py) / half * 24.0).round())));
}

fn filter(h: &mut Hero, r: Rect) {
    let (cutoff, res, env) = (h.p(CUTOFF), h.p(RES), h.p(ENV));
    let taps = match h.p(SLOPE) as usize {
        0 => Taps { four: 1.0, ..Default::default() },
        1 => Taps { low: 1.0, ..Default::default() },
        2 => Taps { band: 1.0, ..Default::default() },
        _ => Taps { high: 1.0, ..Default::default() },
    };
    let x = |hz: f32| r.left() + (hz / 20.0).max(0.5).ln() / 1000f32.ln() * r.width();
    let hz_at = |x: f32| 20.0 * 1000f32.powf(((x - r.left()) / r.width()).clamp(0.0, 1.0));
    let (lo, hi) = (-42.0, 30.0);
    let top = r.top() + 16.0;
    let bottom = r.bottom() - 18.0;
    let y = |db: f32| bottom - ((db - lo) / (hi - lo)).clamp(0.0, 1.0) * (bottom - top);
    for (hz, name) in [(50.0, "50"), (200.0, "200"), (1000.0, "1k"), (5000.0, "5k")] {
        h.segment(pos2(x(hz), top + 8.0), pos2(x(hz), bottom), 1.0, 0.12);
        h.note(pos2(x(hz), r.bottom()), Align2::CENTER_BOTTOM, name);
    }
    h.note(pos2(r.right(), r.bottom()), Align2::RIGHT_BOTTOM, "Hz");
    let curve = |fc: f32, res: f32| -> Vec<Pos2> {
        let v: Vec<(f32, f32)> = (0..=160).map(|k| r.left() + r.width() * k as f32 / 160.0).map(|px| (px, 20.0 * response(hz_at(px) / fc, res, &taps).max(1e-6).log10())).collect();
        // End where the curve leaves the plot: a line along the bottom would look like a level.
        let mut line = Vec::with_capacity(v.len());
        for k in 0..v.len() {
            if v[k].1 > lo {
                line.push(pos2(v[k].0, y(v[k].1)));
            }
            if k + 1 < v.len() && (v[k].1 > lo) != (v[k + 1].1 > lo) {
                let t = (lo - v[k].1) / (v[k + 1].1 - v[k].1);
                line.push(pos2(v[k].0 + t * (v[k + 1].0 - v[k].0), bottom));
            }
        }
        line
    };
    for k in 0..12 {
        let level = h.slot(k * 4);
        if level > 0.002 {
            let line = curve(h.slot(k * 4 + 3).exp2(), res);
            h.line_a(line, 1.25, 0.2 + 0.5 * level.sqrt());
        }
    }
    let main = curve(cutoff, res);
    h.line(main, 3.0);
    // The way the envelope pushes the cutoff.
    let reach = |env: f32| x((cutoff * (env * 7.0).exp2()).clamp(20.0, 20_000.0));
    let (from, to) = (pos2(x(cutoff), r.top() + 9.0), pos2(reach(env), r.top() + 9.0));
    h.segment(from, to, 2.0, 0.9);
    h.segment(from - vec2(0.0, 5.0), from + vec2(0.0, 5.0), 2.0, 0.9);
    let label = if to.x > r.right() - 70.0 { (pos2(from.x - 8.0, from.y), Align2::RIGHT_CENTER) } else { (pos2(from.x.max(to.x) + 14.0, from.y), Align2::LEFT_CENTER) };
    h.note(label.0, label.1, "envelope");
    h.handle(to, 7.0, Some((ENV, &|px| ((hz_at(px) / cutoff).log2() / 7.0).clamp(-1.0, 1.0))), None);
    let peak = |res: f32| 20.0 * response(1.0, res, &taps).log10();
    let from_y = |py: f32| {
        let db = lo + (bottom - py) / (bottom - top) * (hi - lo);
        let (mut a, mut b) = (0.0f32, 1.0f32);
        for _ in 0..12 {
            let m = 0.5 * (a + b);
            if peak(m) < db { a = m } else { b = m }
        }
        0.5 * (a + b)
    };
    h.handle(pos2(x(cutoff), y(peak(res))), 9.0, Some((CUTOFF, &hz_at)), Some((RES, &from_y)));
}
