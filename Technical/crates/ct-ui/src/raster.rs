//! Renders an editor to pixels without a GPU or a window, for tests, docs and agents.

use crate::editor::{Editor, Prefs};
use crate::{Plugin, theme};
use ct_core::Shared;
use egui::{Color32, TextureId, epaint::Primitive, pos2, vec2};
use std::{collections::HashMap, path::Path, sync::Arc};

struct Tex {
    w: usize,
    h: usize,
    px: Vec<Color32>,
}

/// Drives an editor with synthetic input. Coordinates are in points.
pub struct Headless {
    pub ctx: egui::Context,
    pub editor: Editor,
    tex: HashMap<TextureId, Tex>,
    time: f64,
    last: Vec<egui::ClippedPrimitive>,
    ppp: f32,
}

impl Headless {
    pub fn new(plugin: &'static Plugin, shared: Arc<Shared>, dark: bool, ppp: f32) -> Self {
        Self::with_prefs(plugin, shared, Prefs {dark,..Default::default()}, ppp)
    }
    pub fn with_prefs(plugin: &'static Plugin, shared: Arc<Shared>, prefs: Prefs, ppp: f32) -> Self {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut editor = Editor::new(plugin, shared, prefs);
        editor.persistent = false;
        Self { ctx, editor, tex: HashMap::new(), time: 0.0, last: vec![], ppp }
    }
    pub fn frame(&mut self, events: Vec<egui::Event>) {
        self.time += 1.0 / 60.0;
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(pos2(0.0, 0.0), self.editor.size())),
            time: Some(self.time),
            events,
            focused: true,
            ..Default::default()
        };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(self.ppp);
        let Self { ctx, editor, .. } = self;
        let mut out = ctx.run_ui(input, |ui| editor.show(ui));
        let mut delta = std::mem::take(&mut out.textures_delta);
        for (id, d) in std::mem::take(&mut delta.set).into_iter().flat_map(|(id, ds)| ds.into_iter().map(move |d| (id, d))) {
            let egui::ImageData::Color(img) = &d.image;
            let (w, h) = (img.size[0], img.size[1]);
            match d.pos {
                None => {
                    self.tex.insert(id, Tex { w, h, px: img.pixels.clone() });
                }
                Some([x, y]) => {
                    let t = self.tex.get_mut(&id).expect("partial update of a known texture");
                    for r in 0..h {
                        t.px[(y + r) * t.w + x..][..w].copy_from_slice(&img.pixels[r * w..][..w]);
                    }
                }
            }
        }
        let shapes = std::mem::take(&mut out.shapes);
        self.last = self.ctx.tessellate(shapes, self.ppp);
        out.drop_without_applying_deltas();
    }
    /// Press at `from`, move to `to` over several frames, release.
    pub fn drag(&mut self, from: egui::Pos2, to: egui::Pos2, modifiers: egui::Modifiers) {
        let b = |pos, pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers };
        self.frame(vec![egui::Event::PointerMoved(from)]);
        self.frame(vec![b(from, true)]);
        for k in 1..=10 {
            self.frame(vec![egui::Event::PointerMoved(from + (to - from) * (k as f32 / 10.0))]);
        }
        self.frame(vec![b(to, false)]);
        self.frame(vec![]);
    }
    pub fn click(&mut self, at: egui::Pos2) {
        let b = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![b(true)]);
        self.frame(vec![b(false)]);
        // Leave time so the next click is not read as a double-click.
        self.time += 1.0;
        self.frame(vec![]);
    }
    pub fn pixels(&self) -> (usize, usize, Vec<Color32>) {
        let s = self.editor.size() * self.ppp;
        let (w, h) = (s.x.round() as usize, s.y.round() as usize);
        let mut buf = vec![Color32::BLACK; w * h];
        for cp in &self.last {
            let Primitive::Mesh(m) = &cp.primitive else { continue };
            let Some(tex) = self.tex.get(&m.texture_id) else { continue };
            let clip = [
                (cp.clip_rect.min.x * self.ppp).round().max(0.0) as i32,
                (cp.clip_rect.min.y * self.ppp).round().max(0.0) as i32,
                ((cp.clip_rect.max.x * self.ppp).round() as i32).min(w as i32),
                ((cp.clip_rect.max.y * self.ppp).round() as i32).min(h as i32),
            ];
            for t in m.indices.chunks_exact(3) {
                let v = [0, 1, 2].map(|k| m.vertices[t[k] as usize]);
                triangle(&mut buf, w, clip, v.map(|v| v.pos.to_vec2() * self.ppp), v.map(|v| v.uv), v.map(|v| v.color), tex);
            }
        }
        (w, h, buf)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let (w, h, px) = self.pixels();
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), w as u32, h as u32);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let bytes: Vec<u8> = px.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect();
        e.write_header()?.write_image_data(&bytes)?;
        Ok(())
    }
}

