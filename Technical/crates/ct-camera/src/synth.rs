//! Made-up hands with known poses, for tests and for `--demo`.

use crate::frame::Frame;
use crate::geometry::Crop;
use crate::hand::{BONES, Hand, INPUT, POINTS, Points, Raw};

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub right: bool,
    /// Middle of the palm, share of picture width and height.
    pub x: f32,
    pub y: f32,
    /// Palm length as a share of the picture height.
    pub size: f32,
    /// Degrees; positive leans to the player's right.
    pub lean: f32,
    /// Degrees towards the camera.
    pub nod: f32,
    /// 0 straight fingers, 1 a fist.
    pub curl: f32,
    pub fan: f32,
    pub pinch: f32,
    pub w: f32,
    pub h: f32,
}
impl Default for Pose {
    fn default() -> Self {
        Self { right: true, x: 0.5, y: 0.5, size: 0.2, lean: 0.0, nod: 0.0, curl: 0.0, fan: 0.6, pinch: 0.0, w: 640.0, h: 480.0 }
    }
}

fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

impl Pose {
    /// In palm lengths, wrist at the origin, fingers up (negative y), palm to the camera
    /// (negative z). A right hand in the mirror has its thumb on the left.
    fn shape(&self) -> Points {
        let mut p = [[0.0; 3]; POINTS];
        let fingers = [
            ([-0.27, -0.95], -14.0, [0.45, 0.27, 0.22]),
            ([0.0, -1.0], -3.0, [0.50, 0.31, 0.23]),
            ([0.2, -0.93], 8.0, [0.46, 0.30, 0.22]),
            ([0.36, -0.8], 20.0, [0.36, 0.21, 0.20]),
        ];
        for (f, (base, fan, bones)) in fingers.into_iter().enumerate() {
            let k = 5 + 4 * f;
            let mut q = [base[0], base[1], 0.0];
            p[k] = q;
            // Closed fingers lean towards each other.
            let side = ([5.0, 1.0, -4.0, -10.0][f] + (fan - [5.0, 1.0, -4.0, -10.0][f]) * self.fan).to_radians() * (1.0 - self.curl);
            // An index finger that pinches is bent about half way.
            let curl = if f == 0 { self.curl.max(0.45 * self.pinch) } else { self.curl };
            let mut bend: f32 = 0.0;
            for (j, len) in bones.into_iter().enumerate() {
                bend += (curl * [85.0, 100.0, 65.0][j]).to_radians();
                q = [q[0] + len * bend.cos() * side.sin(), q[1] - len * bend.cos() * side.cos(), q[2] - len * bend.sin()];
                p[k + 1 + j] = q;
            }
        }
        let open = [[-0.25, -0.2, 0.0], [-0.5, -0.45, 0.0], [-0.68, -0.7, 0.0], [-0.8, -0.92, 0.0]];
        let fist = [[-0.25, -0.2, 0.0], [-0.42, -0.5, -0.15], [-0.35, -0.72, -0.4], [-0.1, -0.75, -0.55]];
        for j in 0..4 {
            p[1 + j] = lerp(open[j], fist[j], self.curl);
        }
        let meet = lerp(p[8], p[4], 0.35);
        for (j, i) in [(0.4, 3), (1.0, 4), (0.3, 7), (1.0, 8)] {
            p[i] = lerp(p[i], meet, j * self.pinch);
        }
        if !self.right {
            p.iter_mut().for_each(|q| q[0] = -q[0]);
        }
        p
    }
    pub fn hand(&self) -> Hand {
        let shape = self.shape();
        let (sn, cn) = self.nod.to_radians().sin_cos();
        let (sl, cl) = self.lean.to_radians().sin_cos();
        let k = self.size * self.h;
        let place = |q: [f32; 3]| {
            // Turn around the middle of the palm: first nod, then lean.
            let y = q[1] + 0.5;
            let (y, z) = (y * cn - q[2] * sn, y * sn + q[2] * cn);
            [q[0] * cl - y * sl, q[0] * sl + y * cl, z]
        };
        Hand {
            points: shape.map(|q| {
                let r = place(q);
                [self.x * self.w + r[0] * k, self.y * self.h + r[1] * k, r[2] * k]
            }),
            metric: shape.map(|q| place(q).map(|v| v * 0.09)),
            confidence: 1.0,
            right: if self.right { 1.0 } else { 0.0 },
        }
    }
    /// What the landmark network would answer for this hand in this crop.
    pub fn raw(&self, c: &Crop) -> Raw {
        let h = self.hand();
        let n = INPUT as f32;
        Raw {
            points: h.points.map(|p| {
                let q = c.from_picture(p[0], p[1]);
                [q[0] * n, q[1] * n, p[2] * n / c.size]
            }),
            metric: h.metric,
            confidence: h.confidence,
            looks_right: 1.0 - h.right,
        }
    }
}

/// The two hands of `--demo` at time `t` in seconds.
pub fn demo(t: f32) -> [Pose; 2] {
    let s = |period: f32, phase: f32| 0.5 + 0.5 * (std::f32::consts::TAU * (t / period + phase)).sin();
    let base = Pose::default();
    [
        Pose { x: 0.6 + 0.2 * s(7.0, 0.0), y: 0.42 + 0.22 * s(5.0, 0.2), size: 0.17 + 0.05 * s(9.0, 0.1), lean: 50.0 * (s(6.0, 0.4) - 0.5), pinch: s(4.0, 0.0).powi(3), curl: 0.6 * s(6.0, 0.55).powi(2), fan: 1.0, ..base },
        Pose { right: false, x: 0.2 + 0.12 * s(8.0, 0.5), y: 0.42 + 0.2 * s(6.5, 0.7), size: 0.15 + 0.05 * s(7.5, 0.6), lean: 40.0 * (s(5.5, 0.1) - 0.5), curl: s(4.5, 0.3), fan: 1.0, ..base },
    ]
}

/// A plain drawing of the demo hands, so that the preview has something to show.
pub fn draw(poses: &[Pose], t: f32) -> Frame {
    let mut f = Frame::new(640, 480);
    let glow = 40.0 + 20.0 * (t * 0.5).sin();
    for (y, row) in f.rgb.chunks_exact_mut(640 * 3).enumerate() {
        for (x, p) in row.chunks_exact_mut(3).enumerate() {
            let v = (glow + 30.0 * (1.0 - y as f32 / 480.0) + 10.0 * x as f32 / 640.0) as u8;
            p.copy_from_slice(&[v, v + 6, v + 10]);
        }
    }
    for h in poses.iter().map(Pose::hand) {
        let r = crate::channels::size(&h, 1.0) * 0.11;
        for (a, b) in BONES {
            let (a, b) = (h.xy(a), h.xy(b));
            let n = ((a[0] - b[0]).hypot(a[1] - b[1]) / (r * 0.3)).ceil().max(1.0) as usize;
            for i in 0..=n {
                let k = i as f32 / n as f32;
                disc(&mut f, a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, r, [150, 120, 104]);
            }
        }
    }
    f
}

pub fn disc(f: &mut Frame, cx: f32, cy: f32, r: f32, c: [u8; 3]) {
    let span = |c: f32, n: usize| ((c - r).max(0.0) as usize).min(n)..((c + r + 1.0).max(0.0) as usize).min(n);
    for y in span(cy, f.h) {
        for x in span(cx, f.w) {
            if (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) <= r {
                f.set(x, y, c);
            }
        }
    }
}
