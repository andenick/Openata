//! Loudness as a landscape with the target as its horizon; numbers and tonal balance beside it.

use crate::dsp::{BANDS, COLUMNS, NOTHING};
use crate::*;
use ct_dsp::meter::ThirdOctave;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

/// LU shown above and below the target.
const ABOVE: f32 = 10.0;
const BELOW: f32 = 26.0;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let split = r.right() - 270.0;
    landscape(h, Rect::from_min_max(r.min, pos2(split - 22.0, r.bottom())));
    numbers(h, Rect::from_min_max(pos2(split, r.top()), r.max));
}

fn landscape(h: &mut Hero, r: Rect) {
    let (target, tol, trim, limit) = (h.p(TARGET), h.p(TOLERANCE), h.p(TRIM), h.p(LIMIT));
    let sky = Rect::from_min_max(pos2(r.left(), r.top() + 14.0), pos2(r.right() - 34.0, r.bottom() - 18.0));
    let (hi, lo) = (target + ABOVE, target - BELOW);
    let y = |v: f32| sky.bottom() - ((v - lo) / (hi - lo)).clamp(0.0, 1.0) * sky.height();
    let back = h.th.field_lo;
    h.block(sky, 3.0, back);
    let band = Rect::from_min_max(pos2(sky.left(), y(target + tol)), pos2(sky.right(), y(target - tol)));
    let pale = h.th.field_hi;
    h.block(band, 0.0, pale);

    let v = &h.sh.viz;
    let col: Vec<[f32; 3]> = (0..COLUMNS).map(|i| std::array::from_fn(|k| v.curve(k, i) + trim)).collect();
    // `Viz` starts out as zeros, before the first measurement.
    let known = |c: &[f32; 3]| c[1] - trim > NOTHING + 1.0 && h.sh.viz.get(slot::SECONDS) > 0.0;
    let first = col.iter().position(known).unwrap_or(COLUMNS);
    // Until the span is full, what there is fills the width, so a short check is readable too.
    let whole = h.slot(slot::SHOWN).max(SPANS[0]);
    let shown = (COLUMNS - first).max((COLUMNS as f32 * 4.0 / whole) as usize).clamp(4, COLUMNS);
    let x = |i: usize| sky.right() - (COLUMNS - 1 - i) as f32 / (shown - 1) as f32 * sky.width();
    let ridge = |k: usize| -> Vec<Pos2> { (first..COLUMNS).map(|i| pos2(x(i), y(col[i][k]))).collect() };
    let (far, near) = (ridge(1), ridge(0));
    let (light, ink) = (h.th.ink_a(0.28), h.th.ink);
    h.fill(&far, sky.bottom(), light);
    h.fill(&near, sky.bottom(), ink);

    // The horizon: ink against the sky, field colour where the land has risen past it.
    let yt = y(target);
    h.segment(pos2(sky.left(), yt), pos2(sky.right(), yt), 1.5, 1.0);
    let field = h.th.field_hi;
    let mut run: Option<f32> = None;
    for (k, p) in near.iter().enumerate() {
        let under = p.y < yt - 0.5;
        match (under, run) {
            (true, None) => run = Some(p.x),
            (false, Some(a)) => {
                h.block(Rect::from_min_max(pos2(a, yt - 0.75), pos2(p.x, yt + 0.75)), 0.0, field);
                run = None;
            }
            (true, Some(a)) if k + 1 == near.len() => h.block(Rect::from_min_max(pos2(a, yt - 0.75), pos2(p.x, yt + 0.75)), 0.0, field),
            _ => {}
        }
    }
    // Peaks over the limit, along the top.
    for (i, c) in col.iter().enumerate().skip(first) {
        if c[2] > limit {
            h.segment(pos2(x(i), r.top()), pos2(x(i), r.top() + 9.0), 2.0, 1.0);
        }
    }
    let n = h.slot(slot::OVERS);
    if n > 0.0 && first < COLUMNS {
        let t = if n > 999.0 { "999+".into() } else { format!("{n:.0}") };
        h.note(pos2(r.right(), r.top() - 3.0), Align2::RIGHT_TOP, format!("{t} over"));
    }
    // Scale on the right, target in bold.
    let step = 6.0;
    for k in [-4i32, -3, -2, -1, 1] {
        let v = target + k as f32 * step;
        h.segment(pos2(sky.right(), y(v)), pos2(sky.right() + 4.0, y(v)), 1.0, 0.6);
        h.note(pos2(r.right(), y(v)), Align2::RIGHT_CENTER, format!("{v:.0}"));
    }
    h.title(pos2(r.right(), yt), Align2::RIGHT_CENTER, format!("{target:.0}"));
    let base = r.bottom() + 2.0;
    h.note(pos2(sky.left(), base), Align2::LEFT_BOTTOM, if shown == COLUMNS && whole >= 60.0 { format!("{:.0} min ago", whole / 60.0) } else { format!("{:.0} s ago", whole * shown as f32 / COLUMNS as f32) });
    h.note(pos2(sky.right(), base), Align2::RIGHT_BOTTOM, if h.on(MEASURE) { "now" } else { "held" });
    h.note(pos2(sky.center().x, base), Align2::CENTER_BOTTOM, "dark: 3 s loudness   light: 0.4 s");
}

