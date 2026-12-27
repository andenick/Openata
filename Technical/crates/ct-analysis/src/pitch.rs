//! One pitch for the whole recording, or none.

use crate::round;
use ct_dsp::pitch::Yin;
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
const HIGHEST_HZ: f32 = 5000.0;
const FRAMES: usize = 48;

/// Looks at up to 48 moments spread over the recording and answers only if most of the loud ones
/// agree.
pub fn estimate(l: &[f32], r: &[f32], sr: f32) -> Option<Pitch> {
    let mut yin = Yin::new();
    yin.prepare(sr, LOWEST_HZ, HIGHEST_HZ);
    let n = yin.latency();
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
    let mut found: Vec<f64> = loud
        .iter()
        .filter_map(|x| {
            yin.reset();
            for &v in *x {
                yin.push(v);
            }
            yin.estimate().filter(|p| p.clarity > 0.88).map(|p| p.hz as f64)
        })
        .collect();
    found.sort_by(f64::total_cmp);
    let hz = *found.get(found.len() / 2)?;
    let agree = found.iter().filter(|f| (**f / hz).log2().abs() < 0.5 / 12.0).count();
    if agree * 10 < loud.len() * 6 {
        return None;
    }
    let key = 69.0 + 12.0 * (hz / 440.0).log2();
    Some(Pitch { hz: round(hz), note: note_name(key.round() as i32), cents: ((key - key.round()) * 100.0).round() + 0.0 })
}
