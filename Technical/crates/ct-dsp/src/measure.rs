//! Measurement helpers for tests: signal generators, spectra, distortion, alias floor, tuning.
//!
//! These allocate freely and are meant for tests and offline tools, not the audio thread.

use realfft::RealFftPlanner;
use realfft::num_complex::Complex;
use std::f64::consts::{PI, TAU};

/// `n` samples of a sine with peak amplitude `amp`, starting at phase 0.
pub fn sine(freq: f32, sample_rate: f32, n: usize, amp: f32) -> Vec<f32> {
    let w = TAU * freq as f64 / sample_rate as f64;
    (0..n)
        .map(|i| (amp as f64 * (w * i as f64).sin()) as f32)
        .collect()
}

/// A single 1.0 followed by zeros.
pub fn impulse(n: usize) -> Vec<f32> {
    let mut v = vec![0.0; n];
    if let Some(x) = v.first_mut() {
        *x = 1.0;
    }
    v
}

/// Uniform white noise in ±`amp`.
pub fn white_noise(n: usize, amp: f32, seed: u64) -> Vec<f32> {
    let mut r = crate::util::Rng::new(seed);
    (0..n).map(|_| r.bipolar() * amp).collect()
}

/// Root mean square.
pub fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|&v| v as f64 * v as f64).sum::<f64>() / x.len().max(1) as f64).sqrt() as f32
}

/// Largest absolute sample.
pub fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |a, &v| a.max(v.abs()))
}

/// Linear ratio to dB, floored at -240 dB.
pub fn db(x: f64) -> f64 {
    20.0 * x.abs().max(1e-12).log10()
}

/// True if every sample is finite and no larger than `limit`.
pub fn is_sane(x: &[f32], limit: f32) -> bool {
    x.iter().all(|v| v.is_finite() && v.abs() <= limit)
}

/// Complex amplitude at `freq`, using a Hann window, scaled so a sine of peak `a` gives |X| = `a`.
/// Accurate if other components are at least four bins (`4 * sr / len`) away.
pub fn tone(x: &[f32], freq: f32, sample_rate: f32) -> Complex<f64> {
    let n = x.len() as f64;
    let w = TAU * freq as f64 / sample_rate as f64;
    let (mut acc, mut norm) = (Complex::new(0.0, 0.0), 0.0);
    for (i, &v) in x.iter().enumerate() {
        let win = 0.5 - 0.5 * (TAU * (i as f64 + 0.5) / n).cos();
        acc += Complex::from_polar(v as f64 * win, -w * i as f64);
        norm += win;
    }
    acc * (2.0 / norm.max(1e-30))
}

/// Peak amplitude of the component at `freq` (Goertzel-style single bin, Hann windowed).
pub fn goertzel(x: &[f32], freq: f32, sample_rate: f32) -> f32 {
    tone(x, freq, sample_rate).norm() as f32
}

/// Amplitude spectrum (peak amplitude per bin, bin spacing `sr / len`) with a 7-term
/// Blackman-Harris window whose sidelobes are below -180 dB. The main lobe is ±7 bins wide.
pub fn spectrum(x: &[f32]) -> Vec<f64> {
    const C: [f64; 7] = [
        0.271_051_400_693_424,
        -0.433_297_939_234_485,
        0.218_122_999_543_110,
        -0.065_925_446_388_031,
        0.010_811_742_098_371,
        -0.000_776_584_825_226,
        0.000_013_887_217_350,
    ];
    let n = x.len();
    let mut buf: Vec<f64> = x
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let p = TAU * i as f64 / n as f64;
            v as f64
                * C.iter()
                    .enumerate()
                    .map(|(k, c)| c * (k as f64 * p).cos())
                    .sum::<f64>()
        })
        .collect();
    let fft = RealFftPlanner::<f64>::new().plan_fft_forward(n);
    let mut out = fft.make_output_vec();
    fft.process(&mut buf, &mut out)
        .expect("lengths match by construction");
    out.iter()
        .map(|c| c.norm() * 2.0 / (n as f64 * C[0]))
        .collect()
}

