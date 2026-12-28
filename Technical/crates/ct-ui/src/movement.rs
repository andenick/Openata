//! The Movement panel, which takes the place of the colour field while it is open, and the
//! knob menu. The panel shows the movers on the left, the chosen one in the middle and what it
//! turns on the right. "Assign" makes every knob in the window set a depth instead of a value.

use crate::controls::{ControlMem, arc, fit_text};
use crate::theme::{Theme, bold, mono, regular};
use ct_core::camera::CHANNELS;
use ct_core::movement::{LENGTHS, LOOP, Lfo, SHAPES, STEPS, shape};
use ct_core::{Kind, Movement, PluginDef, Shared, Source, recording};
use egui::{Align2, Color32, CursorIcon, Id, Popup, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use std::sync::atomic::Ordering::Relaxed;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Lfo(u8),
    Steps,
    Loop,
    Follow,
    Touch,
    Camera,
}
pub struct Panel {
    page: Page,
    touch: Source,
    camera: u8,
    bars: u8,
}
impl Default for Panel {
    fn default() -> Self {
        Self { page: Page::Lfo(0), touch: Source::Pressure, camera: 0, bars: 1 }
    }
}
const TOUCH: [(Source, &str); 6] = [
    (Source::Pressure, "How hard the keys or pads are held"),
    (Source::Slide, "Finger position up and down the pad (MPE)"),
    (Source::Velocity, "How hard the last note was struck"),
    (Source::Key, "Low notes 0, high notes 1"),
    (Source::Wheel, "Modulation wheel, or Push's touch strip"),
    (Source::Envelope, "Rises and falls with each note"),
];

impl Panel {
    pub fn bars(&self) -> u8 {
        self.bars
    }
    pub fn source(&self) -> Source {
        match self.page {
            Page::Lfo(k) => Source::Lfo(k),
            Page::Steps => Source::Steps,
            Page::Loop => Source::Loop,
            Page::Follow => Source::Follow,
            Page::Touch => self.touch,
            Page::Camera => Source::Camera(self.camera),
        }
    }
    pub fn open(&mut self, s: Source) {
        self.page = match s {
            Source::Lfo(k) => Page::Lfo(k),
            Source::Steps => Page::Steps,
            Source::Loop => Page::Loop,
            Source::Follow => Page::Follow,
            Source::Camera(k) => {
                self.camera = k;
                Page::Camera
            }
            Source::None => return,
            s => {
                self.touch = s;
                Page::Touch
            }
        };
    }
}

fn page_of(p: Page, s: Source) -> bool {
    match p {
        Page::Touch => s.is_played(),
        Page::Camera => matches!(s, Source::Camera(_)),
        Page::Lfo(k) => s == Source::Lfo(k),
        Page::Steps => s == Source::Steps,
        Page::Loop => s == Source::Loop,
        Page::Follow => s == Source::Follow,
    }
}

