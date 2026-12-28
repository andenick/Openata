//! From 21 landmarks to six numbers per hand.
//!
//! Openness and pinch are measured on the metric landmarks, so they do not change when the hand
//! turns away from the camera or comes closer. Lengths are divided by the palm, wrist to base of
//! the middle finger. The limits were set on photographs: fists stretch to 0.77 palms, spread
//! hands to 1.66 with 0.78 between thumb and index finger (`tests/pictures.rs`). Those are few
//! hands, so every player can teach their own range in the window.

use crate::hand::{Hand, Points};
use crate::{COUNT, PER_HAND, SPREAD};

pub const HEIGHT: usize = 0;
pub const SIDE: usize = 1;
pub const OPEN: usize = 2;
pub const PINCH: usize = 3;
pub const TILT: usize = 4;
pub const NEAR: usize = 5;

/// Lean that gives 0 or 1, in degrees either way.
const FULL_TILT: f32 = 60.0;

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt()
}
/// 0 at `a`, 1 at `b`, straight in between; `a` may be the larger one.
fn ramp(v: f32, a: f32, b: f32) -> f32 {
    ((v - a) / (b - a)).clamp(0.0, 1.0)
}

fn palm(p: &Points) -> f32 {
    dist(p[0], p[9]).max(1e-6)
}
/// How far a finger tip is from the wrist, in palms: about 0.8 folded, 1.7 straight.
pub fn reach(p: &Points, tip: usize) -> f32 {
    dist(p[tip], p[0]) / palm(p)
}
/// Thumb tip to index tip, in palms.
pub fn gap(p: &Points) -> f32 {
    dist(p[4], p[8]) / palm(p)
}
/// Mean reach of the four fingers.
pub fn stretch(p: &Points) -> f32 {
    [8, 12, 16, 20].iter().map(|&t| reach(p, t)).sum::<f32>() / 4.0
}
/// Index tip to little finger tip, in palms.
pub fn fan(p: &Points) -> f32 {
    dist(p[8], p[20]) / palm(p)
}
pub fn openness(p: &Points) -> f32 {
    let (r, fan) = (stretch(p), fan(p));
    // Straight fingers held together reach 0.85; spreading them gives the rest.
    0.85 * ramp(r, 0.95, 1.6) + 0.15 * ramp(fan, 0.55, 0.82) * ramp(r, 1.3, 1.6)
}
pub fn pinch(p: &Points) -> f32 {
    // In a fist the thumb also lies near the index finger, but that finger is folded.
    ramp(gap(p), 0.6, 0.15) * ramp(reach(p, 8), 0.95, 1.15)
}
/// Degrees from upright, positive to the player's right.
pub fn lean(h: &Hand) -> f32 {
    crate::geometry::lean(h.xy(0), h.xy(9)).to_degrees()
}
/// Palm length as a share of the picture height, not shortened by leaning towards the camera.
pub fn size(h: &Hand, height: f32) -> f32 {
    // Across the palm (index to little finger base) is about 0.62 of its length and keeps its
    // size when the hand nods, so whichever says "larger" is right.
    dist(h.points[0], h.points[9]).max(dist(h.points[5], h.points[17]) / 0.62) / height
}

/// Per hand memory: which way a hand that hangs upside down was leaning.
#[derive(Default, Clone, Copy)]
pub struct Reader {
    side: f32,
}

impl Reader {
    pub fn read(&mut self, h: &Hand, w: f32, height: f32) -> [f32; PER_HAND] {
        let c = h.centre();
        let mut a = lean(h);
        // Straight down is both +180 and -180 degrees. Stay on the side it came from.
        if a.abs() > 140.0 && self.side * a < 0.0 {
            a = -a;
        } else {
            self.side = a.signum();
        }
        let s = size(h, height).max(1e-4);
        // The palm's centre cannot reach the edge while the whole hand is visible.
        [
            1.0 - ramp(c[1] / height, 0.15, 0.85),
            ramp(c[0] / w, 0.1, 0.9),
            openness(&h.metric),
            pinch(&h.metric),
            ramp(a, -FULL_TILT, FULL_TILT),
            // Size goes with one over distance; the logarithm makes equal steps feel equal.
            ramp(s.ln(), 0.08f32.ln(), 0.45f32.ln()),
        ]
    }
}

/// The hand channels, `None` where the hand they need is not in the picture.
#[derive(Default)]
pub struct Hands([Reader; 2]);

