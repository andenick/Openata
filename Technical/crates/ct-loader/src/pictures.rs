//! Pictures of the plugins, drawn by their own windows in a second thread while people browse.

use ct_core::{Engine, Kind, Note, Shared, Sound, Timed, Transport};
use ct_ui::{Headless, Plugin, WIDTH};
use egui::{Color32, ColorImage, TextureHandle, TextureOptions};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::Arc;

/// Where a plugin's colour field lies in its window, in points.
const FIELD: std::ops::Range<f32> = 46.0..282.0;
const SR: f32 = 48_000.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cut {
    /// Only the colour field.
    Field,
    Whole,
}
struct Order {
    key: (String, bool, Cut),
    plugin: &'static Plugin,
    sound: Sound,
    name: Option<String>,
    scale: f32,
}

pub struct Pictures {
    ask: Sender<Order>,
    got: Receiver<((String, bool, Cut), ColorImage)>,
    have: HashMap<(String, bool, Cut), TextureHandle>,
    asked: HashSet<(String, bool, Cut)>,
}

impl Pictures {
    pub fn new(ctx: &egui::Context) -> Self {
        let (ask, orders) = channel::<Order>();
        let (send, got) = channel();
        let ctx = ctx.clone();
        let work = move || {
            let mut open: Vec<Order> = vec![];
            loop {
                match open.is_empty() {
                    true => match orders.recv() {
                        Ok(o) => open.push(o),
                        Err(_) => return,
                    },
                    false => open.extend(orders.try_iter()),
                }
                // The newest order first: that is where the person is looking.
                let Some(o) = open.pop() else { continue };
                // A fault in one plugin must not end the pictures of all others.
                let draw = std::panic::AssertUnwindSafe(|| draw(o.plugin, &o.sound, o.name.as_deref(), o.key.1, o.key.2, o.scale));
                if let Ok(p) = std::panic::catch_unwind(draw)
                    && send.send((o.key, p)).is_err()
                {
                    return;
                }
                ctx.request_repaint();
            }
        };
        std::thread::Builder::new().name("pictures".into()).spawn(work).expect("the system can start a thread");
        Self { ask, got, have: HashMap::new(), asked: HashSet::new() }
    }

    /// The picture, or `None` while it is being drawn. `key` names the sound.
    pub fn get(&mut self, ctx: &egui::Context, key: &str, plugin: &'static Plugin, sound: impl FnOnce() -> (Sound, Option<String>), dark: bool, cut: Cut) -> Option<TextureHandle> {
        while let Ok((k, p)) = self.got.try_recv() {
            let t = ctx.load_texture(&k.0, p, TextureOptions::LINEAR);
            self.have.insert(k, t);
        }
        // Enough for a long walk through the list without filling the graphics memory.
        if self.have.len() > 240 {
            self.have.clear();
            self.asked.clear();
        }
        let key = (key.to_string(), dark, cut);
        if let Some(t) = self.have.get(&key) {
            return Some(t.clone());
        }
        if self.asked.insert(key.clone()) {
            let (sound, name) = sound();
            let sharp = ctx.pixels_per_point().clamp(1.0, 2.0);
            let _ = self.ask.send(Order { key, plugin, sound, name, scale: 0.5 * sharp });
        }
        None
    }
    pub fn waiting(&self) -> usize {
        self.asked.len() - self.have.len()
    }
}

pub fn draw(plugin: &'static Plugin, sound: &Sound, name: Option<&str>, dark: bool, cut: Cut, scale: f32) -> ColorImage {
    let shared = Arc::new(Shared::new(plugin.def.params));
    sound.knobs.iter().enumerate().for_each(|(i, n)| shared.store_norm(i, *n));
    shared.set_movement(sound.movement);
    shared.with_history(|h| h.preset = name.map(str::to_string));
    play(plugin, &shared);
    let mut h = Headless::new(plugin, shared, dark, scale);
    // Text and layout settle over a few frames.
    (0..6).for_each(|_| h.frame(vec![]));
    let (w, height, px) = h.pixels();
    let rows = match cut {
        Cut::Whole => 0..height,
        Cut::Field => (FIELD.start * scale).ceil() as usize..((FIELD.end * scale) as usize).min(height),
    };
    debug_assert_eq!(w, (WIDTH * scale).round() as usize);
    ColorImage::new([w, rows.len()], px[rows.start * w..rows.end * w].iter().map(|c| Color32::from_rgb(c.r(), c.g(), c.b())).collect())
}

/// A third of a second of sound, so that meters and curves show something.
fn play(plugin: &'static Plugin, shared: &Arc<Shared>) {
    const BLOCK: usize = 512;
    let mut e = Engine::new(&plugin.def, shared.clone());
    e.prepare(SR);
    let plays = plugin.def.kind != Kind::Effect;
    let mut sent = Vec::with_capacity(1024);
    let mut transport = Transport { playing: true, ..Default::default() };
    for b in 0..32 {
        // For effects: a beat and a low chord. For instruments: one chord.
        let tone = |k: usize| {
            let t = (b * BLOCK + k) as f32 / SR;
            let beat = t % 0.17;
            let drum = (std::f32::consts::TAU * (55.0 * beat + 2.2 * (1.0 - (-beat * 40.0).exp()))).sin() * (-beat * 16.0).exp();
            let chord: f32 = [110.0f32, 164.8, 220.0, 277.2].iter().map(|f| (t * f).fract() - 0.5).sum();
            0.45 * drum + 0.12 * chord
        };
        let mut l: Vec<f32> = (0..BLOCK).map(|k| if plays { 0.0 } else { tone(k) }).collect();
        let mut r: Vec<f32> = l.iter().map(|x| x * 0.8).collect();
        let notes: Vec<Timed> = if plays && b == 0 { [48, 55, 60].map(|key| Timed { at: 0, note: Note::On { key, vel: 0.8, ch: 0 } }).into() } else { vec![] };
        sent.clear();
        e.process(&mut l, &mut r, None, &notes, transport, &mut sent);
        transport.beat += BLOCK as f64 / SR as f64 * 2.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_the_field_and_the_whole_window() {
        let p = ct_registry::find("thud").unwrap();
        let s = &p.def.library()[0];
        let field = draw(p, &s.sound, Some(&s.name), true, Cut::Field, 0.5);
        assert_eq!(field.size, [384, 118]);
        // The colour of the family fills it.
        let c = ct_ui::theme::family_colour(p.def.family);
        let same = field.pixels.iter().filter(|p| **p == c).count();
        assert!(same * 3 > field.pixels.len(), "{same} of {}", field.pixels.len());
        let whole = draw(p, &s.sound, None, false, Cut::Whole, 0.5);
        assert!(whole.size[0] == 384 && whole.size[1] > 180);
    }
}
