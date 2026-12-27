//! Granular synthesis over a live circular buffer.

use crate::delay::hermite;
use crate::util::{PanLaw, Rng, flush32, sin_turns};

/// Settings of a [`GrainEngine`]. All of them affect grains that start after the change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrainParams {
    /// Distance behind the write head where grains start, in seconds.
    pub position_s: f32,
    /// Random extra distance, 0 to this many seconds.
    pub spray_s: f32,
    /// Grain length in seconds, 0.001..2.
    pub size_s: f32,
    /// Grains per second, 0.1..1000.
    pub density_hz: f32,
    /// Irregularity of the start times: 0 = even, 1 = random.
    pub jitter: f32,
    /// Playback ratio, 0.05..8 (2 = an octave up).
    pub pitch: f32,
    /// Random detune, ± semitones.
    pub pitch_spread: f32,
    /// Random pan, 0..1.
    pub pan_spread: f32,
    /// Probability 0..1 that a grain plays backwards.
    pub reverse: f32,
    /// Window: 0 = Hann, towards 1 = flat with short fades.
    pub shape: f32,
}

impl Default for GrainParams {
    fn default() -> Self {
        Self {
            position_s: 0.1,
            spray_s: 0.0,
            size_s: 0.1,
            density_hz: 40.0,
            jitter: 0.0,
            pitch: 1.0,
            pitch_spread: 0.0,
            pan_spread: 0.0,
            reverse: 0.0,
            shape: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Grain {
    active: bool,
    pos: f64, // absolute position in the recorded stream
    rate: f64,
    age: f32, // 0..1
    inc: f32,
    edge: f32, // fraction of the length used by each fade
    gain_l: f32,
    gain_r: f32,
}

/// Stereo grain cloud with a fixed pool of [`Self::MAX_GRAINS`] grains.
///
/// Level is compensated for overlap: aligned grains (no randomness) sum to unity gain, scattered
/// grains to roughly constant power. Grains pitched up by more than about 1.5 alias, as in any
/// sampler without band-limiting; filter the input if that matters.
#[derive(Clone, Debug)]
pub struct GrainEngine {
    /// Settings, freely changeable.
    pub params: GrainParams,
    sr: f32,
    buf: Vec<[f32; 2]>,
    mask: usize,
    written: u64,
    frozen: bool,
    grains: [Grain; Self::MAX_GRAINS],
    until: f32, // samples until the next grain
    rng: Rng,
}

impl GrainEngine {
    /// Size of the grain pool. When it is exhausted new grains are skipped.
    pub const MAX_GRAINS: usize = 128;
    /// Creates an engine; call [`prepare`](Self::prepare) before use.
    pub fn new(seed: u64) -> Self {
        Self {
            params: GrainParams::default(),
            sr: 48000.0,
            buf: vec![[0.0; 2]; 16],
            mask: 15,
            written: 0,
            frozen: false,
            grains: [Grain::default(); Self::MAX_GRAINS],
            until: 0.0,
            rng: Rng::new(seed),
        }
    }
    /// Allocates a buffer of at least `seconds`.
    pub fn prepare(&mut self, sample_rate: f32, seconds: f32) {
        self.sr = sample_rate;
        let n = ((seconds.max(0.01) * sample_rate) as usize + 16).next_power_of_two();
        self.buf = vec![[0.0; 2]; n];
        self.mask = n - 1;
        self.reset();
    }
    /// Clears the buffer and stops all grains.
    pub fn reset(&mut self) {
        self.buf.fill([0.0; 2]);
        self.grains = [Grain::default(); Self::MAX_GRAINS];
        self.until = 0.0;
        self.written = 0;
    }
    /// Stops recording, so grains keep reading the captured material.
    pub fn set_frozen(&mut self, on: bool) {
        self.frozen = on;
    }
    /// Number of sounding grains.
    pub fn active(&self) -> usize {
        self.grains.iter().filter(|g| g.active).count()
    }
    /// Starts one grain now, in addition to the regular ones (for MIDI or manual triggering).
    pub fn trigger(&mut self) {
        self.spawn(0.0);
    }
    fn spawn(&mut self, late: f32) {
        let Some(slot) = self.grains.iter().position(|g| !g.active) else {
            return;
        };
        let p = self.params;
        let size = (p.size_s.clamp(0.001, 2.0) * self.sr).min(self.buf.len() as f32 * 0.5);
        let mut rate = p.pitch.clamp(0.05, 8.0);
        if p.pitch_spread > 0.0 {
            rate *= (p.pitch_spread * self.rng.bipolar() / 12.0).exp2();
        }
        let backwards = p.reverse > 0.0 && self.rng.uniform() < p.reverse;
        let rate = if backwards { -rate } else { rate };
        // The distance to the write head changes by `closing` over the grain; keep both ends of it
        // inside the recorded material.
        let closing = size * (rate - if self.frozen { 0.0 } else { 1.0 });
        let room = self.buf.len() as f32 - 8.0;
        let lo = 3.0 + closing.max(0.0);
        let hi = (room + closing.min(0.0)).max(lo);
        let want = (p.position_s.max(0.0) + p.spray_s.max(0.0) * self.rng.uniform()) * self.sr;
        let back = crate::util::limit(want, lo.min(hi), hi);

        let shape = p.shape.clamp(0.0, 0.98);
        let overlap = size / self.sr * p.density_hz.clamp(0.1, 1000.0);
        // Mean and mean square of the window give the coherent and incoherent sums.
        let coherent = overlap * (1.0 + shape) * 0.5;
        let power = (overlap * (0.375 + 0.625 * shape)).sqrt();
        let scatter =
            (p.spray_s * 200.0 + p.pitch_spread * 4.0 + p.jitter + p.reverse).clamp(0.0, 1.0);
        let gain = 1.0 / (coherent + scatter * (power - coherent)).max(1.0);
        let (l, r) = PanLaw::Balance.gains(p.pan_spread.clamp(0.0, 1.0) * self.rng.bipolar());
        self.grains[slot] = Grain {
            active: true,
            pos: self.written as f64 - back as f64 + late as f64 * (rate as f64 - 1.0),
            rate: rate as f64,
            age: late / size,
            inc: 1.0 / size,
            edge: 0.5 * (1.0 - shape),
            gain_l: gain * l,
            gain_r: gain * r,
        };
    }
    /// Records one stereo sample (unless frozen) and returns the cloud.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        if !self.frozen {
            self.written += 1;
            self.buf[self.written as usize & self.mask] = [flush32(l), flush32(r)];
        }
        self.until -= 1.0;
        if self.until <= 0.0 {
            let late = (-self.until).min(1.0);
            self.spawn(late);
            let gap = self.sr / self.params.density_hz.clamp(0.1, 1000.0);
            let j = self.params.jitter.clamp(0.0, 1.0);
            // A uniform factor in 0..2 at full jitter keeps the mean density.
            self.until = (gap * (1.0 + j * self.rng.bipolar()) - late).max(0.0);
        }
        let newest = self.written as f64 - 2.0;
        let (mut out_l, mut out_r) = (0.0, 0.0);
        for g in self.grains.iter_mut().filter(|g| g.active) {
            let p = g.pos.min(newest);
            let i = p.floor();
            let t = (p - i) as f32;
            let i = i as i64 as usize;
            let s: [[f32; 2]; 4] =
                std::array::from_fn(|k| self.buf[i.wrapping_add(k).wrapping_sub(1) & self.mask]);
            let fade = (g.age.min(1.0 - g.age) / g.edge).clamp(0.0, 1.0);
            let w = 0.5 - 0.5 * sin_turns(0.5 * fade + 0.25);
            out_l += w * g.gain_l * hermite(s[0][0], s[1][0], s[2][0], s[3][0], t);
            out_r += w * g.gain_r * hermite(s[0][1], s[1][1], s[2][1], s[3][1], t);
            g.pos += g.rate;
            g.age += g.inc;
            g.active = g.age < 1.0;
        }
        (out_l, out_r)
    }
}
