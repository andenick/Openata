//! Runs a [`Processor`] in short chunks with smoothed parameters. The host wrapper and the offline
//! renderer both use this, so what an agent measures offline is what the DAW plays.

use crate::movement::{LOOP, Movers};
use crate::shared::recording;
use crate::{Capture, Family, Kind, ParamSpec, PluginDef, Shared, Source, viz::Viz};
use std::sync::{Arc, atomic::Ordering::Relaxed};

/// Longest chunk a processor ever sees.
pub const CHUNK: usize = 32;
pub const MAX_NOTES_PER_BLOCK: usize = 1024;
/// A plugin rests once it has been quiet this long, or for its tail if that is longer. By then
/// slow releases, level riders and loudness memories are back where silence leaves them.
const REST_AFTER_S: f32 = 30.0;
/// Output below this is silence, -120 dBFS.
const INAUDIBLE: f32 = 1e-6;
/// Input above this wakes a plugin, -160 dBFS: low enough that 60 dB of gain cannot make a step of it.
const NOTHING: f32 = 1e-8;
/// How long the last sound takes to fade after [`Engine::stop`].
const STOP_S: f32 = 0.003;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note {
    On { key: u8, vel: f32, ch: u8 },
    Off { key: u8, vel: f32, ch: u8 },
    /// In semitones. `key: None` bends the whole channel; channel 0 without a key bends everything.
    Bend { semis: f32, ch: u8, key: Option<u8> },
    /// 0..=1.
    Pressure { v: f32, ch: u8, key: Option<u8> },
    /// MPE slide / CC74, 0..=1.
    Timbre { v: f32, ch: u8, key: Option<u8> },
    Cc { cc: u8, v: f32, ch: u8 },
    /// All notes off (CC 123): the pedal and every key go up. Notes end as they do when played,
    /// with their release, and drums and echoes ring on.
    AllOff,
    /// All sound off (CC 120). [`Engine::stop`] sees to it for every instrument, so no processor ever
    /// receives it, only `AllOff` in its place.
    SoundOff,
}

impl Note {
    pub fn releases(self) -> bool {
        matches!(self, Self::Off { .. } | Self::SoundOff | Self::AllOff)
            || matches!(self, Self::Cc { cc: 64 | 66 | 69, v, .. } if v < 0.5)
    }
    pub fn expendable(self) -> bool {
        !self.releases() && !matches!(self, Self::On { .. })
    }
}

/// Make room at one sample boundary. Split different timestamps before calling this.
/// Exhausting the buffer with key events alone must still leave a way to silence them.
pub fn admit<T>(queue: &mut Vec<T>, note: Note, get: impl Fn(&T) -> Note) -> Option<Note> {
    if queue.len() == MAX_NOTES_PER_BLOCK {
        if note.expendable() {
            return None;
        }
        if let Some(i) = queue.iter().rposition(|e| get(e).expendable()) {
            queue.remove(i);
        } else if note.releases() {
            queue.clear();
            return Some(Note::SoundOff);
        } else {
            return None;
        }
    }
    Some(note)
}

#[derive(Clone, Copy, Debug)]
pub struct Timed {
    /// Sample offset: within the host block for input, within the chunk for `Ctx::midi_out`.
    pub at: u32,
    pub note: Note,
}

#[derive(Clone, Copy, Debug)]
pub struct Transport {
    pub playing: bool,
    pub bpm: f64,
    /// Quarter notes. Song position while playing; keeps counting freely while stopped.
    pub beat: f64,
    pub beats_per_bar: f64,
}
impl Default for Transport {
    fn default() -> Self {
        Self { playing: false, bpm: 120.0, beat: 0.0, beats_per_bar: 4.0 }
    }
}

/// Linear glide across one chunk. Call [`Ramp::tick`] once per sample.
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    v: f32,
    step: f32,
}
impl Ramp {
    pub fn new(from: f32, to: f32, n: usize) -> Self {
        Self { v: from, step: (to - from) / n.max(1) as f32 }
    }
    #[inline]
    #[must_use]
    pub fn tick(&mut self) -> f32 {
        self.v += self.step;
        self.v
    }
}

