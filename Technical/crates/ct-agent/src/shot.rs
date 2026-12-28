//! A picture of a plugin window, drawn without a window system.

use crate::render::Job;
use ct_bridge::Error;
use ct_core::{Engine, Shared, Timed, Transport};
use std::path::Path;
use std::sync::Arc;

/// Plays the job's sound through the plugin first, so meters and curves show something.
pub fn save(job: &Job, plugin: &'static ct_ui::Plugin, preset: Option<&str>, dark: bool, scale: f32, path: &Path) -> Result<(), Error> {
    const BLOCK: usize = 512;
    let shared = Arc::new(Shared::new(job.def.params));
    job.sound.knobs.iter().enumerate().for_each(|(i, n)| shared.store_norm(i, *n));
    shared.set_movement(job.sound.movement);
    shared.with_history(|h| h.preset = preset.map(str::to_string));
    let mut engine = Engine::new(job.def, shared.clone());
    engine.prepare(job.input.sr);
    let (mut l, mut r) = (job.input.l.clone(), job.input.r.clone());
    let mut transport = Transport { playing: true, bpm: job.bpm as f64, ..Default::default() };
    let mut sent = Vec::with_capacity(1024);
    for at in (0..l.len()).step_by(BLOCK) {
        let end = (at + BLOCK).min(l.len());
        let now = job.notes.iter().filter(|t| (at..end).contains(&(t.at as usize)));
        let notes: Vec<Timed> = now.map(|t| Timed { at: t.at - at as u32, note: t.note }).collect();
        sent.clear();
        engine.process(&mut l[at..end], &mut r[at..end], None, &notes, transport, &mut sent);
        transport.beat += (end - at) as f64 * job.bpm as f64 / 60.0 / job.input.sr as f64;
    }
    let mut h = ct_ui::Headless::new(plugin, shared, dark, scale);
    // Text and layout settle over a few frames.
    (0..6).for_each(|_| h.frame(vec![]));
    h.save(path).map_err(|e| Error::new("not_written", format!("Cannot write {}: {e}.", path.display())))
}
