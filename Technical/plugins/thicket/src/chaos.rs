//! A Roessler system kept in step with a note.
//!
//! x' = -y - z, y' = x + 0.2 y, z' = 0.2 + z (x - c). For small `c` it runs in one plain loop. Near
//! 2.83 the loop splits in two, then four, then there is no loop at all, yet it still turns round
//! at an almost steady pace. That steadiness is what lets a slight pull on its speed hold it to a
//! note while the size of every turn stays unpredictable. Otto Roessler, 1976, equations only.

use std::f32::consts::TAU;
use std::sync::OnceLock;

const A: f32 = 0.2;
const B: f32 = 0.2;
/// Turning speed of the free system, in radians per unit of its own time.
const PACE: f32 = 1.07;
/// Longest stretch of model time in one integration step.
const REACH: f32 = 0.2;
/// `c` where the edge knob ends. Beyond about 8.5 the path starts to miss the middle and the count
/// of turns, and with it the pitch, would slip.
pub const C_TOP: f32 = 7.8;

/// The edge knob, 0..=1, as the constant `c`: loop up to 0.37, doubling to 0.62, chaos beyond,
/// with short calm windows near 0.76 and 0.89.
pub fn edge_to_c(edge: f32) -> f32 {
    let e = edge.clamp(0.0, 1.0);
    1.4 + 3.5 * e + 2.9 * e * e * e
}
/// Turns a value of x into one that is as loud at every `c`.
pub fn even(c: f32) -> f32 {
    1.0 / (c * (1.38 - 0.087 * c))
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Chaos {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Largest x of the turn that is under way and of the last whole one.
    top: f32,
    pub peak: f32,
    pub turns: u32,
}

#[inline]
fn slope(s: [f32; 3], c: f32, push: f32) -> [f32; 3] {
    [-s[1] - s[2] + push, s[0] + A * s[1], B + s[2] * (s[0] - c)]
}

impl Chaos {
    /// On the loop, where x is largest. `aside` starts it a little elsewhere.
    pub fn start(c: f32, aside: f32) -> Self {
        let x = c * (1.7 + 0.2 * aside);
        Self { x, y: 0.0, z: 0.1, top: x, peak: x, turns: 0 }
    }
    /// Steps needed at `hz` so that the spikes of z stay accurate.
    pub fn substeps(hz: f32, sr: f32, c: f32) -> usize {
        let h = TAU * hz / (sr * PACE);
        ((h / (0.95 / c).min(REACH)).ceil() as usize).clamp(1, 16)
    }
    /// One sample. `master` = (cos, sin) of the note's own phase, `hold` how firmly the system is
    /// kept to it, `loose` how much a turn's size hurries or slows it, `h` the model time of a sample split into `sub` steps, `push` a force on x.
    #[inline]
    pub fn tick(&mut self, master: [f32; 2], hold: f32, loose: f32, h: f32, sub: usize, c: f32, push: f32) {
        // Sine of the angle between the note and the system.
        let r = (self.x * self.x + self.y * self.y).sqrt() + 1e-3;
        let late = (master[1] * self.x - master[0] * self.y) / r;
        let h = h * (1.0 + hold * late + loose * (self.peak / c - 1.6)) / sub as f32;
        let mut s = [self.x, self.y, self.z];
        for _ in 0..sub {
            let go = |k: [f32; 3], t: f32| [s[0] + t * k[0], s[1] + t * k[1], s[2] + t * k[2]];
            let k1 = slope(s, c, push);
            let k2 = slope(go(k1, 0.5 * h), c, push);
            let k3 = slope(go(k2, 0.5 * h), c, push);
            let k4 = slope(go(k3, h), c, push);
            s = std::array::from_fn(|i| s[i] + h / 6.0 * (k1[i] + 2.0 * (k2[i] + k3[i]) + k4[i]));
        }
        // The system is bounded by itself; the limits only catch extreme knob jumps.
        let up = s[1] < 0.0;
        [self.x, self.y, self.z] = [s[0].clamp(-40.0, 40.0), s[1].clamp(-40.0, 40.0), s[2].clamp(0.0, 90.0)];
        if up {
            self.top = self.top.max(self.x);
        } else if self.top > 0.0 && self.x < 0.0 {
            self.peak = self.top;
            self.turns = self.turns.wrapping_add(1);
            self.top = 0.0;
        }
        self.top = self.top.max(self.x);
    }
}
/// Model time per sample at `hz`. The free system turns up to 5 % faster at small `c`; the curve is
/// fitted to measured turns and leaves at most 10 cents for the pull to correct.
pub fn stride(hz: f32, sr: f32, c: f32) -> f32 {
    let cents = 105.0 / c - 1.6 * c;
    TAU * hz / (sr * PACE) * (1.0 - cents * 5.78e-4)
}

pub const COLUMNS: usize = 230;
pub const TURNS: usize = 64;
/// For every column of the edge knob, how far out 64 turns in a row reach, as a share of `c`.
pub fn diagram() -> &'static [[f32; TURNS]] {
    static D: OnceLock<Vec<[f32; TURNS]>> = OnceLock::new();
    D.get_or_init(|| {
        let mut all = vec![[0.0; TURNS]; COLUMNS];
        for (k, col) in all.iter_mut().enumerate() {
            let c = edge_to_c(k as f32 / (COLUMNS - 1) as f32);
            let mut s = Chaos::start(c, 0.3);
            let mut seen = 0;
            // 40 steps per turn; the first 60 turns are left out while the system settles.
            for _ in 0..(TURNS + 62) * 42 {
                s.tick([0.0, 0.0], 0.0, 0.0, TAU / 40.0 / PACE, 2, c, 0.0);
                if s.turns != seen {
                    seen = s.turns;
                    if let Some(t) = (seen as usize).checked_sub(60).and_then(|k| col.get_mut(k)) {
                        *t = s.peak / c;
                    }
                }
            }
        }
        all
    })
}
/// Turns of the free system at `edge`, as (x, y) in shares of `c`.
pub fn portrait(edge: f32, out: &mut [[f32; 2]]) {
    let c = edge_to_c(edge);
    let mut s = Chaos::start(c, 0.3);
    for k in 0..3200 + out.len() {
        s.tick([0.0, 0.0], 0.0, 0.0, TAU / 80.0 / PACE, 1, c, 0.0);
        if k >= 3200 {
            out[k - 3200] = [s.x / c, s.y / c];
        }
    }
}
