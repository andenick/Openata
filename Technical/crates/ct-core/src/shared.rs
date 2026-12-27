//! State shared between audio thread, GUI, host and agent bridge. Everything is lock-free.

use crate::{ParamSpec, history::History, viz::Viz};
use crossbeam_queue::ArrayQueue;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed},
};

pub struct AtomicF32(AtomicU32);
impl AtomicF32 {
    pub const fn new(v: f32) -> Self {
        Self(AtomicU32::new(v.to_bits()))
    }
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }
    pub fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Relaxed)
    }
}

/// An edit made by the GUI or an agent that the host must hear about, so it can record automation
/// and undo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edit {
    Begin(u16),
    Set(u16, f32),
    End(u16),
}

/// Agent access levels.
pub mod access {
    pub const OFF: u32 = 0;
    pub const READ: u32 = 1;
    pub const CONTROL: u32 = 2;
}
/// Agent activity, shown in the GUI so nothing an agent does is invisible.
pub struct AgentStatus {
    /// The user's switch for this instance: one of [`access`].
    pub access: AtomicU32,
    /// Whether the bridge is running for this instance.
    pub listening: AtomicBool,
    /// Milliseconds since the Unix epoch of the last edit, per parameter.
    pub touched: Vec<AtomicU64>,
    pub last: Mutex<Option<(u64, String)>>,
}
impl AgentStatus {
    pub fn note(&self, what: String) {
        *self.last.lock().unwrap_or_else(|e| e.into_inner()) = Some((now_ms(), what));
    }
}
pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// A few seconds of real input and output, recorded only while an agent or the GUI asks for it.
pub struct Capture {
    /// In L, in R, out L, out R.
    pub ch: [Box<[AtomicF32]>; 4],
    pub filled: std::sync::atomic::AtomicUsize,
    pub sample_rate: AtomicF32,
}
impl Capture {
    pub fn new(samples: usize) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            ch: std::array::from_fn(|_| (0..samples).map(|_| AtomicF32::new(0.0)).collect()),
            filled: std::sync::atomic::AtomicUsize::new(0),
            sample_rate: AtomicF32::new(48_000.0),
        })
    }
    pub fn capacity(&self) -> usize {
        self.ch[0].len()
    }
    pub fn is_full(&self) -> bool {
        self.filled.load(std::sync::atomic::Ordering::Acquire) >= self.capacity()
    }
    /// What has been recorded so far on one channel.
    pub fn read(&self, ch: usize) -> Vec<f32> {
        let n = self.filled.load(std::sync::atomic::Ordering::Acquire);
        self.ch[ch][..n].iter().map(|v| v.get()).collect()
    }
}

pub struct Shared {
    pub specs: &'static [ParamSpec],
    values: Vec<AtomicF32>,
    pub edits: ArrayQueue<Edit>,
    /// Bumps on every change from any source; lets the GUI repaint only when needed.
    pub revision: AtomicU64,
    pub viz: Viz,
    /// Set by a preset or state load: the engine jumps to the new values instead of gliding.
    pub snap: AtomicBool,
    /// Asks the engine to clear all audio state.
    pub reset_request: AtomicBool,
    pub history: Mutex<History>,
    pub agent: AgentStatus,
    /// When each open gesture last moved, in ms since the epoch; 0 when nobody holds the control.
    held: Vec<AtomicU64>,
    /// Push a [`Capture`] to have the engine fill it. The engine hands it back through
    /// `captured` so memory is never freed on the audio thread.
    pub capture: ArrayQueue<std::sync::Arc<Capture>>,
    pub captured: ArrayQueue<std::sync::Arc<Capture>>,
    /// Blocks processed since creation. Lets a caller know its change has been heard.
    pub blocks: AtomicU64,
    waker: Mutex<Option<Waker>>,
}
type Waker = Box<dyn Fn() + Send + Sync>;

impl Shared {
    pub fn new(specs: &'static [ParamSpec]) -> Self {
        Self {
            specs,
            values: specs.iter().map(|s| AtomicF32::new(s.to_norm(s.default))).collect(),
            edits: ArrayQueue::new(4096),
            revision: AtomicU64::new(1),
            viz: Viz::new(),
            snap: AtomicBool::new(true),
            reset_request: AtomicBool::new(false),
            history: Mutex::default(),
            agent: AgentStatus {
                access: AtomicU32::new(access::OFF),
                listening: AtomicBool::new(false),
                touched: specs.iter().map(|_| AtomicU64::new(0)).collect(),
                last: Mutex::new(None),
            },
            held: specs.iter().map(|_| AtomicU64::new(0)).collect(),
            capture: ArrayQueue::new(1),
            captured: ArrayQueue::new(4),
            blocks: AtomicU64::new(0),
            waker: Mutex::new(None),
        }
    }
    /// The host wrapper installs this so pending edits reach the host even while audio is stopped.
    pub fn set_waker(&self, w: Option<Waker>) {
        *self.waker.lock().unwrap_or_else(|e| e.into_inner()) = w;
    }
    /// Call after making edits. Never from the audio thread.
    pub fn wake(&self) {
        if !self.edits.is_empty()
            && let Some(w) = &*self.waker.lock().unwrap_or_else(|e| e.into_inner())
        {
            w();
        }
    }
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.specs.iter().position(|s| s.id == id)
    }
    pub fn norm(&self, i: usize) -> f32 {
        self.values[i].get()
    }
    pub fn plain(&self, i: usize) -> f32 {
        self.specs[i].to_plain(self.norm(i))
    }
    /// Store a value without telling the host. For changes that came *from* the host.
    pub fn store_norm(&self, i: usize, n: f32) {
        if n.is_finite() {
            self.values[i].set(n.clamp(0.0, 1.0));
            self.revision.fetch_add(1, Relaxed);
        }
    }
    pub fn store_plain(&self, i: usize, p: f32) {
        self.store_norm(i, self.specs[i].to_norm(p));
    }
    pub fn begin(&self, i: usize) {
        self.held[i].store(now_ms(), Relaxed);
        let _ = self.edits.push(Edit::Begin(i as u16));
    }
    /// Change a value from the GUI or an agent and tell the host.
    pub fn set_norm(&self, i: usize, n: f32) {
        self.store_norm(i, n);
        if self.held[i].load(Relaxed) != 0 {
            self.held[i].store(now_ms(), Relaxed);
        }
        let _ = self.edits.push(Edit::Set(i as u16, self.norm(i)));
    }
    pub fn end(&self, i: usize) {
        self.held[i].store(0, Relaxed);
        let _ = self.edits.push(Edit::End(i as u16));
    }
    /// Whether someone is moving this control in the plugin window right now. A gesture that has
    /// not moved for ten seconds no longer counts, in case a closing window never ended it.
    pub fn is_held(&self, i: usize) -> bool {
        let t = self.held[i].load(Relaxed);
        t != 0 && now_ms().saturating_sub(t) < 10_000
    }
    /// One complete gesture.
    pub fn edit_plain(&self, i: usize, p: f32) {
        self.begin(i);
        self.set_norm(i, self.specs[i].to_norm(p));
        self.end(i);
    }
    pub fn snapshot(&self) -> Vec<f32> {
        (0..self.specs.len()).map(|i| self.norm(i)).collect()
    }
    /// Restore a snapshot, telling the host only about values that really change.
    pub fn restore(&self, snap: &[f32]) {
        for (i, &v) in snap.iter().enumerate().take(self.specs.len()) {
            if (self.norm(i) - v).abs() > 1e-7 {
                self.begin(i);
                self.set_norm(i, v);
                self.end(i);
            }
        }
    }
}