/// Small parts drawn in ink on the field.
struct Ink<'a> {
    ui: &'a mut Ui,
    th: Theme,
    sh: &'a Shared,
}
impl Ink<'_> {
    fn text(&self, p: Pos2, a: Align2, t: &str, strong: bool) -> Rect {
        self.ui.painter().text(p, a, t, if strong { bold(12.5) } else { regular(12.0) }, self.th.ink)
    }
    fn button(&mut self, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, text: &str, lit: bool) -> egui::Response {
        let resp = self.ui.interact(r, Id::unique(("mv", id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let fill = if lit { self.th.ink } else if resp.hovered() { self.th.field_hi } else { Color32::TRANSPARENT };
        self.ui.painter().rect(r, 4.0, fill, Stroke::new(1.5, self.th.ink), StrokeKind::Inside);
        fit_text(self.ui, r.center(), text, bold(12.0), if lit { self.th.field } else { self.th.ink }, r.width() - 8.0);
        if resp.has_focus() {
            self.ui.painter().rect_stroke(r.expand(2.5), 6.0, Stroke::new(1.5, self.th.ink), StrokeKind::Outside);
        }
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, lit, text));
        resp
    }
    /// A named number that is dragged sideways. Returns the new position on its 0..1 travel.
    fn number(&mut self, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, name: &str, value: &str, v: f32, zero: f32) -> Option<f32> {
        let resp = self.ui.interact(r, Id::unique(("mvn", id)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
        let bar = Rect::from_min_max(pos2(r.left(), r.bottom() - 7.0), r.right_bottom());
        let p = self.ui.painter();
        p.text(r.left_top(), Align2::LEFT_TOP, name, regular(12.0), self.th.ink);
        p.text(r.right_top(), Align2::RIGHT_TOP, value, mono(12.0), self.th.ink);
        p.rect_filled(bar, 3.0, self.th.ink_a(if resp.hovered() { 0.28 } else { 0.18 }));
        let x = |t: f32| bar.left() + t.clamp(0.0, 1.0) * bar.width();
        let (a, b) = (x(v.min(zero)), x(v.max(zero)));
        p.rect_filled(Rect::from_min_max(pos2(a, bar.top()), pos2(b.max(a + 3.0), bar.bottom())), 3.0, self.th.ink);
        resp.widget_info(|| {
            let mut w = egui::WidgetInfo::slider(true, v as f64, name);
            w.current_text_value = Some(value.into());
            w
        });
        let mut new = None;
        if resp.drag_started() {
            self.sh.checkpoint("Movement");
            resp.request_focus();
        }
        if resp.dragged() {
            let fine = self.ui.input(|x| x.modifiers.shift || x.modifiers.command);
            let d = resp.drag_delta().x / bar.width() * if fine { 0.12 } else { 1.0 };
            if d != 0.0 {
                new = Some((v + d).clamp(0.0, 1.0));
            }
        }
        if resp.has_focus() {
            let d = self.ui.input(|x| x.key_pressed(egui::Key::ArrowRight) as i32 - x.key_pressed(egui::Key::ArrowLeft) as i32);
            if d != 0 {
                self.sh.checkpoint_nudge("Movement");
                new = Some((v + d as f32 * 0.01).clamp(0.0, 1.0));
            }
        }
        new
    }
    /// A menu button. Returns the chosen entry.
    fn menu(&mut self, r: Rect, id: &str, now: usize, names: &[&str]) -> Option<usize> {
        let resp = self.button(r, id, names[now.min(names.len() - 1)], false);
        let mut out = None;
        Popup::menu(&resp).show(|ui| {
            ui.set_min_width(110.0);
            egui::ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
                for (k, n) in names.iter().enumerate() {
                    if ui.selectable_label(k == now, RichText::new(*n).font(regular(13.0))).clicked() {
                        out = Some(k);
                        ui.close();
                    }
                }
            });
        });
        out
    }
    /// A mover's present value, from -1 to 1 around the middle or from 0 to 1.
    fn meter(&self, r: Rect, s: Source, on: Color32, off: Color32) {
        let v = self.sh.mover(s);
        let p = self.ui.painter();
        p.rect_filled(r, r.height() / 2.0, off);
        let (z, v): (f32, f32) = if s.is_bipolar() { (0.5, v * 0.5 + 0.5) } else { (0.0, v) };
        let x = |t: f32| r.left() + t.clamp(0.0, 1.0) * r.width();
        p.rect_filled(Rect::from_min_max(pos2(x(z.min(v)), r.top()), pos2(x(z.max(v)).max(x(z) + 2.0), r.bottom())), r.height() / 2.0, on);
    }
    fn edit(&self, f: impl FnOnce(&mut Movement)) {
        let mut m = self.sh.movement();
        f(&mut m);
        self.sh.set_movement(m);
    }
    fn undoable(&self, f: impl FnOnce(&mut Movement)) {
        self.sh.edit_movement("Movement", f);
    }
}

