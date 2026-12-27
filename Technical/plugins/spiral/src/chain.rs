//! Two notch chains with feedback solved inside the sample.
//!
//! Every filter here is linear in its input, `y = gain * x + state`, and so is any chain of them.
//! That gives the feedback loop a closed solution without the extra sample of delay that would
//! shift the notches. Both chains return the signal *with* its notches, and both take their output
//! from behind the feedback sum, so the notches stay complete at any feedback.

use crate::Motion;
use ct_dsp::util::flush32;

/// Set by the loudness test.
pub const SWING_FLAT: f32 = 0.5;
pub const CLIMB_FLAT: f32 = 0.66;
pub const MAX_STAGES: usize = 24;
pub const MAX_NOTCHES: usize = 12;

/// Keeps a runaway loop finite. Leaves everything under +12 dBFS untouched.
fn fence(x: f32) -> f32 {
    if x.abs() < 4.0 { x } else { x.signum() * (4.0 + 4.0 * ((x.abs() - 4.0) / 4.0).tanh()) }
}
/// Level that keeps loudness roughly steady over feedback. `flat` is the share of the spectrum that
/// lies on the ridges and is therefore raised as a whole.
pub fn hold(fb: f32, flat: f32) -> f32 {
    if fb > 0.0 { (1.0 - fb).powf(flat) } else { 1.0 - fb * flat }
}

/// Equal first-order allpass stages, mixed with their input.
#[derive(Default)]
pub struct Swing {
    s: [f32; MAX_STAGES],
    n: usize,
    a: f32,
    da: f32,
}
impl Swing {
    pub fn aim(&mut self, hz: f32, n: usize, sr: f32, steps: usize) {
        let g = (std::f32::consts::PI * hz / sr).tan();
        let to = g / (1.0 + g);
        if self.n != n {
            (self.n, self.a) = (n, to);
        }
        self.da = (to - self.a) / steps as f32;
    }
    #[inline]
    pub fn tick(&mut self, x: f32, fb: f32) -> f32 {
        self.a += self.da;
        let (a, pass) = (self.a, 2.0 * self.a - 1.0);
        let (mut gain, mut state) = (1.0, 0.0);
        for s in &self.s[..self.n] {
            gain *= pass;
            state = pass * state + 2.0 * (1.0 - a) * s;
        }
        let u = fence((x + fb * state) / (1.0 - fb * gain));
        let mut y = u;
        for s in &mut self.s[..self.n] {
            let v = (y - *s) * a;
            let low = v + *s;
            *s = flush32(low + v);
            y = 2.0 * low - y;
        }
        0.5 * (u + y) * hold(fb, SWING_FLAT)
    }
}

#[derive(Default, Clone, Copy)]
struct Notch {
    ic1: f32,
    ic2: f32,
    g: f32,
    dg: f32,
    fade: f32,
    dfade: f32,
    seen: bool,
}
/// Notches in a row, each with its own frequency and strength.
#[derive(Default)]
pub struct Endless {
    notch: [Notch; MAX_NOTCHES],
    n: usize,
    k: f32,
}
impl Endless {
    pub fn aim(&mut self, m: &Motion, turn: f64, sr: f32, steps: usize) {
        self.n = m.notches();
        self.k = m.damping();
        for (k, s) in self.notch[..self.n].iter_mut().enumerate() {
            let (hz, fade) = m.climb(turn, k);
            let g = (std::f32::consts::PI * hz / sr).tan();
            // A notch that starts again at the other end does so unheard.
            if !s.seen || g > 4.0 * s.g || g < 0.25 * s.g {
                *s = Notch { g, fade: if s.seen { 0.0 } else { fade }, seen: true, ..Notch::default() };
            }
            s.dg = (g - s.g) / steps as f32;
            s.dfade = (fade - s.fade) / steps as f32;
        }
    }
    #[inline]
    pub fn tick(&mut self, x: f32, fb: f32) -> f32 {
        let k = self.k;
        let (mut gain, mut state) = (1.0, 0.0);
        let mut coef = [(0.0f32, 0.0f32); MAX_NOTCHES];
        for (s, c) in self.notch[..self.n].iter_mut().zip(&mut coef) {
            s.g += s.dg;
            s.fade += s.dfade;
            let a1 = 1.0 / (1.0 + s.g * (s.g + k));
            let a2 = s.g * a1;
            *c = (a1, a2);
            let own = 1.0 - s.fade * k * a2;
            state = own * state - s.fade * k * (a1 * s.ic1 - a2 * s.ic2);
            gain *= own;
        }
        let u = fence((x + fb * state) / (1.0 - fb * gain));
        let mut y = u;
        for (s, (a1, a2)) in self.notch[..self.n].iter_mut().zip(coef) {
            let v3 = y - s.ic2;
            let v1 = a1 * s.ic1 + a2 * v3;
            let v2 = s.ic2 + s.g * v1;
            s.ic1 = flush32(2.0 * v1 - s.ic1);
            s.ic2 = flush32(2.0 * v2 - s.ic2);
            y -= s.fade * k * v1;
        }
        y * hold(fb, CLIMB_FLAT)
    }
}
