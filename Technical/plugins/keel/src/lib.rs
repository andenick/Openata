//! Keel: gain staging, width, bass-to-mono and balance.

use ct_core::*;
use ct_ui::{Align2, Hero, Plugin, Rect, Source, pos2, vec2};

params! {
    GAIN = P::db("gain", "Gain", -36.0, 36.0, 0.0).desc("Overall level. Zero leaves the signal alone.");
    WIDTH = P::lin("width", "Width", 0.0, 2.0, 1.0).unit(Unit::Percent).desc("Stereo width. 0 % is mono, 100 % is unchanged, 200 % doubles the sides.");
    BALANCE = P::lin("balance", "Balance", -1.0, 1.0, 0.0).unit(Unit::Pan).desc("Turns one side down without moving the other.");
    MONO = P::hz("mono_below", "Mono below", 20.0, 500.0, 20.0).desc("Everything under this frequency becomes mono, which keeps the low end solid on big systems. 20 Hz is effectively off.");
    ROTATE = P::lin("rotate", "Rotate", -45.0, 45.0, 0.0).unit(Unit::Degrees).desc("Turns the whole stereo image, keeping its width.");
    INV_L = P::toggle("invert_l", "Flip left", false).desc("Inverts the polarity of the left channel.");
    INV_R = P::toggle("invert_r", "Flip right", false).desc("Inverts the polarity of the right channel.");
    LISTEN = P::choice("listen", "Listen", &["Stereo", "Mono", "Mid", "Side", "Left", "Right"], 0).desc("Solo one part of the image to check it. Set back to Stereo before you export.");
}

#[derive(Default)]
struct Keel {
    /// Two cascaded one-pole high-passes on the side signal: enough to centre the bass, and gentle
    /// enough not to smear the mids.
    hp: [f32; 2],
    corr: [f32; 3],
}

impl Processor for Keel {
    fn prepare(&mut self, _sr: f32) {
        self.reset();
    }
    fn reset(&mut self) {
        *self = Self::default();
    }
    fn tail(&self) -> f32 {
        0.05
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (mut gain, mut width, mut bal, mut rot) = (c.ramp_db(GAIN), c.ramp(WIDTH), c.ramp(BALANCE), c.ramp(ROTATE));
        let f = c.get(MONO);
        let k = if f <= 20.5 { 0.0 } else { 1.0 - (-std::f32::consts::TAU * f / c.sr).exp() };
        let (il, ir) = (if c.on(INV_L) { -1.0 } else { 1.0 }, if c.on(INV_R) { -1.0 } else { 1.0 });
        let listen = c.choice(LISTEN);
        let decay = 1.0 - (-1.0 / (0.15 * c.sr)).exp();
        for (l, r) in l.iter_mut().zip(r) {
            let (a, b) = (*l * il, *r * ir);
            let (mid, mut side) = (0.5 * (a + b), 0.5 * (a - b));
            for z in &mut self.hp {
                *z += (side - *z) * k;
                side -= *z;
            }
            side *= width.tick();
            let (a, b) = (mid + side, mid - side);
            let (sn, cs) = rot.tick().to_radians().sin_cos();
            let (a, b) = (a * cs - b * sn, a * sn + b * cs);
            let (g, p) = (gain.tick(), bal.tick());
            let (a, b) = (a * g * (1.0 - p.max(0.0)), b * g * (1.0 + p.min(0.0)));
            for (z, x) in self.corr.iter_mut().zip([a * b, a * a, b * b]) {
                *z += (x - *z) * decay;
            }
            (*l, *r) = match listen {
                1 | 2 => (0.5 * (a + b), 0.5 * (a + b)),
                3 => (0.5 * (a - b), 0.5 * (a - b)),
                4 => (a, a),
                5 => (b, b),
                _ => (a, b),
            };
        }
        let [xy, xx, yy] = self.corr;
        c.viz.set(0, if xx + yy < 1e-9 { 1.0 } else { xy / (xx * yy).sqrt().max(1e-12) });
    }
}