/// `t` on 0..1 to a value between `lo` and `hi`, with equal ratios taking equal space.
fn ratio(t: f32, lo: f32, hi: f32) -> f32 {
    lo * (hi / lo).powf(t)
}
fn unratio(v: f32, lo: f32, hi: f32) -> f32 {
    ((v / lo).ln() / (hi / lo).ln()).clamp(0.0, 1.0)
}
fn time_text(ms: f32) -> String {
    if ms >= 1000.0 { format!("{:.2} s", ms / 1000.0) } else if ms < 10.0 { format!("{ms:.1} ms") } else { format!("{ms:.0} ms") }
}

pub(crate) fn show(ui: &mut Ui, field: Rect, sh: &Shared, def: &'static PluginDef, th: &Theme, panel: &mut Panel, ctl: &mut ControlMem) {
    let area = field.shrink2(vec2(18.0, 14.0));
    let m = sh.movement();
    let mut k = Ink { ui, th: *th, sh };

    // ---- movers ----
    let mut pages = vec![(Page::Lfo(0), "LFO 1"), (Page::Lfo(1), "LFO 2"), (Page::Lfo(2), "LFO 3"), (Page::Steps, "Steps"), (Page::Loop, "Recorded move")];
    if def.kind != Kind::Midi {
        pages.push((Page::Follow, "Loudness"));
    }
    if def.kind != Kind::Effect {
        pages.push((Page::Touch, "Touch"));
    }
    pages.push((Page::Camera, "Camera"));
    let h = area.height() / 8.0;
    for (n, (page, name)) in pages.iter().enumerate() {
        let r = Rect::from_min_size(pos2(area.left(), area.top() + n as f32 * h), vec2(150.0, h - 2.0));
        let resp = k.ui.interact(r, Id::unique(("mv-page", n)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = panel.page == *page;
        if lit || resp.hovered() {
            k.ui.painter().rect_filled(r, 4.0, if lit { th.ink } else { th.field_hi });
        }
        let c = if lit { th.field } else { th.ink };
        k.ui.painter().text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, name, bold(12.5), c);
        // A number says how many knobs it turns.
        let used = m.routes().filter(|r| page_of(*page, r.source)).count();
        if used > 0 {
            k.ui.painter().text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, used.to_string(), mono(12.0), c);
        }
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, lit, *name));
        if resp.clicked() {
            panel.page = *page;
        }
    }

    let mid = Rect::from_min_max(pos2(area.left() + 170.0, area.top()), pos2(area.right() - 206.0, area.bottom()));
    match panel.page {
        Page::Lfo(n) => lfo_page(&mut k, mid, n as usize, m.lfo[n as usize], def.kind != Kind::Effect),
        Page::Steps => steps_page(&mut k, mid, &m),
        Page::Loop => loop_page(&mut k, mid, &m, panel),
        Page::Follow => {
            let what = if def.sidechain { "Follows how loud the sidechain is, or the input when nothing is connected." } else { "Follows how loud the sound is." };
            k.ui.painter().text(mid.left_top(), Align2::LEFT_TOP, what, regular(12.0), th.ink);
            k.meter(Rect::from_min_size(mid.left_top() + vec2(0.0, 36.0), vec2(mid.width(), 44.0)), Source::Follow, th.ink, th.ink_a(0.14));
            pair(&mut k, mid, "follow", ("Attack", m.follow_attack, 0.5, 2000.0), ("Release", m.follow_release, 5.0, 10_000.0), |m, a, r| {
                (m.follow_attack, m.follow_release) = (a, r)
            });
        }
        Page::Touch => {
            let rows = 6.0;
            let env = panel.touch == Source::Envelope;
            let h = if env { (mid.height() - 44.0) / rows } else { mid.height() / rows };
            for (n, (s, what)) in TOUCH.iter().enumerate() {
                let r = Rect::from_min_size(mid.left_top() + vec2(0.0, n as f32 * h), vec2(mid.width(), h - 2.0));
                if mover_row(&mut k, r, *s, &s.name(), what, panel.touch == *s) {
                    panel.touch = *s;
                }
            }
            if env {
                pair(&mut k, mid, "env", ("Attack", m.env_attack, 0.5, 10_000.0), ("Decay", m.env_decay, 5.0, 20_000.0), |m, a, d| {
                    (m.env_attack, m.env_decay) = (a, d)
                });
            }
        }
        Page::Camera => camera_page(&mut k, mid, &m, panel),
    }

    // ---- what it turns ----
    let side = Rect::from_min_max(pos2(area.right() - 186.0, area.top()), area.max);
    let source = panel.source();
    k.text(side.left_top(), Align2::LEFT_TOP, &format!("{} turns", source.name()), true);
    let mine: Vec<_> = m.routes.iter().filter(|r| r.source == source && r.source != Source::None).copied().collect();
    let list = Rect::from_min_max(side.min + vec2(0.0, 22.0), side.max - vec2(0.0, 34.0));
    if mine.is_empty() {
        let job = egui::text::LayoutJob::simple(
            "Nothing yet. Press Assign, then drag any knob below to choose how far it moves.".into(), regular(12.0), th.ink, side.width());
        let g = k.ui.painter().layout_job(job);
        k.ui.painter().galley(list.min, g, th.ink);
    }
    let mut child = k.ui.new_child(egui::UiBuilder::new().max_rect(list).id_salt("mv-routes"));
    egui::ScrollArea::vertical().max_height(list.height()).auto_shrink([false, false]).show(&mut child, |ui| {
        for r in &mine {
            let i = r.param as usize;
            let (cell, _) = ui.allocate_exact_size(vec2(side.width() - 8.0, 28.0), Sense::hover());
            let mut k = Ink { ui, th: *th, sh };
            let x = Rect::from_min_size(pos2(cell.right() - 18.0, cell.top() + 3.0), vec2(18.0, 18.0));
            let bar = Rect::from_min_max(cell.min, pos2(x.left() - 8.0, cell.bottom() - 4.0));
            if let Some(v) = k.number(bar, ("route", i), def.params[i].name, &format!("{:+.0} %", r.depth * 100.0), r.depth * 0.5 + 0.5, 0.5) {
                // Exactly zero would remove the row from under the pointer.
                let d = v * 2.0 - 1.0;
                k.edit(|m| _ = m.connect(source, i, if d == 0.0 { 1e-4 } else { d }));
            }
            let resp = k.ui.interact(x, Id::unique(("mv-x", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            let (c, s) = (x.center(), 4.0);
            let st = Stroke::new(if resp.hovered() { 2.5 } else { 1.5 }, th.ink);
            k.ui.painter().line_segment([c + vec2(-s, -s), c + vec2(s, s)], st);
            k.ui.painter().line_segment([c + vec2(s, -s), c + vec2(-s, s)], st);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Remove"));
            if resp.clicked() {
                k.undoable(|m| _ = m.connect(source, i, 0.0));
            }
        }
    });
    let b = Rect::from_min_max(pos2(side.left(), side.bottom() - 28.0), side.max - vec2(0.0, 2.0));
    let on = ctl.assign.is_some();
    if k.button(b, "assign", if on { "Drag a knob, or press to finish" } else { "Assign" }, on).clicked() {
        ctl.assign = if on { None } else { Some(source) };
    }
    if ctl.assign.is_some() {
        ctl.assign = Some(source);
    }
}

type Named<'a> = (&'a str, f32, f32, f32);
/// Two times side by side along the bottom.
fn pair(k: &mut Ink, r: Rect, id: &str, a: Named, b: Named, set: impl Fn(&mut Movement, f32, f32)) {
    let w = r.width() / 2.0 - 10.0;
    let cell = |n: f32| Rect::from_min_size(pos2(r.left() + n * (w + 20.0), r.bottom() - 28.0), vec2(w, 28.0));
    let one = |k: &mut Ink, n: f32, x: Named| k.number(cell(n), (id, x.0), x.0, &time_text(x.1), unratio(x.1, x.2, x.3), 0.0).map(|t| ratio(t, x.2, x.3));
    let (na, nb) = (one(k, 0.0, a), one(k, 1.0, b));
    if na.is_some() || nb.is_some() {
        k.edit(|m| set(m, na.unwrap_or(a.1), nb.unwrap_or(b.1)));
    }
}

/// Selectable line with name, live value and explanation. True when picked.
fn mover_row(k: &mut Ink, r: Rect, s: Source, name: &str, what: &str, lit: bool) -> bool {
    let resp = k.ui.interact(r, Id::unique(("mv-row", s.id())), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text(what);
    let th = k.th;
    if lit || resp.hovered() {
        k.ui.painter().rect_filled(r, 4.0, if lit { th.ink } else { th.field_hi });
    }
    let c = if lit { th.field } else { th.ink };
    let mw = (r.width() * 0.34).min(90.0);
    let w = r.width() - mw - 22.0;
    let g = k.ui.painter().layout_no_wrap(name.into(), regular(12.0), c);
    let x = r.left() + 8.0;
    k.ui.painter().with_clip_rect(Rect::from_min_size(pos2(x, r.top()), vec2(w, r.height()))).galley(pos2(x, r.center().y - g.size().y / 2.0), g, c);
    let bar = Rect::from_min_size(pos2(r.right() - mw - 6.0, r.center().y - 3.0), vec2(mw, 6.0));
    k.meter(bar, s, c, if lit { th.field.gamma_multiply(0.25) } else { th.ink_a(0.18) });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, lit, name));
    resp.clicked()
}

