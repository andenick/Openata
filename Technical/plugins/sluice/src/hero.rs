//! The picture: the filter's real response, and a puck for cutoff and morph. The solid dot is where
//! envelope and LFO have taken the puck, with the path it came by.

use crate::filters::{TYPES, polarity, response, vowel_name};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, Source, pos2, vec2};

const LO: f32 = -48.0;
const HI: f32 = 24.0;

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    h.rect = Rect::from_min_max(full.min, pos2(full.right(), full.bottom() - 17.0));
    let r = h.rect;
    let soft = h.th.ink_a(0.8);
    for (hz, name) in [(20.0, "20"), (50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k"), (2e4, "20k")] {
        let x = h.x_freq(hz);
        h.segment(pos2(x, r.top()), pos2(x, r.bottom()), 1.0, 0.1);
        let side = if hz == 20.0 { Align2::LEFT_BOTTOM } else if hz == 2e4 { Align2::RIGHT_BOTTOM } else { Align2::CENTER_BOTTOM };
        h.ui.painter().text(pos2(x, full.bottom() + 1.0), side, name, ct_ui::theme::regular(11.0), soft);
    }
    let zero = h.y_db(0.0, LO, HI);
    h.segment(pos2(r.left(), zero), pos2(r.right(), zero), 1.0, 0.25);
    h.spectrum(Source::In, -80.0, 2.0, 0.1, true);
    h.spectrum(Source::Out, -80.0, 2.0, 0.17, true);

    let (cut, res, keep, sr) = (h.p(CUTOFF), h.p(RESO), h.p(KEEP), h.sr() * 2.0);
    let offset = (h.p(OFFSET) / 12.0).exp2();
    let (ka, kb) = (h.p(TYPE_A) as usize, h.p(TYPE_B) as usize);
    let sign = polarity(ka, kb);
    let live = h.sh.viz.history(0).total() > 0;
    let (now, t) = if live { (h.slot(0).max(20.0), h.slot(1)) } else { (cut, h.p(MORPH)) };
    let pair = move |c: f32, hz: f32| {
        (response(ka, c.clamp(20.0, 2e4), res, keep, hz, sr), response(kb, (c * offset).clamp(20.0, 2e4), res, keep, hz, sr))
    };
    // One point per point of screen: a comb needs them all.
    let (mut blend, mut a, mut b) = (vec![], vec![], vec![]);
    for k in 0..=r.width() as usize {
        let x = r.left() + k as f32;
        let (pa, pb) = pair(now, h.freq_x(x));
        for (to, db) in [(&mut a, pa.db()), (&mut b, pb.db()), (&mut blend, pa.mix(pb, t, sign).db())] {
            to.push(pos2(x, h.y_db(db, LO, HI).clamp(r.top() - 2.0, r.bottom() + 2.0)));
        }
    }
    visible(h, &a, 1.0, 0.5);
    visible(h, &b, 1.0, 0.5);
    visible(h, &blend, 3.0, 1.0);

    // Puck: across is cutoff, up is morph.
    let pad = Rect::from_min_max(r.min + vec2(0.0, 24.0), r.max - vec2(0.0, 24.0));
    let y = |m: f32| pad.bottom() - m * pad.height();
    for (m, name, text) in [(1.0, "B", kb), (0.0, "A", ka)] {
        let at = pos2(r.left(), if m == 1.0 { r.top() } else { r.bottom() - 4.0 });
        let anchor = if m == 1.0 { Align2::LEFT_TOP } else { Align2::LEFT_BOTTOM };
        // Letters stand on a clean patch so that no curve runs through them.
        let hz = if m == 1.0 { now * offset } else { now };
        let label = if text == 7 { format!("{}, {}", TYPES[text], vowel_name(hz)) } else { TYPES[text].to_string() };
        let (ink, field) = (h.th.ink, h.th.field);
        let g = h.ui.painter().layout_no_wrap(label, ct_ui::theme::regular(12.0), ink);
        let patch = anchor.anchor_size(at, vec2(g.size().x + 21.0, 17.0));
        h.block(patch.expand2(vec2(0.0, 2.0)).with_max_x(patch.right() + 5.0), 3.0, field);
        let t = h.title(at, anchor, name);
        h.ui.painter().galley(pos2(t.right() + 6.0, t.center().y - g.size().y / 2.0), g, ink);
    }
    let puck = pos2(h.x_freq(cut), y(h.p(MORPH)));
    // The rail it rides on, from filter A up to filter B.
    h.segment(pos2(puck.x, pad.top()), pos2(puck.x, pad.bottom()), 1.5, 0.45);
    for m in [0.0, 1.0] {
        h.segment(pos2(puck.x - 5.0, y(m)), pos2(puck.x + 5.0, y(m)), 1.5, 0.45);
    }
    if live {
        let n = ct_core::viz::HIST;
        let (mut f, mut m) = (vec![0.0; n], vec![0.0; n]);
        h.sh.viz.history(0).latest(&mut f);
        h.sh.viz.history(1).latest(&mut m);
        let mut path: Vec<Pos2> = f.iter().zip(&m).filter(|(f, _)| **f > 0.0).map(|(f, m)| pos2(h.x_freq(*f), y(*m))).collect();
        path.dedup_by(|a, b| a.distance(*b) < 1.5);
        // Older parts of the path fade.
        let parts = 6;
        let len = path.len();
        for k in 0..parts {
            let (a, b) = (len * k / parts, (len * (k + 1) / parts + 1).min(len));
            if b > a + 1 {
                h.line_a(path[a..b].to_vec(), 2.0, 0.1 + 0.1 * k as f32);
            }
        }
        h.dot(pos2(h.x_freq(now), y(t)), 5.5, 1.0);
    }
    let left = r.left();
    let width = r.width();
    let freq = move |x: f32| 20.0 * 1000f32.powf(((x - left) / width).clamp(0.0, 1.0));
    let level = move |y: f32| ((pad.bottom() - y) / pad.height()).clamp(0.0, 1.0);
    h.handle(puck, 11.0, Some((CUTOFF, &freq)), Some((MORPH, &level)));

    let head = if now >= 1000.0 { format!("{:.2} kHz", now / 1000.0) } else { format!("{now:.0} Hz") };
    h.number(pos2(r.right(), r.top() - 2.0), Align2::RIGHT_TOP, 24.0, head);
    if h.on(SYNC) && (h.p(DEPTH) > 0.0 || h.p(LFO_MORPH) != 0.0) {
        let d = division_in(h.p(RATE), h.sh.viz.bpm.get() as f64, h.sh.clock.beats_per_bar.get() as f64);
        h.note(pos2(r.right(), r.top() + 28.0), Align2::RIGHT_TOP, format!("LFO {}", sync::NAMES[d]));
    }
    h.rect = full;
}

/// A curve that ends where it leaves the scale, instead of crawling along the edge.
fn visible(h: &mut Hero, pts: &[Pos2], width: f32, alpha: f32) {
    let r = h.rect;
    for part in pts.split(|p| p.y <= r.top() - 1.0 || p.y >= r.bottom() + 1.0).filter(|p| p.len() > 1) {
        h.line_a(part.to_vec(), width, alpha);
    }
}
