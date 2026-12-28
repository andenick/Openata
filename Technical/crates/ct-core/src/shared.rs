//! State shared between audio thread, GUI, host and agent bridge. Everything is lock-free.

use crate::{ParamSpec, camera::Bus, history::History, movement::{LOOP, Movement, Source}, viz::Viz};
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
    /// Whether this build contains the bridge at all.
    pub available: AtomicBool,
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
    pub clock: crate::clock::Clock,
    pub media: crate::media::Media,
    pub specs: &'static [ParamSpec],
    values: Vec<AtomicF32>,
    selector: Option<usize>,
    banks: Vec<AtomicF32>,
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
    movement: Mutex<Movement>,
    /// Something the host cannot see changed, and it has not been told that the session needs saving.
    pub unsaved: AtomicBool,
    /// A preset, undo or A/B changed many values at once: the host should read them all again. Three
    /// messages per knob would record automation for all of them.
    pub reread: AtomicBool,
    /// Newest movement settings on their way to the audio thread.
    pub(crate) movement_in: ArrayQueue<(Movement, Option<std::sync::Arc<Bus>>)>,
    /// Knob positions including movement, for drawing. Equal to the plain value while at rest.
    live: Vec<AtomicF32>,
    /// Set while someone looks at the movers, so their values are only worked out then.
    pub watching: AtomicBool,
    pub(crate) movers: Vec<AtomicF32>,
    pub recorder: Recorder,
}
/// Records one knob for one loop. Works for the mouse, for host automation and for Push encoders.
pub struct Recorder {
    /// One of [`recording`].
    pub state: AtomicU32,
    pub param: AtomicU32,
    pub beats: AtomicF32,
    pub bars: AtomicU32,
    pub base: AtomicF32,
    /// Where in the loop recording began, 0..1.
    pub start: AtomicF32,
    pub data: [AtomicF32; LOOP],
}
/// States of a [`Recorder`].
pub mod recording {
    pub const IDLE: u32 = 0;
    /// Waiting for the knob to move.
    pub const ARMED: u32 = 1;
    pub const RUNNING: u32 = 2;
    pub const DONE: u32 = 3;
}
type Waker = Box<dyn Fn() + Send + Sync>;