fn wave(kind: u8, r: Rect, cycles: f32, phase: f32) -> Vec<Pos2> {
    let n = (r.width() / 1.5) as usize;
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            pos2(r.left() + t * r.width(), r.center().y - shape(kind, 0, (t * cycles * 0.9999 + phase) as f64) * r.height() * 0.5)
        })
        .collect()
}

fn lfo_page(k: &mut Ink, r: Rect, n: usize, l: Lfo, notes: bool) {
    let th = k.th;
    let set = |k: &Ink, f: &dyn Fn(&mut Lfo)| k.undoable(|m| f(&mut m.lfo[n]));
    let w = r.width() / SHAPES.len() as f32;
    for (s, name) in SHAPES.iter().enumerate() {
        let c = Rect::from_min_size(pos2(r.left() + s as f32 * w, r.top()), vec2(w - 4.0, 28.0));
        let resp = k.ui.interact(c, Id::unique(("mv-shape", s)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text(*name);
        let lit = l.shape as usize == s;
        k.ui.painter().rect(c, 4.0, if lit { th.ink } else if resp.hovered() { th.field_hi } else { Color32::TRANSPARENT }, Stroke::new(1.5, th.ink), StrokeKind::Inside);
        k.ui.painter().add(egui::Shape::line(wave(s as u8, c.shrink2(vec2(8.0, 8.0)), if s >= 5 { 5.0 } else { 1.0 }, 0.0), Stroke::new(1.8, if lit { th.field } else { th.ink })));
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, lit, *name));
        if resp.clicked() {
            set(k, &|l| l.shape = s as u8);
        }
    }
    let view = Rect::from_min_max(pos2(r.left(), r.top() + 42.0), pos2(r.right(), r.bottom() - 48.0));
    k.ui.painter().hline(view.x_range(), view.center().y, Stroke::new(1.0, th.ink_a(0.3)));
    k.ui.painter().add(egui::Shape::line(wave(l.shape, view.shrink2(vec2(0.0, 4.0)), if l.shape >= 5 { 6.0 } else { 2.0 }, l.phase), Stroke::new(2.5, th.ink)));
    // Where it is now, on a rail at the right edge.
    let y = view.center().y - k.sh.mover(Source::Lfo(n as u8)) * (view.height() * 0.5 - 4.0);
    k.ui.painter().circle(pos2(view.right() - 4.0, y), 6.0, th.field, Stroke::new(2.5, th.ink));

    let y = r.bottom() - 28.0;
    let cell = |x: f32, w: f32| Rect::from_min_size(pos2(r.left() + x, y), vec2(w, 26.0));
    if k.button(cell(0.0, 52.0), "sync", if l.sync { "Beats" } else { "Free" }, false).clicked() {
        set(k, &|l| l.sync = !l.sync);
    }
    if l.sync {
        let names: Vec<&str> = LENGTHS.iter().map(|x| x.0).collect();
        if let Some(x) = k.menu(cell(58.0, 96.0), "length", l.length as usize, &names) {
            set(k, &|l| l.length = x as u8);
        }
    } else if let Some(t) = k.number(cell(58.0, 96.0), ("hz", n), "Rate", &format!("{:.2} Hz", l.hz), unratio(l.hz, 0.01, 30.0), 0.0) {
        k.edit(|m| m.lfo[n].hz = ratio(t, 0.01, 30.0));
    }
    let w = if notes { 74.0 } else { r.width() - 170.0 };
    if let Some(t) = k.number(cell(170.0, w), ("phase", n), "Start", &format!("{:.0}°", l.phase * 360.0), l.phase, 0.0) {
        k.edit(|m| m.lfo[n].phase = t);
    }
    if notes {
        let x = 170.0 + w + 14.0;
        if k.button(cell(x, r.width() - x), "retrigger", "Restart", l.retrigger).on_hover_text("Start again with every note").clicked() {
            set(k, &|l| l.retrigger = !l.retrigger);
        }
    }
}

