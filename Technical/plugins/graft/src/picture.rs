use crate::dsp::{HI, LO, MOST};
use crate::*;
use ct_ui::{Align2, Hero, Rect, pos2};

/// Two spectra come in from above and below, band by band, and are woven into the one between.
pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let field = Rect::from_min_max(pos2(r.left() + 104.0, r.top() - 4.0), pos2(r.right() - 4.0, r.bottom() - 10.0));
    let n = (h.p(BANDS) as usize).clamp(2, MOST);
    let swap = h.on(SWAP);
    let shift = h.p(FORMANT) / 12.0 * (n - 1) as f32 / (HI / LO).log2();
    let pitch = field.width() / n as f32;
    let x = |band: f32| field.left() + (band + 0.5) * pitch;
    let wide = (0.62 * pitch).min(16.0);

    // Lanes.
    let lane = 40.0;
    let (top, bottom) = (field.top() + lane, field.bottom() - lane);
    let mid = field.center().y;
    let half = 30.0;
    let size = |db: f32| ((db + 68.0) / 58.0).clamp(0.0, 1.0);
    let read = |h: &Hero, c: usize, k: usize| size(h.sh.viz.curve(c, k).min(0.0) + if h.sh.viz.curve(c, k) == 0.0 { -120.0 } else { 0.0 });

    for k in 0..n {
        let (voice, tune, out) = (read(h, 0, k), read(h, 1, k), read(h, 2, k));
        let xk = x(k as f32);
        // Voice thread: starts at the band it is taken from.
        let from = x(k as f32 - shift);
        if from > field.left() - 1.0 && from < field.right() + 1.0 {
            let v = read(h, 0, ((k as f32 - shift).round().max(0.0) as usize).min(n - 1));
            let (a, b) = (pos2(from, top + 2.0), pos2(xk, mid - half * out - 2.0));
            let bend = 0.45 * (b.y - a.y);
            let pts = (0..=12)
                .map(|i| {
                    let t = i as f32 / 12.0;
                    let u = 1.0 - t;
                    let (c, d) = (pos2(a.x, a.y + bend), pos2(b.x, b.y - bend));
                    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    pos2(w[0] * a.x + w[1] * c.x + w[2] * d.x + w[3] * b.x, w[0] * a.y + w[1] * c.y + w[2] * d.y + w[3] * b.y)
                })
                .collect();
            h.line_a(pts, 1.0 + 1.6 * v, 0.3 + 0.55 * v);
        }
        h.segment(pos2(xk, bottom - 2.0), pos2(xk, mid + half * out + 2.0), 1.0 + 1.6 * tune, 0.3 + 0.55 * tune);
        let (soft, ink) = (h.th.ink_a(0.45), h.th.ink);
        let w = 0.5 * wide;
        h.block(Rect::from_min_max(pos2(xk - w, top - 1.5 - (lane - 2.0) * voice), pos2(xk + w, top)), 1.5, soft);
        h.block(Rect::from_min_max(pos2(xk - w, bottom), pos2(xk + w, bottom + 1.5 + (lane - 2.0) * tune)), 1.5, soft);
        h.block(Rect::from_min_max(pos2(xk - w, mid - 1.0 - half * out), pos2(xk + w, mid + 1.0 + half * out)), 1.5, ink);
    }

    // Drag along the voice to move its spectrum under the result.
    let anchor = (0.5 * (n - 1) as f32).round();
    let per_band = 12.0 * (HI / LO).log2() / (n - 1) as f32;
    let start = x(anchor);
    let spot = pos2((start - shift * pitch).clamp(field.left(), field.right()), top + 9.0);
    h.handle(spot, 6.0, Some((FORMANT, &move |px| -(px - start) / pitch * per_band)), None);

    for (hz, name) in [(100.0f32, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k")] {
        let band = (hz / LO).ln() / (HI / LO).ln() * (n - 1) as f32;
        h.note(pos2(x(band), r.bottom() + 6.0), Align2::CENTER_BOTTOM, name);
    }

    // Who is who, and where it comes from.
    let fed = h.slot(3) > 0.5;
    let choice = h.p(CARRIER) as usize;
    let source = if choice == 0 && !fed && !swap { 1 } else { choice };
    let note = |n: i32| format!("{}{}", ROOTS[n.rem_euclid(12) as usize], n.div_euclid(12) - 1);
    let chord = CHORDS[h.p(CHORD) as usize].to_lowercase();
    let carrier = match source {
        0 if swap => "Input".to_string(),
        0 => "Sidechain".to_string(),
        1 => format!("Saws, {}", note(h.slot(0) as i32)),
        2 => format!("{} {chord}", note(h.p(ROOT) as i32 + 12 * (h.p(OCTAVE) as i32 + 1))),
        3 => "Noise".into(),
        _ => "The voice itself".into(),
    };
    let voice = if swap && fed { "Sidechain" } else { "Input" };
    let left = r.left();
    for (y, title, note) in [(top - 26.0, "Voice", voice.to_string()), (mid - 9.0, "Result", if h.on(FREEZE) { "Frozen".into() } else { format!("{n} bands") }), (bottom + 8.0, "Carrier", carrier)] {
        h.title(pos2(left, y), Align2::LEFT_CENTER, title);
        h.note(pos2(left, y + 17.0), Align2::LEFT_CENTER, note);
    }
    if choice == 0 && !fed {
        h.note(pos2(left, bottom + 42.0), Align2::LEFT_CENTER, "No sidechain yet");
    }
}