/// Total harmonic distortion as a ratio: RMS sum of harmonics 2..=`harmonics` over the fundamental.
/// Harmonics above Nyquist are ignored.
pub fn thd(x: &[f32], f0: f32, sample_rate: f32, harmonics: usize) -> f32 {
    let fund = goertzel(x, f0, sample_rate) as f64;
    let sum: f64 = (2..=harmonics)
        .map(|h| h as f32 * f0)
        .take_while(|&f| f < sample_rate * 0.499)
        .map(|f| (goertzel(x, f, sample_rate) as f64).powi(2))
        .sum();
    (sum.sqrt() / fund.max(1e-30)) as f32
}

/// Loudest inharmonic component below `max_hz`, in dB relative to the loudest harmonic of `f0`.
///
/// `f0` must be exact. Use at least 32768 samples and an `f0` whose aliases do not land within
/// eight bins of a true harmonic (any irrational-looking frequency will do, not e.g. sr/48).
pub fn alias_floor_db(x: &[f32], f0: f32, sample_rate: f32, max_hz: f32) -> f32 {
    let s = spectrum(x);
    let bin_hz = sample_rate as f64 / x.len() as f64;
    let (mut harm, mut alias) = (1e-30f64, 1e-30f64);
    for (i, &m) in s.iter().enumerate() {
        let f = i as f64 * bin_hz;
        let k = (f / f0 as f64).round();
        let dist = (f - k * f0 as f64).abs() / bin_hz;
        if dist <= 8.0 {
            if k >= 1.0 {
                harm = harm.max(m);
            }
        } else if f <= max_hz as f64 {
            alias = alias.max(m);
        }
    }
    (20.0 * (alias / harm).log10()) as f32
}

/// Steady-state complex gain of a linear processor at `freq`, measured with a sine.
/// `settle` is the number of samples to discard before measuring.
pub fn gain_at(
    freq: f32,
    sample_rate: f32,
    settle: usize,
    mut process: impl FnMut(f32) -> f32,
) -> Complex<f64> {
    let cycles = (sample_rate / freq * 12.0) as usize;
    let n = settle + cycles.max(16384);
    let x = sine(freq, sample_rate, n, 0.5);
    let y: Vec<f32> = x.iter().map(|&v| process(v)).collect();
    tone(&y[settle..], freq, sample_rate) / tone(&x[settle..], freq, sample_rate)
}

/// Complex frequency response of an impulse response at one frequency.
pub fn response(ir: &[f32], freq: f32, sample_rate: f32) -> Complex<f64> {
    let w = TAU * freq as f64 / sample_rate as f64;
    ir.iter()
        .enumerate()
        .map(|(i, &v)| Complex::from_polar(v as f64, -w * i as f64))
        .sum()
}

