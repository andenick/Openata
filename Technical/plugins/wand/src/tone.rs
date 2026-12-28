//! The voice of the wand: a wave that opens from a pure tone to a bowed one, then a throat.

use ct_dsp::filter::FormantBank;
use ct_dsp::osc::{Wavetable, WavetableOsc};
use ct_dsp::util::Rng;
use std::sync::{Arc, OnceLock};

/// Shared by all instances. The first one builds it, outside the audio thread.
pub fn table() -> Arc<Wavetable> {
    static TABLE: OnceLock<Arc<Wavetable>> = OnceLock::new();
    TABLE.get_or_init(|| Arc::new(build())).clone()
}
/// Strength of harmonic `n` in each frame. All harmonics start together, so frames blend without
/// holes in between.
fn build() -> Wavetable {
    const LEN: usize = 2048;
    let shape = |frame: usize, n: f32| -> f32 {
        match frame {
            0 => if n == 1.0 { 1.0 } else { 0.0 },
            // A valve theremin: a sine with a little second and third.
            1 => [1.0, 0.30, 0.10, 0.045, 0.02, 0.01].get(n as usize - 1).copied().unwrap_or(0.0),
            // Round and singing.
            2 => 1.0 / n.powf(1.9),
            // A bowed string.
            3 => 1.0 / n / (1.0 + (n / 28.0).powi(2)).sqrt(),
            // A narrow pulse.
            _ => 1.0 / n.powf(0.55) / (1.0 + (n / 36.0).powi(2)),
        }
    };
    let cycles: Vec<Vec<f32>> = (0..5)
        .map(|f| {
            let mut c = vec![0.0f32; LEN];
            let mut power = 0.0;
            for n in 1..=600 {
                let a = shape(f, n as f32);
                if a < 1e-5 {
                    continue;
                }
                power += a * a;
                let (s, k) = (std::f64::consts::TAU * n as f64 / LEN as f64).sin_cos();
                let (mut x, mut y) = (0.0f64, 1.0f64);
                for v in &mut c {
                    *v += a * x as f32;
                    (x, y) = (x * k + y * s, y * k - x * s);
                }
            }
            let g = 1.0 / power.sqrt();
            c.iter_mut().for_each(|v| *v *= g);
            c
        })
        .collect();
    Wavetable::from_cycles(&cycles)
}

/// One line of melody: a wave in the middle and two beside it.
pub struct Line {
    osc: [WavetableOsc; 3],
    hz: f32,
    width: f32,
}
impl Line {
    pub fn new() -> Self {
        Self { osc: std::array::from_fn(|_| WavetableOsc::new()), hz: 440.0, width: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.osc.iter_mut().for_each(|o| o.prepare(sr));
        self.reset(440.0);
    }
    pub fn reset(&mut self, hz: f32) {
        for (i, o) in self.osc.iter_mut().enumerate() {
            o.set_phase([0.0, 0.31, 0.67][i]);
        }
        self.hz = hz;
    }
    /// Adds one chunk. `level` is a ramp from..to, `sides` the strength of the outer pair,
    /// `off` their detuning as frequency ratios.
    pub fn run(&mut self, t: &Wavetable, hz: f32, position: f32, level: (f32, f32), sides: f32, off: [f32; 2], l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let step = 1.0 / n as f32;
        let (from, was) = (self.hz, self.width);
        self.osc.iter_mut().for_each(|o| o.set_position(position));
        for i in 0..n {
            // Eight samples are 6000 pitches a second: a slide, not a staircase.
            if i % 8 == 0 {
                let f = from + (hz - from) * ((i + 8).min(n) as f32 * step);
                self.osc[0].set_freq(f);
                self.osc[1].set_freq(f * off[0]);
                self.osc[2].set_freq(f * off[1]);
            }
            let k = (i + 1) as f32 * step;
            let g = level.0 + (level.1 - level.0) * k;
            let mid = self.osc[0].tick(t) * g;
            let w = was + (sides - was) * k;
            if w > 1e-4 {
                let (a, b) = (self.osc[1].tick(t) * g * w, self.osc[2].tick(t) * g * w);
                l[i] += mid + a * 1.2 + b * 0.25;
                r[i] += mid + b * 1.2 + a * 0.25;
            } else {
                l[i] += mid;
                r[i] += mid;
            }
        }
        (self.hz, self.width) = (hz, sides);
    }
}

/// The mouth: resonances of a vowel, mixed with the bare tone at about the same loudness.
pub struct Mouth {
    bank: [FormantBank; 2],
    dry: f32,
    wet: f32,
    even: f32,
    amount: f32,
}
impl Mouth {
    pub fn new() -> Self {
        Self { bank: [FormantBank::new(), FormantBank::new()], dry: 0.0, wet: 0.0, even: 1.0, amount: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.bank.iter_mut().for_each(|b| b.prepare(sr));
        (self.dry, self.wet, self.even, self.amount) = (0.0, 0.0, 1.0, 0.0);
    }
    pub fn run(&mut self, amount: f32, vowel: f32, size: f32, sr: f32, l: &mut [f32], r: &mut [f32]) {
        if amount <= 0.0 && self.amount <= 0.0 {
            return;
        }
        let n = l.len() as f32;
        let (mut m, step) = (self.amount, (amount - self.amount) / n);
        // The two sides are two slightly different heads.
        self.bank[0].set(vowel, size, 1.0);
        self.bank[1].set(vowel, size * 1.03, 1.0);
        let (mut dry, mut wet) = (1e-12f32, 1e-12f32);
        let (even0, a, b) = (self.even, self.dry, self.wet);
        let goal = if b > 1e-9 { (a / b).sqrt().clamp(0.2, 6.0) } else { self.even };
        self.even += (goal - self.even) * (n / (0.03 * sr)).min(1.0);
        let (mut e, de) = (even0, (self.even - even0) / n);
        for (x, y) in l.iter_mut().zip(r.iter_mut()) {
            m += step;
            e += de;
            let (p, q) = (self.bank[0].tick(*x), self.bank[1].tick(*y));
            dry += *x * *x;
            wet += p * p;
            *x += (p * e - *x) * m;
            *y += (q * e - *y) * m;
        }
        let k = (n / (0.05 * sr)).min(1.0);
        self.dry += (dry / n - self.dry) * k;
        self.wet += (wet / n - self.wet) * k;
        self.amount = amount;
    }
}

/// Air: noise that only has to sound like breath, not like static.
pub struct Air {
    rng: Rng,
    lp: [f32; 2],
    level: f32,
}
impl Air {
    pub fn new() -> Self {
        Self { rng: Rng::new(77), lp: [0.0; 2], level: 0.0 }
    }
    pub fn run(&mut self, level: f32, sr: f32, l: &mut [f32], r: &mut [f32]) {
        if level <= 0.0 && self.level <= 0.0 {
            return;
        }
        let k = 1.0 - (-std::f32::consts::TAU * 3500.0 / sr).exp();
        let step = (level - self.level) / l.len() as f32;
        for (x, y) in l.iter_mut().zip(r.iter_mut()) {
            self.level += step;
            self.lp[0] += k * (self.rng.bipolar() - self.lp[0]);
            self.lp[1] += k * (self.rng.bipolar() - self.lp[1]);
            *x += self.lp[0] * self.level;
            *y += self.lp[1] * self.level;
        }
        self.level = level;
    }
}