struct Smooth {
    /// Where the knob is, gliding towards the stored value.
    norm: f32,
    /// How far movement pushed it in the last chunk.
    push: f32,
    /// Lowest and highest push since the plugin fell silent.
    tried: (f32, f32),
    prev: f32,
    now: f32,
    changed: bool,
}

/// Everything a processor may look at or write to during one chunk, besides the audio itself.
pub struct Ctx<'a> {
    pub sr: f32,
    /// Samples in this chunk, 1..=32.
    pub n: usize,
    pub transport: Transport,
    /// Notes that start exactly at this chunk: chunks are split so events land on sample 0.
    pub notes: &'a [Note],
    /// Sidechain audio if the host routes one, else `None`.
    pub sidechain: Option<(&'a [f32], &'a [f32])>,
    /// Notes to send, with offsets inside this chunk. Only `Kind::Midi` plugins reach the host.
    pub midi_out: &'a mut Vec<Timed>,
    pub viz: &'a Viz,
    params: &'a [Smooth],
}
impl Ctx<'_> {
    /// Smoothed base value before movement.
    pub fn base_norm(&self, i: usize) -> f32 { self.params[i].norm }
    pub fn offset(&self, i: usize) -> f32 { self.params[i].push }
    /// Position after smoothing and movement, without a round trip through display units.
    #[inline]
    pub fn norm(&self, i: usize) -> f32 {
        let p = &self.params[i];
        (p.norm + p.push).clamp(0.0, 1.0)
    }
    /// Smoothed value in real units at the end of this chunk.
    #[inline]
    pub fn get(&self, i: usize) -> f32 {
        self.params[i].now
    }
    /// Per-sample glide in real units. Use for anything that would otherwise click.
    #[inline]
    pub fn ramp(&self, i: usize) -> Ramp {
        Ramp::new(self.params[i].prev, self.params[i].now, self.n)
    }
    /// Like [`Self::ramp`], for a parameter in dB, yielding linear gain.
    #[inline]
    pub fn ramp_db(&self, i: usize) -> Ramp {
        let g = |d: f32| 10f32.powf(d * 0.05);
        let (a, b) = (g(self.params[i].prev), if self.params[i].changed { g(self.params[i].now) } else { 0.0 });
        Ramp::new(a, if self.params[i].changed { b } else { a }, self.n)
    }
    /// True if the value moved in this chunk (always true in the first one after a reset).
    #[inline]
    pub fn changed(&self, i: usize) -> bool {
        self.params[i].changed
    }
    pub fn any_changed(&self, idx: &[usize]) -> bool {
        idx.iter().any(|&i| self.params[i].changed)
    }
    #[inline]
    pub fn on(&self, i: usize) -> bool {
        self.params[i].now >= 0.5
    }
    #[inline]
    pub fn choice(&self, i: usize) -> usize {
        self.params[i].now as usize
    }
    #[inline]
    pub fn int(&self, i: usize) -> i32 {
        self.params[i].now as i32
    }
    /// Beat position of sample `i` in this chunk.
    #[inline]
    pub fn beat_at(&self, i: usize) -> f64 {
        self.transport.beat + i as f64 * self.transport.bpm / 60.0 / self.sr as f64
    }
}

