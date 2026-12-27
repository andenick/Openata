//! Tells the hit from what rings after it, sample by sample and without delay.

use ct_dsp::util::{flush32, time_coef};

/// Follower speeds, shared by every band.
#[derive(Clone, Copy, Default)]
pub struct Times {
    fast_rel: f32,
    slow_att: f32,
    slow_rel: f32,
    long_rel: f32,
    /// Linear factor the level has to jump by before it counts as a hit.
    margin: f32,
}
impl Times {
    pub fn new(sr: f32, length_ms: f32, tail_ms: f32, threshold_db: f32) -> Self {
        let k = |ms| time_coef(ms, sr) as f32;
        Self {
            fast_rel: k(6.0),
            slow_att: k(length_ms * 0.5),
            slow_rel: k(60.0),
            long_rel: k(tail_ms),
            margin: 10f32.powf(threshold_db / 20.0),
        }
    }
}

/// How much of the sound right now is hit, and how far it has faded since.
#[derive(Clone, Copy, Default, Debug)]
pub struct Parts {
    /// 0..=1: the share of the level that arrived faster than the slow follower could.
    pub hit: f32,
    /// 0..=1: 0 while the sound holds its level, towards 1 as it fades away.
    pub tail: f32,
}

/// Three followers on a held peak. Works on ratios only, so it acts the same at any level.
#[derive(Clone, Copy, Default)]
pub struct Detector {
    hold: [f32; 2],
    count: u32,
    pub fast: f32,
    slow: [f32; 2],
    long: f32,
}

/// About -90 dBFS. Keeps noise floors from being read as hits and tails.
const FLOOR: f32 = 3e-5;

impl Detector {
    /// `hold` is in samples: peaks are kept for one to two of these, which must cover half a period
    /// of the lowest note, or the followers would trace the waveform instead of its level.
    #[inline]
    pub fn tick(&mut self, x: f32, hold: u32, t: &Times) -> Parts {
        let x = x.abs();
        self.count += 1;
        if self.count >= hold {
            self.count = 0;
            self.hold = [0.0, self.hold[0]];
        }
        self.hold[0] = self.hold[0].max(x);
        let level = self.hold[0].max(self.hold[1]) + FLOOR;
        self.fast = if level > self.fast { level } else { flush32(self.fast + t.fast_rel * (level - self.fast)) };
        let f = self.fast;
        // Two poles, so that the hit stays whole for a moment before it gives way to the body.
        let mut to = f;
        for s in &mut self.slow {
            *s += if to > *s { (to - *s) * t.slow_att } else { (f - *s) * t.slow_rel };
            to = *s;
        }
        self.long = if f > self.long { f } else { self.long + t.long_rel * (f - self.long) };
        let share = |a: f32| (1.0 - a).clamp(0.0, 1.0);
        Parts { hit: share(self.slow[1] * t.margin / f), tail: share(1.12 * f / self.long) }
    }
}