fn steps_page(k: &mut Ink, r: Rect, m: &Movement) {
    let th = k.th;
    let view = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - 42.0));
    let n = m.step_count as usize;
    let w = view.width() / n as f32;
    let resp = k.ui.interact(view, Id::unique("mv-steps"), Sense::click_and_drag());
    if resp.drag_started() || resp.clicked() {
        k.sh.checkpoint("Steps");
    }
    if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.clicked()) {
        let i = (((p.x - view.left()) / w).max(0.0) as usize).min(n - 1);
        let v = ((view.center().y - p.y) / (view.height() * 0.5)).clamp(-1.0, 1.0);
        k.edit(|m| m.steps[i] = if v.abs() < 0.04 { 0.0 } else { v });
    }
    for i in 0..n {
        let c = Rect::from_min_size(pos2(view.left() + i as f32 * w, view.top()), vec2(w, view.height())).shrink2(vec2(1.5, 0.0));
        k.ui.painter().rect_filled(c, 3.0, th.ink_a(if i % 4 == 0 { 0.16 } else { 0.09 }));
        let y = c.center().y - m.steps[i] * c.height() * 0.5;
        let bar = Rect::from_min_max(pos2(c.left(), y.min(c.center().y) - 1.0), pos2(c.right(), y.max(c.center().y) + 1.0)).intersect(c);
        k.ui.painter().rect_filled(bar, 2.0, th.ink);
    }
    let y = view.center().y - k.sh.mover(Source::Steps) * view.height() * 0.5;
    k.ui.painter().hline(view.x_range(), y, Stroke::new(1.5, th.field_hi));
    let y = r.bottom() - 28.0;
    let w = (r.width() - 28.0) / 3.0;
    let cell = |i: f32| Rect::from_min_size(pos2(r.left() + i * (w + 14.0), y), vec2(w, 26.0));
    let span = (STEPS - 1) as f32;
    if let Some(t) = k.number(cell(0.0), "count", "Steps", &n.to_string(), (m.step_count as f32 - 1.0) / span, 0.0) {
        // A drag moves less than one step per frame, so collect it.
        let id = Id::unique("mv-count");
        let was = (m.step_count as f32 - 1.0) / span;
        let acc = k.ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0) + t - was;
        let whole = (acc * span).trunc();
        k.ui.data_mut(|d| d.insert_temp(id, acc - whole / span));
        if whole != 0.0 {
            k.edit(|m| m.step_count = (m.step_count as f32 + whole).clamp(1.0, STEPS as f32) as u8);
        }
    }
    let names: Vec<&str> = LENGTHS.iter().map(|x| x.0).collect();
    if let Some(x) = k.menu(cell(1.0), "step-length", m.step_length as usize, &names) {
        k.undoable(|m| m.step_length = x as u8);
    }
    if let Some(t) = k.number(cell(2.0), "glide", "Glide", &format!("{:.0} %", m.step_glide * 100.0), m.step_glide, 0.0) {
        k.edit(|m| m.step_glide = t);
    }
}