/// The DSP of one plugin. No allocation, locking or panicking inside `process`.
pub trait Processor: Send {
    /// Apply any output ceiling to a reset tail mixed with the next attack.
    fn finish_overlap(&self, _left: &mut [f32], _right: &mut [f32]) {}
    /// Opt in to one project-local sample. Return the same slot for the engine's lifetime.
    fn recording(&mut self) -> Option<&mut Option<Arc<crate::media::Sample>>> { None }
    /// Called before processing and whenever the sample rate changes. Allocate here.
    fn prepare(&mut self, sample_rate: f32);
    /// Return to the state right after `prepare`.
    fn reset(&mut self);
    /// For work that comes once in many blocks, such as a Fourier transform: from the next `reset` on,
    /// begin `samples` into that cycle. Hosts give each copy another value, or all copies would do
    /// this work in the same block after a reset. Offline renders never call it and begin at 0, so they
    /// stay the same. False means that there is no such cycle, or that this does not help.
    fn set_start(&mut self, _samples: usize) -> bool {
        false
    }
    /// Effects read and overwrite `l`/`r` in place. Instruments receive silence and write into it.
    /// Both slices have length `ctx.n`.
    fn process(&mut self, ctx: &mut Ctx, l: &mut [f32], r: &mut [f32]);
    /// Whether a level follower should listen to the connected sidechain.
    /// In a multimode device only the active sources affect this choice.
    fn follows_sidechain(&self, _params: &dyn Fn(usize) -> f32) -> bool {
        true
    }
    /// In samples. Read after `prepare`; if it depends on a parameter, take it from `shared`
    /// through [`Processor::latency_for`] instead.
    fn latency(&self) -> usize {
        0
    }
    /// Override if latency depends on settings. The host is told to restart when it changes.
    fn latency_for(&self, _params: &dyn Fn(usize) -> f32) -> usize {
        self.latency()
    }
    /// Seconds of sound after the input stops. Also the longest pause after which a sound may still
    /// come back, such as an echo: a plugin that was quiet for longer is not run until something
    /// comes in. See [`Engine::rest`].
    fn tail(&self) -> f32 {
        1.0
    }
}

