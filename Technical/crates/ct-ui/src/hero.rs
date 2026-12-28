//! The colour field: a canvas each plugin draws its own picture of the sound on.
//!
//! Draw with ink on the field. Every mark should tell the user something about the sound; if a
//! handle can be dragged, bind it to parameters with [`Hero::handle`].

use crate::controls::{ControlMem, arc};
use crate::theme::{Theme, bold, mono, regular};
use ct_core::viz::{HIST, Ring, SCOPE};
use ct_core::{PluginDef, Shared};
use egui::{Align2, Color32, CursorIcon, Id, Mesh, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};
use realfft::{RealFftPlanner, RealToComplex};
use std::sync::Arc;

pub type HeroFn = fn(&mut Hero);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    In,
    Out,
    Sidechain,
}

const FFT: usize = 4096;
const BINS: usize = 180;

pub struct HeroMem {
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    re: Vec<f32>,
    cx: Vec<realfft::num_complex::Complex<f32>>,
    /// Smoothed dB per display bin, for `In`, `Out`, `Sidechain`.
    spec: [Vec<f32>; 3],
    scratch: Vec<f32>,
    /// Free persistent storage for a plugin's own animation state.
    pub store: Vec<f32>,
}
impl Default for HeroMem {
    fn default() -> Self {
        let fft = RealFftPlanner::new().plan_fft_forward(FFT);
        let window = (0..FFT).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / FFT as f32).cos()).collect();
        Self {
            re: fft.make_input_vec(),
            cx: fft.make_output_vec(),
            fft,
            window,
            spec: std::array::from_fn(|_| vec![-120.0; BINS]),
            scratch: vec![0.0; SCOPE],
            store: vec![0.0; 1024],
        }
    }
}

pub struct Hero<'a> {
    pub rack: crate::editor::RackPrefs,
    pub ui: &'a mut Ui,
    /// Drawing area, already inset from the edge of the field.
    pub rect: Rect,
    pub sh: &'a Shared,
    pub def: &'static PluginDef,
    pub th: Theme,
    pub mem: &'a mut HeroMem,
    pub ctl: &'a mut ControlMem,
    /// Seconds since the editor opened.
    pub time: f64,
    pub dt: f32,
}

