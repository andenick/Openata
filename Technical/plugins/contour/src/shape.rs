//! Filter shapes that follow their analogue prototype all the way to 20 kHz and can still be moved
//! every sample.
//!
//! Poles come from the impulse-invariant mapping and the zeros are solved so that the magnitude is
//! exact at DC, at the band frequency and at Nyquist. That is the idea of Vicanek's matched
//! second-order filters (Inputs/research/04_dsp.md, 7.1), written here once for any prototype given
//! as |H|^2, which also covers shelves, notch and tilt. The result is then rewritten as a
//! trapezoidal state-variable filter (same section, 3), whose state stays bounded under any
//! modulation; a direct-form biquad does not promise that.

use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Off,
    Bell,
    LowShelf,
    HighShelf,
    LowCut12,
    LowCut24,
    HighCut12,
    HighCut24,
    Notch,
    Tilt,
}
impl Kind {
    pub fn from_choice(i: usize) -> Self {
        use Kind::*;
        [Off, Bell, LowShelf, HighShelf, LowCut12, LowCut24, HighCut12, HighCut24, Notch, Tilt][i.min(9)]
    }
    /// Whether the Gain control does anything.
    pub fn has_gain(self) -> bool {
        matches!(self, Kind::Bell | Kind::LowShelf | Kind::HighShelf | Kind::Tilt)
    }
    pub fn is_cut(self) -> bool {
        matches!(self, Kind::LowCut12 | Kind::LowCut24 | Kind::HighCut12 | Kind::HighCut24)
    }
}

/// `y = m0 x + m1 band + m2 low` around a trapezoidal state-variable core.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub g: f64,
    pub k: f64,
    pub m: [f64; 3],
}
impl Section {
    pub const THROUGH: Self = Self { g: 0.1, k: 1.0, m: [1.0, 0.0, 0.0] };
    pub fn is_through(&self) -> bool {
        self.m == [1.0, 0.0, 0.0]
    }
    pub fn lerp(&self, to: &Self, t: f64) -> Self {
        let f = |a: f64, b: f64| a + (b - a) * t;
        Self { g: f(self.g, to.g), k: f(self.k, to.k), m: std::array::from_fn(|i| f(self.m[i], to.m[i])) }
    }
    /// Squared gain of the digital filter.
    pub fn power(&self, hz: f64, sr: f64) -> f64 {
        let w = (PI * (hz / sr).min(0.4999)).tan() / self.g;
        let (dr, di) = (1.0 - w * w, self.k * w);
        let (nr, ni) = (self.m[0] * dr + self.m[2], self.m[0] * di + self.m[1] * w);
        (nr * nr + ni * ni) / (dr * dr + di * di)
    }
}

/// Second-order section whose |H|^2 equals `h2` at DC, `f0` and Nyquist. With `invert` the result
/// is 1/H: designing the side whose poles are lower and inverting keeps poles away from Nyquist.
fn matched(sr: f64, fp: f64, qp: f64, f0: f64, h2: impl Fn(f64) -> f64, invert: bool) -> Section {
    let (w, z) = (TAU * fp / sr, 0.5 / qp);
    let fm = f0.min(0.47 * sr);
    let wm = TAU * fm / sr;
    let p1 = (0.5 * wm).sin().powi(2);
    let p0 = 1.0 - p1;
    let p2 = 4.0 * p0 * p1;
    // Squared distance from a point on the unit circle to a pole of radius e^-d, `turn` away. Kept
    // in this form because 1 + a1 + a2 loses its digits at low frequencies.
    let far = |d: f64, turn: f64| (-d).exp_m1().powi(2) + 4.0 * (-d).exp() * (0.5 * turn).sin().powi(2);
    // Values of |1 + a1 z + a2 z^2|^2 at DC, Nyquist and the matching frequency.
    let (a1, a2, dc, ny, den) = if z <= 1.0 {
        let (d, t) = (z * w, (1.0 - z * z).sqrt() * w);
        let r = (-d).exp();
        (-2.0 * r * t.cos(), r * r, far(d, t).powi(2), far(d, PI - t).powi(2), far(d, t - wm) * far(d, t + wm))
    } else {
        let s = (z * z - 1.0).sqrt();
        let (d, e) = ((z - s) * w, (z + s) * w);
        let (p, q) = ((-d).exp(), (-e).exp());
        (-(p + q), p * q, far(d, 0.0) * far(e, 0.0), far(d, PI) * far(e, PI), far(d, wm) * far(e, wm))
    };
    let (b0, b1) = (dc * h2(0.0), ny * h2(sr / 2.0));
    let at = den * h2(fm);
    if h2(0.0) == 0.0 {
        // A low cut: both zeros belong at DC, or the slope flattens out. Level is exact at f0.
        let c = at.max(0.0).sqrt() / (4.0 * p1);
        return to_section([c, -2.0 * c, c], [a1, a2]);
    }
    let b2 = (at - b0 * p0 - b1 * p1) / p2;
    let (s0, s1) = (b0.max(0.0).sqrt(), b1.max(0.0).sqrt());
    let v = 0.5 * (s0 + s1);
    let c0 = 0.5 * (v + (v * v + b2).max(0.0).sqrt());
    let (b, a) = ([c0, 0.5 * (s0 - s1), -b2 / (4.0 * c0)], [a1, a2]);
    if invert { to_section([1.0 / b[0], a[0] / b[0], a[1] / b[0]], [b[1] / b[0], b[2] / b[0]]) } else { to_section(b, a) }
}