/// Makes the CPU treat vanishingly small numbers as zero while it lives. Decaying filters and
/// reverbs otherwise become several times slower as they fall silent.
pub struct FlushDenormals(u64);
impl FlushDenormals {
    #[allow(deprecated, clippy::new_without_default)]
    pub fn new() -> Self {
        #[cfg(target_arch = "x86_64")]
        // SAFETY: SSE is part of x86_64, and only the two denormal flags change.
        unsafe {
            use std::arch::x86_64::{_mm_getcsr, _mm_setcsr};
            let old = _mm_getcsr();
            _mm_setcsr(old | 0x8040);
            Self(old as u64)
        }
        #[cfg(target_arch = "aarch64")]
        // SAFETY: FPCR is readable and writable from user code, and only the FZ bit changes.
        unsafe {
            let old: u64;
            std::arch::asm!("mrs {}, fpcr", out(reg) old);
            std::arch::asm!("msr fpcr, {}", in(reg) old | (1 << 24));
            Self(old)
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        Self(0)
    }
}
impl Drop for FlushDenormals {
    #[allow(deprecated)]
    fn drop(&mut self) {
        #[cfg(target_arch = "x86_64")]
        // SAFETY: restores the value read in `new`.
        unsafe {
            std::arch::x86_64::_mm_setcsr(self.0 as u32)
        }
        #[cfg(target_arch = "aarch64")]
        // SAFETY: restores the value read in `new`.
        unsafe {
            std::arch::asm!("msr fpcr, {}", in(reg) self.0)
        }
    }
}

/// Largest magnitude. Eight running maxima, because a single one is worked out sample by sample.
fn peak(x: &[f32]) -> f32 {
    let (lanes, rest) = x.as_chunks::<8>();
    let mut top = [0.0f32; 8];
    for c in lanes {
        for (t, v) in top.iter_mut().zip(c) {
            *t = if v.abs() > *t { v.abs() } else { *t };
        }
    }
    rest.iter().chain(&top).fold(0.0, |a, v| a.max(v.abs()))
}
/// Looks at every sample, which is faster than stopping at the first bad one.
fn all_finite(x: &[f32]) -> bool {
    !x.iter().fold(false, |bad, v| bad | !v.is_finite())
}

fn heard(x: Option<(&[f32], &[f32])>) -> bool {
    x.is_some_and(|(a, b)| peak(a).max(peak(b)) > NOTHING)
}

pub struct Engine {
    pub def: &'static PluginDef,
    pub shared: Arc<Shared>,
    proc: Box<dyn Processor>,
    delivery: Option<Arc<crate::media::Delivery>>,
    params: Vec<Smooth>,
    sr: f32,
    first: bool,
    free_beat: f64,
    notes: Vec<Note>,
    chunk_out: Vec<Timed>,
    peaks: [f32; 4],
    capture: Option<Arc<Capture>>,
    cap_pos: usize,
    movers: Movers,
    /// Movement was active, so knobs must be put back when it stops.
    moving: bool,
    /// Loop position and fraction of a cycle left of a running knob recording.
    rec: (usize, f64),
    /// Samples since anything was heard, played or changed.
    silent: u64,
    /// `Shared::revision` and the transport's state in the last block.
    seen: (u64, bool),
    /// The last block's, for [`Self::stop`].
    transport: Transport,
    /// What an instrument still had to say when it was stopped, and how much of that is out.
    fade: [Vec<f32>; 2],
    faded: usize,
}

#[inline]
fn is_smoothed(s: &ParamSpec) -> bool {
    s.smooth_ms > 0.0 && s.steps().is_none()
}

impl Smooth {
    fn update(&mut self, s: &ParamSpec, target: f32, push: f32, first: bool, snap: bool, seconds: f32) {
        let p = self;
            p.prev = p.now;
            if p.norm == target && p.push == push && !first {
                p.changed = false;
                return;
            }
            if snap || !is_smoothed(s) {
                p.norm = target;
            } else if p.norm != target {
                let k = 1.0 - (-(seconds) / (s.smooth_ms * 1e-3)).exp();
                p.norm += (target - p.norm) * k;
                if (p.norm - target).abs() < 2e-5 {
                    p.norm = target;
                }
            }
            p.push = push;
            p.tried = (p.tried.0.min(push), p.tried.1.max(push));
            let at = (p.norm + push).clamp(0.0, 1.0);

            let v = s.to_plain(at);
            p.changed = first || v != p.now;
            p.now = v;
            if first || !is_smoothed(s) {
                p.prev = v;
            }
    }
}

/// Reuse the host chunk, transport, movement and meters while giving each child
/// processor its original parameter units, smoothing and allocation-free state.
pub struct Stage {
    pub def: &'static PluginDef,
    pub processor: Box<dyn Processor>,
    params: Vec<Smooth>,
    first: bool,
}
impl Stage {
    pub fn new(def: &'static PluginDef) -> Self {
        let params = def.params.iter().map(|_| Smooth { norm: 0., push: 0., tried: (0., 0.), prev: 0., now: 0., changed: true }).collect();
        Self { def, processor: (def.new)(), params, first: true }
    }
    pub fn reset(&mut self) {
        self.processor.reset();
        self.first = true;
    }
    pub fn render(&mut self, ctx: &Ctx, notes: &[Note], l: &mut [f32], r: &mut [f32], out: &mut Vec<Timed>, knob: impl Fn(usize) -> (f32,f32)) {
        for (i,(p,s)) in self.params.iter_mut().zip(self.def.params).enumerate() {
            let (base, offset) = knob(i);
            p.update(s, base, offset, self.first, self.first, ctx.n as f32 / ctx.sr);
        }
        self.first = false;
        out.clear();
        let mut child = Ctx {
            sr: ctx.sr, n: ctx.n, notes, transport: ctx.transport, viz: ctx.viz,
            sidechain: if self.def.sidechain { ctx.sidechain } else { None },
            midi_out: out, params: &self.params,
        };
        self.processor.process(&mut child, l, r);
    }
}

impl Engine {
    pub fn new(def: &'static PluginDef, shared: Arc<Shared>) -> Self {
        // A host makes a new engine whenever it restarts the plugin, and movement has to go on then.
        let mut movers = Movers::new(def.params.len());
        movers.set = shared.movement();
        if let Some(b) = movers.set.bus() {
            movers.set_bus(b);
        }
        let params = def.params.iter().map(|_| Smooth { norm: 0.0, push: 0.0, tried: (0.0, 0.0), prev: 0.0, now: 0.0, changed: true }).collect();
        let mut proc = (def.new)();
        let delivery = proc.recording().map(|slot| shared.media.activate(slot));
        Self {
            def,
            shared,
            proc,
            delivery,
            params,
            sr: 48_000.0,
            first: true,
            free_beat: 0.0,
            notes: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
            chunk_out: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
            peaks: [0.0; 4],
            capture: None,
            cap_pos: 0,
            movers,
            moving: false,
            rec: (0, 0.0),
            silent: 0,
            seen: (0, false),
            transport: Transport::default(),
            fade: Default::default(),
            faded: 0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.faded = if self.def.kind == Kind::Instrument { (STOP_S * sr) as usize } else { 0 };
        self.fade = [vec![0.0; self.faded], vec![0.0; self.faded]];
        self.shared.viz.sample_rate.set(sr);
        self.proc.prepare(sr);
        self.first = true;
    }
    /// See [`Processor::set_start`]. Call it right after [`Self::prepare`].
    pub fn set_start(&mut self, samples: usize) -> bool {
        let does = self.proc.set_start(samples);
        self.reset();
        does
    }
    /// Discard activation warm-up time before the first real host buffer.
    pub fn rewind_clock(&mut self) {
        self.free_beat = 0.;
    }
    /// Back to the state right after [`Self::prepare`], silent at once.
    pub fn reset(&mut self) {
        self.faded = self.fade[0].len();
        self.start_over();
    }
    /// All sound off, and a host's reset between two blocks. The same as [`Self::reset`], with pedal,
    /// bends and wheel at rest, but an instrument's last sound, echoes and room included, fades
    /// within 3 ms instead of clicking. For that the old state plays on under the new one, so notes
    /// may follow at once.
    pub fn stop(&mut self) {
        self.stop_at(Transport { beat: self.free_beat, ..self.transport });
    }
    fn stop_at(&mut self, transport: Transport) {
        let len = self.fade[0].len();
        self.notes.clear();
        // Hosts send one message for each of the 16 channels: after the first there is nothing left to fade.
        if len > 0 && !self.first {
            let mut fade = std::mem::take(&mut self.fade);
            for x in &mut fade {
                x.copy_within(self.faded.., 0);
                x[len - self.faded..].fill(0.0);
            }
            self.faded = 0;
            for pos in (0..len).step_by(CHUNK) {
                let n = CHUNK.min(len - pos);
                let mut x = [[0.0; CHUNK]; 2];
                let [l, r] = &mut x;
                self.chunk(transport, None, &mut l[..n], &mut r[..n]);
                for (old, x) in fade.iter_mut().zip(&x) {
                    for (i, (o, x)) in old[pos..pos + n].iter_mut().zip(x).enumerate() {
                        *o += x * (0.5 + 0.5 * (std::f32::consts::PI * (pos + i + 1) as f32 / len as f32).cos());
                    }
                }
            }
            self.fade = fade;
        }
        self.start_over();
    }
    fn start_over(&mut self) {
        self.proc.reset();
        self.movers.reset();
        self.first = true;
        self.silent = 0;
        self.shared.viz.monitor(Note::AllOff);
        for k in &self.shared.viz.keys {
            k.store(0, Relaxed);
        }
    }
    pub fn latency(&self) -> usize {
        self.proc.latency_for(&|i| self.shared.plain(i))
    }
    pub fn tail(&self) -> f32 {
        self.proc.tail()
    }

    fn update_params(&mut self, n: usize) {
        let snap = self.shared.snap.swap(false, Relaxed) || self.first;
        let mode = self.shared.mode();
        for (i, (p, s)) in self.params.iter_mut().zip(self.def.params).enumerate() {
            let target = self.shared.norm_in(i, mode);
            let push = if self.moving && !s.is_selector() { self.movers.offsets[i] } else { 0.0 };
            p.update(s, target, push, self.first, snap, n as f32 / self.sr);
            self.shared.set_live(i, (p.norm + p.push).clamp(0.,1.));
        }
        self.first = false;
    }

    /// Follow the knob being recorded.
    fn record_move(&mut self, n: usize, transport: &Transport) {
        let r = &self.shared.recorder;
        let state = r.state.load(Relaxed);
        if state != recording::ARMED && state != recording::RUNNING {
            return;
        }
        let v = self.shared.norm((r.param.load(Relaxed) as usize).min(self.def.params.len() - 1));
        let bars = r.bars.load(Relaxed);
        let beats = if bars == 0 { r.beats.get() as f64 } else { transport.beats_per_bar * bars as f64 };
        let at = ((transport.beat / beats).rem_euclid(1.0) * LOOP as f64) as usize % LOOP;
        if state == recording::ARMED {
            if (v - r.base.get()).abs() < 0.003 {
                return;
            }
            r.start.set(at as f32 / LOOP as f32);
            self.rec = (at, 1.0);
            r.data[at].set(v);
            r.state.store(recording::RUNNING, Relaxed);
            return;
        }
        // A loop point can be shorter than a chunk, so fill the ones that were passed.
        while self.rec.0 != at {
            self.rec.0 = (self.rec.0 + 1) % LOOP;
            r.data[self.rec.0].set(v);
        }
        self.rec.1 -= n as f64 * transport.bpm / (60.0 * self.sr as f64 * beats);
        if self.rec.1 <= 0.0 {
            r.state.store(recording::DONE, std::sync::atomic::Ordering::Release);
        }
    }

    /// The processor's next chunk, with what is in `self.notes`.
    fn chunk(&mut self, transport: Transport, sidechain: Option<(&[f32], &[f32])>, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        self.update_params(n);
        self.chunk_out.clear();
        let mut ctx = Ctx {
            sr: self.sr,
            n,
            transport,
            notes: &self.notes,
            sidechain,
            midi_out: &mut self.chunk_out,
            viz: &self.shared.viz,
            params: &self.params,
        };
        self.proc.process(&mut ctx, l, r);
        if !(all_finite(l) && all_finite(r)) {
            l.fill(0.0);
            r.fill(0.0);
            self.proc.reset();
            self.shared.viz.faults.fetch_add(1, Relaxed);
        }
    }

    /// Process one host block in place. `events` must be sorted by `at`. Notes a MIDI plugin sends
    /// are appended to `out` with offsets inside the block. Never allocates if `out` has room.
    pub fn process(
        &mut self,
        l: &mut [f32],
        r: &mut [f32],
        sidechain: Option<(&[f32], &[f32])>,
        events: &[Timed],
        mut transport: Transport,
        out: &mut Vec<Timed>,
    ) {
        let _fast = FlushDenormals::new();
        let total = l.len().min(r.len());
        if self.shared.reset_request.swap(false, Relaxed) {
            self.reset();
        }
        if let Some(next) = self.delivery.as_ref().filter(|f| !f.retired.is_full()).and_then(|f| f.incoming.pop()) {
            // Fade held keys with the old recording before swapping. The single
            // producer drains the return queue on each new request.
            self.stop();
            let old = std::mem::replace(self.proc.recording().unwrap(), next);
            if let Some(old) = old {
                let result = self.delivery.as_ref().unwrap().retired.push(old);
                debug_assert!(result.is_ok());
            }
        }
        let shared = self.shared.clone();
        let viz = &shared.viz;
        let now = (shared.revision.load(Relaxed), transport.playing);
        let mut quiet = std::mem::replace(&mut self.seen, now) == now && events.is_empty();
        while let Some((m, bus)) = shared.movement_in.pop() {
            self.movers.set = m;
            if let Some(b) = bus.filter(|_| !self.movers.has_bus()) {
                // Never the last owner: the process keeps one for good.
                self.movers.set_bus(b);
            }
        }
        let watching = shared.watching.load(Relaxed);
        let was_moving = std::mem::replace(&mut self.moving, !self.movers.set.is_idle());
        let run_movers = self.moving || was_moving || watching;
        self.keep_time(&mut transport, total);
        for x in [&mut l[..total], &mut r[..total]] {
            if !all_finite(x) {
                x.iter_mut().filter(|x| !x.is_finite()).for_each(|x| *x = 0.0);
            }
        }
        if self.def.kind == Kind::Effect {
            viz.in_l.extend(&l[..total]);
            viz.in_r.extend(&r[..total]);
        }
        if let Some((a, _)) = sidechain {
            viz.sidechain.extend(&a[..total.min(a.len())]);
        }
        quiet &= self.meter(0, [&l[..total], &r[..total]]) <= NOTHING && !heard(sidechain);
        if self.capture.is_none()
            && let Some(c) = shared.capture.pop()
        {
            c.sample_rate.set(self.sr);
            self.cap_pos = 0;
            self.capture = Some(c);
        }
        self.record(0, l, r, total);

        let detector = if run_movers && sidechain.is_some() && self.proc.follows_sidechain(&|i| self.shared.plain(i)) {
            sidechain
        } else {
            None
        };
        let beats_per_sample = transport.bpm / 60.0 / self.sr as f64;
        let start_beat = transport.beat;
        let (mut pos, mut ev) = (0usize, 0usize);
        while pos < total {
            self.notes.clear();
            transport.beat = start_beat + pos as f64 * beats_per_sample;
            while ev < events.len() && events[ev].at as usize <= pos {
                if let Some(mut note) = admit(&mut self.notes, events[ev].note, |n| *n) {
                    if note == Note::SoundOff {
                        if self.def.kind == Kind::Instrument { self.stop_at(transport); }
                        note = Note::AllOff;
                    }
                    self.notes.push(note);
                }
                ev += 1;
            }
            for note in &self.notes {
                viz.monitor(*note);
                self.movers.note(note, transport.beat);
                match *note {
                    Note::On { key, .. } => viz.key(key, true),
                    Note::Off { key, .. } => viz.key(key, false),
                    Note::AllOff => viz.keys.iter().for_each(|k| k.store(0, Relaxed)),
                    _ => {}
                }
            }
            let next = events.get(ev).map_or(total, |e| (e.at as usize).min(total));
            let n = (next - pos).min(CHUNK);
            if run_movers {
                let heard: (&[f32], &[f32]) = detector.unwrap_or((&*l, &*r));
                let level = peak(&heard.0[pos..pos + n]).max(peak(&heard.1[pos..pos + n]));
                self.movers.tick(n, self.sr, &transport, level);
            }
            self.record_move(n, &transport);
            let (cl, cr) = (&mut l[pos..pos + n], &mut r[pos..pos + n]);
            self.chunk(transport, sidechain.map(|(a, b)| (&a[pos..pos + n], &b[pos..pos + n])), cl, cr);
            if self.faded < self.fade[0].len() {
                let overlap = n.min(self.fade[0].len() - self.faded);
                for (x, old) in [&mut *cl, &mut *cr].into_iter().zip(&self.fade) {
                    x.iter_mut().zip(&old[self.faded..]).for_each(|(x, o)| *x += o);
                }
                self.proc.finish_overlap(&mut cl[..overlap], &mut cr[..overlap]);
                self.faded += overlap;
            }
            for t in &self.chunk_out {
                if out.len() < out.capacity() {
                    out.push(Timed { at: pos as u32 + t.at.min(n as u32 - 1), note: t.note });
                }
            }
            pos += n;
        }
        if watching {
            self.show_movers(&transport);
        }
        viz.out_l.extend(&l[..total]);
        viz.out_r.extend(&r[..total]);
        quiet &= self.meter(2, [&l[..total], &r[..total]]) <= INAUDIBLE && out.is_empty();
        self.silent = if quiet { self.silent + total as u64 } else { 0 };
        if self.silent == 0 && run_movers {
            self.params.iter_mut().for_each(|p| p.tried = (p.push, p.push));
        }
        self.record(2, l, r, total);
        shared.blocks.fetch_add(1, Relaxed);
    }

    /// True while a mover is connected. Such a plugin has to be called even when nothing comes in: a
    /// camera or a slow LFO may raise its sound.
    pub fn is_moving(&self) -> bool {
        self.moving
    }
    /// Nothing came in, went out or was changed for so long that nothing more will come by itself.
    pub fn is_quiet(&self) -> bool {
        self.silent as f32 > REST_AFTER_S * self.sr && self.silent as f32 > self.tail() * self.sr + self.latency() as f32
    }
    /// Takes the place of [`Self::process`] for a block without events while an effect has nothing
    /// to do: writes silence, and keeps time, movers and meters going. Returns false, having done
    /// nothing, when the plugin has to run. For hosts only. What an LFO of the plugin's own does
    /// while it rests is lost, so offline renders always process.
    pub fn rest(&mut self, l: &mut [f32], r: &mut [f32], sidechain: Option<(&[f32], &[f32])>, mut transport: Transport) -> bool {
        let sh = self.shared.clone();
        // Utilities measure, and silence is something to measure.
        let may = self.def.kind == Kind::Effect && self.def.family != Family::Utility && self.is_quiet();
        let recording = [recording::ARMED, recording::RUNNING].contains(&sh.recorder.state.load(Relaxed));
        let wanted = recording || self.capture.is_some() || !sh.capture.is_empty() || sh.reset_request.load(Relaxed);
        let same = self.seen == (sh.revision.load(Relaxed), transport.playing);
        // A knob pushed to where it has not been since the plugin fell silent might make it sound.
        let new = self.moving && self.params.iter().zip(&self.movers.offsets).any(|(p, o)| *o < p.tried.0 - 1e-4 || *o > p.tried.1 + 1e-4);
        if !may || wanted || !same || new || heard(Some((l, r))) || heard(sidechain) {
            return false;
        }
        l.fill(0.0);
        r.fill(0.0);
        self.keep_time(&mut transport, l.len());
        let watching = sh.watching.load(Relaxed);
        if self.moving || watching {
            self.movers.tick(l.len(), self.sr, &transport, 0.0);
            for (i, (p, push)) in self.params.iter().zip(&self.movers.offsets).enumerate() {
                sh.set_live(i, (p.norm + push).clamp(0.0, 1.0));
            }
        }
        if watching {
            self.show_movers(&transport);
        }
        self.meter(0, [l, r]);
        self.meter(2, [l, r]);
        sh.blocks.fetch_add(1, Relaxed);
        true
    }

    /// Repairs the tempo, and supplies the song position while the host's stands still.
    fn keep_time(&mut self, t: &mut Transport, n: usize) {
        if !(t.bpm.is_finite() && t.bpm > 0.0) {
            t.bpm = 120.0;
        }
        if let Some(local) = self.shared.clock.local() {
            t.bpm = local.bpm as f64;
            t.beats_per_bar = local.beats_per_bar();
            t.beat = self.free_beat;
        } else if !t.playing || !t.beat.is_finite() {
            t.beat = self.free_beat;
        }
        if !t.beats_per_bar.is_finite() || t.beats_per_bar <= 0.0 {
            t.beats_per_bar = 4.0;
        }
        self.shared.clock.beats_per_bar.set(t.beats_per_bar as f32);
        self.free_beat = t.beat + n as f64 * (t.bpm / 60.0 / self.sr as f64);
        self.transport = *t;
        let viz = &self.shared.viz;
        viz.bpm.set(t.bpm as f32);
        viz.playing.store(t.playing as u32, Relaxed);
        viz.beat.set(t.beat as f32);
    }
    fn show_movers(&self, t: &Transport) {
        for (slot, s) in self.shared.movers.iter().zip(Source::all()) {
            slot.set(self.movers.peek(s, t));
        }
    }

    fn record(&mut self, base: usize, l: &[f32], r: &[f32], n: usize) {
        let Some(c) = &self.capture else { return };
        let m = n.min(c.capacity() - self.cap_pos);
        for (ch, x) in [(base, l), (base + 1, r)] {
            for (d, s) in c.ch[ch][self.cap_pos..].iter().zip(&x[..m]) {
                d.set(*s);
            }
        }
        if base == 2 {
            self.cap_pos += m;
            c.filled.store(self.cap_pos, std::sync::atomic::Ordering::Release);
            if c.is_full()
                && let Some(done) = self.capture.take()
            {
                // The queue has room for every capture that can be in flight.
                let _ = self.shared.captured.push(done);
            }
        }
    }

    /// Feeds the input (0) or output (2) meters and returns the peak of this block.
    fn meter(&mut self, base: usize, x: [&[f32]; 2]) -> f32 {
        let fall = (-(x[0].len() as f32) / (0.3 * self.sr)).exp();
        let now = x.map(peak);
        for (k, p) in now.into_iter().enumerate() {
            let m = &mut self.peaks[base + k];
            *m = p.max(*m * fall);
            self.shared.viz.peak[base + k].set(*m);
        }
        now[0].max(now[1])
    }
}
