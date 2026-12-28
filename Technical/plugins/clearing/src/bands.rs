//! Fixed four-band Linkwitz-Riley crossover for the duck detector and wet path.
//! All four signals use identical coefficients. Keeping them next to each other
//! lets the compiler vectorise the state updates and removes unused bands.
use crate::duck::SPLITS;
use ct_dsp::util::flush;

type Frame = [f32; 4];
const K: f64 = 1.0 / std::f32::consts::FRAC_1_SQRT_2 as f64;

#[derive(Clone, Copy, Default)]
struct Stage {
    a: [f64; 4],
    b: [f64; 4],
}

#[derive(Clone, Copy)]
struct Coeff(f64, f64, f64);

impl Coeff {
    fn new(hz: f32, sr: f32) -> Self {
        let hz = (hz as f64).clamp(1.0, 0.49 * sr as f64);
        let g = (std::f64::consts::PI * hz / sr as f64).tan();
        let a = 1.0 / (1.0 + g * (g + K));
        let b = g * a;
        Self(a, b, g * b)
    }
}

impl Stage {
    // Same state-variable sections and f32 boundaries as ct_dsp::filter::Crossover.
    #[inline(always)]
    fn tick(&mut self, x: Frame, c: Coeff) -> (Frame, Frame, Frame) {
        let mut lo = [0.0; 4];
        let mut hi = [0.0; 4];
        let mut all = [0.0; 4];
        for i in 0..4 {
            let input = x[i] as f64;
            let diff = input - self.b[i];
            let bp = c.0 * self.a[i] + c.1 * diff;
            let lp = self.b[i] + c.1 * self.a[i] + c.2 * diff;
            self.a[i] = flush(2.0 * bp - self.a[i]);
            self.b[i] = flush(2.0 * lp - self.b[i]);
            lo[i] = lp as f32;
            hi[i] = (input - K * bp - lp) as f32;
            all[i] = (input - 2.0 * K * bp) as f32;
        }
        (lo, hi, all)
    }
}

#[derive(Default)]
struct Split([Stage; 3]);

impl Split {
    #[inline(always)]
    fn tick(&mut self, frame: Frame, c: Coeff) -> (Frame, Frame) {
        let (lo, hi, _) = self.0[0].tick(frame, c);
        (self.0[1].tick(lo, c).0, self.0[2].tick(hi, c).1)
    }
}

pub struct Bands {
    coeff: [Coeff; 3],
    split: [Split; 3],
    align: [Stage; 3],
}

impl Bands {
    pub fn new(sr: f32) -> Self {
        Self { coeff: SPLITS.map(|hz| Coeff::new(hz, sr)), split: Default::default(), align: Default::default() }
    }

    pub fn reset(&mut self) {
        self.split = Default::default();
        self.align = Default::default();
    }

    #[inline]
    pub fn tick(&mut self, frame: Frame) -> [Frame; 4] {
        let [a, b, c] = self.coeff;
        let (lo, rest) = self.split[0].tick(frame, a);
        let (low_mid, rest) = self.split[1].tick(rest, b);
        let (high_mid, hi) = self.split[2].tick(rest, c);
        // Lower bands also see the allpass phase of each later crossover.
        let lo = self.align[0].tick(lo, b).2;
        [self.align[1].tick(lo, c).2, self.align[2].tick(low_mid, c).2, high_mid, hi]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ct_dsp::filter::Crossover;

    #[test]
    fn four_lanes_follow_the_general_crossover_including_reset() {
        for sr in [8_000.0, 44_100.0, 48_000.0, 192_000.0] {
            let mut lanes = Bands::new(sr);
            let mut reference = [(); 4].map(|_| Crossover::new());
            for channel in &mut reference {
                channel.prepare(sr, &SPLITS);
            }
            for i in 0..2048 {
                if i == 1321 {
                    lanes.reset();
                    reference.iter_mut().for_each(Crossover::reset);
                }
                let x = std::array::from_fn(|k| if i == k { 1.0 } else { ((i * (k + 1)) as f32 * 0.103).sin() });
                let y = lanes.tick(x);
                for j in 0..4 {
                    let expected = reference[j].tick(x[j]);
                    for band in 0..4 {
                        assert_eq!(y[band][j], expected[band], "sample {i} lane {j} band {band}");
                    }
                }
            }
        }
    }
}