fn loop_page(k: &mut Ink, r: Rect, m: &Movement, panel: &mut Panel) {
    let th = k.th;
    let rec = &k.sh.recorder;
    let state = rec.state.load(Relaxed);
    let view = Rect::from_min_max(pos2(r.left(), r.top() + 26.0), pos2(r.right(), r.bottom() - 42.0));
    let knob = k.sh.specs[(rec.param.load(Relaxed) as usize).min(k.sh.specs.len() - 1)].name;
    let say = match state {
        recording::ARMED => format!("Turn {knob} now. Recording starts when it moves."),
        recording::RUNNING => format!("Recording {knob}…"),
        _ if m.loop_beats > 0.0 => format!("Repeats every {} beats.", m.loop_length(k.sh.clock.beats_per_bar.get() as f64)),
        _ => "Right-click a knob and choose Record a move.".into(),
    };
    k.text(r.left_top(), Align2::LEFT_TOP, &say, state != recording::IDLE);
    k.ui.painter().rect_filled(view, 4.0, th.ink_a(0.1));
    k.ui.painter().hline(view.x_range(), view.center().y, Stroke::new(1.0, th.ink_a(0.3)));
    let line = |v: &dyn Fn(usize) -> f32| -> Vec<Pos2> {
        let peak = (0..LOOP).fold(0.05f32, |a, i| a.max(v(i).abs()));
        (0..=LOOP).map(|i| pos2(view.left() + i as f32 / LOOP as f32 * view.width(), view.center().y - v(i % LOOP) / peak * (view.height() * 0.5 - 6.0))).collect()
    };
    if state == recording::RUNNING {
        let base = rec.base.get();
        k.ui.painter().add(egui::Shape::line(line(&|i| rec.data[i].get() - base), Stroke::new(2.0, th.ink_a(0.6))));
    } else if m.loop_beats > 0.0 {
        k.ui.painter().add(egui::Shape::line(line(&|i| m.looped[i]), Stroke::new(2.5, th.ink)));
    }
    let y = r.bottom() - 28.0;
    let w = (r.width() - 24.0) / 5.0;
    for (n, (b, name)) in [(1, "1 bar"), (2, "2 bars"), (4, "4 bars"), (8, "8 bars")].into_iter().enumerate() {
        let c = Rect::from_min_size(pos2(r.left() + n as f32 * (w + 6.0), y), vec2(w, 26.0));
        if k.button(c, ("beats", n), name, if m.loop_beats > 0. { m.loop_bars == b } else { panel.bars == b }).clicked() {
            panel.bars = b;
            // Before a recording this chooses its length; afterwards it stretches the loop.
            if m.loop_beats > 0.0 {
                let span = k.sh.clock.beats_per_bar.get() * b as f32;
                k.undoable(|m| {
                    m.loop_bars = b;
                    m.loop_beats = span.clamp(0.25, 64.);
                });
            }
        }
    }
    let c = Rect::from_min_size(pos2(r.left() + 4.0 * (w + 6.0), y), vec2(w, 26.0));
    let busy = state != recording::IDLE;
    if (busy || m.loop_beats > 0.0) && k.button(c, "loop-clear", if busy { "Cancel" } else { "Clear" }, false).clicked() {
        rec.state.store(recording::IDLE, Relaxed);
        if !busy {
            k.undoable(|m| {
                m.loop_beats = 0.0;
                m.loop_bars = 0;
                m.looped = [0.0; LOOP];
                let to: Vec<_> = m.routes().filter(|r| r.source == Source::Loop).map(|r| r.param as usize).collect();
                to.into_iter().for_each(|i| _ = m.connect(Source::Loop, i, 0.0));
            });
        }
    }
}

