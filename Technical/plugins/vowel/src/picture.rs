//! A head cut in half, and what its shape does to the sound.

use crate::tract::{N, areas, response};
use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

/// Spelling by (tongue, mouth), nearest wins.
const NAMES: [(&str, f32, f32); 11] = [
    ("oo", 0.0, 0.0), ("oh", 0.0, 0.42), ("aw", 0.0, 0.72), ("ah", 0.15, 1.0), ("uh", 0.45, 0.7), ("er", 0.5, 0.35),
    ("ü", 0.55, 0.0), ("ee", 1.0, 0.0), ("ih", 0.9, 0.32), ("eh", 0.95, 0.62), ("a", 1.0, 1.0),
];

pub fn hero(h: &mut Hero) {
    let live = h.slot(2) > 0.02;
    let (front, open) = (h.p(FRONT), h.p(OPEN));
    let (length, area, nose) = if live {
        (h.slot(3).max(8.0), std::array::from_fn(|i| h.sh.viz.curve(0, i).max(0.001)), h.slot(4))
    } else {
        (h.p(SIZE), areas(front, open, h.p(RING)), 1.3 * h.p(NASAL).powi(2))
    };
    head(h, &area, nose, (front, open));
    curve(h, &area, length, live, (front, open));
}

/// Radius where the throat turns into the mouth.
const BEND: f32 = 58.0;

/// Wall point and inward direction at `t`, 0 folds to 1 lips, facing left.
fn wall(t: f32, r: Rect) -> (Pos2, ct_ui::Vec2) {
    let bend = BEND;
    let (x, y) = (r.right(), r.top());
    let (up, arc) = (r.bottom() - y - bend, bend * std::f32::consts::FRAC_PI_2);
    let along = x - bend - r.left();
    let s = t * (up + arc + along);
    if s < up {
        (pos2(x, r.bottom() - s), vec2(-1.0, 0.0))
    } else if s < up + arc {
        let a = (s - up) / bend;
        (pos2(x - bend + bend * a.cos(), y + bend - bend * a.sin()), vec2(-a.cos(), a.sin()))
    } else {
        (pos2(x - bend - (s - up - arc), y), vec2(0.0, 1.0))
    }
}

fn head(h: &mut Hero, area: &[f32; N], nose: f32, now: (f32, f32)) {
    let r = Rect::from_min_max(h.rect.min + vec2(24.0, 62.0), pos2(h.rect.left() + 226.0, h.rect.bottom()));
    let n = 90;
    let gap = |t: f32| {
        let x = (t * N as f32 - 0.5).clamp(0.0, N as f32 - 1.001);
        let i = x as usize;
        (area[i] + (area[i + 1] - area[i]) * x.fract()).sqrt() * 15.0
    };
    let along = |k: usize| wall(k as f32 / n as f32, r);
    let (ink, skin, air) = (h.th.ink, h.th.field_lo, h.th.field_hi);
    let roof: Vec<Pos2> = (0..=n).map(|k| along(k).0).collect();
    let tongue: Vec<Pos2> = (0..=n).map(|k| along(k).0 + along(k).1 * (gap(k as f32 / n as f32) + 1.0)).collect();

    // Upper head and neck: the part that never moves.
    let (top, back) = (h.rect.top(), r.right() + 30.0);
    let outer: Vec<Pos2> = roof.iter().map(|p| if p.y > r.top() + BEND { pos2(back, p.y) } else { pos2(p.x + 30.0 * ((p.x - r.left()) / r.width()).powi(2), top) }).collect();
    strip(h, &roof, &outer, skin);
    let at = |x: f32, y: f32| pos2(r.left() + x, r.top() + y);
    let face = [at(3.0, 1.0), at(0.0, 1.0), at(-6.0, -4.0), at(-5.0, -10.0), at(-1.0, -17.0), at(-13.0, -20.0), at(-19.0, -26.0), at(-15.0, -33.0), at(-3.0, -50.0), at(0.0, -62.0), at(3.0, -62.0)];
    fan(h, at(3.0, -22.0), &face, skin);
    // Airway, then the nose behind the roof, as wide as the soft palate lets it be.
    strip(h, &roof, &tongue, air);
    let width = (nose.sqrt() * 13.0).max(1.0);
    let way = vec![at(-11.0, -20.0), at(16.0, -28.0), at(96.0, -28.0), at(120.0, -22.0), at(142.0, 2.0)];
    h.ui.painter().add(ct_ui::egui::Shape::line(way[..if nose > 0.01 { 5 } else { 4 }].to_vec(), ct_ui::egui::Stroke::new(width, air)));
    h.line(roof, 3.0);

    // Tongue and jaw: one solid mass, seen from a point low in the jaw.
    let lip = tongue[n];
    let core = pos2(r.right() - 84.0, r.bottom());
    let drop = lip.y - r.top();
    let chin = [lip + vec2(-5.0, 4.0), lip + vec2(-4.0, 11.0), lip + vec2(5.0, 17.0), pos2(r.left() - 1.0, r.top() + 58.0 + drop * 0.8), pos2(r.left() + 3.0, r.top() + 74.0 + drop * 0.7), pos2(r.left() + 14.0, r.top() + 86.0 + drop * 0.6), pos2(r.right() - 118.0, r.top() + 116.0 + drop * 0.3), pos2(r.right() - 104.0, r.top() + 128.0 + drop * 0.2), pos2(r.right() - 100.0, r.bottom())];
    let jaw: Vec<Pos2> = tongue.iter().copied().chain(chin).collect();
    fan(h, core, &jaw, ink);
    h.line(tongue, 1.0);

    // The vowel chart sits on the tongue, where phoneticians drew it.
    let chart = Rect::from_min_max(pos2(r.left() + 58.0, r.top() + 50.0), pos2(r.right() - 66.0, r.top() + 91.0));
    let to_front = |x: f32| (chart.right() - x) / chart.width();
    let to_open = |y: f32| (y - chart.top()) / chart.height();
    for (name, p, a) in [("ee", chart.left_top(), Align2::RIGHT_CENTER), ("oo", chart.right_top(), Align2::LEFT_CENTER), ("a", chart.left_bottom(), Align2::RIGHT_CENTER), ("ah", chart.right_bottom(), Align2::LEFT_CENTER)] {
        let side = if a == Align2::RIGHT_CENTER { -12.0 } else { 12.0 };
        h.ui.painter().text(p + vec2(side, 0.0), a, name, ct_ui::egui::FontId::proportional(12.0), h.th.field);
    }
    let dot = pos2(chart.right() - now.0 * chart.width(), chart.top() + now.1 * chart.height());
    h.handle(dot, 9.0, Some((FRONT, &to_front)), Some((OPEN, &to_open)));
}
/// Fill between two lines with the same number of points.
fn strip(h: &mut Hero, a: &[Pos2], b: &[Pos2], colour: ct_ui::Color32) {
    let mut m = ct_ui::egui::Mesh::default();
    for (k, (p, q)) in a.iter().zip(b).enumerate() {
        m.colored_vertex(*p, colour);
        m.colored_vertex(*q, colour);
        if k > 0 {
            let i = 2 * k as u32;
            m.add_triangle(i - 2, i - 1, i);
            m.add_triangle(i - 1, i, i + 1);
        }
    }
    h.ui.painter().add(ct_ui::egui::Shape::mesh(m));
}
/// Fill an outline that is visible from `core`.
fn fan(h: &mut Hero, core: Pos2, outline: &[Pos2], colour: ct_ui::Color32) {
    let mut m = ct_ui::egui::Mesh::default();
    m.colored_vertex(core, colour);
    for (k, p) in outline.iter().enumerate() {
        m.colored_vertex(*p, colour);
        if k > 0 {
            m.add_triangle(0, k as u32, k as u32 + 1);
        }
    }
    h.ui.painter().add(ct_ui::egui::Shape::mesh(m));
}

