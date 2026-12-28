//! The window, in the look of the plugins: a flat colour field for the picture, neutral ground
//! around it, and one row per channel.

use crate::capture::{Source, cameras};
use crate::engine::{Engine, HandState, View};
use crate::hand::{BONES, Hand};
use crate::output::{CC, midi_ports};
use crate::settings::{LENS_PORT, Leave, Settings};
use crate::shape::Learn;
use crate::{COUNT, PER_HAND, SCENE};
use ct_core::Family;
use ct_core::camera::CHANNELS;
use ct_ui::controls::{button, fit_text};
use ct_ui::theme::{self, Theme, bold, mono, regular};
use egui::{Align2, Color32, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub const SIZE: Vec2 = vec2(1080.0, 744.0);
const PAD: f32 = 16.0;
const HEAD: f32 = 50.0;
const LEFT: f32 = 552.0;
const PICTURE: f32 = LEFT * 0.75;
/// The one colour that means "you are being filmed". Used for nothing else.
const LIVE: Color32 = Color32::from_rgb(0xC6, 0x28, 0x28);

pub const PRIVACY: &str = "Pictures stay in this window. They are never stored or sent; only the numbers on the right leave this program.";

pub struct App {
    pub engine: Engine,
    pub settings: Settings,
    saved: Settings,
    save_at: Option<Instant>,
    path: PathBuf,
    /// Replaces the camera, from the command line.
    fixed: Option<Source>,
    cameras: Result<Vec<String>, String>,
    ports: Vec<String>,
    learning: BTreeMap<usize, Learn>,
    /// The channel whose MIDI controller is sent alone.
    solo: Option<usize>,
    counted: u64,
    picture: Option<egui::TextureHandle>,
    theme: Theme,
    note: Option<String>,
    titled: Option<bool>,
}

/// The plugins' style. Here selected words sit on the bright field, so they need dark ink, and
/// empty tick boxes need an edge.
fn dress(ctx: &egui::Context, th: &Theme) {
    // Without this, egui follows the system's theme and shows a style that nobody has dressed.
    ctx.set_theme(if th.dark { egui::Theme::Dark } else { egui::Theme::Light });
    theme::apply_style(ctx, th);
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals;
        v.override_text_color = None;
        let w = &mut v.widgets;
        for k in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            k.fg_stroke.color = th.text;
        }
        for k in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            k.bg_fill = th.raised;
            k.weak_bg_fill = th.raised;
            k.bg_stroke = Stroke::new(1.0, th.muted);
        }
    });
}

impl App {
    /// `source` comes from the command line. A camera named there becomes the chosen one.
    pub fn new(ctx: &egui::Context, path: PathBuf, source: Option<Source>) -> Self {
        theme::install(ctx);
        let mut settings = Settings::load(&path);
        let fixed = match source {
            Some(Source::Camera(name)) => {
                settings.camera = name;
                None
            }
            other => other,
        };
        let theme = Theme::new(Family::Motion, settings.dark);
        dress(ctx, &theme);
        ctx.all_styles_mut(|s| {
            use egui::TextStyle::*;
            s.text_styles = [(Small, regular(12.0)), (Body, regular(13.0)), (Button, regular(13.0)), (Heading, bold(18.0)), (Monospace, mono(12.0))].into();
        });
        let engine = Engine::new(settings.clone());
        let c = ctx.clone();
        engine.on_news(move || c.request_repaint());
        let mut app = Self {
            engine,
            saved: settings.clone(),
            settings,
            save_at: None,
            path,
            fixed,
            cameras: Ok(vec![]),
            ports: vec![],
            learning: BTreeMap::new(),
            solo: None,
            counted: 0,
            picture: None,
            theme,
            note: None,
            titled: None,
        };
        app.refresh();
        // Files and the demonstration film nobody. A camera waits for the user, unless told not to.
        if app.fixed.is_some() || app.settings.start_on_open {
            app.start();
        }
        app
    }
    fn refresh(&mut self) {
        if self.fixed.is_none() {
            self.cameras = cameras().map(|v| v.into_iter().map(|c| c.name).collect());
        }
        self.ports = midi_ports();
    }
    pub fn start(&mut self) {
        self.counted = 0;
        self.engine.start(self.fixed.clone().unwrap_or(Source::Camera(self.settings.camera.clone())));
    }

