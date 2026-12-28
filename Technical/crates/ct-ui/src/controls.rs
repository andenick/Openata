//! Knobs, selectors and switches bound to parameters.
//!
//! Shared behaviour: drag up/down, Shift or Ctrl for fine, wheel, arrow keys, Page Up/Down, Home and
//! End when focused, double-click or Delete for the default, click the number to type a value.
//!
//! A knob's arc runs from its default to where it is now, and a tick marks the default. An
//! untouched control shows no arc, so one look tells what has been changed.

use crate::theme::{Theme, bold, mono, regular};
use ct_core::{Range, Shared, Source, now_ms};
use egui::{Align2, Color32, CursorIcon, Id, Key, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use std::f32::consts::PI;
use std::sync::atomic::Ordering::Relaxed;

const START: f32 = 0.75 * PI;
const SWEEP: f32 = 1.5 * PI;
const DRAG_PX: f32 = 180.0;

#[derive(Default)]
pub struct ControlMem {
    typing: Option<(usize, String, bool)>,
    /// Parameter under the pointer, for the help line.
    pub hover: Option<usize>,
    drag_acc: f32,
    /// While set, dragging a control sets how far this mover turns it.
    pub assign: Option<Source>,
    /// The plugin plays notes, so movers driven by touch make sense.
    pub(crate) played: bool,
    /// Requests from a control's menu: open this mover, record this knob.
    pub(crate) show: Option<Source>,
    pub(crate) record: Option<usize>,
}

impl ControlMem {
    pub fn new(played: bool) -> Self {
        Self { played, ..Default::default() }
    }
}

pub fn arc(c: Pos2, r: f32, a0: f32, a1: f32, stroke: Stroke) -> Shape {
    let n = ((a1 - a0).abs() * r / 3.0).ceil().clamp(2.0, 96.0) as usize;
    let pts = (0..=n)
        .map(|k| {
            let a = a0 + (a1 - a0) * k as f32 / n as f32;
            c + r * vec2(a.cos(), a.sin())
        })
        .collect();
    Shape::line(pts, stroke)
}

fn halo(ui: &Ui, sh: &Shared, i: usize, th: &Theme, c: Pos2, r: f32) {
    let age = now_ms().saturating_sub(sh.agent.touched[i].load(Relaxed));
    // A still ring that stays for four seconds and fades over the last one. Nothing pulses.
    if age < 4000 {
        let k = ((4000 - age) as f32 / 1000.0).min(1.0);
        let col = if th.dark { th.field } else { th.ink };
        ui.painter().circle_stroke(c, r + 5.0, Stroke::new(2.0, col.gamma_multiply(k)));
        ui.ctx().request_repaint();
    }
}

fn destination(sh:&Shared, i:usize) -> Option<(&'static ct_core::P,bool)> {
    sh.specs[i].host?.targets.get(sh.mode()).copied().flatten()
}
fn display_value(sh:&Shared,i:usize)->String{
    if let Some((s,rev))=destination(sh,i) {
        s.format(s.to_plain(if rev {1.-sh.norm(i)}else{sh.norm(i)}))
    } else {sh.specs[i].format(sh.plain(i))}
}
fn read_value(sh:&Shared,i:usize,text:&str)->Option<f32>{
    if let Some((s,rev))=destination(sh,i) {
        let n=s.to_norm(s.parse(text)?);
        Some(sh.specs[i].to_plain(if rev {1.-n}else{n}))
    }else{sh.specs[i].parse(text)}
}
fn reset_control(sh:&Shared,i:usize) {
    let spec=&sh.specs[i];
    let n=spec.host.and_then(|h| h.defaults.get(sh.mode())).copied().unwrap_or_else(|| spec.to_norm(spec.default));
    sh.begin(i);sh.set_norm(i,n);sh.end(i);
}

/// Everything that turns pointer and keyboard input into parameter edits. Public so that custom
/// hero controls can behave exactly like knobs.
pub fn drive(ui: &Ui, resp: &Response, sh: &Shared, i: usize, mem: &mut ControlMem) {
    let spec = &sh.specs[i];
    if resp.hovered() || resp.dragged() || resp.has_focus() {
        mem.hover = Some(i);
    }
    if !spec.is_selector() { context_menu(resp, sh, i, mem); }
    if let Some(s) = mem.assign && !spec.is_selector() {
        if resp.drag_started() {
            sh.checkpoint("Movement");
            mem.drag_acc = sh.movement().depth(s, i);
        }
        if resp.dragged() {
            let fine = ui.input(|x| x.modifiers.shift || x.modifiers.command);
            let d = resp.drag_delta();
            mem.drag_acc = (mem.drag_acc + (d.x * 0.35 - d.y) / DRAG_PX * if fine { 0.12 } else { 1.0 }).clamp(-1.0, 1.0);
            let mut m = sh.movement();
            // Close to nothing means nothing, so a route can be dragged away.
            m.connect(s, i, if mem.drag_acc.abs() < 0.01 { 0.0 } else { mem.drag_acc });
            sh.set_movement(m);
        }
        return;
    }
    if resp.drag_started() {
        sh.checkpoint(spec.name);
        sh.begin(i);
        mem.drag_acc = sh.norm(i);
        resp.request_focus();
    }
    let step = spec.steps();
    if resp.dragged() {
        let fine = ui.input(|x| x.modifiers.shift || x.modifiers.command);
        let d = resp.drag_delta();
        let px = step.map_or(DRAG_PX, |s| (s as f32 * 14.0).clamp(60.0, 220.0));
        mem.drag_acc = (mem.drag_acc + (d.x * 0.35 - d.y) / px * if fine { 0.12 } else { 1.0 }).clamp(0.0, 1.0);
        let v = spec.to_norm(spec.to_plain(mem.drag_acc));
        if v != sh.norm(i) {
            sh.set_norm(i, v);
        }
    }
    if resp.drag_stopped() {
        sh.end(i);
    }
    if resp.double_clicked() {
        sh.checkpoint(spec.name);
        reset_control(sh,i);
    }
    let mut nudge = 0.0;
    if resp.hovered() {
        let w = ui.input(|x| x.smooth_scroll_delta().y * if x.modifiers.shift { 0.1 } else { 1.0 });
        if w != 0.0 {
            nudge += match step {
                Some(s) => w.signum() / s.max(1) as f32 * if w.abs() > 4.0 { 1.0 } else { 0.0 },
                None => w * 0.0008,
            };
        }
    }
    if resp.has_focus() {
        let unit = step.map_or(0.01, |s| 1.0 / s.max(1) as f32);
        ui.input(|x| {
            let fine = if x.modifiers.shift && step.is_none() { 0.1 } else { 1.0 };
            let page = if step.is_some() { 1.0 } else { 10.0 };
            for (k, d) in [
                (Key::ArrowUp, fine),
                (Key::ArrowRight, fine),
                (Key::ArrowDown, -fine),
                (Key::ArrowLeft, -fine),
                (Key::PageUp, page),
                (Key::PageDown, -page),
                (Key::Home, -1e6),
                (Key::End, 1e6),
            ] {
                if x.key_pressed(k) {
                    nudge += d * unit;
                }
            }
        });
        if ui.input(|x| x.key_pressed(Key::Delete) || x.key_pressed(Key::Backspace)) {
            sh.checkpoint(spec.name);
            reset_control(sh,i);
        }
    }
    if nudge != 0.0 {
        sh.checkpoint_nudge(spec.name);
        let v = spec.to_norm(spec.to_plain(sh.norm(i) + nudge));
        sh.begin(i);
        sh.set_norm(i, v);
        sh.end(i);
    }
    resp.widget_info(|| {
        let mut w = egui::WidgetInfo::slider(true, sh.plain(i) as f64, spec.name);
        w.current_text_value = Some(display_value(sh,i));
        w
    });
}

fn context_menu(resp: &Response, sh: &Shared, i: usize, mem: &mut ControlMem) {
    let played = mem.played;
    egui::Popup::context_menu(resp)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| crate::movement::menu(ui, sh, i, played, mem));
}

