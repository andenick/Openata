//! What one instance saw the host do. Written from any thread without locks, read by the window.

use crate::plugins::probe::{KNOBS, MODES};
use ct_core::Shared;
use std::{
    fmt::Write as _,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed},
    },
    time::Instant,
};

pub struct Level(AtomicU32);
impl Level {
    fn new(v: f32) -> Self {
        Self(AtomicU32::new(v.to_bits()))
    }
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }
    pub fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Relaxed);
    }
}

macro_rules! numbers {
    ($($id:ident $text:literal,)*) => {
        /// The numbers that are kept.
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum N { $($id),* }
        const NUMBERS: &[(N, &str)] = &[$((N::$id, $text)),*];
    };
}
numbers! {
    ActivateMain "activate, main thread",
    ActivateOther "activate, other thread",
    DeactivateMain "deactivate, main thread",
    DeactivateOther "deactivate, other thread",
    StartMain "start_processing, main thread",
    StartOther "start_processing, other thread",
    StopMain "stop_processing, main thread",
    StopOther "stop_processing, other thread",
    ResetMain "reset, main thread",
    ResetOther "reset, other thread",
    Rate "sample rate",
    ToldMin "smallest block announced",
    ToldMax "largest block announced",
    Blocks "process calls",
    BlocksMain "process calls, main thread",
    Threads "changes of the process thread",
    Stopped "process calls while stopped",
    Smallest "smallest block",
    Largest "largest block",
    Uneven "blocks not a multiple of 32",
    Empty "blocks of 0 samples",
    FlushAudio "flush instead of process, audio side",
    FlushMain "flush, main side",
    MostEvents "most events in one block",
    Notes "note ons",
    NotesWithId "note ons with a note id",
    NoteChannels "note channels, bit mask",
    LastId "last note id + 1",
    LastChannel "last note channel, 1 to 16",
    LastKey "last note key",
    Tuning "note expression tuning",
    Pressure "note expression pressure",
    Brightness "note expression brightness",
    Expression "note expression, other kinds",
    ExpressionWithId "note expressions with a note id",
    ExpressionChannels "note expression channels, bit mask",
    MidiBend "MIDI pitch bend",
    MidiPressure "MIDI channel pressure",
    MidiPoly "MIDI poly pressure",
    MidiSlide "MIDI CC 74",
    MidiOther "MIDI, other",
    MidiChannels "MIDI channels, bit mask",
    DelayByRestart "delay changes through a restart",
    DelayWithout "delay changes told without a restart",
    GapUs "last gap, microseconds",
    WorstGapUs "worst gap, microseconds",
    JumpSamples "song samples skipped in the last gap",
    PauseUs "longest pause without a restart of ours, microseconds",
    ModeByHost "mode changes from the host",
    ModeByWindow "mode changes from our window",
    Told "times the host was told after a mode change",
    TextsAsked "knob texts asked since the last mode change",
    SideBlocks "blocks with a sidechain",
    NullIn "blocks with an input that has no address",
    OutsGiven "outputs with a buffer, bit mask",
    OutsNull "outputs without an address, bit mask",
    DropOwner "window is ready for drops (1 yes, 2 refused)",
    DragsIn "drags that entered the window",
    Drops "drops",
    DroppedFiles "files in the last drop",
}

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u64)]
pub enum Call {
    Activate,
    Deactivate,
    Start,
    Stop,
    Reset,
    FirstBlock,
}
const CALLS: [&str; 6] = ["activate", "deactivate", "start", "stop", "reset", "first block"];
const LOG: usize = 64;

pub struct Knob {
    pub writes: AtomicU32,
    pub since_mode: AtomicU32,
    /// What the host last sent, 0..1.
    pub last: Level,
    /// Where the knob stood just before and just after the mode changed.
    pub before: Level,
    pub after: Level,
}

