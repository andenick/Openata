//! The window, in the look of the plugins: neutral ground, and colour only where a plugin's family
//! has something to say.

use crate::catalog::{self, Item, YOURS, by_hand};
use crate::computer::Computer;
use crate::doctor::{Doctor, Finding, Level, Repair, THREE_STEPS, sources};
use crate::drag;
use crate::library::{ADMIN, Format, Maker, NOT_ABLETON, SHELF, TOP, UNTESTED, UNTESTED_WHY, WAIT, places_of};
use crate::pictures::{Cut, Pictures};
use crate::rack::Frames;
use crate::shelf::inside;
use crate::store::{self, Favourites, Settings};
use crate::widgets::*;
use ct_core::{Family, Kind};
use ct_ui::controls::{button, fit_text};
use ct_ui::theme::{self, PAPER, bold, family_colour, mono, regular};
use ct_ui::{Align2, Color32, Rect, Theme, Vec2, pos2, vec2};
use egui::{CursorIcon, Id, Sense, Stroke, StrokeKind, Ui, WidgetInfo};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

pub const SIZE: [f32; 2] = [1180.0, 780.0];
pub const SMALLEST: [f32; 2] = [980.0, 620.0];
const HEAD: f32 = 52.0;
const FOOT: f32 = 30.0;
const LEFT: f32 = 196.0;
const RIGHT: f32 = 344.0;
const GAP: f32 = 14.0;
/// Width by height of a plugin's colour field.
const FIELD: f32 = 768.0 / 236.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Plugins,
    Sounds,
    Kits,
    Favourites,
    SetUp,
}
const VIEWS: [(View, &str); 5] = [(View::Plugins, "Plugins"), (View::Sounds, "Sounds"), (View::Kits, "Kits"), (View::Favourites, "Favourites"), (View::SetUp, "Set up")];

/// What the left column narrows the list to.
#[derive(Clone, Default, PartialEq)]
struct Filter {
    kind: Option<Kind>,
    family: Option<Family>,
    plugin: Option<&'static str>,
    group: Option<String>,
    tag: Option<String>,
    /// Among search results: only plugins, sounds or kits.
    sort: Option<&'static str>,
}

pub struct App {
    settings: Settings,
    pc: Computer,
    maker: Maker,
    favourites: Favourites,
    pictures: Pictures,
    th: Theme,
    pub view: View,
    pub query: String,
    filter: Filter,
    own: Vec<Item>,
    /// Everything that fits the view and the search, and what of it the left column lets through.
    pool: Vec<Item>,
    hits: Vec<Item>,
    /// Tags to offer above the list.
    tags: Vec<String>,
    /// What the three were made for.
    made_for: Option<(View, String, Filter)>,
    pub chosen: Option<Item>,
    /// Places of our Racks in the User Library.
    placed: BTreeSet<String>,
    findings: Vec<Finding>,
    looking: Option<Receiver<Vec<Finding>>>,
    /// Something that takes longer, done in another thread.
    work: Option<(String, Receiver<Result<String, String>>)>,
    message: Option<(Instant, bool, String)>,
    /// A copy of ours that waits for a second click before it is deleted.
    sure: Option<Repair>,
    why: bool,
    fine: bool,
    library_text: String,
    dragging: Option<Vec<PathBuf>>,
    /// The system swallowed the release of the mouse button at the end of a drag.
    release: bool,
    to_top: bool,
    /// Bring the chosen item into view.
    follow: bool,
    /// Names and values of the first knobs of the sound on the right.
    shown: Option<(String, Vec<(String, String)>)>,
}

