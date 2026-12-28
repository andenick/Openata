//! What sits between the wheels and the speaker: the vibrato scanner and a valve amplifier.

use ct_core::Ramp;
use ct_dsp::{
    delay::DelayLine,
    filter::Biquad,
    meter::k_weighting,
    osc::Phasor,
    shape::{Adaa1, OversamplePhase, Oversampler, Shaper},
    util::{DcBlock, sin_turns},
};
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Class AB valve amp: a lower ceiling on top than at the bottom, which gives even harmonics.
/// The curve and its make-up gain are those of Whirl in this suite.
#[derive(Clone, Copy)]
struct Valves;
const BIAS: f32 = 0.12;
impl Valves {
    fn k(x: f64) -> f64 {
        if x > 0.0 { 1.7 } else { 0.8 }
    }
}
impl Shaper for Valves {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        x / (1.0 + Self::k(x) * x * x).sqrt()
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        let k = Self::k(x);
        ((1.0 + k * x * x).sqrt() - 1.0) / k
    }
}
fn drive_at(db: f32) -> f32 {
    10f32.powf((db - 4.0) / 20.0)
}
/// Gain that keeps loudness, for drives 0, 3, .. 36 dB, found with an organ chord.
fn makeup(db: f32) -> f32 {
    static T: OnceLock<[f32; 13]> = OnceLock::new();
    let t = T.get_or_init(|| {
        let x: Vec<f32> = (0..9600)
            .map(|i| {
                let t = i as f32 / 48_000.0;
                0.12 * [130.8, 196.0, 261.6, 329.6, 392.0, 523.3, 659.3, 784.0].iter().enumerate().map(|(k, f)| (TAU * f * t + k as f32).sin()).sum::<f32>()
            })
            .collect();
        let energy = |f: &dyn Fn(f32) -> f32| -> f32 {
            let mut k = k_weighting(48_000.0).map(|c| {
                let mut b = Biquad::new();
                b.set(c);
                b
            });
            x.iter()
                .map(|&v| {
                    let y = k[0].tick(f(v));
                    k[1].tick(y).powi(2)
                })
                .sum()
        };
        let dry = energy(&|v| v);
        let rest = Valves.f(BIAS as f64) as f32;
        std::array::from_fn(|i| {
            let g = drive_at(3.0 * i as f32);
            10.0 * (dry / energy(&|v| Valves.f((v * g + BIAS) as f64) as f32 - rest)).log10()
        })
    });
    let p = (db / 3.0).clamp(0.0, 11.999);
    let i = p as usize;
    10f32.powf((t[i] + (t[i + 1] - t[i]) * (p - i as f32)) / 20.0)
}

pub struct Amp {
    os: Oversampler,
    curve: Adaa1<Valves>,
    dc: DcBlock,
    last: f32,
}
impl Amp {
    pub fn new() -> Self {
        Self { os: Oversampler::new(), curve: Adaa1::new(Valves), dc: DcBlock::new(), last: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        makeup(0.0);
        self.os.prepare(sr, if sr < 60_000.0 { 4 } else { 2 }, OversamplePhase::LowLatency);
        self.dc.prepare(sr);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.os.reset();
        self.curve.reset();
        self.curve.tick(BIAS);
        self.dc.reset();
        self.last = -1.0;
    }
    pub fn process(&mut self, x: &mut [f32], db: f32) {
        let from = if self.last < 0.0 { db } else { self.last };
        self.last = db;
        let mut gain = Ramp::new(drive_at(from), drive_at(db), x.len());
        let mut trim = Ramp::new(makeup(from), makeup(db), x.len());
        let rest = Valves.f(BIAS as f64) as f32;
        for v in x {
            let (g, t) = (gain.tick(), trim.tick());
            let curve = &mut self.curve;
            let y = self.os.tick(*v * g, |v| curve.tick(v + BIAS) - rest);
            *v = self.dc.tick(y) * t;
        }
    }
}

pub const VIBRATO: &[&str] = &["Off", "Vibrato 1", "Vibrato 2", "Vibrato 3", "Chorus 1", "Chorus 2", "Chorus 3"];

/// Upper limit of the line of coils at its start and at its far end, in Hz.
const COILS: [f32; 2] = [13_000.0, 4_300.0];

/// A line of coils whose tap is swept up and down seven times a second. The further along, the
/// later and the darker, so the top pulses while the pitch swings. Mixed with the direct sound it
/// becomes a chorus.
pub struct Scanner {
    line: DelayLine,
    dull: f32,
    lfo: Phasor,
    sr: f32,
    depth: f32,
    dry: f32,
    wet: f32,
    glide: f32,
}
impl Scanner {
    pub fn new() -> Self {
        Self { line: DelayLine::new(), dull: 0.0, lfo: Phasor::new(), sr: 48_000.0, depth: 0.0, dry: 1.0, wet: 0.0, glide: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.line.prepare(sr, 4.0);
        self.lfo.prepare(sr);
        self.lfo.set_freq(6.9);
        self.glide = 1.0 - (-1.0 / (0.02 * sr)).exp();
        self.reset();
    }
    pub fn reset(&mut self) {
        self.line.reset();
        (self.depth, self.dry, self.wet, self.dull) = (0.0, 1.0, 0.0, 0.0);
    }
    pub fn process(&mut self, x: &mut [f32], mode: usize) {
        let depth = [0.0, 0.35, 0.7, 1.1][if mode == 0 { 0 } else { (mode - 1) % 3 + 1 }] * 0.001 * self.sr;
        let (dry, wet) = if mode == 0 { (1.0, 0.0) } else if mode < 4 { (0.0, 1.0) } else { (0.62, 0.62) };
        if self.wet < 1e-4 && wet == 0.0 {
            // Off: only the line is kept filled.
            (self.depth, self.dry, self.wet, self.dull) = (0.0, 1.0, 0.0, 0.0);
            x.iter().for_each(|v| self.line.push(*v));
            return;
        }
        // One pole per end; in between, a straight line is close enough to the ear.
        let pole = COILS.map(|hz| 1.0 - (-TAU * hz / self.sr).exp());
        let full = 1.1e-3 * self.sr;
        for v in x {
            self.depth += (depth - self.depth) * self.glide;
            self.dry += (dry - self.dry) * self.glide;
            self.wet += (wet - self.wet) * self.glide;
            self.line.push(*v);
            let t = self.lfo.tick();
            // Between a triangle, as the scanner moves, and a sine, as its capacitors overlap.
            let at = self.depth * (0.5 + 0.25 * (sin_turns(t) + triangle(t)));
            self.dull += (pole[0] + (pole[1] - pole[0]) * at / full) * (self.line.read_cubic(2.0 + at) - self.dull);
            *v = self.dry * *v + self.wet * self.dull;
        }
    }
}
/// Triangle in step with a sine.
fn triangle(t: f32) -> f32 {
    let u = (t + 0.25).fract();
    1.0 - (2.0 * u - 1.0).abs() * 2.0
}
