use crate::util::flush;
use std::sync::LazyLock;

/// Magnetic tape hysteresis after Jiles and Atherton.
///
/// Solves the Jiles-Atherton equation in the form of J. Chowdhury, "Real-Time Physical Modelling for
/// Analog Tape Machines" (DAFx, 2019), normalised so that only its dimensionless ratios remain
/// (α·Ms/a = 0.0255, k/a = 1.23). The magnetisation depends on the path of the field and not on
/// its speed, so each sample is integrated along the field (Runge-Kutta, sub-stepped for large
/// moves), which makes the result independent of the sample rate.
///
/// There is no bias oscillator, wow, or head loss: this is only the magnetic curve. As on unbiased
/// tape, very quiet signals come out somewhat lower than loud ones; lower `width` reduces this.
/// Run it inside a 2x or 4x [`super::Oversampler`].
#[derive(Clone, Debug)]
pub struct Hysteresis {
    drive: f64,
    c: f64,
    makeup: f64,
    /// Where `makeup` glides to, and how much per sample.
    target: f64,
    step: f64,
    left: u32,
    key: (f32, f32),
    h: f64,
    m: f64,
}

const ALPHA: f64 = 0.0255;
const K: f64 = 1.227;

/// `dm/dh` for a field moving in direction `dir`.
///
/// Divisions are what costs here, so all quotients are brought over one denominator.
#[inline]
fn slope(m: f64, h: f64, dir: f64, c: f64) -> f64 {
    let x = h + ALPHA * m;
    let z = x * x;
    // Magnetisation without hysteresis, the Langevin function `coth x - 1/x = p/q`, and its
    // derivative `dp/q²`.
    let (p, q, dp) = if z < 25.0 {
        // Continued fraction x/(3 + z/(5 + z/(7 + ... z/15))), error below 1.3e-6.
        let n = 11_486_475.0 + z * (810_810.0 + z * (12_870.0 + z * 44.0));
        let q = 34_459_425.0 + z * (4_729_725.0 + z * (135_135.0 + z * (990.0 + z)));
        let dn = 810_810.0 + z * (25_740.0 + z * 132.0);
        let dq = 4_729_725.0 + z * (270_270.0 + z * (2_970.0 + z * 4.0));
        (x * n, q, n * q + 2.0 * z * (dn * q - n * dq))
    } else {
        let (e, r) = ((-2.0 * x.abs()).exp(), 1.0 / x);
        ((1.0 + 2.0 * e).copysign(x) - r, 1.0, r * r - 4.0 * e)
    };
    // The irreversible part a/b pulls towards that curve, but never against the field.
    let gap = (p - m * q) * dir;
    let (a, b) = if gap > 0.0 {
        ((1.0 - c) * gap, (1.0 - c) * K * q - ALPHA * gap)
    } else {
        (0.0, 1.0)
    };
    let q2 = q * q;
    ((a * q2 + c * dp * b) / (b * (q2 - c * ALPHA * dp))).max(0.0)
}

#[inline]
fn advance(mut m: f64, mut h: f64, end: f64, c: f64) -> f64 {
    let dir = (end - h).signum();
    loop {
        let left = (end - h).abs();
        // The curve bends near zero field and flattens away from it, where steps may grow.
        let d = left.min((0.3 * h.abs()).max(0.5)) * dir;
        let k1 = slope(m, h, dir, c);
        let k2 = slope(m + 0.5 * d * k1, h + 0.5 * d, dir, c);
        let mean = if left < 0.05 {
            k2 // the midpoint is exact enough for short moves
        } else {
            let k3 = slope(m + 0.5 * d * k2, h + 0.5 * d, dir, c);
            let k4 = slope(m + d * k3, h + d, dir, c);
            (k1 + 2.0 * (k2 + k3) + k4) / 6.0
        };
        m = (m + d * mean).clamp(-1.0, 1.0);
        if left <= d.abs() {
            return m;
        }
        h += d;
    }
}

