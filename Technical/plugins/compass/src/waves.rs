//! Sixteen single-cycle waves, and the sets that put four of them on the map.

use ct_dsp::osc::Wavetable;
use ct_dsp::util::Rng;
use ct_dsp::Complex;
use std::sync::OnceLock;

/// Choices for one corner. The first leaves the corner to the chosen set.
pub const CHOICES: &[&str] = &[
    "From set", "Sine", "Triangle", "Saw", "Square", "Pulse", "Soft saw", "Drawbars", "Flute", "Ooh", "Aah", "Glass", "Bell", "Strings",
    "Reed", "Wire", "Octaves",
];
pub const WAVES: usize = CHOICES.len() - 1;

const SINE: usize = 0;
const TRI: usize = 1;
const SAW: usize = 2;
const SQUARE: usize = 3;
const PULSE: usize = 4;
const SOFT: usize = 5;
const ORGAN: usize = 6;
const FLUTE: usize = 7;
const OOH: usize = 8;
const AAH: usize = 9;
const GLASS: usize = 10;
const BELL: usize = 11;
const STRINGS: usize = 12;
const REED: usize = 13;
const WIRE: usize = 14;
const OCTAVES: usize = 15;

pub const SETS: &[&str] = &["Dawn", "Analogue", "Choir", "Glasshouse", "Organ loft", "Fifths", "Metal", "Depths", "Bronze", "Broadcast"];
/// Wave and semitones for south-west, south-east, north-west, north-east. South is always the
/// mellow side and north the bright one; west is plain and east is colourful. So the same movement
/// of a finger means the same thing in every set.
const IN_SETS: [[(usize, i32); 4]; 10] = [
    [(SOFT, 0), (OOH, 0), (STRINGS, 0), (GLASS, 12)],
    [(TRI, 0), (SQUARE, 0), (SAW, 0), (PULSE, 0)],
    [(SINE, 0), (OOH, 0), (STRINGS, 0), (AAH, 0)],
    [(SINE, 0), (FLUTE, 0), (GLASS, 0), (BELL, 12)],
    [(FLUTE, 0), (ORGAN, 0), (REED, 0), (OCTAVES, 0)],
    [(TRI, 0), (SOFT, 7), (SAW, 0), (SAW, 7)],
    [(SINE, 0), (BELL, 0), (WIRE, 0), (GLASS, 19)],
    [(SINE, -12), (TRI, 0), (PULSE, -12), (OCTAVES, 0)],
    [(SOFT, 0), (REED, 0), (SAW, 0), (STRINGS, 12)],
    [(SQUARE, 0), (REED, 7), (WIRE, 0), (PULSE, 12)],
];

/// What sounds in corner `k`: wave index and semitones, given the set, the corner's own choice and
/// its extra tuning.
pub fn corner(set: usize, k: usize, choice: usize, tune: f32) -> (usize, f32) {
    let (w, t) = IN_SETS[set.min(IN_SETS.len() - 1)][k];
    if choice == 0 { (w, t as f32 + tune) } else { ((choice - 1).min(WAVES - 1), tune) }
}

/// Resonances of a mouth at a nominal 220 Hz, so that vowels keep their colour as spectra.
fn vowel(h: f32, formants: &[(f32, f32, f32)]) -> f32 {
    let hz = h * 220.0;
    formants.iter().map(|(f, bw, a)| a / (1.0 + ((hz - f) / bw).powi(2))).sum::<f32>() / h.sqrt()
}
fn listed(h: usize, list: &[(usize, f32)]) -> f32 {
    list.iter().find(|p| p.0 == h).map_or(0.0, |p| p.1)
}