fn curve(h: &mut Hero, area: &[f32; N], length: f32, live: bool, now: (f32, f32)) {
    let r = Rect::from_min_max(pos2(h.rect.left() + 300.0, h.rect.top()), pos2(h.rect.right(), h.rect.bottom() - 18.0));
    let x = |hz: f32| r.left() + (hz / 120.0).ln() / (6000.0f32 / 120.0).ln() * r.width();
    let y = |db: f32| (r.bottom() - (db + 36.0) / 76.0 * r.height()).clamp(r.top(), r.bottom());
    let gain = |hz: f32| 20.0 * response(area, length, hz).max(1e-4).log10();
    for (hz, name) in [(200.0, "200"), (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (5000.0, "5k")] {
        h.segment(pos2(x(hz), r.bottom()), pos2(x(hz), r.bottom() + 4.0), 1.0, 0.6);
        h.note(pos2(x(hz), h.rect.bottom() + 2.0), Align2::CENTER_BOTTOM, name);
    }
    h.note(pos2(r.left(), h.rect.bottom() + 2.0), Align2::LEFT_BOTTOM, "Hz");
    h.segment(pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom()), 1.0, 0.5);
    let n = 340;
    let pts: Vec<Pos2> = (0..=n)
        .map(|k| {
            let hz = 120.0 * 50f32.powf(k as f32 / n as f32);
            pos2(x(hz), y(gain(hz)))
        })
        .collect();
    let shade = h.th.ink_a(0.1);
    h.fill(&pts, r.bottom(), shade);
    // The harmonics of the sounding note, each as strong as the throat lets it be.
    if live {
        let f0 = h.slot(0).max(20.0);
        let (mut k, mut last) = ((120.0 / f0).ceil().max(1.0), 0.0);
        while k * f0 < 6000.0 {
            let at = x(k * f0);
            // Where they crowd, draw as many as can be told apart.
            if at - last > 5.0 {
                h.segment(pos2(at, r.bottom()), pos2(at, y(gain(k * f0))), 2.0, 0.8);
                last = at;
            }
            k += 1.0;
        }
    }
    h.line(pts, 3.0);
    let name = NAMES.iter().min_by(|a, b| {
        let d = |v: &(&str, f32, f32)| (v.1 - now.0).powi(2) + (v.2 - now.1).powi(2);
        d(a).total_cmp(&d(b))
    });
    let c = pos2(h.rect.left() + 262.0, h.rect.top() + 2.0);
    h.number(c, Align2::LEFT_TOP, 34.0, name.map_or("", |v| v.0));
}