/// Reverberation time (to -60 dB) from an impulse response: Schroeder backward integration and a
/// least-squares line between -5 and -35 dB (T30, ISO 3382-1).
pub fn rt60(ir: &[f32], sample_rate: f32) -> f32 {
    let mut acc = 0.0f64;
    let mut edc: Vec<f64> = ir
        .iter()
        .rev()
        .map(|&v| {
            acc += v as f64 * v as f64;
            acc
        })
        .collect();
    edc.reverse();
    let total = edc.first().copied().unwrap_or(0.0).max(1e-300);
    let (mut n, mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (i, e) in edc.iter().enumerate() {
        let l = 10.0 * (e / total).max(1e-30).log10();
        if l < -35.0 {
            break;
        }
        if l <= -5.0 {
            let t = i as f64 / sample_rate as f64;
            n += 1.0;
            sx += t;
            sy += l;
            sxx += t * t;
            sxy += t * l;
        }
    }
    let slope = (n * sxy - sx * sy) / (n * sxx - sx * sx);
    (-60.0 / slope) as f32
}

/// [`rt60`] after an octave-wide fourth-order bandpass centred on `freq`.
pub fn rt60_band(ir: &[f32], sample_rate: f32, freq: f32) -> f32 {
    use crate::filter::{Svf, SvfMode};
    let mut bands = [Svf::new(), Svf::new()];
    for b in &mut bands {
        b.prepare(sample_rate);
        b.set(SvfMode::Bandpass, freq, 1.414, 0.0);
    }
    let y: Vec<f32> = ir
        .iter()
        .map(|&v| bands.iter_mut().fold(v, |a, b| b.tick(a)))
        .collect();
    rt60(&y, sample_rate)
}

/// Frequency of the strongest partial within `range` semitones of `near`, by phase advance between
/// two halves of the signal. Error is far below 0.1 cent for a stable tone of half a second.
pub fn partial_hz(x: &[f32], near: f32, range: f32, sample_rate: f32) -> f32 {
    // Coarse: strongest spectral bin in range.
    let mags = spectrum(x);
    let bin_hz = sample_rate as f64 / x.len() as f64;
    let ratio = (range as f64 / 12.0).exp2();
    let lo = (near as f64 / ratio / bin_hz).floor().max(1.0) as usize;
    let hi = ((near as f64 * ratio / bin_hz).ceil() as usize).min(mags.len() - 1);
    let mut best = lo.min(hi);
    for i in lo..=hi {
        if mags[i] > mags[best] {
            best = i;
        }
    }
    let mut f = best as f64 * bin_hz;
    // Refine with increasing hop, so phase unwrapping stays unambiguous.
    let sr = sample_rate as f64;
    let half = x.len() / 2;
    for hop in [half / 8, half / 2, half] {
        let a = tone(&x[..half], f as f32, sample_rate);
        let b = tone(&x[hop..hop + half], f as f32, sample_rate);
        // `tone` measures phase relative to its own start, so subtract the expected advance.
        let expect = TAU * f as f32 as f64 * hop as f64 / sr;
        let mut d = b.arg() - a.arg() - expect % TAU;
        d -= (d / TAU).round() * TAU;
        f = f as f32 as f64 + d * sr / (TAU * hop as f64);
    }
    f as f32
}

/// Difference between two frequencies in cents.
pub fn cents(measured: f32, reference: f32) -> f32 {
    (1200.0 * (measured as f64 / reference as f64).log2()) as f32
}

/// Signal-to-error ratio in dB between a reference and a test signal of equal alignment.
pub fn snr_db(reference: &[f32], test: &[f32]) -> f32 {
    let (mut s, mut e) = (0.0f64, 1e-30f64);
    for (&a, &b) in reference.iter().zip(test) {
        s += a as f64 * a as f64;
        e += (a as f64 - b as f64).powi(2);
    }
    (10.0 * (s / e).log10()) as f32
}

/// Signals every processor should survive: silence, DC, an impulse, denormals, full-scale noise,
/// a full-scale square and a burst followed by silence. Each is `n` samples long.
pub fn torture_signals(n: usize) -> Vec<(&'static str, Vec<f32>)> {
    let mut burst = white_noise(n, 1.0, 7);
    burst[n / 4..].fill(0.0);
    vec![
        ("silence", vec![0.0; n]),
        ("dc", vec![1.0; n]),
        ("impulse", impulse(n)),
        ("denormal", vec![1e-39; n]),
        ("noise", white_noise(n, 1.0, 3)),
        (
            "square",
            (0..n)
                .map(|i| if (i / 50) % 2 == 0 { 1.0 } else { -1.0 })
                .collect(),
        ),
        ("burst", burst),
    ]
}

/// Mean phase delay in samples of a linear response at `freq` (principal value).
pub fn phase_delay(h: Complex<f64>, freq: f32, sample_rate: f32) -> f64 {
    -h.arg() / (2.0 * PI * freq as f64 / sample_rate as f64)
}