impl Hands {
    pub fn read(&mut self, right: Option<&Hand>, left: Option<&Hand>, w: usize, h: usize) -> [Option<f32>; COUNT] {
        let (w, h) = (w as f32, h as f32);
        let mut out = [None; COUNT];
        for (k, hand) in [right, left].into_iter().enumerate() {
            match hand {
                Some(x) => self.0[k].read(x, w, h).into_iter().enumerate().for_each(|(i, v)| out[k * PER_HAND + i] = Some(v)),
                None => self.0[k] = Reader::default(),
            }
        }
        if let (Some(r), Some(l)) = (right, left) {
            let (a, b) = (r.centre(), l.centre());
            out[SPREAD] = Some(ramp((a[0] - b[0]).hypot(a[1] - b[1]) / w, 0.12, 0.75));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::Pose;

    fn read(p: Pose) -> [f32; PER_HAND] {
        Reader::default().read(&p.hand(), 640.0, 480.0)
    }

    #[test]
    fn fist_open_pinch() {
        let base = Pose::default();
        let table = [
            ("fist", Pose { curl: 1.0, ..base }, 0.0..0.12, 0.0..0.15),
            ("half closed", Pose { curl: 0.5, ..base }, 0.2..0.75, 0.0..0.6),
            ("flat, fingers together", Pose { fan: 0.0, ..base }, 0.75..0.92, 0.0..0.3),
            ("open and spread", Pose { fan: 1.0, ..base }, 0.93..1.01, 0.0..0.05),
            ("pinch, others straight", Pose { pinch: 1.0, ..base }, 0.55..1.01, 0.95..1.01),
            // Starts late on purpose: relaxed open hands measure a gap of 0.77 (`tests/pictures.rs`).
            ("half a pinch", Pose { pinch: 0.5, ..base }, 0.55..1.01, 0.1..0.6),
        ];
        for (name, p, open, pin) in table {
            // The same at every distance, lean and turn, for both hands.
            for right in [true, false] {
                for (size, lean) in [(0.1, 0.0), (0.3, 40.0), (0.2, -70.0)] {
                    let v = read(Pose { right, size, lean, ..p });
                    if right && size == 0.1 {
                        println!("{name}: open {:.2}, pinch {:.2}", v[OPEN], v[PINCH]);
                    }
                    assert!(open.contains(&v[OPEN]) && pin.contains(&v[PINCH]), "{name}: open {} pinch {}", v[OPEN], v[PINCH]);
                }
            }
        }
        // Closing the hand only ever closes it.
        let v: Vec<f32> = (0..=20).map(|k| read(Pose { curl: k as f32 / 20.0, ..base })[OPEN]).collect();
        assert!(v.windows(2).all(|w| w[1] <= w[0] + 1e-3), "{v:?}");
        let v: Vec<f32> = (0..=20).map(|k| read(Pose { pinch: k as f32 / 20.0, ..base })[PINCH]).collect();
        assert!(v.windows(2).all(|w| w[1] >= w[0] - 1e-3), "{v:?}");
    }

    #[test]
    fn position_tilt_distance() {
        let base = Pose::default();
        let up = read(Pose { x: 0.8, y: 0.3, ..base });
        let down = read(Pose { x: 0.2, y: 0.7, ..base });
        assert!(up[HEIGHT] > down[HEIGHT] + 0.4 && up[SIDE] > down[SIDE] + 0.6);
        for (deg, want) in [(0.0, 0.5), (30.0, 0.75), (-30.0, 0.25), (60.0, 1.0), (-60.0, 0.0), (100.0, 1.0), (-100.0, 0.0)] {
            let v = read(Pose { lean: deg, ..base })[TILT];
            assert!((v - want).abs() < 0.02, "{deg} degrees: {v}");
        }
        let near: Vec<f32> = [0.09, 0.18, 0.36].iter().map(|&size| read(Pose { size, ..base })[NEAR]).collect();
        assert!((near[1] - near[0] - (near[2] - near[1])).abs() < 0.01, "halving the distance is one equal step: {near:?}");
        assert!(near[0] < 0.1 && near[2] > 0.8);
        // Nodding 50 degrees towards the camera shortens the palm to 64 %, but is not "farther".
        let (flat, nod) = (read(base)[NEAR], read(Pose { nod: 50.0, ..base })[NEAR]);
        assert!((flat - nod).abs() < 0.08, "{flat} {nod}");
    }

    #[test]
    fn upside_down_does_not_flicker() {
        let mut r = Reader::default();
        let at = |r: &mut Reader, lean| r.read(&Pose { lean, ..Pose::default() }.hand(), 640.0, 480.0)[TILT];
        for d in (0..=170).step_by(10) {
            at(&mut r, d as f32);
        }
        for d in [178.0, -178.0, 179.0, -170.0, 175.0] {
            assert_eq!(at(&mut r, d), 1.0);
        }
        // Coming back over the other side is accepted once it is clear.
        assert_eq!(at(&mut r, -120.0), 0.0);
    }

    #[test]
    fn spread_needs_both() {
        let a = Pose { x: 0.2, right: false, ..Pose::default() }.hand();
        let b = Pose { x: 0.8, ..Pose::default() }.hand();
        let mut h = Hands::default();
        assert!(h.read(Some(&b), Some(&a), 640, 480)[SPREAD].unwrap() > 0.7);
        let one = h.read(Some(&b), None, 640, 480);
        assert!(one[SPREAD].is_none() && one[0].is_some() && one[PER_HAND].is_none());
    }
}
