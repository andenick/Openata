//! The visual identity: every plugin is a flat **colour field** with ink drawn on it, sitting on
//! quiet neutral ground. Ten families, ten fields. Ink on any field is at least 6:1, and the fields
//! were chosen by optimisation so that no two look alike under any common colour blindness.

use ct_core::Family;
use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};
use std::sync::Arc;

pub const INK: Color32 = Color32::from_rgb(0x12, 0x1C, 0x1A);
pub const PAPER: Color32 = Color32::from_rgb(0xF4, 0xF7, 0xF5);

#[derive(Clone, Copy, PartialEq)]
pub struct Theme {
    pub dark: bool,
    /// Window ground.
    pub ground: Color32,
    /// Raised neutral surface: small knobs, buttons, popups.
    pub raised: Color32,
    pub raised_hover: Color32,
    /// Hairlines and unlit tracks.
    pub line: Color32,
    pub text: Color32,
    /// Secondary text. At least 4.5:1 on `ground`.
    pub muted: Color32,
    /// The family's colour field.
    pub field: Color32,
    /// Slightly lighter and darker neighbours of the field, for layering inside the hero.
    pub field_hi: Color32,
    pub field_lo: Color32,
    /// Always dark, for drawing on the field in both themes.
    pub ink: Color32,
}

pub fn family_colour(f: Family) -> Color32 {
    let (r, g, b) = match f {
        Family::Dynamics => (0xFF, 0x68, 0x1D),
        Family::Tone => (0xF2, 0xD2, 0x09),
        Family::Colour => (0xDC, 0x7F, 0x8B),
        Family::Space => (0x51, 0xAB, 0xFF),
        Family::Motion => (0x9C, 0xF9, 0xD9),
        Family::Pitch => (0xB9, 0x8A, 0xC7),
        Family::Utility => (0xB8, 0xC1, 0xB7),
        Family::Synth => (0xD5, 0xF7, 0x8E),
        Family::Drum => (0xF2, 0xAA, 0x5F),
        Family::Midi => (0x7A, 0xD3, 0xFA),
    };
    Color32::from_rgb(r, g, b)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

impl Theme {
    pub fn new(family: Family, dark: bool) -> Self {
        let field = family_colour(family);
        let c = Color32::from_rgb;
        let (ground, raised, raised_hover, line, text, muted) = if dark {
            (c(0x1A, 0x20, 0x1F), c(0x2A, 0x32, 0x30), c(0x37, 0x41, 0x3E), c(0x43, 0x4E, 0x4B), PAPER, c(0xA3, 0xB1, 0xAC))
        } else {
            (c(0xDF, 0xE4, 0xE2), PAPER, Color32::WHITE, c(0xB2, 0xBC, 0xB8), INK, c(0x4A, 0x57, 0x53))
        };
        Self {
            dark,
            ground,
            raised,
            raised_hover,
            line,
            text,
            muted,
            field,
            field_hi: mix(field, Color32::WHITE, 0.32),
            field_lo: mix(field, INK, 0.12),
            ink: INK,
        }
    }
    /// Ink at an opacity, for grids and fills on the field.
    pub fn ink_a(&self, a: f32) -> Color32 {
        self.ink.gamma_multiply(a.clamp(0.0, 1.0))
    }
}

/// WCAG contrast ratio.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let lum = |c: Color32| {
        let f = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}
/// Tabular figures for values that change while you watch them.
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn install(ctx: &egui::Context) {
    let mut f = FontDefinitions::empty();
    for (name, bytes) in [
        ("regular", include_bytes!("../fonts/AtkinsonHyperlegibleNext-Regular.ttf").as_slice()),
        ("bold", include_bytes!("../fonts/AtkinsonHyperlegibleNext-Bold.ttf").as_slice()),
        ("mono", include_bytes!("../fonts/AtkinsonHyperlegibleMono-Medium.ttf").as_slice()),
    ] {
        f.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    f.families.insert(FontFamily::Proportional, vec!["regular".into()]);
    f.families.insert(FontFamily::Monospace, vec!["mono".into(), "regular".into()]);
    f.families.insert(FontFamily::Name("bold".into()), vec!["bold".into()]);
    ctx.set_fonts(f);
}

pub fn apply_style(ctx: &egui::Context, th: &Theme) {
    let mut v = if th.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = th.ground;
    v.window_fill = th.raised;
    v.window_stroke = egui::Stroke::new(1.0, th.line);
    v.override_text_color = Some(th.text);
    v.selection.bg_fill = th.field;
    v.selection.stroke = egui::Stroke::new(1.0, th.ink);
    v.extreme_bg_color = if th.dark { th.ground } else { Color32::WHITE };
    v.popup_shadow = egui::Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(60) };
    // First name the theme: egui dresses only the one in use, and follows the system's unless told otherwise.
    ctx.set_theme(if th.dark { egui::Theme::Dark } else { egui::Theme::Light });
    ctx.set_visuals(v);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_pairing_is_readable() {
        for dark in [false, true] {
            for f in Family::ALL {
                let t = Theme::new(f, dark);
                assert!(contrast(t.ink, t.field) >= 6.0, "{f:?} ink {}", contrast(t.ink, t.field));
                assert!(contrast(t.ink, t.field_lo) >= 4.5, "{f:?} lo {}", contrast(t.ink, t.field_lo));
                assert!(contrast(t.text, t.ground) >= 7.0 && contrast(t.text, t.raised) >= 7.0);
                assert!(contrast(t.muted, t.ground) >= 4.5, "muted {}", contrast(t.muted, t.ground));
                assert!(contrast(t.muted, t.raised) >= 4.5, "muted raised {}", contrast(t.muted, t.raised));
            }
        }
    }

    /// Machado, Oliveira and Fernandes (2009), severity 1, in linear RGB; distance in OKLab x 100.
    #[test]
    fn families_stay_apart_for_colour_blind_eyes() {
        const CVD: [[[f32; 3]; 3]; 4] = [
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
            [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
            [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
        ];
        let mul = |m: &[[f32; 3]; 3], v: [f32; 3]| std::array::from_fn::<f32, 3, _>(|i| (0..3).map(|k| m[i][k] * v[k]).sum());
        let lab = |c: [f32; 3]| {
            let c = c.map(|x| x.clamp(0.0, 1.0));
            let l = mul(&[[0.412_221_5, 0.536_332_55, 0.051_445_995], [0.211_903_5, 0.680_699_5, 0.107_396_96], [0.088_302_46, 0.281_718_85, 0.629_978_7]], c);
            mul(&[[0.210_454_26, 0.793_617_8, -0.004_072_047], [1.977_998_5, -2.428_592_2, 0.450_593_7], [0.025_904_037, 0.782_771_77, -0.808_675_77]], l.map(f32::cbrt))
        };
        let lin = |c: Color32| [c.r(), c.g(), c.b()].map(|v| { let v = v as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } });
        for (k, m) in CVD.iter().enumerate() {
            for (i, a) in Family::ALL.iter().enumerate() {
                for b in &Family::ALL[..i] {
                    let (x, y) = (lab(mul(m, lin(family_colour(*a)))), lab(mul(m, lin(family_colour(*b)))));
                    let d = 100.0 * (0..3).map(|i| (x[i] - y[i]).powi(2)).sum::<f32>().sqrt();
                    assert!(d >= 8.5, "{a:?} and {b:?} are {d:.1} apart under condition {k}");
                }
            }
        }
    }
}