fn spectrum(wave: usize) -> Vec<Complex<f32>> {
    let mut rng = Rng::new(0x636F_6D70 + wave as u64);
    let pi = std::f32::consts::PI;
    (1..=1024)
        .map(|i| {
            let h = i as f32;
            let odd = i % 2 == 1;
            let scatter = rng.uniform();
            let (a, turns) = match wave {
                SINE => (if i == 1 { 1.0 } else { 0.0 }, 0.0),
                TRI => (if odd { (if i % 4 == 1 { 1.0 } else { -1.0 }) / (h * h) } else { 0.0 }, 0.0),
                SAW => (1.0 / h, 0.0),
                SQUARE => (if odd { 1.0 / h } else { 0.0 }, 0.0),
                PULSE => ((pi * h * 0.11).sin() / h, 0.25),
                SOFT => (h.powf(-1.5) * (-h / 30.0).exp(), 0.0),
                ORGAN => (listed(i, &[(1, 1.0), (2, 0.85), (3, 0.7), (4, 0.5), (6, 0.35), (8, 0.3)]), 0.0),
                FLUTE => (if odd { h.powf(-1.7) } else { 0.18 * h.powf(-1.7) } * (-h / 12.0).exp(), 0.0),
                OOH => (vowel(h, &[(330.0, 90.0, 1.0), (800.0, 110.0, 0.4), (2500.0, 250.0, 0.04)]), 0.13 * scatter),
                AAH => (vowel(h, &[(700.0, 130.0, 1.0), (1150.0, 140.0, 0.9), (2550.0, 220.0, 0.55), (3400.0, 300.0, 0.3)]), 0.2 * scatter),
                GLASS => (listed(i, &[(1, 1.0), (3, 0.12), (4, 0.5), (9, 0.3), (15, 0.16), (23, 0.09)]), 0.0),
                BELL => (listed(i, &[(1, 0.7), (2, 0.55), (3, 0.6), (5, 0.45), (7, 0.4), (11, 0.35), (16, 0.22), (22, 0.15), (29, 0.1)]), scatter),
                STRINGS => (h.powf(-0.95) * (0.55 + 0.9 * rng.uniform()) * (-h / 90.0).exp(), 0.16 * scatter),
                REED => ((-((h - 4.0) / 2.6).powi(2)).exp() + 0.35 / h + 0.25 * (-((h - 13.0) / 3.0).powi(2)).exp(), 0.08 * scatter),
                WIRE => (h.powf(-0.35) * (0.25 + rng.uniform()) * (-h / 26.0).exp(), scatter),
                OCTAVES => (if i.is_power_of_two() { 0.72f32.powf(h.log2()) } else { 0.0 }, 0.0),
                _ => (0.0, 0.0),
            };
            // The table wants the sine and cosine parts of each harmonic.
            let (s, c) = (std::f32::consts::TAU * turns).sin_cos();
            Complex::new(a * c, a * s)
        })
        .collect()
}

/// A-weighted loudness of a spectrum played at 220 Hz, as an amplitude.
fn loudness(s: &[Complex<f32>]) -> f32 {
    let weight = |hz: f32| {
        let f2 = hz * hz;
        1.259 * 12194f32.powi(2) * f2 * f2 / ((f2 + 424.36) * ((f2 + 11599.3) * (f2 + 544_496.4)).sqrt() * (f2 + 12194f32.powi(2)))
    };
    s.iter().enumerate().take(90).map(|(i, c)| c.norm_sqr() * weight(220.0 * (i + 1) as f32).powi(2)).sum::<f32>().sqrt()
}

/// One table per wave, shared by every instance and by the picture.
pub fn tables() -> &'static [Wavetable] {
    static T: OnceLock<Vec<Wavetable>> = OnceLock::new();
    T.get_or_init(|| {
        (0..WAVES)
            .map(|w| {
                let mut s = spectrum(w);
                // Half way between equal power and equal loudness: a sine must not tower over a
                // bright wave on a small speaker, nor vanish on a big one.
                let power = s.iter().map(|c| c.norm_sqr()).sum::<f32>().sqrt();
                let k = 0.7 / (power * loudness(&s) / 0.31).sqrt();
                s.iter_mut().for_each(|c| *c *= k);
                Wavetable::from_spectra(&[s])
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waves_are_level() {
        for (w, t) in tables().iter().enumerate() {
            let x: Vec<f32> = (0..2048).map(|i| t.sample(0, i as f32 / 2048.0)).collect();
            let (pk, rms) = (x.iter().fold(0.0f32, |a, v| a.max(v.abs())), (x.iter().map(|v| v * v).sum::<f32>() / 2048.0).sqrt());
            println!("load {:<10} peak {pk:.2} rms {rms:.2}", CHOICES[w + 1]);
            assert!(pk < 2.2 && rms > 0.2);
        }
    }
}
