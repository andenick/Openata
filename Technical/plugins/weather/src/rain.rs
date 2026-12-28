//! Rain: single events at random times, each a small body that is struck and rings. Water follows
//! the bubble model of K. van den Doel, "Physically based models for liquid sounds" (ACM TAP, 2005):
//! a decaying sine whose pitch rises. Other surfaces are two or three modes with a tap of noise.

use ct_dsp::util::{Rng, sin_turns};

pub const DROPS: usize = 96;
/// The most that all rain together may reach at its peaks, before Level.
const ROOM: f32 = 1.6;
const MODES: usize = 3;
pub const SURFACES: &[&str] = &["Water", "Glass", "Tin", "Wood", "Leaves", "Embers"];

struct Surface {
    ratio: [f32; MODES],
    level: [f32; MODES],
    /// Share of Ring that each mode gets.
    ring: [f32; MODES],
    /// Semitones the pitch rises while it rings.
    rise: f32,
    noise: f32,
    noise_ms: f32,
    /// Low-pass of the noise.
    noise_hz: f32,
}
const SURFACE: [Surface; 6] = [
    Surface { ratio: [1.0, 2.0, 3.0], level: [1.0, 0.10, 0.0], ring: [0.7, 0.3, 0.1], rise: 2.2, noise: 0.10, noise_ms: 1.0, noise_hz: 7_000.0 },
    Surface { ratio: [1.0, 2.32, 4.25], level: [1.0, 0.45, 0.25], ring: [1.0, 0.6, 0.35], rise: 0.0, noise: 0.10, noise_ms: 0.8, noise_hz: 12_000.0 },
    Surface { ratio: [1.0, 2.756, 5.404], level: [0.8, 0.7, 0.5], ring: [0.5, 0.35, 0.25], rise: 0.0, noise: 0.35, noise_ms: 2.5, noise_hz: 9_000.0 },
    Surface { ratio: [1.0, 3.93, 9.2], level: [1.0, 0.30, 0.10], ring: [0.35, 0.12, 0.06], rise: 0.0, noise: 0.25, noise_ms: 2.0, noise_hz: 3_500.0 },
    Surface { ratio: [1.0, 1.9, 3.1], level: [0.5, 0.25, 0.0], ring: [0.10, 0.06, 0.05], rise: 0.0, noise: 0.9, noise_ms: 6.0, noise_hz: 5_000.0 },
    Surface { ratio: [1.0, 2.2, 4.7], level: [0.18, 0.12, 0.0], ring: [0.05, 0.03, 0.02], rise: 0.0, noise: 1.3, noise_ms: 1.6, noise_hz: 11_000.0 },
];
/// Longest any mode of `surface` rings, against Ring.
pub fn longest(surface: usize) -> f32 {
    SURFACE[surface % 6].ring[0]
}

#[derive(Clone, Copy, Default)]
struct Mode {
    re: f32,
    im: f32,
    c: f32,
    s: f32,
    ratio: f32,
    /// Decay per sample.
    pole: f32,
}
#[derive(Clone, Copy, Default)]
pub struct Drop {
    pub on: bool,
    pub voice: u8,
    /// Which note of that voice it fell for. Bends of later notes leave it alone.
    pub serial: u32,
    /// Pitch without bend, and the bend of its note.
    pub hz: f32,
    pub bend: f32,
    /// Loudness now and at the start, 1 being a full one.
    pub level: f32,
    pub peak: f32,
    pub pan: f32,
    mode: [Mode; MODES],
    rise: f32,
    rise_by: f32,
    noise: f32,
    noise_pole: f32,
    noise_lp: f32,
    noise_k: f32,
    left: f32,
    right: f32,
}

pub struct Fall {
    pub surface: usize,
    pub hz: f32,
    /// How hard, 0..=1. Changes level and brightness.
    pub force: f32,
    /// Seconds.
    pub ring: f32,
    pub bright: f32,
    pub pan: f32,
    pub voice: usize,
    pub serial: u32,
}