impl Shared {
    pub fn new(specs: &'static [ParamSpec]) -> Self {
        let selector = specs.iter().position(|s| s.is_selector());
        let modes = selector.map_or(0, |i| specs[i].host.unwrap().modes);
        let banks = (0..modes).flat_map(|m| specs.iter().map(move |s| {
            AtomicF32::new(s.default_in(m))
        })).collect();
        Self {
            specs, selector, banks,
            media: Default::default(),
            clock: Default::default(),
            values: specs.iter().map(|s| AtomicF32::new(s.to_norm(s.default))).collect(),
            edits: ArrayQueue::new(4096),
            revision: AtomicU64::new(1),
            viz: Viz::new(),
            snap: AtomicBool::new(true),
            reset_request: AtomicBool::new(false),
            history: Mutex::default(),
            agent: AgentStatus {
                available: AtomicBool::new(false),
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
            movement: Mutex::default(),
            unsaved: AtomicBool::new(false),
            reread: AtomicBool::new(false),
            movement_in: ArrayQueue::new(2),
            live: specs.iter().map(|s| AtomicF32::new(s.to_norm(s.default))).collect(),
            watching: AtomicBool::new(false),
            movers: Source::all().map(|_| AtomicF32::new(0.0)).collect(),
            recorder: Recorder {
                state: AtomicU32::new(recording::IDLE),
                param: AtomicU32::new(0),
                beats: AtomicF32::new(4.0),
                bars: AtomicU32::new(0),
                base: AtomicF32::new(0.0),
                start: AtomicF32::new(0.0),
                data: std::array::from_fn(|_| AtomicF32::new(0.0)),
            },
        }
    }
    pub fn movement(&self) -> Movement {
        *self.movement.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Replace the movement settings. From the window, the host's state or an agent; never from
    /// the audio thread, because the first use of the camera opens a file.
    pub fn set_movement(&self, m: Movement) {
        let bus = m.bus();
        // Pushed under the lock so that two callers cannot reach the audio thread in the wrong order.
        self.unsaved.store(true, Relaxed);
        let mut now = self.movement.lock().unwrap_or_else(|e| e.into_inner());
        *now = m;
        self.movement_in.force_push((m, bus));
        self.revision.fetch_add(1, Relaxed);
    }
    /// One undoable change.
    pub fn edit_movement(&self, label: &str, f: impl FnOnce(&mut Movement)) {
        self.checkpoint(label);
        let mut m = self.movement();
        f(&mut m);
        self.set_movement(m);
    }
    /// Position of a knob including movement, 0..1.
    pub fn live(&self, i: usize) -> f32 {
        self.live[i].get()
    }
    pub(crate) fn set_live(&self, i: usize, v: f32) {
        self.live[i].set(v);
    }
    /// Current output of a mover. Only kept up to date while `watching` is set.
    pub fn mover(&self, s: Source) -> f32 {
        Source::all().position(|x| x == s).map_or(0.0, |k| self.movers[k].get())
    }
    /// Wait for the knob to move, then record it for `beats` quarter notes.
    pub fn record_move(&self, i: usize, beats: f32) {
        self.arm_move(i, beats, 0)
    }
    pub fn record_bars(&self, i: usize, bars: u8) {
        if matches!(bars, 1 | 2 | 4 | 8) {
            self.arm_move(i, self.clock.beats_per_bar.get() * bars as f32, bars)
        }
    }
    fn arm_move(&self, i: usize, beats: f32, bars: u8) {
        let r = &self.recorder;
        r.param.store(i as u32, Relaxed);
        r.bars.store(bars as u32, Relaxed);
        r.beats.set(beats.clamp(0.25, 64.0));
        r.base.set(self.norm(i));
        r.state.store(recording::ARMED, std::sync::atomic::Ordering::Release);
    }
    /// Turns a finished recording into a loop that keeps playing, and puts the knob back. Call now
    /// and then from the window or a poll. Returns the knob if there was one.
    pub fn finish_recording(&self) -> Option<usize> {
        let r = &self.recorder;
        if r.state.compare_exchange(recording::DONE, recording::IDLE, std::sync::atomic::Ordering::AcqRel, Relaxed).is_err() {
            return None;
        }
        let (i, base) = (r.param.load(Relaxed) as usize, r.base.get());
        let mut data: [f32; LOOP] = std::array::from_fn(|k| (r.data[k].get() - base).clamp(-1.0, 1.0));
        // The knob ends somewhere else than it began: blend the last points into the first.
        let start = (r.start.get() * LOOP as f32) as usize % LOOP;
        let first = data[start];
        const BLEND: usize = 8;
        for k in 0..BLEND {
            let at = (start + LOOP - BLEND + k) % LOOP;
            let t = (k + 1) as f32 / (BLEND + 1) as f32;
            data[at] += (first - data[at]) * t;
        }
        // Undo must go back to where the knob was before it was moved.
        self.store_norm(i, base);
        self.checkpoint("Recorded move");
        let mut m = self.movement();
        m.looped = data;
        m.loop_beats = r.beats.get();
        m.loop_bars = r.bars.load(Relaxed) as u8;
        for r in &mut m.routes {
            if r.source == Source::Loop {
                *r = crate::Route { source: Source::None, param: 0, depth: 0.0 };
            }
        }
        m.connect(Source::Loop, i, 1.0);
        self.set_movement(m);
        self.begin(i);
        self.set_norm(i, base);
        self.end(i);
        Some(i)
    }
    /// The host wrapper installs this so pending edits reach the host even while audio is stopped.
    pub fn set_waker(&self, w: Option<Waker>) {
        *self.waker.lock().unwrap_or_else(|e| e.into_inner()) = w;
    }
    /// Call after making edits. Never from the audio thread.
    pub fn wake(&self) {
        if (!self.edits.is_empty() || self.unsaved.load(Relaxed) || self.reread.load(Relaxed))
            && let Some(w) = &*self.waker.lock().unwrap_or_else(|e| e.into_inner())
        {
            w();
        }
    }
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.specs.iter().position(|s| s.id == id)
    }
    pub fn norm(&self, i: usize) -> f32 {
        self.norm_in(i, self.mode())
    }
    pub fn mode(&self) -> usize {
        self.selector.map_or(0, |i| self.specs[i].to_plain(self.values[i].get()) as usize)
    }
    fn position(&self, i: usize, mode: usize) -> &AtomicF32 {
        if self.specs[i].host.is_some_and(|h| !h.defaults.is_empty()) {
            &self.banks[mode * self.specs.len() + i]
        } else {
            &self.values[i]
        }
    }
    pub(crate) fn norm_in(&self, i: usize, mode: usize) -> f32 {
        if self.selector == Some(i) {
            self.specs[i].to_norm(mode as f32)
        } else {
            self.position(i, mode).get()
        }
    }
    pub fn plain(&self, i: usize) -> f32 {
        self.specs[i].to_plain(self.norm(i))
    }
    /// Store a value without telling the host. For changes that came *from* the host.
    pub fn store_norm(&self, i: usize, n: f32) {
        if n.is_finite() {
            let mut n = n.clamp(0.0, 1.0);
            if self.selector == Some(i) {
                let s = &self.specs[i];
                let mode = s.to_plain(n) as usize;
                if mode >= s.host.unwrap().modes { return; }
                n = s.to_norm(mode as f32);
                if self.mode() != mode { self.reread.store(true, Relaxed); }
            }
            self.position(i, self.mode()).set(n);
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
        let mode = self.mode();
        let mut out: Vec<_> = (0..self.specs.len()).map(|i| self.norm_in(i, mode)).collect();
        out.extend(self.banks.iter().map(AtomicF32::get));
        out
    }
    /// Restore a snapshot, and have the host read all values again if any changed.
    pub fn restore(&self, snap: &[f32]) {
        let before = self.snapshot();
        if let Some(i) = self.selector && let Some(&v) = snap.get(i) { self.store_norm(i, v); }
        for (a, v) in self.banks.iter().zip(snap.iter().skip(self.specs.len())) {
            if v.is_finite() { a.set(v.clamp(0.0, 1.0)); }
        }
        for (i, &v) in snap.iter().enumerate().take(self.specs.len()) {
            if self.selector != Some(i) { self.store_norm(i, v); }
        }
        if self.snapshot() != before {
            self.unsaved.store(true, Relaxed);
            self.reread.store(true, Relaxed);
        }
    }
}
