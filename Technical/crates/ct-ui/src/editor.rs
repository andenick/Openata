//! The window: header, colour field, eight macros, grouped detail controls, help line.

use crate::Plugin;
use crate::controls::{ControlMem, button, control, fit_text};
use crate::hero::{Hero, HeroMem};
use crate::movement::{self, Panel};
use crate::theme::{self, Theme, bold, regular};
use ct_core::{Entry, Kind, PluginDef, Shared, Source, access, now_ms, paths};
use egui::{Align2, Id, Popup, Rect, RichText, Sense, Stroke, Ui, Vec2, pos2, vec2};
use std::sync::{Arc, atomic::Ordering::Relaxed};

const PAD: f32 = 16.0;
const CELL: f32 = 76.0;
const CELL_H: f32 = 84.0;
const MACRO_H: f32 = 108.0;
const HEAD: f32 = 46.0;
const HERO: f32 = 236.0;
const FOOT: f32 = 30.0;
// Leave room for host chrome. The full grid stays in content coordinates.
const MAX_GRID_EDITOR_HEIGHT: f32 = 884.0;
const GROUP_GAP: f32 = 12.0;
const GROUP_HEAD: f32 = 20.0;
/// Eight macro cells plus padding.
pub const WIDTH: f32 = 2.0 * PAD + 8.0 * 92.0;

pub struct Group {
    pub name: &'static str,
    pub rect: Rect,
    pub cells: Vec<(usize, Rect)>,
}
pub struct Layout {
    pub size: Vec2,
    pub hero: Rect,
    pub macros: Vec<(usize, Rect)>,
    pub groups: Vec<Group>,
}

/// Parameters hidden from the control grid because the hero draws them (step sequencer lanes).
fn in_hero(p: &Plugin, i: usize) -> bool {
    p.hero_params.iter().any(|r| r.contains(&i))
}

// A plug-in which claims the whole parameter range draws the full rack and
// master strip. The usual groups and eight macro cells remain unchanged for
// every other plug-in, and available to a rack in Classic and Movement.
fn rack(p: &Plugin) -> bool {
    !p.def.params.is_empty() && p.hero_params == [0..p.def.params.len()]
}

fn rack_size(prefs: Prefs) -> Vec2 {
    if prefs.rack.roomy { vec2(1060., 884.) } else if prefs.rack.short { vec2(768., 510.) } else { vec2(768., 700.) }
}

pub fn layout(p: &Plugin) -> Layout {
    layout_with_prefs(p, Prefs::default(), false)
}

