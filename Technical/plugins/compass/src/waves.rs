//! Sixteen single-cycle waves, the sets that put four of them on the map, and what a mixture of
//! the four has to be scaled by to stay level.

use ct_dsp::Complex;
use ct_dsp::delay::hermite;
use ct_dsp::osc::{Wavetable, WavetableOsc};
use ct_dsp::util::Rng;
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

/// Weight of a frequency in loudness (IEC 61672, curve A), as an amplitude.
fn weight(hz: f32) -> f32 {
    let f2 = hz * hz;
    1.259 * 12194f32.powi(2) * f2 * f2 / ((f2 + 424.36) * ((f2 + 11599.3) * (f2 + 544_496.4)).sqrt() * (f2 + 12194f32.powi(2)))
}
/// A-weighted loudness of a spectrum played at 220 Hz, as an amplitude.
fn loudness(s: &[Complex<f32>]) -> f32 {
    s.iter().enumerate().take(90).map(|(i, c)| c.norm_sqr() * weight(220.0 * (i + 1) as f32).powi(2)).sum::<f32>().sqrt()
}

/// Half-octave steps from 1024 harmonics down to one.
const LEVELS: usize = 21;
/// Harmonics that count when two waves are compared.
const HEARD: usize = 64;

/// One wave at every bandwidth, laid out so that four neighbours are read at once.
pub struct Wave {
    levels: Vec<Level>,
    spectrum: [Complex<f32>; HEARD],
}
struct Level {
    /// A phase in 32 bits shifted by this gives the place in the table.
    shift: u32,
    /// One sample before the cycle and two after it.
    data: Vec<f32>,
}
impl Wave {
    fn new(s: &[Complex<f32>]) -> Self {
        let table = Wavetable::from_spectra(&[s.to_vec()]);
        // Read every bandwidth of the shared table on its own grid, which copies it exactly.
        let mut o = WavetableOsc::new();
        o.prepare(1.0);
        let levels = (0..LEVELS)
            .map(|l| {
                o.set_freq(((l as f32 - 0.75) * 0.5).exp2() / (2048.0 * 1.001));
                let h = o.harmonics(&table);
                let size = (5 * h).max((32 * h).min(2048)).next_power_of_two();
                let mut read = |i: usize| {
                    o.reset();
                    o.tick_pm(&table, (i % size) as f32 / size as f32)
                };
                Level { shift: 32 - size.trailing_zeros(), data: (0..size + 3).map(|i| read(i + size - 1)).collect() }
            })
            .collect();
        Self { levels, spectrum: std::array::from_fn(|h| s[h]) }
    }
    /// Adds this wave to `out`, starting at `phase` and moving by `inc`, both in 2^-32 turns, while
    /// its gain goes from `from` to `to`.
    #[inline]
    pub fn add(&self, level: usize, mut phase: u32, inc: u32, (from, to): (f32, f32), out: &mut [f32]) {
        let l = &self.levels[level.min(LEVELS - 1)];
        let (data, up) = (&l.data[..], 32 - l.shift);
        let (mut g, step) = (from, (to - from) / out.len() as f32);
        for o in out {
            let i = (phase >> l.shift) as usize;
            let t = (phase << up) as f32 * (1.0 / 4_294_967_296.0);
            let s = &data[i..i + 4];
            g += step;
            *o += g * hermite(s[0], s[1], s[2], s[3], t);
            phase = phase.wrapping_add(inc);
        }
    }
    /// The whole wave at `phase` in turns, for drawing.
    pub fn sample(&self, phase: f32) -> f32 {
        let l = &self.levels[0];
        let x = phase.fract() * (l.data.len() - 3) as f32;
        let (i, t) = (x as usize, x.fract());
        l.data[i + 1] + t * (l.data[i + 2] - l.data[i + 1])
    }
}
/// The brightest level whose top harmonic stays below half the sample rate, for a phase that moves
/// by `inc` 2^-32 turns per sample.
pub fn level_for(inc: u32) -> usize {
    let x = 2.0 * (inc as f32 * (2048.0 * 1.001 / 4_294_967_296.0)).max(1e-6).log2();
    x.ceil().clamp(0.0, (LEVELS - 1) as f32) as usize
}

