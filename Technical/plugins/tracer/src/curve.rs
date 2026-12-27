//! The drawn line: up to 32 points, joined by exact polynomials so that any stretch of it can be
//! averaged in closed form. Averaging over a window is how Smooth works. It has no memory and no
//! lag, so every pass of the loop is identical.

pub const MAX: usize = 32;
/// Neighbouring points further apart than this stay a clean edge when points are joined by lines.
const EDGE: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Join {
    Steps,
    Lines,
    Round,
}
impl Join {
    pub fn of(choice: usize) -> Self {
        [Self::Steps, Self::Lines, Self::Round][choice.min(2)]
    }
}

pub const SHAPES: &[&str] = &[
    "Drawn", "Pump", "Fall", "Rise", "Hump", "Dip", "Half gate", "Four falls", "3-3-2 falls", "Offbeats", "Trance gate", "Stairs", "Speed up", "Zigzag",
    "Broken",
];

/// Point `k` of `n` of a factory shape. Shape 0 is the drawn one and has no formula.
pub fn factory(shape: usize, k: usize, n: usize) -> f32 {
    let x = k as f32 / n as f32;
    // Position inside a run of decays that start at `starts` (in sixteenths).
    let falls = |starts: &[f32], power: f32| {
        let s = x * 16.0 + 1e-3;
        let a = starts.iter().rev().find(|a| **a <= s).copied().unwrap_or(0.0);
        let b = starts.iter().find(|b| **b > s).copied().unwrap_or(16.0);
        (1.0 - (s - a) / (b - a)).max(0.0).powf(power)
    };
    let cell = (x * 16.0 + 1e-3) as usize % 16;
    match shape {
        1 => 1.0 - (1.0 - (x / 0.8).min(1.0)).powf(2.2),
        2 => 1.0 - x,
        3 => (k as f32 + 1.0) / n as f32,
        4 => 0.5 - 0.5 * (std::f32::consts::TAU * x).cos(),
        5 => 0.5 + 0.5 * (std::f32::consts::TAU * x).cos(),
        6 => (x < 0.499) as u8 as f32,
        7 => falls(&[0.0, 4.0, 8.0, 12.0], 1.3),
        8 => falls(&[0.0, 6.0, 12.0], 1.3),
        9 => 1.0 - falls(&[0.0, 4.0, 8.0, 12.0], 1.0).powf(1.6),
        10 => [1, 0, 1, 1, 0, 1, 1, 0, 1, 0, 1, 1, 0, 1, 0, 1][cell] as f32,
        11 => ((x * 8.0 + 1e-3).floor() + 1.0) / 8.0,
        12 => falls(&[0.0, 6.0, 10.0, 12.0, 14.0, 15.0], 1.0),
        13 => 1.0 - (2.0 * (x * 4.0 + 1e-4).fract() - 1.0).abs(),
        14 => [1.0, 0.2, 0.75, 0.1, 0.0, 0.9, 0.35, 0.6, 1.0, 0.05, 0.45, 0.85, 0.15, 0.65, 0.0, 0.5][cell],
        _ => 0.0,
    }
}

#[derive(Clone, Debug)]
pub struct Curve {
    n: usize,
    /// Polynomial a + b t + c t^2 + d t^3 over each cell, t in 0..1.
    seg: [[f64; 4]; MAX],
    /// Area under everything before each cell, in units of the loop.
    area: [f64; MAX + 1],
    /// Loop, or stop at the end.
    wrap: bool,
    end: f64,
}

impl Curve {
    pub fn new(points: &[f32], join: Join, wrap: bool) -> Self {
        let n = points.len().clamp(1, MAX);
        let p = |k: isize| -> f64 {
            let k = if wrap { k.rem_euclid(n as isize) } else { k.clamp(0, n as isize - 1) };
            points[k as usize] as f64
        };
        let mut c = Self { n, seg: [[0.0; 4]; MAX], area: [0.0; MAX + 1], wrap, end: 0.0 };
        // Monotone tangents (Fritsch and Carlson, 1980): round, but never past the points.
        let slope = |k: isize| {
            let (a, b) = (p(k) - p(k - 1), p(k + 1) - p(k));
            if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
        };
        for k in 0..n {
            let i = k as isize;
            let (a, b) = (p(i), p(i + 1));
            c.seg[k] = match join {
                Join::Steps => [a, 0.0, 0.0, 0.0],
                Join::Lines if (b - a).abs() < EDGE as f64 => [a, b - a, 0.0, 0.0],
                Join::Lines => {
                    // A jump: carry on in the direction the line was going, then drop.
                    let before = a - p(i - 1);
                    let go = if before.abs() < EDGE as f64 { (a + before).clamp(0.0, 1.0) - a } else { 0.0 };
                    [a, go, 0.0, 0.0]
                }
                Join::Round => {
                    let (m0, m1) = (slope(i), slope(i + 1));
                    [a, m0, 3.0 * (b - a) - 2.0 * m0 - m1, 2.0 * (a - b) + m0 + m1]
                }
            };
            let [a, b, q, d] = c.seg[k];
            c.area[k + 1] = c.area[k] + (a + b / 2.0 + q / 3.0 + d / 4.0) / n as f64;
        }
        c.end = c.seg[n - 1].iter().sum();
        c
    }
    fn cell(&self, p: f64) -> (usize, f64) {
        let x = p * self.n as f64;
        let k = (x as usize).min(self.n - 1);
        (k, x - k as f64)
    }
    /// Height at `p`, without smoothing.
    pub fn at(&self, p: f64) -> f64 {
        if !self.wrap && p >= 1.0 {
            return self.end;
        }
        let (k, t) = self.cell(p - p.floor());
        let [a, b, c, d] = self.seg[k];
        a + t * (b + t * (c + t * d))
    }
    fn area_to(&self, p: f64) -> f64 {
        let inside = |p: f64| {
            let (k, t) = self.cell(p);
            let [a, b, c, d] = self.seg[k];
            self.area[k] + t * (a + t * (b / 2.0 + t * (c / 3.0 + t * d / 4.0))) / self.n as f64
        };
        if self.wrap {
            let whole = p.floor();
            whole * self.area[self.n] + inside(p - whole)
        } else if p < 0.0 {
            p * self.seg[0][0]
        } else if p >= 1.0 {
            self.area[self.n] + (p - 1.0) * self.end
        } else {
            inside(p)
        }
    }
    /// Average over a window of `w` loops centred on `p`.
    #[inline]
    pub fn mean(&self, p: f64, w: f64) -> f32 {
        if w < 1e-6 {
            return self.at(p) as f32;
        }
        let v = (self.area_to(p + 0.5 * w) - self.area_to(p - 0.5 * w)) / w;
        v.clamp(0.0, 1.0) as f32
    }
}

/// Smooth, 0..1, as a window in loops.
pub fn window(smooth: f32) -> f64 {
    0.5 * (smooth as f64).powi(2)
}
/// Delays the second half of every pair of cells. `s` is 0.5 (straight) to 0.75.
pub fn swing(p: f64, s: f64, n: usize) -> f64 {
    if s <= 0.5001 {
        return p;
    }
    let pairs = n as f64 / 2.0;
    let (whole, x) = ((p * pairs).floor(), p * pairs - (p * pairs).floor());
    let y = if x < s { 0.5 * x / s } else { 0.5 + 0.5 * (x - s) / (1.0 - s) };
    (whole + y) / pairs
}
