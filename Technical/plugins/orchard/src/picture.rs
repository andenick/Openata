//! The input travels from left to right along the ground. Every echo is a tree standing where the
//! sound will be when it repeats: height is level, lean is side. The crown is as deep as the
//! spectrum left after that many passes, highs above and lows below, so dull echoes are squat.
//! It fills while its echo sounds.

use crate::*;
use ct_ui::egui::{Id, Sense, Shape, Stroke};
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};

const TAU: f32 = std::f32::consts::TAU;

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let (bpm, sh) = (h.sh.viz.bpm.get() as f64, h.sh);
    let get = |i: usize| sh.plain(i);
    let step = step_s(&get, bpm);
    let steps = steps_used(&get, step);
    let shown = steps_shown(steps);
    let pass = pass_of(&get);
    let (fb, diffuse, spread) = (get(FEEDBACK), get(DIFFUSE), get(SPREAD));
    let ground = r.bottom() - 46.0;
    let x0 = r.left() + 6.0;
    let width = r.right() - 14.0 - x0;
    let x_of = |s: f32| x0 + s / (shown as f32 + 0.35) * width;
    let col = x_of(1.0) - x0;
    let biggest = (col * 0.5).clamp(18.0, 38.0);
    // Height of a crown's centre for a tap level of 0..=1.
    let low = ground - 26.0;
    let reach = low - r.top() - biggest - 18.0;

    // The input of the last few seconds, newest at the left.
    let mut hist = vec![0.0; viz::HIST];
    sh.viz.history(0).latest(&mut hist);
    hist.reverse();
    let grain = (sh.viz.get(slot::GRAIN) * 0.001).max(1e-4);
    let at = |secs: f32| {
        let k = secs / grain;
        let i = k as usize;
        if i + 1 >= hist.len() { 0.0 } else { hist[i] + (hist[i + 1] - hist[i]) * k.fract() }
    };
    let n = 360;
    let land: Vec<Pos2> = (0..=n)
        .map(|k| {
            let s = k as f32 / n as f32 * (shown as f32 + 0.35);
            pos2(x_of(s), ground - at(s * step).min(1.0).sqrt() * 26.0)
        })
        .collect();
    let earth = h.th.ink_a(0.28);
    h.fill(&land, ground, earth);
    h.segment(pos2(x0, ground), pos2(r.right(), ground), 1.5, 0.8);

    let duck_db = sh.viz.get(slot::DUCK);
    let ducked = 10f32.powf(duck_db / 20.0);
    // How far the sound still reaches above and below 1 kHz after some passes, 0..=1 each way.
    let extent = |passes: f32, to: f32| {
        let n = 40;
        let inside = (0..n).filter(|&k| pass.response_db(1000.0 * (to / 1000.0).powf(k as f32 / n as f32)) * passes > -9.0).count();
        0.22 + 0.78 * inside as f32 / n as f32
    };
    for i in (0..shown).rev() {
        let (k, round) = (i % steps, i / steps);
        let level = get(TAP1 + k).powf(1.5) * fb.powi(round as i32);
        let x = x_of(i as f32 + 1.0);
        if level < 0.01 {
            h.dot(pos2(x, ground), 2.5, 0.6);
            continue;
        }
        let side = spread * if i % 2 == 0 { -1.0 } else { 1.0 };
        let v = level.min(1.0).powf(1.0 / 1.5);
        let size = biggest * (0.35 + 0.65 * v);
        let foot = pos2(x, ground);
        let top = pos2(x + side * 0.15 * col, low - v * reach);
        let passes = (round + 1) as f32;
        let (up, down) = (extent(passes, 14_000.0), extent(passes, 70.0));
        let crown = |scale: f32| -> Vec<Pos2> {
            (0..48)
                .map(|j| {
                    let (s, c) = (TAU * j as f32 / 48.0).sin_cos();
                    top + scale * size * vec2(s, -c * if c > 0.0 { up } else { down })
                })
                .collect()
        };
        let sound = (at((i as f32 + 1.0) * step) * level * ducked).min(1.0).sqrt();
        h.segment(foot, top, 2.0, 0.9);
        // Smearing shows as rings around the crown, wider with every pass.
        let blur = diffuse.sqrt() * (0.12 + 0.1 * passes).min(0.6);
        for q in [1.0, 0.5] {
            if diffuse > 0.02 {
                h.ui.painter().add(Shape::closed_line(crown(1.0 + blur * q), Stroke::new(1.0, h.th.ink_a(0.4 * q + 0.1))));
            }
        }
        h.ui.painter().add(Shape::Path(ct_ui::egui::epaint::PathShape {
            points: crown(1.0),
            closed: true,
            fill: h.th.field_hi,
            stroke: Stroke::new(if round == 0 { 2.5 } else { 1.5 }, h.th.ink).into(),
        }));
        if sound > 0.02 {
            h.ui.painter().add(Shape::Path(ct_ui::egui::epaint::PathShape {
                points: crown((sound * 1.4).min(0.92)),
                closed: true,
                fill: h.th.ink,
                stroke: Stroke::NONE.into(),
            }));
        }
    }
    // Time along the ground.
    for i in 0..=shown {
        let first = i % steps == 0;
        let x = x_of(i as f32);
        h.segment(pos2(x, ground), pos2(x, ground + if first { 8.0 } else { 4.0 }), 1.0, 0.7);
        if first && i > 0 && x < r.right() - 20.0 {
            let ms = i as f32 * step * 1000.0;
            h.note(pos2(x, r.bottom() + 2.0), Align2::CENTER_BOTTOM, if ms < 1000.0 { format!("{ms:.0} ms") } else { format!("{:.2} s", ms / 1000.0) });
        }
    }
    h.note(pos2(x0, r.bottom() + 2.0), Align2::LEFT_BOTTOM, "now");
    let what = if h.on(FREE) { format!("{:.0} ms", step * 1000.0) } else { NOTES[(get(TIME) as usize).min(10)].to_string() };
    let title = h.title(pos2(r.right(), r.top() - 6.0), Align2::RIGHT_TOP, if steps == 1 { what } else { format!("{steps} x {what}") });
    let mut say = vec![];
    if h.on(REVERSE) {
        say.push("backwards".to_string());
    }
    if h.p(DUCK) > 0.05 {
        say.push(format!("ducked {:.0} dB", duck_db.min(-0.01)).replace("-0 ", "0 "));
    }
    h.note(pos2(title.left() - 14.0, title.center().y), Align2::RIGHT_CENTER, say.join(", "));

    // Paint the first round of trees by dragging anywhere over them.
    let zone = Rect::from_min_max(pos2(x_of(0.5), r.top()), pos2(x_of(steps as f32 + 0.5), ground - 4.0));
    let resp = h.ui.interact(zone, Id::unique(("taps", 0)), Sense::click_and_drag());
    if resp.drag_started() || resp.clicked() {
        sh.checkpoint("Taps");
    }
    let over = |p: Pos2| TAP1 + (((p.x - zone.left()) / col).max(0.0) as usize).min(steps - 1);
    if let Some(p) = resp.hover_pos() {
        h.ctl.hover = Some(over(p));
    }
    if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.clicked()) {
        let i = over(p);
        let v = ((low - p.y) / reach).clamp(0.0, 1.0);
        sh.begin(i);
        sh.set_norm(i, v);
        sh.end(i);
    }
    // The gate at the end of the pattern sets its length.
    let post = pos2(x_of(steps as f32), ground + 1.0);
    h.handle(post, 7.0, Some((STEPS, &|x| ((x - x0) / col).round())), None);
}
