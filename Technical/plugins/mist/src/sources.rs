//! The recordings that Mist plays grains from, made here at load time and shared by all instances.
//!
//! Each source is a list of partials whose strengths change along the recording. A recording is an
//! inverse FFT of those partials, each spread over a few neighbouring bins with random phase, which
//! turns a static spectrum into something like an ensemble (the "PADsynth" idea of N. O. Nasca,
//! 2005, public domain). Written from the description, no code taken.

use ct_dsp::filter::VOWELS;
use ct_dsp::util::Rng;
use realfft::{RealFftPlanner, num_complex::Complex};
use std::sync::OnceLock;

/// Samples per recording: 2.7 seconds.
pub const LEN: usize = 1 << 17;
pub const RATE: f32 = 48_000.0;
const BIN: f32 = RATE / LEN as f32;
/// One recording per octave from C0 (24) up, so that nothing is transposed far enough to alias.
pub const ROOTS: usize = 8;
const FRAMES: usize = 5;
pub const NAMES: &[&str] = &["Strings", "Choir", "Glass", "Reeds", "Bells", "Air"];
/// What the start, middle and end of each recording sound like.
pub const WORDS: [[&str; 3]; 6] = [
    ["soft bow", "full", "at the bridge"],
    ["oo", "ah", "ee"],
    ["pure", "singing", "frosted"],
    ["hollow", "warm", "open"],
    ["felt", "wood", "metal"],
    ["wind", "breath", "whistle"],
];
const GLASS: [f32; 9] = [1.0, 2.0, 3.0, 4.01, 5.43, 6.80, 8.21, 10.9, 13.3];
const BELLS: [f32; 11] = [1.0, 0.5, 2.0, 2.51, 3.0, 4.01, 5.33, 6.9, 8.7, 10.8, 13.4];
/// Partials worth drawing.
pub const DRAWN: usize = 28;

fn bump(f: f32, at: f32, octaves: f32) -> f32 {
    let d = (f / at).log2() / octaves;
    (-d * d).exp()
}
fn mix3(a: f32, b: f32, c: f32, p: f32) -> f32 {
    if p < 0.5 { a + (b - a) * 2.0 * p } else { b + (c - b) * (2.0 * p - 1.0) }
}
/// Resonance of the throat at `f`, moving from "oo" through "ah" to "ee".
fn vowel(f: f32, p: f32) -> f32 {
    let (u, a, i) = (&VOWELS[8], &VOWELS[4], &VOWELS[0]);
    let mut sum = 0.012;
    for k in 0..3 {
        let hz = mix3(u.freq[k], a.freq[k], i.freq[k], p) * 1.08;
        let db = mix3(u.level_db[k], a.level_db[k], i.level_db[k], p) * 0.6;
        let bw = 70.0 + 0.05 * hz;
        sum += 10f32.powf(db / 20.0) / (1.0 + ((f - hz) / bw).powi(2));
    }
    // The singer's ring, a cluster near 3 kHz.
    sum + 0.09 * bump(f, 3100.0, 0.3)
}

/// Frequency ratio, strength and width in cents of partial `k` (from 0) at place `p` in 0..=1.
pub fn partial(src: usize, k: usize, f0: f32, p: f32) -> Option<(f32, f32, f32)> {
    let n = (k + 1) as f32;
    let f = f0 * n;
    let table = |t: &[f32]| t.get(k).copied();
    Some(match src {
        0 => {
            let body = 0.6 + 0.8 * bump(f, 420.0, 0.45) + (0.5 + p) * bump(f, 2600.0, 0.6);
            // Bowing at the bridge starves the lowest partial and feeds the high ones.
            let thin = 1.0 - 0.6 * (p - 0.5).max(0.0) * 2.0 / n;
            (n, n.powf(-(1.2 - 0.6 * p)) * body * thin, 15.0)
        }
        1 => (n, n.powf(-0.7) * vowel(f, p), 17.0),
        2 => {
            let r = table(&GLASS)?;
            let slope = 1.8 - 1.45 * p;
            (r, (-slope * k as f32).exp() * if k > 3 { 1.6 } else { 1.0 }, 3.0 + 1.5 * k as f32)
        }
        3 => {
            let even = if k % 2 == 1 { 0.08 + 0.92 * p } else { 1.0 };
            (n, n.powf(-(1.3 - 0.6 * p)) * even * (0.6 + bump(f, 1100.0, 0.7)), 5.0)
        }
        4 => {
            let r = table(&BELLS)?;
            let order = if k == 1 { 1.2 } else { k as f32 };
            (r, (-order * (1.25 - 1.0 * p)).exp(), 2.5 + 0.8 * k as f32)
        }
        _ => {
            if k > 11 {
                return None;
            }
            (n, n.powf(-(1.5 - 0.3 * p)) * (0.7 + bump(f, 1500.0, 0.8)), 160.0 - 135.0 * p)
        }
    })
}
/// Strength of the breath or bow noise per bin.
fn noise(src: usize, f: f32, p: f32) -> f32 {
    match src {
        0 => 0.0010 * (0.2 + p) * bump(f, 3500.0, 1.2),
        1 => 0.0016 * vowel(f, p) * bump(f, 2500.0, 2.0),
        5 => 0.0060 * (1.0 - 0.75 * p) * bump(f, 1200.0, 1.6),
        _ => 0.0,
    }
}

