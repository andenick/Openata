//! Lock-free telemetry from the audio thread to the GUI and agents.
//!
//! Tearing between neighbouring samples is possible and harmless: this data is only drawn.

use crate::shared::AtomicF32;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};

pub const SCOPE: usize = 8192;
pub const HIST: usize = 512;
pub const HISTS: usize = 4;
pub const SLOTS: usize = 64;
pub const CURVES: usize = 4;
pub const CURVE: usize = 256;

pub struct Ring<const N: usize> {
    data: Box<[AtomicF32]>,
    pos: AtomicUsize,
}
impl<const N: usize> Default for Ring<N> {
    fn default() -> Self {
        Self { data: (0..N).map(|_| AtomicF32::new(0.0)).collect(), pos: AtomicUsize::new(0) }
    }
}
impl<const N: usize> Ring<N> {
    pub fn push(&self, v: f32) {
        let p = self.pos.load(Relaxed);
        self.data[p % N].set(v);
        self.pos.store(p.wrapping_add(1), Relaxed);
    }
    pub fn extend(&self, v: &[f32]) {
        let p = self.pos.load(Relaxed);
        // The newest `N`, in two straight runs.
        let skip = v.len().saturating_sub(N);
        let at = p.wrapping_add(skip) % N;
        let (a, b) = v[skip..].split_at((N - at).min(v.len() - skip));
        self.data[at..].iter().zip(a).for_each(|(d, x)| d.set(*x));
        self.data.iter().zip(b).for_each(|(d, x)| d.set(*x));
        self.pos.store(p.wrapping_add(v.len()), Relaxed);
    }
    /// Newest `out.len()` values, oldest first. `out.len()` must not exceed `N`.
    pub fn latest(&self, out: &mut [f32]) {
        let n = out.len().min(N);
        let p = self.pos.load(Relaxed);
        for (k, o) in out.iter_mut().take(n).enumerate() {
            *o = self.data[p.wrapping_add(N - n + k) % N].get();
        }
    }
    pub fn total(&self) -> usize {
        self.pos.load(Relaxed)
    }
}

pub struct Viz {
    pub sample_rate: AtomicF32,
    pub bpm: AtomicF32,
    pub playing: AtomicU32,
    pub beat: AtomicF32,
    /// Input and output, mono sum and side, written by the engine for every plugin.
    pub in_l: Ring<SCOPE>,
    pub in_r: Ring<SCOPE>,
    pub out_l: Ring<SCOPE>,
    pub out_r: Ring<SCOPE>,
    pub sidechain: Ring<SCOPE>,
    /// Peak meters with fast attack and slow release: in L, in R, out L, out R.
    pub peak: [AtomicF32; 4],
    slots: [AtomicF32; SLOTS],
    hist: [Ring<HIST>; HISTS],
    curves: Vec<[AtomicF32; CURVE]>,
    /// Keys currently held, one bit each.
    pub keys: [AtomicU64; 2],
    /// Most recent physical pressure, slide and bend per incoming MIDI channel.
    pub expression: [[AtomicF32; 3]; 16],
    /// A channel can hold several keys, including on an ordinary keyboard.
    pub channels: [[AtomicU64; 2]; 16],
    /// Times the engine had to silence non-finite output. Non-zero is a bug.
    pub faults: AtomicU32,
    /// Fraction of real time spent in `process`, smoothed.
    pub load: AtomicF32,
}

impl Viz {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let f = |_| AtomicF32::new(0.0);
        Self {
            sample_rate: AtomicF32::new(48_000.0),
            bpm: AtomicF32::new(120.0),
            playing: AtomicU32::new(0),
            beat: AtomicF32::new(0.0),
            in_l: Ring::default(),
            in_r: Ring::default(),
            out_l: Ring::default(),
            out_r: Ring::default(),
            sidechain: Ring::default(),
            peak: std::array::from_fn(f),
            slots: std::array::from_fn(f),
            hist: std::array::from_fn(|_| Ring::default()),
            curves: (0..CURVES).map(|_| std::array::from_fn(f)).collect(),
            expression: std::array::from_fn(|_| std::array::from_fn(f)),
            channels: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU64::new(0))),
            keys: [AtomicU64::new(0), AtomicU64::new(0)],
            faults: AtomicU32::new(0),
            load: AtomicF32::new(0.0),
        }
    }
    /// Scalar meter, for example gain reduction in dB. Name them in `PluginDef::meters`.
    pub fn set(&self, slot: usize, v: f32) {
        self.slots[slot].set(v)
    }
    pub fn get(&self, slot: usize) -> f32 {
        self.slots[slot].get()
    }
    /// Append to a scrolling history. Call once per `process` chunk; at most 4 histories.
    pub fn push(&self, hist: usize, v: f32) {
        self.hist[hist].push(v)
    }
    pub fn history(&self, hist: usize) -> &Ring<HIST> {
        &self.hist[hist]
    }
    /// A 256-point shape such as a wavetable frame or spectrum.
    pub fn set_curve(&self, curve: usize, i: usize, v: f32) {
        self.curves[curve][i.min(CURVE - 1)].set(v)
    }
    pub fn curve(&self, curve: usize, i: usize) -> f32 {
        self.curves[curve][i.min(CURVE - 1)].get()
    }
    pub fn monitor(&self, n: crate::Note) {
        use crate::Note::*;
        let channel = |ch: u8| &self.expression[(ch & 15) as usize];
        match n {
            On {key, ch, ..} | Off { key, ch, .. } => {
                let keys=&self.channels[(ch & 15) as usize][(key as usize >> 6) & 1];
                let bit=1_u64 << (key & 63);
                if matches!(n, On {..}) { keys.fetch_or(bit,Relaxed); } else { keys.fetch_and(!bit,Relaxed); }
            }
            Pressure {ch,v,..} => channel(ch)[0].set(v),
            Timbre {ch,v,..} => channel(ch)[1].set(v),
            Bend {ch,semis,..} => channel(ch)[2].set(semis),
            AllOff | SoundOff => {
                for c in self.channels.iter().flatten() { c.store(0,Relaxed); }
                for x in self.expression.iter().flatten() { x.set(0.); }
            }
            _ => {}
        }
    }
    pub fn key(&self, key: u8, on: bool) {
        let (w, b) = ((key >> 6) as usize & 1, 1u64 << (key & 63));
        if on { self.keys[w].fetch_or(b, Relaxed) } else { self.keys[w].fetch_and(!b, Relaxed) };
    }
    pub fn key_down(&self, key: u8) -> bool {
        self.keys[(key >> 6) as usize & 1].load(Relaxed) >> (key & 63) & 1 == 1
    }
}