/// Neutral colours: those of the families belong to the plugins.
fn plain(dark: bool) -> Theme {
    let field = if dark { PAPER } else { Color32::from_rgb(0xB9, 0xC6, 0xC1) };
    Theme { field, field_lo: theme::mix(field, theme::INK, 0.25), ..Theme::new(Family::Utility, dark) }
}
fn dress(ctx: &egui::Context, th: &Theme) {
    theme::apply_style(ctx, th);
    ctx.all_styles_mut(|s| {
        use egui::TextStyle::*;
        s.text_styles = [(Small, regular(12.0)), (Body, regular(13.0)), (Button, regular(13.0)), (Heading, bold(18.0)), (Monospace, mono(12.0))].into();
        s.interaction.selectable_labels = false;
        s.spacing.item_spacing = vec2(6.0, 6.0);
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
fn sort_of(i: &Item) -> &'static str {
    match i {
        Item::Plugin(_) => "Plugins",
        Item::Preset(..) | Item::Own(..) => "Sounds",
        Item::Kit(_) | Item::Track(..) => "Kits",
    }
}

impl App {
    pub fn new(ctx: &egui::Context, settings: Settings) -> Self {
        theme::install(ctx);
        let th = plain(settings.dark);
        dress(ctx, &th);
        let pc = settings.computer();
        let mut a = Self {
            maker: settings.maker(),
            settings,
            pc,
            favourites: Favourites::load(),
            pictures: Pictures::new(ctx),
            th,
            view: View::Plugins,
            query: String::new(),
            filter: Filter::default(),
            own: catalog::own(),
            pool: vec![],
            hits: vec![],
            tags: vec![],
            made_for: None,
            chosen: catalog::factory().first().cloned(),
            placed: BTreeSet::new(),
            findings: vec![],
            looking: None,
            work: None,
            message: None,
            sure: None,
            why: false,
            fine: false,
            library_text: String::new(),
            dragging: None,
            release: false,
            to_top: false,
            follow: false,
            shown: None,
        };
        a.look(ctx);
        a
    }

    // ------------------------------------------------------------------------ doing things

    fn say(&mut self, r: Result<String, String>) {
        let (good, text) = match r {
            Ok(t) => (true, t),
            Err(e) => (false, e),
        };
        self.message = Some((Instant::now(), good, text));
    }
    /// Examines the installation again, in another thread.
    fn look(&mut self, ctx: &egui::Context) {
        self.pc = self.settings.computer();
        self.own = catalog::own();
        self.made_for = None;
        self.placed = self.pc.library().map(|l| SHELF.read(&l).0.into_keys().collect()).unwrap_or_default();
        self.library_text = self.pc.library().map(|l| l.display().to_string()).unwrap_or_default();
        let (send, got) = channel();
        let (pc, maker, ctx) = (self.pc.clone(), self.maker.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = send.send(Doctor::new(&pc, sources(), &maker).examine());
            ctx.request_repaint();
        });
        self.looking = Some(got);
    }
    fn start(&mut self, ctx: &egui::Context, what: &str, f: impl FnOnce() -> Result<String, String> + Send + 'static) {
        if self.work.is_some() {
            return;
        }
        let (send, got) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(Err("that did not work, because of a fault in this program. Please report it".into()));
            let _ = send.send(r);
            ctx.request_repaint();
        });
        self.work = Some((what.into(), got));
    }
    fn add(&mut self, ctx: &egui::Context, items: Vec<Item>) {
        let (maker, library) = (self.maker.clone(), self.pc.library());
        self.start(ctx, "Writing Racks", move || {
            let d = maker.install(&library?, &items, false)?;
            let n = d.new + d.updated;
            let what = if n == 0 { "Already there and up to date.".into() } else { format!("Added {n} {} to your User Library.", if n == 1 { "file" } else { "files" }) };
            Ok(format!("{what} {WAIT}{}", d.kept.iter().map(|k| format!(" {k}")).collect::<String>()))
        });
    }
    /// Racks as loose files, for dragging or looking at.
    fn loose(&mut self, i: &Item) -> Result<Vec<PathBuf>, String> {
        let mut v = self.maker.export(&store::dragged(), std::slice::from_ref(i), Format::Adg, false, true)?;
        v.retain(|p| p.extension().is_some_and(|e| e == "adg"));
        Ok(v)
    }
    fn drag_out(&mut self, i: &Item) {
        match self.loose(i) {
            Ok(v) => self.dragging = Some(v),
            Err(e) => self.say(Err(e)),
        }
    }
    fn show_file(&mut self, i: &Item) {
        let there = self.pc.library().ok().map(|l| inside(&l, &places_of(i)[0])).filter(|p| p.is_file());
        let r = there.map_or_else(|| self.loose(i).map(|v| v[0].clone()), Ok).and_then(|p| drag::show(&p).map(|_| p));
        self.say(r.map(|p| format!("{}", p.display())));
    }
    fn star(&mut self, key: &str) {
        let on = !self.favourites.has(key);
        if let Err(e) = self.favourites.set(key, on) {
            self.say(Err(e));
        }
        self.made_for = None;
    }
    fn placed(&self, i: &Item) -> bool {
        places_of(i).iter().all(|p| self.placed.contains(p))
    }
    fn go(&mut self, view: View, filter: Filter) {
        self.view = view;
        self.filter = filter;
        self.query.clear();
        self.to_top = true;
    }
    /// Opens the window at a place, for people who start it from a script and for AI agents.
    pub fn open(&mut self, page: Option<View>, item: Option<Item>, search: &str) {
        let of = |i: &Item| match i {
            Item::Plugin(_) => View::Plugins,
            Item::Preset(..) | Item::Own(..) => View::Sounds,
            Item::Kit(_) | Item::Track(..) => View::Kits,
        };
        self.go(page.or(item.as_ref().map(of)).unwrap_or(self.view), Filter::default());
        self.query = search.into();
        if item.is_some() {
            self.chosen = item;
            self.follow = true;
        }
    }
    fn save(&mut self) {
        if let Err(e) = self.settings.save() {
            self.say(Err(e));
        }
    }
    /// What finished in other threads.
    fn news(&mut self, ctx: &egui::Context) {
        if let Some(f) = self.looking.as_ref().and_then(|r| r.try_recv().ok()) {
            self.findings = f;
            self.looking = None;
        }
        if let Some(r) = self.work.as_ref().and_then(|(_, r)| r.try_recv().ok()) {
            self.work = None;
            self.say(r);
            self.look(ctx);
        }
        // Somebody who comes back from Live may have saved a sound there.
        if ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(true)))) {
            self.own = catalog::own();
            self.made_for = None;
        }
        if self.message.as_ref().is_some_and(|m| m.0.elapsed() > Duration::from_secs(if m.1 { 12 } else { 25 })) {
            self.message = None;
        }
        if self.message.is_some() {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }
    /// For pictures: whether everything that was started has arrived.
    pub fn settled(&self) -> bool {
        self.looking.is_none() && self.work.is_none() && self.pictures.waiting() == 0
    }

    // ------------------------------------------------------------------------ the list

    fn searching(&self) -> bool {
        !self.query.trim().is_empty() && self.view != View::SetUp
    }
    fn fill(&self) -> Vec<Item> {
        let everything = || catalog::factory().iter().cloned().chain(self.own.iter().cloned());
        let mine = || self.favourites.0.iter().rev().filter_map(|k| everything().find(|i| i.key() == *k)).collect::<Vec<_>>();
        match (self.view, self.searching()) {
            (View::Favourites, true) => catalog::search(mine(), &self.query),
            (_, true) => catalog::search(everything().collect(), &self.query),
            (View::Plugins, _) => everything().filter(|i| matches!(i, Item::Plugin(_))).collect(),
            (View::Sounds, _) => everything().filter(|i| sort_of(i) == "Sounds").collect(),
            (View::Kits, _) => everything().filter(|i| matches!(i, Item::Kit(_))).collect(),
            (View::Favourites, _) => mine(),
            (View::SetUp, _) => vec![],
        }
    }
    fn fits(i: &Item, f: &Filter) -> bool {
        let p = i.plugin();
        let one = !matches!(i, Item::Kit(_) | Item::Track(..));
        f.kind.is_none_or(|k| one && p.is_some_and(|p| p.def.kind == k))
            && f.family.is_none_or(|k| one && i.family() == k)
            && f.plugin.is_none_or(|s| one && p.is_some_and(|p| p.def.slug == s))
            && f.group.as_ref().is_none_or(|g| i.group() == g)
            && f.tag.as_ref().is_none_or(|t| i.tags().contains(t))
            && f.sort.is_none_or(|s| sort_of(i) == s)
    }
    fn list(&mut self) {
        let now = (self.view, self.query.clone(), self.filter.clone());
        if self.made_for.as_ref() == Some(&now) {
            return;
        }
        if self.made_for.as_ref().is_none_or(|m| m.0 != now.0 || m.1 != now.1) {
            self.to_top |= self.made_for.is_some();
            self.pool = self.fill();
        }
        self.hits = self.pool.iter().filter(|i| Self::fits(i, &self.filter)).cloned().collect();
        self.tags = if self.view == View::Plugins && !self.searching() { vec![] } else { common_tags(&self.hits, self.filter.tag.as_deref(), 9) };
        self.made_for = Some(now);
        // The right column shows one of these, unless the window was opened for something else.
        if !self.follow && !self.hits.is_empty() && !self.hits.iter().any(|i| self.is_chosen(i)) {
            self.chosen = Some(self.hits[0].clone());
        }
    }

    // ------------------------------------------------------------------------ drawing

    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.news(&ctx);
        self.list();
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0.0, self.th.ground);
        let head = Rect::from_min_max(full.min, pos2(full.right(), full.top() + HEAD));
        let foot = Rect::from_min_max(pos2(full.left(), full.bottom() - FOOT), full.max);
        self.header(ui, head);
        let body = Rect::from_min_max(pos2(full.left() + GAP, head.bottom() + 6.0), pos2(full.right() - GAP, foot.top() - 6.0));
        if self.view == View::SetUp {
            self.set_up(ui, body);
        } else {
            let left = Rect::from_min_max(body.min, pos2(body.left() + LEFT, body.bottom()));
            let right = Rect::from_min_max(pos2(body.right() - RIGHT, body.top()), body.max);
            let middle = Rect::from_min_max(pos2(left.right() + GAP, body.top()), pos2(right.left() - GAP, body.bottom()));
            ui.scope_builder(egui::UiBuilder::new().max_rect(left).id_salt("left"), |ui| self.narrow(ui));
            ui.scope_builder(egui::UiBuilder::new().max_rect(middle).id_salt("middle"), |ui| self.middle(ui));
            ui.scope_builder(egui::UiBuilder::new().max_rect(right).id_salt("right"), |ui| self.detail(ui));
            self.keys(&ctx);
        }
        self.footer(ui, foot);
        // A choice shows its effect in the next frame.
        if self.made_for.as_ref().is_none_or(|m| m.0 != self.view || m.1 != self.query || m.2 != self.filter) {
            ctx.request_repaint();
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let step = ctx.input(|i| i.key_pressed(egui::Key::ArrowDown) as i32 - i.key_pressed(egui::Key::ArrowUp) as i32);
        if step != 0 && !self.hits.is_empty() {
            let key = self.chosen.as_ref().map(Item::key);
            let at = self.hits.iter().position(|i| Some(i.key()) == key).map_or(0, |k| (k as i32 + step).clamp(0, self.hits.len() as i32 - 1));
            self.chosen = Some(self.hits[at as usize].clone());
            self.follow = true;
        }
    }

    fn header(&mut self, ui: &mut Ui, r: Rect) {
        let th = self.th;
        let y = r.center().y;
        let mut x = line(ui.painter(), pos2(r.left() + GAP + 2.0, y), "Common Tone", bold(20.0), th.text, 300.0) + 20.0;
        let open = self.findings.iter().filter(|f| f.level == Level::Problem).count();
        for (v, name) in VIEWS {
            let w = ui.painter().layout_no_wrap(name.into(), regular(13.5), th.text).size().x + 24.0;
            let b = Rect::from_min_size(pos2(x, y - 14.0), vec2(w, 28.0));
            if button(ui, b, name, name, &th, self.view == v && !self.searching(), true).clicked() {
                self.go(v, Filter::default());
            }
            if v == View::SetUp && open > 0 {
                let c = b.right_top() + vec2(-2.0, 2.0);
                ui.painter().circle(c, 8.0, family_colour(Family::Dynamics), Stroke::new(1.5, th.ground));
                ui.painter().text(c, Align2::CENTER_CENTER, open.to_string(), bold(11.0), th.ink);
            }
            x += w + 6.0;
        }
        let shade = Rect::from_min_size(pos2(r.right() - GAP - 58.0, y - 14.0), vec2(58.0, 28.0));
        if button(ui, shade, "Light or dark", if th.dark { "Light" } else { "Dark" }, &th, false, true).clicked() {
            self.settings.dark = !th.dark;
            self.th = plain(self.settings.dark);
            dress(ui.ctx(), &self.th);
            self.save();
        }
        let field = Rect::from_min_max(pos2((x + 14.0).max(shade.left() - 330.0), y - 14.0), pos2(shade.left() - 10.0, y + 14.0));
        if self.view != View::SetUp {
            let edit = egui::TextEdit::singleline(&mut self.query).id(Id::unique("search")).hint_text("Search plugins, sounds and kits").font(regular(14.0)).margin(vec2(9.0, 5.0));
            let e = ui.put(field, edit);
            e.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, "Search"));
            if e.changed() {
                // A search is over everything, whatever was chosen before.
                self.filter = Filter::default();
            }
            if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F)) {
                e.request_focus();
            }
            if self.searching() {
                let c = pos2(field.right() - 15.0, y);
                let x = ui.interact(Rect::from_center_size(c, Vec2::splat(24.0)), Id::unique("clear"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
                for s in [1.0, -1.0] {
                    ui.painter().line_segment([c + vec2(-4.0, -4.0 * s), c + vec2(4.0, 4.0 * s)], Stroke::new(1.6, th.text));
                }
                x.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, "Clear the search"));
                if x.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.query.clear();
                    self.filter = Filter::default();
                }
            }
        }
    }

    fn footer(&mut self, ui: &mut Ui, r: Rect) {
        let th = self.th;
        ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, th.line));
        let right = ui.painter().text(pos2(r.right() - GAP, r.center().y), Align2::RIGHT_CENTER, concat!("Loader ", env!("CARGO_PKG_VERSION")), regular(12.0), th.muted);
        let at = pos2(r.left() + GAP + 2.0, r.center().y);
        let width = right.left() - at.x - 16.0;
        match (&self.work, &self.message) {
            (Some((what, _)), _) => _ = line(ui.painter(), at, &format!("{what} ..."), bold(13.0), th.text, width),
            (_, Some((_, good, text))) => {
                let mut x = at.x;
                if !good {
                    let b = Rect::from_min_size(pos2(x, r.center().y - 9.0), vec2(74.0, 18.0));
                    ui.painter().rect_filled(b, 3.0, family_colour(Family::Dynamics));
                    ui.painter().text(b.center(), Align2::CENTER_CENTER, "Not done", bold(12.0), th.ink);
                    x = b.right() + 8.0;
                }
                line(ui.painter(), pos2(x, at.y), text, regular(13.0), th.text, width - (x - at.x));
                // The whole sentence, however long.
                ui.interact(r, Id::unique("message"), Sense::hover()).on_hover_text(text.as_str());
            }
            _ => {
                let kits = ct_kits::all().len();
                let sounds = catalog::factory().iter().filter(|i| matches!(i, Item::Preset(..))).count();
                line(ui.painter(), at, &format!("{} plugins, {sounds} sounds and {kits} kits. Nothing goes online.", ct_registry::all().len()), regular(12.5), th.muted, width);
            }
        }
    }

    /// The left column.
    fn narrow(&mut self, ui: &mut Ui) {
        let th = self.th;
        let base = std::mem::take(&mut self.pool);
        // How many there would be with another choice in one place and the same in all others.
        let count = |f: Filter| base.iter().filter(|i| Self::fits(i, &f)).count();
        let now = self.filter.clone();
        let mut next = now.clone();
        egui::ScrollArea::vertical().id_salt("narrow").auto_shrink(false).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded).show(ui, |ui| {
            ui.set_width(LEFT - 10.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            if self.searching() || self.view == View::Favourites {
                para(ui, if self.searching() { "Found" } else { "Favourites" }, bold(13.0), th.muted);
                ui.add_space(3.0);
                for s in [None, Some("Plugins"), Some("Sounds"), Some("Kits")] {
                    let n = count(Filter { sort: s, ..now.clone() });
                    if choice(ui, ("sort", s.unwrap_or("All")), s.unwrap_or("Everything"), n, None, now.sort == s, &th) {
                        next.sort = s;
                    }
                }
            }
            if self.view != View::Kits || self.searching() {
                if self.searching() || self.view == View::Favourites {
                    heading(ui, "Kind", &th);
                } else {
                    para(ui, "Kind", bold(13.0), th.muted);
                    ui.add_space(3.0);
                }
                for (k, name) in [(None, "All"), (Some(Kind::Instrument), "Instruments"), (Some(Kind::Effect), "Effects")] {
                    if choice(ui, ("kind", name), name, count(Filter { kind: k, family: None, ..now.clone() }), None, now.kind == k, &th) {
                        next.kind = k;
                        next.family = None;
                    }
                }
                heading(ui, "Family", &th);
                for f in Family::ALL {
                    let n = count(Filter { family: Some(f), ..now.clone() });
                    if n > 0 || now.family == Some(f) {
                        let lit = now.family == Some(f);
                        if choice(ui, ("family", f.name()), f.name(), n, Some(family_colour(f)), lit, &th) {
                            next.family = (!lit).then_some(f);
                        }
                    }
                }
            }
            if self.view == View::Sounds || self.view == View::Kits || self.searching() {
                if self.view == View::Kits && !self.searching() {
                    para(ui, "Collection", bold(13.0), th.muted);
                    ui.add_space(3.0);
                } else {
                    heading(ui, "Collection", &th);
                }
                let mut groups: BTreeMap<&str, usize> = BTreeMap::new();
                let open = Filter { group: None, ..now.clone() };
                for i in base.iter().filter(|i| !matches!(i, Item::Plugin(_)) && Self::fits(i, &open)) {
                    *groups.entry(i.group()).or_default() += 1;
                }
                let mut rows: Vec<(&str, usize)> = groups.into_iter().collect();
                // The largest first, but kits in their own order, and one's own sounds before all.
                rows.sort_by_key(|(g, n)| (*g != YOURS, ct_kits::GROUPS.iter().position(|k| k == g).unwrap_or(99), std::cmp::Reverse(*n)));
                for (g, n) in rows {
                    let lit = now.group.as_deref() == Some(g);
                    if choice(ui, ("group", g), g, n, None, lit, &th) {
                        next.group = (!lit).then(|| g.to_string());
                    }
                }
            }
        });
        self.pool = base;
        if next != now {
            self.filter = next;
            self.to_top = true;
        }
    }

    fn middle(&mut self, ui: &mut Ui) {
        self.above(ui);
        if self.hits.is_empty() {
            let th = self.th;
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.set_width(340.0);
                let (a, b) = if self.view == View::Favourites && !self.searching() {
                    ("No favourites yet", "Click the star of a plugin, a sound or a kit, and it appears here.")
                } else {
                    ("Nothing fits", "Try fewer words, or words for a mood, a use or an instrument, such as \"warm pad\".")
                };
                para(ui, a, bold(17.0), th.text);
                para(ui, b, regular(13.5), th.muted);
            });
            return;
        }
        let mut area = egui::ScrollArea::vertical().id_salt(("list", self.view as u8, self.searching())).auto_shrink(false);
        if std::mem::take(&mut self.to_top) {
            area = area.vertical_scroll_offset(0.0);
        }
        let hits = std::mem::take(&mut self.hits);
        let follow = std::mem::take(&mut self.follow).then(|| hits.iter().position(|i| self.is_chosen(i))).flatten();
        let seen = ui.available_height();
        // Puts the chosen one in the middle, if it has to be seen.
        let place = |area: egui::ScrollArea, in_row: usize, h: f32| match follow {
            Some(k) => area.vertical_scroll_offset(((k / in_row) as f32 * h - (seen - h) / 2.0).max(0.0)),
            None => area,
        };
        let plugins = self.view == View::Plugins && !self.searching();
        let kits = self.view == View::Kits && !self.searching();
        ui.spacing_mut().item_spacing.y = 0.0;
        if plugins {
            let columns = ((ui.available_width() + 2.0) / 290.0).floor().max(1.0) as usize;
            let w = ((ui.available_width() - 12.0 - (columns - 1) as f32 * 12.0) / columns as f32).floor();
            let h = (w / FIELD + 56.0).floor();
            place(area, columns, h + 12.0).show_rows(ui, h + 12.0, hits.len().div_ceil(columns), |ui, rows| {
                for row in rows {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h + 12.0), Sense::hover());
                    for (k, i) in hits.iter().skip(row * columns).take(columns).enumerate() {
                        self.card(ui, Rect::from_min_size(r.min + vec2(k as f32 * (w + 12.0), 0.0), vec2(w, h)), i);
                    }
                }
            });
        } else {
            let h = if kits { 92.0 } else { 52.0 };
            place(area, 1, h).show_rows(ui, h, hits.len(), |ui, rows| {
                for k in rows {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 12.0, h), Sense::hover());
                    if kits { self.kit_card(ui, r, &hits[k]) } else { self.row(ui, r, &hits[k]) }
                }
            });
        }
        self.hits = hits;
    }

    /// What is chosen, and tags to choose from, above the list.
    fn above(&mut self, ui: &mut Ui) {
        let th = self.th;
        let mut next = self.filter.clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            let n = self.hits.len();
            let what = match (self.view, self.searching(), n) {
                (_, true, 1) => "1 result".into(),
                (_, true, _) => format!("{n} results"),
                (View::Plugins, _, 1) => "1 plugin".into(),
                (View::Plugins, ..) => format!("{n} plugins"),
                (View::Sounds, _, 1) => "1 sound".into(),
                (View::Sounds, ..) => format!("{n} sounds"),
                (View::Kits, _, 1) => "1 kit".into(),
                (View::Kits, ..) => format!("{n} kits"),
                _ => format!("{n}"),
            };
            let g = ui.painter().layout_no_wrap(what.clone(), bold(15.0), th.text);
            let (r, _) = ui.allocate_exact_size(vec2(g.size().x + 8.0, 24.0), Sense::hover());
            ui.painter().galley(r.left_center() - vec2(0.0, g.size().y / 2.0), g, th.text);
            if let Some(p) = next.plugin.and_then(ct_registry::find)
                && chip(ui, ("only", "plugin"), &format!("{}  x", p.def.name), &th, true).on_hover_text("Show all plugins again").clicked()
            {
                next.plugin = None;
            }
            if let Some(t) = next.tag.clone()
                && chip(ui, ("only", "tag"), &format!("{t}  x"), &th, true).on_hover_text("Show all tags again").clicked()
            {
                next.tag = None;
            }
            for t in &self.tags {
                if chip(ui, ("tags", t), t, &th, false).clicked() {
                    next.tag = Some(t.clone());
                }
            }
        });
        ui.add_space(6.0);
        if next != self.filter {
            self.filter = next;
            self.to_top = true;
        }
    }

    fn frame_of(&self, ui: &Ui, r: Rect, lit: bool, hot: bool) {
        let th = &self.th;
        ui.painter().rect_filled(r, 5.0, if hot { th.raised_hover } else { th.raised });
        ui.painter().rect_stroke(r, 5.0, if lit { Stroke::new(2.5, th.text) } else { Stroke::new(1.0, th.line) }, StrokeKind::Inside);
    }
    fn is_chosen(&self, i: &Item) -> bool {
        self.chosen.as_ref().is_some_and(|c| c.key() == i.key())
    }
    /// Colour field with the plugin's own picture on it.
    fn picture(&mut self, ui: &Ui, r: Rect, i: &Item, round: egui::CornerRadius) {
        ui.painter().rect_filled(r, round, family_colour(i.family()));
        let Some(p) = i.plugin() else { return };
        let sound = || (i.racks().ok().and_then(|v| Some(v.first()?.chain.first()?.sound.clone())).unwrap_or(ct_core::Sound { knobs: vec![], movement: Default::default() }), Some(i.name().to_string()));
        if let Some(t) = self.pictures.get(ui.ctx(), &i.key(), p, sound, self.th.dark, Cut::Field) {
            egui::Image::new(&t).corner_radius(round).paint_at(ui, r);
        }
    }

    fn card(&mut self, ui: &mut Ui, r: Rect, i: &Item) {
        let th = self.th;
        let resp = ui.interact(r, Id::unique(("card", i.key())), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = self.is_chosen(i);
        self.frame_of(ui, r, false, resp.hovered() || resp.has_focus());
        let top = Rect::from_min_size(r.min + vec2(1.0, 1.0), vec2(r.width() - 2.0, r.width() / FIELD));
        self.picture(ui, top, i, egui::CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 });
        let y = top.bottom();
        let end = line(ui.painter(), pos2(r.left() + 11.0, y + 18.0), i.name(), bold(16.0), th.text, r.width() - 90.0);
        line(ui.painter(), pos2(end + 8.0, y + 18.5), i.group(), regular(12.5), th.muted, r.right() - end - 50.0);
        line(ui.painter(), pos2(r.left() + 11.0, y + 39.0), i.desc(), regular(12.5), th.muted, r.width() - 22.0);
        if lit {
            ui.painter().rect_stroke(r, 5.0, Stroke::new(2.5, th.text), StrokeKind::Inside);
        }
        resp.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, lit, format!("{}: {}", i.name(), i.desc())));
        if star(ui, pos2(r.right() - 20.0, y + 18.0), &i.key(), self.favourites.has(&i.key()), th.text) {
            self.star(&i.key());
        } else if resp.clicked() {
            self.chosen = Some(i.clone());
        }
    }

    fn row(&mut self, ui: &mut Ui, r: Rect, i: &Item) {
        let th = self.th;
        let r = Rect::from_min_max(r.min, r.max - vec2(0.0, 5.0));
        let resp = ui.interact(r, Id::unique(("row", i.key())), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = self.is_chosen(i);
        self.frame_of(ui, r, false, resp.hovered() || resp.has_focus());
        let colour = Rect::from_min_size(r.min + vec2(1.0, 1.0), vec2(9.0, r.height() - 2.0));
        ui.painter().rect_filled(colour, egui::CornerRadius { nw: 4, ne: 0, sw: 4, se: 0 }, family_colour(i.family()));
        if lit {
            ui.painter().rect_stroke(r, 5.0, Stroke::new(2.5, th.text), StrokeKind::Inside);
        }
        let x = r.left() + 20.0;
        let width = r.width() - 80.0;
        let end = line(ui.painter(), pos2(x, r.top() + 15.0), i.name(), bold(14.5), th.text, width * 0.6);
        let from = match i {
            Item::Plugin(p) => format!("Plugin, {}", p.def.family.name()),
            Item::Kit(k) => format!("Kit, {}, {} BPM", k.group, k.bpm),
            Item::Track(k, _) => format!("Track of {}", k.name),
            _ => format!("{}, {}", i.plugin().map_or("", |p| p.def.name), i.group()),
        };
        line(ui.painter(), pos2(end + 9.0, r.top() + 15.5), &from, regular(12.5), th.muted, x + width - end - 9.0);
        line(ui.painter(), pos2(x, r.top() + 33.0), i.desc(), regular(12.5), th.muted, width);
        if self.placed(i) {
            tick(ui.painter(), pos2(r.right() - 46.0, r.center().y), th.text);
        }
        resp.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, lit, format!("{}, {from}: {}", i.name(), i.desc())));
        if star(ui, pos2(r.right() - 20.0, r.center().y), &i.key(), self.favourites.has(&i.key()), th.text) {
            self.star(&i.key());
        } else if resp.drag_started() && drag::CAN {
            self.chosen = Some(i.clone());
            self.drag_out(i);
        } else if resp.clicked() {
            self.chosen = Some(i.clone());
        }
    }

    /// A kit as a strip of its tracks, each in the colour of its first plugin.
    fn kit_card(&mut self, ui: &mut Ui, r: Rect, i: &Item) {
        let Item::Kit(k) = i else { return };
        let th = self.th;
        let r = Rect::from_min_max(r.min, r.max - vec2(0.0, 10.0));
        let resp = ui.interact(r, Id::unique(("kit", &k.name)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = self.is_chosen(i);
        self.frame_of(ui, r, false, resp.hovered() || resp.has_focus());
        let strip = Rect::from_min_size(r.min + vec2(1.0, 1.0), vec2(r.width() - 2.0, 28.0));
        let w = strip.width() / k.tracks.len() as f32;
        for (n, t) in k.tracks.iter().enumerate() {
            let c = family_colour(Item::Track(k, n).family());
            let b = Rect::from_min_size(strip.min + vec2(n as f32 * w, 0.0), vec2(w, strip.height()));
            let round = egui::CornerRadius { nw: if n == 0 { 4 } else { 0 }, ne: if n + 1 == k.tracks.len() { 4 } else { 0 }, sw: 0, se: 0 };
            ui.painter().rect_filled(b, round, c);
            if n > 0 {
                ui.painter().vline(b.left(), b.y_range(), Stroke::new(1.5, th.raised));
            }
            fit_text(ui, b.center(), &t.track, bold(12.5), th.ink, w - 10.0);
        }
        if lit {
            ui.painter().rect_stroke(r, 5.0, Stroke::new(2.5, th.text), StrokeKind::Inside);
        }
        let y = strip.bottom();
        let end = line(ui.painter(), pos2(r.left() + 11.0, y + 17.0), &k.name, bold(15.5), th.text, r.width() * 0.6);
        line(ui.painter(), pos2(end + 9.0, y + 17.5), &format!("{}, {} BPM", k.group, k.bpm), regular(12.5), th.muted, r.right() - end - 60.0);
        line(ui.painter(), pos2(r.left() + 11.0, y + 37.0), &k.desc, regular(12.5), th.muted, r.width() - 70.0);
        if self.placed(i) {
            tick(ui.painter(), pos2(r.right() - 46.0, y + 26.0), th.text);
        }
        resp.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, lit, format!("Kit {}: {}", k.name, k.desc)));
        if star(ui, pos2(r.right() - 20.0, y + 26.0), &i.key(), self.favourites.has(&i.key()), th.text) {
            self.star(&i.key());
        } else if resp.clicked() {
            self.chosen = Some(i.clone());
        }
    }

    /// The right column: one thing in full, and what can be done with it.
    fn detail(&mut self, ui: &mut Ui) {
        let Some(i) = self.chosen.clone() else { return };
        let th = self.th;
        let r = ui.max_rect();
        ui.painter().rect(r, 5.0, th.raised, Stroke::new(1.0, th.line), StrokeKind::Inside);
        // The same surface as the panel, so that buttons need an edge of their own.
        let on = Theme { raised: th.ground, ..th };
        let round = egui::CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 };
        let top = Rect::from_min_size(r.min + vec2(1.0, 1.0), vec2(r.width() - 2.0, (r.width() - 2.0) / FIELD));
        self.picture(ui, top, &i, round);
        let rest = Rect::from_min_max(pos2(r.left() + 14.0, top.bottom() + 10.0), r.max - vec2(8.0, 8.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(rest).id_salt("detail"), |ui| {
            egui::ScrollArea::vertical().id_salt(("detail", i.key())).auto_shrink(false).show(ui, |ui| {
                ui.set_width(rest.width() - 10.0);
                self.about(ui, &i, &on);
                self.actions(ui, &i, &on);
                self.untested(ui, &on);
                match &i {
                    Item::Kit(k) => self.tracks(ui, k, &on),
                    Item::Plugin(p) => {
                        heading(ui, "How to use it", &on);
                        para(ui, p.def.guide, regular(13.0), on.text);
                    }
                    _ => self.knobs(ui, &i, &on),
                }
                ui.add_space(8.0);
            });
        });
    }
    fn about(&mut self, ui: &mut Ui, i: &Item, th: &Theme) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
        line(ui.painter(), r.left_center(), i.name(), bold(20.0), th.text, r.width() - 34.0);
        if star(ui, r.right_center() - vec2(13.0, 0.0), &format!("{} here", i.key()), self.favourites.has(&i.key()), th.text) {
            self.star(&i.key());
        }
        let under = match i {
            Item::Plugin(p) => format!("{}, {}", if p.def.kind == Kind::Instrument { "Instrument" } else { "Effect" }, p.def.family.name()),
            Item::Kit(k) => format!("Kit, {}, {} BPM", k.group, k.bpm),
            Item::Track(k, _) => format!("Track of {}", k.name),
            _ => format!("Sound for {}, {}", i.plugin().map_or("", |p| p.def.name), i.group()),
        };
        para(ui, &under, regular(13.0), th.muted);
        ui.add_space(2.0);
        para(ui, i.desc(), regular(14.0), th.text);
        if !i.tags().is_empty() {
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                for t in i.tags() {
                    if chip(ui, ("detail tag", t), t, th, false).on_hover_text("Show everything with this tag").clicked() {
                        self.go(if matches!(i, Item::Kit(_)) { View::Kits } else { View::Sounds }, Filter { tag: Some(t.clone()), ..Default::default() });
                    }
                }
            });
        }
        if let Item::Plugin(p) = i {
            ui.add_space(4.0);
            let n = p.def.library().len();
            if row_button(ui, "its sounds", &format!("See its {n} sounds"), th, false, true).clicked() {
                self.go(View::Sounds, Filter { plugin: Some(p.def.slug), ..Default::default() });
            }
        }
    }
    fn actions(&mut self, ui: &mut Ui, i: &Item, th: &Theme) {
        let ctx = ui.ctx().clone();
        let free = self.work.is_none();
        let n = places_of(i).len();
        ui.add_space(8.0);
        if drag::CAN {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
            let resp = ui.interact(r, Id::unique("drag"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
            let c = Theme::new(i.family(), th.dark);
            ui.painter().rect(r, 5.0, if resp.hovered() { c.field_hi } else { c.field }, Stroke::new(1.5, c.ink), StrokeKind::Inside);
            let what = if n > 1 { format!("Drag these {n} Racks into Live") } else { "Drag this into Live".into() };
            ui.painter().text(r.center() - vec2(0.0, 9.0), Align2::CENTER_CENTER, what, bold(15.0), c.ink);
            let where_to = if n > 1 { "onto the empty space next to the tracks" } else if i.plugin().is_some_and(|p| p.def.kind == Kind::Instrument) { "onto a MIDI track" } else { "onto a track" };
            ui.painter().text(r.center() + vec2(0.0, 11.0), Align2::CENTER_CENTER, where_to, regular(12.5), c.ink);
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, "Drag into Live"));
            if resp.drag_started() {
                self.drag_out(i);
            } else if resp.clicked() {
                self.say(Ok("Hold the mouse button and move the pointer into Live's window.".into()));
            }
            ui.add_space(2.0);
        }
        if self.placed(i) {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
            tick(ui.painter(), r.left_center() + vec2(8.0, 0.0), th.text);
            line(ui.painter(), r.left_center() + vec2(20.0, 0.0), "In your User Library", bold(13.5), th.text, r.width() - 20.0);
        } else if row_button(ui, "Add to User Library", "Add to Live's User Library", th, false, free).clicked() {
            self.add(&ctx, vec![i.clone()]);
        }
        if let Item::Plugin(p) = i {
            let all: Vec<Item> = catalog::factory().iter().filter(|x| matches!(x, Item::Plugin(q) | Item::Preset(q, _) if q.def.slug == p.def.slug)).cloned().collect();
            if !all.iter().all(|x| self.placed(x)) && row_button(ui, "Add all sounds", &format!("Add it with all {} sounds", all.len() - 1), th, false, free).clicked() {
                self.add(&ctx, all);
            }
        }
        if row_button(ui, "Show file", if n > 1 { "Show the files" } else { "Show the file" }, th, false, true).clicked() {
            self.show_file(i);
        }
    }
    fn tracks(&mut self, ui: &mut Ui, k: &'static ct_kits::Kit, th: &Theme) {
        heading(ui, "Tracks, from left to right", th);
        for (n, t) in k.tracks.iter().enumerate() {
            let i = Item::Track(k, n);
            let c = Theme::new(i.family(), th.dark);
            let names: Vec<&str> = t.slots().map(|(s, _)| ct_registry::find(s).map_or(s, |p| p.def.name)).collect();
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
            let resp = ui.interact(r, Id::unique(("track", n)), Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab).on_hover_text(if t.play.is_empty() { t.chain.join("  >  ") } else { t.play.clone() });
            ui.painter().rect_filled(r, 4.0, if resp.hovered() { c.field_hi } else { c.field });
            let right = by_hand(t).unwrap_or(format!("{} dB", t.level));
            let g = ui.painter().text(pos2(r.right() - 10.0, r.top() + 13.0), Align2::RIGHT_CENTER, right, regular(12.0), c.ink);
            line(ui.painter(), pos2(r.left() + 10.0, r.top() + 13.0), &t.track, bold(14.0), c.ink, g.left() - r.left() - 18.0);
            line(ui.painter(), pos2(r.left() + 10.0, r.top() + 29.0), &names.join(" > "), regular(12.5), c.ink, r.width() - 20.0);
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, format!("Track {}: {}", t.track, names.join(", then "))));
            if resp.drag_started() && drag::CAN {
                self.drag_out(&i);
            } else if resp.clicked() {
                self.say(Ok(t.chain.join("  >  ")));
            }
        }
    }
    /// What the eight macros turn, with the values of this sound.
    fn knobs(&mut self, ui: &mut Ui, i: &Item, th: &Theme) {
        if self.shown.as_ref().is_none_or(|s| s.0 != i.key()) {
            let knobs = i.racks().ok().and_then(|v| v.into_iter().next()?.chain.into_iter().next()).map(|s| {
                let p = &s.plugin.def.params;
                p.iter().zip(&s.sound.knobs).take(8).map(|(p, n)| (p.name.to_string(), p.format(p.to_plain(*n)))).collect()
            });
            self.shown = Some((i.key(), knobs.unwrap_or_default()));
        }
        heading(ui, if self.maker.macros { "Its macros, on Push the eight encoders" } else { "Its first knobs" }, th);
        let Some((_, knobs)) = &self.shown else { return };
        for (n, row) in knobs.chunks(4).enumerate() {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
            let w = r.width() / 4.0;
            for (k, (name, value)) in row.iter().enumerate() {
                let c = pos2(r.left() + (k as f32 + 0.5) * w, r.top());
                fit_text(ui, c + vec2(0.0, 12.0), name, regular(12.0), th.muted, w - 6.0);
                fit_text(ui, c + vec2(0.0, 29.0), value, bold(13.0), th.text, w - 6.0);
                if k > 0 {
                    ui.painter().vline(c.x - w / 2.0, r.top() + 5.0..=r.bottom() - 6.0, Stroke::new(1.0, th.line));
                }
            }
            if n == 0 {
                ui.painter().hline(r.x_range(), r.bottom() - 1.0, Stroke::new(1.0, th.line));
            }
        }
    }
    fn untested(&mut self, ui: &mut Ui, th: &Theme) {
        ui.add_space(4.0);
        let c = Theme::new(Family::Tone, th.dark);
        let g = ui.painter().layout_no_wrap(UNTESTED.into(), bold(12.5), c.ink);
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
        let r = Rect::from_min_size(row.min, g.size() + vec2(18.0, 9.0));
        let resp = ui.interact(row, Id::unique("untested"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        ui.painter().rect_filled(r, 3.0, if resp.hovered() { c.field_hi } else { c.field });
        ui.painter().galley(r.center() - g.size() / 2.0, g, c.ink);
        line(ui.painter(), pos2(r.right() + 10.0, r.center().y), if self.why { "Close" } else { "What does this mean?" }, regular(13.0), th.text, row.right() - r.right() - 10.0);
        resp.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, self.why, format!("{UNTESTED}: what this means")));
        self.why ^= resp.clicked();
        if self.why {
            para(ui, UNTESTED_WHY, regular(13.0), th.text);
            para(ui, NOT_ABLETON, regular(13.0), th.text);
            if cfg!(windows) {
                para(ui, ADMIN, regular(13.0), th.text);
            }
            if small_button(ui, "first test", "How to test one", th, true).clicked() {
                self.go(View::SetUp, Filter::default());
            }
        }
    }

    // ------------------------------------------------------------------------ set up

    fn set_up(&mut self, ui: &mut Ui, r: Rect) {
        let w = (r.width() * 0.6).floor();
        let left = Rect::from_min_size(r.min, vec2(w, r.height()));
        let right = Rect::from_min_max(pos2(left.right() + 2.0 * GAP, r.top()), r.max);
        for (r, id) in [(left, "checks"), (right, "steps")] {
            ui.scope_builder(egui::UiBuilder::new().max_rect(r).id_salt(id), |ui| {
                egui::ScrollArea::vertical().id_salt(id).auto_shrink(false).show(ui, |ui| {
                    ui.set_width(r.width() - 14.0);
                    if id == "checks" { self.checks(ui) } else { self.steps(ui) }
                });
            });
        }
    }
    fn checks(&mut self, ui: &mut Ui) {
        let th = self.th;
        let ctx = ui.ctx().clone();
        let count = |l: Level| self.findings.iter().filter(|f| f.level == l).count();
        let (bad, fine) = (count(Level::Problem), count(Level::Ok));
        let title = match (self.findings.is_empty(), bad) {
            (true, _) => "Looking at your computer ...".into(),
            (_, 0) => "Everything important is in place".into(),
            (_, 1) => "1 thing needs attention".into(),
            _ => format!("{bad} things need attention"),
        };
        ui.horizontal(|ui| {
            let g = ui.painter().layout_no_wrap(title, bold(20.0), th.text);
            let (r, _) = ui.allocate_exact_size(vec2(g.size().x + 12.0, 30.0), Sense::hover());
            ui.painter().galley(r.left_center() - vec2(0.0, g.size().y / 2.0), g, th.text);
            if small_button(ui, "Look again", if self.looking.is_some() { "Looking ..." } else { "Look again" }, &th, self.looking.is_none()).clicked() {
                self.look(&ctx);
            }
        });
        para(ui, "This page only looks. Nothing is changed until you click a button, and nothing is sent anywhere.", regular(13.0), th.muted);
        ui.add_space(6.0);
        let findings = self.findings.clone();
        for level in [Level::Problem, Level::Note] {
            for (n, f) in findings.iter().enumerate().filter(|f| f.1.level == level) {
                self.finding(ui, n, f);
            }
        }
        if fine > 0 {
            ui.add_space(4.0);
            let what = format!("{} {fine} {} in order", if self.fine { "Hide" } else { "Show" }, if fine == 1 { "thing that is" } else { "things that are" });
            if small_button(ui, "fine", &what, &th, true).clicked() {
                self.fine = !self.fine;
            }
            if self.fine {
                for f in findings.iter().filter(|f| f.level == Level::Ok) {
                    ui.horizontal_top(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(20.0, 18.0), Sense::hover());
                        tick(ui.painter(), r.center(), th.text);
                        para(ui, &f.what, regular(13.0), th.text);
                    });
                }
            }
        }
    }
    fn finding(&mut self, ui: &mut Ui, n: usize, f: &Finding) {
        let th = self.th;
        let ctx = ui.ctx().clone();
        let bad = f.level == Level::Problem;
        let on = Theme { raised: th.ground, ..th };
        let r = egui::Frame::new().fill(th.raised).stroke(Stroke::new(1.0, th.line)).corner_radius(5).inner_margin(egui::Margin { left: 46, right: 12, top: 9, bottom: 10 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            para(ui, &f.what, if bad { bold(14.0) } else { regular(13.5) }, th.text);
            if !f.fix.is_empty() {
                para(ui, &f.fix, regular(13.0), th.muted);
            }
            if let Some(rep) = &f.repair {
                ui.add_space(2.0);
                let asked = self.sure.as_ref() == Some(rep);
                let text = if asked { "Yes, delete it".into() } else { rep.label() };
                ui.horizontal(|ui| {
                    if small_button(ui, &format!("repair {n}"), &text, &on, self.work.is_none()).clicked() {
                        // Deleting asks a second time.
                        if matches!(rep, Repair::Delete(_)) && !asked {
                            self.sure = Some(rep.clone());
                        } else {
                            self.sure = None;
                            let (rep, maker) = (rep.clone(), self.maker.clone());
                            self.start(&ctx, "Repairing", move || rep.run(&maker));
                        }
                    }
                    if asked && small_button(ui, &format!("keep {n}"), "Keep it", &on, true).clicked() {
                        self.sure = None;
                    }
                });
            }
        });
        let r = r.response.rect;
        let c = pos2(r.left() + 23.0, r.top() + 19.0);
        if bad {
            ui.painter().rect_filled(Rect::from_center_size(c, Vec2::splat(20.0)), 3.0, family_colour(Family::Dynamics));
            ui.painter().text(c, Align2::CENTER_CENTER, "!", bold(15.0), th.ink);
        } else {
            ui.painter().circle_stroke(c, 8.5, Stroke::new(1.5, th.muted));
            ui.painter().text(c, Align2::CENTER_CENTER, "i", bold(12.5), th.muted);
        }
    }
    fn steps(&mut self, ui: &mut Ui) {
        let th = self.th;
        let ctx = ui.ctx().clone();
        let numbered = |ui: &mut Ui, steps: &[&str]| {
            for (n, s) in steps.iter().enumerate() {
                ui.horizontal_top(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(22.0, 18.0), Sense::hover());
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, format!("{}.", n + 1), bold(13.5), th.text);
                    para(ui, s, regular(13.5), th.text);
                });
            }
        };
        para(ui, "Switch the plugins on in Live", bold(16.0), th.text);
        numbered(ui, &THREE_STEPS);

        ui.add_space(12.0);
        para(ui, "Your User Library", bold(16.0), th.text);
        for (p, how) in self.pc.libraries() {
            let there = if p.is_dir() { "" } else { ", not reachable now" };
            para(ui, &p.display().to_string(), regular(13.5), th.text);
            para(ui, &format!("{how}{there}"), regular(12.5), th.muted);
        }
        para(ui, "Another one? Live shows it under Settings > Library. Type or paste it here, or drop the folder onto this window.", regular(13.0), th.muted);
        ui.horizontal(|ui| {
            let e = ui.add(egui::TextEdit::singleline(&mut self.library_text).id(Id::unique("library")).hint_text("Folder of your User Library").desired_width(ui.available_width() - 74.0).margin(vec2(8.0, 6.0)));
            e.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, "Folder of your User Library"));
            if small_button(ui, "use library", "Use it", &th, true).clicked() {
                let p = PathBuf::from(self.library_text.trim().trim_matches('"'));
                self.choose_library(&ctx, p);
            }
        });
        if self.settings.library.is_some() && small_button(ui, "own library", "Ask Live again", &th, true).clicked() {
            self.settings.library = None;
            self.save();
            self.look(&ctx);
        }

        ui.add_space(12.0);
        para(ui, "The first test in a real Live", bold(16.0), th.text);
        para(ui, "Nobody has done this yet. Ten minutes of yours would tell us whether the Racks work.", regular(13.0), th.muted);
        numbered(
            ui,
            &[
                "Open an empty Set. Add the sound Club kick of Thud with this program, and find it in Live's browser: Places > User Library > Common Tone.",
                "Load it onto a MIDI track. Thud must appear, its window must say Club kick, and it must sound like that preset.",
                "Turn the macro Punch. Then choose another preset in Thud's own window. Does the macro follow, or does it jump back?",
                "Do the same with a kit track that has two plugins, and with an effect.",
                "If something does not load: put Thud on a track yourself, group it (Ctrl or Cmd and G), save the Rack, and drop that file onto this window. It then shows new Racks how your Live writes them.",
            ],
        );
        if !self.maker.frames.learned.is_empty() {
            let which: Vec<&str> = self.maker.frames.learned.iter().map(|k| if *k == crate::frame::Kind::Instrument { "instruments" } else { "effects" }).collect();
            para(ui, &format!("New Racks for {} follow a Rack from your own Live.", which.join(" and ")), bold(13.0), th.text);
            if small_button(ui, "forget", "Use the built-in layout again", &th, true).clicked() {
                Frames::forget(&store::frames());
                self.maker = self.settings.maker();
                self.look(&ctx);
            }
        }
        ui.add_space(6.0);
        let macros = self.settings.macros;
        ui.horizontal_top(|ui| {
            let mut on = macros;
            if ui.checkbox(&mut on, "Racks have macros for the first eight knobs").changed() {
                self.settings.macros = on;
                self.maker.macros = on;
                self.save();
                self.look(&ctx);
            }
        });
        ui.add_space(10.0);
    }
    fn choose_library(&mut self, ctx: &egui::Context, p: PathBuf) {
        if !p.is_dir() {
            return self.say(Err(format!("There is no folder {}", p.display())));
        }
        self.settings.library = Some(p.clone());
        self.save();
        self.say(Ok(format!("Racks go to {}", p.join(TOP).display())));
        self.look(ctx);
    }
    /// Files that people drop onto the window: their User Library, or a Rack from their Live.
    fn dropped(&mut self, ctx: &egui::Context) {
        for p in ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect::<Vec<_>>()) {
            if p.is_dir() {
                self.choose_library(ctx, p);
            } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("adg")) && !p.starts_with(store::dragged()) {
                let r = std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| Frames::learn(&store::frames(), &b));
                self.maker = self.settings.maker();
                self.say(r.map(|_| "From now on, new Racks follow the layout of this one.".into()).map_err(|e| format!("This Rack cannot serve as a pattern: {e}")));
                self.look(ctx);
            }
        }
    }
}

