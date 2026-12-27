//! The picture: one curve you can take hold of, over what goes in and what comes out.

use crate::params::*;
use crate::shape::{Kind, Section, db_at, design};
use crate::MOST;
use ct_ui::controls::drive;
use ct_ui::egui::{self, CursorIcon, Id, Sense, Stroke, StrokeKind};
use ct_ui::theme::{bold, mono, regular};
use ct_ui::{Align2, Hero, Pos2, Rect, Source, pos2, vec2};

/// The curve spans a little more than the gain range, so that handles stay inside.
const SPAN: f32 = 20.0;
/// Slots in `HeroMem::store`: the selected band, then last frame's values to notice outside edits.
const PICKED: usize = 0;
const PRIMED: usize = 1;
const LAST: usize = 2;

struct View {
    kind: Kind,
    f: f32,
    q: f32,
    gain: f32,
    range: f32,
    moved: f32,
}

fn view(h: &Hero, i: usize) -> View {
    let id = IDS[i];
    let (kind, scale) = (Kind::from_choice(h.p(id.kind) as usize), h.p(SCALE));
    let (gain, range) = match kind {
        k if k.has_gain() => (h.p(id.g) * scale, h.p(id.dyn_) * scale),
        k if k.is_cut() => (h.p(id.g), 0.0),
        _ => (0.0, 0.0),
    };
    View { kind, f: h.p(id.f), q: h.p(id.q), gain, range, moved: if range == 0.0 { 0.0 } else { h.slot(i) } }
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let panel = Rect::from_min_max(pos2(full.right() - 150.0, full.top()), full.max);
    // Numbers stand outside the plot, where no line crosses them.
    h.rect = Rect::from_min_max(full.min, pos2(panel.left() - 52.0, full.bottom() - 17.0));
    follow_outside_edits(h);
    background(h);
    grid(h);
    h.spectrum(Source::In, -84.0, 0.0, 0.13, true);
    if h.p(KEY) >= 0.5 {
        h.spectrum(Source::Sidechain, -84.0, 0.0, 0.3, false);
    }
    h.spectrum(Source::Out, -84.0, 0.0, 0.42, false);

    let sr = h.sr();
    let views: [View; BANDS] = std::array::from_fn(|i| view(h, i));
    let shape = |extra: &dyn Fn(&View) -> f32| -> Vec<[Section; 2]> {
        views.iter().map(|v| design(v.kind, v.f, v.q, (v.gain + extra(v)).clamp(-MOST, MOST), sr)).collect()
    };
    let (still, loud, now) = (shape(&|_| 0.0), shape(&|v| v.range), shape(&|v| v.moved));
    // Bands on one half of the image split the curve in two: middle or left, and sides or right.
    let on: [[bool; 2]; BANDS] = std::array::from_fn(|i| crate::touches(h.p(IDS[i].place) as usize));
    let curve = |h: &mut Hero, s: &[[Section; 2]], half: usize| {
        h.response(-SPAN, SPAN, |hz| s.iter().zip(&on).filter(|(_, on)| on[half]).map(|(b, _)| db_at(b, hz, sr)).sum())
    };
    let live = curve(h, &now, 0);
    // Where the dynamic bands may take the curve.
    for half in 0..2 {
        if views.iter().zip(&on).any(|(v, on)| v.range != 0.0 && on[half] && (half == 0 || !on[0])) {
            let (a, b) = (curve(h, &still, half), curve(h, &loud, half));
            ribbon(h, &a, &b, 0.16);
            visible(h, &b, 1.0, 0.55);
        }
    }
    let zero = h.y_db(0.0, -SPAN, SPAN);
    let tint = h.th.ink_a(0.12);
    h.fill(&live, zero, tint);
    if views.iter().zip(&on).any(|(v, on)| v.kind != Kind::Off && on[0] != on[1]) {
        let other = curve(h, &now, 1);
        visible(h, &other, 1.75, 0.8);
    }
    visible(h, &live, 3.0, 1.0);

    let picked = handles(h, &views);
    inspector(h, panel, picked, &views[picked]);
    h.rect = full;
}

