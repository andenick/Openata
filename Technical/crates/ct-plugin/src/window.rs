//! Puts `ct_ui::Editor` in the host's window.

use crate::main_thread::{HostRef, Main};
use crate::pace::Pace;
use clack_extensions::gui::*;
use clack_plugin::prelude::*;
use ct_ui::{Editor, Prefs, egui, preferred_size_with_prefs};
use egui_baseview::baseview::{
    self,
    dpi::{LogicalSize, PhysicalSize, Size},
    host::{Host as WindowHost, HostMainThreadCaller},
};
use egui_baseview::{App, EguiWindow, EguiWindowSettings, Frame, KeyCapture};
use std::cell::Cell;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU8, Ordering::Relaxed},
};

pub struct Window {
    window: baseview::Window,
    link: Arc<Link>,
    bounds: Cell<egui::Vec2>,
}

/// The window may run on its own thread, so resizing goes through here.
struct Link {
    resize: Mutex<Option<(egui::Vec2, egui::Context)>>,
    reply: AtomicU8,
}

const ACCEPT: u8 = 1;
const REFUSE: u8 = 2;

fn host_pixels(logical: egui::Vec2, scale: f64) -> GuiSize {
    GuiSize {
        width: (logical.x as f64 * scale).round() as u32,
        height: (logical.y as f64 * scale).round() as u32,
    }
}

// A host may synchronously query get_size or adjust_size inside request_resize.
// Advertise the proposed bounds then, but keep the last accepted bounds on refusal.
fn negotiate(bounds: &Cell<egui::Vec2>, size: egui::Vec2, ask: impl FnOnce() -> bool) -> u8 {
    let old = bounds.replace(size);
    if ask() { ACCEPT } else {
        bounds.set(old);
        REFUSE
    }
}

struct EditorApp {
    editor: Editor,
    link: Arc<Link>,
    host: HostRef,
    zoom: f32,
    /// Agent access when last looked at.
    access: u32,
    pace: Option<Pace>,
}

impl App for EditorApp {
    fn build(&mut self, ctx: egui::Context, frame: &mut Frame) -> Result<(), baseview::HandlerError> {
        ct_ui::theme::install(&ctx);
        // Space bar and shortcuts stay with the host unless a text field is open.
        frame.set_key_capture(KeyCapture::IgnoreAll);
        self.pace = cfg!(windows).then(|| Pace::new(&ctx, frame.baseview_window()));
        Ok(())
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame) {
        let reply = self.link.reply.swap(0, Relaxed);
        if reply != 0 {
            self.editor.acknowledge_resize(reply == ACCEPT);
        }
        self.editor.show(ui);
        let typing = ui.ctx().egui_wants_keyboard_input();
        frame.set_key_capture(if typing { KeyCapture::CaptureAll } else { KeyCapture::IgnoreAll });
        self.editor.shared.wake();
        // Opening to agents starts a thread, which is work for the main thread.
        let access = self.editor.shared.agent.access.load(Relaxed);
        if self.access != access {
            self.access = access;
            self.host.get().request_callback();
        }
        if self.zoom != self.editor.prefs.zoom {
            self.zoom = self.editor.prefs.zoom;
            ui.ctx().set_zoom_factor(self.zoom);
        }
        if let Some(size) = self.editor.resize_to.take() {
            *self.link.resize.lock().unwrap_or_else(|e| e.into_inner()) = Some((size, ui.ctx().clone()));
            self.host.get().request_callback();
        }
        if let Some(p) = &mut self.pace {
            p.next(frame.baseview_window());
        }
    }
}

struct Caller(HostRef);
impl HostMainThreadCaller for Caller {
    fn call_main_thread(&mut self) {
        self.0.get().request_callback();
    }
}

impl Window {
    fn open(main: &Main) -> Result<Self, PluginError> {
        let prefs = Prefs::load();
        let base = preferred_size_with_prefs(main.shared.plugin, prefs);
        let link = Arc::new(Link { resize: Mutex::new(None), reply: AtomicU8::new(0) });
        let host = main.shared.host_ref();
        let app = EditorApp {
            editor: Editor::new(main.shared.plugin, main.shared.state.clone(), prefs),
            link: link.clone(),
            host,
            zoom: prefs.zoom,
            access: main.shared.state.agent.access.load(Relaxed),
            pace: None,
        };
        let settings = EguiWindowSettings::new()
            .with_title(main.shared.plugin.def.name)
            .with_size(LogicalSize::new(base.x as f64, base.y as f64))
            .with_zoom_factor(prefs.zoom)
            .with_resizable(false)
            // Polls a notifier we do not use, 64 times a second unless told otherwise.
            .with_repaint_poll_interval(std::time::Duration::from_secs(3600))
            .with_wait_for_parent(true);
        let window = EguiWindow::create_with_host(settings, app, Some(WindowHost::new().with_main_thread(Caller(host))))
            .map_err(|_| PluginError::Message("Could not open the plugin window"))?;
        Ok(Self { window, link, bounds: Cell::new(base * prefs.zoom) })
    }
    pub fn on_main_thread(&self) {
        self.window.host_main_thread_callback();
    }
    /// In the host's units: points on macOS, pixels elsewhere.
    fn host_size(&self) -> GuiSize {
        let scale = if cfg!(target_os = "macos") { 1.0 } else { self.window.size().scale_factor };
        host_pixels(self.bounds.get(), scale)
    }
    fn fit(&self) {
        let size = self.bounds.get();
        let _ = self.window.resize(Size::Logical(LogicalSize::new(size.x as f64, size.y as f64)));
    }
}

