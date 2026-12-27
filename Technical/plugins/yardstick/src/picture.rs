//! The reference's normal range as a pale river, the mix as a dark line through it.

use crate::dsp::{BANDS, MIX, reference, smooth};
use crate::*;
use ct_dsp::meter::ThirdOctave;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, theme, vec2};

/// Visible range in dB around the reference's own middle; mixes fall short more than they stick out.
const TOP: f32 = 15.0;
const BOTTOM: f32 = -21.0;
/// Points drawn between two bands.
const FINE: usize = 5;

/// Catmull-Rom through the bands, so that 31 values read as a curve.
fn fine(x: &[f32; BANDS]) -> Vec<f32> {
    let at = |i: isize| x[i.clamp(0, BANDS as isize - 1) as usize];
    (0..=(BANDS - 1) * FINE)
        .map(|k| {
            let (i, t) = ((k / FINE) as isize, (k % FINE) as f32 / FINE as f32);
            let [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
            b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
        })
        .collect()
}

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let plot = Rect::from_min_max(pos2(r.left(), r.top() + 22.0), pos2(r.right() - 176.0, r.bottom() - 16.0));
    let s = (h.p(SLOT) as usize).min(2);
    let oct = h.p(SMOOTH);
    // Two dB per octave of tilt make a finished mix run level.
    let tilt = |b: usize| 2.0 * (ThirdOctave::center_hz(b) / 1000.0).log2();
    let v = &h.sh.viz;
    let bands = reference(v, s, oct);
    let raw: [f32; BANDS] = std::array::from_fn(|b| v.curve(MIX, b));
    let heard = h.slot(slot::MIX_SECONDS) > 0.0 && raw[17] > -99.0;
    let centre = (7..=23).map(|b| bands[1][b] + tilt(b)).sum::<f32>() / 17.0;
    let level = |x: &[f32; BANDS]| fine(&std::array::from_fn(|b| x[b] + tilt(b) - centre));
    let [lo, mid, hi] = bands.each_ref().map(level);
    let mix = level(&smooth(&raw, oct));

    let n = mid.len() - 1;
    let x = |k: usize| plot.left() + k as f32 / n as f32 * plot.width();
    let y = |d: f32| plot.bottom() - ((d - BOTTOM) / (TOP - BOTTOM)).clamp(0.0, 1.0) * plot.height();
    let back = h.th.field_lo;
    h.block(plot, 3.0, back);
    let pale = h.th.field_hi;
    between(h, (0..=n).map(|k| (x(k), y(hi[k]), y(lo[k]))), pale);
    for d in [-18, -12, -6, 0, 6, 12] {
        let yy = y(d as f32);
        h.segment(pos2(plot.left(), yy), pos2(plot.right(), yy), 1.0, if d == 0 { 0.3 } else { 0.12 });
        small(h, pos2(plot.right() + 5.0, yy), Align2::LEFT_CENTER, if d > 0 { format!("+{d}") } else { d.to_string() });
    }
    for (b, name) in [(4, "50"), (7, "100"), (10, "200"), (14, "500"), (17, "1k"), (20, "2k"), (24, "5k"), (27, "10k")] {
        small(h, pos2(x(b * FINE), r.bottom() + 2.0), Align2::CENTER_BOTTOM, name.into());
    }
    let pts = |c: &[f32]| -> Vec<Pos2> { c.iter().enumerate().map(|(k, d)| pos2(x(k), y(*d))).collect() };
    h.line_a(pts(&mid), 1.5, 0.45);

    if heard {
        let dark = h.th.ink_a(0.62);
        between(h, (0..=n).map(|k| (x(k), y(mix[k].max(hi[k])), y(hi[k]))), dark);
        between(h, (0..=n).map(|k| (x(k), y(lo[k]), y(mix[k].min(lo[k])))), dark);
        // Only the visible part: a line along the edge would look like a reading.
        let mut run = vec![];
        for (k, d) in mix.iter().enumerate() {
            if (BOTTOM..TOP).contains(d) {
                run.push(pos2(x(k), y(*d)));
            } else {
                h.line(std::mem::take(&mut run), 3.0);
            }
        }
        h.line(run, 3.0);
        offenders(h, plot, &mix, &lo, &mid, &hi, &x, &y);
    }

    // What the pale band is.
    let name = ["A", "B", "C"][s];
    let secs = h.slot(slot::SECONDS);
    let head = if h.slot(slot::CAPTURING) > 0.5 {
        format!("Capturing into {name}: {secs:.0} s")
    } else if secs > 0.0 {
        format!("Against reference {name}, {secs:.0} s captured")
    } else {
        "Against a typical finished mix".into()
    };
    let t = h.title(pos2(r.left(), r.top() - 3.0), Align2::LEFT_TOP, head);
    if secs <= 0.0 && h.slot(slot::CAPTURING) < 0.5 {
        h.note(pos2(t.right() + 12.0, t.bottom() - 2.0), Align2::LEFT_BOTTOM, format!("Slot {name} is empty. Play a reference and switch on Capture"));
    }
    readings(h, Rect::from_min_max(pos2(r.right() - 132.0, r.top()), r.max), heard, secs > 0.0);
}

