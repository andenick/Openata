//! The oscillator is born at twice the host rate. Only the downsampling half
//! of ct_dsp's 2x low-latency oversampler is needed, with no zero-input up-pass.
use ct_dsp::util::flush;

// ct_dsp::shape::oversample::halfband_allpass(9, 0.0465), interleaved branches.
// Coefficients depend on the rate ratio, never the host rate.
const C: [f64; 9] = [
    0.030051018909320482, 0.11359936280478435, 0.23387657814281787,
    0.37090918302285475, 0.5080383483317008, 0.6352259927366584,
    0.7492148588090459, 0.8521321046982198, 0.950068699323503,
];

#[derive(Default)]
pub struct Stereo {
    x: [[f64; 2]; 9],
    y: [[f64; 2]; 9],
}

impl Stereo {
    #[inline]
    pub fn tick(&mut self, first: [f32; 2], second: [f32; 2]) -> [f32; 2] {
        let mut branch = [second.map(f64::from), first.map(f64::from)];
        for (i, c) in C.iter().enumerate() {
            for (side, value) in branch[i & 1].iter_mut().enumerate() {
                let y = c * (*value - self.y[i][side]) + self.x[i][side];
                self.x[i][side] = *value;
                self.y[i][side] = flush(y);
                *value = y;
            }
        }
        std::array::from_fn(|side| (0.5 * (branch[0][side] + branch[1][side])) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ct_dsp::shape::{OversamplePhase, Oversampler};

    #[test]
    fn decimator_matches_both_branches_of_the_original_filter() {
        let mut reference = [Oversampler::new(), Oversampler::new()];
        for sr in [44_100.0, 96_000.0] {
            let mut down = Stereo::default();
            for channel in &mut reference {
                channel.prepare(sr, 2, OversamplePhase::LowLatency);
            }
            for i in 0..8192 {
                let (a, b) = if i < 4096 {
                    let x = i as f32;
                    ([(0.123 * x).sin(), (0.387 * x).cos()], [(0.23 * x).cos(), (0.831 * x).sin()])
                } else {
                    ([0.0; 2], [0.0; 2])
                };
                let y = down.tick(a, b);
                for side in 0..2 {
                    let mut pair = [a[side], b[side]].into_iter();
                    let expected = reference[side].tick(0.0, |_| pair.next().unwrap());
                    assert!((expected - y[side]).abs() < 1e-7, "frame {i}, side {side}");
                }
            }
        }
    }
}