pub struct Rain {
    pub drops: [Drop; DROPS],
    rng: Rng,
}
impl Rain {
    pub fn new() -> Self {
        Self { drops: [Drop::default(); DROPS], rng: Rng::new(0x7261_696e) }
    }
    pub fn fall(&mut self, f: &Fall, sr: f32) {
        // When all are in use, the quietest gives way. It is far below the new one by then.
        let slot = self.drops.iter().position(|d| !d.on).unwrap_or_else(|| {
            let mut quiet = 0;
            for (i, d) in self.drops.iter().enumerate() {
                if d.level < self.drops[quiet].level {
                    quiet = i;
                }
            }
            quiet
        });
        let s = &SURFACE[f.surface % 6];
        // High drops ring shorter, as small things do.
        let ring = f.ring * (440.0 / f.hz.max(60.0)).powf(0.35);
        let snap = (0.25 + 0.9 * f.bright) * (0.4 + 0.9 * f.force);
        let mode = std::array::from_fn(|k| {
            let hz = f.hz * s.ratio[k];
            let clear = ((0.45 * sr - hz) / (0.05 * sr)).clamp(0.0, 1.0);
            let t60 = (ring * s.ring[k]).max(0.012);
            Mode {
                re: f.force * s.level[k] * clear * if k == 0 { 1.0 } else { snap },
                im: 0.0,
                c: 1.0,
                s: 0.0,
                ratio: s.ratio[k],
                pole: (-6.91 / (t60 * sr)).exp(),
            }
        });
        let a = 0.125 + 0.125 * f.pan;
        let noise = f.force * s.noise * snap;
        // Drops fall at random, so many can land together. In a downpour each one steps back as far
        // as the ones that still ring ask for; a shower is hardly touched.
        let peak = mode.iter().map(|m: &Mode| m.re).sum::<f32>() + noise;
        let ringing: f32 = self.drops.iter().filter(|d| d.on).map(|d| d.level * d.level).sum();
        let fit = crate::fit(peak * peak + 6.0 * ringing, ROOM);
        let mode = mode.map(|m| Mode { re: m.re * fit, ..m });
        let force = f.force * fit;
        self.drops[slot] = Drop {
            on: true,
            voice: f.voice as u8,
            serial: f.serial,
            hz: f.hz,
            bend: 1.0,
            level: force,
            peak: force,
            pan: f.pan,
            mode,
            rise: 0.0,
            rise_by: s.rise / (0.5 * (ring * s.ring[0]).max(0.012)),
            noise: noise * fit,
            noise_pole: (-1.0 / (s.noise_ms * 0.001 * sr)).exp(),
            noise_lp: 0.0,
            noise_k: 1.0 - (-std::f32::consts::TAU * (s.noise_hz * (0.35 + 0.9 * f.bright)).min(0.4 * sr) / sr).exp(),
            left: sin_turns(0.25 - a),
            right: sin_turns(a),
        };
    }
    /// `bend` gives the pitch ratio of a voice, if it still plays the note a drop fell for.
    pub fn render(&mut self, sr: f32, bend: impl Fn(u8, u32) -> Option<f32>, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let dt = n as f32 / sr;
        for d in self.drops.iter_mut().filter(|d| d.on) {
            // The rise slows down as it goes, so a long ring settles near its note.
            d.rise += d.rise_by * dt;
            let up = SURFACE[0].rise * d.rise / (SURFACE[0].rise + d.rise);
            d.bend = bend(d.voice, d.serial).unwrap_or(d.bend);
            let hz = d.hz * d.bend * (up / 12.0).exp2();
            let mut size = d.noise.abs();
            let mut run = 0;
            for (k, m) in d.mode.iter_mut().enumerate() {
                let turns = (hz * m.ratio / sr).min(0.45);
                (m.c, m.s) = (m.pole * sin_turns(turns + 0.25), m.pole * sin_turns(turns));
                let a = (m.re * m.re + m.im * m.im).sqrt();
                size = size.max(a);
                if a > 1e-5 {
                    run = k + 1;
                }
            }
            d.level = size;
            if size < 3e-5 {
                d.on = false;
                continue;
            }
            let noisy = d.noise > 1e-5;
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                let mut y = 0.0;
                for m in &mut d.mode[..run] {
                    let (a, b) = (m.re * m.c - m.im * m.s, m.re * m.s + m.im * m.c);
                    (m.re, m.im) = (a, b);
                    y += b;
                }
                if noisy {
                    d.noise_lp += (self.rng.bipolar() * d.noise - d.noise_lp) * d.noise_k;
                    d.noise *= d.noise_pole;
                    y += d.noise_lp;
                }
                *l += y * d.left;
                *r += y * d.right;
            }
            if !noisy {
                d.noise = 0.0;
            }
        }
    }
}
