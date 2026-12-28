//! Small pieces of the window that `ct-ui` does not have.

use ct_ui::theme::{bold, regular};
use ct_ui::{Color32, Pos2, Rect, Theme, Vec2, pos2, vec2};
use egui::{CursorIcon, FontId, Id, Mesh, Painter, Response, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo};

/// One line of text from its middle left, shortened with "…" where it has to be. Returns its end.
pub fn line(p: &Painter, at: Pos2, text: &str, font: FontId, col: Color32, width: f32) -> f32 {
    let mut job = egui::text::LayoutJob::simple(text.replace('\n', " "), font, col, width.max(1.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let g = p.layout_job(job);
    let w = g.size().x;
    p.galley(at - vec2(0.0, g.size().y / 2.0), g, col);
    at.x + w
}

/// Text over several lines.
pub fn para(ui: &mut Ui, text: &str, font: FontId, col: Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font).color(col)).wrap().selectable(false));
}
pub fn heading(ui: &mut Ui, text: &str, th: &Theme) {
    ui.add_space(14.0);
    para(ui, text, bold(13.0), th.muted);
    ui.add_space(3.0);
}

/// A button that takes a whole row of the layout.
pub fn row_button(ui: &mut Ui, id: &str, text: &str, th: &Theme, lit: bool, enabled: bool) -> Response {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    ct_ui::controls::button(ui, r, id, text, th, lit, enabled)
}
/// A button as wide as its text.
pub fn small_button(ui: &mut Ui, id: &str, text: &str, th: &Theme, enabled: bool) -> Response {
    let w = ui.painter().layout_no_wrap(text.into(), regular(13.0), th.text).size().x + 24.0;
    let (r, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
    ct_ui::controls::button(ui, r, id, text, th, false, enabled)
}

/// One choice in the left column: an optional colour, a name, and how many there are.
pub fn choice(ui: &mut Ui, id: (&str, &str), text: &str, count: usize, colour: Option<Color32>, lit: bool, th: &Theme) -> bool {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::hover());
    let resp = ui.interact(r, Id::unique(id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if lit || resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(r, 4.0, if lit { th.field } else { th.raised });
    }
    let (ink, quiet) = if lit { (th.ink, th.ink) } else { (th.text, th.muted) };
    let mut x = r.left() + 9.0;
    if let Some(c) = colour {
        let s = Rect::from_center_size(pos2(x + 5.0, r.center().y), Vec2::splat(11.0));
        ui.painter().rect(s, 2.0, c, Stroke::new(1.0, th.ink.gamma_multiply(0.35)), StrokeKind::Inside);
        x += 18.0;
    }
    let n = ui.painter().text(pos2(r.right() - 9.0, r.center().y), egui::Align2::RIGHT_CENTER, count.to_string(), regular(11.5), quiet);
    line(ui.painter(), pos2(x, r.center().y), text, if lit { bold(13.0) } else { regular(13.0) }, ink, n.left() - x - 6.0);
    resp.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, lit, format!("{text}, {count}")));
    resp.clicked()
}

/// A word in a frame, in a flowing row.
pub fn chip(ui: &mut Ui, id: (&str, &str), text: &str, th: &Theme, lit: bool) -> Response {
    let g = ui.painter().layout_no_wrap(text.into(), regular(12.0), if lit { th.ink } else { th.text });
    let (r, _) = ui.allocate_exact_size(g.size() + vec2(16.0, 7.0), Sense::hover());
    let resp = ui.interact(r, Id::unique(id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let fill = if lit { th.field } else if resp.hovered() || resp.has_focus() { th.raised_hover } else { th.raised };
    ui.painter().rect(r, 11.0, fill, Stroke::new(1.0, th.line), StrokeKind::Inside);
    ui.painter().galley(r.center() - g.size() / 2.0, g, th.text);
    resp.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, lit, text));
    resp
}

/// The star of a favourite. Returns whether it was clicked.
pub fn star(ui: &mut Ui, at: Pos2, id: &str, on: bool, ink: Color32) -> bool {
    let r = Rect::from_center_size(at, Vec2::splat(26.0));
    let resp = ui.interact(r, Id::unique(("star", id)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let points: Vec<Pos2> = (0..10)
        .map(|k| {
            let a = std::f32::consts::PI * (k as f32 / 5.0 - 0.5);
            at + Vec2::angled(a) * if k % 2 == 0 { 8.0 } else { 3.5 }
        })
        .collect();
    let ink = if on || resp.hovered() || resp.has_focus() { ink } else { ink.gamma_multiply(0.55) };
    if on {
        let mut m = Mesh::default();
        m.colored_vertex(at, ink);
        points.iter().for_each(|p| m.colored_vertex(*p, ink));
        (0..10).for_each(|k| m.add_triangle(0, 1 + k, 1 + (k + 1) % 10));
        ui.painter().add(Shape::mesh(m));
    }
    ui.painter().add(Shape::closed_line(points, Stroke::new(1.4, ink)));
    resp.widget_info(|| WidgetInfo::selected(egui::Role::CheckBox, true, on, format!("Favourite: {id}")));
    resp.clicked()
}

pub fn tick(p: &Painter, c: Pos2, ink: Color32) {
    p.add(Shape::line(vec![c + vec2(-4.5, 0.0), c + vec2(-1.5, 3.5), c + vec2(5.0, -4.0)], Stroke::new(1.8, ink)));
}