/// The number under a control. Click it to type.
fn value_text(ui: &mut Ui, rect: Rect, sh: &Shared, i: usize, th: &Theme, mem: &mut ControlMem, size: f32, active: bool) {
    let spec = &sh.specs[i];
    if let Some((k, text, fresh)) = &mut mem.typing
        && *k == i
    {
        let te = ui.put(
            rect.expand2(vec2(2.0, 1.0)),
            egui::TextEdit::singleline(text).font(mono(size)).align(Align2::CENTER_CENTER).margin(vec2(2.0, 0.0)),
        );
        if std::mem::take(fresh) {
            te.request_focus();
        }
        if te.lost_focus() {
            if ui.input(|x| !x.key_pressed(Key::Escape))
                && let Some(v) = read_value(sh,i,text)
            {
                sh.checkpoint(spec.name);
                sh.edit_plain(i, v);
            }
            mem.typing = None;
        }
        return;
    }
    let r = ui.interact(rect, Id::unique(("val", i)), Sense::click()).on_hover_cursor(CursorIcon::Text);
    if r.hovered() {
        mem.hover = Some(i);
    }
    if r.clicked() {
        mem.typing = Some((i, display_value(sh,i), true));
    }
    let col = if active || r.hovered() { th.text } else { th.muted };
    let text = match mem.assign.map(|s| sh.movement().depth(s, i)) {
        Some(d) if d != 0.0 => format!("{:+.0} %", d * 100.0),
        Some(_) => "–".into(),
        None => display_value(sh,i),
    };
    fit_text(ui, rect.center(), &text, mono(size), col, rect.width());
}