impl Hero<'_> {
    // ---- values ----
    pub fn p(&self, i: usize) -> f32 {
        self.sh.plain(i)
    }
    pub fn on(&self, i: usize) -> bool {
        self.p(i) >= 0.5
    }
    /// Scalar the processor published with `viz.set`.
    pub fn slot(&self, i: usize) -> f32 {
        self.sh.viz.get(i)
    }
    pub fn sr(&self) -> f32 {
        self.sh.viz.sample_rate.get()
    }

    // ---- coordinates ----
    pub fn at(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.rect.left() + x * self.rect.width(), self.rect.bottom() - y * self.rect.height())
    }
    /// 20 Hz .. 20 kHz, logarithmic.
    pub fn x_freq(&self, hz: f32) -> f32 {
        self.rect.left() + (hz.max(1.0) / 20.0).ln() / 1000f32.ln() * self.rect.width()
    }
    pub fn freq_x(&self, x: f32) -> f32 {
        20.0 * 1000f32.powf(((x - self.rect.left()) / self.rect.width()).clamp(0.0, 1.0))
    }
    pub fn y_db(&self, db: f32, lo: f32, hi: f32) -> f32 {
        self.rect.bottom() - (db - lo) / (hi - lo) * self.rect.height()
    }
    pub fn db_y(&self, y: f32, lo: f32, hi: f32) -> f32 {
        lo + (self.rect.bottom() - y) / self.rect.height() * (hi - lo)
    }

    // ---- marks ----
    pub fn line(&mut self, pts: Vec<Pos2>, width: f32) {
        self.ui.painter().add(Shape::line(pts, Stroke::new(width, self.th.ink)));
    }
    pub fn line_a(&mut self, pts: Vec<Pos2>, width: f32, alpha: f32) {
        self.ui.painter().add(Shape::line(pts, Stroke::new(width, self.th.ink_a(alpha))));
    }
    /// Fill between a left-to-right curve and the horizontal `base_y`.
    pub fn fill(&mut self, pts: &[Pos2], base_y: f32, colour: Color32) {
        let mut m = Mesh::default();
        for (k, p) in pts.iter().enumerate() {
            m.colored_vertex(*p, colour);
            m.colored_vertex(pos2(p.x, base_y), colour);
            if k > 0 {
                let b = 2 * k as u32;
                m.add_triangle(b - 2, b - 1, b);
                m.add_triangle(b - 1, b, b + 1);
            }
        }
        self.ui.painter().add(Shape::mesh(m));
    }
    pub fn segment(&mut self, a: Pos2, b: Pos2, width: f32, alpha: f32) {
        self.ui.painter().line_segment([a, b], Stroke::new(width, self.th.ink_a(alpha)));
    }
    pub fn dot(&mut self, c: Pos2, r: f32, alpha: f32) {
        self.ui.painter().circle_filled(c, r, self.th.ink_a(alpha));
    }
    pub fn ring(&mut self, c: Pos2, r: f32, width: f32, alpha: f32) {
        self.ui.painter().circle_stroke(c, r, Stroke::new(width, self.th.ink_a(alpha)));
    }
    pub fn arc(&mut self, c: Pos2, r: f32, a0: f32, a1: f32, width: f32, alpha: f32) {
        self.ui.painter().add(arc(c, r, a0, a1, Stroke::new(width, self.th.ink_a(alpha))));
    }
    pub fn block(&mut self, r: Rect, rounding: f32, colour: Color32) {
        self.ui.painter().rect_filled(r, rounding, colour);
    }
    /// Small annotation in ink.
    pub fn note(&mut self, p: Pos2, anchor: Align2, text: impl ToString) -> Rect {
        self.ui.painter().text(p, anchor, text, regular(12.0), self.th.ink)
    }
    pub fn title(&mut self, p: Pos2, anchor: Align2, text: impl ToString) -> Rect {
        self.ui.painter().text(p, anchor, text, bold(14.0), self.th.ink)
    }
    /// A number people read while it moves.
    pub fn number(&mut self, p: Pos2, anchor: Align2, size: f32, text: impl ToString) -> Rect {
        self.ui.painter().text(p, anchor, text, mono(size), self.th.ink)
    }

    // ---- grids ----
    pub fn grid_freq(&mut self) {
        for (hz, name) in [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k")] {
            let x = self.x_freq(hz);
            let (t, b) = (self.rect.top(), self.rect.bottom());
            self.segment(pos2(x, t), pos2(x, b - 14.0), 1.0, 0.12);
            let c = self.th.ink_a(0.75);
            self.ui.painter().text(pos2(x, b), Align2::CENTER_BOTTOM, name, regular(11.0), c);
        }
    }
    pub fn grid_db(&mut self, lo: f32, hi: f32, step: f32) {
        let mut d = (lo / step).ceil() * step;
        while d <= hi + 0.01 {
            let y = self.y_db(d, lo, hi);
            if y > self.rect.top() + 6.0 && y < self.rect.bottom() - 16.0 {
                let (l, r) = (self.rect.left(), self.rect.right());
                self.segment(pos2(l, y), pos2(r - 30.0, y), 1.0, if d == 0.0 { 0.35 } else { 0.12 });
                let c = self.th.ink_a(0.75);
                self.ui.painter().text(pos2(r, y), Align2::RIGHT_CENTER, format!("{d:.0}"), regular(11.0), c);
            }
            d += step;
        }
    }

    // ---- signals ----
    fn ring_of(&self, s: Source, right: bool) -> &Ring<SCOPE> {
        let v = &self.sh.viz;
        match (s, right) {
            (Source::In, false) => &v.in_l,
            (Source::In, true) => &v.in_r,
            (Source::Out, false) => &v.out_l,
            (Source::Out, true) => &v.out_r,
            (Source::Sidechain, _) => &v.sidechain,
        }
    }
    /// Newest `n` samples (up to 8192), oldest first.
    pub fn samples(&self, s: Source, right: bool, n: usize) -> Vec<f32> {
        let mut v = vec![0.0; n.min(SCOPE)];
        self.ring_of(s, right).latest(&mut v);
        v
    }
    /// Live spectrum with a 4.5 dB/octave tilt, spanning `lo..hi` dB. `fill` draws an area,
    /// otherwise a line.
    pub fn spectrum(&mut self, s: Source, lo: f32, hi: f32, alpha: f32, fill: bool) {
        self.mem.scratch.resize(SCOPE, 0.0);
        let k = s as usize;
        let mut re = std::mem::take(&mut self.mem.re);
        let mut tmp = vec![0.0; FFT];
        self.ring_of(s, false).latest(&mut re);
        self.ring_of(s, true).latest(&mut tmp);
        for i in 0..FFT {
            re[i] = 0.5 * (re[i] + tmp[i]) * self.mem.window[i];
        }
        let _ = self.mem.fft.process(&mut re, &mut self.mem.cx);
        self.mem.re = re;
        let hz_bin = self.sr() / FFT as f32;
        let fall = 28.0 * self.dt;
        let mut pts = Vec::with_capacity(BINS);
        for b in 0..BINS {
            let f = |x: f32| 20.0 * 1000f32.powf(x / BINS as f32);
            let (f0, f1) = (f(b as f32 - 0.5), f(b as f32 + 0.5));
            let (p0, p1) = (f0 / hz_bin, f1 / hz_bin);
            let mag = |i: usize| self.mem.cx.get(i).map_or(0.0, |c| c.norm());
            let m = if p1 - p0 < 1.0 {
                let c = 0.5 * (p0 + p1);
                let i = c.floor() as usize;
                mag(i) + (mag(i + 1) - mag(i)) * c.fract()
            } else {
                (p0.floor() as usize..=p1.ceil() as usize).map(mag).fold(0.0, f32::max)
            };
            let db = 20.0 * (m * 4.0 / FFT as f32 + 1e-7).log10() + 4.5 * (0.5 * (f0 + f1) / 1000.0).log2();
            let v = db.max(self.mem.spec[k][b] - fall);
            self.mem.spec[k][b] = v;
            let x = self.rect.left() + (b as f32 + 0.5) / BINS as f32 * self.rect.width();
            let y = self.y_db(v, lo, hi).clamp(self.rect.top(), self.rect.bottom());
            pts.push(pos2(x, y));
        }
        if fill {
            let c = self.th.ink_a(alpha);
            self.fill(&pts, self.rect.bottom(), c);
        } else {
            self.line_a(pts, 1.5, alpha);
        }
    }
    /// Oscilloscope over `secs` (up to 8192 samples), rising-edge triggered so it stands still.
    pub fn scope(&mut self, r: Rect, s: Source, secs: f32, gain: f32, width: f32, alpha: f32) {
        let n = ((secs * self.sr()) as usize).clamp(64, SCOPE / 2);
        let v = self.samples(s, false, (n * 2).min(SCOPE));
        let off = (0..v.len() - n).rev().find(|&i| v[i] <= 0.0 && v[i + 1] > 0.0).unwrap_or(v.len() - n);
        let w = r.width().max(2.0) as usize;
        let pts = (0..w)
            .map(|x| {
                let i = off + x * (n - 1) / (w - 1).max(1);
                pos2(r.left() + x as f32, r.center().y - (v[i] * gain).clamp(-1.0, 1.0) * r.height() * 0.5)
            })
            .collect();
        self.line_a(pts, width, alpha);
    }
    /// Scrolling history written with `viz.push`, oldest at the left.
    pub fn history(&mut self, r: Rect, hist: usize, lo: f32, hi: f32) -> Vec<Pos2> {
        let mut v = vec![0.0; HIST];
        self.sh.viz.history(hist).latest(&mut v);
        v.iter()
            .enumerate()
            .map(|(k, x)| {
                let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
                pos2(r.left() + k as f32 / (HIST - 1) as f32 * r.width(), r.bottom() - t * r.height())
            })
            .collect()
    }
    /// Plot any function of x across `r`; `f` maps 0..=1 to 0..=1.
    pub fn plot(&mut self, r: Rect, n: usize, f: impl Fn(f32) -> f32) -> Vec<Pos2> {
        (0..=n)
            .map(|k| {
                let x = k as f32 / n as f32;
                pos2(r.left() + x * r.width(), r.bottom() - f(x).clamp(-0.1, 1.1) * r.height())
            })
            .collect()
    }
    /// A response curve across the 20 Hz..20 kHz axis; `f` maps Hz to dB.
    pub fn response(&mut self, lo: f32, hi: f32, f: impl Fn(f32) -> f32) -> Vec<Pos2> {
        let n = 240;
        (0..=n)
            .map(|k| {
                let x = self.rect.left() + k as f32 / n as f32 * self.rect.width();
                pos2(x, self.y_db(f(self.freq_x(x)), lo, hi).clamp(self.rect.top() - 2.0, self.rect.bottom() + 2.0))
            })
            .collect()
    }
    /// Vertical level bar with a peak line. `v` is linear amplitude, scale -60..+6 dB.
    pub fn level(&mut self, r: Rect, v: f32) {
        let track = self.th.ink_a(0.14);
        self.block(r, 2.0, track);
        let t = ((20.0 * v.max(1e-6).log10() + 60.0) / 66.0).clamp(0.0, 1.0);
        let ink = self.th.ink;
        self.block(Rect::from_min_max(pos2(r.left(), r.bottom() - t * r.height()), r.max), 2.0, ink);
        let y0 = r.bottom() - 60.0 / 66.0 * r.height();
        self.segment(pos2(r.left() - 3.0, y0), pos2(r.right() + 3.0, y0), 1.0, 0.6);
    }

    // ---- interaction ----
    /// A draggable point bound to one or two parameters. `to_x`/`to_y` turn a pointer position
    /// into a plain value. Double-click resets. Returns the response for extra behaviour.
    pub fn handle(
        &mut self,
        c: Pos2,
        r: f32,
        x: Option<(usize, &dyn Fn(f32) -> f32)>,
        y: Option<(usize, &dyn Fn(f32) -> f32)>,
    ) -> Response {
        let key = (x.as_ref().map(|a| a.0), y.as_ref().map(|a| a.0));
        let id = Id::unique(("handle", key));
        let hit = Rect::from_center_size(c, vec2(1.0, 1.0) * (r * 2.0 + 10.0));
        let resp = self.ui.interact(hit, id, Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
        let both: Vec<_> = [&x, &y].into_iter().flatten().map(|a| a.0).collect();
        if resp.hovered() || resp.dragged() {
            self.ctl.hover = both.first().copied();
        }
        if resp.drag_started() {
            self.sh.checkpoint(self.sh.specs[both[0]].name);
            both.iter().for_each(|&i| self.sh.begin(i));
        }
        if resp.dragged()
            && let Some(p) = resp.interact_pointer_pos()
        {
            for (axis, v) in [(&x, p.x), (&y, p.y)] {
                if let Some((i, f)) = axis {
                    self.sh.set_norm(*i, self.sh.specs[*i].to_norm(f(v)));
                }
            }
        }
        if resp.drag_stopped() {
            both.iter().for_each(|&i| self.sh.end(i));
        }
        if resp.double_clicked() {
            self.sh.checkpoint(self.sh.specs[both[0]].name);
            both.iter().for_each(|&i| self.sh.edit_plain(i, self.sh.specs[i].default));
        }
        let hot = resp.hovered() || resp.dragged();
        let (fill, ink) = (if hot { self.th.field_hi } else { self.th.field }, self.th.ink);
        self.ui.painter().circle(c, r, fill, Stroke::new(2.5, ink));
        self.ui.painter().circle_filled(c, r * 0.3, ink);
        resp
    }
    /// Horizontal strip of vertical bars bound to consecutive parameters, for step sequencers.
    /// Drag across to paint. `gate(k)` false draws the step hollow.
    pub fn steps(&mut self, r: Rect, first: usize, count: usize, active: Option<usize>, gate: impl Fn(usize) -> bool) {
        let resp = self.ui.interact(r, Id::unique(("steps", first)), Sense::click_and_drag());
        let w = r.width() / count as f32;
        if resp.drag_started() || resp.clicked() {
            self.sh.checkpoint("Steps");
        }
        if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.clicked()) {
            let k = (((p.x - r.left()) / w).max(0.0) as usize).min(count - 1);
            let v = ((r.bottom() - p.y) / r.height()).clamp(0.0, 1.0);
            self.ctl.hover = Some(first + k);
            self.sh.begin(first + k);
            self.sh.set_norm(first + k, self.sh.specs[first + k].to_norm(self.sh.specs[first + k].to_plain(v)));
            self.sh.end(first + k);
        }
        for k in 0..count {
            let spec = &self.sh.specs[first + k];
            let v = self.sh.norm(first + k);
            let base = if spec.is_bipolar() { 0.5 } else { 0.0 };
            let cell = Rect::from_min_size(pos2(r.left() + k as f32 * w, r.top()), vec2(w, r.height())).shrink2(vec2(2.0, 0.0));
            let track = self.th.ink_a(if active == Some(k) { 0.24 } else { 0.1 });
            self.block(cell, 3.0, track);
            let y = |t: f32| cell.bottom() - t * cell.height();
            let (lo, hi) = (v.min(base), v.max(base));
            let bar = Rect::from_min_max(pos2(cell.left(), y(hi) - 1.5), pos2(cell.right(), y(lo) + 1.5)).intersect(cell);
            let c = if gate(k) { self.th.ink } else { self.th.ink_a(0.3) };
            self.block(bar, 2.0, c);
        }
    }
    /// Piano strip from `lo` to `hi` (MIDI keys) showing held notes.
    pub fn keyboard(&mut self, r: Rect, lo: u8, hi: u8) {
        let black = |k: u8| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
        let whites = (lo..=hi).filter(|k| !black(*k)).count().max(1);
        let w = r.width() / whites as f32;
        let mut x = r.left();
        let mut blacks = vec![];
        for k in lo..=hi {
            let down = self.sh.viz.key_down(k);
            if black(k) {
                blacks.push((x, down));
                continue;
            }
            let c = if down { self.th.ink } else { self.th.field_hi };
            self.block(Rect::from_min_size(pos2(x, r.top()), vec2(w - 1.0, r.height())), 2.0, c);
            x += w;
        }
        for (x, down) in blacks {
            let b = Rect::from_min_size(pos2(x - w * 0.3, r.top()), vec2(w * 0.6, r.height() * 0.6));
            let c = if down { self.th.field_lo } else { self.th.ink };
            self.block(b, 1.5, c);
        }
    }
}

/// Used when a plugin supplies no picture of its own.
pub fn default_hero(h: &mut Hero) {
    h.grid_freq();
    h.spectrum(Source::In, -84.0, 0.0, 0.18, true);
    h.spectrum(Source::Out, -84.0, 0.0, 1.0, false);
}
