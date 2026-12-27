//! One note's wind: noise through resonances at the note and its harmonics. Focus closes them from
//! a rush of air to a whistle.

use ct_dsp::util::{Rng, sin_turns};

/// Two lanes (left and right, with noise of their own) for each of four harmonics.
pub const LANES: usize = 8;
pub const HARMONICS: usize = LANES / 2;

/// Width of a resonance against its frequency.
pub fn width(focus: f32) -> f32 {
    1.1 * 0.0032f32.powf(focus.clamp(0.0, 1.0).powf(1.4))
}
/// Share of harmonic `k` (from 0) in the wind. `bright` 0..=1, with gusts already in it.
pub fn share(k: usize, bright: f32) -> f32 {
    const ORDER: [f32; HARMONICS] = [1.0, 2.0, 3.0, 5.0];
    ORDER[k].powf(-2.6 + 2.3 * bright.clamp(0.0, 1.0))
}
pub fn ratio(k: usize) -> f32 {
    [1.0, 2.0, 3.0, 5.0][k]
}
/// Response of one resonance in dB at `f`, 0 at its peak: two complex poles in a row.
pub fn skirt(f: f32, at: f32, width: f32) -> f32 {
    let d = (f - at) / (0.5 * width * at);
    -20.0 * (1.0 + d * d).log10()
}

#[derive(Clone, Copy, Default)]
struct Lane {
    a: [f32; 2],
    b: [f32; 2],
    c: f32,
    s: f32,
    feed: f32,
    gain: f32,
    /// Gain at the end of the last chunk.
    was: f32,
}

pub struct Wind {
    lane: [Lane; LANES],
    rng: Rng,
    hiss: [f32; 2],
    hiss_gain: f32,
}

/// What the wind should be like during one chunk.
pub struct Air {
    pub hz: f32,
    pub focus: f32,
    pub bright: f32,
    pub level: f32,
    /// 0 is mono, 1 is fully wide.
    pub spread: f32,
}

impl Wind {
    pub fn new(seed: u64) -> Self {
        Self { lane: [Lane::default(); LANES], rng: Rng::new(seed), hiss: [0.0; 2], hiss_gain: 0.0 }
    }
    pub fn reset(&mut self) {
        self.lane = [Lane::default(); LANES];
        (self.hiss, self.hiss_gain) = ([0.0; 2], 0.0);
    }
    pub fn render(&mut self, air: &Air, sr: f32, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        // Noise in a very narrow band swells and fades at random. Near a whistle most of that is
        // evened out, using the size of the rotating state as the level.
        let steady = 0.88 * ((air.focus - 0.45) / 0.45).clamp(0.0, 1.0);
        let total: f32 = (0..HARMONICS).map(|k| share(k, air.bright).powi(2)).sum::<f32>().sqrt();
        for (i, v) in self.lane.iter_mut().enumerate() {
            let k = i / 2;
            let hz = (air.hz * ratio(k)).min(0.45 * sr);
            let pole = (-std::f32::consts::PI * width(air.focus) * hz / sr).exp();
            let turns = hz / sr;
            (v.c, v.s) = (pole * sin_turns(turns + 0.25), pole * sin_turns(turns));
            // Unit loudness whatever the width: each pole pair passes 1 - pole of the noise.
            v.feed = (1.0 - pole).max(1e-6);
            let norm = (12.0 / v.feed).sqrt();
            let size = (v.b[0] * v.b[0] + v.b[1] * v.b[1]).sqrt() * norm;
            let fade = ((0.47 * sr - air.hz * ratio(k)) / (0.05 * sr)).clamp(0.0, 1.0);
            v.gain = norm * air.level * share(k, air.bright) / total * fade / (1.0 - steady + steady * (size + 0.05));
        }
        let cross = 0.5 * (1.0 - air.spread);
        let hiss = air.level * 0.9 * air.bright * air.bright * (1.0 - air.focus).powi(2);
        let dh = (hiss - self.hiss_gain) / n as f32;
        let hp = 1.0 - (-std::f32::consts::TAU * (air.hz * 4.0).clamp(1_500.0, 6_000.0) / sr).exp();
        let dn = 1.0 / n as f32;
        for (t, (l, r)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
            let p = (t + 1) as f32 * dn;
            let x = [self.rng.bipolar(), self.rng.bipolar()];
            let mut out = [0.0f32; 2];
            for (i, v) in self.lane.iter_mut().enumerate() {
                let side = i & 1;
                let a = [v.a[0] * v.c - v.a[1] * v.s + v.feed * x[side], v.a[0] * v.s + v.a[1] * v.c];
                let b = [v.b[0] * v.c - v.b[1] * v.s + v.feed * a[0], v.b[0] * v.s + v.b[1] * v.c + v.feed * a[1]];
                (v.a, v.b) = (a, b);
                out[side] += b[1] * (v.was + (v.gain - v.was) * p);
            }
            self.hiss_gain += dh;
            for (o, (z, x)) in out.iter_mut().zip(self.hiss.iter_mut().zip(x)) {
                *z += (x - *z) * hp;
                *o += (x - *z) * self.hiss_gain;
            }
            *l += out[0] * (1.0 - cross) + out[1] * cross;
            *r += out[1] * (1.0 - cross) + out[0] * cross;
        }
        for v in &mut self.lane {
            v.was = v.gain;
            // Long silences would leave denormals behind.
            for z in v.a.iter_mut().chain(&mut v.b) {
                if z.abs() < 1e-20 || !z.is_finite() {
                    *z = 0.0;
                }
            }
        }
    }
}

/// Slow, irregular strength of the wind, 0..=1, mean about 0.45: a random walk between new goals.
pub struct Gust {
    rng: Rng,
    goal: f32,
    left: f32,
    slow: f32,
    pub now: f32,
}
impl Gust {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let now = 0.3 + 0.3 * rng.uniform();
        Self { rng, goal: now, left: 0.0, slow: now, now }
    }
    /// `rate` in gusts per second.
    pub fn tick(&mut self, dt: f32, rate: f32) {
        self.left -= dt * rate;
        if self.left <= 0.0 {
            let u = self.rng.uniform();
            // Mostly moderate, now and then a strong one.
            self.goal = if self.goal > 0.5 { 0.35 * u } else { 0.45 + 0.55 * u * u.sqrt() };
            self.left = 0.35 + 0.8 * self.rng.uniform();
        }
        let k = 1.0 - (-dt * rate * 5.0).exp();
        self.slow += (self.goal - self.slow) * k;
        self.now += (self.slow - self.now) * k;
    }
}