fn numbers(h: &mut Hero, r: Rect) {
    let i = h.slot(slot::INTEGRATED);
    let heard = h.slot(slot::SECONDS) > 0.0 && i > -70.0;
    let or = |ok: bool, t: String| if ok { t } else { "--".into() };
    let big = h.number(pos2(r.left() - 2.0, r.top() - 8.0), Align2::LEFT_TOP, 44.0, or(heard, format!("{i:.1}")));
    let x = big.right() + 12.0;
    h.title(pos2(x, r.top()), Align2::LEFT_TOP, "LUFS integrated");
    let d = -h.slot(slot::TO_TARGET);
    let word = match d {
        _ if !heard => "Play something".to_string(),
        d if d.abs() <= h.p(TOLERANCE) => "On target".into(),
        d if d > 0.0 => format!("{d:.1} LU too loud"),
        d => format!("{:.1} LU too quiet", -d),
    };
    h.note(pos2(x, r.top() + 19.0), Align2::LEFT_TOP, word);

    let tp = h.slot(slot::TRUE_PEAK);
    let corr = h.slot(slot::CORRELATION_AVG);
    let secs = h.slot(slot::SECONDS);
    let cells = [
        ("Range LU", or(heard && secs >= 3.5, format!("{:.1}", h.slot(slot::RANGE)))),
        ("Peak dBTP", or(tp > -100.0 && secs > 0.0, format!("{tp:+.1}"))),
        ("Correlation", or(heard, format!("{corr:+.2}"))),
        ("In mono LU", or(heard, format!("{:+.1}", h.slot(slot::MONO_CHANGE)))),
    ];
    let w = r.width() / 4.0;
    for (k, (name, value)) in cells.into_iter().enumerate() {
        let x = r.left() + k as f32 * w;
        h.note(pos2(x, r.top() + 50.0), Align2::LEFT_TOP, name);
        let at = pos2(x, r.top() + 65.0);
        if k == 1 && tp > h.p(LIMIT) && secs > 0.0 {
            // A broken limit is the one reading that must not be overlooked.
            let g = h.number(at, Align2::LEFT_TOP, 17.0, &value);
            let (ink, pale) = (h.th.ink, h.th.field_hi);
            h.block(g.expand2(vec2(5.0, 1.0)), 2.0, ink);
            h.ui.painter().text(at, Align2::LEFT_TOP, value, ct_ui::theme::mono(17.0), pale);
        } else {
            h.number(at, Align2::LEFT_TOP, 17.0, value);
        }
    }

    // Tonal balance: average as bars, now as a line.
    let s = Rect::from_min_max(pos2(r.left(), r.top() + 98.0), pos2(r.right(), r.bottom() - 16.0));
    let slope = h.p(SLOPE) - 3.0;
    let level = |h: &Hero, k: usize| h.sh.viz.curve(3, k) + slope * (ThirdOctave::center_hz(k % BANDS) / 1000.0).log2();
    let loudest = (0..BANDS).map(|b| level(h, b)).fold(-200.0, f32::max);
    // The picture shows shape, so the loudest band sits just under the top.
    let top = loudest + 6.0;
    let y = |v: f32| s.bottom() - ((v - top + 54.0) / 54.0).clamp(0.0, 1.0) * s.height();
    let back = h.th.field_lo;
    h.block(s, 3.0, back);
    let bw = s.width() / BANDS as f32;
    if heard {
        for b in 0..BANDS {
            let bar = Rect::from_min_max(pos2(s.left() + b as f32 * bw + 1.0, y(level(h, b))), pos2(s.left() + (b + 1) as f32 * bw - 1.0, s.bottom()));
            let c = h.th.ink_a(0.42);
            h.block(bar, 0.0, c);
        }
        let pts = (0..BANDS).map(|b| pos2(s.left() + (b as f32 + 0.5) * bw, y(level(h, BANDS + b)))).collect();
        h.line(pts, 2.0);
    }
    for (b, name) in [(4, "50"), (7, "100"), (12, "300"), (17, "1k"), (22, "3k"), (27, "10k")] {
        h.ui.painter().text(
            pos2(s.left() + (b as f32 + 0.5) * bw, r.bottom() + 2.0),
            Align2::CENTER_BOTTOM,
            name,
            ct_ui::theme::regular(11.0),
            h.th.ink,
        );
    }
}
