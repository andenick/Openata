//! Impulse responses as landscapes. Place A lies far behind, place B in the middle, the blend in
//! front. The sound that is in the space right now travels over the front ridge from left to right.

use crate::*;
use ct_ui::{Align2, Hero, Pos2, pos2};

const FLOOR: f32 = -60.0;
const POINTS: usize = 200;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let sh = h.sh;
    let s = settle(spec(|i| h.p(i)), h.sr());
    let whos = [Some(0), Some(1), None];
    // The view ends where the longest of the three does.
    let mut view = 0.25f32;
    for k in 1..=100 {
        let t = LONGEST_S * (k as f32 / 100.0).powi(2);
        if whos.iter().any(|w| s.outline(*w, t) > FLOOR) {
            view = 1.05 * t.max(0.25);
        }
    }
    let view = view.min(LONGEST_S);
    let ground = r.bottom() - 20.0;
    let (rise, lean) = (22.0, 24.0);
    let tall = ground - r.top() - 2.0 * rise - 24.0;
    let wide = r.width() - 2.0 * lean;
    // Early time gets more room than late time.
    let x_of = |t: f32| r.left() + (t / view).clamp(0.0, 1.0).sqrt() * wide;
    let left = r.left();
    let t_of = move |x: f32| ((x - left) / wide).clamp(0.0, 1.0).powi(2) * view;
    let at = |k: usize| view * (k as f32 / POINTS as f32).powi(2);
    let height = |db: f32| ((db - FLOOR) / (8.0 - FLOOR)).clamp(0.0, 1.0) * tall;
    let mut past = [0.0f32; viz::HIST];
    sh.viz.history(0).latest(&mut past);
    let mut slope = vec![];
    let papers = [h.th.field_lo, h.th.field, h.th.field_hi];
    for (row, who) in whos.iter().enumerate() {
        let off = (2 - row) as f32;
        let base = ground - off * rise;
        let side = left + off * lean;
        let front = row == 2;
        let ridge: Vec<Pos2> = (0..=POINTS)
            .map(|k| {
                let t = at(k);
                let db = if front {
                    // The front ridge is the response that is playing, spike by spike.
                    let col = (t / LONGEST_S).cbrt() * (viz::CURVE - 1) as f32;
                    let c = |i: usize| sh.viz.curve(0, i.min(viz::CURVE - 1));
                    let v = c(col as usize) + col.fract() * (c(col as usize + 1) - c(col as usize));
                    // Noise peaks stand about 5 dB above its level.
                    v * 90.0 - 77.0
                } else {
                    s.outline(*who, t)
                };
                pos2(side + k as f32 / POINTS as f32 * wide, base - height(db))
            })
            .collect();
        h.fill(&ridge, base, papers[row]);
        if front {
            let lit: Vec<Pos2> = ridge
                .iter()
                .enumerate()
                .map(|(k, p)| {
                    let back = (at(k) / PUSH_S) as usize;
                    let v = if back < viz::HIST { past[viz::HIST - 1 - back] } else { 0.0 };
                    pos2(p.x, base - (base - p.y) * v)
                })
                .collect();
            let ink = h.th.ink;
            h.fill(&lit, base, ink);
        }
        // Only the ridge itself gets a line; where it lies on the ground there is nothing to see.
        for part in ridge.split(|p| p.y > base - 0.5).filter(|p| p.len() > 1) {
            let foot = |p: Pos2| pos2(p.x, base);
            let mut line = part.to_vec();
            line.insert(0, foot(part[0]));
            line.push(foot(part[part.len() - 1]));
            h.line_a(if front { line } else { part.to_vec() }, if front { 2.0 } else { 1.5 }, if front { 1.0 } else { 0.55 });
        }
        if front {
            slope = ridge;
        }
    }
    h.segment(pos2(left, ground), pos2(left + wide, ground), 1.5, 1.0);
    let step = [0.05, 0.1, 0.25, 0.5, 1.0, 2.0].into_iter().find(|s| view / s <= 5.0).unwrap_or(2.0);
    let mut t = 0.0;
    while t < view * 0.97 {
        let text = if t == 0.0 {
            "0".to_string()
        } else if t < 0.99 {
            format!("{:.0} ms", t * 1000.0)
        } else {
            format!("{t} s")
        };
        let x = x_of(t);
        h.segment(pos2(x, ground), pos2(x, ground + 4.0), 1.0, 0.8);
        h.note(pos2(x, r.bottom() + 2.0), if t == 0.0 { Align2::LEFT_BOTTOM } else { Align2::CENTER_BOTTOM }, text);
        t += step;
    }
    // Morph as a path between the two names.
    let y = r.top() + 4.0;
    let b = h.note(pos2(r.right(), y), Align2::RIGHT_CENTER, NAMES[s.b.min(9)]);
    let (x1, x0) = (b.left() - 16.0, b.left() - 156.0);
    h.note(pos2(x0 - 16.0, y), Align2::RIGHT_CENTER, NAMES[s.a.min(9)]);
    h.segment(pos2(x0, y), pos2(x1, y), 1.5, 0.6);
    h.handle(pos2(x0 + s.morph * (x1 - x0), y), 6.0, Some((MORPH, &move |x| ((x - x0) / (x1 - x0)).clamp(0.0, 1.0))), None);
    let secs = rt60(&s).min(s.cut);
    let time = if secs < 1.0 { format!("{:.0} ms", secs * 1000.0) } else { format!("{secs:.1} s") };
    let t = h.title(pos2(left, y), Align2::LEFT_CENTER, time);
    let how = if s.reverse { "reversed" } else if secs == s.cut { "cut off" } else { "to 60 dB down" };
    h.note(pos2(t.right() + 8.0, y), Align2::LEFT_CENTER, how);
    // Drag the far slope to stretch it.
    if !s.reverse {
        let end = (1..=POINTS).rev().map(at).find(|t| s.outline(None, *t) > -36.0).unwrap_or(0.1);
        if end < s.cut - 0.03 {
            let now = h.p(DECAY);
            let k = ((end / view).sqrt() * POINTS as f32).round() as usize;
            // Sit on the ridge, above any gap between echoes.
            let y = slope[k.saturating_sub(4)..(k + 5).min(slope.len())].iter().fold(ground, |m, p| m.min(p.y));
            h.handle(pos2(x_of(end), y), 6.0, Some((DECAY, &move |x| (now * t_of(x) / end).clamp(0.2, 5.0))), None);
        }
    }
}
