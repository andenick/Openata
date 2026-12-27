//! A spectrogram in which what lingers is dark and what arrives is light.

use crate::dsp::{BOTTOM, COLUMNS, DARK, PACKED, PALE, ROWS, TOP};
use crate::*;
use ct_ui::egui::{Color32, Id, Mesh, Sense, Shape};
use ct_ui::{Align2, Hero, Rect, pos2, theme, vec2};

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let side = 172.0;
    let plot = Rect::from_min_max(pos2(r.left() + 36.0, r.top() + 22.0), pos2(r.right() - side - 28.0, r.bottom()));
    h.title(pos2(r.left(), r.top() - 3.0), Align2::LEFT_TOP, "What is held, last 2.7 s");
    let a = h.note(pos2(plot.right(), r.top() - 1.0), Align2::RIGHT_TOP, "dark: lingering");
    h.note(pos2(a.left() - 14.0, r.top() - 1.0), Align2::RIGHT_TOP, "light: arriving now");
    spectrogram(h, plot);
    status(h, Rect::from_min_max(pos2(r.right() - side, r.top()), r.max));
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

fn spectrogram(h: &mut Hero, r: Rect) {
    let (back, light, dark) = (h.th.field_lo, h.th.field_hi, h.th.ink);
    let bright = mix(light, Color32::WHITE, 0.55);
    h.block(r, 3.0, back);
    // Unpack: histories hold eight numbers per column, three cells in each.
    let mut cells = vec![0u32; COLUMNS * ROWS];
    let mut words = vec![0.0; COLUMNS * PACKED];
    let mut any = false;
    for part in 0..4 {
        h.sh.viz.history(part).latest(&mut words);
        for (i, w) in words.iter().enumerate() {
            let w = *w as u32;
            let (col, row) = (i / PACKED, (part * PACKED + i % PACKED) * 3);
            for j in 0..3 {
                let v = w >> (16 - 8 * j) & 255;
                any |= v >> 3 > 0;
                cells[col * ROWS + row + j as usize] = v;
            }
        }
    }
    let y = |hz: f32| r.bottom() - (hz / BOTTOM).ln() / (TOP / BOTTOM).ln() * r.height();
    if any {
        let mut m = Mesh::default();
        for col in 0..COLUMNS {
            for row in 0..ROWS {
                let v = cells[col * ROWS + row];
                let level = (v >> 3) as f32 / 31.0;
                let live = (v & 7) as f32 / 7.0;
                let ink = mix(dark, bright, ((live - 0.35) * 2.0).clamp(0.0, 1.0));
                let c = mix(back, ink, level.powf(1.5) * 1.15);
                m.colored_vertex(pos2(r.left() + col as f32 / (COLUMNS - 1) as f32 * r.width(), r.bottom() - row as f32 / (ROWS - 1) as f32 * r.height()), c);
                if col > 0 && row > 0 {
                    let i = (col * ROWS + row) as u32;
                    let (a, b, c) = (i - 1, i - ROWS as u32, i - ROWS as u32 - 1);
                    m.add_triangle(i, a, b);
                    m.add_triangle(a, b, c);
                }
            }
        }
        h.ui.painter().add(Shape::mesh(m));
    } else {
        h.note(r.center(), Align2::CENTER_CENTER, "Play something: it will stay here for a while");
    }
    for (hz, name) in [(100.0, "100"), (1000.0, "1k"), (10_000.0, "10k")] {
        let c = h.th.ink_a(0.8);
        h.ui.painter().text(pos2(r.left() - 8.0, y(hz)), Align2::RIGHT_CENTER, name, theme::regular(11.0), c);
        h.segment(pos2(r.left() - 5.0, y(hz)), pos2(r.left(), y(hz)), 1.0, 0.6);
    }

    // The band that is held, with what lies outside veiled.
    let (lo, hi) = (h.p(LOW).min(h.p(HIGH)), h.p(HIGH).max(h.p(LOW)));
    let (yl, yh) = (y(lo).clamp(r.top(), r.bottom()), y(hi).clamp(r.top(), r.bottom()));
    let veil = h.th.field.gamma_multiply(0.55);
    for (a, b) in [(r.top(), yh), (yl, r.bottom())] {
        if b - a > 0.5 {
            h.block(Rect::from_x_y_ranges(r.x_range(), a..=b), 0.0, veil);
        }
    }
    let hz = move |py: f32| BOTTOM * ((r.bottom() - py) / r.height() * (TOP / BOTTOM).ln()).exp();
    for (p, at) in [(LOW, y(h.p(LOW))), (HIGH, y(h.p(HIGH)))] {
        let at = at.clamp(r.top(), r.bottom());
        h.segment(pos2(r.left(), at), pos2(r.right(), at), 1.5, 0.85);
        h.handle(pos2(r.right() - 24.0, at.clamp(r.top() + 8.0, r.bottom() - 8.0)), 6.5, None, Some((p, &|py| hz(py))));
    }
}