fn hero(h: &mut Hero) {
    let r = h.rect;
    // Goniometer: mid is up, side is across. Dots fade with age.
    let size = r.height();
    let g = Rect::from_center_size(r.center(), vec2(size, size));
    let c = g.center();
    let lo = h.th.field_lo;
    let d = size / 2.0;
    h.ui.painter().add(ct_ui::egui::Shape::convex_polygon(
        vec![c - vec2(0.0, d), c + vec2(d, 0.0), c + vec2(0.0, d), c - vec2(d, 0.0)],
        lo,
        ct_ui::egui::Stroke::NONE,
    ));
    h.segment(c - vec2(0.0, d), c + vec2(0.0, d), 1.0, 0.35);
    h.segment(c - vec2(d, 0.0), c + vec2(d, 0.0), 1.0, 0.35);
    let n = 1400;
    let (a, b) = (h.samples(Source::Out, false, n), h.samples(Source::Out, true, n));
    // Follow the level slowly so quiet material still fills the diamond.
    let pk = a.iter().chain(&b).fold(0.02f32, |m, x| m.max(x.abs()));
    let held = &mut h.mem.store[0];
    *held = pk.max(*held * 0.985);
    let scale = d * 0.94 / *held;
    for k in (0..n).step_by(2) {
        let (m, s) = ((a[k] + b[k]) * 0.5, (b[k] - a[k]) * 0.5);
        h.dot(c + vec2(s, -m) * scale, 1.5, 0.15 + 0.6 * k as f32 / n as f32);
    }
    for (p, anchor, t) in [
        (c + vec2(-d - 6.0, 0.0), Align2::RIGHT_CENTER, "Side"),
        (c + vec2(6.0, -d + 2.0), Align2::LEFT_TOP, "Mid"),
    ] {
        h.note(p, anchor, t);
    }
    // Correlation, the number that says whether mono will hurt.
    let corr = h.slot(0);
    let x = r.left();
    h.title(pos2(x, r.top()), Align2::LEFT_TOP, "Correlation");
    h.number(pos2(x, r.top() + 22.0), Align2::LEFT_TOP, 30.0, format!("{corr:+.2}"));
    let bar = Rect::from_min_size(pos2(x, r.top() + 64.0), vec2(150.0, 8.0));
    let track = h.th.ink_a(0.14);
    h.block(bar, 2.0, track);
    let (mid, px) = (bar.center().x, bar.center().x + corr.clamp(-1.0, 1.0) * bar.width() / 2.0);
    let ink = h.th.ink;
    h.block(Rect::from_x_y_ranges(mid.min(px)..=mid.max(px).max(mid.min(px) + 2.0), bar.y_range()), 2.0, ink);
    let word = match corr {
        x if x < 0.0 => "Parts will cancel in mono",
        x if x < 0.3 => "Very wide",
        x if x < 0.95 => "Safe in mono",
        _ => "Close to mono",
    };
    h.note(pos2(x, bar.bottom() + 8.0), Align2::LEFT_TOP, word);
    for (k, name) in ["L", "R"].into_iter().enumerate() {
        let m = Rect::from_min_max(pos2(r.right() - 44.0 + 24.0 * k as f32, r.top()), pos2(r.right() - 28.0 + 24.0 * k as f32, r.bottom() - 16.0));
        let v = h.sh.viz.peak[2 + k].get();
        h.level(m, v);
        h.note(pos2(m.center().x, r.bottom()), Align2::CENTER_BOTTOM, name);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "keel",
        name: "Keel",
        kind: Kind::Effect,
        family: Family::Utility,
        tagline: "Level, width and low-end centring",
        guide: "Use Keel for gain staging and stereo housekeeping. Put it last on a bus to centre the bass (Mono below around 120 Hz) and trim level. Watch the correlation meter: staying above 0 means the mix survives mono. Listen is for checking only, so return it to Stereo.",
        params: PARAMS,
        presets: &[
            Preset { name: "Bass bus", desc: "Mono below 120 Hz with everything else untouched", values: &[("mono_below", 120.0)] },
            Preset { name: "Vinyl safe", desc: "Mono below 250 Hz and slightly narrower", values: &[("mono_below", 250.0), ("width", 0.85)] },
            Preset { name: "Wider pads", desc: "Sides up by half, low end centred", values: &[("width", 1.5), ("mono_below", 180.0)] },
            Preset { name: "Mono check", desc: "Hear what a phone speaker will play", values: &[("listen", 1.0)] },
            Preset { name: "Headroom", desc: "Pull a hot track down by 12 dB", values: &[("gain", -12.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[MeterSpec { slot: 0, id: "correlation", unit: "", desc: "Stereo correlation, -1 to 1. Below 0 cancels in mono." }],
        sidechain: false,
        new: || Box::new(Keel::default()),
    },
    hero,
    hero_params: &[],
};