fn native(c: &GuiConfiguration) -> bool {
    Some(c.api_type) == GuiApiType::default_for_current_platform() && !c.is_floating
}

impl Main<'_> {
    /// Called on the main thread after the user picked another zoom.
    pub fn service_window(&self) {
        let w = self.window.borrow();
        let Some(w) = &*w else { return };
        w.on_main_thread();
        let request = w.link.resize.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some((size, ctx)) = request {
            let reply = negotiate(&w.bounds, size, || {
                let s = w.host_size();
                self.shared.handle.get_extension::<HostGui>().is_some_and(|gui|
                    gui.request_resize(&self.shared.handle, s.width, s.height).is_ok())
            });
            w.fit();
            w.link.reply.store(reply, Relaxed);
            ctx.request_repaint();
        }
    }
}

impl PluginGuiImpl for Main<'_> {
    fn is_api_supported(&self, c: GuiConfiguration) -> bool {
        native(&c)
    }
    fn get_preferred_api(&self) -> Option<GuiConfiguration<'_>> {
        Some(GuiConfiguration { api_type: GuiApiType::default_for_current_platform()?, is_floating: false })
    }
    fn create(&self, c: GuiConfiguration) -> Result<(), PluginError> {
        if !native(&c) {
            return Err(PluginError::Message("Only the platform's own embedded windows are supported"));
        }
        let w = Window::open(self)?;
        self.window.replace(Some(w));
        Ok(())
    }
    fn destroy(&self) {
        let w = self.window.take();
        drop(w);
    }
    fn set_scale(&self, scale: f64) -> Result<(), PluginError> {
        if let Some(w) = &*self.window.borrow() {
            let _ = w.window.suggest_fallback_scale_factor(scale);
        }
        Ok(())
    }
    fn get_size(&self) -> Option<GuiSize> {
        self.window.borrow().as_ref().map(|w| w.host_size())
    }
    fn adjust_size(&self, _size: GuiSize) -> Option<GuiSize> {
        // The window has a fixed shape; its size is chosen with the zoom menu.
        self.window.borrow().as_ref().map(|w| w.host_size())
    }
    fn set_size(&self, size: GuiSize) -> Result<(), PluginError> {
        if let Some(w) = &*self.window.borrow() {
            let _ = w.window.resize(if cfg!(target_os = "macos") {
                Size::Logical(LogicalSize::new(size.width as f64, size.height as f64))
            } else {
                Size::Physical(PhysicalSize::new(size.width, size.height))
            });
        }
        Ok(())
    }
    fn set_parent(&self, parent: clack_extensions::gui::Window) -> Result<(), PluginError> {
        let w = self.window.borrow();
        let w = w.as_ref().ok_or(PluginError::Message("No window to embed"))?;
        w.window
            .set_parent(baseview::ParentWindowHandle::from_window(&parent))
            .map_err(|_| PluginError::Message("Could not embed the plugin window"))?;
        let _ = w.window.show();
        Ok(())
    }
    fn set_transient(&self, _w: clack_extensions::gui::Window) -> Result<(), PluginError> {
        Ok(())
    }
    fn show(&self) -> Result<(), PluginError> {
        if let Some(w) = &*self.window.borrow() {
            let _ = w.window.show();
        }
        Ok(())
    }
    fn hide(&self) -> Result<(), PluginError> {
        if let Some(w) = &*self.window.borrow() {
            let _ = w.window.hide();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::vec2;

    #[test]
    fn refusal_restores_last_accepted_layout_and_zoom() {
        let small = vec2(768., 700.);
        let large = vec2(1060., 884.) * 1.25;
        let bounds = Cell::new(small);
        assert_eq!(negotiate(&bounds, large, || bounds.get() == large), ACCEPT);
        assert_eq!(negotiate(&bounds, small, || {
            assert_eq!(bounds.get(), small);
            false
        }), REFUSE);
        assert_eq!(bounds.get(), large);
        let p = host_pixels(bounds.get(), 2.);
        assert_eq!((p.width, p.height), (2650, 2210));
        let p = host_pixels(bounds.get(), 1.);
        assert_eq!((p.width, p.height), (1325, 1105));
    }
}
