//! Steadying, scaling, and what happens when a hand leaves.
//!
//! Each channel goes through a One Euro filter (Casiez, Roussel and Vogel, "1€ Filter", CHI 2012):
//! a low-pass whose cutoff rises with speed, so a still hand is still and a quick one is not late.

use crate::settings::{Leave, Settings};
use crate::{COUNT, SCENE, rest};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub struct OneEuro {
    /// Hertz at rest. Lower is calmer.
    pub still: f32,
    /// Additional hertz per unit of speed (full ranges per second).
    pub quick: f32,
    state: Option<(f32, f32)>,
}

impl OneEuro {
    pub fn new(still: f32, quick: f32) -> Self {
        Self { still, quick, state: None }
    }
    pub fn reset(&mut self) {
        self.state = None;
    }
    pub fn step(&mut self, x: f32, dt: f32) -> f32 {
        let blend = |hz: f32| 1.0 / (1.0 + 1.0 / (TAU * hz * dt.max(1e-4)));
        let Some((y, speed)) = self.state else {
            self.state = Some((x, 0.0));
            return x;
        };
        // Speed is taken against the smoothed value and is itself smoothed at 1 Hz.
        let speed = speed + ((x - y) / dt.max(1e-4) - speed) * blend(1.0);
        let y = y + (x - y) * blend(self.still + self.quick * speed.abs());
        self.state = Some((y, speed));
        y
    }
}

/// A hand may vanish for a picture or two without anything happening.
pub const PATIENCE: f32 = 0.25;
/// Time constant of the way back to rest, and of taking over when a hand appears.
const RETURN: f32 = 0.35;
const TAKE_OVER: f32 = 0.08;

#[derive(Clone, Copy)]
struct Lane {
    filter: OneEuro,
    out: f32,
    /// Smoothed input before scaling, for learning ranges.
    seen: f32,
    missing: f32,
    /// How far the last value from before a hand appeared still counts.
    old: f32,
    from: f32,
}

/// All channels: raw numbers in, finished values out.
pub struct Shaper {
    lanes: [Lane; COUNT],
}

impl Default for Shaper {
    fn default() -> Self {
        let lane = |i| Lane { filter: OneEuro::new(1.0, 4.0), out: rest(i), seen: rest(i), missing: 1e3, old: 0.0, from: rest(i) };
        Self { lanes: std::array::from_fn(lane) }
    }
}

/// `low` maps to 0 and `high` to 1.
pub fn scale(v: f32, [low, high]: [f32; 2]) -> f32 {
    ((v - low) / (high - low).max(0.02)).clamp(0.0, 1.0)
}

impl Shaper {
    /// `None` means that the hand for this channel is not in the picture.
    pub fn step(&mut self, raw: &[Option<f32>; COUNT], s: &Settings, dt: f32) -> [f32; COUNT] {
        let dt = dt.clamp(1e-3, 0.5);
        for (i, l) in self.lanes.iter_mut().enumerate() {
            match raw[i].filter(|v| v.is_finite()) {
                Some(x) => {
                    if l.missing > PATIENCE {
                        l.filter.reset();
                        // Scene channels have no "appearing": they start with the camera.
                        (l.from, l.old) = (l.out, if i < SCENE { 1.0 } else { 0.0 });
                    }
                    l.missing = 0.0;
                    // Calm 0 to 1 is 4 Hz down to 0.25 Hz at rest; 0.5 is the usual 1 Hz.
                    l.filter.still = 4.0 * 0.0625f32.powf(s.calm.clamp(0.0, 1.0));
                    l.seen = l.filter.step(x, dt);
                    l.old *= (-dt / TAKE_OVER).exp();
                    let v = scale(l.seen, s.range(i));
                    l.out = v + (l.from - v) * l.old;
                }
                None => {
                    l.missing += dt;
                    if l.missing > PATIENCE && s.leave == Leave::Rest {
                        l.out += (rest(i) - l.out) * (1.0 - (-dt / RETURN).exp());
                    }
                }
            }
        }
        self.lanes.map(|l| l.out)
    }
    /// The steadied numbers before range scaling, `None` for hands that are away.
    pub fn seen(&self) -> [Option<f32>; COUNT] {
        self.lanes.map(|l| (l.missing == 0.0).then_some(l.seen))
    }
}

/// Learning a range: remembers the lowest and highest value seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Learn {
    pub low: f32,
    pub high: f32,
}

impl Default for Learn {
    fn default() -> Self {
        Self { low: f32::MAX, high: f32::MIN }
    }
}

