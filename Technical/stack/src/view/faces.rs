//! Printed controls and diagrams. These illustrate parameter settings.
//! The only measured signal on a face is the separate peak meter.
use super::*;
use ct_ui::{
    Color32 as C, Pos2,
    egui::{FontId, Painter, Shape, TextFormat, text::LayoutJob},
    theme::mix,
};
use std::f32::consts::{PI, TAU};

const BODY: [u32; 9] = [
    0xf18a3c, 0xa5b666, 0x245d90, 0x135e55, 0xe3d6b9, 0xe0bd45, 0x684577, 0x474f54, 0x94323e,
];
const INK: [u32; 9] = [
    0x201203, 0x10200b, 0xfffaea, 0xfaffed, 0x322319, 0x201a0f, 0xfff3ed, 0xfff7e3, 0xfff5de,
];
const GLOW: [u32; 9] = [
    0xffeab5, 0xf8ffba, 0x93f1ff, 0x8fffd6, 0x9f351c, 0xfff6aa, 0xffa3ec, 0xe8b76b, 0xffb493,
];
const SUB: [&str; 9] = [
    "SOFT CLIP",
    "RESONANT",
    "MODULATION",
    "STEREO DELAY",
    "REVERB",
    "TREMOLO",
    "STEREO FIELD",
    "STEREO LINK",
    "BIT REDUCER",
];
pub fn color(hex: u32) -> C {
    C::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
pub fn palette(kind: usize, on: bool, flat: bool) -> (C, C) {
    let paint = color(BODY[kind]);
    let ink = color(INK[kind]);
    let light = ink.r() > 150;
    let idle = if light { color(0x45494a) } else { color(0xc4beaf) };
    (
        if on { paint } else { mix(paint, idle, 0.74) },
        if flat {
            if light { C::WHITE } else { C::BLACK }
        } else {
            ink
        },
    )
}
fn word(p: &Painter, c: Pos2, text: &str, font: FontId, ink: C, italic: bool, spacing: f32) -> Rect {
    let mut job = LayoutJob::default();
    job.append(
        text,
        0.,
        TextFormat {
            font_id: font,
            color: ink,
            italics: italic,
            extra_letter_spacing: spacing,
            ..Default::default()
        },
    );
    let g = p.layout_job(job);
    let r = Rect::from_min_size(c - vec2(0., g.size().y * 0.5), g.size());
    p.galley(r.min, g, ink);
    r
}
pub fn title(p: &Painter, r: Rect, kind: usize, ink: C) {
    let k = r.width() / 204.;
    let size = |s: f32| (s * k).round();
    let (face, font, space) = match kind {
        0 => ("DRIVE", bold(size(43.)), -1.6),
        1 => ("LOW PASS", bold(size(33.)), -1.),
        2 => ("Chorus", bold(size(40.)), -1.5),
        3 => ("ECHO", bold(size(38.)), 3.8),
        4 => ("ROOM", regular(size(39.)), 1.7),
        5 => ("PULSE", bold(size(38.)), -0.5),
        6 => ("WIDTH", bold(size(31.)), 4.4),
        7 => ("COMPRESSOR", bold(size(24.)), -0.8),
        _ => ("CRUSH", mono(size(36.)), 3.0),
    };
    let c = r.left_center() + vec2(1., -10. * k);
    let italic = matches!(kind, 0 | 2 | 5);
    let logo = word(p, c, face, font.clone(), ink, italic, space * k);
    if matches!(kind, 0 | 3 | 7 | 8) {
        word(p, c + vec2(k, 0.), face, font, ink, italic, space * k);
    }
    let q = logo.right_center() + vec2(if italic { 12. } else { 9. }, 0.);
    for side in [-4., 4.] {
        p.line_segment([q + vec2(side, -1.), q + vec2(0., 2.5)], (1.45, ink));
    }
    let tag = word(
        p,
        r.left_center() + vec2(1., 22. * k),
        SUB[kind],
        bold((11.5 * k).max(10.)),
        ink,
        false,
        1.7 * k,
    );
    if kind == 0 {
        for j in 0..7 {
            let a = tag.right_center() + vec2(9. + j as f32 * 5.2 * k, 0.);
            p.line_segment([a + vec2(-1.6, 3.) * k, a + vec2(1.6, -3.) * k], (3.1 * k, ink));
        }
    }
}
pub fn clock_seconds(sh: &ct_core::Shared, x: f32) -> f32 {
    let (bpm, bar) = if let Some(t) = sh.clock.local() {
        (t.bpm, t.beats_per_bar() as f32)
    } else {
        let (n, d) = sh.clock.host_meter().unwrap_or((4, 4));
        (sh.clock.host_bpm().unwrap_or(120.), 4. * n as f32 / d.max(1) as f32)
    };
    BEATS.get(division(x)).copied().unwrap_or(bar.max(0.125)) * 60. / bpm.max(1.)
}
pub fn diagram(h: &Hero, kind: usize, r: Rect, x: f32, y: f32, ink: C) {
    let p = h.ui.painter();
    let screen = matches!(kind, 3 | 7 | 8);
    let glow = color(GLOW[kind]);
    let mut tint = ink;
    let mut g = r;
    if screen {
        p.rect_filled(r.translate(vec2(0., 1.)), 5., C::from_white_alpha(120));
        p.rect_filled(r, 5., color(0x1d2121));
        let glass = r.shrink(4.);
        let paper = if kind == 7 { color(0xf1dbad) } else { color(0x0f2523) };
        p.rect_filled(glass, 2., paper);
        tint = if kind == 7 { color(0x37271a) } else { glow };
        g = glass.shrink(4.);
        if !h.rack.flat {
            p.add(Shape::convex_polygon(
                vec![
                    glass.min,
                    glass.left_bottom(),
                    glass.left_bottom() + vec2(g.width() * 0.21, 0.),
                    glass.min + vec2(g.width() * 0.43, 0.),
                ],
                C::from_white_alpha(20),
                egui::Stroke::NONE,
            ));
        }
    }
    let at = |u: f32, v: f32| g.left_bottom() + vec2(g.width() * u, -g.height() * v);
    let line = |a, b, w, c| p.line_segment([a, b], (w, c));
    let grid = |u: usize, v: usize| {
        for i in 0..=u {
            let t = i as f32 / u as f32;
            line(at(t, 0.), at(t, 1.), 0.65, tint.gamma_multiply(0.22));
        }
        for i in 0..=v {
            let t = i as f32 / v as f32;
            line(at(0., t), at(1., t), 0.65, tint.gamma_multiply(0.22));
        }
    };
    let curve = |n: usize, f: &dyn Fn(f32) -> Pos2, w: f32, c: C| {
        let pts = (0..=n).map(|i| f(i as f32 / n as f32)).collect();
        p.add(Shape::line(pts, (w, c)));
    };
    match kind {
        0 => {
            grid(8, 4);
            line(at(0., 0.5), at(1., 0.5), 1., tint);
            line(at(0.5, 0.), at(0.5, 1.), 1., tint);
            let shape = |t: f32| ((TAU * t).sin() * (x * 4.).exp2()).tanh();
            curve(72, &|t| at(t, 0.5 + shape(t) * 0.41), 1.9, tint);
            curve(72, &|t| at(t, 0.5 + shape(t) * (0.16 + 0.21 * y)), 1.4, glow);
        }
        1 => {
            grid(8, 4);
            let fc = 0.14 + 0.74 * x;
            line(at(fc, 0.), at(fc, 1.), 1., glow);
            curve(
                80,
                &|t| {
                    let u = (t - fc) * 12.;
                    at(t, 0.05 + 0.56 / (1. + u.exp()) + 0.44 * y * (-(u + 0.7).powi(2)).exp())
                },
                2.,
                tint,
            );
        }
        2 => {
            for i in (0..7).rev() {
                let spread = i as f32 / 6.;
                curve(
                    48,
                    &|t| {
                        at(
                            t,
                            0.5 - (0.18 + y * 0.27) * ((1. + x) * t * TAU - y * 4.1 * spread).cos(),
                        )
                    },
                    1.4,
                    mix(ink, glow, spread).gamma_multiply(1. - spread * 0.6),
                );
            }
        }
        3 => {
            grid(8, 4);
            let seconds = clock_seconds(h.sh, x);
            let dx = (0.078 + 0.074 * (1. + 8. * seconds.min(4.)).log2()).min(0.47);
            for i in 0..14 {
                let x = 0.035 + i as f32 * dx;
                let top = 0.06 + 0.86 * (0.29 + 0.69 * y).powi(i);
                if x > 0.96 || top < 0.08 {
                    break;
                }
                let points = vec![at(x, 0.03), at(x, top), at(x + 0.024, top), at(x + 0.024, 0.03)];
                p.add(Shape::line(points, (1.45, glow)));
            }
            if seconds > 4. {
                p.text(at(1., 0.94), Align2::RIGHT_TOP, "4 s MAX", bold(10.), color(0xffc576));
            }
        }
        4 => {
            let n = 4 + (x * 13.).round() as usize;
            for i in 0..n {
                let z = i as f32 / n as f32;
                let rx = 0.47 - 0.30 * z;
                let ry = 0.71 - 0.38 * z;
                let c = if i == 0 {
                    glow
                } else {
                    tint.gamma_multiply(1. - z * y * 0.95)
                };
                line(at(0.5 - rx, 0.08), at(0.5 - rx, 0.25), 1.3, c);
                line(at(0.5 + rx, 0.08), at(0.5 + rx, 0.25), 1.3, c);
                curve(
                    36,
                    &|t| at(0.5 + rx * (PI * t).cos(), 0.25 + ry * (PI * t).sin()),
                    1.35,
                    c,
                );
            }
        }
        5 => {
            let period = division(x);
            grid(8, 4);
            let floor = 0.86 - 0.75 * y;
            line(at(0., floor), at(1., floor), 1.5, glow);
            curve(
                112,
                &|t| at(t, 0.86 - 0.375 * y * (1. - ((7 - period) as f32 * t * TAU).cos())),
                1.9,
                tint,
            );
        }
        6 => {
            // Concentric stereo ellipses. Balance shifts the whole group,
            // while Width changes both the spread and opening angle.
            let origin = at(0.5 + (y - 0.5) * 0.24, 0.5);
            let rx = (0.15 + x * 0.255) * g.width();
            let ry = (0.055 + x * 0.09) * g.height();
            for i in 0..13 {
                let angle = (i as f32 - 6.) * (0.034 + 0.067 * x);
                let major = egui::Vec2::angled(angle);
                let minor = vec2(-major.y, major.x);
                curve(
                    44,
                    &|t| origin + major * rx * (TAU * t).cos() + minor * ry * (TAU * t).sin(),
                    1.15,
                    if i < 6 { ink } else { glow },
                );
            }
        }
        7 => {
            grid(8, 4);
            let threshold = 0.875 - 0.75 * x;
            let level = threshold + (1. - threshold) / (1. + 11. * y);
            line(at(0., 0.), at(1., 1.), 1., tint.gamma_multiply(0.42));
            let knee = at(threshold, threshold);
            line(at(0., 0.), knee, 2., tint);
            line(knee, at(1., level), 2., tint);
            p.circle_filled(knee, 3., color(0xb03f21));
            p.text(at(0., 1.), Align2::LEFT_TOP, "IN / OUT", bold(9.5), tint);
        }
        _ => {
            grid(8, 4);
            let n = (50. - 40. * y).round() as usize;
            let levels = 2f32.powi(dsp::bits(x).min(10) - 1);
            let mut pts = vec![];
            for i in 0..n {
                let t = i as f32 / n as f32;
                let v = 0.5 + 0.42 * ((t * TAU).sin() * levels).round() / levels;
                pts.extend([at(t, v), at(t + 1. / n as f32, v)]);
            }
            p.add(Shape::line(pts, (1.6, glow)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock_display_uses_host_or_local_meter_and_flags_the_echo_limit() {
        let sh = ct_core::Shared::new(PLUGIN.def.params);
        sh.clock.report(Some(120.), Some((7, 8)));
        assert_eq!(clock_seconds(&sh, 1.), 1.75);
        assert_eq!(clock_seconds(&sh, 0.5), 0.5);
        sh.set_clock(Some(ct_core::clock::LocalTime {
            bpm: 60.,
            numerator: 6,
            denominator: 4,
        }));
        assert!(clock_seconds(&sh, 1.) > 4.);
        assert_eq!(clock_seconds(&sh, 0.5), 1.);
    }
    #[test]
    fn available_inks_contrast_with_the_flat_and_textured_faces() {
        use ct_ui::theme::contrast;
        for k in 0..FX.len() {
            for on in [true, false] {
                for flat in [true, false] {
                    let (paint, ink) = palette(k, on, flat);
                    let worst = if flat {
                        paint
                    } else {
                        mix(paint, if ink.r() > 150 { C::WHITE } else { C::BLACK }, 0.115)
                    };
                    assert!(contrast(ink, worst) >= 4.5, "{} {on} {flat}", FX[k]);
                }
            }
        }
    }
}
