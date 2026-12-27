//! The throat: a tube of 28 short pieces between the vocal folds and the lips, with a nose branch,
//! and the pulse the folds send into it.
//!
//! Travelling waves scatter where the tube changes width (J. L. Kelly and C. C. Lochbaum, "Speech
//! Synthesis", 1962; textbook form in J. O. Smith, "Physical Audio Signal Processing"). The tube
//! runs at its own rate, so that one step is always one piece: a longer throat is a slower clock.
//! That makes its length continuous and the vowels the same at every host sample rate.

use ct_dsp::delay::hermite;
use ct_dsp::osc::{Wavetable, WavetableOsc};
use ct_dsp::util::{Rng, flush32};
use std::sync::{Arc, OnceLock};

/// Pieces of tube.
pub const N: usize = 28;
/// Pieces of nose, joined at piece `VELUM`.
const NOSE: usize = 15;
pub const VELUM: usize = 13;
/// Speed of sound in warm, moist air, cm/s.
pub const C: f32 = 35_000.0;
/// Length the vowel table was solved for, cm.
pub const L0: f32 = 17.5;

/// Coefficients of `ln area = a1 cos(pi x) + a3 cos(3 pi x) + a5 cos(5 pi x)` on a grid of
/// 5 (tongue back to front) by 5 (mouth closed to open). The odd terms move the resonances almost one by one
/// (M. Schroeder, "Determination of the Geometry of the Human Vocal Tract by Acoustic Measurements",
/// JASA 1967). Solved by least squares so that the first three resonances of this very tube land on
/// [`targets`], which follow the averages of Peterson and Barney (JASA 1952).
const GRID: [[f32; 3]; 25] = [
    [0.276, 1.915, 0.918], [1.074, 1.36, 0.433], [1.535, 0.604, -0.013], [1.606, -0.376, -0.372], [1.043, -1.705, -0.626],
    [-0.105, 1.616, 0.667], [0.554, 1.087, 0.266], [0.912, 0.443, -0.053], [0.951, -0.324, -0.275], [0.496, -1.348, -0.492],
    [-0.552, 1.394, 0.464], [-0.011, 0.904, 0.151], [0.266, 0.357, -0.065], [0.287, -0.26, -0.198], [-0.063, -1.049, -0.312],
    [-1.143, 1.25, 0.314], [-0.689, 0.802, 0.082], [-0.461, 0.334, -0.056], [-0.445, -0.174, -0.123], [-0.75, -0.837, -0.066],
    [-2.04, 1.213, 0.243], [-1.639, 0.805, 0.08], [-1.421, 0.403, -0.005], [-1.38, -0.024, -0.02], [-1.716, -0.647, 0.157],
];

/// Resonances aimed at, in Hz, for a throat of [`L0`]. `front` and `open` run 0..=1.
pub fn targets(front: f32, open: f32) -> [f32; 3] {
    let g = |a: f32, b: f32, t: f32| a * (b / a).powf(t);
    let f = |c: [f32; 4]| g(g(c[0], c[1], front), g(c[2], c[3], front), open);
    [f([310.0, 270.0, 720.0, 740.0]), f([780.0, 2280.0, 1080.0, 1720.0]), f([2300.0, 3000.0, 2550.0, 2450.0])]
}

/// `cos((2k + 1) pi x)` at the middle of every piece.
fn basis() -> &'static [[f32; 3]; N] {
    static B: OnceLock<[[f32; 3]; N]> = OnceLock::new();
    B.get_or_init(|| {
        std::array::from_fn(|i| {
            let x = std::f32::consts::PI * (i as f32 + 0.5) / N as f32;
            [x.cos(), (3.0 * x).cos(), (5.0 * x).cos()]
        })
    })
}

/// Width of every piece in square centimetres. `ring` narrows the exit of the larynx, which gathers
/// the third to fifth resonance near 3 kHz: the ring of a trained voice (J. Sundberg, JASA 1974).
pub fn areas(front: f32, open: f32, ring: f32) -> [f32; N] {
    let (u, v) = (front.clamp(0.0, 1.0) * 4.0, open.clamp(0.0, 1.0) * 4.0);
    let (i, j) = ((u as usize).min(3), (v as usize).min(3));
    let (u, v) = (u - i as f32, v - j as f32);
    let at = |i: usize, j: usize, k: usize| GRID[j * 5 + i][k];
    let a: [f32; 3] = std::array::from_fn(|k| {
        let low = at(i, j, k) + (at(i + 1, j, k) - at(i, j, k)) * u;
        let high = at(i, j + 1, k) + (at(i + 1, j + 1, k) - at(i, j + 1, k)) * u;
        low + (high - low) * v
    });
    let b = basis();
    std::array::from_fn(|i| {
        let e = 2.6 * (a[0] * b[i][0] + a[1] * b[i][1] + a[2] * b[i][2]).exp();
        let area = 0.12 + e / (1.0 + e / 7.0);
        if i < 4 { area * (1.0 - 0.8 * ring.clamp(0.0, 1.0)) } else { area }
    })
}