/// Samples between entries of a phase track.
const STEP: usize = 512;

struct Recording {
    wave: Vec<f32>,
    /// Phase of the fundamental against a steady tone, in turns, every [`STEP`] samples.
    phase: Vec<f32>,
}
pub struct Bank {
    data: Vec<Recording>,
    /// Exact fundamental of each octave's recording.
    pub root: [f32; ROOTS],
}
impl Bank {
    pub fn recording(&self, src: usize, root: usize) -> &[f32] {
        &self.data[src * ROOTS + root].wave
    }
    /// Phase of the fundamental at `pos`, in turns.
    pub fn phase(&self, src: usize, root: usize, pos: f64) -> f32 {
        let track = &self.data[src * ROOTS + root].phase;
        let i = (pos / STEP as f64).clamp(0.0, (track.len() - 1) as f64) as usize;
        (pos * (self.root[root] / RATE) as f64).fract() as f32 + track[i]
    }
    /// The recording to use for a pitch, and the speed that plays it in tune.
    pub fn pick(&self, hz: f32) -> (usize, f32) {
        let i = ((hz / self.root[0]).log2() + 0.5).floor().clamp(0.0, (ROOTS - 1) as f32) as usize;
        (i, hz / self.root[i])
    }
}

pub fn bank() -> &'static Bank {
    static BANK: OnceLock<Bank> = OnceLock::new();
    BANK.get_or_init(|| {
        // Fundamentals sit exactly on a bin, so a pure partial is perfectly steady.
        let root = std::array::from_fn(|i| (16.3516 * 2f32.powi(i as i32 + 1) / BIN).round() * BIN);
        // One thread per source: a quarter of a second at load instead of one.
        let data = std::thread::scope(|s| {
            let jobs: Vec<_> = (0..NAMES.len())
                .map(|src| {
                    let root: &[f32; ROOTS] = &root;
                    s.spawn(move || root.iter().enumerate().map(|(i, f0)| record(src, *f0, (src * 16 + i) as u64 + 1)).collect::<Vec<_>>())
                })
                .collect();
            jobs.into_iter().flat_map(|j| j.join().expect("recording made")).collect()
        });
        Bank { data, root }
    })
}

