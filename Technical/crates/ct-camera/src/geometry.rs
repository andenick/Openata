//! Tilted square crops, and how picture positions map into them and back.

use crate::frame::Frame;

/// A square region of a picture. `angle` 0 is upright; positive leans to the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crop {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub angle: f32,
}

/// The lean of the line from `base` to `tip`: 0 straight up, positive to the right.
pub fn lean(base: [f32; 2], tip: [f32; 2]) -> f32 {
    (tip[0] - base[0]).atan2(base[1] - tip[1])
}

impl Crop {
    /// The crop whose "up" is the direction from `base` to `tip` and that surrounds `points`:
    /// their bounding box in crop direction, moved up by `lift` of its height, longest side
    /// times `scale`.
    pub fn around(points: impl Iterator<Item = [f32; 2]>, base: [f32; 2], tip: [f32; 2], lift: f32, scale: f32) -> Self {
        let angle = lean(base, tip);
        let (s, c) = angle.sin_cos();
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in points {
            let q = [p[0] * c + p[1] * s, p[1] * c - p[0] * s];
            for k in 0..2 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        let (w, h) = (hi[0] - lo[0], hi[1] - lo[1]);
        let (u, v) = ((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0 - lift * h);
        Self { x: u * c - v * s, y: u * s + v * c, size: w.max(h) * scale, angle }
    }
    /// `u`, `v` from 0 to 1 inside the crop to picture pixels.
    pub fn to_picture(&self, u: f32, v: f32) -> [f32; 2] {
        let (s, c) = self.angle.sin_cos();
        let (dx, dy) = ((u - 0.5) * self.size, (v - 0.5) * self.size);
        [self.x + dx * c - dy * s, self.y + dx * s + dy * c]
    }
    pub fn from_picture(&self, x: f32, y: f32) -> [f32; 2] {
        let (s, c) = self.angle.sin_cos();
        let (dx, dy) = (x - self.x, y - self.y);
        [(dx * c + dy * s) / self.size + 0.5, (dy * c - dx * s) / self.size + 0.5]
    }
    pub fn is_usable(&self) -> bool {
        [self.x, self.y, self.size, self.angle].iter().all(|v| v.is_finite()) && self.size >= 8.0 && self.size < 1e5
    }
    /// Cuts the crop out as `n` by `n` RGB from 0 to 1, black outside the picture.
    pub fn cut(&self, f: &Frame, n: usize) -> Vec<f32> {
        let mut out = Vec::with_capacity(n * n * 3);
        // Two samples per direction once a target pixel covers more than two source pixels.
        let taps: &[f32] = if self.size > 2.0 * n as f32 { &[0.25, 0.75] } else { &[0.5] };
        let gain = 1.0 / (255.0 * (taps.len() * taps.len()) as f32);
        let o = self.to_picture(0.0, 0.0);
        let (s, c) = self.angle.sin_cos();
        let step = self.size / n as f32;
        for j in 0..n {
            for i in 0..n {
                let mut sum = [0.0; 3];
                for a in taps {
                    for b in taps {
                        let (dx, dy) = ((i as f32 + b) * step, (j as f32 + a) * step);
                        let p = f.sample(o[0] + dx * c - dy * s, o[1] + dx * s + dy * c);
                        (0..3).for_each(|k| sum[k] += p[k]);
                    }
                }
                out.extend(sum.map(|v| v * gain));
            }
        }
        out
    }
}

/// The whole picture fitted into a square of `n`, centred, black around it.
#[derive(Clone, Copy, Debug)]
pub struct Letterbox {
    /// Picture pixels per square pixel.
    pub scale: f32,
    pub left: f32,
    pub top: f32,
}

impl Letterbox {
    pub fn new(w: usize, h: usize, n: usize) -> Self {
        let scale = w.max(h) as f32 / n as f32;
        Self { scale, left: (n as f32 - w as f32 / scale) / 2.0, top: (n as f32 - h as f32 / scale) / 2.0 }
    }
    pub fn to_picture(&self, x: f32, y: f32) -> [f32; 2] {
        [(x - self.left) * self.scale, (y - self.top) * self.scale]
    }
    pub fn from_picture(&self, x: f32, y: f32) -> [f32; 2] {
        [x / self.scale + self.left, y / self.scale + self.top]
    }
    /// Averages every source pixel that falls into a target pixel, so thin fingers do not vanish.
    pub fn fit(&self, f: &Frame, n: usize) -> Vec<f32> {
        let mut out = vec![0.0; n * n * 3];
        let span = |k: usize, lead: f32, len: usize| {
            let a = ((k as f32 - lead) * self.scale).round().max(0.0) as usize;
            let b = ((k as f32 + 1.0 - lead) * self.scale).round().max(0.0) as usize;
            (a.min(len), if b == a && b < len && k as f32 >= lead { b + 1 } else { b.min(len) })
        };
        let cols: Vec<_> = (0..n).map(|x| span(x, self.left, f.w)).collect();
        for y in 0..n {
            let (y0, y1) = span(y, self.top, f.h);
            for (x, &(x0, x1)) in cols.iter().enumerate() {
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                let mut s = [0u32; 3];
                for r in y0..y1 {
                    for p in f.rgb[(r * f.w + x0) * 3..(r * f.w + x1) * 3].chunks_exact(3) {
                        (0..3).for_each(|c| s[c] += p[c] as u32);
                    }
                }
                let k = 1.0 / (255.0 * ((x1 - x0) * (y1 - y0)) as f32);
                (0..3).for_each(|c| out[(y * n + x) * 3 + c] = s[c] as f32 * k);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_round_trip() {
        let mut worst: f32 = 0.0;
        for k in 0..200 {
            let a = k as f32;
            let c = Crop { x: 100.0 + a, y: 300.0 - a, size: 40.0 + 2.0 * a, angle: (a - 100.0) * 0.031 };
            for (u, v) in [(0.0, 0.0), (1.0, 0.0), (0.3, 0.9), (0.5, 0.5)] {
                let p = c.to_picture(u, v);
                let q = c.from_picture(p[0], p[1]);
                worst = worst.max((q[0] - u).abs()).max((q[1] - v).abs());
            }
        }
        println!("crop round trip: worst error {worst:.1e} of the crop size");
        assert!(worst < 5e-6);
    }

    #[test]
    fn crop_follows_direction() {
        // A pointer from the base to the right: "up" in the crop must be picture right.
        let pts = [[100.0, 100.0], [140.0, 100.0], [120.0, 110.0], [120.0, 90.0]];
        let c = Crop::around(pts.iter().copied(), pts[0], pts[1], 0.0, 2.0);
        assert!((c.angle - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        assert!((c.x - 120.0).abs() < 1e-3 && (c.y - 100.0).abs() < 1e-3 && (c.size - 80.0).abs() < 1e-3, "{c:?}");
        let tip = c.from_picture(140.0, 100.0);
        assert!((tip[0] - 0.5).abs() < 1e-5 && (tip[1] - 0.25).abs() < 1e-5, "{tip:?}");
        // Lifted crops move towards the tip.
        assert!(Crop::around(pts.iter().copied(), pts[0], pts[1], 0.5, 2.0).x > 130.0);
    }

    #[test]
    fn cut_shows_what_is_there() {
        let mut f = Frame::new(200, 200);
        for y in 0..200 {
            for x in 0..200 {
                f.set(x, y, [x as u8, y as u8, 0]);
            }
        }
        for angle in [0.0, 0.7, -2.0] {
            for size in [60.0, 130.0] {
                let c = Crop { x: 100.0, y: 100.0, size, angle };
                let t = c.cut(&f, 32);
                for (i, j) in [(0, 0), (31, 0), (12, 25)] {
                    let p = c.to_picture((i as f32 + 0.5) / 32.0, (j as f32 + 0.5) / 32.0);
                    let k = (j * 32 + i) * 3;
                    assert!((t[k] * 255.0 - (p[0] - 0.5)).abs() < 0.6 && (t[k + 1] * 255.0 - (p[1] - 0.5)).abs() < 0.6);
                }
            }
        }
    }

    #[test]
    fn letterbox_round_trip_and_content() {
        for (w, h) in [(640, 480), (480, 640), (1280, 720), (100, 80)] {
            let l = Letterbox::new(w, h, 192);
            let q = l.from_picture(33.0, 44.0);
            let p = l.to_picture(q[0], q[1]);
            assert!((p[0] - 33.0).abs() < 1e-3 && (p[1] - 44.0).abs() < 1e-3);
            let mut f = Frame::new(w, h);
            f.rgb.fill(255);
            let t = l.fit(&f, 192);
            let lit = t.chunks_exact(3).filter(|p| p[0] > 0.5).count() as f32 / (192.0 * 192.0);
            let want = w.min(h) as f32 / w.max(h) as f32;
            assert!((lit - want).abs() < 0.015, "{w}x{h}: {lit} instead of {want}");
        }
    }
}
