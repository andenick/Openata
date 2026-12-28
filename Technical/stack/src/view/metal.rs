//! The diffuse metal, machining marks and stationary light are generated once
//! for this editor. Only the pointer moves. One texture serves every pedal,
//! at both sizes, without file access or graphics callbacks.
use ct_ui::{
    Color32 as C, Pos2, Rect,
    egui::{self, Painter},
    pos2, vec2,
};
use std::f32::consts::{PI, TAU};

#[derive(Clone)]
pub(super) struct Finish(egui::TextureHandle);
#[derive(Clone, Copy)]
pub(super) enum Part {
    Bakelite,
    Silver,
    Ebony,
    Foot,
    Screw,
    Lamp,
    Unlit,
}
const P: usize = 144;
const W: usize = P * 7;
const H: usize = P + 124;
fn grey(level: f32) -> C {
    let b = level.clamp(0., 255.) as u8;
    C::from_rgb(b, b, b.saturating_sub(2))
}
fn band(v: f32, stops: &[f32]) -> f32 {
    let a = v.clamp(0., 1.) * ((stops.len() - 1) as f32);
    let i = (a as usize).min(stops.len() - 2);
    stops[i] + (stops[i + 1] - stops[i]) * (a - i as f32)
}
fn steel(theta: f32) -> f32 {
    band(
        (theta / TAU + 1.1).fract(),
        &[142., 235., 98., 246., 136., 231., 107., 213., 75., 204., 146.],
    )
}
fn light(x: f32, y: f32) -> f32 {
    (0.5 - 0.20 * x - 0.32 * y).clamp(0., 1.)
}

