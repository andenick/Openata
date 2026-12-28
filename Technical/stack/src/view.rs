use super::*;
use ct_ui::{
    Align2, Hero, Rect,
    egui::{CursorIcon, Id, Popup, Sense},
    theme::{bold, mono, regular},
    vec2,
};

fn legends(kind: usize, x: f32, y: f32) -> [(&'static str, String); 2] {
    let percent = |v: f32| format!("{:.0}%", 100. * v);
    let beats = || DIVISION[division(x)].to_owned();
    match kind {
        0 => [("Drive", format!("{:.1} dB", x * 24.08)), ("Tone", percent(y))],
        1 => [
            ("Cutoff", format!("{:.0} Hz", dsp::cutoff(x))),
            ("Resonance", percent(y)),
        ],
        2 => [("Rate", format!("{:.2} Hz", dsp::rate(x))), ("Depth", percent(y))],
        3 => [("Time", beats()), ("Feedback", percent(y * 0.7))],
        4 => [("Decay", percent(x)), ("Damping", percent(y))],
        5 => [("Period", beats()), ("Depth", percent(y))],
        6 => [
            ("Width", percent(2. * x)),
            ("Balance", format!("{:+.0}%", 200. * y - 100.)),
        ],
        7 => [
            ("Threshold", format!("{:.0} dB", -6. - 36. * x)),
            ("Ratio", format!("{:.1}x", 1. + 11. * y)),
        ],
        _ => [
            ("Bits", dsp::bits(x).to_string()),
            ("Hold", format!("{} smp", dsp::hold(y))),
        ],
    }
}
fn slider(h: &mut Hero, r: Rect, i: usize, label: &str, value: &str) {
    let response =
        h.ui.interact(r, Id::unique(("stack slider", i)), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::ResizeVertical);
    ct_ui::controls::drive(h.ui, &response, h.sh, i, h.ctl);
    let th = h.th;
    let p = h.ui.painter();
    let hot = response.hovered() || response.has_focus() || response.dragged();
    p.rect_filled(r, 4., th.ink_a(if hot { 0.16 } else { 0.055 }));
    p.text(
        r.left_center() + vec2(6., -2.),
        Align2::LEFT_CENTER,
        label,
        regular(12.),
        th.ink,
    );
    p.text(
        r.right_center() + vec2(-6., -2.),
        Align2::RIGHT_CENTER,
        value,
        mono(11.5),
        th.ink,
    );
    let a = r.left_bottom() + vec2(5., -4.);
    let bar = vec2(r.width() - 10., 0.);
    p.line_segment([a, a + bar], (2., th.ink_a(0.16)));
    p.line_segment([a, a + bar * h.sh.norm(i)], (2., th.ink));
}
fn move_button(h: &mut Hero, r: Rect, row: usize, order: [usize; N], up: bool) {
    let slot = order[row];
    let enabled = if up { row > 0 } else { row < N - 1 };
    let mut hot = false;
    if enabled {
        let click =
            h.ui.interact(r, Id::unique(("stack move", slot, up)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(if up { "Move earlier" } else { "Move later" });
        hot = click.hovered() || click.has_focus();
        if click.clicked() {
            let mut next = order;
            next.swap(row, if up { row - 1 } else { row + 1 });
            h.sh.checkpoint("Move effect");
            h.sh.edit_plain(ORDER, encode(next) as f32);
        }
    }
    let d = if up { -2.5 } else { 2.5 };
    let p = h.ui.painter();
    let c = r.center();
    p.rect_filled(r, 4., h.th.ink_a(if hot { 0.2 } else { 0.06 }));
    for side in [-5., 5.] {
        p.line_segment(
            [c + vec2(side, -d), c + vec2(0., d)],
            (1.6, h.th.ink_a(if enabled { 1. } else { 0.22 })),
        );
    }
}
pub fn draw(h: &mut Hero) {
    let order = decode(h.p(ORDER) as usize);
    let th = h.th;
    let origin = h.rect.left_top();
    let point = |x, y| origin + vec2(x, y);
    for (x, title) in [
        (0., "SLOT"),
        (45., "MOVE"),
        (91., "USE"),
        (144., "EFFECT"),
        (285., "CONTROLS"),
        (614., "MIX"),
        (695., "PEAK"),
    ] {
        h.ui.painter()
            .text(point(x, 0.), Align2::LEFT_TOP, title, bold(10.5), th.ink_a(0.78));
    }
    for (row, slot) in order.into_iter().enumerate() {
        let y = 20. + row as f32 * 31.5;
        let cell = |x, w| Rect::from_min_size(point(x, y), vec2(w, 26.));
        let idx = base(slot);
        let on = h.on(idx + 1);
        let kind = h.p(idx) as usize;
        let p = h.ui.painter();
        p.text(
            cell(0., 24.).center(),
            Align2::CENTER_CENTER,
            SLOT[slot],
            bold(15.),
            th.ink,
        );
        move_button(h, cell(29., 24.), row, order, true);
        move_button(h, cell(56., 24.), row, order, false);
        let button = cell(86., 44.);
        let resp =
            h.ui.interact(button, Id::unique(("stack bypass", slot)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
        h.ui.painter()
            .rect_filled(button, 5., if on { th.ink } else { th.ink_a(0.11) });
        h.ui.painter().text(
            button.center(),
            Align2::CENTER_CENTER,
            if on { "On" } else { "Off" },
            bold(12.),
            if on { th.field } else { th.ink },
        );
        if resp.clicked() {
            h.sh.checkpoint("Switch slot");
            h.sh.edit_plain(idx + 1, if on { 0. } else { 1. });
        }
        let menu = cell(136., 132.);
        let resp =
            h.ui.interact(menu, Id::unique(("stack effect", slot)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
        h.ui.painter()
            .rect_filled(menu, 5., th.ink_a(if resp.hovered() { 0.2 } else { 0.10 }));
        h.ui.painter().text(
            menu.left_center() + vec2(8., 0.),
            Align2::LEFT_CENTER,
            FX[kind],
            bold(13.),
            th.ink,
        );
        let arrow = menu.right_center() - vec2(13., 0.);
        for side in [-4., 4.] {
            h.ui.painter()
                .line_segment([arrow + vec2(side, -2.), arrow + vec2(0., 2.)], (1.4, th.ink));
        }
        Popup::menu(&resp).show(|ui| {
            ui.set_min_width(128.);
            for (k, effect) in FX.iter().enumerate() {
                if ui.selectable_label(k == kind, *effect).clicked() {
                    h.sh.checkpoint("Replace effect");
                    h.sh.edit_plain(idx, k as f32);
                    ui.close();
                }
            }
        });
        let [a, b] = legends(kind, h.p(idx + 2), h.p(idx + 3));
        slider(h, cell(278., 155.), idx + 2, a.0, &a.1);
        slider(h, cell(441., 155.), idx + 3, b.0, &b.1);
        slider(h, cell(606., 78.), slot, "Wet", &format!("{:.0}%", 100. * h.p(slot)));
        let meter = cell(695., 35.);
        let level = ((h.slot(slot).max(1e-6).log10() * 20. + 48.) / 48.).clamp(0., 1.);
        for j in 0..8 {
            let tick = Rect::from_min_size(meter.left_top() + vec2(4.5 * j as f32, 6.), vec2(3., 14.));
            h.ui.painter()
                .rect_filled(tick, 1., th.ink_a(if level * 8. > j as f32 && on { 1. } else { 0.15 }));
        }
    }
}
