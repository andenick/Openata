//! One pitch for the whole recording, or none. After McLeod and Wyvill, "A smarter way to find
//! pitch" (ICMC 2005).

use crate::round;
use realfft::RealFftPlanner;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pitch {
    pub hz: f64,
    /// Nearest note, with C3 as middle C, as Ableton Live names it.
    pub note: String,
    /// Distance from that note.
    pub cents: f64,
}

/// MIDI key to name, with key 60 as C3.
pub fn note_name(key: i32) -> String {
    const N: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    format!("{}{}", N[key.rem_euclid(12) as usize], key.div_euclid(12) - 2)
}

const LOWEST_HZ: f32 = 27.0;
const FRAMES: usize = 48;

/// Looks at up to 48 moments spread over the recording and answers only if most of the loud ones
/// agree.
pub fn estimate(l: &[f32], r: &[f32], sr: f32) -> Option<Pitch> {
    let n = 2 * (sr / LOWEST_HZ) as usize;
    let room = l.len().checked_sub(n)?;
    let stride = (room / FRAMES).max(n / 4);
    let energy = |x: &[f32]| x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>();
    let frames: Vec<(f64, &[f32])> = (0..=room / stride)
        .map(|k| {
            // The louder channel, because a mono sum could cancel.
            let at = k * stride..k * stride + n;
            let (a, b) = (&l[at.clone()], &r[at]);
            let (ea, eb) = (energy(a), energy(b));
            if ea >= eb { (ea, a) } else { (eb, b) }
        })
        .collect();
    let top = frames.iter().map(|f| f.0).fold(0.0, f64::max);
    let loud: Vec<&[f32]> = frames.iter().filter(|f| f.0 > top * 0.03).map(|f| f.1).collect();
    let mut found: Vec<f64> = loud.iter().filter_map(|x| repeat(x)).map(|lag| sr as f64 / lag).collect();
    found.sort_by(f64::total_cmp);
    let hz = *found.get(found.len() / 2)?;
    let agree = found.iter().filter(|f| (**f / hz).log2().abs() < 0.5 / 12.0).count();
    if agree * 10 < loud.len() * 6 {
        return None;
    }
    let key = 69.0 + 12.0 * (hz / 440.0).log2();
    Some(Pitch { hz: round(hz), note: note_name(key.round() as i32), cents: ((key - key.round()) * 100.0).round() + 0.0 })
}

/// The shortest lag at which the frame clearly repeats itself, up to half its length.
fn repeat(x: &[f32]) -> Option<f64> {
    let lags = x.len() / 2;
    let size = (x.len() + lags).next_power_of_two();
    let mut planner = RealFftPlanner::<f64>::new();
    let (forward, inverse) = (planner.plan_fft_forward(size), planner.plan_fft_inverse(size));
    let mut buf: Vec<f64> = x.iter().map(|v| *v as f64).collect();
    buf.resize(size, 0.0);
    let mut spec = forward.make_output_vec();
    forward.process(&mut buf, &mut spec).ok()?;
    for c in &mut spec {
        *c = (c.norm_sqr() / size as f64).into();
    }
    inverse.process(&mut spec, &mut buf).ok()?;
    // Normalised square difference: 1 where the signal repeats exactly after `lag` samples.
    let mut energy = 2.0 * buf[0];
    let likeness: Vec<f64> = (0..=lags)
        .map(|lag| {
            if lag > 0 {
                energy -= (x[lag - 1] as f64).powi(2) + (x[x.len() - lag] as f64).powi(2);
            }
            2.0 * buf[lag] / energy.max(1e-12)
        })
        .collect();
    let start = likeness.iter().position(|v| *v < 0.0)?.max(1);
    let peak = |i: usize| likeness[i] > 0.0 && likeness[i] >= likeness[i - 1] && likeness[i] > likeness[i + 1];
    let peaks: Vec<usize> = (start..lags).filter(|&i| peak(i)).collect();
    let best = peaks.iter().map(|&i| likeness[i]).fold(0.0, f64::max);
    if best < 0.9 {
        return None;
    }
    let i = *peaks.iter().find(|&&i| likeness[i] >= 0.93 * best)?;
    let (a, b, c) = (likeness[i - 1], likeness[i], likeness[i + 1]);
    Some(i as f64 + 0.5 * (a - c) / (a - 2.0 * b + c))
}