fn layout_with_prefs(p: &Plugin, prefs: Prefs, moving: bool) -> Layout {
    if rack(p) {
        let size = rack_size(prefs);
        let header = if prefs.rack.roomy { 58. } else { HEAD };
        let legacy = prefs.rack.classic || moving;
        let bottom = size.y - 26.;
        let hero = Rect::from_min_max(pos2(0.,header), pos2(size.x, if legacy {bottom - MACRO_H - 20.} else {bottom}));
        let mut macros = vec![];
        if legacy {
            let w = (size.x - PAD * 2.) / 8.;
            for i in 0..8.min(p.def.params.len()) {
                macros.push((i,Rect::from_min_size(pos2(PAD+i as f32*w,bottom-MACRO_H-10.),vec2(w,MACRO_H))));
            }
        }
        return Layout { size, hero, macros, groups: vec![] };
    }

    let def = &p.def;
    let hero = Rect::from_min_size(pos2(0.0, HEAD), vec2(WIDTH, HERO));
    let visible: Vec<usize> = (0..def.params.len()).filter(|&i| !in_hero(p, i)).collect();
    let m = visible.len().min(8);
    let y = hero.bottom() + 10.0;
    let cw = ((WIDTH - 2.0 * PAD) / m.max(1) as f32).min(124.0);
    let x0 = (WIDTH - cw * m as f32) / 2.0;
    let macros = visible[..m]
        .iter()
        .enumerate()
        .map(|(k, &i)| (i, Rect::from_min_size(pos2(x0 + k as f32 * cw, y), vec2(cw, MACRO_H))))
        .collect();
    let mut bottom = y + MACRO_H;

    let mut names: Vec<&'static str> = vec![];
    for &i in &visible[m..] {
        if !names.contains(&def.params[i].group) {
            names.push(def.params[i].group);
        }
    }
    let inner = WIDTH - 2.0 * PAD;
    let max_cols = ((inner - 8.0) / CELL).floor() as usize;
    let mut groups: Vec<Group> = vec![];
    let (mut x, mut gy, mut row_h) = (PAD, bottom + 10.0, 0.0f32);
    for name in names {
        let ids: Vec<usize> = visible[m..].iter().copied().filter(|&i| def.params[i].group == name).collect();
        let cols = ids.len().min(max_cols);
        let rows = ids.len().div_ceil(cols);
        let (w, h) = (cols as f32 * CELL + 8.0, rows as f32 * CELL_H + GROUP_HEAD + 6.0);
        if x > PAD && x + w > PAD + inner + 0.5 {
            x = PAD;
            gy += row_h + GROUP_GAP;
            row_h = 0.0;
        }
        let rect = Rect::from_min_size(pos2(x, gy), vec2(w, h));
        let cells = ids
            .iter()
            .enumerate()
            .map(|(k, &i)| {
                let c = pos2(x + 4.0 + (k % cols) as f32 * CELL, gy + GROUP_HEAD + (k / cols) as f32 * CELL_H);
                (i, Rect::from_min_size(c, vec2(CELL, CELL_H)))
            })
            .collect();
        groups.push(Group { name, rect, cells });
        x += w + GROUP_GAP;
        row_h = row_h.max(h);
        bottom = gy + row_h;
    }
    let mut height = (bottom + 8.0 + FOOT).ceil();
    // Openata uses explicit host mappings. Keep earlier Common Tone layouts unchanged.
    if def.params.first().is_some_and(|p| p.host.is_some()) {
        height = height.min(MAX_GRID_EDITOR_HEIGHT);
    }
    Layout { size: vec2(WIDTH, height), hero, macros, groups }
}

pub fn preferred_size(p: &Plugin) -> Vec2 {
    layout(p).size
}

pub fn preferred_size_with_prefs(p: &Plugin, prefs: Prefs) -> Vec2 {
    if rack(p) { rack_size(prefs) } else { preferred_size(p) }
}

/// Per-user view choices. They never enter a preset, automation or history.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct RackPrefs {
    pub roomy: bool,
    pub short: bool,
    pub classic: bool,
    pub flat: bool,
    pub reduced_motion: bool,
}

/// Appearance choices, kept per user rather than per session.
#[derive(Clone, Copy, PartialEq)]
pub struct Prefs {
    pub dark: bool,
    pub zoom: f32,
    pub rack: RackPrefs,
}
impl Default for Prefs {
    fn default() -> Self {
        Self { dark: true, zoom: 1.0, rack: RackPrefs::default() }
    }
}
impl Prefs {
    fn path() -> std::path::PathBuf {
        paths::home().join("interface.json")
    }
    pub fn load() -> Self {
        let d = Self::default();
        let Some(v) = std::fs::read_to_string(Self::path()).ok().and_then(|t| ct_core::serde_json::from_str::<ct_core::serde_json::Value>(&t).ok())
        else {
            return d;
        };
        let rack = RackPrefs {
            short: v["rack"]["short"].as_bool().unwrap_or(false),
            roomy: v["rack"]["roomy"].as_bool().unwrap_or(false),
            classic: v["rack"]["classic"].as_bool().unwrap_or(false),
            flat: v["rack"]["flat"].as_bool().unwrap_or(false),
            reduced_motion: v["rack"]["reduced_motion"].as_bool().unwrap_or(false),
        };
        Self { rack, dark: v["dark"].as_bool().unwrap_or(d.dark), zoom: v["zoom"].as_f64().map_or(d.zoom, |z| (z as f32).clamp(0.75, 2.0)) }
    }
    fn save(&self, is_rack: bool) {
        // Other open plug-ins can have an older copy of the rack preferences.
        let r = if is_rack { self.rack } else { Self::load().rack };
        let _ = std::fs::create_dir_all(paths::home());
        let _ = std::fs::write(Self::path(), ct_core::serde_json::json!({"dark": self.dark, "zoom": self.zoom, "rack": {
            "classic":r.classic, "roomy":r.roomy, "short":r.short, "flat":r.flat,"reduced_motion":r.reduced_motion
        }}).to_string());
    }
}

