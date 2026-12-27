//! The kit as a score: one column per drum, pitch upwards, time to the right.

use crate::*;
use ct_ui::{Align2, Hero, Pos2, pos2};

const LOW: f32 = 32.0;
const HIGH: f32 = 18_000.0;
/// Longest time a column shows.
const SPAN: f32 = 2200.0;

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let (top, floor) = (full.top() + 2.0, full.bottom() - 34.0);
    let margin = 34.0;
    let y = move |hz: f32| floor - (hz.max(1.0) / LOW).ln() / (HIGH / LOW).ln() * (floor - top);
    let width = (full.width() - margin) / 8.0;
    let inner = width - 26.0;
    // Half a drum is over in 50 ms, so time is logarithmic.
    let x = move |ms: f32| ((1.0 + ms / 8.0).ln() / (1.0f32 + SPAN / 8.0).ln()).min(1.0) * inner;
    let ms_at = move |px: f32| (((px / inner).clamp(0.0, 1.0) * (1.0f32 + SPAN / 8.0).ln()).exp() - 1.0) * 8.0;
    for (hz, name) in [(50.0, "50"), (200.0, "200"), (1000.0, "1k"), (5000.0, "5k")] {
        h.segment(pos2(full.left() + margin - 6.0, y(hz)), pos2(full.right(), y(hz)), 1.0, 0.13);
        h.note(pos2(full.left(), y(hz)), Align2::LEFT_CENTER, name);
    }
    let values: Vec<f32> = (0..PARAMS.len()).map(|i| h.p(i)).collect();
    let get = |i: usize| values[i];
    let toms = [41u8, 43, 45, 47, 48, 50];
    for d in 0..8 {
        let left = full.left() + margin + d as f32 * width + 6.0;
        let (age, vel) = (h.slot(d), h.slot(8 + d));
        let live = age >= 0.0;
        let quiet = get(level_param(d)) <= -35.9;
        let ink = if quiet { 0.2 } else if live { 1.0 } else { 0.78 };
        let stroke = Stroke { vel: if live { vel } else { 0.8 }, ..Stroke::default() };
        let main = Pad { drum: d, semis: 0.0, kind: 0 };
        let r = recipe(main, stroke, &get);
        // Noise: the band it fills, closing as it dies.
        let hiss = (r.noise + r.metal).min(1.0);
        if hiss + r.burst > 0.01 {
            let (lo, hi) = (y(r.band.0), y(r.band.1.min(HIGH)));
            let mid = 0.35 * lo + 0.65 * hi;
            let n = 40;
            let shut = |ms: f32| {
                let slow = if hiss > 0.01 { hiss.sqrt() * (-3.0 * ms / r.hiss_ms).exp() } else { 0.0 };
                slow.max(r.burst.min(1.0) * 0.8 * (-3.0 * ms / r.burst_ms).exp())
            };
            let mut upper = vec![];
            let mut lower = vec![];
            for k in 0..=n {
                let ms = ms_at(inner * k as f32 / n as f32);
                let mut open = shut(ms);
                // Each clapping hand is a notch of its own.
                if r.claps.0 > 0 && ms < r.claps.1 * r.claps.0 as f32 {
                    open = shut((ms % r.claps.1) * 1.2);
                }
                let px = left + x(ms);
                upper.push(pos2(px, mid + (hi - mid) * open));
                lower.push(pos2(px, mid + (lo - mid) * open));
            }
            let c = h.th.ink_a(0.45 * ink);
            band(h, &upper, &lower, c);
        }
        // Tone: a stroke along the falling pitch, as thick as it is loud.
        let bodies: &[f32] = if d == TOM { &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0] } else { &[0.0] };
        for &b in bodies {
            let pad = if d == TOM { pad(toms[b as usize]) } else { main };
            let r = recipe(pad, stroke, &get);
            for k in (0..4).rev() {
                let loud = r.amp[k];
                if loud < 0.02 || d == TOM && k > 0 && b != 2.0 {
                    continue;
                }
                let n = 88;
                let (mut upper, mut lower): (Vec<Pos2>, Vec<Pos2>) = (vec![], vec![]);
                let end = x(r.ms[k] * 0.75);
                for i in 0..=n {
                    let px = end * i as f32 / n as f32;
                    let ms = ms_at(px);
                    let bend = 1.0 + r.fall.iter().map(|(a, t)| if *a > 0.0 { a * (-ms / t).exp() } else { 0.0 }).sum::<f32>();
                    // Metal is pitch shaken at audio rate; the ripple is as deep as the shaking.
                    let shake = 1.9 * r.fm.1 * (-6.9 * ms / r.ms[1]).exp() * (px * 1.1).sin();
                    let c = y((r.hz * r.ratio[k] * bend).min(HIGH)) + if d == TOM && b != 2.0 { 0.0 } else { shake };
                    let half = (if d == TOM { 3.0 } else { 8.5 }) * loud.min(1.0).sqrt() * (-3.4 * ms / r.ms[k]).exp() + 0.4;
                    upper.push(pos2(left + px, c - half));
                    lower.push(pos2(left + px, c + half));
                }
                let c = h.th.ink_a(ink * if k == 0 { 1.0 } else { 0.5 } * if d == TOM && b != 2.0 { 0.55 } else { 1.0 });
                band(h, &upper, &lower, c);
            }
        }
        if live && x(age) < inner {
            h.segment(pos2(left + x(age), top), pos2(left + x(age), floor), 1.5, 0.8);
        }
        let mid = left + inner * 0.5 + 2.0;
        h.title(pos2(mid, floor + 6.0), Align2::CENTER_TOP, NAMES[d]);
        h.note(pos2(mid, full.bottom() + 3.0), Align2::CENTER_BOTTOM, PADS[d]);
        // Pitch and length under one finger.
        let (tune, long) = (PAIRS + 2 * d, PAIRS + 2 * d + 1);
        let sings = r.hz > 0.0 && d != CYMBAL;
        let (hz, ms) = if sings { (r.hz, r.ms[0] * 0.75) } else { (0.35f32.mul_add(r.band.0.ln(), 0.65 * r.band.1.ln()).exp().min(HIGH), r.hiss_ms * 0.75) };
        let (now, scale) = (get(tune), if sings || d == CLAP { 1.0 } else { 2.0 / 0.35 });
        let per = ms / get(long);
        let to_long = |px: f32| ms_at(px - left) / per;
        let y0 = y(hz);
        let to_tune = |py: f32| now + scale * 12.0 * ((y0 - py) / (floor - top) * (HIGH / LOW).ln() / std::f32::consts::LN_2);
        h.handle(pos2(left + x(ms).min(inner), y0), 6.0, Some((long, &to_long)), Some((tune, &to_tune)));
    }
}

/// Fill between two curves with the same x positions.
fn band(h: &mut Hero, upper: &[Pos2], lower: &[Pos2], c: ct_ui::Color32) {
    let mut m = ct_ui::egui::Mesh::default();
    for (k, (a, b)) in upper.iter().zip(lower).enumerate() {
        m.colored_vertex(*a, c);
        m.colored_vertex(*b, c);
        if k > 0 {
            let i = 2 * k as u32;
            m.add_triangle(i - 2, i - 1, i);
            m.add_triangle(i - 1, i, i + 1);
        }
    }
    h.ui.painter().add(ct_ui::egui::Shape::mesh(m));
}