/// The tags that divide these items best: common, but not on all of them.
fn common_tags(items: &[Item], without: Option<&str>, n: usize) -> Vec<String> {
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    items.iter().flat_map(|i| i.tags()).filter(|t| Some(t.as_str()) != without).for_each(|t| *count.entry(t).or_default() += 1);
    let mut v: Vec<(&str, usize)> = count.into_iter().filter(|(_, c)| *c < items.len()).collect();
    v.sort_by_key(|(t, c)| (std::cmp::Reverse(*c), *t));
    v.into_iter().take(n).map(|(t, _)| t.to_string()).collect()
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        if std::mem::take(&mut self.release) {
            let pos = input.events.iter().rev().find_map(|e| if let egui::Event::PointerMoved(p) = e { Some(*p) } else { None }).unwrap_or(pos2(-10.0, -10.0));
            input.events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
            input.events.push(egui::Event::PointerGone);
        }
    }
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        self.show(ui);
        self.dropped(ui.ctx());
        if let Some(files) = self.dragging.take() {
            let r = drag::start(frame, files);
            self.release = true;
            ui.ctx().request_repaint();
            self.say(r.map(|_| format!("If Live did not take it: {}", if cfg!(windows) { ADMIN } else { "use Add to Live's User Library instead." })));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the window without a screen and collects what a screen reader would hear.
    struct Rig {
        ctx: egui::Context,
        app: App,
        time: f64,
    }
    impl Rig {
        fn new() -> Self {
            let ctx = egui::Context::default();
            let app = App::new(&ctx, Settings { dark: true, library: None, macros: true });
            let mut r = Self { ctx, app, time: 0.0 };
            r.frame(vec![]);
            r
        }
        fn frame(&mut self, events: Vec<egui::Event>) {
            self.time += 1.0 / 60.0;
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), SIZE.into())), time: Some(self.time), events, focused: true, ..Default::default() };
            let app = &mut self.app;
            let out = self.ctx.run_ui(input, |ui| app.show(ui));
            out.drop_without_applying_deltas();
        }
        fn click(&mut self, at: egui::Pos2) {
            let b = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            self.frame(vec![egui::Event::PointerMoved(at)]);
            self.frame(vec![b(true)]);
            self.frame(vec![b(false)]);
            self.time += 1.0;
            self.frame(vec![]);
        }
        fn type_text(&mut self, t: &str) {
            self.ctx.memory_mut(|m| m.request_focus(Id::unique("search")));
            self.frame(vec![]);
            self.frame(vec![egui::Event::Text(t.into())]);
            self.frame(vec![]);
        }
    }

    #[test]
    fn every_view_draws() {
        let mut r = Rig::new();
        for (v, _) in VIEWS {
            for dark in [true, false] {
                r.app.th = plain(dark);
                r.app.go(v, Filter::default());
                (0..3).for_each(|_| r.frame(vec![]));
            }
        }
        for i in [catalog::find("kit: Low end in order"), catalog::find("thud"), catalog::find("thud: Club kick"), catalog::find("kit: Low end in order / Bass")] {
            r.app.go(View::Sounds, Filter::default());
            r.app.chosen = Some(i.unwrap());
            r.app.why = true;
            r.frame(vec![]);
            r.frame(vec![]);
        }
    }

    #[test]
    fn typing_searches_and_a_click_chooses() {
        let mut r = Rig::new();
        assert_eq!(r.app.hits.len(), ct_registry::all().len());
        r.type_text("warm pad");
        assert!(r.app.searching() && !r.app.hits.is_empty() && r.app.hits.iter().any(|i| sort_of(i) == "Sounds"), "{}", r.app.hits.len());
        let first = r.app.hits[0].key();
        r.app.chosen = None;
        // The first row of the list.
        r.click(pos2(GAP + LEFT + GAP + 120.0, HEAD + 6.0 + 76.0));
        let chosen = r.app.chosen.as_ref().map(Item::key);
        assert!(chosen.is_some(), "first is {first}");
        assert!(r.app.hits.iter().take(3).any(|i| Some(i.key()) == chosen), "{chosen:?}");
    }

    #[test]
    fn the_left_column_narrows() {
        let mut r = Rig::new();
        r.app.go(View::Sounds, Filter { family: Some(Family::Drum), ..Default::default() });
        r.frame(vec![]);
        r.frame(vec![]);
        assert!(!r.app.hits.is_empty() && r.app.hits.iter().all(|i| i.family() == Family::Drum));
        let tags = common_tags(&r.app.hits, None, 9);
        assert!(!tags.is_empty());
        r.app.filter.tag = Some(tags[0].clone());
        r.frame(vec![]);
        assert!(!r.app.hits.is_empty() && r.app.hits.iter().all(|i| i.tags().contains(&tags[0])));
        assert!(common_tags(&r.app.hits, Some(&tags[0]), 9).iter().all(|t| *t != tags[0]));
    }

    #[test]
    fn plain_colours_are_readable() {
        for dark in [true, false] {
            let t = plain(dark);
            assert!(theme::contrast(t.ink, t.field) >= 7.0);
            assert!(theme::contrast(t.text, t.ground) >= 7.0 && theme::contrast(t.muted, t.raised) >= 4.5);
        }
        assert!(theme::contrast(theme::INK, family_colour(Family::Dynamics)) >= 4.5);
    }
}
