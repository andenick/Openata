//! A dense stereo tail with constant loudness and a lossless hold.

use ct_dsp::reverb::{Decay, Diffuser, Fdn};
use ct_dsp::util::time_coef;

const LONGEST_MS: f32 = 125.0;
const TIMES: [[f32; 8]; 2] = [[0.61, 1.18, 1.85, 3.1, 4.7, 7.4, 10.7, 15.3], [0.67, 1.3, 1.71, 3.3, 4.36, 7.9, 10.2, 16.1]];

/// `N` delay lines: more give a smoother tail and cost more.
pub struct Tank<const N: usize> {
    sr: f32,
    diff: [Diffuser; 2],
    fdn: Fdn<N>,
    set: Option<(f32, Decay)>,
    hold: f32,
    level: f32,
    goal: f32,
    slew: f32,
    scale: f32,
}

impl<const N: usize> Tank<N> {
    /// `scale` detunes the diffusers of a second tank from those of the first.
    pub fn new(scale: f32) -> Self {
        Self {
            sr: 48_000.0,
            diff: [Diffuser::new(), Diffuser::new()],
            fdn: Fdn::new(),
            set: None,
            hold: 0.0,
            level: 0.0,
            goal: 0.0,
            slew: 0.0,
            scale,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for (d, t) in self.diff.iter_mut().zip(TIMES) {
            d.prepare(sr, &t.map(|t| t * self.scale));
            d.set_amount(0.64);
        }
        self.fdn.prepare(sr, LONGEST_MS);
        self.slew = time_coef(20.0, sr) as f32;
        self.reset();
    }
    pub fn reset(&mut self) {
        self.diff.iter_mut().for_each(Diffuser::reset);
        self.fdn.reset();
        self.fdn.set_freeze(false);
        self.set = None;
        self.hold = 0.0;
    }
    /// Once per chunk of `n` samples. `size` 0..=1, `motion` 0..=1.
    pub fn set(&mut self, size: f32, d: Decay, motion: f32, hold: bool, n: usize) {
        let first = self.set.is_none();
        let was = self.hold;
        // Losses and input fade out before the loop closes, so holding never clicks.
        let step = n as f32 / (0.08 * self.sr);
        self.hold = if hold { (was + step).min(1.0) } else { (was - step).max(0.0) };
        let net = 0.3 + 0.7 * size;
        let moved = self.set.is_none_or(|(s, _)| (s - size).abs() > 1e-6);
        if moved {
            self.fdn.set_size(net);
            if first {
                self.fdn.reset();
            }
        }
        if moved || self.set.is_none_or(|(_, x)| x != d) || self.hold != was {
            let keep = (1.0 - self.hold).max(1e-6);
            let slow = |t: f32| (t / keep).min(2000.0);
            self.fdn.set_decay(Decay { low_s: slow(d.low_s), mid_s: slow(d.mid_s), high_s: slow(d.high_s), ..d });
        }
        self.fdn.set_freeze(self.hold >= 1.0);
        self.fdn.set_modulation(1.6 * motion * motion * (1.0 - self.hold));
        if self.hold == 0.0 {
            // Divide by the energy the loop stores: loudness does not depend on the decay.
            self.goal = (1.0 - 10f32.powf(-6.0 * LONGEST_MS * net * 0.66e-3 / d.mid_s.max(0.05))).sqrt();
        }
        if first {
            self.level = self.goal;
        }
        self.set = Some((size, d));
    }
    #[inline]
    pub fn tick(&mut self, x: [f32; 2]) -> [f32; 2] {
        let feed = 1.0 - self.hold;
        let d = [self.diff[0].tick(x[0] * feed), self.diff[1].tick(x[1] * feed)];
        let (l, r) = self.fdn.tick(d[0], d[1]);
        self.level += (self.goal - self.level) * self.slew;
        // The network is silent until its shortest line comes round; its input fills that gap.
        [(l + d[0]) * self.level, (r + d[1]) * self.level]
    }
}
