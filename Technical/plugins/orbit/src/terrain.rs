//! Landscapes to orbit on. Each is a periodic grid of control points read as a cubic B-spline
//! surface: smooth in slope and curvature, so a trip across it has no corners that would alias.
//! Five copies, each worn down twice as far as the last, take the place of a filter.

use ct_dsp::util::{Rng, fast_tanh};
use std::sync::OnceLock;

pub const NAMES: &[&str] = &["Hills", "Dunes", "Ripples", "Ridges", "Terraces", "Peaks", "Canyon", "Moor"];
/// Points along one side of the tile.
pub const N: usize = 64;
pub const LEVELS: usize = 5;
/// Finest detail of each level, in waves per tile.
pub const DETAIL: f32 = 20.0;

pub struct Terrain {
    /// `LEVELS` grids of `N * N` heights, one after another.
    z: Vec<f32>,
}

/// A handful of waves that fit the tile exactly.
struct Waves(Vec<(f32, f32, f32, f32)>);
impl Waves {
    fn new(seed: u64, lo: i32, hi: i32, slope: f32) -> Self {
        let mut rng = Rng::new(seed);
        let mut v = vec![];
        for kx in -hi..=hi {
            for ky in 0..=hi {
                let k = ((kx * kx + ky * ky) as f32).sqrt();
                if (ky == 0 && kx <= 0) || k < lo as f32 || k > hi as f32 + 0.3 {
                    continue;
                }
                v.push((kx as f32, ky as f32, rng.uniform(), k.powf(-slope) * rng.range(0.4, 1.0)));
            }
        }
        let p = v.iter().map(|w| w.3 * w.3 * 0.5).sum::<f32>().sqrt();
        v.iter_mut().for_each(|w| w.3 /= p);
        Self(v)
    }
    /// Standard deviation 1.
    fn at(&self, x: f32, y: f32) -> f32 {
        self.0.iter().map(|(kx, ky, p, a)| a * (std::f32::consts::TAU * (kx * x + ky * y + p)).sin()).sum()
    }
}

/// Shortest way round the tile.
fn wrap(d: f32) -> f32 {
    d - d.round()
}

impl Terrain {
    fn build(kind: usize) -> Self {
        let seed = 0x6F72_6269 + kind as u64 * 7;
        let (soft, rough) = (if kind == 0 { Waves::new(seed, 1, 4, 0.75) } else { Waves::new(seed, 1, 2, 0.6) }, Waves::new(seed + 1, 3, 14, 1.5));
        let mut rng = Rng::new(seed + 2);
        let peaks: Vec<[f32; 4]> = (0..15).map(|_| [rng.uniform(), rng.uniform(), rng.range(0.035, 0.085), rng.range(0.5, 1.0) * if rng.uniform() < 0.25 { -0.8 } else { 1.0 }]).collect();
        let height = |x: f32, y: f32| -> f32 {
            let s = soft.at(x, y);
            match kind {
                0 => s,
                1 => {
                    // A long climb and a short slip face, bent by the hills.
                    let p = (2.0 * x + y + 0.13 * s).rem_euclid(1.0);
                    let face = 0.16;
                    2.0 * (if p < 1.0 - face { p / (1.0 - face) } else { (1.0 - p) / face }) - 1.0 + 0.35 * s
                }
                2 => {
                    let d = (wrap(x - 0.5).powi(2) + wrap(y - 0.5).powi(2)).sqrt();
                    (std::f32::consts::TAU * (6.5 * d + 0.06 * s)).cos() * (1.2 - 1.5 * d) + 0.3 * s
                }
                3 => 1.6 - 1.7 * (0.75 * s + 0.35 * rough.at(x, y)).abs(),
                4 => {
                    let v = 1.9 * s + 0.12 * rough.at(x, y);
                    v.floor() + (0.5 + 0.5 * fast_tanh(9.0 * (v - v.floor() - 0.5)))
                }
                5 => peaks.iter().map(|p| p[3] * (-(wrap(x - p[0]).powi(2) + wrap(y - p[1]).powi(2)) / (p[2] * p[2])).exp()).sum::<f32>() * 2.0,
                6 => fast_tanh(4.5 * (s + 0.25 * rough.at(x, y)).sin()) + 0.15 * rough.at(x, y),
                _ => 0.6 * s + 0.8 * rough.at(x, y),
            }
        };
        let mut g: Vec<f32> = (0..N * N).map(|i| height((i % N) as f32 / N as f32, (i / N) as f32 / N as f32)).collect();
        let mean = g.iter().sum::<f32>() / g.len() as f32;
        g.iter_mut().for_each(|v| *v -= mean);
        let top = g.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        g.iter_mut().for_each(|v| *v /= top);
        let mut z = Vec::with_capacity(N * N * LEVELS);
        for l in 0..LEVELS {
            // A Gaussian that has fallen by 20 dB at this level's finest detail.
            let k = DETAIL / (1 << l) as f32;
            let sigma = 0.34 / k * N as f32;
            let reach = (sigma * 3.5).ceil() as i32;
            let w: Vec<f32> = (-reach..=reach).map(|i| (-0.5 * (i as f32 / sigma).powi(2)).exp()).collect();
            let sum: f32 = w.iter().sum();
            let pass = |src: &[f32], dx: usize, dy: usize| -> Vec<f32> {
                (0..N * N)
                    .map(|i| {
                        let (x, y) = (i % N, i / N);
                        w.iter()
                            .enumerate()
                            .map(|(j, w)| {
                                let d = (j as i32 - reach).rem_euclid(N as i32) as usize;
                                w * src[(y + d * dy) % N * N + (x + d * dx) % N]
                            })
                            .sum::<f32>()
                            / sum
                    })
                    .collect()
            };
            z.extend(pass(&pass(&g, 1, 0), 0, 1));
        }
        Self { z }
    }

    /// Height at a place, `level` 0..=4 from sharp to worn. Coordinates may lie outside the tile.
    #[inline]
    pub fn at(&self, x: f32, y: f32, level: f32) -> f32 {
        let split = |v: f32| {
            let v = v * N as f32;
            let i = v.floor();
            let t = v - i;
            let (s, t2) = (1.0 - t, t * t);
            let s2 = s * s;
            let w = [s2 * s / 6.0, (4.0 - 6.0 * t2 + 3.0 * t2 * t) / 6.0, (4.0 - 6.0 * s2 + 3.0 * s2 * s) / 6.0, t2 * t / 6.0];
            (i as i32, w)
        };
        let ((ix, wx), (iy, wy)) = (split(x), split(y));
        let l = level.clamp(0.0, (LEVELS - 1) as f32 - 1e-3);
        let (l0, f) = (l as usize, l.fract());
        let (a, b) = (&self.z[l0 * N * N..(l0 + 1) * N * N], &self.z[(l0 + 1) * N * N..(l0 + 2) * N * N]);
        let m = N - 1;
        let cols = [0, 1, 2, 3].map(|k| (ix + k - 1) as usize & m);
        let mut sum = 0.0;
        for (j, wy) in wy.iter().enumerate() {
            let row = ((iy + j as i32 - 1) as usize & m) * N;
            let mut s = 0.0;
            for (c, wx) in cols.iter().zip(&wx) {
                let k = row + c;
                s += wx * (a[k] + f * (b[k] - a[k]));
            }
            sum += wy * s;
        }
        sum
    }
}

pub fn terrains() -> &'static [Terrain] {
    static T: OnceLock<Vec<Terrain>> = OnceLock::new();
    T.get_or_init(|| (0..NAMES.len()).map(Terrain::build).collect())
}