pub struct Record {
    pub name: &'static str,
    pub state: Arc<Shared>,
    pub host: Mutex<String>,
    main: usize,
    born: Instant,
    numbers: [AtomicU64; NUMBERS.len()],
    log: [AtomicU64; LOG],
    logged: AtomicUsize,
    pub knobs: [Knob; KNOBS],
    pub mode: AtomicU32,
    /// Knob positions kept for each mode.
    pub own: [[Level; KNOBS]; MODES.len()],
    /// 0 is "Knob 1" to "Knob 8"; above that, names after the mode with this number less one.
    pub names: AtomicU32,
    /// A mode picked in our window, plus one, until the host has heard of it.
    pub picked: AtomicU32,
    /// When the last block ended, and the song position after it, or 0.
    pub ended: AtomicU64,
    pub song: AtomicU64,
    pub side_peak: Level,
    /// Shown in the window only, never in the report: it can hold a person's name.
    pub dropped: Mutex<String>,
    pub formats: Mutex<String>,
    /// What our window says about the last report.
    pub said: Mutex<String>,
}

/// A number for the calling thread. Neither locks nor allocates.
pub fn thread() -> usize {
    thread_local!(static HERE: u8 = const { 0 });
    HERE.with(|h| std::ptr::from_ref(h) as usize)
}

static ALL: Mutex<Vec<Weak<Record>>> = Mutex::new(vec![]);
/// Every open probe, newest last.
fn open() -> Vec<Arc<Record>> {
    ALL.lock().unwrap_or_else(|e| e.into_inner()).iter().filter_map(Weak::upgrade).collect()
}

