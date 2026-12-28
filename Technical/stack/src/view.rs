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

mod classic;
mod faces;
mod metal;
use ct_ui::{
    Color32 as C,
    egui::{self, Event, Key, Response, StrokeKind, TouchPhase},
    pos2,
};
use faces::{color, palette};
use metal::{Finish, Part};
use std::sync::atomic::Ordering::Relaxed;

fn replace(h: &mut Hero, resp: &Response, slot: usize) {
    let idx = base(slot);
    let kind = h.p(idx) as usize;
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::ComboBox,
            true,
            format!("{} · {} · Replace effect", SLOT[slot], FX[kind]),
        )
    });
    Popup::menu(resp).show(|ui| {
        ui.set_width(248.);
        for (k, name) in FX.iter().enumerate() {
            let size = if h.rack.roomy { 40. } else { 28. };
            if ui
                .add_sized([248., size], egui::Button::selectable(k == kind, *name))
                .clicked()
            {
                if k != kind {
                    h.sh.checkpoint("Replace effect");
                    h.sh.edit_plain(idx, k as f32);
                }
                ui.close();
            }
        }
        ui.separator();
        if h.sh
            .movement()
            .routes
            .iter()
            .any(|r| r.source != ct_core::Source::None && (r.param as usize == idx + 2 || r.param as usize == idx + 3))
        {
            ui.strong("Movement is assigned to this slot.");
        }
        ui.label(format!(
            "{} keeps its knob positions and automation. Replacing changes their meaning and clears the tail.",
            SLOT[slot]
        ));
    });
}
fn focus(p: &egui::Painter, r: Rect, resp: &Response, ink: C) {
    if resp.has_focus() {
        p.rect_stroke(r.shrink(1.), 4., (1.8, ink), StrokeKind::Inside);
    }
}