/// The same transfer function in state-variable form.
fn to_section(b: [f64; 3], a: [f64; 2]) -> Section {
    let (dc, ny) = (1.0 + a[0] + a[1], 1.0 - a[0] + a[1]);
    let g = (dc / ny).max(1e-12).sqrt();
    let d = 4.0 / (g * g * ny);
    let k = (1.0 - a[1]) * g * d / 2.0;
    let m0 = (b[0] - b[1] + b[2]) / ny;
    let mid = (b[0] - b[2]) * g * d / 2.0;
    Section { g, k, m: [m0, mid - m0 * k, (b[0] + b[1] + b[2]) / dc - m0] }
}

/// Analogue |H|^2 of a band, the target the digital filter is measured against.
pub fn analogue(kind: Kind, f0: f64, q: f64, gain_db: f64, hz: f64) -> f64 {
    let x2 = (hz / f0).powi(2);
    let a = 10f64.powf(gain_db / 40.0);
    let res = |q: f64| (1.0 - x2).powi(2) + x2 / (q * q);
    let shelf_n = (1.0 - a * x2).powi(2) + a * x2 / (q * q);
    let shelf_d = (a - x2).powi(2) + a * x2 / (q * q);
    match kind {
        Kind::Off => 1.0,
        Kind::Bell => res(q / a) / res(q * a),
        Kind::LowShelf => a * a * shelf_d / shelf_n,
        Kind::HighShelf => a * a * shelf_n / shelf_d,
        Kind::LowCut12 => x2 * x2 / res(q),
        Kind::HighCut12 => 1.0 / res(q),
        Kind::LowCut24 => x2.powi(4) / res(BUTTER4.0) / res(BUTTER4.1 * q / SQRT_HALF),
        Kind::HighCut24 => 1.0 / res(BUTTER4.0) / res(BUTTER4.1 * q / SQRT_HALF),
        Kind::Notch => (1.0 - x2).powi(2) / res(q),
        Kind::Tilt => analogue(Kind::HighShelf, f0, TILT_Q, gain_db, hz) * 10f64.powf(-gain_db / 20.0),
    }
}
/// Section Qs of a fourth-order Butterworth.
const BUTTER4: (f64, f64) = (0.541_196_1, 1.306_562_96);
const SQRT_HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;
const TILT_Q: f64 = 0.4;
pub const SHELF_Q: f64 = 2.0;

/// One or two sections for a band. Unused ones pass the signal through. For cuts, `gain_db` raises
/// or lowers the corner, which is what their Q does.
pub fn design(kind: Kind, f0: f32, q: f32, gain_db: f32, sr: f32) -> [Section; 2] {
    let (sr, q, g) = (sr as f64, q as f64, gain_db as f64);
    let f0 = (f0 as f64).min(0.48 * sr);
    // A shelf above this Q is a peak and a dip rather than a shelf.
    let q = if matches!(kind, Kind::LowShelf | Kind::HighShelf) { q.min(SHELF_Q) } else { q };
    let q = if kind.is_cut() { q * 10f64.powf(g / 20.0) } else { q };
    let one = |s| [s, Section::THROUGH];
    if kind.has_gain() && gain_db.abs() < 1e-3 {
        return [Section::THROUGH; 2];
    }
    // Designed as the side whose poles are lower, then inverted if the other one was asked for.
    let up = g.abs();
    let a = 10f64.powf(up / 40.0);
    let cut = |high: bool, q: f64| {
        let k = if high { Kind::HighCut12 } else { Kind::LowCut12 };
        matched(sr, f0, q, f0, |f| analogue(k, f0, q, 0.0, f), false)
    };
    match kind {
        Kind::Off => [Section::THROUGH; 2],
        Kind::Bell => one(matched(sr, f0, q * a, f0, |f| analogue(kind, f0, q, up, f), g < 0.0)),
        Kind::LowShelf => one(matched(sr, f0 / a.sqrt(), q, f0, |f| analogue(kind, f0, q, up, f), g < 0.0)),
        Kind::HighShelf => one(matched(sr, f0 / a.sqrt(), q, f0, |f| analogue(kind, f0, q, -up, f), g > 0.0)),
        Kind::Tilt => {
            let mut s = matched(sr, f0 / a.sqrt(), TILT_Q, f0, |f| analogue(Kind::HighShelf, f0, TILT_Q, -up, f), g > 0.0);
            s.m = s.m.map(|m| m * 10f64.powf(-g / 40.0));
            one(s)
        }
        Kind::LowCut12 => one(cut(false, q)),
        Kind::HighCut12 => one(cut(true, q)),
        Kind::LowCut24 => [cut(false, BUTTER4.0), cut(false, BUTTER4.1 * q / SQRT_HALF)],
        Kind::HighCut24 => [cut(true, BUTTER4.0), cut(true, BUTTER4.1 * q / SQRT_HALF)],
        Kind::Notch => {
            // Zeros exactly on f0; the poles are set so that the lower -3 dB point is where it should be.
            let g = (PI * f0 / sr).tan();
            let f1 = f0 * ((0.25 / (q * q) + 1.0).sqrt() - 0.5 / q);
            let s = (PI * f1 / sr).tan() / g;
            let k = 1.0 / s - s;
            one(Section { g, k, m: [1.0, -k, 0.0] })
        }
    }
}

/// Gain in dB of a designed band.
pub fn db_at(s: &[Section; 2], hz: f32, sr: f32) -> f32 {
    let p = s.iter().map(|s| if s.is_through() { 1.0 } else { s.power(hz as f64, sr as f64) }).product::<f64>();
    (10.0 * p.max(1e-20).log10()) as f32
}