/// One table per wave, shared by every instance and by the picture.
pub fn tables() -> &'static [Wave] {
    static T: OnceLock<Vec<Wave>> = OnceLock::new();
    T.get_or_init(|| {
        (0..WAVES)
            .map(|w| {
                let mut s = spectrum(w);
                // Half way between equal power and equal loudness: a sine must not tower over a
                // bright wave on a small speaker, nor vanish on a big one.
                let power = s.iter().map(|c| c.norm_sqr()).sum::<f32>().sqrt();
                let k = 0.7 / (power * loudness(&s) / 0.31).sqrt();
                s.iter_mut().for_each(|c| *c *= k);
                Wave::new(&s)
            })
            .collect()
    })
}

/// Keeps every place on the map as loud as the corners around it.
///
/// The four waves start together and stay together, so their harmonics add as amplitudes where
/// they agree in phase and cancel where they do not. How much is known from their spectra: it is
/// summed here once for every pair, as power and as loudness, whenever a corner changes.
#[derive(Clone, Copy)]
pub struct Blend {
    corner: [(usize, f32); 4],
    power: [[f32; 4]; 4],
    loud: [[f32; 4]; 4],
    /// Level of each corner alone.
    own: [f32; 4],
}
impl Blend {
    pub fn new(corner: [(usize, f32); 4]) -> Self {
        let mut b = Self { corner, power: [[0.0; 4]; 4], loud: [[0.0; 4]; 4], own: [1.0; 4] };
        for i in 0..4 {
            for j in i..4 {
                let (low, high) = if corner[i].1 <= corner[j].1 { (corner[i], corner[j]) } else { (corner[j], corner[i]) };
                // Only octaves share harmonics exactly; every other interval beats and adds as power.
                let apart = (high.1 - low.1) / 12.0;
                if apart.fract() != 0.0 || apart > 6.0 {
                    continue;
                }
                let step = 1usize << apart as usize;
                let (a, c) = (&tables()[low.0].spectrum, &tables()[high.0].spectrum);
                let base = 220.0 * 2f32.powf(low.1 / 12.0);
                let (mut p, mut q) = (0.0, 0.0);
                for h in 0..HEARD / step {
                    let both = c[h].re * a[(h + 1) * step - 1].re + c[h].im * a[(h + 1) * step - 1].im;
                    p += both;
                    q += both * weight(base * ((h + 1) * step) as f32).powi(2);
                }
                (b.power[i][j], b.power[j][i], b.loud[i][j], b.loud[j][i]) = (p, p, q, q);
            }
        }
        b.own = std::array::from_fn(|k| (b.power[k][k] * b.loud[k][k]).max(1e-9).powf(0.25));
        b
    }
    pub fn is_for(&self, corner: &[(usize, f32); 4]) -> bool {
        self.corner == *corner
    }
    /// Shares of the four corners (SW, SE, NW, NE) at a place on the map.
    pub fn shares(&self, x: f32, y: f32) -> [f32; 4] {
        let w = [(1.0 - x) * (1.0 - y), x * (1.0 - y), (1.0 - x) * y, x * y];
        let sum = |m: &[[f32; 4]; 4]| (0..4).map(|i| w[i] * (0..4).map(|j| w[j] * m[i][j]).sum::<f32>()).sum::<f32>().max(1e-9);
        let want: f32 = (0..4).map(|k| w[k] * self.own[k]).sum();
        // Waves that cancel are not lifted by more than 6 dB.
        let k = (want / (sum(&self.power) * sum(&self.loud)).sqrt().sqrt()).min(2.0);
        w.map(|v| v * k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waves_are_level() {
        for (w, t) in tables().iter().enumerate() {
            let x: Vec<f32> = (0..2048).map(|i| t.sample(i as f32 / 2048.0)).collect();
            let (pk, rms) = (x.iter().fold(0.0f32, |a, v| a.max(v.abs())), (x.iter().map(|v| v * v).sum::<f32>() / 2048.0).sqrt());
            println!("load {:<10} peak {pk:.2} rms {rms:.2}", CHOICES[w + 1]);
            assert!(pk < 2.2 && rms > 0.2);
        }
    }
}