/// How fast the wave leaving the lips follows the one arriving; small lips reflect more treble.
fn lip_coef(area: f32) -> f32 {
    let r = (area / std::f32::consts::PI).sqrt().max(0.3);
    1.0 - (-std::f32::consts::TAU * 3300.0 / r * L0 / (N as f32 * C)).exp()
}

/// Gain from the folds to the air at `hz`, for drawing and tests: the tube above, solved as a chain
/// of matrices instead of in time.
pub fn response(area: &[f32; N], length: f32, hz: f32) -> f32 {
    type Z = (f32, f32);
    let mul = |a: Z, b: Z| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let add = |a: Z, b: Z| (a.0 + b.0, a.1 + b.1);
    let w = std::f32::consts::TAU * hz * length / (N as f32 * C);
    let (s, c) = w.sin_cos();
    let a = lip_coef(area[N - 1]);
    // Reflection at the lips: -0.985 a / (1 - (1 - a) z^-1).
    let den = (1.0 - (1.0 - a) * c, (1.0 - a) * s);
    let m = den.0 * den.0 + den.1 * den.1;
    let refl = mul((LIPS * a, 0.0), (den.0 / m, -den.1 / m));
    // Walk from the lips to the folds with forward wave f and backward wave b.
    let (mut f, mut b): (Z, Z) = ((1.0, 0.0), refl);
    for i in (0..N).rev() {
        // Half a round trip through piece i, with wall loss.
        f = mul(f, (c / WALL, s / WALL));
        b = mul(b, (c * WALL, -s * WALL));
        if i > 0 {
            let k = (area[i - 1] - area[i]) / (area[i - 1] + area[i]);
            let q = 1.0 / (1.0 + k);
            (f, b) = (mul(add(f, mul(b, (k, 0.0))), (q, 0.0)), mul(add(b, mul(f, (k, 0.0))), (q, 0.0)));
        }
    }
    let d = add(f, mul(b, (-FOLDS, 0.0)));
    let out = add((1.0, 0.0), (-refl.0, -refl.1));
    let gain = area[N - 1] / area[0].max(0.05);
    gain * (out.0 * out.0 + out.1 * out.1).sqrt() / (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6)
}

const WALL: f32 = 0.9965;
const LIPS: f32 = -0.985;
const FOLDS: f32 = 0.93;

/// One cycle of the airflow's slope through the vocal folds, by the model of Liljencrants and Fant
/// ("A four-parameter model of glottal flow", STL-QPSR 1985) with the single shape number `rd` of
/// Fant ("The LF-model revisited", 1995): 0.4 pressed, 1 normal, 2.7 breathy. Starts at closure.
fn pulse(rd: f64) -> Vec<f32> {
    const S: usize = 2048;
    let (ra, rk) = ((-1.0 + 4.8 * rd) / 100.0, (22.4 + 11.8 * rd) / 100.0);
    let rg = 0.25 * rk / (0.11 * rd / (0.5 + 1.2 * rk) - ra).max(1e-4);
    let tp = (0.5 / rg).min(0.75);
    let (te, ta) = ((tp * (1.0 + rk)).min(0.97), ra.max(0.002));
    let wg = std::f64::consts::PI / tp;
    let mut eps = 1.0 / ta;
    for _ in 0..60 {
        eps = (1.0 - (-eps * (1.0 - te)).exp()) / ta;
    }
    let wave = |alpha: f64, t: f64| {
        if t < te {
            -(alpha * (t - te)).exp() * (wg * t).sin() / (wg * te).sin()
        } else {
            -((-eps * (t - te)).exp() - (-eps * (1.0 - te)).exp()) / (eps * ta)
        }
    };
    // Air that went out must equal air that came: find the growth that leaves no offset.
    let area = |a: f64| (0..S).map(|i| wave(a, (i as f64 + 0.5) / S as f64)).sum::<f64>();
    let (mut lo, mut hi) = (-20.0, 80.0);
    let up = area(hi) > area(lo);
    for _ in 0..50 {
        let mid = 0.5 * (lo + hi);
        if (area(mid) > 0.0) == up { hi = mid } else { lo = mid }
    }
    let x: Vec<f64> = (0..S).map(|i| wave(lo, (i as f64 / S as f64 + te) % 1.0)).collect();
    let rms = (x.iter().map(|v| v * v).sum::<f64>() / S as f64).sqrt();
    x.iter().map(|v| (v / rms) as f32).collect()
}
/// Pulses from breathy to pressed, band-limited for every pitch. Built once, off the audio thread.
pub fn pulses() -> Arc<Wavetable> {
    static T: OnceLock<Arc<Wavetable>> = OnceLock::new();
    T.get_or_init(|| Arc::new(Wavetable::from_cycles(&[2.7, 2.1, 1.6, 1.2, 0.9, 0.68, 0.5, 0.38].map(pulse)))).clone()
}