/// Centred text that shrinks slightly, then ellipsises, rather than overflowing.
pub fn fit_text(ui: &Ui, c: Pos2, text: &str, font: egui::FontId, col: Color32, width: f32) {
    let p = ui.painter();
    let mut f = font;
    let mut t = text.to_string();
    let mut g = p.layout_no_wrap(t.clone(), f.clone(), col);
    if g.size().x > width {
        f.size = (f.size * width / g.size().x).max(f.size * 0.82);
        g = p.layout_no_wrap(t.clone(), f.clone(), col);
        while g.size().x > width && t.chars().count() > 2 {
            t.pop();
            g = p.layout_no_wrap(format!("{}…", t.trim_end()), f.clone(), col);
        }
    }
    p.galley(c - g.size() / 2.0, g, col);
}

/// The heading already identifies the source. Keep the full parameter name
/// for host automation, Push, accessibility, undo and the hover text.
fn detail_label(spec: &ct_core::P) -> &'static str {
    if spec.host.is_none() {
        return spec.name;
    }
    let name = spec.name.strip_prefix(spec.group)
        .and_then(|rest| rest.strip_prefix(" · "))
        .filter(|rest| !rest.is_empty())
        .unwrap_or(spec.name);
    match (spec.group, name) {
        ("Touch", "Press to") => "Press target",
        ("Touch", "Press") => "Press depth",
        ("Touch", "Slide to") => "Y Slide target",
        ("Touch", "Slide") => "Y Slide depth",
        ("Touch", "Side to") => "X Side target",
        ("Touch", "Side") => "X Side depth",
        ("Sound", "Ground enters at") => "Ground entry",
        ("Sound", "Body enters at") => "Body entry",
        ("Sound", "Air enters at") => "Air entry",
        ("Sound", "Pulse enters at") => "Pulse entry",
        ("Takes", "One take per key") => "1 take per key",
        ("Cabinet", "Cabinet low cut") => "Low cut",
        ("Cabinet", "Cabinet high cut") => "High cut",
        _ => name,
    }
}

