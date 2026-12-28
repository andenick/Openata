//! How loud each amp is, measured once and written down, so that the first instance opens at once.

/// In dB relative to the input: `[amp][gain in eighths][master in quarters]`.
pub static DB: [[[f32; 5]; 9]; 4] = [
    [
        [-24.9951, -17.5126, -10.0563, -2.6718, 4.4932],
        [-21.1708, -13.6985, -6.2689, 1.0391, 7.9660],
        [-17.4471, -9.9906, -2.6029, 4.5813, 11.1279],
        [-13.8657, -6.4329, 0.8907, 7.8825, 13.8678],
        [-10.4251, -3.0275, 4.1989, 10.8956, 16.1340],
        [-7.0850, 0.2598, 7.3377, 13.5971, 17.9690],
        [-3.9942, 3.2787, 10.1542, 15.8626, 19.3587],
        [-1.3302, 5.8593, 12.5028, 17.6180, 20.3207],
        [0.7995, 7.9056, 14.3158, 18.8676, 20.9604],
    ],
    [
        [-7.1628, 0.1759, 7.2078, 13.3045, 17.5643],
        [-2.7594, 4.4508, 11.0853, 16.2095, 19.3692],
        [1.4128, 8.3977, 14.3793, 18.4012, 20.6646],
        [5.1605, 11.8120, 16.9805, 20.0100, 21.5513],
        [8.2332, 14.5138, 18.9022, 21.1181, 22.1156],
        [10.5505, 16.4884, 20.2193, 21.8344, 22.4667],
        [12.1744, 17.8222, 21.0536, 22.2458, 22.6317],
        [13.3098, 18.7414, 21.6104, 22.4874, 22.7121],
        [14.1120, 19.3838, 21.9866, 22.6473, 22.7813],
    ],
    [
        [-3.7419, 3.5156, 10.3174, 15.9175, 19.5179],
        [0.4314, 7.5422, 13.9342, 18.5925, 21.1061],
        [4.0503, 10.9626, 16.8063, 20.4481, 22.0739],
        [6.8309, 13.5242, 18.7900, 21.5712, 22.5835],
        [8.8348, 15.3157, 20.0659, 22.2013, 22.8359],
        [10.2814, 16.5695, 20.8943, 22.5753, 22.9545],
        [11.2800, 17.4048, 21.3983, 22.8000, 23.0629],
        [11.9317, 17.9278, 21.6743, 22.8872, 23.0730],
        [12.3247, 18.2180, 21.7772, 22.8660, 23.0188],
    ],
    [
        [-15.2761, -7.8332, -0.4806, 6.6051, 12.8550],
        [-10.8210, -3.4204, 3.8134, 10.5283, 15.8097],
        [-6.5895, 0.7401, 7.7639, 13.8518, 17.9839],
        [-2.5893, 4.6229, 11.2937, 16.5093, 19.5530],
        [0.9824, 8.0321, 14.2388, 18.5178, 20.6187],
        [3.8321, 10.7129, 16.4576, 19.8856, 21.2904],
        [5.9119, 12.6469, 17.9942, 20.7611, 21.7261],
        [7.3700, 13.9882, 19.0202, 21.3103, 21.9756],
        [8.3778, 14.9094, 19.7084, 21.6637, 22.1188],
    ],
];

#[cfg(test)]
mod tests {
    use super::DB;
    use crate::amp::{Amp, Knobs};
    use ct_dsp::filter::{Biquad, Svf, SvfMode};
    use ct_dsp::meter::k_weighting;
    use ct_dsp::util::Rng;

    fn measure() -> [[[f32; 5]; 9]; 4] {
        // Plucked fifths with a decay, about as loud as a guitar track.
        let sr = 48_000.0;
        let mut rng = Rng::new(3);
        let x: Vec<f32> = (0..6000)
            .map(|i| {
                let (t, e) = (i as f32 / sr, (-((i % 3000) as f32) / 1500.0).exp());
                let s: f32 = [110.0, 164.8, 220.0, 331.0, 442.0, 664.0].iter().map(|f| (std::f32::consts::TAU * f * t).sin() * (110.0 / f).sqrt()).sum();
                e * (0.09 * s + 0.01 * rng.bipolar())
            })
            .collect();
        let energy = |f: &mut dyn FnMut(f32) -> f32| -> f32 {
            let mut k = k_weighting(sr).map(|c| {
                let mut b = Biquad::new();
                b.set(c);
                b
            });
            let mut top = Svf::new();
            top.prepare(sr);
            // The speaker removes what lies above 5 kHz, so it should not count.
            top.set(SvfMode::Lowpass, 5000.0, 0.7, 0.0);
            x.iter()
                .map(|&v| {
                    let y = k[0].tick(top.tick(f(v)));
                    k[1].tick(y).powi(2)
                })
                .sum()
        };
        let dry = energy(&mut |v| v);
        std::array::from_fn(|kind| {
            std::array::from_fn(|g| {
                std::array::from_fn(|m| {
                    let mut a = Amp::new();
                    a.prepare(sr);
                    a.set(kind, &Knobs { gain: g as f32 / 8.0, bass: 0.5, mid: 0.55, treble: 0.55, master: m as f32 / 4.0, presence: 0.4, sag: 0.35 }, true);
                    10.0 * (energy(&mut |v| a.tick(v).1) / dry).log10()
                })
            })
        })
    }

    #[test]
    fn table_is_up_to_date() {
        let now = measure();
        let worst = now.iter().flatten().flatten().zip(DB.iter().flatten().flatten()).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("table against a new measurement: worst {worst:.3} dB");
        if worst > 0.05 {
            panic!("the sound has changed: put this in place of the table\n{now:.4?}");
        }
    }
}
