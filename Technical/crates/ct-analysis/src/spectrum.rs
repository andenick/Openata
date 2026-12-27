//! Averaged power spectrum of the whole recording.

use realfft::{RealFftPlanner, num_complex::Complex};
use std::f64::consts::TAU;

/// Nominal third-octave centres.
pub const THIRDS: [f64; 31] = [
    20.0, 25.0, 31.5, 40.0, 50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0, 500.0, 630.0, 800.0, 1000.0, 1250.0,
    1600.0, 2000.0, 2500.0, 3150.0, 4000.0, 5000.0, 6300.0, 8000.0, 10_000.0, 12_500.0, 16_000.0, 20_000.0,
];

pub struct Spectrum {
    /// Mean square per bin, averaged over both channels. All bins add up to the signal's.
    bins: Vec<f64>,
    bin_hz: f64,
    pub low_correlation: Option<f64>,
}

impl Spectrum {
    /// Mean square between two frequencies, splitting the bins at the edges.
    pub fn power(&self, low: f64, high: f64) -> f64 {
        let edge = |hz: f64| (hz / self.bin_hz + 0.5).clamp(0.0, self.bins.len() as f64);
        let (a, b) = (edge(low), edge(high));
        let (first, last) = (a as usize, (b.ceil() as usize).min(self.bins.len()));
        (first..last).map(|i| self.bins[i] * (b.min(i as f64 + 1.0) - a.max(i as f64)).max(0.0)).sum()
    }
    pub fn centroid(&self) -> Option<f64> {
        let (mut num, mut den) = (0.0, 0.0);
        for (i, p) in self.bins.iter().enumerate() {
            let hz = i as f64 * self.bin_hz;
            if (20.0..=20_000.0).contains(&hz) {
                num += hz * p.sqrt();
                den += p.sqrt();
            }
        }
        (den > 0.0).then(|| num / den)
    }
}

/// Hann windows of about a third of a second, three-quarters overlapped, running past both ends so
/// that every sample counts equally and short sounds keep their attack.
pub fn measure(l: &[f32], r: &[f32], fs: f64, go: &dyn Fn() -> bool) -> Option<Spectrum> {
    let n = ((fs / 3.0) as usize).next_power_of_two();
    let hop = n / 4;
    let window: Vec<f64> = (0..n).map(|i| 0.5 - 0.5 * (TAU * i as f64 / n as f64).cos()).collect();
    let fft = RealFftPlanner::<f64>::new().plan_fft_forward(n);
    let mut buf = fft.make_input_vec();
    let mut out: [Vec<Complex<f64>>; 2] = [fft.make_output_vec(), fft.make_output_vec()];
    let mut bins = vec![0.0; n / 2 + 1];
    let low = (120.0 * n as f64 / fs) as usize;
    let (mut ll, mut rr, mut lr) = (0.0, 0.0, 0.0);
    let mut start = hop as isize - n as isize;
    while start < l.len() as isize {
        if !go() {
            return None;
        }
        for (x, out) in [l, r].into_iter().zip(&mut out) {
            for (i, (b, w)) in buf.iter_mut().zip(&window).enumerate() {
                let at = start + i as isize;
                *b = if at >= 0 { x.get(at as usize).map_or(0.0, |&v| v as f64 * w) } else { 0.0 };
            }
            fft.process(&mut buf, out).expect("buffer lengths come from the planner");
        }
        for (b, (x, y)) in bins.iter_mut().zip(out[0].iter().zip(&out[1])) {
            *b += 0.5 * (x.norm_sqr() + y.norm_sqr());
        }
        for (x, y) in out[0][1..=low].iter().zip(&out[1][1..=low]) {
            ll += x.norm_sqr();
            rr += y.norm_sqr();
            lr += (x * y.conj()).re;
        }
        start += hop as isize;
    }
    // Parseval, undoing the summed overlap of the squared window.
    let overlap = window.iter().map(|w| w * w).sum::<f64>() / hop as f64;
    let scale = 1.0 / (n as f64 * overlap * l.len().max(1) as f64);
    let last = bins.len() - 1;
    for (i, b) in bins.iter_mut().enumerate() {
        *b *= if i == 0 || i == last { scale } else { 2.0 * scale };
    }
    let audible = |e: f64| crate::power_db(e * 2.0 * scale).is_some();
    Some(Spectrum {
        bins,
        bin_hz: fs / n as f64,
        low_correlation: (audible(ll) && audible(rr)).then(|| (lr / (ll * rr).sqrt()).clamp(-1.0, 1.0)),
    })
}
