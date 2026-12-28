//! When to draw next, on Windows. baseview's waker drops the delay it is asked for there and draws
//! after 15 ms every time, so a window at rest would paint as fast as it can. It also leaves
//! vertical sync on, which makes the host's one interface thread wait for the screen in every
//! plugin window in turn.

use ct_ui::egui;
use egui_baseview::baseview::WindowContext;
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering::Relaxed},
};
use std::time::{Duration, Instant};

/// baseview's own redraw timer, which runs after ours.
const REDRAW_MS: u32 = 15;

pub struct Pace {
    /// Shortest delay egui asked for during this frame, in ms.
    wish: Arc<AtomicU32>,
    /// When the timer that is already running will draw.
    due: Option<Instant>,
}
impl Pace {
    pub fn new(ctx: &egui::Context, window: &WindowContext) -> Self {
        let me = Self { wish: Arc::new(AtomicU32::new(u32::MAX)), due: None };
        let (waker, wish) = (window.waker(), me.wish.clone());
        ctx.set_request_repaint_callback(move |i| match i.delay.as_millis().min(60_000) as u32 {
            0 => waker.request_redraw(),
            ms => drop(wish.fetch_min(ms, Relaxed)),
        });
        // SAFETY: this thread owns the window and its context, and the function has this signature
        // (WGL_EXT_swap_control).
        unsafe {
            if let Some(gl) = window.gl_context()
                && gl.make_current().is_ok()
            {
                let f = gl.get_proc_address(c"wglSwapIntervalEXT");
                if !f.is_null() {
                    std::mem::transmute::<*const std::ffi::c_void, extern "system" fn(i32) -> i32>(f)(0);
                }
                let _ = gl.make_not_current();
            }
        }
        me
    }
    /// Call at the end of every frame. Starts one timer at a time: frames drawn for other reasons,
    /// such as the mouse, must not each leave one behind.
    pub fn next(&mut self, window: &WindowContext) {
        let now = Instant::now();
        let ms = |n: u32| Duration::from_millis(n.into());
        self.due = self.due.filter(|d| *d > now + ms(20));
        let wish = self.wish.swap(u32::MAX, Relaxed);
        if wish < u32::MAX && self.due.is_none_or(|d| now + ms(wish + 4) < d) {
            window.request_redraw_after(ms(wish.saturating_sub(REDRAW_MS).max(1)));
            self.due = Some(now + ms(wish));
        }
    }
}
