//! The sound chip: signals that only ever step from one level to the next.
//!
//! Every waveform here is a staircase. The moment of each step is known exactly, so each one is
//! replaced by a band-limited step (`BlepBuffer`), and the coarse levels stay without aliases.

use ct_dsp::osc::BlepBuffer;

pub const PULSE: usize = 0;
pub const STAIRS: usize = 1;
pub const TABLE: usize = 2;
pub const NOISE: usize = 3;
pub const STEPS: usize = 32;

/// Wave memory: harmonics 1 to 8 of each stored wave, sine phase, before rounding.
const WAVES: [[f32; 8]; 8] = [
    [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [1.0, 0.8, 0.0, 0.6, 0.0, 0.0, 0.0, 0.35],
    [1.0, 0.0, 0.55, 0.0, 0.4, 0.0, 0.3, 0.0],
    [0.7, 0.9, 0.8, 0.6, 0.45, 0.35, 0.25, 0.2],
    [0.35, 0.5, 1.0, 0.8, 0.3, 0.15, 0.1, 0.05],
    [1.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.9, 0.0],
    [0.5, 0.2, 0.9, 0.2, 0.8, 0.2, 0.9, 0.7],
    [0.3, 0.9, 0.1, 0.2, 0.9, 0.8, 0.1, 1.0],
];

/// The stored waves and what the current settings make of them.
pub struct Memory {
    waves: [[f32; STEPS]; 8],
}
impl Memory {
    pub fn new() -> Self {
        let mut waves = [[0.0; STEPS]; 8];
        for (w, h) in waves.iter_mut().zip(WAVES) {
            for (i, v) in w.iter_mut().enumerate() {
                let t = (i as f32 + 0.5) / STEPS as f32 * std::f32::consts::TAU;
                *v = h.iter().enumerate().map(|(k, a)| a * ((k + 1) as f32 * t).sin()).sum();
            }
            let top = w.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            w.iter_mut().for_each(|v| *v /= top);
        }
        Self { waves }
    }
    /// The 32 levels one turn of the wave steps through, -1..=1, for all kinds but noise.
    pub fn table(&self, kind: usize, shape: f32, bits: f32) -> [f32; STEPS] {
        let shape = shape.clamp(0.0, 1.0);
        let mut t = [0.0; STEPS];
        for (i, v) in t.iter_mut().enumerate() {
            let p = (i as f32 + 0.5) / STEPS as f32;
            let x = match kind {
                PULSE => {
                    if p < duty(shape) { 1.0 } else { -1.0 }
                }
                STAIRS => {
                    // The peak wanders from the middle to the end: triangle to saw.
                    let top = 0.5 + 0.49 * shape;
                    if p < top { 2.0 * p / top - 1.0 } else { 1.0 - 2.0 * (p - top) / (1.0 - top) }
                }
                _ => {
                    let at = shape * 7.0;
                    let k = (at as usize).min(6);
                    let f = at - k as f32;
                    self.waves[k][i] * (1.0 - f) + self.waves[k + 1][i] * f
                }
            };
            *v = if kind == PULSE { x } else { quantise(x, bits) };
        }
        t
    }
}
/// Share of the turn a pulse is high: half at 0, a needle at 1.
pub fn duty(shape: f32) -> f32 {
    0.5 - 0.44 * shape.clamp(0.0, 1.0)
}
/// Round to 2^bits evenly spaced levels between -1 and 1. Fractions of a bit work too.
pub fn quantise(x: f32, bits: f32) -> f32 {
    let n = (bits.exp2() - 1.0).max(1.0);
    ((x * 0.5 + 0.5) * n).round() / n * 2.0 - 1.0
}
/// Volume to the nearest of a few even steps; the quietest one above silence never rounds away.
pub fn stepped(v: f32, bits: f32) -> f32 {
    let n = (bits.exp2() - 1.0).max(1.0);
    if v < 0.004 { 0.0 } else { (v * n).round().max(1.0) / n }
}
/// What to multiply a wave with so that all are equally strong, whatever Shape and Bits made of it.
/// A coarse triangle is nearly a square and a busy stored wave has high peaks and little body.
pub fn evened(table: &[f32; STEPS]) -> f32 {
    let mean = table.iter().sum::<f32>() / STEPS as f32;
    let power = table.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / STEPS as f32;
    0.87 / power.sqrt().max(0.2)
}

/// Shift register: length in bits, second tap, and clocks per turn of the played note, chosen so
/// that every loop comes out in tune.
const LOOPS: [(u32, u32, f32); 5] = [(15, 14, 32.0), (9, 5, 31.9375), (7, 6, 31.75), (5, 3, 31.0), (4, 3, 30.0)];
pub fn noise_loop(shape: f32) -> usize {
    ((shape * 5.0) as usize).min(4)
}
/// First levels of a loop, for the picture.
pub fn noise_levels(shape: f32) -> [f32; STEPS] {
    let (mut reg, l) = (1u32, noise_loop(shape));
    // The long loops begin with a run of ones that says nothing about them.
    (0..100).for_each(|_| clock(&mut reg, l));
    [(); STEPS].map(|_| {
        clock(&mut reg, l);
        if reg & 1 == 1 { 1.0 } else { -1.0 }
    })
}
fn clock(reg: &mut u32, l: usize) {
    let (len, tap, _) = LOOPS[l];
    let bit = (*reg ^ (*reg >> (len - tap))) & 1;
    *reg = (*reg >> 1) | (bit << (len - 1));
    if *reg & ((1 << len) - 1) == 0 {
        *reg = 1;
    }
}

/// One oscillator of the chip.
#[derive(Clone)]
pub struct Chip {
    blep: BlepBuffer,
    /// In turns of the note, or in clocks for noise.
    phase: f64,
    at: usize,
    reg: u32,
    level: f32,
}
impl Chip {
    pub fn new() -> Self {
        Self { blep: BlepBuffer::new(), phase: 0.0, at: 0, reg: 1, level: 0.0 }
    }
    pub fn reset(&mut self, phase: f32) {
        self.blep.reset();
        (self.phase, self.at, self.reg, self.level) = (phase as f64, (phase * STEPS as f32) as usize % STEPS, 1, 0.0);
    }
    #[inline]
    fn go(&mut self, ago: f32, to: f32) {
        if to != self.level {
            self.blep.step(ago, to - self.level);
            self.level = to;
        }
    }
    /// Next sample at `inc` turns per sample. `vol` scales the levels and may itself step.
    #[inline]
    pub fn tick(&mut self, kind: usize, inc: f32, table: &[f32; STEPS], duty: f32, noise: usize, vol: f32) -> f32 {
        match kind {
            PULSE => {
                // The mean is taken out, so that narrow pulses do not push the speaker.
                let mean = 2.0 * duty - 1.0;
                let (hi, lo) = ((1.0 - mean) * vol, (-1.0 - mean) * vol);
                let before = self.phase as f32;
                self.phase += inc as f64;
                let p = self.phase as f32;
                if before < duty && p >= duty {
                    self.go((p - duty) / inc, lo);
                }
                if self.phase >= 1.0 {
                    self.phase -= 1.0;
                    let p = self.phase as f32;
                    self.go(p / inc, hi);
                    if p >= duty {
                        self.go((p - duty) / inc, lo);
                    }
                }
                // Catches a moved edge or a new volume.
                let now = if (self.phase as f32) < duty { hi } else { lo };
                self.go(0.5, now);
            }
            NOISE => {
                let step = (inc * LOOPS[noise].2).min(1.0);
                self.phase += step as f64;
                if self.phase >= 1.0 {
                    self.phase = self.phase.fract();
                    clock(&mut self.reg, noise);
                    let v = if self.reg & 1 == 1 { vol } else { -vol };
                    self.go((self.phase as f32 / step.max(1e-9)).min(1.0), v);
                }
                let v = if self.reg & 1 == 1 { vol } else { -vol };
                self.go(0.5, v);
            }
            _ => {
                self.phase += inc as f64;
                if self.phase >= 1.0 {
                    self.phase -= 1.0;
                }
                let x = self.phase as f32 * STEPS as f32;
                let to = (x as usize).min(STEPS - 1);
                let per = inc * STEPS as f32;
                // More than one step can fall between two samples.
                while self.at != to {
                    self.at = (self.at + 1) % STEPS;
                    let past = (to + STEPS - self.at) % STEPS;
                    self.go(((x.fract() + past as f32) / per).min(1.0), table[self.at] * vol);
                }
                self.go(0.5, table[self.at] * vol);
            }
        }
        self.blep.tick(self.level)
    }
}