fn camera_page(k: &mut Ink, r: Rect, m: &Movement, panel: &mut Panel) {
    let live = ct_core::camera::shared().is_some_and(|b| b.is_live());
    let rows = CHANNELS.len().div_ceil(2);
    let foot = 34.0;
    let (w, h) = (r.width() / 2.0, (r.height() - foot) / rows as f32);
    for (n, (_, name, what)) in CHANNELS.iter().enumerate() {
        let c = Rect::from_min_size(pos2(r.left() + (n / rows) as f32 * w, r.top() + (n % rows) as f32 * h), vec2(w - 4.0, h - 1.0));
        if mover_row(k, c, Source::Camera(n as u8), name, what, panel.camera as usize == n) {
            panel.camera = n as u8;
        }
    }
    let c = Rect::from_min_max(pos2(r.right() - 110.0, r.bottom() - 28.0), r.max - vec2(0.0, 2.0));
    if k.button(c, "hold", "Hold", m.camera_hold).on_hover_text("Keep the last value when the hand leaves the picture").clicked() {
        k.undoable(|m| m.camera_hold = !m.camera_hold);
    }
    let p = pos2(r.left(), r.bottom() - 15.0);
    if live {
        k.ui.painter().circle_filled(p + vec2(6.0, 0.0), 5.0, k.th.ink);
        k.text(p + vec2(18.0, 0.0), Align2::LEFT_CENTER, "Camera running", true);
    } else {
        k.text(p, Align2::LEFT_CENTER, "Start Common Tone Camera first.", true);
    }
}