impl Record {
    /// Call on the main thread.
    pub fn new(name: &'static str, state: Arc<Shared>) -> Arc<Self> {
        let f = Level::new;
        let me = Arc::new(Self {
            name,
            state,
            host: Mutex::default(),
            main: thread(),
            born: Instant::now(),
            numbers: std::array::from_fn(|_| AtomicU64::new(0)),
            log: std::array::from_fn(|_| AtomicU64::new(0)),
            logged: AtomicUsize::new(0),
            knobs: std::array::from_fn(|_| Knob { writes: AtomicU32::new(0), since_mode: AtomicU32::new(0), last: f(-1.0), before: f(0.0), after: f(0.0) }),
            mode: AtomicU32::new(0),
            // The modes start far apart, so that a pull back can be seen.
            own: std::array::from_fn(|m| std::array::from_fn(|k| f(0.1 + 0.2 * ((m + k) % 5) as f32))),
            names: AtomicU32::new(0),
            picked: AtomicU32::new(0),
            ended: AtomicU64::new(0),
            song: AtomicU64::new(0),
            side_peak: f(0.0),
            dropped: Mutex::default(),
            formats: Mutex::default(),
            said: Mutex::default(),
        });
        let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|r| r.strong_count() > 0);
        all.push(Arc::downgrade(&me));
        me
    }
    /// The one that belongs to a window, which knows only its state.
    pub fn of(state: &Shared) -> Option<Arc<Self>> {
        open().into_iter().find(|r| std::ptr::eq(&*r.state, state))
    }
    /// The newest one that was made on this thread.
    #[cfg(test)]
    pub fn newest_here() -> Arc<Self> {
        open().into_iter().rfind(|r| r.on_main()).unwrap()
    }
    pub fn get(&self, n: N) -> u64 {
        self.numbers[n as usize].load(Relaxed)
    }
    pub fn set(&self, n: N, v: u64) {
        self.numbers[n as usize].store(v, Relaxed);
    }
    pub fn add(&self, n: N) {
        self.numbers[n as usize].fetch_add(1, Relaxed);
    }
    pub fn raise(&self, n: N, v: u64) {
        self.numbers[n as usize].fetch_max(v, Relaxed);
    }
    /// For a smallest value; 0 means none yet.
    pub fn lower(&self, n: N, v: u64) {
        if self.get(n) == 0 || v < self.get(n) {
            self.set(n, v);
        }
    }
    pub fn mark(&self, n: N, bit: u16) {
        self.numbers[n as usize].fetch_or(1 << (bit & 63), Relaxed);
    }
    pub fn on_main(&self) -> bool {
        thread() == self.main
    }
    pub fn micros(&self) -> u64 {
        self.born.elapsed().as_micros() as u64
    }
    pub fn call(&self, c: Call) {
        let main = self.on_main();
        let pair = match c {
            Call::Activate => Some((N::ActivateMain, N::ActivateOther)),
            Call::Deactivate => Some((N::DeactivateMain, N::DeactivateOther)),
            Call::Start => Some((N::StartMain, N::StartOther)),
            Call::Stop => Some((N::StopMain, N::StopOther)),
            Call::Reset => Some((N::ResetMain, N::ResetOther)),
            Call::FirstBlock => None,
        };
        if let Some((here, there)) = pair {
            self.add(if main { here } else { there });
        }
        let i = self.logged.fetch_add(1, Relaxed) % LOG;
        self.log[i].store(self.micros() << 4 | (c as u64) << 1 | main as u64, Relaxed);
    }
    /// Newest last.
    pub fn calls(&self, most: usize) -> Vec<String> {
        let n = self.logged.load(Relaxed);
        let one = |i: usize| {
            let v = self.log[i % LOG].load(Relaxed);
            let who = if v & 1 == 1 { "main" } else { "other" };
            format!("{:.1} ms {} ({who})", (v >> 4) as f64 / 1000.0, CALLS[(v >> 1 & 7) as usize % CALLS.len()])
        };
        (n.saturating_sub(most.min(LOG))..n).map(one).collect()
    }
    pub fn activates(&self) -> u64 {
        self.get(N::ActivateMain) + self.get(N::ActivateOther)
    }
    pub fn gap_text(&self) -> String {
        format!("{:.1} ms", self.get(N::GapUs) as f64 / 1000.0)
    }
    /// Knobs that the host moved back to where they were before the mode changed.
    pub fn pulled_back(&self) -> usize {
        let near = |a: f32, b: f32| (a - b).abs() < 0.005;
        let back = |k: &&Knob| k.since_mode.load(Relaxed) > 0 && near(k.last.get(), k.before.get()) && !near(k.before.get(), k.after.get());
        self.knobs.iter().filter(back).count()
    }
    pub fn from_host(&self, knob: usize, v: f32) {
        let k = &self.knobs[knob];
        k.writes.fetch_add(1, Relaxed);
        k.since_mode.fetch_add(1, Relaxed);
        k.last.set(v);
    }
    /// Start counting again, for a clean second try. What the host said once stays.
    pub fn clear(&self) {
        for (n, _) in NUMBERS {
            if !matches!(n, N::Rate | N::ToldMin | N::ToldMax | N::DropOwner) {
                self.set(*n, 0);
            }
        }
        for k in &self.knobs {
            k.writes.store(0, Relaxed);
            k.since_mode.store(0, Relaxed);
        }
        self.logged.store(0, Relaxed);
    }
    fn report(&self, out: &mut String) {
        let text = |m: &Mutex<String>| m.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let _ = writeln!(out, "\n== {}\nhost: {}\nmode: {}", self.name, text(&self.host), MODES[self.mode.load(Relaxed) as usize].0);
        for (n, t) in NUMBERS {
            let _ = writeln!(out, "{t}: {}", self.get(*n));
        }
        let _ = writeln!(out, "loudest sidechain sample: {:.4}", self.side_peak.get());
        let _ = writeln!(out, "clipboard formats of the last drag: {}", text(&self.formats));
        let _ = writeln!(out, "knobs pulled back after the last mode change: {}", self.pulled_back());
        for (i, k) in self.knobs.iter().enumerate() {
            let (all, since) = (k.writes.load(Relaxed), k.since_mode.load(Relaxed));
            let _ = writeln!(
                out,
                "knob {}: {all} writes from the host, {since} since the mode change, last {:.3}, before {:.3}, after {:.3}",
                i + 1,
                k.last.get(),
                k.before.get(),
                k.after.get()
            );
        }
        let _ = writeln!(out, "last calls: {}", self.calls(LOG).join(", "));
    }
}

/// Every open probe in one text. Holds no path and no name of a person.
pub fn report() -> String {
    let all = open();
    let mut out = format!("Openata Probe {}, {} {}, {} open\n", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH, all.len());
    all.iter().for_each(|r| r.report(&mut out));
    out
}
