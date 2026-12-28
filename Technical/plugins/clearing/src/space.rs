//! The reverberator: early reflections, input diffusion and a 32-line feedback network.

use ct_dsp::delay::DelayLine;
use ct_dsp::reverb::*;
use ct_dsp::util::time_coef;

/// Longest feedback line at full size.
const HALL_MS: f32 = 125.0;

/// Allpass lengths in ms for left and right, and the three scales they come in.
const DIFFUSE_L: [f32; 6] = [1.03, 1.61, 2.69, 4.07, 6.43, 9.31];
const DIFFUSE_R: [f32; 6] = [1.13, 1.49, 2.87, 3.79, 6.89, 8.87];
const SPREAD: [f32; 3] = [0.45, 1.15, 3.0];

/// Allpass gain. Lower lets single echoes through, higher starts to ring.
const DIFFUSION: f32 = 0.64;

/// What the tail should do, in units people use.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shape {
    /// 0..=1, a cupboard to a cathedral.
    pub size: f32,
    pub decay_s: f32,
    /// Low decay relative to the mids.
    pub bass: f32,
    /// 0 = highs last as long as mids, 1 = highs vanish almost at once.
    pub damping: f32,
    pub damp_hz: f32,
}

/// Lows and mids meet here.
pub const BASS_HZ: f32 = 220.0;

impl Shape {
    pub fn decay(&self) -> Decay {
        let mid = self.decay_s;
        Decay {
            low_s: (mid * self.bass).max(0.1),
            mid_s: mid,
            high_s: (mid * self.high_ratio()).max(0.05),
            low_hz: BASS_HZ,
            high_hz: self.damp_hz,
        }
    }
    /// 1 down to 0.06, even to the ear along the knob.
    pub fn high_ratio(&self) -> f32 {
        0.06f32.powf(self.damping)
    }
    /// Seconds to fall 60 dB at `hz`, following the two shelves in the loop.
    pub fn rt60(&self, hz: f32) -> f32 {
        let d = self.decay();
        let up = |f: f32| {
            let x = (hz / f).powi(2);
            x / (1.0 + x)
        };
        let loss = 1.0 / d.mid_s + (1.0 / d.low_s - 1.0 / d.mid_s) * (1.0 - up(d.low_hz)) + (1.0 / d.high_s - 1.0 / d.mid_s) * up(d.high_hz);
        1.0 / loss.max(1e-4)
    }
    fn network(&self) -> f32 {
        0.2 * 5f32.powf(self.size)
    }
    fn room(&self) -> Room {
        let k = 9f32.powf(self.size);
        Room {
            size_m: [3.4 * k, 4.6 * k, (2.3 * k.powf(0.75)).min(18.0)],
            source: [0.44, 0.7, 0.42],
            listener: [0.53, 0.29, 0.47],
            reflection: 0.86,
            damping_hz: 9000.0 - 5000.0 * self.damping,
        }
    }
}

pub struct Space {
    sr: f32,
    pre: [DelayLine; 2],
    /// Pre-delay in samples: the tap in use, the tap being left, and the fade between them.
    tap: (usize, usize, f32),
    early: [EarlyReflections; 2],
    early_now: usize,
    early_mix: f32,
    early_size: f32,
    /// Short, medium and long diffusers for each side; Size blends between neighbours.
    diff: [[Diffuser; 2]; 3],
    blend: [f32; 3],
    // Once a diffuser has received input it must keep ringing even at zero send.
    fed: [bool; 3],
    pub fdn: Fdn<32>,
    shape: Option<Shape>,
    /// 0 = normal decay, 1 = nothing is lost.
    hold: f32,
    level: f32,
    goal: f32,
    slew: f32,
}