fn status(h: &mut Hero, r: Rect) {
    let on = h.on(FREEZE);
    let frozen = h.slot(slot::FROZEN) > 0.5;
    let b = Rect::from_min_size(r.min, vec2(r.width(), 44.0));
    let resp = h.ui.interact(b, Id::unique("freeze"), Sense::click());
    let (ink, pale) = (h.th.ink, h.th.field_hi);
    if on {
        h.block(b, 4.0, ink);
    } else {
        let c = h.th.ink_a(if resp.hovered() { 0.24 } else { 0.14 });
        h.block(b, 4.0, c);
    }
    let text = if frozen {
        format!("Held for {}", clock(h.slot(slot::SECONDS)))
    } else if on {
        "Waiting for sound".into()
    } else {
        "Freeze now".into()
    };
    h.ui.painter().text(b.center(), Align2::CENTER_CENTER, text, theme::bold(15.0), if on { pale } else { ink });
    if resp.clicked() {
        h.sh.checkpoint("Freeze");
        h.sh.edit_plain(FREEZE, !on as u8 as f32);
    }

    // Two levels on one scale: the picture's.
    let bar = |h: &mut Hero, y: f32, name: &str, db: f32, solid: bool| {
        h.note(pos2(r.left(), y), Align2::LEFT_TOP, name);
        let text = if db > -119.0 { format!("{db:.0} dB") } else { "silent".into() };
        h.note(pos2(r.right(), y), Align2::RIGHT_TOP, text);
        let back = h.th.ink_a(0.14);
        let track = Rect::from_min_size(pos2(r.left(), y + 18.0), vec2(r.width(), if solid { 10.0 } else { 5.0 }));
        h.block(track, 2.0, back);
        let share = ((db - PALE) / (DARK + 14.0 - PALE)).clamp(0.0, 1.0);
        if share > 0.01 {
            let c = if solid { h.th.ink } else { mix(h.th.field_hi, Color32::WHITE, 0.55) };
            h.block(Rect::from_min_size(track.min, vec2(track.width() * share, track.height())), 2.0, c);
        }
    };
    let (live, held) = (h.slot(slot::LIVE_DB), h.slot(slot::HELD_DB));
    bar(h, r.top() + 62.0, "Arriving", live, false);
    bar(h, r.top() + 98.0, "Held", held, true);
    let blur = h.p(BLUR);
    let (a, b) = if frozen {
        ("Stays until Freeze is off".to_string(), String::new())
    } else if blur < 0.02 {
        ("Blur is off: nothing".to_string(), "lingers".to_string())
    } else {
        // Time until the held sound has sunk 60 dB, from where it is now.
        ("If you stop now, gone in".to_string(), format!("{blur:.1} s"))
    };
    h.note(pos2(r.left(), r.top() + 146.0), Align2::LEFT_TOP, a);
    if !b.is_empty() && blur >= 0.02 && !frozen {
        h.number(pos2(r.left() - 1.0, r.top() + 162.0), Align2::LEFT_TOP, 26.0, b);
    } else if !b.is_empty() {
        h.note(pos2(r.left(), r.top() + 162.0), Align2::LEFT_TOP, b);
    }
}

fn clock(s: f32) -> String {
    if s < 60.0 { format!("{s:.1} s") } else { format!("{}:{:02}", s as u32 / 60, s as u32 % 60) }
}
