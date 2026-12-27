//! The filter as a leaf, the harmonics of the note as its hairs.

use crate::*;
use ct_ui::{Align2, Hero, Pos2, pos2};

const LO: f32 = -45.0;
const HI: f32 = 27.0;

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let floor = full.bottom() - 18.0;
    let ruler = full.top() + 7.0;
    let y = |db: f32| floor - (db.clamp(LO, HI) - LO) / (HI - LO) * (floor - ruler - 14.0);
    let k = loop_gain(h.p(RES));
    let (cut, reach, acc) = (h.p(CUTOFF), h.p(ENV), h.p(ACCENT));
    let gain = move |hz: f32, cut: f32, k: f32| 20.0 * (gain_at(hz, cut, k, LOOP_HP) * (1.0 + 0.11 * k)).max(1e-6).log10();
    let curve = |h: &Hero, cut: f32, k: f32| -> Vec<Pos2> {
        (0..=560)
            .map(|i| full.left() + full.width() * i as f32 / 560.0)
            .map(|x| pos2(x, y(gain(h.freq_x(x), cut, k))))
            .take_while(|p| p.y < floor - 0.5)
            .collect()
    };
    let (live, live_k, amp, pitch) = (h.slot(0), h.slot(1), h.slot(3), h.slot(4));
    let sounding = live > 0.0 && amp > 0.004;
    let pitch = if pitch > 5.0 { pitch } else { 65.4 };

    // Where an ordinary hit throws the filter, one outline for every quarter of the way back.
    for q in 0..4 {
        let env = 1.0 - q as f32 / 4.0;
        let pts = curve(h, cut * semis(reach * env), k);
        h.line_a(pts, 1.0, 0.3);
    }
    // The last accent, fading; or where one would land.
    let hit = (cut * semis(reach)).min(19_000.0);
    let sting = (cut * semis(reach + ACCENT_REACH * acc)).min(19_000.0);
    let (ghost, age) = (h.slot(5), h.slot(6));
    let at = if age > 0.05 { ghost } else { sting };
    if acc > 0.02 {
        for d in curve(h, at, k).chunks(11) {
            h.line_a(d[..d.len().min(7)].to_vec(), 1.5, 0.4 + 0.6 * age);
        }
    }
    // Harmonics of the note, as loud as they leave the filter.
    let (now, now_k) = if sounding { (live, live_k) } else { (cut, k) };
    let square = h.p(WAVE);
    let mut n = 1.0;
    while n * pitch < 16_000.0 && n < 240.0 {
        let hz = n * pitch;
        // Saw minus a copy of itself nearly half a turn later.
        let a = std::f32::consts::TAU * n * 0.47;
        let src = ((1.0 - square * a.cos()).powi(2) + (square * a.sin()).powi(2)).sqrt() / n;
        let level = 20.0 * src.max(1e-5).log10() + if sounding { 20.0 * amp.max(1e-4).log10() } else { 0.0 };
        let (x, heavy) = (h.x_freq(hz), if n < 24.0 { 2.0 } else { 1.0 });
        if !sounding {
            // What a hit will let through.
            let top = y(gain(hz, hit, k) + level);
            if top < floor - 1.0 {
                h.segment(pos2(x, floor), pos2(x, top), heavy, 0.22);
            }
        }
        let top = y(gain(hz, now, now_k) + level);
        if top < floor - 1.0 && hz > 20.0 {
            h.segment(pos2(x, floor), pos2(x, top), heavy, 0.8);
        }
        n += 1.0;
    }
    let pts = curve(h, now, now_k);
    let shade = h.th.ink_a(0.1);
    h.fill(&pts, floor, shade);
    h.line(pts, 3.5);
    // Ticks along the floor.
    h.segment(pos2(full.left(), floor), pos2(full.right(), floor), 1.0, 0.5);
    for (hz, name) in [(50.0, "50 Hz"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k")] {
        let x = h.x_freq(hz);
        h.note(pos2(x, full.bottom() + 2.0), Align2::CENTER_BOTTOM, name);
    }
    // Cutoff and resonance under one finger; env amount on the axis.
    let left = full.left();
    let hz_at = move |px: f32| 20.0 * 1000f32.powf(((px - left) / full.width()).clamp(0.0, 1.0));
    let top = |r: f32| y(gain(cut, cut, loop_gain(r)));
    let res_at = |py: f32| {
        // The curve's height at the cutoff has no simple inverse; walk it.
        (0..=100).map(|i| i as f32 / 100.0).min_by(|a, b| (top(*a) - py).abs().total_cmp(&(top(*b) - py).abs())).unwrap_or(0.5)
    };
    // How far a hit and an accent throw the filter, as a ruler along the top.
    let (x0, x1, x2) = (h.x_freq(cut), h.x_freq(hit), h.x_freq(sting));
    h.segment(pos2(x0, ruler), pos2(x0, top(h.p(RES))), 1.0, 0.35);
    h.segment(pos2(x0, ruler), pos2(x1, ruler), 3.0, 1.0);
    if x2 > x1 + 18.0 {
        let mut x = x1 + 10.0;
        while x < x2 {
            h.segment(pos2(x, ruler), pos2((x + 6.0).min(x2), ruler), 1.5, 0.9);
            x += 10.0;
        }
        if x2 > x1 + 60.0 {
            h.note(pos2(x2, ruler + 5.0), Align2::RIGHT_TOP, "accent");
        }
    }
    if x0 > full.left() + 90.0 {
        h.note(pos2(x0 - 8.0, ruler), Align2::RIGHT_CENTER, "rest");
    }
    if x1 - x0 > 60.0 {
        h.note(pos2(x1 - 12.0, ruler + 5.0), Align2::RIGHT_TOP, "hit");
    }
    h.handle(pos2(x1, ruler), 7.0, Some((ENV, &|x| 12.0 * (hz_at(x) / cut).max(1.0).log2())), None);
    let c = pos2(h.x_freq(cut), top(h.p(RES)));
    h.handle(c, 8.0, Some((CUTOFF, &hz_at)), Some((RES, &res_at)));
}