impl Space {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            pre: [DelayLine::new(), DelayLine::new()],
            tap: (0, 0, 1.0),
            early: [EarlyReflections::new(), EarlyReflections::new()],
            early_now: 0,
            early_mix: 1.0,
            early_size: -1.0,
            diff: std::array::from_fn(|_| [Diffuser::new(), Diffuser::new()]),
            blend: [0.0; 3],
            fed: [false; 3],
            fdn: Fdn::new(),
            shape: None,
            hold: 0.0,
            level: 0.0,
            goal: 0.0,
            slew: 1.0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.pre.iter_mut().for_each(|d| d.prepare(sr, 520.0));
        self.early.iter_mut().for_each(|e| e.prepare(sr));
        for (set, k) in self.diff.iter_mut().zip(SPREAD) {
            set[0].prepare(sr, &DIFFUSE_L.map(|t| t * k));
            set[1].prepare(sr, &DIFFUSE_R.map(|t| t * k));
        }
        self.fdn.prepare(sr, HALL_MS);
        self.slew = time_coef(20.0, sr) as f32;
        self.reset();
    }
    pub fn reset(&mut self) {
        self.pre.iter_mut().for_each(DelayLine::reset);
        self.early.iter_mut().for_each(EarlyReflections::reset);
        self.diff.iter_mut().flatten().for_each(Diffuser::reset);
        self.fdn.reset();
        self.fdn.set_freeze(false);
        self.shape = None;
        self.fed = [false; 3];
        self.early_size = -1.0;
        self.early_mix = 1.0;
        self.hold = 0.0;
        self.tap = (0, 0, 1.0);
    }
    /// Once per chunk of `n` samples.
    pub fn set(&mut self, s: Shape, pre_ms: f32, motion: f32, freeze: bool, n: usize) {
        let first = self.shape.is_none();
        let pre = (pre_ms * 0.001 * self.sr).round() as usize;
        if first {
            self.tap = (pre, pre, 1.0);
        } else if self.tap.2 >= 1.0 && pre != self.tap.0 {
            self.tap = (pre, self.tap.0, 0.0);
        }
        // Entering a freeze, the losses fade out before the loop is closed, and fade back in after.
        let was = self.hold;
        let step = n as f32 / (0.08 * self.sr);
        self.hold = if freeze { (was + step).min(1.0) } else { (was - step).max(0.0) };
        let moved = self.shape.is_none_or(|p| (p.size - s.size).abs() > 1e-6);
        if moved {
            self.fdn.set_size(s.network());
            if first {
                self.fdn.reset();
            }
        }
        if moved || self.shape != Some(s) || self.hold != was {
            let keep = 1.0 - self.hold;
            let slow = |t: f32| (t / keep.max(1e-6)).min(2000.0);
            let d = s.decay();
            self.fdn.set_decay(Decay { low_s: slow(d.low_s), mid_s: slow(d.mid_s), high_s: slow(d.high_s), ..d });
        }
        self.fdn.set_freeze(self.hold >= 1.0);
        self.fdn.set_modulation(1.4 * motion * motion * (1.0 - self.hold));
        if (first || (s.size - self.early_size).abs() > 4e-3) && self.early_mix >= 1.0 {
            self.early_now ^= 1;
            self.early[self.early_now].reset();
            self.early[self.early_now].set_room(&s.room());
            self.early_size = s.size;
            self.early_mix = if first { 1.0 } else { 0.0 };
        }
        // Pre-delay, early crossfades and motion above still follow automation.
        // Diffusion and energy compensation are fixed until shape or hold changes.
        if self.shape == Some(s) && self.hold == was {
            return;
        }
        // An allpass rings for its own length times 3 / log10(1 / g). Keep that inside the decay.
        for (k, set) in self.diff.iter_mut().enumerate() {
            let longest = DIFFUSE_L[5] * SPREAD[k] * 0.001;
            let g = DIFFUSION.min(10f32.powf(-3.0 * longest / s.decay_s.max(0.05)));
            set.iter_mut().for_each(|d| d.set_amount(g));
            let near = (1.0 - (2.0 * s.size - k as f32).abs()).max(0.0);
            self.blend[k] = (std::f32::consts::FRAC_PI_2 * near).sin();
            self.fed[k] |= self.blend[k] > 0.0;
        }
        if self.hold == 0.0 {
            // Steady sound keeps its loudness whatever the decay time: divide by the energy the loop stores.
            let mean_ms = HALL_MS * s.network() * 0.66;
            let rt = s.rt60(700.0).max(0.05);
            self.goal = (1.0 - 10f32.powf(-6.0 * mean_ms * 0.001 / rt)).sqrt();
        }
        if first {
            self.level = self.goal;
        }
        self.shape = Some(s);
    }
    /// Returns early and late sound separately.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> ([f32; 2], [f32; 2]) {
        self.pre[0].push(l);
        self.pre[1].push(r);
        let (a, b, f) = self.tap;
        let mut x = [self.pre[0].read(a), self.pre[1].read(a)];
        if f < 1.0 {
            for (x, p) in x.iter_mut().zip(&self.pre) {
                let old = p.read(b);
                *x = old + (*x - old) * f;
            }
            self.tap.2 = (f + 1.0 / (0.03 * self.sr)).min(1.0);
        }
        let feed = 1.0 - self.hold;
        let mono = 0.5 * (x[0] + x[1]);
        let now = self.early[self.early_now].tick(mono);
        let mut e = [now.0, now.1];
        if self.early_mix < 1.0 {
            let old = self.early[self.early_now ^ 1].tick(mono);
            let m = self.early_mix;
            e = [old.0 + (e[0] - old.0) * m, old.1 + (e[1] - old.1) * m];
            self.early_mix = (m + 1.0 / (0.06 * self.sr)).min(1.0);
        }
        let (mut dl, mut dr) = (0.0, 0.0);
        for ((set, w), fed) in self.diff.iter_mut().zip(self.blend).zip(self.fed) {
            if !fed {
                continue;
            }
            dl += set[0].tick(x[0] * feed * w);
            dr += set[1].tick(x[1] * feed * w);
        }
        let (ll, lr) = self.fdn.tick(dl, dr);
        self.level += (self.goal - self.level) * self.slew;
        // The network is silent until its shortest line comes round, so its input fills that gap.
        (e, [(ll + dl) * self.level, (lr + dr) * self.level])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleeping_diffusers_preserve_impulses_and_tails_when_size_moves() {
        let (mut fast, mut reference) = (Space::new(), Space::new());
        fast.prepare(48_000.0);
        reference.prepare(48_000.0);
        for i in 0..320 {
            let shape = Shape { size: [0.0, 0.5, 1.0, 0.35][i / 80], decay_s: 2.0, bass: 1.0, damping: 0.4, damp_hz: 5000.0 };
            for space in [&mut fast, &mut reference] {
                space.set(shape, 0.0, 0.3, (130..170).contains(&i), 32);
            }
            reference.fed.fill(true);
            for j in 0..32 {
                let x = if i % 40 == 0 && j == 0 { 1.0 } else { 0.0 };
                assert_eq!(fast.tick(x, -x), reference.tick(x, -x));
            }
        }
    }
}
