//! What each step does, worked out from the parameters, the seed and the song position alone.
//! The sound and the picture both use this, so the picture cannot be wrong about the pattern.

use crate::*;

pub const FX: &[&str] = &["Thru", "Repeat", "Reverse", "Slow", "Stop", "Jump", "Gate", "Crush", "Sweep", "Mute"];
pub const THRU: u8 = 0;
pub const REPEAT: u8 = 1;
pub const REVERSE: u8 = 2;
pub const SLOW: u8 = 3;
pub const HALT: u8 = 4;
pub const JUMP: u8 = 5;
pub const GATE: u8 = 6;
pub const CRUSH: u8 = 7;
pub const SWEEP: u8 = 8;
pub const MUTE: u8 = 9;

pub const RATES: &[&str] = &["1/8", "1/8T", "1/16", "1/16T", "1/32", "1/32T", "1/64", "1/128"];
const RATE_BEATS: [f64; 8] = [0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125, 1.0 / 12.0, 0.0625, 0.03125];
/// What a step's Amount does to the repeat rate, slowest at the bottom of the lane.
const FACTORS: [f64; 9] = [0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 1.0, 1.5, 2.0, 3.0, 4.0];
pub const SIZES: &[&str] = &["1/32", "1/16T", "1/16", "1/8T", "1/8", "1/4"];
pub const SIZE_BEATS: [f64; 6] = [0.125, 1.0 / 6.0, 0.25, 1.0 / 3.0, 0.5, 1.0];

