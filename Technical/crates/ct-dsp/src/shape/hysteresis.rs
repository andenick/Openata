use crate::util::flush;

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
    key: (f32, f32),
    h: f64,
    m: f64,
}

const ALPHA: f64 = 0.0255;
const K: f64 = 1.227;

/// Langevin function `coth x - 1/x` and its derivative.
#[inline]
fn langevin(x: f64) -> (f64, f64) {
    if x.abs() < 0.05 {
        let x2 = x * x;
        (x * (1.0 / 3.0 - x2 / 45.0), 1.0 / 3.0 - x2 / 15.0)
    } else {
        let coth = 1.0 / x.tanh();
        let r = 1.0 / x;
        (coth - r, r * r - coth * coth + 1.0)
    }
}

/// `dm/dh` for a field moving in direction `dir`.
#[inline]
fn slope(m: f64, h: f64, dir: f64, c: f64) -> f64 {
    let (man, dman) = langevin(h + ALPHA * m);
    let diff = man - m;
    let irr = if diff * dir > 0.0 {
        (1.0 - c) * diff / ((1.0 - c) * dir * K - ALPHA * diff)
    } else {
        0.0
    };
    ((irr + c * dman) / (1.0 - c * ALPHA * dman)).max(0.0)
}

#[inline]
fn advance(m0: f64, h0: f64, h1: f64, c: f64) -> f64 {
    let dh = h1 - h0;
    if dh == 0.0 {
        return m0;
    }
    let dir = dh.signum();
    let n = ((dh.abs() * 2.0).ceil() as usize).clamp(1, 32);
    let d = dh / n as f64;
    let (mut m, mut h) = (m0, h0);
    for _ in 0..n {
        let k1 = slope(m, h, dir, c);
        let k2 = slope(m + 0.5 * d * k1, h + 0.5 * d, dir, c);
        let k3 = slope(m + 0.5 * d * k2, h + 0.5 * d, dir, c);
        let k4 = slope(m + d * k3, h + d, dir, c);
        m = (m + d * (k1 + 2.0 * (k2 + k3) + k4) / 6.0).clamp(-1.0, 1.0);
        h += d;
    }
    m
}

impl Hysteresis {
    /// Creates a model with 0 dB drive and half width.
    pub fn new() -> Self {
        let mut t = Self {
            drive: 3.0,
            c: 0.5,
            makeup: 1.0,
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
    }
    /// `drive_db` pushes the tape harder, `width` 0..1 opens the hysteresis loop. The output is
    /// scaled so a -12 dBFS sine keeps its level. A change costs about 30 µs, so call it per block.
    pub fn set(&mut self, drive_db: f32, width: f32) {
        if self.key == (drive_db, width) {
            return;
        }
        self.key = (drive_db, width);
        self.drive =
            3.0 * (drive_db.clamp(-40.0, 40.0) as f64 / 20.0 * std::f64::consts::LN_10).exp();
        self.c = 1.0 - 0.9 * width.clamp(0.0, 1.0) as f64;
        // Trace two loops of a -12 dBFS sine and compare the fundamental of the second.
        let (mut h, mut m, mut re, mut im) = (0.0, 0.0, 0.0, 0.0);
        let amp = 0.25 * self.drive;
        for i in 1..=128 {
            let (sin, cos) = (i as f64 * std::f64::consts::TAU / 64.0).sin_cos();
            let next = amp * sin;
            m = advance(m, h, next, self.c);
            h = next;
            if i > 64 {
                re += m * sin;
                im += m * cos;
            }
        }
        self.makeup = 0.25 * 32.0 / (re * re + im * im).sqrt().max(1e-9);
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let h = flush(x as f64).clamp(-1e3, 1e3) * self.drive;
        self.m = flush(advance(self.m, self.h, h, self.c));
        self.h = h;
        (self.m * self.makeup) as f32
    }
}