/// What the player wants from the tube during one chunk.
#[derive(Clone, Copy)]
pub struct Shape {
    pub area: [f32; N],
    /// Opening to the nose, square centimetres.
    pub nose: f32,
    /// Length in cm.
    pub length: f32,
    pub hz: f32,
    /// 0 breathy, 1 pressed.
    pub tension: f32,
    /// Level of the pulses, of the breath through the folds, and of hiss at the narrowest place.
    pub voice: f32,
    pub breath: f32,
    pub hiss: f32,
    pub hiss_at: usize,
    /// Treble above 2 kHz, 1 adds 6 dB.
    pub edge: f32,
}

#[derive(Clone)]
pub struct Tract {
    f: [f32; N],
    b: [f32; N],
    k: [f32; N],
    nf: [f32; NOSE],
    nb: [f32; NOSE],
    nose: f32,
    nose_rings: f32,
    lip: f32,
    lip_a: f32,
    nostril: f32,
    out_gain: f32,
    gains: [f32; 4],
    osc: WavetableOsc,
    table: Arc<Wavetable>,
    phase: f32,
    rng: Rng,
    noise: f32,
    hist: [f32; 4],
    pos: f32,
    fresh: bool,
    dc: f32,
    dull: f32,
}

impl Tract {
    pub fn new(seed: u64) -> Self {
        let mut osc = WavetableOsc::new();
        osc.prepare(48_000.0);
        Self {
            f: [0.0; N],
            b: [0.0; N],
            k: [0.0; N],
            nf: [0.0; NOSE],
            nb: [0.0; NOSE],
            nose: 0.0,
            nose_rings: 0.0,
            lip: 0.0,
            lip_a: 0.5,
            nostril: 0.0,
            out_gain: 1.0,
            gains: [0.0; 4],
            osc,
            table: pulses(),
            phase: 0.0,
            rng: Rng::new(seed),
            noise: 0.0,
            hist: [0.0; 4],
            pos: 0.0,
            fresh: true,
            dc: 0.0,
            dull: 0.0,
        }
    }
    /// Silence. `phase` staggers singers so that they do not start in step.
    pub fn reset(&mut self, phase: f32) {
        (self.f, self.b, self.nf, self.nb) = ([0.0; N], [0.0; N], [0.0; NOSE], [0.0; NOSE]);
        (self.lip, self.nostril, self.noise, self.nose_rings, self.dc, self.dull) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        (self.hist, self.gains, self.fresh) = ([0.0; 4], [0.0; 4], true);
        self.phase = phase;
        self.osc.set_phase(phase);
    }
    /// Adds one chunk to `out`.
    pub fn run(&mut self, s: &Shape, sr: f32, out: &mut [f32]) {
        let rate = N as f32 * C / s.length;
        let step = rate / sr;
        let steps = 1.0 / (out.len() as f32 * step);
        let a = &s.area;
        let mut goal = [0.0; N];
        for i in 1..N {
            goal[i] = (a[i - 1] - a[i]) / (a[i - 1] + a[i]);
        }
        let (lip_a, gain) = (lip_coef(a[N - 1]), a[N - 1] / a[0].max(0.05));
        if self.fresh {
            (self.k, self.lip_a, self.out_gain, self.nose, self.fresh) = (goal, lip_a, gain, s.nose, false);
        }
        let mut dk = [0.0; N];
        for i in 1..N {
            dk[i] = (goal[i] - self.k[i]) * steps;
        }
        let (d_lip, d_gain, d_nose) = ((lip_a - self.lip_a) * steps, (gain - self.out_gain) * steps, (s.nose - self.nose) * steps);
        let want = [s.voice, s.breath, s.hiss, s.edge];
        let dg: [f32; 4] = std::array::from_fn(|i| (want[i] - self.gains[i]) * steps);
        self.osc.set_position(s.tension);
        self.osc.set_freq(s.hz * 48_000.0 / rate);
        let inc = (s.hz / rate).min(0.4);
        let branch = s.nose > 1e-3 || self.nose > 1e-3 || self.nose_rings > 1e-4;
        let (up, down) = (a[VELUM - 1], a[VELUM]);
        for o in out {
            self.pos += step;
            while self.pos >= 1.0 {
                self.pos -= 1.0;
                for i in 1..N {
                    self.k[i] += dk[i];
                }
                self.lip_a += d_lip;
                self.out_gain += d_gain;
                for i in 0..4 {
                    self.gains[i] += dg[i];
                }
                self.phase += inc;
                self.phase -= self.phase.floor();
                // Breath is loudest while the folds stand open, in the second half of the cycle.
                let open = 4.0 * self.phase * (1.0 - self.phase);
                let white = self.rng.bipolar();
                self.noise += 0.55 * (white - self.noise);
                let air = self.noise * self.gains[1] * (0.25 + 0.75 * open * open);
                let source = self.osc.tick(&self.table) * self.gains[0] + air;
                // Scattering. Both waves move by one piece per step.
                let (f0, bn) = (self.f, self.b);
                self.f[0] = FOLDS * bn[0] + source;
                for i in 1..N {
                    let w = self.k[i] * (f0[i - 1] - bn[i]);
                    self.f[i] = (f0[i - 1] + w) * WALL;
                    self.b[i - 1] = (bn[i] + w) * WALL;
                }
                if self.gains[2] > 1e-5 {
                    self.f[s.hiss_at] += (white - self.noise) * self.gains[2];
                }
                let end = f0[N - 1];
                self.lip += self.lip_a * (end - self.lip);
                self.b[N - 1] = LIPS * self.lip;
                let mut y = self.out_gain * (end - self.b[N - 1]);
                if branch {
                    self.nose = (self.nose + d_nose).max(0.0);
                    y += self.breathe(f0[VELUM - 1], bn[VELUM], up, down, a[0]);
                }
                self.dc += 0.0012 * (y - self.dc);
                // A close microphone lifts the treble, and effort lifts it further.
                self.dull += 0.2 * (y - self.dull);
                y += (y - self.dull) * self.gains[3];
                let h = self.hist;
                self.hist = [h[1], h[2], h[3], flush32(y - self.dc)];
            }
            let h = &self.hist;
            *o += hermite(h[0], h[1], h[2], h[3], self.pos);
        }
        (self.k, self.lip_a, self.out_gain, self.nose, self.gains) = (goal, lip_a, gain, s.nose, want);
    }
    /// Three-way junction at the soft palate, and the nose behind it. Replaces the two-way result.
    fn breathe(&mut self, from_folds: f32, from_lips: f32, up: f32, down: f32, a0: f32) -> f32 {
        const AREA: [f32; NOSE] = [1.0, 1.6, 2.3, 2.9, 3.3, 3.4, 3.3, 3.0, 2.6, 2.2, 1.8, 1.4, 1.1, 0.8, 0.6];
        let old = (self.nf, self.nb);
        let p = 2.0 * (up * from_folds + down * from_lips + self.nose * old.1[0]) / (up + down + self.nose);
        self.b[VELUM - 1] = (p - from_folds) * WALL;
        self.f[VELUM] = (p - from_lips) * WALL;
        self.nf[0] = (p - old.1[0]) * 0.985;
        for i in 1..NOSE {
            // The first piece is the opening itself, so what passes scales with it.
            let before = if i == 1 { self.nose } else { AREA[i - 1] };
            let k = (before - AREA[i]) / (before + AREA[i]);
            let w = k * (old.0[i - 1] - old.1[i]);
            self.nf[i] = (old.0[i - 1] + w) * 0.985;
            self.nb[i - 1] = (old.1[i] + w) * 0.985;
        }
        let end = old.0[NOSE - 1];
        self.nostril += 0.6 * (end - self.nostril);
        self.nb[NOSE - 1] = -0.95 * self.nostril;
        self.nose_rings = self.nose_rings * 0.999 + 0.001 * end.abs();
        (end - self.nb[NOSE - 1]) * AREA[NOSE - 1] / a0.max(0.05)
    }
}