impl Learn {
    pub fn add(&mut self, v: f32) {
        self.low = self.low.min(v);
        self.high = self.high.max(v);
    }
    /// `None` if there was too little movement to be meant.
    pub fn range(&self) -> Option<[f32; 2]> {
        (self.high - self.low >= 0.05).then_some([self.low, self.high])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(k: usize) -> f32 {
        // A fixed, well-mixed sequence between -1 and 1.
        let mut x = (k as u32).wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
        x ^= x >> 15;
        x = x.wrapping_mul(0x2c1b_3c6d);
        x ^= x >> 12;
        x as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
    fn deviation(v: &[f32]) -> f32 {
        let m = v.iter().sum::<f32>() / v.len() as f32;
        (v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32).sqrt()
    }

    #[test]
    fn still_hands_are_still_and_quick_moves_are_quick() {
        let dt = 1.0 / 30.0;
        let mut f = OneEuro::new(1.0, 4.0);
        let input: Vec<f32> = (0..600).map(|k| 0.5 + 0.02 * noise(k)).collect();
        let out: Vec<f32> = input.iter().map(|&x| f.step(x, dt)).collect();
        let (a, b) = (deviation(&input[60..]), deviation(&out[60..]));
        // A quick swipe: the whole range in 0.2 s. How late is the middle?
        let (mut f, mut t_in, mut t_out) = (OneEuro::new(1.0, 4.0), None, None);
        for k in 0..90 {
            let x = ((k as f32 * dt - 1.0) / 0.2).clamp(0.0, 1.0);
            let y = f.step(x, dt);
            t_in = t_in.or((x >= 0.5).then_some(k));
            t_out = t_out.or((y >= 0.5).then_some(k));
        }
        let late = (t_out.unwrap() - t_in.unwrap()) as f32 * dt * 1000.0;
        println!("filter: jitter {a:.4} becomes {b:.4} ({:.1} times less); a 200 ms swipe arrives {late:.0} ms late", a / b);
        assert!(b < a / 2.5 && late <= 70.0);
    }

    #[test]
    fn frame_rate_does_not_change_the_character() {
        let run = |fps: f32| {
            let mut f = OneEuro::new(1.0, 0.0);
            f.step(0.0, 1.0 / fps);
            (0..(0.3 * fps) as usize).fold(0.0, |_, _| f.step(1.0, 1.0 / fps))
        };
        assert!((run(30.0) - run(120.0)).abs() < 0.05, "{} {}", run(30.0), run(120.0));
    }

    fn all(v: Option<f32>) -> [Option<f32>; COUNT] {
        [v; COUNT]
    }

    #[test]
    fn a_leaving_hand_rests_or_holds() {
        let dt = 1.0 / 30.0;
        for leave in [Leave::Rest, Leave::Hold] {
            let s = Settings { leave, ..Settings::default() };
            let mut p = Shaper::default();
            for _ in 0..60 {
                p.step(&all(Some(0.8)), &s, dt);
            }
            // Up to a quarter of a second nothing happens at all.
            for _ in 0..7 {
                assert!((p.step(&all(None), &s, dt)[0] - 0.8).abs() < 1e-3);
            }
            let mut last = 0.8;
            for _ in 0..90 {
                let v = p.step(&all(None), &s, dt)[0];
                assert!(v <= last + 1e-6 && last - v < 0.1, "no jumps");
                last = v;
            }
            let v = p.step(&all(None), &s, dt);
            match leave {
                Leave::Rest => assert!(v[0] < 0.01 && (v[crate::channels::TILT] - 0.5).abs() < 0.01),
                Leave::Hold => assert!((v[0] - 0.8).abs() < 1e-3 && (v[crate::channels::TILT] - 0.8).abs() < 1e-3),
            }
            // Coming back somewhere else takes over quickly but without a jump.
            let before = v[0];
            let first = p.step(&all(Some(0.3)), &s, dt)[0];
            assert!((first - before).abs() < 0.6 * (0.3 - before).abs());
            let v = (0..15).fold(0.0, |_, _| p.step(&all(Some(0.3)), &s, dt)[0]);
            assert!((v - 0.3).abs() < 0.01, "{v}");
        }
    }

    #[test]
    fn learned_ranges() {
        let mut l = Learn::default();
        assert!(l.range().is_none());
        [0.3, 0.31].iter().for_each(|&v| l.add(v));
        assert!(l.range().is_none(), "a resting hand is not a range");
        [0.62, 0.25].iter().for_each(|&v| l.add(v));
        assert_eq!(l.range(), Some([0.25, 0.62]));
        assert_eq!([0.2, 0.25, 0.435, 0.62, 0.9].map(|v| (scale(v, [0.25, 0.62]) * 100.0).round()), [0.0, 0.0, 50.0, 100.0, 100.0]);
    }

    #[test]
    fn broken_numbers_count_as_missing() {
        let mut p = Shaper::default();
        let s = Settings::default();
        for v in [f32::NAN, f32::INFINITY, 0.4, f32::NEG_INFINITY] {
            assert!(p.step(&all(Some(v)), &s, 0.0).iter().all(|v| v.is_finite()));
        }
    }
}