fn record(src: usize, f0: f32, seed: u64) -> Recording {
    let mut rng = Rng::new(seed);
    let top = LEN / 2 + 1;
    let turn: Vec<Complex<f32>> = (0..top).map(|_| Complex::from_polar(1.0, std::f32::consts::TAU * rng.uniform())).collect();
    let fft = RealFftPlanner::<f32>::new().plan_fft_inverse(LEN);
    let (mut spec, mut wave) = (fft.make_input_vec(), fft.make_output_vec());
    let mut scratch = fft.make_scratch_vec();
    let mut out = vec![0.0f32; LEN];
    let part = LEN / (FRAMES - 1);
    let last = (16_000.0 / BIN) as usize;
    let mut amp = vec![0.0f32; top];
    for frame in 0..FRAMES {
        let p = frame as f32 / (FRAMES - 1) as f32;
        amp.fill(0.0);
        for k in 0..512 {
            let Some((ratio, a, cents)) = partial(src, k, f0, p) else { break };
            let f = f0 * ratio;
            if f > 16_000.0 {
                break;
            }
            let (at, sigma) = (f / BIN, f * cents * 0.000_289 / BIN);
            if sigma < 0.4 {
                amp[at.round() as usize] += a;
                continue;
            }
            let reach = (3.0 * sigma).ceil() as usize;
            // Energy, not height, stays the same however wide the partial is.
            let g = a / (sigma * 1.772).sqrt();
            for b in (at as usize).saturating_sub(reach)..=(at as usize + reach).min(last) {
                let d = (b as f32 - at) / sigma;
                amp[b] += g * (-0.5 * d * d).exp();
            }
        }
        for (b, a) in amp.iter_mut().enumerate().take(last).skip(1) {
            *a += noise(src, b as f32 * BIN, p);
        }
        // Equal loudness along the recording, by a rough ear curve.
        let ear = |f: f32| (f * f / (f * f + 150.0 * 150.0)) * (1.0 + 1.5 * f * f / (f * f + 2_000.0 * 2_000.0));
        let power: f32 = amp.iter().enumerate().map(|(b, a)| a * a * ear(b as f32 * BIN)).sum();
        let g = 0.25 / power.max(1e-12).sqrt();
        for (s, (a, t)) in spec.iter_mut().zip(amp.iter().zip(&turn)) {
            *s = t * (a * g);
        }
        spec[0] = Complex::default();
        spec[top - 1] = Complex::default();
        fft.process_with_scratch(&mut spec, &mut wave, &mut scratch).expect("sizes match");
        // Neighbouring frames share their phases, so this cross-fade moves each partial in a straight line.
        let mid = frame * part;
        for (i, o) in out.iter_mut().enumerate().take((mid + part).min(LEN)).skip(mid.saturating_sub(part)) {
            *o += wave[i] * (1.0 - (i as f32 - mid as f32).abs() / part as f32);
        }
    }
    even_out(&mut out);
    let phase = track(&out, f0);
    Recording { wave: out, phase }
}

/// Follows the phase of the fundamental, so that grains can be started in step with each other.
fn track(x: &[f32], f0: f32) -> Vec<f32> {
    let turn = (f0 / RATE) as f64;
    // Short sums against a sine and a cosine, then smoothed over 9 of them (about 0.1 s).
    let sums: Vec<Complex<f32>> = x
        .chunks(STEP)
        .enumerate()
        .map(|(b, c)| {
            let mut at = Complex::from_polar(1.0f64, -std::f64::consts::TAU * (turn * (b * STEP) as f64).fract());
            let by = Complex::from_polar(1.0f64, -std::f64::consts::TAU * turn);
            let mut sum = Complex::<f64>::default();
            for v in c {
                sum += at * *v as f64;
                at *= by;
            }
            Complex::new(sum.re as f32, sum.im as f32)
        })
        .collect();
    (0..sums.len())
        .map(|i| {
            let s: Complex<f32> = sums[i.saturating_sub(4)..(i + 5).min(sums.len())].iter().sum();
            // Against a sine, hence the quarter turn.
            s.arg() / std::f32::consts::TAU + 0.25
        })
        .collect()
}

/// Partials of an ensemble beat against each other, so the level swells and dips by chance. Dividing
/// by the loudness over a quarter of a second keeps the inner movement and makes every place equally
/// loud, whichever note is played.
fn even_out(x: &mut [f32]) {
    let k = 1.0 - (-std::f32::consts::TAU * 150.0 / RATE).exp();
    let mut low = 0.0;
    let power: Vec<f32> = x
        .chunks(STEP)
        .map(|c| {
            c.iter()
                .map(|v| {
                    low += (v - low) * k;
                    (v - 0.8 * low).powi(2)
                })
                .sum::<f32>()
                / STEP as f32
        })
        .collect();
    let gain: Vec<f32> = (0..=power.len())
        .map(|i| {
            let near = &power[i.saturating_sub(12)..(i + 12).min(power.len())];
            0.18 / (near.iter().sum::<f32>() / near.len() as f32).max(1e-9).sqrt()
        })
        .collect();
    for (i, v) in x.iter_mut().enumerate() {
        let (a, t) = (i / STEP, (i % STEP) as f32 / STEP as f32);
        *v *= gain[a] + (gain[a + 1] - gain[a]) * t;
    }
}
