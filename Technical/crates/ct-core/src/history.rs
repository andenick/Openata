//! Undo, redo and A/B. Used by the GUI and the agent bridge, never by the audio thread.

use crate::Shared;

const DEPTH: usize = 100;

#[derive(Default)]
pub struct History {
    undo: Vec<(String, Vec<f32>)>,
    redo: Vec<(String, Vec<f32>)>,
    other: Option<Vec<f32>>,
    /// When the last wheel or key nudge happened, so a run of them is one undo step.
    nudged: u64,
    pub is_b: bool,
    /// Name shown in the preset field, if the current sound came from a preset.
    pub preset: Option<String>,
}

impl Shared {
    /// Remember the current sound before changing it. `label` says what is about to happen.
    pub fn checkpoint(&self, label: &str) {
        let snap = self.snapshot();
        let mut h = self.history.lock().unwrap_or_else(|e| e.into_inner());
        if h.undo.last().is_some_and(|(_, s)| *s == snap) {
            return;
        }
        h.undo.push((label.to_string(), snap));
        if h.undo.len() > DEPTH {
            h.undo.remove(0);
        }
        h.redo.clear();
    }
    /// Like [`Self::checkpoint`], but a quick run of small steps on one control counts as one.
    pub fn checkpoint_nudge(&self, label: &str) {
        let now = crate::now_ms();
        let run = self.with_history(|h| {
            let run = now.saturating_sub(h.nudged) < 800 && h.undo.last().is_some_and(|(l, _)| l == label);
            h.nudged = now;
            run
        });
        if !run {
            self.checkpoint(label);
        }
    }
    pub fn undo(&self) -> Option<String> {
        self.step(true)
    }
    pub fn redo(&self) -> Option<String> {
        self.step(false)
    }
    fn step(&self, back: bool) -> Option<String> {
        let now = self.snapshot();
        let (label, snap) = {
            let mut guard = self.history.lock().unwrap_or_else(|e| e.into_inner());
            let h = &mut *guard;
            let (from, to) = if back { (&mut h.undo, &mut h.redo) } else { (&mut h.redo, &mut h.undo) };
            // Skip checkpoints after which nothing changed.
            while from.last().is_some_and(|(_, s)| *s == now) {
                from.pop();
            }
            let (label, snap) = from.pop()?;
            to.push((label.clone(), now));
            h.preset = None;
            (label, snap)
        };
        self.restore(&snap);
        Some(label)
    }
    pub fn can_undo(&self) -> bool {
        let now = self.snapshot();
        self.with_history(|h| h.undo.iter().any(|(_, s)| *s != now))
    }
    pub fn can_redo(&self) -> bool {
        self.with_history(|h| !h.redo.is_empty())
    }
    /// Swap between sounds A and B. B starts as a copy of A.
    pub fn toggle_ab(&self) {
        let now = self.snapshot();
        let other = self.with_history(|h| {
            h.is_b = !h.is_b;
            h.other.replace(now)
        });
        if let Some(o) = other {
            self.restore(&o);
        }
    }
    pub fn with_history<R>(&self, f: impl FnOnce(&mut History) -> R) -> R {
        f(&mut self.history.lock().unwrap_or_else(|e| e.into_inner()))
    }
    /// Load a full snapshot as one undoable step.
    pub fn apply_snapshot(&self, label: &str, snap: &[f32], preset: Option<&str>) {
        self.checkpoint(label);
        self.restore(snap);
        self.with_history(|h| h.preset = preset.map(str::to_string));
    }
}