/// Uniform 0..1 from the seed and a position. Nothing is remembered, so looping and jumping
/// around in the song always gives the same answer.
fn chance(seed: u64, cycle: u64, step: u64, what: u64) -> f32 {
    let mut z = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ cycle.wrapping_mul(0xD1B5_4A32_D192_ED03) ^ (step * 16 + what + 1).wrapping_mul(0xA24B_AED4_963E_E407);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Step {
    pub fx: u8,
    pub amt: f32,
    /// Chosen by Mutate rather than by hand.
    pub mutated: bool,
    /// False when Chance skipped it: the sound passes.
    pub fired: bool,
    /// First step and length of the joined block this step belongs to.
    pub block: usize,
    pub len: usize,
    /// For Jump: how many steps back.
    pub back: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Pattern {
    pub n: usize,
    pub step: [Step; 16],
    pub size: f64,
    pub swing: f64,
    rate: f64,
    pitch: f32,
    fade: f32,
}

/// A stretch of time in which one read head does one thing. Times are in beats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub start: f64,
    pub end: f64,
    pub fx: u8,
    /// Source position at `start`, in beats before it.
    pub behind: f64,
    pub rate: f64,
    pub gain: f32,
    pub amt: f32,
    /// Start and length of the whole block.
    pub block: f64,
    pub span: f64,
    /// The head simply follows the input.
    pub live: bool,
}

impl Pattern {
    pub fn resolve(p: &dyn Fn(usize) -> f32, cycle: i64) -> Self {
        let n = (p(STEPS) as usize).clamp(1, 16);
        let seed = p(SEED) as u64;
        let cycle = cycle.rem_euclid([1, 2, 4, 8][(p(VARIATION) as usize).min(3)]) as u64;
        let (mutate, chance_, join) = (p(MUTATE), p(CHANCE), p(JOIN) >= 0.5);
        let mut step = [Step::default(); 16];
        for (k, s) in step.iter_mut().enumerate().take(n) {
            let r = |what| chance(seed, cycle, k as u64, what);
            s.fx = p(FX1 + k) as u8;
            s.amt = p(AMT1 + k);
            if r(0) < mutate {
                // Weighted towards what keeps a groove going.
                const BAG: [u8; 16] = [THRU, THRU, THRU, THRU, REPEAT, REPEAT, REPEAT, REPEAT, REVERSE, REVERSE, JUMP, JUMP, SLOW, GATE, CRUSH, HALT];
                let fx = BAG[((r(1) * 16.0) as usize).min(15)];
                s.mutated = fx != s.fx;
                s.fx = fx;
                s.amt = [0.25, 0.5, 0.5, 0.75][((r(2) * 4.0) as usize).min(3)];
            }
            s.back = 1 + (r(3) * (1.0 + 14.99 * s.amt)) as usize;
        }
        let mut k = 0;
        while k < n {
            let mut len = 1;
            // Each Jump picks its own source, so those never join.
            while join && k + len < n && step[k + len].fx == step[k].fx && step[k].fx != JUMP {
                len += 1;
            }
            let fired = step[k].fx != THRU && chance(seed, cycle, k as u64, 4) < chance_;
            for s in &mut step[k..k + len] {
                (s.block, s.len, s.fired) = (k, len, fired);
            }
            k += len;
        }
        Self { n, step, size: SIZE_BEATS[(p(SIZE) as usize).min(5)], swing: p(SWING) as f64, rate: RATE_BEATS[(p(RATE) as usize).min(7)], pitch: p(PITCH), fade: p(FADE) }
    }
    /// Beats from the start of the cycle to step `k`. Swing delays every other step.
    pub fn at(&self, k: usize) -> f64 {
        let late = if k % 2 == 1 && k < self.n { 0.5 * self.swing } else { 0.0 };
        (k as f64 + late) * self.size
    }
    pub fn length(&self) -> f64 {
        self.at(self.n)
    }
    pub fn step_at(&self, into: f64) -> usize {
        (0..self.n).rev().find(|&k| self.at(k) <= into + 1e-7).unwrap_or(0)
    }
    /// Repeat period of a step in beats.
    pub fn period(&self, amt: f32) -> f64 {
        self.rate / FACTORS[(amt * 8.0).round() as usize % 9]
    }
    /// Pitch of the `n`th repeat in semitones.
    pub fn climb(&self, n: usize) -> f32 {
        (n as f32 * self.pitch).clamp(-24.0, 24.0)
    }
    /// Level of a repeat at `t` (0..1) of its block.
    pub fn slope(&self, t: f32) -> f32 {
        let db = -30.0 * self.fade.abs() * if self.fade < 0.0 { t } else { 1.0 - t };
        10f32.powf(db / 20.0)
    }
    /// What happens `into` beats after the cycle began. Times in the result count from there too.
    pub fn segment(&self, into: f64) -> Segment {
        let k = self.step_at(into);
        let s = self.step[k];
        let (a, b) = (s.block, s.block + s.len);
        let (start, end) = (self.at(a), self.at(b));
        let fx = if s.fired { s.fx } else { THRU };
        let mut seg = Segment { start, end, fx, behind: 0.0, rate: 1.0, gain: 1.0, amt: s.amt, block: start, span: end - start, live: true };
        match fx {
            REPEAT | GATE => {
                // Steps with the same Amount share one count, so triplets run on across steps.
                let (mut from, mut count) = (a, 0);
                while from < b {
                    let r = self.period(self.step[from].amt);
                    let mut to = from + 1;
                    while to < b && self.period(self.step[to].amt) == r {
                        to += 1;
                    }
                    let (x, y) = (self.at(from), self.at(to));
                    if into + 1e-7 < y || to == b {
                        let i = ((into - x + 1e-7) / r).floor().max(0.0);
                        seg.start = x + i * r;
                        seg.end = (seg.start + r).min(y);
                        count += i as usize;
                        break;
                    }
                    count += ((y - x) / r - 1e-6).ceil() as usize;
                    from = to;
                }
                if fx == REPEAT {
                    seg.gain = self.slope(((seg.start - start) / seg.span) as f32);
                    if count > 0 {
                        seg.behind = seg.start - start;
                        seg.rate = 2f64.powf(self.climb(count) as f64 / 12.0);
                        seg.live = false;
                    }
                }
            }
            REVERSE => (seg.rate, seg.live) = (-(2f64.powf(2.0 * s.amt as f64 - 1.0)), false),
            SLOW => (seg.rate, seg.live) = (0.75 - 0.5 * s.amt as f64, false),
            HALT => seg.live = false,
            JUMP => (seg.behind, seg.live) = (s.back as f64 * self.size, false),
            MUTE => seg.gain = 0.0,
            _ => {}
        }
        seg
    }
}

/// Start of the current cycle, its end, and its number, all from song position.
pub fn cycle_at(p: &dyn Fn(usize) -> f32, beat: f64, per_bar: f64) -> (f64, f64, i64) {
    let len = (p(STEPS) as f64).clamp(1.0, 16.0) * SIZE_BEATS[(p(SIZE) as usize).min(5)];
    let restart = p(RESTART) as usize;
    if restart == 0 {
        let k = (beat / len + 1e-9).floor();
        return (k * len, (k + 1.0) * len, k as i64);
    }
    let r = per_bar * (1 << (restart - 1)) as f64;
    let bar = (beat / r + 1e-9).floor();
    let k = ((beat - bar * r) / len + 1e-9).floor().max(0.0);
    let start = bar * r + k * len;
    (start, (start + len).min((bar + 1.0) * r), bar as i64 * (r / len).ceil() as i64 + k as i64)
}