fn grid(h: &mut Hero) {
    let (r, soft) = (h.rect, h.th.ink_a(0.8));
    for (hz, name) in [(20.0, "20"), (50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k"), (2e4, "20k")] {
        let x = h.x_freq(hz);
        h.segment(pos2(x, r.top()), pos2(x, r.bottom()), 1.0, 0.12);
        let (at, side) = if hz == 20.0 { (r.left(), Align2::LEFT_BOTTOM) } else { (x, Align2::CENTER_BOTTOM) };
        h.ui.painter().text(pos2(at, r.bottom() + 17.0), side, name, regular(11.0), soft);
    }
    for db in [-18, -12, -6, 0, 6, 12, 18] {
        let y = h.y_db(db as f32, -SPAN, SPAN);
        h.segment(pos2(r.left(), y), pos2(r.right(), y), 1.0, if db == 0 { 0.4 } else { 0.12 });
        let text = if db == 0 { "0 dB".to_string() } else { format!("{db:+}") };
        h.ui.painter().text(pos2(r.right() + 8.0, y), Align2::LEFT_CENTER, text, regular(11.0), soft);
    }
}

/// A curve that ends where it leaves the scale, instead of crawling along the edge.
fn visible(h: &mut Hero, pts: &[Pos2], width: f32, alpha: f32) {
    let r = h.rect;
    let inside = |p: &Pos2| p.y > r.top() - 1.0 && p.y < r.bottom() + 1.0;
    for part in pts.split(|p| !inside(p)).filter(|p| p.len() > 1) {
        h.line_a(part.to_vec(), width, alpha);
    }
}

/// Area between two curves with the same x positions.
fn ribbon(h: &mut Hero, a: &[Pos2], b: &[Pos2], alpha: f32) {
    let c = h.th.ink_a(alpha);
    let mut m = egui::Mesh::default();
    for (k, (p, q)) in a.iter().zip(b).enumerate() {
        m.colored_vertex(*p, c);
        m.colored_vertex(*q, c);
        if k > 0 {
            let i = 2 * k as u32;
            m.add_triangle(i - 2, i - 1, i);
            m.add_triangle(i - 1, i, i + 1);
        }
    }
    h.ui.painter().add(egui::Shape::mesh(m));
}

/// A knob, a Push encoder or an agent moved a band: show that one.
fn follow_outside_edits(h: &mut Hero) {
    let primed = h.mem.store[PRIMED] == 1.0;
    for (i, id) in IDS.iter().enumerate() {
        for (k, p) in [id.f, id.g, id.q, id.dyn_, id.kind, id.thresh, id.place].into_iter().enumerate() {
            let (slot, v) = (LAST + i * 7 + k, h.sh.norm(p));
            if h.mem.store[slot] != v {
                h.mem.store[slot] = v;
                if primed {
                    h.mem.store[PICKED] = i as f32;
                }
            }
        }
    }
    h.mem.store[PRIMED] = 1.0;
}

/// Double-click on empty field: put the next free band there.
fn background(h: &mut Hero) {
    let r = h.rect;
    let resp = h.ui.interact(r, Id::unique("contour field"), Sense::click());
    if resp.double_clicked()
        && let Some(p) = resp.interact_pointer_pos()
        && let Some(i) = (0..BANDS).find(|&i| h.p(IDS[i].kind) == 0.0)
    {
        let (id, f) = (IDS[i], h.freq_x(p.x));
        let g = h.db_y(p.y, -SPAN, SPAN);
        // At the edges people want cuts and shelves, elsewhere bells.
        let kind = if f < 40.0 { Kind::LowCut12 } else if f > 15_000.0 { Kind::HighCut12 } else { Kind::Bell };
        h.sh.checkpoint("Add band");
        h.sh.edit_plain(id.f, f);
        h.sh.edit_plain(id.g, if kind == Kind::Bell { g } else { 0.0 });
        h.sh.edit_plain(id.q, if kind == Kind::Bell { 1.0 } else { 0.71 });
        h.sh.edit_plain(id.dyn_, 0.0);
        h.sh.edit_plain(id.kind, kind as usize as f32);
        h.mem.store[PICKED] = i as f32;
    }
}

fn handles(h: &mut Hero, views: &[View; BANDS]) -> usize {
    let mut picked = h.mem.store[PICKED] as usize % BANDS;
    let r = h.rect;
    let scale = h.p(SCALE);
    // The picked band goes last so that it lies on top and wins the pointer.
    let order = (0..BANDS).filter(|&i| i != picked).chain([picked]).collect::<Vec<_>>();
    let mut next = picked;
    for i in order {
        let (v, id) = (&views[i], IDS[i]);
        if v.kind == Kind::Off {
            continue;
        }
        let x = h.x_freq(v.f);
        let me = i == picked;
        let freq = |x: f32| 20.0 * 1000f32.powf(((x - r.left()) / r.width()).clamp(0.0, 1.0));
        let level = |y: f32| -SPAN + (r.bottom() - y) / r.height() * 2.0 * SPAN;
        // A cut's height at its corner is its Q plus its gain, so its handle lies on the curve too.
        let rest = if v.kind.is_cut() { 20.0 * v.q.log10() } else { 0.0 };
        let shown = (rest + v.gain).clamp(-SPAN + 0.5, SPAN - 0.5);
        let at = pos2(x, h.y_db(shown, -SPAN, SPAN));
        let by_gain = |y: f32| level(y) / scale.max(0.05);
        let by_corner = |y: f32| level(y) - rest;
        let vertical: Option<(usize, &dyn Fn(f32) -> f32)> = match v.kind {
            k if k.is_cut() => Some((id.g, &by_corner)),
            k if k.has_gain() && scale > 0.05 => Some((id.g, &by_gain)),
            _ => None,
        };
        // The bracket beside the picked handle: pull it up or down to make the band react.
        if v.kind.has_gain() && (v.range != 0.0 || me) {
            let side = if x + 26.0 > r.right() { -19.0 } else { 19.0 };
            let y = |db: f32| h.y_db(db.clamp(-SPAN + 0.5, SPAN - 0.5), -SPAN, SPAN);
            let (from, end, live) = (y(v.gain), y(v.gain + v.range), y(v.gain + v.moved));
            let bx = x + side;
            h.segment(pos2(x, from), pos2(bx, from), 1.5, 0.6);
            h.segment(pos2(bx, from), pos2(bx, end), 1.5, 0.6);
            if v.range != 0.0 {
                h.segment(pos2(bx, from), pos2(bx, live), 5.0, 1.0);
            }
            if me && scale > 0.05 {
                let gain = v.gain;
                let grip = h.handle(pos2(bx, end), 4.5, None, Some((id.dyn_, &|y| (level(y) - gain) / scale)));
                grip.on_hover_cursor(CursorIcon::ResizeVertical);
            }
        }
        let place = h.p(id.place) as usize;
        if place > 0 {
            h.note(at - vec2(0.0, 13.0), Align2::CENTER_BOTTOM, PLACES[place]);
        }
        let resp = h.handle(at, if me { 9.0 } else { 6.5 }, Some((id.f, &freq)), vertical);
        if resp.drag_started() || resp.clicked() || resp.is_pointer_button_down_on() {
            next = i;
        }
        if resp.hovered() {
            let w = h.ui.input(|x| x.smooth_scroll_delta().y);
            if w != 0.0 {
                h.sh.checkpoint_nudge("Q");
                h.sh.begin(id.q);
                h.sh.set_norm(id.q, h.sh.norm(id.q) + w * 0.0012);
                h.sh.end(id.q);
            }
        }
        if resp.secondary_clicked() {
            remove(h, i);
        }
    }
    if next != picked {
        picked = next;
        h.mem.store[PICKED] = picked as f32;
    }
    picked
}

fn remove(h: &mut Hero, i: usize) {
    h.sh.checkpoint("Remove band");
    h.sh.edit_plain(IDS[i].kind, 0.0);
}

/// Everything about one band that is not frequency or gain.
fn inspector(h: &mut Hero, r: Rect, i: usize, v: &View) {
    let id = IDS[i];
    let ink = h.th.ink;
    h.title(r.left_top() + vec2(0.0, -2.0), Align2::LEFT_TOP, NAMES[i]);
    let on = v.kind != Kind::Off;
    let head = match v.kind {
        Kind::Off => String::new(),
        Kind::Notch => hz(v.f),
        _ => format!("{}  {:+.1} dB", hz(v.f), v.gain),
    };
    h.ui.painter().text(r.left_top() + vec2(0.0, 17.0), Align2::LEFT_TOP, head, mono(12.0), ink);

    let row = |k: usize| Rect::from_min_size(pos2(r.left(), r.top() + 40.0 + 27.0 * k as f32), vec2(r.width(), 25.0));
    choice(h, row(0), id.kind, "Type", TYPES);
    if on {
        value(h, row(1), id.q, "Q", None);
    }
    if v.kind.has_gain() {
        value(h, row(2), id.dyn_, "Dynamic", None);
        let level = (v.range != 0.0).then(|| h.slot(10 + i));
        if v.range != 0.0 {
            value(h, row(3), id.thresh, "Threshold", level);
        }
    }
    if on {
        let k = if !v.kind.has_gain() { 2 } else if v.range == 0.0 { 3 } else { 4 };
        choice(h, row(k), id.place, "Applies to", PLACES);
    }

    // Listen while held; add or remove.
    let half = (r.width() - 8.0) / 2.0;
    let b = |k: f32| Rect::from_min_size(pos2(r.left() + k * (half + 8.0), r.bottom() - 24.0), vec2(half, 24.0));
    if on {
        let held = h.p(LISTEN) as usize == i + 1;
        let resp = press(h, b(0.0), "listen", "Listen", held);
        if resp.hovered() {
            h.ctl.hover = Some(LISTEN);
        }
        if resp.drag_started() || (resp.is_pointer_button_down_on() && !held) {
            h.sh.edit_plain(LISTEN, (i + 1) as f32);
        } else if held && (resp.drag_stopped() || resp.clicked()) {
            h.sh.edit_plain(LISTEN, 0.0);
        }
        if press(h, b(1.0), "remove", "Remove", false).clicked() {
            remove(h, i);
        }
    } else {
        h.note(pos2(r.left(), r.top() + 72.0), Align2::LEFT_TOP, "Choose a type, or\ndouble-click the field\nto place a band.");
    }
}

fn hz(f: f32) -> String {
    if f >= 1000.0 { format!("{:.2} kHz", f / 1000.0) } else { format!("{f:.0} Hz") }
}

fn press(h: &mut Hero, r: Rect, id: &str, text: &str, lit: bool) -> egui::Response {
    let resp = h.ui.interact(r, Id::unique(("contour", id)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
    let (fill, ink) = (if lit { h.th.ink } else if resp.hovered() { h.th.field_hi } else { h.th.field }, h.th.ink);
    h.ui.painter().rect(r, 4.0, fill, Stroke::new(1.5, ink), StrokeKind::Inside);
    h.ui.painter().text(r.center(), Align2::CENTER_CENTER, text, bold(12.0), if lit { h.th.field } else { ink });
    resp
}

/// Name on the left, value on the right, a line underneath showing where the value lies. Drag, scroll
/// and arrow keys work as on a knob. With `level`, the line becomes a meter against the threshold.
fn value(h: &mut Hero, r: Rect, p: usize, name: &str, level: Option<f32>) {
    let resp = h.ui.interact(r, Id::unique(("contour row", p)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeVertical);
    drive(h.ui, &resp, h.sh, p, h.ctl);
    let hot = resp.hovered() || resp.dragged() || resp.has_focus();
    let (ink, spec) = (h.th.ink, &h.sh.specs[p]);
    if hot {
        let hi = h.th.field_hi;
        h.block(r.expand2(vec2(4.0, 0.0)), 3.0, hi);
    }
    let y = r.top() + 10.0;
    h.ui.painter().text(pos2(r.left(), y), Align2::LEFT_CENTER, name, regular(12.0), ink);
    h.ui.painter().text(pos2(r.right(), y), Align2::RIGHT_CENTER, spec.format(h.p(p)), mono(12.0), ink);
    let line = r.bottom() - 3.5;
    h.segment(pos2(r.left(), line), pos2(r.right(), line), 1.5, 0.3);
    let x = |n: f32| r.left() + n.clamp(0.0, 1.0) * r.width();
    let n = h.sh.norm(p);
    match level {
        Some(db) => {
            h.segment(pos2(x(0.0), line), pos2(x(spec.to_norm(db)), line), 4.0, 1.0);
            h.segment(pos2(x(n), line - 4.0), pos2(x(n), line + 3.5), 2.0, 1.0);
        }
        None => {
            let from = if spec.is_bipolar() { 0.5 } else { 0.0 };
            h.segment(pos2(x(from), line), pos2(x(n), line), 3.0, 1.0);
        }
    }
}

fn choice(h: &mut Hero, r: Rect, p: usize, name: &str, options: &[&str]) {
    let resp = h.ui.interact(r, Id::unique(("contour row", p)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if resp.hovered() {
        h.ctl.hover = Some(p);
        let hi = h.th.field_hi;
        h.block(r.expand2(vec2(4.0, 0.0)), 3.0, hi);
    }
    let ink = h.th.ink;
    let y = r.top() + 10.0;
    h.ui.painter().text(pos2(r.left(), y), Align2::LEFT_CENTER, name, regular(12.0), ink);
    let current = h.p(p) as usize;
    let t = h.ui.painter().text(pos2(r.right() - 11.0, y), Align2::RIGHT_CENTER, options[current], bold(12.0), ink);
    let c = pos2(r.right() - 3.5, t.center().y + 1.0);
    h.line(vec![c + vec2(-3.5, -2.0), c + vec2(0.0, 1.5), c + vec2(3.5, -2.0)], 1.5);
    let sh = h.sh;
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_min_width(130.0);
        for (k, o) in options.iter().enumerate() {
            if ui.selectable_label(current == k, egui::RichText::new(*o).font(regular(13.0))).clicked() {
                sh.checkpoint(sh.specs[p].name);
                sh.edit_plain(p, k as f32);
                ui.close();
            }
        }
    });
}