    fn keep(&mut self) {
        if self.settings != self.saved {
            self.engine.set(&self.settings);
            self.saved = self.settings.clone();
            self.save_at = Some(Instant::now() + Duration::from_millis(400));
        }
        if self.save_at.is_some_and(|t| Instant::now() >= t) {
            self.save();
        }
    }
    pub fn save(&mut self) {
        if self.save_at.take().is_some() {
            self.note = self.settings.save(&self.path).err();
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let v = self.engine.view();
        if v.count != self.counted {
            self.counted = v.count;
            for (i, l) in &mut self.learning {
                v.seen[*i].into_iter().for_each(|x| l.add(x));
            }
        }
        let title = self.engine.is_lit();
        if self.titled != Some(title) {
            self.titled = Some(title);
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(if title { "CAMERA ON - Common Tone Camera" } else { "Common Tone Camera" }.into()));
        }
        let o = ui.max_rect().min;
        self.header(ui, Rect::from_min_size(o, vec2(ui.max_rect().width(), HEAD)));
        let pic = Rect::from_min_size(o + vec2(PAD, HEAD), vec2(LEFT, PICTURE));
        self.preview(ui, pic, &v);
        let below = Rect::from_min_max(pos2(pic.left(), pic.bottom() + 8.0), pos2(pic.right(), ui.max_rect().bottom() - 8.0));
        self.options(ui, below, &v);
        let right = Rect::from_min_max(pos2(pic.right() + 24.0, pic.top()), ui.max_rect().max - vec2(PAD, 8.0));
        self.channels(ui, right, &v);
        self.keep();
        // Clean up "camera on" and saving even when no pictures arrive.
        if self.engine.is_lit() || self.save_at.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }
    }

    fn header(&mut self, ui: &mut Ui, r: Rect) {
        let th = self.theme;
        let y = r.center().y;
        let t = ui.painter().text(pos2(r.left() + PAD, y), Align2::LEFT_CENTER, "Camera", bold(19.0), th.text);
        ui.painter().text(pos2(t.right() + 12.0, y + 1.5), Align2::LEFT_CENTER, "Your hands and your room as modulation", regular(13.0), th.muted);
        let on = self.engine.is_running();
        let lit = self.engine.is_lit();
        let b = Rect::from_min_size(pos2(r.left() + PAD + LEFT - 84.0, y - 15.0), vec2(84.0, 30.0));
        if button(ui, b, if on { "Stop" } else { "Start" }, if on { "Stop" } else { "Start" }, &th, !on, true).clicked() {
            if on {
                self.engine.stop();
            } else {
                self.refresh();
                self.start();
            }
        }
        let sign = Rect::from_min_size(pos2(b.right() + 24.0, y - 13.0), vec2(150.0, 26.0));
        if lit {
            ui.painter().rect_filled(sign, 13.0, LIVE);
            ui.painter().circle_filled(sign.left_center() + vec2(17.0, 0.0), 5.0, Color32::WHITE);
            ui.painter().text(sign.left_center() + vec2(30.0, 0.0), Align2::LEFT_CENTER, "Camera is on", bold(13.0), Color32::WHITE);
        } else {
            ui.painter().rect_stroke(sign, 13.0, Stroke::new(1.0, th.line), StrokeKind::Inside);
            ui.painter().circle_stroke(sign.left_center() + vec2(17.0, 0.0), 4.5, Stroke::new(1.5, th.muted));
            ui.painter().text(sign.left_center() + vec2(30.0, 0.0), Align2::LEFT_CENTER, "Camera is off", regular(13.0), th.muted);
        }
        let look = Rect::from_min_size(pos2(r.right() - PAD - 56.0, y - 13.0), vec2(56.0, 26.0));
        if button(ui, look, "Light or dark window", if th.dark { "Light" } else { "Dark" }, &th, false, true).clicked() {
            self.settings.dark = !self.settings.dark;
            self.theme = Theme::new(Family::Motion, self.settings.dark);
            dress(ui.ctx(), &self.theme);
        }
    }

    fn preview(&mut self, ui: &mut Ui, r: Rect, v: &View) {
        let th = self.theme;
        let p = ui.painter_at(r.expand(3.0));
        if let Some(f) = &v.frame {
            let img = egui::ColorImage::from_rgb([f.w, f.h], &f.rgb);
            match &mut self.picture {
                Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                slot => _ = slot.insert(ui.ctx().load_texture("picture", img, egui::TextureOptions::LINEAR)),
            }
            p.rect_filled(r, 0.0, th.ink);
            let k = (r.width() / f.w as f32).min(r.height() / f.h as f32);
            let at = Rect::from_center_size(r.center(), vec2(f.w as f32, f.h as f32) * k);
            if let Some(t) = &self.picture {
                p.image(t.id(), at, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
            }
            for (h, name, col) in [(&v.right, "Right", self.side(0)), (&v.left, "Left", self.side(1))] {
                if let Some(h) = h {
                    skeleton(&p, h, name, col, |q| at.min + vec2(q[0], q[1]) * k, r);
                }
            }
            if self.engine.is_lit() {
                p.rect_stroke(r, 0.0, Stroke::new(3.0, LIVE), StrokeKind::Outside);
            }
            return;
        }
        self.picture = None;
        p.rect_filled(r, 0.0, th.field);
        let (big, small) = match (&v.error, self.engine.is_running()) {
            (Some(e), _) => ("No picture", e.clone()),
            (None, true) => ("Starting", "The first start takes a few seconds. Your system may ask whether this program may use the camera.".into()),
            (None, false) => ("Press Start", "Then hold up a hand, palm to the camera, about an arm's length away.".into()),
        };
        // An open hand, drawn from the same landmarks the tracker uses.
        if v.error.is_none() {
            let h = crate::synth::Pose { x: 0.5, y: 0.45, size: 0.2, fan: 1.0, ..Default::default() }.hand();
            let k = r.width() / 640.0;
            for (a, b) in BONES {
                let q = |i: usize| r.min + vec2(h.points[i][0], h.points[i][1]) * k;
                p.line_segment([q(a), q(b)], Stroke::new(3.0, th.ink_a(0.55)));
            }
            for i in 0..crate::hand::POINTS {
                p.circle_filled(r.min + vec2(h.points[i][0], h.points[i][1]) * k, 5.0, th.ink);
            }
        }
        let y = r.top() + r.height() * if v.error.is_some() { 0.36 } else { 0.66 };
        p.text(pos2(r.center().x, y), Align2::CENTER_CENTER, big, bold(24.0), th.ink);
        let mut job = egui::text::LayoutJob::simple(small, regular(14.0), th.ink, LEFT - 110.0);
        job.halign = egui::Align::Center;
        let g = p.layout_job(job);
        p.galley(pos2(r.center().x, y + 24.0), g, th.ink);
        let mut job = egui::text::LayoutJob::simple(PRIVACY.into(), regular(13.0), th.ink, LEFT - 110.0);
        job.halign = egui::Align::Center;
        let g = p.layout_job(job);
        p.galley(pos2(r.center().x, r.bottom() - 18.0 - g.size().y), g, th.ink);
    }

    /// Right hand, left hand. Also told apart by their labels.
    fn side(&self, k: usize) -> Color32 {
        [self.theme.field, theme::family_colour(Family::Drum)][k]
    }
    /// The same for a bar. On the light ground the bright colours need more weight.
    fn bar(&self, k: usize) -> Color32 {
        if self.theme.dark { self.side(k) } else { theme::mix(self.side(k), theme::INK, 0.45) }
    }

    fn options(&mut self, ui: &mut Ui, r: Rect, v: &View) {
        let th = self.theme;
        // One line that says what is going on.
        let line = Rect::from_min_size(r.min, vec2(r.width(), 18.0));
        let (text, col) = match (&v.hands, v.frame.is_some()) {
            (HandState::Unavailable(e), _) => (format!("Hand tracking is unavailable; movement, light and warmth work. {e}"), th.text),
            (_, true) if v.source.starts_with("Demo") => (v.source.clone(), th.muted),
            (_, true) => {
                let who = match (&v.right, &v.left) {
                    (Some(_), Some(_)) => "both hands",
                    (Some(_), None) => "right hand",
                    (None, Some(_)) => "left hand",
                    _ => "no hand in view",
                };
                (format!("{}: {who}. {:.0} pictures a second, {:.0} ms each", v.source, v.per_second, v.total_ms), th.muted)
            }
            _ => (String::new(), th.muted),
        };
        let shown = ui.painter().layout_no_wrap(text.clone(), regular(12.5), col);
        if shown.size().x <= line.width() {
            ui.painter().galley(line.left_top(), shown, col);
        } else {
            fit_text(ui, line.center(), &text, regular(12.5), col, line.width());
            ui.interact(line, ui.scope_id().with("status"), Sense::hover()).on_hover_text(text);
        }

        let half = (r.width() - 24.0) / 2.0;
        let top = line.bottom() + 8.0;
        let a = Rect::from_min_max(pos2(r.left(), top), pos2(r.left() + half, r.bottom()));
        let b = Rect::from_min_max(pos2(a.right() + 24.0, top), r.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(a), |ui| self.camera_options(ui, half));
        ui.scope_builder(egui::UiBuilder::new().max_rect(b), |ui| self.output_options(ui, half, v));
    }

    fn camera_options(&mut self, ui: &mut Ui, w: f32) {
        let th = self.theme;
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.label(RichText::new("Camera and hands").font(bold(13.5)));
        if self.fixed.is_none() {
            let was = self.settings.camera.clone();
            let shown = match &self.cameras {
                Ok(c) if c.is_empty() => "No camera found".to_string(),
                Ok(c) if was.is_empty() => c[0].clone(),
                _ => was.clone(),
            };
            let menu = egui::ComboBox::from_id_salt("camera").width(w - 8.0).truncate().selected_text(shown).show_ui(ui, |ui| {
                match &self.cameras {
                    Ok(c) if !c.is_empty() => c.iter().for_each(|n| _ = ui.selectable_value(&mut self.settings.camera, n.clone(), n)),
                    Ok(_) => _ = ui.label("Connect a camera, then open this menu again"),
                    Err(e) => _ = ui.label(e),
                }
            });
            if menu.response.clicked() {
                self.refresh();
            }
            if self.settings.camera != was && self.engine.is_running() {
                self.start();
            }
        } else {
            ui.label(RichText::new("Pictures come from the command line").color(th.muted));
        }
        ui.horizontal(|ui| {
            ui.label("Smooth");
            ui.spacing_mut().slider_width = w - 118.0;
            ui.add(egui::Slider::new(&mut self.settings.calm, 0.0..=1.0).show_value(false).trailing_fill(true))
                .on_hover_text("Left: immediate, for quick gestures. Right: calm, for slow sweeps.");
            ui.label(RichText::new(format!("{:.0} %", self.settings.calm * 100.0)).font(mono(12.0)).color(th.muted));
        });
        ui.horizontal(|ui| {
            ui.label("When a hand leaves");
            let tip = "Rest: its values glide to zero, tilt to the middle. Hold: they stay where they were.";
            ui.selectable_value(&mut self.settings.leave, Leave::Rest, "Rest").on_hover_text(tip);
            ui.selectable_value(&mut self.settings.leave, Leave::Hold, "Hold").on_hover_text(tip);
        });
        ui.checkbox(&mut self.settings.mirrored, "The picture is already a mirror").on_hover_text("For cameras that deliver a mirror image. Raise your right hand: it must appear on the right.");
        ui.checkbox(&mut self.settings.swap_hands, "Swap left and right hand");
        ui.checkbox(&mut self.settings.start_on_open, "Start the camera when this window opens");
    }

    fn output_options(&mut self, ui: &mut Ui, w: f32, v: &View) {
        let th = self.theme;
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.label(RichText::new("Where the numbers go").font(bold(13.5)));
        let trouble = |ui: &mut Ui, t: &Option<String>| {
            if let Some(t) = t {
                ui.label(RichText::new(t).color(th.text).font(bold(12.5)));
            }
        };
        ui.label("Common Tone plugins: always");
        trouble(ui, &v.troubles.bus);
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.settings.osc, "Send to Live (Lens)")
                .on_hover_text("Lens is our Max for Live device. It receives the 18 numbers as OSC messages, /ct/right_open 0.42 and so on. They stay on this computer, and pictures are never among them.");
            let (word, col) = match (self.settings.osc, v.osc_sending) {
                (true, true) => ("sending", th.text),
                (true, false) => ("waiting", th.muted),
                _ => ("off", th.muted),
            };
            let c = ui.allocate_exact_size(vec2(9.0, 16.0), Sense::hover()).0.center();
            if v.osc_sending && self.settings.osc {
                ui.painter().circle_filled(c, 4.0, th.text);
            } else {
                ui.painter().circle_stroke(c, 3.5, Stroke::new(1.2, th.muted));
            }
            ui.label(RichText::new(word).color(col));
        });
        if self.settings.osc {
            ui.horizontal(|ui| {
                ui.label(RichText::new("This computer only, port").color(th.muted));
                ui.add(egui::DragValue::new(&mut self.settings.osc_port).range(1024..=65535).speed(1.0)).on_hover_text("Lens listens on 9010. Change it only for other programs.");
                if self.settings.osc_port != LENS_PORT && ui.button("Back to 9010").clicked() {
                    self.settings.osc_port = LENS_PORT;
                }
            });
        }
        trouble(ui, &v.troubles.osc);
        ui.checkbox(&mut self.settings.midi, "MIDI, for hosts without our plugins");
        if self.settings.midi {
            ui.horizontal(|ui| {
                let shown = if self.settings.midi_port.is_empty() { "Choose a port".to_string() } else { self.settings.midi_port.clone() };
                let menu = egui::ComboBox::from_id_salt("port").width(w - 104.0).truncate().selected_text(shown).show_ui(ui, |ui| {
                    if self.ports.is_empty() {
                        ui.label("No MIDI port found");
                    }
                    for p in &self.ports {
                        ui.selectable_value(&mut self.settings.midi_port, p.clone(), p);
                    }
                });
                if menu.response.clicked() {
                    self.ports = midi_ports();
                }
                egui::ComboBox::from_id_salt("channel").width(72.0).selected_text(format!("Ch {}", self.settings.midi_channel)).show_ui(ui, |ui| {
                    (1..=16).for_each(|c| _ = ui.selectable_value(&mut self.settings.midi_channel, c, format!("Channel {c}")));
                });
            });
            trouble(ui, &v.troubles.midi);
            let hint = if cfg!(windows) {
                "Windows has no MIDI cable between programs. Install a loopback driver, for example loopMIDI, make a port there and choose it here."
            } else if cfg!(target_os = "macos") {
                "\"Common Tone Camera\" appears as a MIDI input in your host. To assign a value, press Map in its row."
            } else {
                "\"Common Tone Camera\" is a port of its own. To assign a value, press Map in its row."
            };
            ui.label(RichText::new(hint).font(regular(12.0)).color(th.muted));
        }
        trouble(ui, &self.note);
    }

    fn channels(&mut self, ui: &mut Ui, r: Rect, v: &View) {
        let th = self.theme;
        if !self.settings.midi && self.solo.take().is_some() {
            self.engine.only(None);
        }
        let groups = [("Right hand", 0..PER_HAND, v.right.is_some()), ("Left hand", PER_HAND..2 * PER_HAND, v.left.is_some()), ("Both hands and the room", 2 * PER_HAND..COUNT, v.frame.is_some())];
        let foot = 40.0;
        let gap = 10.0;
        let heads = 24.0 * groups.len() as f32 + gap * 2.0;
        let h = ((r.height() - foot - heads) / COUNT as f32).clamp(24.0, 32.0);
        let mut y = r.top();
        for (g, (name, range, here)) in groups.into_iter().enumerate() {
            ui.painter().text(pos2(r.left(), y + 10.0), Align2::LEFT_CENTER, name, bold(13.5), th.text);
            if g < 2 && v.frame.is_some() && !here {
                ui.painter().text(pos2(r.left() + 82.0, y + 10.5), Align2::LEFT_CENTER, "not in view", regular(12.5), th.muted);
            }
            let all = range.clone().all(|i| self.learning.contains_key(&i));
            let b = Rect::from_min_size(pos2(r.right() - 84.0, y), vec2(84.0, 20.0));
            let resp = button(ui, b, &format!("Learn all, {name}"), if all { "Done" } else { "Learn all" }, &th, all, v.frame.is_some() || all);
            if resp.on_hover_text("Press, move through your whole range, press Done. That range then runs from 0 to 1.").clicked() {
                for i in range.clone() {
                    self.toggle_learn(i, !all);
                }
            }
            y += 24.0;
            for i in range {
                let col = if g < 2 { self.bar(g) } else { th.muted };
                self.row(ui, Rect::from_min_size(pos2(r.left(), y), vec2(r.width(), h)), i, v, col);
                y += h;
            }
            y += gap;
        }
        let hint = if self.settings.midi {
            "Learn sets what counts as 0 and as 1. Map sends one value alone, so that your host's MIDI learn hears only that one."
        } else {
            "Learn: move through the range you want to use, then press Done. The marks on a bar show the learned range."
        };
        let g = ui.painter().layout(hint.into(), regular(12.0), th.muted, r.width());
        ui.painter().galley(pos2(r.left(), y - 2.0), g, th.muted);
    }

    fn toggle_learn(&mut self, i: usize, on: bool) {
        if on {
            self.learning.insert(i, Learn::default());
        } else if let Some(x) = self.learning.remove(&i).and_then(|l| l.range()) {
            self.settings.ranges.insert(CHANNELS[i].0.into(), x);
        }
    }

    fn row(&mut self, ui: &mut Ui, r: Rect, i: usize, v: &View, col: Color32) {
        let th = self.theme;
        let (id, name, what) = CHANNELS[i];
        let midi = self.settings.midi;
        let y = r.center().y;
        // The hand is already named in the heading.
        let short = if i < SCENE - 1 { name.trim_start_matches("Right ").trim_start_matches("Left ").trim_start_matches("hand ") } else { name };
        let short: String = short.chars().enumerate().map(|(k, c)| if k == 0 { c.to_ascii_uppercase() } else { c }).collect();
        ui.painter().text(pos2(r.left(), y), Align2::LEFT_CENTER, short, regular(13.0), th.text);
        let tip = if midi { format!("{what}\nOSC /ct/{id}, controller {}", CC[i]) } else { format!("{what}\nOSC /ct/{id}") };
        ui.interact(Rect::from_min_max(r.min, pos2(r.left() + 126.0, r.bottom())), ui.scope_id().with(("name", i)), Sense::hover()).on_hover_text(tip);

        let bh = 20.0;
        let mut x = r.right();
        let mut place = |w: f32| {
            x -= w;
            let q = Rect::from_min_size(pos2(x, y - bh / 2.0), vec2(w, bh));
            x -= 6.0;
            q
        };
        if midi {
            let on = self.solo == Some(i);
            if button(ui, place(40.0), &format!("Map {name}"), "Map", &th, on, true).clicked() {
                self.solo = (!on).then_some(i);
                self.engine.only(self.solo);
            }
        }
        let ranged = self.settings.ranges.contains_key(id);
        // The column only exists once something has been learned.
        if !self.settings.ranges.is_empty() {
            let q = place(46.0);
            if ranged && button(ui, q, &format!("Reset {name}"), "Reset", &th, false, true).on_hover_text("Forget the learned range").clicked() {
                self.settings.ranges.remove(id);
            }
        }
        let learning = self.learning.contains_key(&i);
        let q = place(48.0);
        if button(ui, q, &format!("Learn {name}"), if learning { "Done" } else { "Learn" }, &th, learning, v.frame.is_some() || learning).clicked() {
            self.toggle_learn(i, !learning);
        }
        let num = place(34.0);
        let bar = Rect::from_min_max(pos2(r.left() + 126.0, y - 5.0), pos2(x, y + 5.0));
        let p = ui.painter();
        p.rect_filled(bar, 2.0, th.line.gamma_multiply(0.55));
        // While learning, the bar shows the raw value and the range found so far.
        let (value, marks) = match self.learning.get(&i) {
            Some(l) => (v.seen[i].unwrap_or(0.0), (l.low <= l.high).then_some([l.low, l.high])),
            None => (v.values[i], None),
        };
        let at = |k: f32| egui::lerp(bar.left()..=bar.right(), k.clamp(0.0, 1.0));
        let away = v.seen[i].is_none();
        let fill = if away { col.gamma_multiply(0.45) } else { col };
        // Tilt has its rest in the middle, so it grows from there.
        let from = if i < SCENE && crate::rest(i) == 0.5 && !learning { 0.5 } else { 0.0 };
        let (a, b) = (at(value.min(from)), at(value.max(from)));
        p.rect_filled(Rect::from_min_max(pos2(a, bar.top()), pos2(b.max(a + 2.0), bar.bottom())), 2.0, fill);
        if from == 0.5 {
            p.vline(at(0.5), bar.y_range().expand(2.0), Stroke::new(1.0, th.muted));
        }
        if let Some(m) = marks {
            m.iter().for_each(|k| _ = p.vline(at(*k), bar.y_range().expand(4.0), Stroke::new(2.0, th.text)));
        } else if ranged && !learning {
            // A learned range fills the whole bar; two end marks say that it was learned.
            [0.0, 1.0].iter().for_each(|k| _ = p.vline(at(*k), bar.y_range().expand(3.0), Stroke::new(1.5, th.text)));
        }
        let text = if v.frame.is_some() { format!("{value:.2}") } else { "-".into() };
        p.text(num.right_center(), Align2::RIGHT_CENTER, text, mono(12.0), if away { th.muted } else { th.text });
    }
}