/// Traces two loops of a -12 dBFS sine and returns the gain that restores the fundamental of the
/// second.
fn trace_makeup(drive: f64, c: f64) -> f64 {
    let (mut h, mut m, mut re, mut im) = (0.0, 0.0, 0.0, 0.0);
    for i in 1..=128 {
        let (sin, cos) = (i as f64 * std::f64::consts::TAU / 64.0).sin_cos();
        let next = 0.25 * drive * sin;
        m = advance(m, h, next, c);
        h = next;
        if i > 64 {
            re += m * sin;
            im += m * cos;
        }
    }
    0.25 * 32.0 / (re * re + im * im).sqrt().max(1e-9)
}

fn drive_gain(db: f64) -> f64 {
    3.0 * (db / 20.0 * std::f64::consts::LN_10).exp()
}
fn reversible(width: f64) -> f64 {
    1.0 - 0.9 * width
}

/// Samples in which the make-up gain follows a new setting: a chunk of the engine at 2x.
const GLIDE: u32 = 64;

const DRIVES: usize = 33; // 2.5 dB apart, -40..40
const WIDTHS: usize = 17;
/// Logarithm of the make-up gain over drive and width. A trace takes too long for the audio thread.
static MAKEUP: LazyLock<Vec<[f64; WIDTHS]>> = LazyLock::new(|| {
    let row = |i: usize| {
        let drive = drive_gain(i as f64 * 2.5 - 40.0);
        std::array::from_fn(|j| {
            trace_makeup(drive, reversible(j as f64 / (WIDTHS - 1) as f64)).ln()
        })
    };
    (0..DRIVES).map(row).collect()
});

impl Hysteresis {
    /// Creates a model with 0 dB drive and half width. The first one in a process also fills a table,
    /// which takes a few ms.
    pub fn new() -> Self {
        let mut t = Self {
            drive: 3.0,
            c: 0.5,
            makeup: 1.0,
            target: 1.0,
            step: 0.0,
            left: 0,
            key: (f32::NAN, f32::NAN),
            h: 0.0,
            m: 0.0,
        };
        t.set(0.0, 0.5);
        t
    }
    /// Present for uniformity: the model does not depend on the sample rate. Clears state.
    pub fn prepare(&mut self, _sample_rate: f32) {
        self.reset();
    }
    /// Demagnetises.
    pub fn reset(&mut self) {
        self.h = 0.0;
        self.m = 0.0;
        self.makeup = self.target;
        self.left = 0;
    }
    /// `drive_db` pushes the tape harder, `width` 0..1 opens the hysteresis loop. The output is
    /// scaled so a -12 dBFS sine keeps its level, within 0.02 dB near 0 dB drive and 0.2 dB
    /// anywhere. That gain glides to a new setting within 64 samples; the curve changes at once, which
    /// is only heard when it moves far in one step.
    pub fn set(&mut self, drive_db: f32, width: f32) {
        if self.key == (drive_db, width) {
            return;
        }
        self.key = (drive_db, width);
        let (db, width) = (
            crate::util::limit(drive_db, -40.0, 40.0) as f64,
            crate::util::limit(width, 0.0, 1.0) as f64,
        );
        self.drive = drive_gain(db);
        self.c = reversible(width);
        let (x, y) = ((db + 40.0) / 2.5, width * (WIDTHS - 1) as f64);
        let (i, j) = ((x as usize).min(DRIVES - 2), (y as usize).min(WIDTHS - 2));
        let along = |row: &[f64; WIDTHS]| row[j] + (y - j as f64) * (row[j + 1] - row[j]);
        let (a, b) = (along(&MAKEUP[i]), along(&MAKEUP[i + 1]));
        self.target = (a + (x - i as f64) * (b - a)).exp();
        if self.m == 0.0 {
            // Nothing is heard yet.
            (self.makeup, self.left) = (self.target, 0);
        } else {
            self.step = (self.target - self.makeup) / GLIDE as f64;
            self.left = GLIDE;
        }
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let h = flush(x as f64).clamp(-1e3, 1e3) * self.drive;
        if h != self.h {
            self.m = flush(advance(self.m, self.h, h, self.c));
            self.h = h;
        }
        if self.left > 0 {
            self.left -= 1;
            self.makeup = if self.left == 0 {
                self.target
            } else {
                self.makeup + self.step
            };
        }
        (self.m * self.makeup) as f32
    }
}
