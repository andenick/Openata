//! Band-limited steps and corners, after E. Brandt, "Hard Sync Without Aliasing" (ICMC 2001).
//!
//! `ct_dsp::osc::BlepBuffer` keeps harmonics up to 0.9 of Nyquist. Here a saturating filter
//! follows at twice the host rate, so the kernel stops at 0.54 of Nyquist instead (26 kHz of 48):
//! products of second and third order then have nowhere to fold back to.

use std::sync::LazyLock;

pub const HALF: usize = 16;
const RES: usize = 256;
const RING: usize = 64;
const CUT: f64 = 0.54;

/// The smoothed unit step and its integral for one place of the edge between two samples: values
/// this far, and up to [`HALF`] - 1 samples further, before the edge. Behind it both follow by
/// symmetry.
type Row = [[f32; HALF]; 2];
static KERNEL: LazyLock<Vec<Row>> = LazyLock::new(|| {
    let bessel = |x: f64| {
        let (mut sum, mut t) = (1.0, 1.0);
        for k in 1..40 {
            t *= (x / (2.0 * k as f64)).powi(2);
            sum += t;
        }
        sum
    };
    let beta = 9.0;
    let impulse = |t: f64| {
        let w = 1.0 - (t / HALF as f64).powi(2);
        let x = std::f64::consts::PI * CUT * t;
        if w <= 0.0 { 0.0 } else { (if x == 0.0 { 1.0 } else { x.sin() / x }) * bessel(beta * w.sqrt()) }
    };
    let fine = 8;
    let h = 1.0 / (RES * fine) as f64;
    let (mut step, mut ramp, mut rows) = (0.0, 0.0, vec![(0.0, 0.0)]);
    for i in 0..HALF * RES {
        for j in 0..fine {
            let t = -(HALF as f64) + (i * fine + j) as f64 * h;
            let add = h * (impulse(t) + 4.0 * impulse(t + 0.5 * h) + impulse(t + h)) / 6.0;
            ramp += h * (step + 0.5 * add);
            step += add;
        }
        rows.push((step, ramp));
    }
    // The whole kernel integrates to 1, so half of it to a half.
    let k = 0.5 / step;
    // One more row than there are places, to interpolate towards.
    let at = |i: usize| rows.len().checked_sub(i + 1).map_or((0.0, 0.0), |i| rows[i]);
    (0..=RES + 1).map(|i| [std::array::from_fn(|m| (at(i + m * RES).0 * k) as f32), std::array::from_fn(|m| (at(i + m * RES).1 * k) as f32)]).collect()
});

pub struct Edges {
    kernel: &'static [Row],
    buf: [f32; RING],
    pos: usize,
}
impl Edges {
    pub fn new() -> Self {
        Self { kernel: &KERNEL, buf: [0.0; RING], pos: 0 }
    }
    pub fn reset(&mut self) {
        self.buf = [0.0; RING];
    }
    /// A jump of `height` and a change of slope by `bend` per sample, `ago` (0..1) samples before
    /// the current sample.
    #[inline]
    pub fn add(&mut self, ago: f32, height: f32, bend: f32) {
        if height == 0.0 && bend == 0.0 {
            return;
        }
        let ago = ago.clamp(0.0, 1.0);
        let (a, b) = (ago * RES as f32, (1.0 - ago) * RES as f32);
        let (ia, ib) = (a as usize, b as usize);
        let (fa, fb) = (a - ia as f32, b - ib as f32);
        let row = |i: usize, f: f32, by: f32, up: f32| -> [f32; HALF] {
            let (p, q) = (&self.kernel[i], &self.kernel[i + 1]);
            std::array::from_fn(|m| by * (p[1][m] + f * (q[1][m] - p[1][m])) + up * (p[0][m] + f * (q[0][m] - p[0][m])))
        };
        let (after, before) = (row(ia, fa, bend, -height), row(ib, fb, bend, height));
        for m in 0..HALF {
            self.buf[(self.pos + HALF + m) & (RING - 1)] += after[m];
            self.buf[(self.pos + HALF - 1 - m) & (RING - 1)] += before[m];
        }
    }
    /// Takes the plain sample, returns the clean one from [`HALF`] samples ago.
    #[inline]
    pub fn tick(&mut self, plain: f32) -> f32 {
        self.buf[(self.pos + HALF) & (RING - 1)] += plain;
        let out = std::mem::take(&mut self.buf[self.pos]);
        self.pos = (self.pos + 1) & (RING - 1);
        out
    }
}
