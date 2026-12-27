//! The recording as a score: one line per partial, as thick as it is strong. Grains are the lenses
//! that read it, at the place and pitch where they are reading right now.

use crate::sources::{DRAWN, WORDS, partial};
use crate::{GRAINS, POSITION, SHAPE, SIZE, SOURCE, SPRAY, TONE, window};
use ct_ui::{Align2, Color32, Hero, Pos2, Rect, egui::Stroke, pos2, vec2};

const LOW: f32 = 40.0;
const HIGH: f32 = 14_000.0;

pub fn hero(h: &mut Hero) {
    let r = Rect::from_min_max(h.rect.min + vec2(34.0, 2.0), h.rect.max - vec2(8.0, 20.0));
    let source = h.p(SOURCE) as usize;
    let f0 = if h.slot(0) > 0.0 { h.slot(0) } else { 130.8 };
    let tone = h.p(TONE);
    let x = |p: f32| r.left() + p.clamp(0.0, 1.0) * r.width();
    let y = |hz: f32| r.bottom() - (hz.clamp(LOW, HIGH) / LOW).ln() / (HIGH / LOW).ln() * r.height();
    // The recording.
    let steps = 48;
    let top = (0..DRAWN).filter_map(|k| partial(source, k, f0, 0.5)).fold(1e-6f32, |m, p| m.max(p.1));
    // One flat tint, so that pieces of a line may overlap without showing seams.
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * 0.36) as u8;
    let (field, ink) = (h.th.field, h.th.ink);
    let pale = Color32::from_rgb(mix(field.r(), ink.r()), mix(field.g(), ink.g()), mix(field.b(), ink.b()));
    for k in 0..DRAWN {
        let mut line: Vec<(Pos2, f32)> = Vec::with_capacity(steps + 1);
        let at = |k: usize| partial(source, k, f0, 0.5).map_or(f0, |p| y(f0 * p.0));
        let gap = if k == 0 { 20.0 } else { (at(k - 1) - at(k)).abs().max(2.0) };
        for s in 0..=steps {
            let p = s as f32 / steps as f32;
            let Some((ratio, a, _)) = partial(source, k, f0, p) else { break };
            let hz = f0 * ratio;
            if hz > HIGH * 0.95 {
                break;
            }
            // Tone takes the top away here as it does in the sound.
            let cut = 1.0 / (1.0 + (hz / tone).powi(4)).sqrt();
            let db = 20.0 * (a * cut / top).max(1e-6).log10();
            // Lines never touch, however close the partials are.
            line.push((pos2(x(p), y(hz)), (((db + 56.0) / 56.0).clamp(0.0, 1.0).powf(1.5) * 7.0).min(0.55 * gap)));
        }
        for w in line.windows(2) {
            let t = 0.5 * (w[0].1 + w[1].1);
            if t > 0.25 {
                h.ui.painter().line_segment([w[0].0, w[1].0 + vec2(0.5, 0.0)], Stroke::new(t, pale));
            }
        }
    }
    // What the sounding grains are doing.
    let shape = h.p(SHAPE);
    let alive = h.slot(1).max(0.0);
    // Many lenses overlap, so each gets paler as they multiply.
    let alpha = 0.16 + 0.55 / (1.0 + alive / 25.0);
    let mut shown = false;
    for k in 0..GRAINS {
        let v = |c: usize| h.sh.viz.curve(c, k);
        let (at, span, height, hz) = (v(0), v(1), v(2), v(3));
        // Height follows loudness in decibels, over a range of 60.
        let loud = 1.0 + 20.0 * height.max(1e-6).log10() / 60.0;
        if loud > 0.0 {
            shown = true;
            lens(h, x(at), y(hz), (span.abs() * r.width()).max(5.0), loud.min(1.0) * 14.0, shape, alpha, r);
        }
    }
    // Where new grains will start, and how far they scatter.
    let (place, spray) = (h.p(POSITION), h.p(SPRAY));
    let band = Rect::from_min_max(pos2(x(place - 0.5 * spray), r.bottom() + 1.0), pos2(x(place + 0.5 * spray), r.bottom() + 4.0));
    h.block(band, 1.0, ink);
    h.segment(pos2(x(place), r.top()), pos2(x(place), r.bottom() + 4.0), 1.5, 0.9);
    if !shown {
        // At rest, one grain shows its size and shape.
        let w = h.p(SIZE) * 0.001 * 48_000.0 / 131_072.0 * r.width();
        lens(h, x(place), y(f0), w.max(5.0), 15.0, shape, 0.75, r);
    }
    for (hz, name) in [(100.0, "100"), (1_000.0, "1k"), (10_000.0, "10k")] {
        h.note(pos2(r.left() - 8.0, y(hz)), Align2::RIGHT_CENTER, name);
    }
    if shown {
        h.note(pos2(r.right(), r.bottom() - 2.0), Align2::RIGHT_BOTTOM, format!("{alive:.0} grains"));
    }
    let words = WORDS[source.min(5)];
    let base = h.rect.bottom() + 3.0;
    h.note(pos2(r.left(), base), Align2::LEFT_BOTTOM, words[0]);
    h.note(pos2(r.center().x, base), Align2::CENTER_BOTTOM, words[1]);
    h.note(pos2(r.right(), base), Align2::RIGHT_BOTTOM, words[2]);
    let to_place = |px: f32| (px - r.left()) / r.width();
    let to_tone = |py: f32| LOW * (HIGH / LOW).powf((r.bottom() - py) / r.height());
    h.handle(pos2(x(place), y(tone)), 8.0, Some((POSITION, &to_place)), Some((TONE, &to_tone)));
}

#[allow(clippy::too_many_arguments)]
fn lens(h: &mut Hero, cx: f32, cy: f32, w: f32, tall: f32, shape: f32, alpha: f32, r: Rect) {
    let c = h.th.ink_a(alpha);
    for sign in [-1.0, 1.0] {
        let pts: Vec<Pos2> = (0..=18)
            .map(|k| {
                let t = k as f32 / 18.0;
                pos2((cx + (t - 0.5) * w).clamp(r.left(), r.right()), (cy + sign * tall * window(t, shape)).clamp(r.top(), r.bottom()))
            })
            .collect();
        h.fill(&pts, cy, c);
    }
}
