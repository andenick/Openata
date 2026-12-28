//! How much louder or softer the tape makes ordinary material, measured once and written down, so
//! that the first instance opens at once.

/// Drive of the first row, in dB.
pub const LOWEST: f32 = -18.0;
/// Gain in dB that keeps decaying noise at -26 dBFS RMS equally loud: `[drive in 3 dB steps][loop
/// width in fifths]`.
pub static DB: [[f32; 6]; 17] = [
    [17.7588, 17.9187, 18.1207, 18.3598, 18.5231, 17.8364],
    [14.7606, 14.8517, 14.9352, 14.9507, 14.6636, 13.2238],
    [11.7642, 11.7721, 11.7177, 11.4925, 10.7863, 8.7941],
    [8.7714, 8.6868, 8.4863, 8.0255, 6.9607, 4.5742],
    [5.7856, 5.6086, 5.2694, 4.6020, 3.2583, 0.6053],
    [2.8135, 2.5507, 2.0892, 1.2534, -0.2952, -3.1221],
    [-0.1321, -0.4753, -1.0455, -2.0209, -3.7249, -6.6712],
    [-3.0283, -3.4473, -4.1142, -5.2053, -7.0271, -10.0534],
    [-5.8384, -6.3323, -7.0908, -8.2855, -10.2062, -13.2944],
    [-8.5116, -9.0810, -9.9277, -11.2175, -13.2238, -16.3621],
    [-10.9972, -11.6423, -12.5742, -13.9518, -16.0339, -19.2148],
    [-13.2624, -13.9806, -14.9916, -16.4472, -18.5940, -21.8095],
    [-15.2953, -16.0840, -17.1688, -18.6951, -20.8990, -24.1449],
    [-17.0902, -17.9475, -19.1023, -20.6943, -22.9507, -26.2257],
    [-18.6452, -19.5688, -20.7900, -22.4429, -24.7479, -28.0512],
    [-19.9702, -20.9575, -22.2410, -23.9503, -26.3001, -29.6305],
    [-21.0907, -22.1385, -23.4802, -25.2418, -27.6336, -30.9911],
];

#[cfg(test)]
mod tests {
    use super::{DB, LOWEST};
    use ct_dsp::filter::Biquad;
    use ct_dsp::meter::k_weighting;
    use ct_dsp::shape::Hysteresis;
    use ct_dsp::util::Noise;

    fn measure() -> [[f32; 6]; 17] {
        let mut n = Noise::new(5);
        n.prepare(48_000.0);
        let mut x: Vec<f32> = (0..4000).map(|i| (n.pink() + n.brown()) * (-((i % 2000) as f32) / 700.0).exp()).collect();
        let r = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        x.iter_mut().for_each(|v| *v *= 0.05 / r);
        // K-weighted, so that it is loudness which stays put.
        let loud = |f: &mut dyn FnMut(f32) -> f32| -> f32 {
            let mut k = k_weighting(48_000.0).map(|c| {
                let mut b = Biquad::new();
                b.set(c);
                b
            });
            x.iter()
                .map(|&v| {
                    let y = k[0].tick(f(v));
                    k[1].tick(y).powi(2)
                })
                .sum()
        };
        let dry = loud(&mut |v| v);
        std::array::from_fn(|d| {
            std::array::from_fn(|w| {
                let mut h = Hysteresis::new();
                h.set(0.0, w as f32 * 0.2);
                let g = 10f32.powf((LOWEST + 3.0 * d as f32) / 20.0);
                let wet = loud(&mut |v| h.tick(v * g));
                10.0 * (dry / wet).log10()
            })
        })
    }

    #[test]
    fn table_is_up_to_date() {
        let now = measure();
        let worst = now.iter().flatten().zip(DB.iter().flatten()).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("table against a new measurement: worst {worst:.3} dB");
        if worst > 0.05 {
            panic!("the sound has changed: put this in place of the table\n{now:.4?}");
        }
    }
}