/// Draws whichever control suits the parameter into `cell`.
pub fn control(ui: &mut Ui, cell: Rect, sh: &Shared, i: usize, th: &Theme, mem: &mut ControlMem, big: bool) {
    let spec = &sh.specs[i];
    let (name_sz, val_sz) = if big { (13.0, 12.5) } else { (11.5, 11.0) };
    let name_c = pos2(cell.center().x, cell.bottom() - if big { 28.0 } else { 23.5 });
    let val = Rect::from_center_size(pos2(cell.center().x, cell.bottom() - if big { 12.0 } else { 9.0 }), vec2(cell.width() - 6.0, if big { 16.0 } else { 14.0 }));
    let body = Rect::from_min_max(cell.min, pos2(cell.right(), name_c.y - if big { 10.0 } else { 8.0 }));
    let id = Id::unique(("ctl", i));
    let caption = |ui: &mut Ui, center: Pos2| {
        let text = if big { spec.name } else { detail_label(spec) };
        fit_text(ui, center, text, bold(name_sz), th.text, cell.width() - 4.);
        if !big && spec.host.is_some() {
            let label = Rect::from_center_size(center, vec2(cell.width() - 4., 13.));
            ui.interact(label, id.with("caption"), Sense::hover()).on_hover_text(spec.name);
        }
    };
    if spec.host.is_some_and(|h| h.targets.get(sh.mode()).is_some_and(|t|t.is_none())) {
        fit_text(ui,body.center(),"–",regular(16.),th.muted,cell.width());
        caption(ui, name_c);
        fit_text(ui,val.center(),"Inactive",regular(11.),th.muted,cell.width());
        return;
    }
    let local = destination(sh,i);
    let range=local.map_or(spec.range,|(s,_)|s.range);
    match range {
        Range::Toggle if spec.range==Range::Toggle => {
            let w = if big { 44.0 } else { 36.0 };
            let r = Rect::from_center_size(body.center(), vec2(w, w * 0.54));
            let resp = ui.interact(r.expand(5.0), id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            toggle_input(ui, &resp, sh, i, mem);
            let on = sh.plain(i) >= 0.5;
            let t = ui.ctx().animate_bool_with_time(id.with("t"), on, 0.09);
            let rad = r.height() / 2.0;
            let p = ui.painter();
            let bg = if on { th.field } else if resp.hovered() { th.raised_hover } else { th.raised };
            p.rect(r, rad, bg, Stroke::new(1.0, if on { th.field_lo } else { th.line }), StrokeKind::Inside);
            let x = egui::lerp(r.left() + rad..=r.right() - rad, t);
            p.circle_filled(pos2(x, r.center().y), rad - 4.0, if on { th.ink } else { th.muted });
            focus_ring(ui, &resp, r, rad, th);
            halo(ui, sh, i, th, r.center(), w * 0.55);
            caption(ui, name_c);
            fit_text(ui, val.center(), if on { "On" } else { "Off" }, mono(val_sz), th.muted, val.width());
        }
        Range::Choice(opts) => {
            let r = Rect::from_center_size(body.center(), vec2(cell.width() - 10.0, if big { 32.0 } else { 26.0 }));
            let resp = ui.interact(r, id, Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
            drive(ui, &resp, sh, i, mem);
            let p = ui.painter();
            p.rect(r, 4.0, if resp.hovered() { th.raised_hover } else { th.raised }, Stroke::new(1.0, th.line), StrokeKind::Inside);
            // Position ticks show how many options exist and where this one sits.
            let n = if spec.is_selector(){spec.host.unwrap().modes}else{opts.len()};
            if n <= 12 {
                let cur = ((opts.len()-1) as f32 * sh.norm(i)).round() as usize;
                let w = (r.width() - 12.0) / n as f32;
                for k in 0..n {
                    let x = r.left() + 6.0 + w * k as f32;
                    let on = k == cur;
                    p.hline(x + 1.0..=x + w - 1.0, r.bottom() - 4.0, Stroke::new(if on { 2.5 } else { 1.0 }, if on { th.text } else { th.line }));
                }
            }
            let c = r.center() - vec2(0.0, 2.0);
            fit_text(ui, c, &display_value(sh,i), bold(if big { 13.0 } else { 11.5 }), th.text, r.width() - 10.0);
            focus_ring(ui, &resp, r, 4.0, th);
            halo(ui, sh, i, th, r.center(), r.width() * 0.5);
            egui::Popup::menu(&resp).show(|ui| {
                ui.set_min_width(130.0);
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for (k, o) in opts.iter().take(n).enumerate() {
                        if ui.selectable_label(((opts.len()-1) as f32*sh.norm(i)).round() as usize == k, egui::RichText::new(*o).font(regular(13.0))).clicked() {
                            sh.checkpoint(spec.name);
                            sh.begin(i);
                            sh.set_norm(i, k as f32 / (opts.len()-1) as f32);
                            sh.end(i);
                            ui.close();
                        }
                    }
                });
            });
            caption(ui, pos2(name_c.x, name_c.y + 6.0));
        }
        _ => {
            let rad = (body.height().min(body.width()) / 2.0 - 4.0).min(if big { 27.0 } else { 19.0 });
            let c = body.center();
            let resp = ui
                .interact(Rect::from_center_size(c, Vec2::splat(rad * 2.0 + 10.0)), id, Sense::click_and_drag())
                .on_hover_cursor(CursorIcon::ResizeVertical);
            drive(ui, &resp, sh, i, mem);
            let active = resp.hovered() || resp.dragged();
            knob_face(ui, c, rad, sh.norm(i), spec.to_norm(spec.default), spec.steps(), big, active, th);
            let base = START + SWEEP * sh.norm(i);
            if let Some(d) = mem.assign.map(|s| sh.movement().depth(s, i)) {
                // The range this mover covers.
                let col = if th.dark { th.field } else { th.text };
                let both = mem.assign.is_some_and(|s| s.is_bipolar());
                let to = |d: f32| (base + SWEEP * d).clamp(START, START + SWEEP);
                if d != 0.0 {
                    ui.painter().add(arc(c, rad + 5.0, if both { to(-d) } else { base }, to(d), Stroke::new(3.0, col)));
                } else {
                    ui.painter().circle_stroke(c, rad + 5.0, Stroke::new(1.0, th.line));
                }
            } else if (sh.live(i) - sh.norm(i)).abs() > 1e-4 {
                crate::movement::ring(ui, c, rad + 5.0, base, START + SWEEP * sh.live(i), th);
            }
            if resp.has_focus() && !resp.dragged() {
                ui.painter().circle_stroke(c, rad + 4.5, Stroke::new(1.5, th.text));
            }
            halo(ui, sh, i, th, c, rad + 4.0);
            caption(ui, name_c);
            value_text(ui, val, sh, i, th, mem, val_sz, active);
        }
    }
}