/// Right-click menu of every control.
pub(crate) fn menu(ui: &mut Ui, sh: &Shared, i: usize, played: bool, mem: &mut ControlMem) {
    let m = sh.movement();
    ui.set_min_width(210.0);
    ui.label(RichText::new(format!("Move {}", sh.specs[i].name)).font(bold(13.0)));
    let source = |ui: &mut Ui, s: Source, mem: &mut ControlMem| {
        let d = m.depth(s, i);
        let on = d != 0.0;
        if ui.selectable_label(on, RichText::new(if on { format!("{}   {:+.0} %", s.name(), d * 100.0) } else { s.name() }).font(regular(13.0))).clicked() {
            sh.edit_movement("Movement", |m| {
                m.connect(s, i, if on { 0.0 } else { 0.25 });
            });
            mem.show = Some(s);
            ui.close();
        }
    };
    egui::ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
        for s in Source::all().filter(|s| *s != Source::Loop && !matches!(s, Source::Camera(_)) && (played || !s.is_played())) {
            source(ui, s, mem);
        }
        ui.collapsing(RichText::new("Camera").font(regular(13.0)), |ui| {
            for s in Source::all().filter(|s| matches!(s, Source::Camera(_))) {
                source(ui, s, mem);
            }
        });
    });
    ui.separator();
    if ui.button(RichText::new("Record a move").font(regular(13.0))).clicked() {
        mem.record = Some(i);
        ui.close();
    }
    if m.routes().any(|r| r.param as usize == i) && ui.button(RichText::new("Stop moving it").font(regular(13.0))).clicked() {
        sh.edit_movement("Movement", |m| {
            for r in &mut m.routes {
                if r.param as usize == i {
                    r.source = Source::None;
                    r.depth = 0.0;
                }
            }
        });
        ui.close();
    }
}

/// Ring segment from where the knob rests to where movement has it now.
pub(crate) fn ring(ui: &Ui, c: Pos2, r: f32, a0: f32, a1: f32, th: &Theme) {
    let col = if th.dark { th.field } else { th.text };
    if (a1 - a0).abs() > 0.004 {
        ui.painter().add(arc(c, r, a0, a1, Stroke::new(2.0, col)));
    }
    ui.painter().circle_filled(c + r * vec2(a1.cos(), a1.sin()), 3.0, col);
}