/// A drag remembers its source and order. Neither the display order nor the
/// engine changes during preview. A host recall supersedes an unfinished move.
#[derive(Clone, Copy)]
struct Lift {
    order: [usize; N],
    from: usize,
}
fn move_to(sh: &ct_core::Shared, order: [usize; N], from: usize, to: usize) {
    if from == to || decode(sh.plain(ORDER) as usize) != order {
        return;
    }
    let mut next = order;
    if from < to {
        next[from..=to].rotate_left(1);
    } else {
        next[to..=from].rotate_right(1);
    }
    sh.checkpoint("Move effect");
    sh.edit_plain(ORDER, encode(next) as f32);
    // Some hosts ignore gestures on a non-automatable parameter.
    sh.unsaved.store(true, Relaxed);
}
fn rails(h: &mut Hero, finish: &Finish, area: Rect, order: [usize; N], width: f32) {
    let id = h.ui.scope_id().with("moving pedal");
    let mut lift = h.ui.data(|d| d.get_temp::<Lift>(id));
    let pitch = area.height() / 6.;
    let pointer = h.ui.input(|i| i.pointer.interact_pos());
    let canceled = h.ui.input(|i| {
        !i.focused
            || i.key_pressed(Key::Escape)
            || i.events.iter().any(|e| {
                matches!(
                    e,
                    Event::Touch {
                        phase: TouchPhase::Cancel,
                        ..
                    } | Event::WindowFocused(false)
                )
            })
    });
    if canceled || lift.is_some_and(|l| l.order != order) {
        lift = None;
    }
    let dest = pointer
        .filter(|p| area.intersect(h.ui.clip_rect()).contains(*p))
        .map(|p| (((p.y - area.top()) / pitch) as usize).min(N - 1));
    for (row, slot) in order.into_iter().enumerate() {
        let left = Rect::from_min_size(area.min + vec2(0., row as f32 * pitch), vec2(width, pitch));
        let pad = left.shrink2(vec2(1., 1.));
        let c = pad.center();
        let next = |x: f32| Rect::from_center_size(c + vec2(0., pitch * x / 3.), vec2(width, pitch / 3.));
        let grip = next(0.);
        let g =
            h.ui.interact(grip, Id::unique(("pedal grip", slot)), Sense::click_and_drag())
                .on_hover_cursor(CursorIcon::Grab)
                .on_hover_text("Drag to reorder or use Up / Down. Escape cancels.");
        let pressed = g.is_pointer_button_down_on() && h.ui.input(|i| i.pointer.primary_pressed());
        if pressed && !canceled {
            lift = Some(Lift { order, from: row });
            g.request_focus();
        }
        if g.dragged() {
            h.ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        if g.has_focus() && lift.is_none() {
            let to = h.ui.input(|i| {
                if i.key_pressed(Key::ArrowUp) {
                    row.saturating_sub(1)
                } else if i.key_pressed(Key::ArrowDown) {
                    (row + 1).min(N - 1)
                } else if i.key_pressed(Key::Home) {
                    0
                } else if i.key_pressed(Key::End) {
                    N - 1
                } else {
                    row
                }
            });
            move_to(h.sh, order, row, to);
        }
        let picked = lift.is_some_and(|v| v.from == row);
        let active = if picked || g.hovered() {
            color(0x47534e)
        } else {
            color(0x323636)
        };
        finish.enamel(h.ui.painter(), pad, active, h.rack.flat);
        let ink = if picked { color(0x91ffcd) } else { C::from_gray(239) };
        for i in 0..2 {
            for j in 0..3 {
                h.ui.painter().circle_filled(
                    c + vec2(-10. + i as f32 * 4., -4. + j as f32 * 4.),
                    1.,
                    C::from_gray(172),
                );
            }
        }
        h.ui.painter()
            .text(c + vec2(6., 0.), Align2::CENTER_CENTER, SLOT[slot], bold(16.), ink);
        focus(h.ui.painter(), grip, &g, ink);
        g.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                true,
                format!("Move {} {}. Use up and down.", SLOT[slot], FX[h.p(base(slot)) as usize]),
            )
        });
        for (k, d) in [(-1i32, -1.), (1, 1.)] {
            let to = row as i32 + k;
            let ok = (0..N as i32).contains(&to);
            let hit = next(d);
            let ctr = hit.center();
            let resp = h.ui.interact(
                hit,
                Id::unique(("rack arrow", slot, k)),
                if ok { Sense::click() } else { Sense::hover() },
            );
            let action = if k < 0 { "Move earlier" } else { "Move later" };
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ok, format!("{} {action}", SLOT[slot])));
            if ok && resp.clicked() {
                move_to(h.sh, order, row, to as usize);
                g.request_focus();
            }
            if ok && resp.hovered() {
                h.ui.painter().rect_filled(hit.shrink(2.), 4., C::from_white_alpha(28));
            }
            focus(h.ui.painter(), hit, &resp, ink);
            for side in [-4.6, 4.6] {
                h.ui.painter().line_segment(
                    [ctr + vec2(side, -d * 1.9), ctr + vec2(0., d * 2.)],
                    (1.45, if ok { ink } else { C::from_gray(103) }),
                );
            }
            if ok {
                resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(action);
            }
        }
    }
    if let Some(l) = lift {
        if let Some(to) = dest.filter(|t| *t != l.from) {
            let y = area.top() + pitch * (if l.from < to { to + 1 } else { to }) as f32;
            let c = color(0x85ffba);
            h.ui.painter()
                .line_segment([pos2(area.left(), y), pos2(area.right(), y)], (3., c));
            let point = pos2(area.left() + width + 3., y);
            let at = if l.from < to { point - vec2(0., 24.) } else { point };
            let tag = Rect::from_min_size(at, vec2(106., 24.));
            h.ui.painter().rect_filled(tag, 3., c);
            h.ui.painter().text(
                tag.center(),
                Align2::CENTER_CENTER,
                format!("Move {} to {}", SLOT[order[l.from]], to + 1),
                bold(13.),
                C::BLACK,
            );
            if h.ui.input(|i| i.pointer.primary_released()) {
                move_to(h.sh, order, l.from, to);
            }
        }
        if !h.ui.input(|i| i.pointer.primary_down()) {
            lift = None;
        }
    }
    h.ui.data_mut(|d| {
        if let Some(l) = lift {
            d.insert_temp(id, l);
        } else {
            d.remove::<Lift>(id);
        }
    });
}
fn knob(
    h: &mut Hero,
    finish: &Finish,
    hit: Rect,
    i: usize,
    label: &str,
    value: &str,
    ink: C,
    part: Part,
    master: bool,
) {
    let resp =
        h.ui.interact(hit, Id::unique(("pedal knob", i)), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::ResizeVertical);
    ct_ui::controls::drive(h.ui, &resp, h.sh, i, h.ctl);
    let tooltip = if master {
        label.to_owned()
    } else {
        let slot = if i < N { i } else { (i - base(0)) / 4 };
        let kind = h.p(base(slot)) as usize;
        format!("{} · {} · {label}", SLOT[slot], FX[kind])
    };
    resp.widget_info(|| {
        let mut info = egui::WidgetInfo::slider(true, h.sh.plain(i) as f64, &tooltip);
        info.current_text_value = Some(value.to_string());
        info
    });
    let t = h.sh.norm(i);
    let p = h.ui.painter();
    if resp.hovered() || resp.dragged() {
        p.rect_stroke(hit.shrink(0.5), 5., (1., ink.gamma_multiply(0.54)), StrokeKind::Inside);
    }
    focus(p, hit, &resp, ink);
    let roomy = h.rack.roomy;
    let r = if master {
        if roomy { 19. } else { 15. }
    } else if roomy {
        27.
    } else {
        20.
    };
    let center = if master {
        hit.left_center() + vec2(r + 10., 1.)
    } else {
        hit.center() + vec2(0., 1.)
    };
    let live = if h.rack.reduced_motion || h.sh.blocks.load(Relaxed) == 0 {
        t
    } else {
        h.sh.live(i)
    };
    finish.dial(p, center, r, t, ink, part, h.rack.flat, live);
    let (a, b, anchor) = if master {
        let start = center + vec2(r + 15., 0.);
        (start - vec2(0., 8.), start + vec2(0., 7.), Align2::LEFT_CENTER)
    } else {
        let dy = if roomy { 42. } else { 34. };
        (center - vec2(0., dy), center + vec2(0., dy - 1.), Align2::CENTER_CENTER)
    };
    p.text(
        a,
        anchor,
        label.to_ascii_uppercase(),
        bold(if roomy { 12. } else { 11. }),
        ink,
    );
    p.text(b, anchor, value, mono(if roomy { 13. } else { 12. }), ink);
    if label == "Width" {
        for (sign, name) in [(-1., "M"), (1., "2×")] {
            p.text(
                center + vec2(sign * (r + 10.), r * 0.80),
                Align2::CENTER_CENTER,
                name,
                bold(9.),
                ink,
            );
        }
        resp.on_hover_text(format!(
            "{tooltip} · {value}\nMono at zero, unity at noon, double width at maximum."
        ));
    } else if matches!(label, "Time" | "Period") {
        let seconds = faces::clock_seconds(h.sh, t);
        let limit = label == "Time" && seconds > 4.;
        resp.on_hover_text(format!(
            "{tooltip} · {value} · {:.3} s{}",
            if limit { 4. } else { seconds },
            if limit { " (maximum)" } else { "" }
        ));
    } else {
        resp.on_hover_text(format!(
            "{tooltip} · {value}\nDrag vertically. Shift for fine control. Double-click to reset."
        ));
    }
}
fn stomp(h: &mut Hero, finish: &Finish, hit: Rect, slot: usize, ink: C) {
    let i = base(slot) + 1;
    let resp =
        h.ui.interact(hit, Id::unique(("stack bypass", slot)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
    ct_ui::controls::toggle_input(h.ui, &resp, h.sh, i, h.ctl);
    let on = h.on(i);
    let p = h.ui.painter();
    focus(p, hit, &resp, ink);
    let c = hit.center();
    let r = if h.rack.roomy { 25. } else { 19. };
    let key = c - vec2(r * 0.65, 0.);
    let lamp = c + vec2(r * 1.42, -8.);
    p.vline(hit.left(), hit.y_range(), (1., C::from_black_alpha(78)));
    p.vline(hit.left() + 1., hit.y_range(), (1., C::from_white_alpha(69)));
    if h.rack.flat {
        p.circle_filled(key, r, C::from_gray(228));
        p.circle_stroke(key, r, (3., C::BLACK));
        p.circle_stroke(key, r * 0.66, (1.5, C::BLACK));
        p.circle_filled(
            lamp,
            7.,
            if on {
                C::from_rgb(93, 255, 119)
            } else {
                C::from_gray(90)
            },
        );
        p.circle_stroke(lamp, 7., (2., C::BLACK));
    } else {
        let offset = if resp.is_pointer_button_down_on() && !h.rack.reduced_motion {
            2.
        } else {
            0.
        };
        finish.part(p, Part::Foot, key + vec2(0., offset), r);
        if on {
            for k in 0..6 {
                p.circle_filled(
                    lamp,
                    9. + k as f32 * 1.5,
                    C::from_rgba_unmultiplied(78, 255, 138, (6 - k) * 3),
                );
            }
        }
        finish.part(p, if on { Part::Lamp } else { Part::Unlit }, lamp, 8.);
    }
    p.text(
        lamp + vec2(0., 20.),
        Align2::CENTER_CENTER,
        if on { "ON" } else { "OFF" },
        bold(11.),
        ink,
    );
    resp.on_hover_text(format!(
        "{} · Bypass clears stored sound. Set Wet to zero to keep the tail.",
        SLOT[slot]
    ));
}
fn meter(h: &mut Hero, r: Rect, slot: usize, on: bool) {
    let p = h.ui.painter();
    p.rect_filled(r, 2., color(0x1a1e1e));
    let amp = if on { h.slot(slot).max(0.) } else { 0. };
    let db = 20. * amp.max(0.000001).log10();
    if amp >= 1. {
        h.mem.store[slot] = h.time as f32 + 0.65;
    }
    let over = on && h.mem.store[slot] > h.time as f32;
    let step = (r.height() * 0.75) / 16.;
    for j in 0..16 {
        let threshold = -48. + 3. * j as f32;
        let lit = db > threshold;
        let c = if !lit {
            color(0x343a38)
        } else if j > 13 {
            color(0xffbb48)
        } else {
            color(0x88f3c5)
        };
        let center = r.center() + vec2(0., (7.5 - j as f32) * step + 2.);
        p.rect_filled(Rect::from_center_size(center, vec2(7., step - 1.)), 0.3, c);
    }
    let cap = Rect::from_center_size(r.center_top() + vec2(0., 6.), vec2(r.width() - 4., 5.));
    p.rect_filled(cap, 1., if over { color(0xff4541) } else { color(0x59211f) });
    h.ui.interact(r, Id::unique(("slot peak", slot)), Sense::hover())
        .on_hover_text(if amp > 1e-6 {
            format!("{} peak  {db:+.1} dBFS", SLOT[slot])
        } else {
            format!("{} peak  —", SLOT[slot])
        });
}

fn pedal(h: &mut Hero, finish: &Finish, r: Rect, slot: usize) {
    let idx = base(slot);
    let kind = h.p(idx) as usize;
    let on = h.on(idx + 1);
    let (paint, ink) = palette(kind, on, h.rack.flat);
    let x = h.p(idx + 2);
    let y = h.p(idx + 3);
    let roomy = h.rack.roomy;
    let p = h.ui.painter();
    finish.enamel(p, r, paint, h.rack.flat);
    if !h.rack.flat {
        for (j, q) in [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()]
            .iter()
            .enumerate()
        {
            let at = *q
                + vec2(if j % 2 == 0 { 1. } else { -1. }, if j < 2 { 1. } else { -1. }) * if roomy { 13. } else { 10. };
            let rr = if roomy { 6. } else { 4.5 };
            finish.part(p, Part::Screw, at, rr);
            let axis = egui::Vec2::angled((slot * 41 + j * 17) as f32 * 0.1) * rr * 0.74;
            p.line_segment([at - axis, at + axis], (1.45, color(0x313335)));
        }
    }
    let at = |x: f32| r.left_center() + vec2(x * r.width(), 0.);
    let brand = Rect::from_center_size(at(0.132), vec2(r.width() * 0.211, r.height() * 0.69));
    let resp =
        h.ui.interact(brand, Id::unique(("stack effect", slot)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
    if resp.hovered() {
        p.rect_filled(brand, 4., C::from_black_alpha(18));
    }
    focus(p, brand, &resp, ink);
    faces::title(p, brand, kind, ink);
    let art = Rect::from_center_size(at(0.312), vec2(r.width() * 0.139, r.height() * 0.543));
    faces::diagram(h, kind, art, x, y, ink);
    replace(h, &resp, slot);
    let [a, b] = legends(kind, x, y);
    let part = match kind {
        2 | 6 => Part::Silver,
        4 => Part::Ebony,
        _ => Part::Bakelite,
    };
    for (j, (i, label, value)) in [
        (idx + 2, a.0, a.1),
        (idx + 3, b.0, b.1),
        (slot, "Wet", format!("{:.0}%", 100. * h.p(slot))),
    ]
    .into_iter()
    .enumerate()
    {
        let hit = Rect::from_center_size(at(0.473 + 0.14 * j as f32), vec2(0.133 * r.width(), r.height() - 4.));
        knob(h, finish, hit, i, label, &value, ink, part, false);
    }
    let foot = Rect::from_center_size(at(0.902), vec2(0.141 * r.width(), r.height() * 0.70));
    stomp(h, finish, foot, slot, ink);
    meter(
        h,
        Rect::from_min_size(r.right_top() + vec2(2., 0.), vec2(16., r.height())),
        slot,
        on,
    );
}
fn master(h: &mut Hero, finish: &Finish, r: Rect, order: [usize; N]) {
    let p = h.ui.painter();
    let ink = h.th.text;
    p.rect_filled(r, 0., h.th.ground);
    let roomy = h.rack.roomy;
    let gap = if roomy { 43. } else { 32. };
    let c = r.left_center() + vec2(if roomy { 61. } else { 43. }, 0.);
    p.text(
        c - vec2(gap * 0.62, 0.),
        Align2::RIGHT_CENTER,
        "IN",
        bold(11.),
        h.th.muted,
    );
    for (j, slot) in order.into_iter().enumerate() {
        let on = h.on(base(slot) + 1);
        let kind = h.p(base(slot)) as usize;
        let (paint, label) = palette(kind, on, h.rack.flat);
        let at = c + vec2(gap * j as f32, 0.);
        p.rect_filled(
            Rect::from_center_size(at, vec2(gap * 0.65, 24.)),
            4.,
            if on { paint } else { h.th.raised },
        );
        p.text(
            at,
            Align2::CENTER_CENTER,
            SLOT[slot],
            bold(13.),
            if on { label } else { h.th.muted },
        );
        if !on {
            p.line_segment([at - vec2(6., 0.), at + vec2(6., 0.)], (1.35, h.th.text));
        }
        if j < N - 1 {
            for k in [-2.6, 2.6] {
                p.line_segment(
                    [at + vec2(gap * 0.5 - 1.5, k), at + vec2(gap * 0.5 + 1.5, 0.)],
                    (1.3, h.th.muted),
                );
            }
        }
    }
    p.text(
        c + vec2(gap * 5.64, 0.),
        Align2::LEFT_CENTER,
        "OUT",
        bold(11.),
        h.th.muted,
    );
    for (j, i) in [MIX, OUTPUT].into_iter().enumerate() {
        let hit = Rect::from_center_size(
            r.left_center() + vec2((0.423 + 0.195 * j as f32) * r.width(), 0.),
            vec2(r.width() * 0.17, r.height() - 2.),
        );
        let value = if i == MIX {
            format!("{:.0}%", 100. * h.p(i))
        } else {
            format!("{:.1} dB", h.p(i))
        };
        knob(
            h,
            finish,
            hit,
            i,
            h.def.params[i].name,
            &value,
            ink,
            Part::Bakelite,
            true,
        );
    }
    let clock = Rect::from_center_size(
        r.right_center() - vec2(r.width() * 0.143, 0.),
        vec2(r.width() * 0.23, r.height() - 8.),
    );
    ct_ui::clock::show(h.ui, clock, h.sh, &h.th);
}
pub fn draw(h: &mut Hero) {
    let focus_key = h.ui.scope_id().with(("last rack focus", h.rack.classic));
    let frame = h.ui.ctx().cumulative_frame_nr();
    let (last, previous) =
        h.ui.data(|d| d.get_temp::<(u64, Option<Id>)>(focus_key))
            .unwrap_or((frame, None));
    let resumed = frame > last + 1;
    if resumed {
        let key = h.ui.scope_id().with("moving pedal");
        h.ui.data_mut(|d| d.remove::<Lift>(key));
    }
    if h.rack.classic {
        classic::draw(h);
    } else {
        rack(h);
    }
    if resumed && let Some(id) = previous {
        h.ui.memory_mut(|m| m.request_focus(id));
    }
    let active =
        h.ui.memory(|m| m.focused())
            .filter(|id| {
                h.ui.ctx()
                    .read_response(*id)
                    .is_some_and(|r| h.rect.contains(r.rect.center()))
            })
            .or(previous);
    h.ui.data_mut(|d| d.insert_temp(focus_key, (frame, active)));
}
fn rack(h: &mut Hero) {
    let finish = Finish::get(h.ui);
    let order = decode(h.p(ORDER) as usize);
    let roomy = h.rack.roomy;
    let strip = if roomy { 64. } else { 50. };
    let area = Rect::from_min_max(h.rect.min, h.rect.max - vec2(0., strip));
    if h.rack.short {
        // Keep the host controls and master strip fixed. A wheel over a
        // knob edits that knob, and over the chassis it scrolls the rack.
        h.ui.painter().rect_filled(area, 0., h.th.ground);
        let wheel =
            h.ui.input(|i| i.pointer.hover_pos().is_none_or(|p| p.x < 320. || p.x > 628.));
        let mut child =
            h.ui.new_child(egui::UiBuilder::new().max_rect(area).id_salt("short rack"));
        child.set_clip_rect(area);
        let source = egui::scroll_area::ScrollSource {
            mouse_wheel: wheel,
            ..egui::scroll_area::ScrollSource::SCROLL_BAR
        };
        egui::ScrollArea::vertical()
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .scroll_source(source)
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let r = Rect::from_min_size(ui.cursor().min, vec2(area.width() - 14., 578.));
                ui.set_min_size(r.size());
                let mut scrolled = Hero {
                    ui,
                    rect: r,
                    rack: h.rack,
                    sh: h.sh,
                    def: h.def,
                    th: h.th,
                    mem: h.mem,
                    ctl: h.ctl,
                    time: h.time,
                    dt: h.dt,
                };
                panels(&mut scrolled, &finish, r, order);
            });
    } else {
        panels(h, &finish, area, order);
    }
    master(h, &finish, Rect::from_min_max(area.left_bottom(), h.rect.max), order);
}
fn panels(h: &mut Hero, finish: &Finish, area: Rect, order: [usize; N]) {
    let row_h = area.height() / 6.;
    let width = if h.rack.roomy { 59. } else { 46. };
    h.ui.painter().rect_filled(area, 0., color(0x090b0b));
    for (row, slot) in order.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            area.min + vec2(width + 1., row as f32 * row_h + 1.5),
            vec2(area.width() - width - 21., row_h - 3.),
        );
        pedal(h, finish, rect, slot);
    }
    rails(h, finish, area, order, width);
}