fn triangle(buf: &mut [Color32], w: usize, clip: [i32; 4], p: [egui::Vec2; 3], uv: [egui::Pos2; 3], col: [Color32; 3], tex: &Tex) {
    let area = (p[1] - p[0]).x * (p[2] - p[0]).y - (p[1] - p[0]).y * (p[2] - p[0]).x;
    if area.abs() < 1e-9 {
        return;
    }
    let (min, max) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
    let (x0, x1) = ((min.x.floor() as i32).max(clip[0]), (max.x.ceil() as i32).min(clip[2]));
    let (y0, y1) = ((min.y.floor() as i32).max(clip[1]), (max.y.ceil() as i32).min(clip[3]));
    let edge = |a: egui::Vec2, b: egui::Vec2, q: egui::Vec2| ((b - a).x * (q - a).y - (b - a).y * (q - a).x) / area;
    // Top-left rule, so shared edges are covered exactly once.
    let owns = |a: egui::Vec2, b: egui::Vec2| {
        let d = if area > 0.0 { b - a } else { a - b };
        d.y < 0.0 || (d.y == 0.0 && d.x > 0.0)
    };
    let own = [owns(p[1], p[2]), owns(p[2], p[0]), owns(p[0], p[1])];
    let flat = uv[0] == uv[1] && uv[1] == uv[2];
    let c4 = col.map(|c| c.to_array().map(|v| v as f32));
    for y in y0..y1 {
        for x in x0..x1 {
            let q = vec2(x as f32 + 0.5, y as f32 + 0.5);
            let b = [edge(p[1], p[2], q), edge(p[2], p[0], q), edge(p[0], p[1], q)];
            if (0..3).any(|k| b[k] < 0.0 || (b[k] == 0.0 && !own[k])) {
                continue;
            }
            let mix = |f: &dyn Fn(usize) -> f32| b[0] * f(0) + b[1] * f(1) + b[2] * f(2);
            let t = if flat { sample(tex, uv[0].x, uv[0].y) } else { sample(tex, mix(&|k| uv[k].x), mix(&|k| uv[k].y)) };
            let s: [f32; 4] = std::array::from_fn(|ch| mix(&|k| c4[k][ch]) * t[ch] / 255.0);
            let d = &mut buf[y as usize * w + x as usize];
            let da = d.to_array();
            let o = |ch: usize| (s[ch] + da[ch] as f32 * (1.0 - s[3] / 255.0)).round().clamp(0.0, 255.0) as u8;
            *d = Color32::from_rgb(o(0), o(1), o(2));
        }
    }
}

fn sample(t: &Tex, u: f32, v: f32) -> [f32; 4] {
    let (x, y) = (u * t.w as f32 - 0.5, v * t.h as f32 - 0.5);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let at = |dx: i32, dy: i32| {
        let xi = (x.floor() as i32 + dx).clamp(0, t.w as i32 - 1) as usize;
        let yi = (y.floor() as i32 + dy).clamp(0, t.h as i32 - 1) as usize;
        t.px[yi * t.w + xi].to_array().map(|v| v as f32)
    };
    let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
    std::array::from_fn(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
}