fn focus_ring(ui: &Ui, resp: &Response, r: Rect, rad: f32, th: &Theme) {
    if resp.has_focus() {
        ui.painter().rect_stroke(r.expand(2.5), rad + 2.0, Stroke::new(1.5, th.text), StrokeKind::Outside);
    }
}

pub fn toggle_input(ui: &Ui, resp: &Response, sh: &Shared, i: usize, mem: &mut ControlMem) {
    context_menu(resp, sh, i, mem);
    if resp.hovered() || resp.has_focus() {
        mem.hover = Some(i);
    }
    let key = resp.has_focus() && ui.input(|x| x.key_pressed(Key::Space) || x.key_pressed(Key::Enter));
    if resp.clicked() || key {
        if let Some(s) = mem.assign {
            let d = if sh.movement().depth(s, i) != 0.0 { 0.0 } else { 1.0 };
            sh.edit_movement("Movement", |m| _ = m.connect(s, i, d));
            return;
        }
        sh.checkpoint(sh.specs[i].name);
        sh.edit_plain(i, 1.0 - sh.plain(i));
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, sh.plain(i) >= 0.5, sh.specs[i].name));
}

#[allow(clippy::too_many_arguments)]
fn knob_face(ui: &Ui, c: Pos2, r: f32, v: f32, held: f32, steps: Option<u32>, big: bool, active: bool, th: &Theme) {
    let p = ui.painter();
    let w = if big { 4.0 } else { 3.0 };
    p.add(arc(c, r, START, START + SWEEP, Stroke::new(w, th.line)));
    let a = START + SWEEP * v;
    let from = START + SWEEP * held;
    if (a - from).abs() > 0.01 {
        p.add(arc(c, r, from, a, Stroke::new(w, th.text)));
    }
    let inner = r - w * 1.35;
    let face = match (big, active) {
        (true, false) => th.field,
        (true, true) => th.field_hi,
        (false, false) => th.raised,
        (false, true) => th.raised_hover,
    };
    p.circle_filled(c, inner, face);
    if !big {
        p.circle_stroke(c, inner, Stroke::new(1.0, th.line));
    }
    if let Some(s) = steps.filter(|s| (1..=12).contains(s)) {
        for k in 0..=s {
            let a = START + SWEEP * k as f32 / s as f32;
            p.circle_filled(c + (r + w + 1.0) * vec2(a.cos(), a.sin()), 1.0, th.muted);
        }
    }
    let h = vec2(from.cos(), from.sin());
    p.line_segment([c + h * (r + w * 0.5 + 1.5), c + h * (r + w * 0.5 + 6.0)], Stroke::new(1.5, th.muted));
    let d = vec2(a.cos(), a.sin());
    let ink = if big { th.ink } else { th.text };
    p.line_segment([c + d * inner * 0.28, c + d * inner * 0.88], Stroke::new(if big { 3.5 } else { 2.5 }, ink));
}

/// A flat text button. Returns its response.
pub fn button(ui: &mut Ui, r: Rect, id: &str, text: &str, th: &Theme, lit: bool, enabled: bool) -> Response {
    let resp = ui.interact(r, Id::unique(("btn", id)), if enabled { Sense::click() } else { Sense::hover() });
    let resp = if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp };
    let fill = if lit { th.field } else if resp.hovered() && enabled { th.raised_hover } else { th.raised };
    ui.painter().rect(r, 4.0, fill, Stroke::new(1.0, if lit { th.field_lo } else { th.line }), StrokeKind::Inside);
    let col = if lit { th.ink } else if enabled { th.text } else { th.muted.gamma_multiply(0.6) };
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, bold(12.0), col);
    focus_ring(ui, &resp, r, 4.0, th);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, id));
    resp
}