fn surface(part: Part, x: f32, y: f32) -> C {
    let r = x.hypot(y);
    let a = y.atan2(x);
    let lit = light(x, y);
    if r > 1. {
        let shadow = ((1.27 - (x - 0.056).hypot(y - 0.105)) * 580.).clamp(0., 150.);
        return C::from_black_alpha(shadow as u8);
    }
    let grain = 3.5 * (r * 165.).sin();
    match part {
        Part::Bakelite | Part::Silver | Part::Ebony => {
            let shine = (1. - (x + 0.32).hypot(y + 0.66) * 0.6).max(0.);
            match r {
                r if r > 0.966 => grey(9. + 40. * lit.powi(4)),
                r if r > 0.86 => grey(4. + (9. + 17. * lit) * (1. + (a * 42.).cos())),
                r if r > 0.83 => grey(8. + 10. * lit),
                r if r > 0.746 => grey(band(lit, &[70., 25., 15., 38., 147.])),
                r if r > 0.71 => grey(8.),
                _ => match part {
                    Part::Silver => grey(steel(a) * 0.92 + grain * 2. - 8. + 14. * shine),
                    Part::Ebony if r > 0.67 => C::from_rgb(180, 131, 81),
                    Part::Ebony => C::from_rgb(
                        (26. + 30. * shine) as u8,
                        (19. + 23. * shine) as u8,
                        (16. + 19. * shine) as u8,
                    ),
                    _ => grey(19. + 41. * shine.powf(1.3) + 6. * lit),
                },
            }
        }
        Part::Foot => {
            // Chromed washer and hex nut. The cap sits proud of its shadow.
            let side = (a + PI / 6.).rem_euclid(PI / 3.) - PI / 6.;
            let facet = ((a / (PI / 3.)).round() as i32).rem_euclid(6) as usize;
            let nut = r * (PI / 6. - side.abs()).cos();
            let cap = (x).hypot(y + 0.097);
            if cap < 0.55 {
                grey(
                    band(
                        (x * 0.26 + y * 0.45 + 0.54).clamp(0., 1.),
                        &[103., 238., 213., 176., 247., 130.],
                    ) + grain * 3.,
                )
            } else if cap < 0.59 {
                grey(206. + 42. * lit)
            } else if cap < 0.70 {
                grey(26. + 22. * lit)
            } else if nut < 0.745 {
                grey([152., 63., 107., 230., 179., 89.][facet] + 18. * lit)
            } else if r > 0.975 {
                grey(67.)
            } else {
                grey(steel(a) + grain)
            }
        }
        Part::Screw => {
            if r < 0.88 {
                grey(band(lit, &[120., 53., 119., 237., 153.]))
            } else {
                grey(steel(a) * 0.9)
            }
        }
        Part::Lamp | Part::Unlit => {
            let q = 1. - (x + 0.28).hypot(y + 0.34).min(1.2) / 1.2;
            if r > 0.89 {
                grey(17.)
            } else if matches!(part, Part::Lamp) {
                C::from_rgb(
                    (66. + 250. * q.powi(2)) as u8,
                    (170. + 205. * q) as u8,
                    (90. + 168. * q.powi(2)) as u8,
                )
            } else {
                grey(24. + 147. * q.powi(4))
            }
        }
    }
}
impl Finish {
    pub fn get(ui: &egui::Ui) -> Self {
        let id = egui::Id::unique("fx stack finish");
        if let Some(v) = ui.data(|d| d.get_temp::<Self>(id)) {
            return v;
        }
        let mut buf = egui::ColorImage::filled([W, H], C::TRANSPARENT);
        for (i, part) in [
            Part::Bakelite,
            Part::Silver,
            Part::Ebony,
            Part::Foot,
            Part::Screw,
            Part::Lamp,
            Part::Unlit,
        ]
        .into_iter()
        .enumerate()
        {
            for y in 0..P {
                for x in 0..P {
                    let scaled = |a: usize| ((a as f32 + 0.5) / (P as f32) - 0.5) * 2.8;
                    buf[(P * i + x, y)] = surface(part, scaled(x), scaled(y));
                }
            }
        }
        // A brushed surface has long streaks cut through much finer grain.
        let mut seed = 7943u32;
        let mut noise = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16) as f32 / 65535. - 0.5
        };
        for y in P..H {
            let line = noise() * 8.;
            let mut streak = 0.;
            for x in 0..W {
                streak = streak * 0.935 + noise() * 3.7;
                let v = (noise() * 19. + line + streak).clamp(-14., 14.);
                buf[(x, y)] = if v > 0. {
                    C::from_white_alpha(v as u8)
                } else {
                    C::from_black_alpha(-v as u8)
                };
            }
        }
        let this = Self(
            ui.ctx()
                .load_texture("Stack · metal", buf, egui::TextureOptions::LINEAR),
        );
        ui.data_mut(|d| d.insert_temp(id, this.clone()));
        this
    }
    pub fn part(&self, p: &Painter, part: Part, c: Pos2, r: f32) {
        let i = part as usize;
        let uv = Rect::from_min_max(pos2(i as f32 / 7., 0.), pos2((i + 1) as f32 / 7., P as f32 / H as f32));
        p.image(
            self.0.id(),
            Rect::from_center_size(c, vec2(2.8 * r, 2.8 * r)),
            uv,
            C::WHITE,
        );
    }
    pub fn enamel(&self, p: &Painter, r: Rect, paint: C, flat: bool) {
        p.rect_filled(r, 5., paint);
        if flat {
            return;
        }
        let uv = Rect::from_min_max(pos2(0., (P + 1) as f32 / H as f32), pos2(1., 1.));
        p.image(self.0.id(), r.shrink(1.), uv, C::WHITE);
        let mut mesh = egui::Mesh::default();
        for (i, (y, color)) in [
            (0., C::from_white_alpha(62)),
            (0.045, C::from_white_alpha(16)),
            (0.25, C::TRANSPARENT),
            (0.85, C::from_black_alpha(10)),
            (0.97, C::from_black_alpha(18)),
            (1., C::from_black_alpha(96)),
        ]
        .into_iter()
        .enumerate()
        {
            let at = r.top() + r.height() * y;
            mesh.colored_vertex(pos2(r.left() + 2., at), color);
            mesh.colored_vertex(pos2(r.right() - 2., at), color);
            if i > 0 {
                let j = i as u32 * 2;
                mesh.add_triangle(j - 2, j - 1, j);
                mesh.add_triangle(j, j - 1, j + 1);
            }
        }
        p.add(egui::Shape::mesh(mesh));
        p.rect_stroke(
            r.shrink(0.5),
            5.,
            (1., C::from_white_alpha(80)),
            egui::StrokeKind::Inside,
        );
    }
    pub fn dial(&self, p: &Painter, c: Pos2, r: f32, t: f32, ink: C, material: Part, flat: bool, live: f32) {
        let angle = |v: f32| egui::Vec2::angled(PI * (0.73 + 1.54 * v));
        for i in 0..=20 {
            let d = angle(i as f32 / 20.);
            p.line_segment(
                [c + d * (r + 3.), c + d * (r + if i % 5 == 0 { 7. } else { 5.5 })],
                (if i % 5 == 0 { 1.8 } else { 1.1 }, ink),
            );
        }
        let silver = matches!(material, Part::Silver);
        if flat {
            p.circle_filled(c, r, if silver { C::WHITE } else { C::from_gray(18) });
            p.circle_stroke(c, r, (1.5, ink));
        } else {
            self.part(p, material, c, r);
        }
        let d = angle(t);
        let base = c + d * r * 0.16;
        let tip = c + d * r * 0.93;
        p.line_segment(
            [base, tip],
            (
                4.2,
                if silver {
                    C::from_white_alpha(120)
                } else {
                    C::from_black_alpha(100)
                },
            ),
        );
        p.line_segment(
            [base, tip],
            (2.7, if silver { C::BLACK } else { C::from_rgb(255, 250, 221) }),
        );
        if (t - live).abs() > 0.005 {
            let q = c + angle(live) * (r + 4.);
            p.circle_filled(q, 3.3, ink);
            p.circle_filled(q, 1.6, if ink.r() > 150 { C::BLACK } else { C::WHITE });
        }
    }
}