pub struct Editor {
    pub plugin: &'static Plugin,
    pub shared: Arc<Shared>,
    pub prefs: Prefs,
    layout: Layout,
    hero: HeroMem,
    ctl: ControlMem,
    panel: Panel,
    /// The Movement panel is open.
    pub moving: bool,
    /// Group and search text of the preset list.
    browse: (Option<String>, String),
    /// The user's own presets, read from disk once each time the list opens.
    mine: Option<Vec<(String, std::path::PathBuf)>>,
    /// Audio blocks seen, and when the count last changed, to rest while nothing plays.
    seen: (u64, u64),
    /// When the pointer last moved or held a button.
    used: u64,
    save_name: String,
    message: Option<(u64, String)>,
    styled: Option<Prefs>,
    start: Option<f64>,
    /// Set when the user picks another size; the host window takes it from here.
    pub resize_to: Option<Vec2>,
    pending_prefs: Option<Prefs>,
    pub(crate) persistent: bool,
}

impl Editor {
    pub fn new(plugin: &'static Plugin, shared: Arc<Shared>, prefs: Prefs) -> Self {
        Self {
            layout: layout_with_prefs(plugin, prefs, false),
            plugin,
            shared,
            prefs,
            hero: HeroMem::default(),
            ctl: ControlMem::new(plugin.def.kind != Kind::Effect),
            panel: Panel::default(),
            moving: false,
            browse: (None, String::new()),
            mine: None,
            seen: (0, 0),
            used: 0,
            save_name: String::new(),
            message: None,
            styled: None,
            start: None,
            resize_to: None,
            pending_prefs: None,
            persistent: true,
        }
    }
    fn save_prefs(&self) {
        if self.persistent { self.prefs.save(rack(self.plugin)); }
    }
    pub fn requested_prefs(&self) -> Prefs { self.pending_prefs.unwrap_or(self.prefs) }
    /// Request a change in logical host bounds. The current layout and zoom
    /// remain in force until the embedding host accepts the new size.
    pub fn request_size(&mut self, zoom: f32, roomy: bool) {
        self.request_layout(zoom,roomy,false);
    }
    fn request_layout(&mut self, zoom: f32, roomy: bool, short: bool) {
        if self.pending_prefs.is_some() || !zoom.is_finite() { return; }
        let mut prefs = self.prefs;
        prefs.zoom = zoom.clamp(0.75, 2.);
        prefs.rack.roomy = roomy;
        prefs.rack.short = short;
        if prefs == self.prefs { return; }
        self.resize_to = Some(preferred_size_with_prefs(self.plugin, prefs) * prefs.zoom);
        self.pending_prefs = Some(prefs);
    }
    pub fn acknowledge_resize(&mut self, accepted: bool) {
        let Some(p) = self.pending_prefs.take() else {return};
        self.resize_to = None;
        if accepted {
            self.prefs.zoom = p.zoom;
            self.prefs.rack.roomy = p.rack.roomy;
            self.prefs.rack.short = p.rack.short;
            self.layout = layout_with_prefs(self.plugin, self.prefs, self.moving);
            self.save_prefs();
        } else {
            self.say("The host kept the previous window size.");
        }
    }
    pub fn size(&self) -> Vec2 {
        self.layout.size
    }
    fn def(&self) -> &'static PluginDef {
        &self.plugin.def
    }
    fn say(&mut self, s: impl Into<String>) {
        self.message = Some((now_ms(), s.into()));
    }

    /// Call once per frame with the root `Ui`.
    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let th = Theme::new(self.def().family, self.prefs.dark);
        if self.styled != Some(self.prefs) {
            theme::apply_style(&ctx, &th);
            self.styled = Some(self.prefs);
        }
        let now = ctx.input(|i| i.time);
        let start = *self.start.get_or_insert(now);
        self.ctl.hover = None;
        let full = Rect::from_min_size(pos2(0.0, 0.0), self.layout.size);
        ui.painter().rect_filled(full.expand(4000.0), 0.0, th.ground);
        self.keys(&ctx);
        self.header(ui, &th);

        let field = self.layout.hero;
        let board = rack(self.plugin) && !self.prefs.rack.classic && !self.moving;
        ui.painter().rect_filled(field, 0.0, th.field);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(field).id_salt("hero"));
        child.set_clip_rect(field);
        if self.moving {
            movement::show(&mut child, field, &self.shared, &self.plugin.def, &th, &mut self.panel, &mut self.ctl);
        }
        let mut h = Hero {
            ui: &mut child,
            rect: if board {field} else {field.shrink2(vec2(18.0, 14.0))},
            rack: self.prefs.rack,
            sh: &self.shared,
            def: &self.plugin.def,
            th,
            mem: &mut self.hero,
            ctl: &mut self.ctl,
            time: now - start,
            dt: ctx.input(|i| i.stable_dt).min(0.1),
        };
        if !self.moving {
            (self.plugin.hero)(&mut h);
        }

        for (i, r) in &self.layout.macros {
            control(ui, *r, &self.shared, *i, &th, &mut self.ctl, true);
        }
        self.details(ui, &th);
        self.footer(ui, &th);
        self.after(&ctx);
    }

    fn details(&mut self, ui: &mut Ui, th: &Theme) {
        let Some(first) = self.layout.groups.first() else { return };
        let top = first.rect.top();
        let bottom = self.layout.groups.iter().map(|g| g.rect.bottom()).fold(top, f32::max);
        let viewport = Rect::from_min_max(pos2(0., top), pos2(WIDTH, self.layout.size.y - FOOT - 8.));
        if bottom <= viewport.bottom() {
            self.draw_groups(ui, th, Vec2::ZERO, false);
            return;
        }

        // Only the detail rows scroll. Keep the macros, display and clock in reach.
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(viewport).id_salt("details"));
        child.set_clip_rect(viewport.intersect(ui.clip_rect()));
        child.spacing_mut().scroll = egui::style::ScrollStyle {
            bar_width: 10.,
            ..egui::style::ScrollStyle::solid()
        };
        egui::ScrollArea::vertical()
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .scroll_source(egui::scroll_area::ScrollSource {
                mouse_wheel: true,
                ..egui::scroll_area::ScrollSource::SCROLL_BAR
            })
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let shift = ui.cursor().min - viewport.min;
                ui.set_min_height(bottom - top);
                // Reserve the wheel for the viewport, even at its travel limits.
                // A popup with its own scrolling list still needs the input.
                let wheel = (!Popup::is_any_open(ui.ctx()))
                    .then(|| ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta)));
                self.draw_groups(ui, th, shift, true);
                if let Some(delta) = wheel {
                    ui.input_mut(|i| i.smooth_scroll_delta = delta);
                }
            });
    }

    fn draw_groups(&mut self, ui: &mut Ui, th: &Theme, shift: Vec2, scrolling: bool) {
        for g in &self.layout.groups {
            let group = g.rect.translate(shift);
            ui.painter().hline(group.x_range(), group.top(), Stroke::new(1.0, th.line));
            ui.painter().text(group.left_top() + vec2(2.0, 5.0), Align2::LEFT_TOP, g.name, bold(11.5), th.muted);
            for &(i, r) in &g.cells {
                let cell = r.translate(shift);
                control(ui, cell, &self.shared, i, th, &mut self.ctl, false);
                if scrolling && ui.ctx().read_response(Id::unique(("ctl", i))).is_some_and(|r| r.gained_focus() && !r.dragged()) {
                    ui.scroll_to_rect(cell, None);
                }
            }
        }
    }

    /// Requests from control menus, finished recordings, and when to draw next.
    fn after(&mut self, ctx: &egui::Context) {
        if let Some(s) = self.ctl.show.take() {
            self.panel.open(s);
            self.set_moving(true);
        }
        if let Some(i) = self.ctl.record.take() {
            self.shared.record_bars(i, self.panel.bars());
            self.panel.open(Source::Loop);
            self.set_moving(true);
        }
        if let Some(i) = self.shared.finish_recording() {
            self.say(format!("{} now repeats that move", self.def().params[i].name));
        }
        // Meters and visualisers move whenever audio does. While nothing plays and nobody works in
        // the window, four pictures a second are enough to notice a change from elsewhere. A pointer
        // that only rests here changes nothing; tooltips ask for their own pictures.
        let (blocks, now) = (self.shared.blocks.load(Relaxed), now_ms());
        if blocks != self.seen.0 {
            self.seen = (blocks, now);
        }
        if ctx.input(|i| i.pointer.delta() != Vec2::ZERO || i.pointer.any_down()) {
            self.used = now;
        }
        let ms = match (now.saturating_sub(self.seen.1) < 1500, now.saturating_sub(self.used) < 300) {
            (_, true) => 16,
            (true, false) => 33,
            _ => 250,
        };
        ctx.request_repaint_after(std::time::Duration::from_millis(ms));
    }
    /// Open the Movement panel at `s`.
    pub fn show_mover(&mut self, s: Source) {
        self.panel.open(s);
        self.set_moving(true);
    }
    pub fn set_moving(&mut self, on: bool) {
        self.moving = on;
        if rack(self.plugin) { self.layout = layout_with_prefs(self.plugin, self.prefs, on); }
        self.shared.watching.store(on, Relaxed);
        if !on {
            self.ctl.assign = None;
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (z, sh) = ctx.input(|i| (i.modifiers.command && i.key_pressed(egui::Key::Z), i.modifiers.shift));
        if z {
            self.undo(sh);
        }
    }
    fn undo(&mut self, redo: bool) {
        let what = if redo { self.shared.redo() } else { self.shared.undo() };
        if let Some(w) = what {
            self.say(format!("{} {w}", if redo { "Redid" } else { "Undid" }));
        }
    }

    fn header(&mut self, ui: &mut Ui, th: &Theme) {
        let board = rack(self.plugin);
        let dense = board && !self.prefs.rack.roomy;
        let y = self.layout.hero.top() / 2.0;
        let name_x = PAD;
        let left = if board {
            let p=ui.painter();
            let c = pos2(PAD+10.,y);
            for (i,h) in [3.,8.,11.,7.,4.].into_iter().enumerate() {
                let k = c + vec2((i as f32-2.)*4.7,0.);
                p.line_segment([k-vec2(0.,h),k+vec2(0.,h)],(3.2,if th.dark {th.field}else{th.text}));
            }
            let r=p.text(c+vec2(17.,0.),Align2::LEFT_CENTER,"Openata",bold(if dense {16.} else {21.}),th.text);
            p.text(pos2(r.right()+8.,y+1.),Align2::LEFT_CENTER,"FX STACK",bold(if dense {10.}else{12.}),th.muted).right()+12.
        } else {
            let g = ui.painter().layout_no_wrap(self.def().name.to_string(), bold(20.0), th.text);
            let w = g.size().x;
            ui.painter().galley(pos2(name_x, y - g.size().y / 2.0), g, th.text);
            name_x + w + 12.0
        };
        let btn = |x: f32, w: f32| Rect::from_center_size(pos2(x + w / 2.0, y), vec2(w, if dense {30.} else if board {40.} else {26.}));

        // Right-hand cluster, laid out from the right edge.
        let mut x = self.layout.size.x - PAD;
        let mut place = |w: f32| {
            x -= w;
            let r = btn(x, w);
            x -= if dense {4.}else{6.};
            r
        };
        if board {
            for (classic, name, width) in [(true,"Classic",54.),(false,"Rack",42.)] {
                let r = place(if dense {width} else {width+15.});
                if button(ui, r, name, name, th, self.prefs.rack.classic==classic, true).clicked() {
                    self.prefs.rack.classic=classic;
                    self.set_moving(false);
                    self.save_prefs();
                }
            }
        }
        let r = place(48.0);
        let size = button(ui, r, "Interface size and theme", &format!("{:.0}%", self.prefs.zoom * 100.0), th, false, true);
        Popup::menu(&size).show(|ui| {
            ui.set_min_width(120.0);
            if board {
                for (roomy,short,title) in [(false,true,"Short   768 × 510   ·   scroll"),(false,false,"Dense   768 × 700"),(true,false,"Roomy   1060 × 884   ·   touch")] {
                    if ui.selectable_label(self.prefs.rack.roomy==roomy && self.prefs.rack.short==short,title).clicked() {
                        self.request_layout(self.prefs.zoom,roomy,short);
                        ui.close();
                    }
                }
                ui.separator();
                let flat_changed = ui.checkbox(&mut self.prefs.rack.flat,"Flat high contrast").changed();
                let motion_changed = ui.checkbox(&mut self.prefs.rack.reduced_motion,"Reduce motion").changed();
                if flat_changed || motion_changed { self.save_prefs(); }
                ui.separator();
            }
            for z in [0.75, 1.0, 1.25, 1.5, 2.0] {
                if ui.selectable_label(self.prefs.zoom == z, format!("{:.0} %", z * 100.0)).clicked() {
                    self.request_layout(z,self.prefs.rack.roomy,self.prefs.rack.short);
                    ui.close();
                }
            }
            ui.separator();
            for (dark, n) in [(false, "Light"), (true, "Dark")] {
                if ui.selectable_label(self.prefs.dark == dark, n).clicked() {
                    self.prefs.dark = dark;
                    self.save_prefs();
                    ui.close();
                }
            }
        });
        let r = place(if dense {44.} else {58.});
        self.agent_button(ui, r, th);
        let (r_redo, r_undo) = (place(if dense {40.} else {46.}), place(if dense {40.} else {46.}));
        if button(ui, r_redo, "Redo", "Redo", th, false, self.shared.can_redo()).clicked() {
            self.undo(true);
        }
        if button(ui, r_undo, "Undo", "Undo", th, false, self.shared.can_undo()).clicked() {
            self.undo(false);
        }
        let r = place(if dense {68.} else {82.});
        // Lit while open; a dot says that something is moving.
        if button(ui, r, "Movement", "Movement", th, self.moving, true).clicked() {
            self.set_moving(!self.moving);
        }
        if !self.moving && !self.shared.movement().is_idle() {
            ui.painter().circle_filled(pos2(r.right() - 6.0, r.top() + 6.0), 2.5, th.text);
        }
        let is_b = self.shared.with_history(|h| h.is_b);
        let r = place(if dense {28.} else {40.});
        if button(ui, r, "Compare sounds A and B", if is_b { "B" } else { "A" }, th, is_b, true).clicked() {
            self.shared.toggle_ab();
            self.say(if is_b { "Now hearing A" } else { "Now hearing B" });
        }
        self.presets(ui, th, Rect::from_min_max(pos2(left, r.top()), pos2(x, r.bottom())));
    }

    fn agent_button(&mut self, ui: &mut Ui, r: Rect, th: &Theme) {
        let a = &self.shared.agent;
        let level = a.access.load(Relaxed);
        let (available, listening) = (a.available.load(Relaxed), a.listening.load(Relaxed));
        let last = a.last.lock().map(|l| l.clone()).unwrap_or(None);
        let recent = last.as_ref().is_some_and(|(t, _)| now_ms().saturating_sub(*t) < 4000);
        let resp = button(ui, r, "Agent access", "Agent", th, level != access::OFF && recent, true);
        // A dot shows the level at a glance: hollow for read only, solid for control.
        let c = pos2(r.right() - 7.0, r.top() + 7.0);
        // Pale while nobody can connect, whatever was chosen.
        let ink = if listening { th.text } else { th.muted };
        match level {
            access::READ => drop(ui.painter().circle_stroke(c, 2.5, Stroke::new(1.5, ink))),
            access::CONTROL => drop(ui.painter().circle_filled(c, 3.0, ink)),
            _ => {}
        }
        Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_width(270.0);
            ui.label(RichText::new("AI agents on this computer").font(bold(13.0)));
            for (k, name, what) in [
                (access::OFF, "Off", "Agents cannot see this device."),
                (access::READ, "Read", "Agents can see settings and measure the sound."),
                (access::CONTROL, "Control", "Agents can also change settings. Every change can be undone."),
            ] {
                if ui.add_enabled(available, egui::RadioButton::new(level == k, RichText::new(name).font(bold(12.5)))).clicked() {
                    self.shared.agent.access.store(k, Relaxed);
                    self.shared.agent.note(format!("access set to {name}"));
                }
                ui.label(RichText::new(what).font(regular(11.5)).color(th.muted));
            }
            let state = match (available, level, listening) {
                (false, ..) => "This version was built without agent access.",
                (_, access::OFF, _) => "",
                (_, _, true) => "Open to agents now.",
                _ => "Not open yet.",
            };
            if !state.is_empty() || last.is_some() {
                ui.separator();
            }
            if !state.is_empty() {
                ui.label(RichText::new(state).font(regular(12.0)));
            }
            if let Some((_, what)) = &last {
                ui.label(RichText::new(format!("Latest: {what}")).font(regular(12.0)));
            }
        });
    }

    fn presets(&mut self, ui: &mut Ui, th: &Theme, r: Rect) {
        let r = Rect::from_min_max(r.min, pos2(r.right().min(r.left() + 270.0), r.bottom()));
        let (w, h) = (if rack(self.plugin) { r.height() } else { 24.0 }, r.height());
        let prev = Rect::from_min_size(r.min, vec2(w, h));
        let next = Rect::from_min_size(pos2(r.right() - w, r.top()), vec2(w, h));
        let mid = Rect::from_min_max(pos2(prev.right() + 4.0, r.top()), pos2(next.left() - 4.0, r.bottom()));
        let def = self.def();
        let all = def.library();
        let current = self.shared.with_history(|h| h.preset.clone());
        let step = |d: i32| {
            let n = all.len() as i32;
            let at = current.as_ref().and_then(|c| all.iter().position(|p| p.name == *c));
            (n > 0).then(|| at.map_or(if d > 0 { 0 } else { n - 1 }, |a| (a as i32 + d).rem_euclid(n)) as usize)
        };
        for (r, id, d) in [(prev, "Previous preset", -1), (next, "Next preset", 1)] {
            let clicked = button(ui, r, id, "", th, false, !all.is_empty()).clicked();
            let (c, s) = (r.center(), d as f32);
            let chevron = vec![c + vec2(-2.0 * s, -4.5), c + vec2(2.5 * s, 0.0), c + vec2(-2.0 * s, 4.5)];
            ui.painter().add(egui::Shape::line(chevron, Stroke::new(1.8, th.text)));
            if clicked && let Some(k) = step(d) {
                self.load_factory(&all[k]);
            }
        }
        let resp = ui.interact(mid, Id::unique("presets"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.painter().rect(mid, 4.0, if resp.hovered() { th.raised_hover } else { th.raised }, Stroke::new(1.0, th.line), egui::StrokeKind::Inside);
        fit_text(ui, mid.center(), current.as_deref().unwrap_or("Choose a preset"), regular(13.0), th.text, mid.width() - 12.0);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Presets"));
        let list = Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_width(520.0);
            ui.add(egui::TextEdit::singleline(&mut self.browse.1).hint_text("Search sounds, uses or moods").desired_width(f32::INFINITY));
            ui.add_space(4.0);
            let mut groups: Vec<&str> = vec![];
            for e in all {
                if groups.last() != Some(&e.group.as_str()) {
                    groups.push(&e.group);
                }
            }
            let words: Vec<String> = self.browse.1.to_lowercase().split_whitespace().map(str::to_string).collect();
            let fits = |text: String| words.iter().all(|w| text.contains(w.as_str()));
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(130.0);
                    ui.set_min_height(320.0);
                    let mut pick = |ui: &mut Ui, g: Option<&str>, name: &str| {
                        if ui.selectable_label(self.browse.0.as_deref() == g, RichText::new(name).font(bold(12.5))).clicked() {
                            self.browse.0 = g.map(str::to_string);
                        }
                    };
                    pick(ui, None, "All");
                    groups.iter().for_each(|g| pick(ui, Some(g), g));
                    pick(ui, Some("Yours"), "Yours");
                });
                let group = self.browse.0.clone();
                egui::ScrollArea::vertical().max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
                    ui.set_width(ui.available_width() - 6.0);
                    let mut last = "";
                    for e in all.iter().filter(|e| group.as_ref().is_none_or(|g| *g == e.group)) {
                        if !words.is_empty() && !fits(format!("{} {} {} {}", e.name, e.group, e.desc, e.tags.join(" ")).to_lowercase()) {
                            continue;
                        }
                        if group.is_none() && last != e.group {
                            last = &e.group;
                            ui.add_space(4.0);
                            ui.label(RichText::new(last).font(bold(12.0)).color(th.muted));
                        }
                        let r = ui.selectable_label(current.as_deref() == Some(&e.name), RichText::new(&e.name).font(bold(13.0)));
                        ui.label(RichText::new(&e.desc).font(regular(11.5)).color(th.muted));
                        // The list stays open, to try one after another.
                        if r.clicked() {
                            self.load_factory(e);
                        }
                    }
                    if group.as_deref().is_none_or(|g| g == "Yours") {
                        let mine = self.mine.take().unwrap_or_else(|| paths::user_presets(def.slug));
                        if mine.is_empty() && group.is_some() {
                            ui.label(RichText::new("Sounds you save appear here.").font(regular(12.5)).color(th.muted));
                        }
                        for (name, path) in mine.iter().filter(|(n, _)| fits(n.to_lowercase())) {
                            if ui.selectable_label(current.as_ref() == Some(name), RichText::new(name).font(regular(13.0))).clicked() {
                                self.load_user(name, path);
                            }
                        }
                        self.mine = Some(mine);
                    }
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.save_name).hint_text("Name this sound").desired_width(210.0));
                if ui.button("Save preset").clicked() {
                    let name = self.save_name.clone();
                    match paths::save_user_preset(def.slug, &name, &def.save(&self.shared)) {
                        Ok(p) => {
                            let saved = p.file_stem().map(|s| s.to_string_lossy().into_owned());
                            self.shared.with_history(|h| h.preset = saved.clone());
                            self.say(format!("Saved {}", saved.unwrap_or_default()));
                            self.save_name.clear();
                            ui.close();
                        }
                        Err(e) => self.say(format!("Not saved: {e}")),
                    }
                }
            });
        });
        if list.is_none() {
            self.mine = None;
        }
    }
    fn load_factory(&mut self, p: &Entry) {
        self.shared.apply_sound(&p.name, &p.sound, Some(&p.name));
        self.say(format!("{}: {}", p.name, p.desc));
    }
    fn load_user(&mut self, name: &str, path: &std::path::Path) {
        let read = std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|t| ct_core::serde_json::from_str(&t).map_err(|e| e.to_string()))
            .and_then(|v| self.def().load_sound(&v));
        match read {
            Ok(s) => {
                self.shared.apply_sound(name, &s, Some(name));
                self.say(format!("Loaded {name}"));
            }
            Err(e) => self.say(format!("Could not load {name}: {e}")),
        }
    }

    /// One line that explains whatever is under the pointer.
    fn footer(&mut self, ui: &mut Ui, th: &Theme) {
        let y = self.layout.size.y - if rack(self.plugin){13.}else{FOOT / 2.0};
        let def = self.def();
        let recent = self.message.as_ref().filter(|(t, _)| now_ms().saturating_sub(*t) < 3500).map(|(_, m)| m.clone());
        let (head, text) = match (self.ctl.hover, recent) {
            (Some(i), _) => {
                let p=&def.params[i];
                let s=p.host.and_then(|h| h.targets.get(self.shared.mode())).copied().flatten().map_or(p,|(t,_)|t);
                (s.name.to_string(),s.desc.to_string())
            },
            (None, Some(m)) => (String::new(), m),
            _ => (String::new(), def.tagline.to_string()),
        };
        let p = ui.painter();
        let mut x = PAD;
        if !head.is_empty() {
            x = p.text(pos2(x, y), Align2::LEFT_CENTER, head, bold(12.5), th.text).right() + 8.0;
        }
        let show_clock = !rack(self.plugin) || self.moving || self.prefs.rack.classic;
        let right = if show_clock {202.} else {0.};
        let mut job = egui::text::LayoutJob::simple(text, regular(12.5), th.muted, self.layout.size.x - x - PAD - right);
        job.wrap.max_rows = 1;
        job.wrap.overflow_character = Some('…');
        let g = p.layout_job(job);
        p.galley(pos2(x, y - g.size().y / 2.0), g, th.muted);
        let clock = Rect::from_center_size(pos2(self.layout.size.x - PAD - 96., y), vec2(192., 24.));
        if show_clock {crate::clock::show(ui, clock, &self.shared, th);}
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        self.shared.watching.store(false, Relaxed);
    }
}