/// Filled area between two curves given as (x, top, bottom).
fn between(h: &mut Hero, edge: impl Iterator<Item = (f32, f32, f32)>, colour: ct_ui::Color32) {
    let mut m = ct_ui::egui::Mesh::default();
    for (k, (x, a, b)) in edge.enumerate() {
        m.colored_vertex(pos2(x, a), colour);
        m.colored_vertex(pos2(x, b), colour);
        if k > 0 {
            let b = 2 * k as u32;
            m.add_triangle(b - 2, b - 1, b);
            m.add_triangle(b - 1, b, b + 1);
        }
    }
    h.ui.painter().add(ct_ui::egui::Shape::mesh(m));
}

fn small(h: &mut Hero, p: Pos2, a: Align2, t: String) {
    let c = h.th.ink_a(0.8);
    h.ui.painter().text(p, a, t, theme::regular(11.0), c);
}

/// Names the two largest excursions out of the band.
#[allow(clippy::too_many_arguments)]
fn offenders(h: &mut Hero, plot: Rect, mix: &[f32], lo: &[f32], mid: &[f32], hi: &[f32], x: &dyn Fn(usize) -> f32, y: &dyn Fn(f32) -> f32) {
    let mut found: Vec<(f32, usize)> = vec![];
    let mut best: Option<(f32, usize)> = None;
    // 40 Hz to 16 kHz, like the meters.
    for k in 3 * FINE..=29 * FINE {
        let over = (mix[k] - hi[k]).max(0.0) + (mix[k] - lo[k]).min(0.0);
        if over == 0.0 {
            found.extend(best.take());
        } else if best.is_none_or(|b| over.abs() > b.0.abs()) {
            best = Some((over, k));
        }
    }
    found.extend(best);
    found.retain(|f| f.0.abs() > 0.5);
    found.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    let mut used: Vec<Rect> = vec![];
    for (over, k) in found {
        let hz = 20.0 * 1000f32.powf(k as f32 / (mix.len() - 1) as f32);
        let hz = if hz >= 1000.0 { format!("{:.1} kHz", hz / 1000.0) } else { format!("{:.0} Hz", (hz / 5.0).round() * 5.0) };
        let text = format!("{:+.0} dB at {hz}", mix[k] - mid[k]);
        let half = 50.0;
        let cx = x(k).clamp(plot.left() + half + 4.0, plot.right() - half - 4.0);
        // Beyond the highest or lowest point under the label, on the side where the mix left.
        let span = |f: fn(f32, f32) -> f32, c: &[f32], start: f32| (0..mix.len()).filter(|i| (x(*i) - cx).abs() < half + 2.0).fold(start, |a, i| f(a, c[i]));
        let above = y(span(f32::max, mix, -99.0).max(span(f32::max, hi, -99.0))) - 13.0;
        let below = y(span(f32::min, mix, 99.0).min(span(f32::min, lo, 99.0))) + 13.0;
        // The side where the mix left, unless the label would fall off the edge there.
        let (first, other) = if over > 0.0 { (above, below) } else { (below, above) };
        let fits = |v: f32| v > plot.top() + 8.0 && v < plot.bottom() - 8.0;
        let cy = if fits(first) || !fits(other) { first } else { other }.clamp(plot.top() + 9.0, plot.bottom() - 9.0);
        let g = Rect::from_center_size(pos2(cx, cy), vec2(2.0 * half, 15.0));
        if used.iter().any(|u| u.expand(4.0).intersects(g)) {
            continue;
        }
        // A plate where the label had no room outside the curve.
        let plate = h.th.field_lo;
        h.block(g, 2.0, plate);
        h.note(pos2(cx, cy), Align2::CENTER_CENTER, text);
        used.push(g);
        if used.len() == 2 {
            break;
        }
    }
}

fn readings(h: &mut Hero, r: Rect, heard: bool, known: bool) {
    let inside = 100.0 - h.slot(slot::OUTSIDE);
    h.note(pos2(r.left(), r.top() - 1.0), Align2::LEFT_TOP, "Inside its range");
    h.number(pos2(r.left() - 1.0, r.top() + 13.0), Align2::LEFT_TOP, 32.0, if heard { format!("{inside:.0} %") } else { "--".into() });
    let rows = [("Loudness", slot::LOUDNESS_DIFF, "LU"), ("Punch", slot::PUNCH_DIFF, "dB"), ("Width", slot::WIDTH_DIFF, "dB")];
    for (k, (name, s, unit)) in rows.into_iter().enumerate() {
        let y = r.top() + 66.0 + 48.0 * k as f32;
        h.note(pos2(r.left(), y), Align2::LEFT_TOP, name);
        let t = if heard && known { format!("{:+.1} {unit}", h.slot(s)) } else { "--".into() };
        h.number(pos2(r.left(), y + 15.0), Align2::LEFT_TOP, 17.0, t);
    }
}