fn skeleton(p: &egui::Painter, h: &Hand, name: &str, col: Color32, at: impl Fn([f32; 2]) -> Pos2, clip: Rect) {
    let dark = theme::INK;
    let (wrist, middle) = (at(h.xy(0)), at(h.xy(9)));
    // Thin lines for far hands, so that the hand itself stays visible.
    let k = ((middle - wrist).length() / 90.0).clamp(0.3, 1.2);
    for (w, c) in [(5.0 * k + 0.5, dark.gamma_multiply(0.7)), (2.5 * k.max(0.55), col)] {
        for (a, b) in BONES {
            p.line_segment([at(h.xy(a)), at(h.xy(b))], Stroke::new(w, c));
        }
    }
    for i in 0..crate::hand::POINTS {
        let tip = i > 0 && i % 4 == 0;
        p.circle(at(h.xy(i)), if tip { 5.0 } else { 3.0 } * k, col, Stroke::new(1.5 * k, dark));
    }
    // The label stands behind the wrist, away from the fingers.
    let g = p.layout_no_wrap(name.into(), bold(13.0), dark);
    let c = wrist + (wrist - middle).normalized() * vec2(36.0, 20.0);
    let c = c.clamp(clip.min + vec2(30.0, 14.0), clip.max - vec2(30.0, 14.0));
    let r = Rect::from_center_size(c, g.size() + vec2(12.0, 4.0));
    p.rect_filled(r, 4.0, col);
    p.galley(r.center() - g.size() / 2.0, g, dark);
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        ui.painter().rect_filled(ui.max_rect(), 0.0, self.theme.ground);
        self.show(ui);
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.save_at.get_or_insert_with(Instant::now);
        self.save();
        self.engine.finish();
    }
}
