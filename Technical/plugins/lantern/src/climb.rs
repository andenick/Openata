//! The pitch shift between one tail and the next.

use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::spectral::PhaseVocoder;
use ct_dsp::util::semitones_to_ratio;

pub struct Climb {
    sr: f32,
    /// Samples between two transforms. The two channels of a voice take turns half of it apart and
    /// the second voice comes in between, so that they never transform in the same buffer.
    hop: usize,
    voice: usize,
    now: usize,
    shift: [PhaseVocoder<1>; 2],
    low: [Svf; 2],
    high: [[Svf; 2]; 2],
    ratio: f32,
    /// Fades the voice while its interval changes.
    gain: f32,
    on: bool,
    fresh: bool,
    configured: Option<[f32; 3]>,
}

impl Climb {
    /// `voice` is 0 or 1.
    pub fn new(voice: usize) -> Self {
        let s = || Svf::new();
        Self {
            sr: 48_000.0,
            hop: 256,
            voice,
            now: 0,
            shift: [PhaseVocoder::new(), PhaseVocoder::new()],
            low: [s(), s()],
            high: [[s(), s()], [s(), s()]],
            ratio: 1.0,
            gain: 0.0,
            on: false,
            fresh: true,
            configured: None,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        // About 43 ms at any rate: long enough for chords, and the delay hides inside the reverb.
        let n = ((sr / 48_000.0 * 2048.0) as usize).next_power_of_two();
        self.shift.iter_mut().for_each(|p| {
            p.prepare(sr, n);
            p.set_transient_reset(false);
        });
        self.hop = n / 8;
        self.low.iter_mut().chain(self.high.iter_mut().flatten()).for_each(|f| f.prepare(sr));
        self.reset();
    }
    pub fn reset(&mut self) {
        self.now = 0;
        self.clear();
        self.low.iter_mut().chain(self.high.iter_mut().flatten()).for_each(Svf::reset);
        self.gain = 0.0;
        self.fresh = true;
        self.configured = None;
    }
    /// Empties the shifters and puts each back in its place in the hop.
    fn clear(&mut self) {
        for (k, p) in self.shift.iter_mut().enumerate() {
            p.reset();
            for _ in 0..(self.now + (self.voice + 2 * k) * self.hop / 4) % self.hop {
                p.tick(0.0);
            }
        }
    }
    /// `interval` in semitones, or `None` for silence. `detune` in cents, opposite on each side.
    pub fn set(&mut self, interval: Option<f32>, detune: f32, top_hz: f32) {
        if self.fresh {
            self.ratio = semitones_to_ratio(interval.unwrap_or(0.0));
            self.gain = if interval.is_some() { 1.0 } else { 0.0 };
        }
        self.fresh = false;
        let want = interval.map(semitones_to_ratio);
        self.on = want == Some(self.ratio);
        if !self.on && self.gain < 1e-3
            && let Some(r) = want
        {
            self.ratio = r;
            self.clear();
        }
        // Finish any pending interval fade before reusing coefficients.
        let setup = [self.ratio, detune, top_hz];
        if self.configured == Some(setup) {
            return;
        }
        self.configured = Some(setup);
        for (k, p) in self.shift.iter_mut().enumerate() {
            let side = if k == 0 { -0.01 } else { 0.01 };
            p.set_ratio(self.ratio * semitones_to_ratio(side * detune));
        }
        // Nothing may enter that would leave above the top of the band.
        let top = top_hz.min(0.42 * self.sr / self.ratio.max(1.0));
        for k in 0..2 {
            self.low[k].set(SvfMode::Highpass, 70.0, 0.707, 0.0);
            self.high[k][0].set(SvfMode::Lowpass, top, 0.541, 0.0);
            self.high[k][1].set(SvfMode::Lowpass, top, 1.307, 0.0);
        }
    }
    #[inline]
    pub fn tick(&mut self, x: [f32; 2]) -> [f32; 2] {
        self.now = (self.now + 1) % self.hop;
        self.gain += (self.on as u8 as f32 - self.gain) * (30.0 / self.sr);
        if !self.on && self.gain < 1e-3 {
            return [0.0; 2];
        }
        let mut y = x;
        for (k, y) in y.iter_mut().enumerate() {
            let v = self.low[k].tick(*y);
            let v = self.high[k].iter_mut().fold(v, |v, f| f.tick(v));
            *y = self.shift[k].tick(v) * self.gain;
        }
        y
    }
}
