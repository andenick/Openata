//! Movement, light and warmth. Plain arithmetic, no network, a fraction of a millisecond.

use crate::frame::Frame;
use crate::{COUNT, SCENE};

/// Cells of the coarse picture on which everything is measured.
const W: usize = 80;
const H: usize = 60;
/// Change of a cell, out of 255, that still counts as camera noise.
const NOISE: f32 = 6.0;

#[derive(Default)]
pub struct Scene {
    last: Vec<f32>,
    /// Where the last clear movement was. Stays there while nothing moves.
    side: f32,
    height: f32,
}

/// Mean red, green, blue per cell. Skips pixels in large pictures.
fn coarse(f: &Frame) -> Vec<[f32; 3]> {
    let mut out = Vec::with_capacity(W * H);
    for j in 0..H {
        let (y0, y1) = (j * f.h / H, ((j + 1) * f.h / H).max(j * f.h / H + 1).min(f.h));
        for i in 0..W {
            let (x0, x1) = (i * f.w / W, ((i + 1) * f.w / W).max(i * f.w / W + 1).min(f.w));
            let (mut s, mut n) = ([0u32; 3], 0);
            for y in (y0..y1).step_by(2) {
                for p in f.rgb[(y * f.w + x0) * 3..(y * f.w + x1) * 3].chunks_exact(3) {
                    (0..3).for_each(|c| s[c] += p[c] as u32);
                    n += 1;
                }
            }
            out.push(s.map(|v| v as f32 / n.max(1) as f32));
        }
    }
    out
}

impl Scene {
    pub fn new() -> Self {
        Self { last: vec![], side: 0.5, height: 0.5 }
    }
    /// Movement amount, side, height, light, warmth. `f` is already mirrored.
    pub fn read(&mut self, f: &Frame) -> [f32; COUNT - SCENE] {
        let c = coarse(f);
        let grey: Vec<f32> = c.iter().map(|p| 0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]).collect();
        let n = grey.len() as f32;
        let mean = |k: usize| c.iter().map(|p| p[k]).sum::<f32>() / n;
        let light = grey.iter().sum::<f32>() / n / 255.0;
        let (r, b) = (mean(0), mean(2));
        // A dark picture has no meaningful colour, so it slides to the middle.
        let warmth = 0.5 + 1.25 * (r - b) / (r + b).max(24.0);

        let mut amount = 0.0;
        if self.last.len() == grey.len() {
            // The median change is a lamp or the camera's own exposure, not a movement.
            let mut d: Vec<f32> = grey.iter().zip(&self.last).map(|(a, b)| a - b).collect();
            let mut sorted = d.clone();
            let (_, m, _) = sorted.select_nth_unstable_by(W * H / 2, f32::total_cmp);
            let m = *m;
            d.iter_mut().for_each(|v| *v = ((*v - m).abs() - NOISE).max(0.0).min(40.0));
            let total: f32 = d.iter().sum();
            if total > 60.0 {
                let mut at = [0.0; 2];
                for (k, v) in d.iter().enumerate() {
                    at[0] += v * ((k % W) as f32 + 0.5) / W as f32;
                    at[1] += v * ((k / W) as f32 + 0.5) / H as f32;
                }
                self.side = at[0] / total;
                self.height = 1.0 - at[1] / total;
            }
            // Root, so that a waving finger and a dancing person both use the range. A tenth of
            // the picture changing strongly is full.
            amount = (total / (40.0 * n * 0.1)).sqrt();
        }
        self.last = grey;
        [amount, self.side, self.height, light, warmth].map(|v| v.clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::disc;

    fn plain(c: [u8; 3]) -> Frame {
        let mut f = Frame::new(320, 240);
        f.rgb.chunks_exact_mut(3).for_each(|p| p.copy_from_slice(&c));
        f
    }
    fn ball(x: f32, y: f32) -> Frame {
        let mut f = plain([60; 3]);
        disc(&mut f, x, y, 18.0, [220; 3]);
        f
    }

    #[test]
    fn movement_is_found_where_it_is() {
        let mut worst: f32 = 0.0;
        for (x, y) in [(60.0, 60.0), (260.0, 60.0), (160.0, 200.0)] {
            let mut s = Scene::new();
            s.read(&ball(x - 5.0, y));
            let v = s.read(&ball(x + 5.0, y));
            worst = worst.max((v[1] - x / 320.0).abs()).max((v[2] - (1.0 - y / 240.0)).abs());
            assert!(v[0] > 0.1);
            // When it stops, the amount drops to nothing and the place stays.
            let w = s.read(&ball(x + 5.0, y));
            assert_eq!((w[0], w[1], w[2]), (0.0, v[1], v[2]));
        }
        println!("movement centre: worst error {worst:.4} of the picture");
        assert!(worst < 0.01);
    }

    #[test]
    fn more_movement_is_more() {
        let go = |d: f32| {
            let mut s = Scene::new();
            s.read(&ball(100.0, 120.0));
            s.read(&ball(100.0 + d, 120.0))[0]
        };
        let v = [0.0, 2.0, 8.0, 40.0].map(go);
        assert!(v[0] == 0.0 && v.windows(2).all(|w| w[1] > w[0]), "{v:?}");
    }

    #[test]
    fn noise_and_lamps_are_not_movement() {
        let mut s = Scene::new();
        let grain = |seed: u32, level: u8| {
            let mut f = plain([level; 3]);
            for (k, v) in f.rgb.iter_mut().enumerate() {
                let r = (k as u32 ^ seed).wrapping_mul(0x9E37_79B9) >> 27;
                *v = v.saturating_add(r as u8 / 2);
            }
            f
        };
        s.read(&grain(1, 90));
        assert_eq!(s.read(&grain(7, 90))[0], 0.0, "sensor noise");
        assert_eq!(s.read(&grain(9, 130))[0], 0.0, "a lamp");
    }

    #[test]
    fn light_and_warmth() {
        let at = |c| {
            let v = Scene::new().read(&plain(c));
            (v[3], v[4])
        };
        assert_eq!((at([0; 3]).0, at([255; 3]).0), (0.0, 1.0));
        assert_eq!((at([128; 3]).1, at([4, 0, 0]).1 < 0.75), (0.5, true));
        assert!(at([220, 150, 90]).1 > 0.9 && at([90, 150, 220]).1 < 0.1);
    }
}
