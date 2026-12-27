//! Runs a [`Processor`] in short chunks with smoothed parameters. The host wrapper and the offline
//! renderer both use this, so what an agent measures offline is what the DAW plays.

use crate::{Capture, Kind, ParamSpec, PluginDef, Shared, viz::Viz};
use std::sync::{Arc, atomic::Ordering::Relaxed};

/// Longest chunk a processor ever sees.
pub const CHUNK: usize = 32;
pub const MAX_NOTES_PER_BLOCK: usize = 1024;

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
    /// Stop everything now.
    AllOff,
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
    norm: f32,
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
    /// Called before processing and whenever the sample rate changes. Allocate here.
    fn prepare(&mut self, sample_rate: f32);
    /// Return to the state right after `prepare`.
    fn reset(&mut self);
    /// Effects read and overwrite `l`/`r` in place. Instruments receive silence and write into it.
    /// Both slices have length `ctx.n`.
    fn process(&mut self, ctx: &mut Ctx, l: &mut [f32], r: &mut [f32]);
    /// In samples. Read after `prepare`; if it depends on a parameter, take it from `shared`
    /// through [`Processor::latency_for`] instead.
    fn latency(&self) -> usize {
        0
    }
    /// Override if latency depends on settings. The host is told to restart when it changes.
    fn latency_for(&self, _params: &dyn Fn(usize) -> f32) -> usize {
        self.latency()
    }
    /// Seconds of sound after the input stops.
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

pub struct Engine {
    pub def: &'static PluginDef,
    pub shared: Arc<Shared>,
    proc: Box<dyn Processor>,
    params: Vec<Smooth>,
    sr: f32,
    first: bool,
    free_beat: f64,
    notes: Vec<Note>,
    chunk_out: Vec<Timed>,
    peaks: [f32; 4],
    capture: Option<Arc<Capture>>,
    cap_pos: usize,
}

#[inline]
fn is_smoothed(s: &ParamSpec) -> bool {
    s.smooth_ms > 0.0 && s.steps().is_none()
}

impl Engine {
    pub fn new(def: &'static PluginDef, shared: Arc<Shared>) -> Self {
        let params = def.params.iter().map(|_| Smooth { norm: 0.0, prev: 0.0, now: 0.0, changed: true }).collect();
        Self {
            def,
            shared,
            proc: (def.new)(),
            params,
            sr: 48_000.0,
            first: true,
            free_beat: 0.0,
            notes: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
            chunk_out: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
            peaks: [0.0; 4],
            capture: None,
            cap_pos: 0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.shared.viz.sample_rate.set(sr);
        self.proc.prepare(sr);
        self.first = true;
    }
    pub fn reset(&mut self) {
        self.proc.reset();
        self.first = true;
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
        for (i, (p, s)) in self.params.iter_mut().zip(self.def.params).enumerate() {
            let target = self.shared.norm(i);
            p.prev = p.now;
            if p.norm == target && !self.first {
                p.changed = false;
                continue;
            }
            if snap || !is_smoothed(s) {
                p.norm = target;
            } else {
                let k = 1.0 - (-(n as f32) / (s.smooth_ms * 1e-3 * self.sr)).exp();
                p.norm += (target - p.norm) * k;
                if (p.norm - target).abs() < 2e-5 {
                    p.norm = target;
                }
            }
            let v = s.to_plain(p.norm);
            p.changed = self.first || v != p.now;
            p.now = v;
            if self.first || !is_smoothed(s) {
                p.prev = v;
            }
        }
        self.first = false;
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
        let shared = self.shared.clone();
        let viz = &shared.viz;
        if !(transport.bpm.is_finite() && transport.bpm > 0.0) {
            transport.bpm = 120.0;
        }
        if !transport.playing {
            transport.beat = self.free_beat;
        }
        viz.bpm.set(transport.bpm as f32);
        viz.playing.store(transport.playing as u32, Relaxed);
        for x in l[..total].iter_mut().chain(r[..total].iter_mut()) {
            if !x.is_finite() {
                *x = 0.0;
            }
        }
        if self.def.kind == Kind::Effect {
            viz.in_l.extend(&l[..total]);
            viz.in_r.extend(&r[..total]);
        }
        if let Some((a, _)) = sidechain {
            viz.sidechain.extend(&a[..total.min(a.len())]);
        }
        self.meter(0, l, r, total);
        if self.capture.is_none()
            && let Some(c) = shared.capture.pop()
        {
            c.sample_rate.set(self.sr);
            self.cap_pos = 0;
            self.capture = Some(c);
        }
        self.record(0, l, r, total);

        let beats_per_sample = transport.bpm / 60.0 / self.sr as f64;
        let start_beat = transport.beat;
        let (mut pos, mut ev) = (0usize, 0usize);
        while pos < total {
            self.notes.clear();
            while ev < events.len() && events[ev].at as usize <= pos {
                if self.notes.len() < MAX_NOTES_PER_BLOCK {
                    self.notes.push(events[ev].note);
                    match events[ev].note {
                        Note::On { key, .. } => viz.key(key, true),
                        Note::Off { key, .. } => viz.key(key, false),
                        Note::AllOff => viz.keys.iter().for_each(|k| k.store(0, Relaxed)),
                        _ => {}
                    }
                }
                ev += 1;
            }
            let next = events.get(ev).map_or(total, |e| (e.at as usize).min(total));
            let n = (next - pos).min(CHUNK);
            self.update_params(n);
            transport.beat = start_beat + pos as f64 * beats_per_sample;
            self.chunk_out.clear();
            let mut ctx = Ctx {
                sr: self.sr,
                n,
                transport,
                notes: &self.notes,
                sidechain: sidechain.map(|(a, b)| (&a[pos..pos + n], &b[pos..pos + n])),
                midi_out: &mut self.chunk_out,
                viz,
                params: &self.params,
            };
            let (cl, cr) = (&mut l[pos..pos + n], &mut r[pos..pos + n]);
            self.proc.process(&mut ctx, cl, cr);
            if cl.iter().chain(cr.iter()).any(|x| !x.is_finite()) {
                cl.fill(0.0);
                cr.fill(0.0);
                self.proc.reset();
                viz.faults.fetch_add(1, Relaxed);
            }
            for t in &self.chunk_out {
                if out.len() < out.capacity() {
                    out.push(Timed { at: pos as u32 + t.at.min(n as u32 - 1), note: t.note });
                }
            }
            pos += n;
        }
        self.free_beat = start_beat + total as f64 * beats_per_sample;
        viz.beat.set(start_beat as f32);
        viz.out_l.extend(&l[..total]);
        viz.out_r.extend(&r[..total]);
        self.meter(2, l, r, total);
        self.record(2, l, r, total);
        shared.blocks.fetch_add(1, Relaxed);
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

    fn meter(&mut self, base: usize, l: &[f32], r: &[f32], n: usize) {
        let fall = (-(n as f32) / (0.3 * self.sr)).exp();
        for (k, ch) in [l, r].into_iter().enumerate() {
            let p = ch[..n].iter().fold(0.0f32, |a, x| a.max(x.abs()));
            let m = &mut self.peaks[base + k];
            *m = p.max(*m * fall);
            self.shared.viz.peak[base + k].set(*m);
        }
    }
}
