//! What each drum is made of. The sound and the picture both read these numbers.
//!
//! Every drum is the same small machine: up to four decaying sines whose pitch falls, a noise band
//! with a slow and a fast envelope, and a share of a common cluster of six square waves. Only the
//! numbers differ. Starting points: modes of an ideal membrane (1, 1.593, 2.136, 2.296, 2.653) and
//! the square-wave ratios published with the Plaits hi-hat (MIT, E. Gillet).

use crate::*;

pub const NAMES: [&str; 8] = ["Kick", "Rim", "Snare", "Clap", "Tom", "Closed", "Open", "Cymbal"];
pub const PADS: [&str; 8] = ["C1", "C#1", "D1", "D#1", "F1 to D2", "F#1", "A#1", "C#2, D#2"];
pub const KICK: usize = 0;
pub const RIM: usize = 1;
pub const SNARE: usize = 2;
pub const CLAP: usize = 3;
pub const TOM: usize = 4;
pub const CLOSED: usize = 5;
pub const OPEN: usize = 6;
pub const CYMBAL: usize = 7;
/// First of the tune and length pairs edited in the picture.
pub const PAIRS: usize = KICK_TUNE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    pub drum: usize,
    pub semis: f32,
    /// 0 is the ordinary one; others are variations such as the pedal hat or the ride.
    pub kind: u8,
}

/// The usual drum map from C1 (36). Above it, the sixteen pads repeat.
pub fn pad(key: u8) -> Pad {
    let p = |drum, semis, kind| Pad { drum, semis, kind };
    match key {
        35 | 36 => p(KICK, 0.0, 0),
        37 => p(RIM, 0.0, 0),
        38 => p(SNARE, 0.0, 0),
        39 => p(CLAP, 0.0, 0),
        40 => p(SNARE, 4.0, 1),
        41 => p(TOM, -9.0, 0),
        43 => p(TOM, -5.5, 0),
        45 => p(TOM, -2.0, 0),
        47 => p(TOM, 1.5, 0),
        48 => p(TOM, 4.0, 0),
        50 => p(TOM, 7.0, 0),
        42 | 54 => p(CLOSED, 0.0, 0),
        44 => p(CLOSED, -1.0, 1),
        46 => p(OPEN, 0.0, 0),
        49 => p(CYMBAL, 0.0, 0),
        57 => p(CYMBAL, 2.0, 0),
        52 | 55 => p(CYMBAL, 5.0, 0),
        51 | 59 => p(CYMBAL, 0.0, 1),
        53 => p(CYMBAL, 0.0, 2),
        56 => p(RIM, 0.0, 2),
        _ => pad(36 + ((key as i32 - 36).rem_euclid(16)) as u8),
    }
}

/// How this one hit is played, on top of the knobs.
#[derive(Clone, Copy)]
pub struct Stroke {
    pub vel: f32,
    /// 0 is the middle of the drum, 1 its edge.
    pub place: f32,
    pub semis: f32,
    pub length: f32,
}
impl Default for Stroke {
    fn default() -> Self {
        Self { vel: 0.8, place: 0.0, semis: 0.0, length: 1.0 }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Recipe {
    pub hz: f32,
    /// All tuning together, as a factor.
    pub tune: f32,
    pub ratio: [f32; 4],
    pub amp: [f32; 4],
    /// Milliseconds to fall by 60 dB.
    pub ms: [f32; 4],
    /// Pitch at the start above rest, as a factor minus one, with its time constant; two of them.
    pub fall: [(f32, f32); 2],
    pub fm: (f32, f32),
    pub squash: f32,
    pub noise: f32,
    pub metal: f32,
    pub hiss_ms: f32,
    pub burst: f32,
    pub burst_ms: f32,
    /// Extra bursts and the time between them.
    pub claps: (u8, f32),
    pub band: (f32, f32),
    pub cut: f32,
    pub gain: f32,
}

pub fn recipe(pad: Pad, s: Stroke, get: &dyn Fn(usize) -> f32) -> Recipe {
    let (v, d) = (s.vel, pad.drum);
    let material = get(MATERIAL);
    let (skin, metal) = ((material * 2.0).min(1.0), (material * 2.0 - 1.0).max(0.0));
    let snap = get(SNAP);
    let length = get(LENGTH) * get(PAIRS + 2 * d + 1) * s.length * (0.75 + 0.3 * v);
    let semis = get(TUNE) + get(PAIRS + 2 * d) + pad.semis + s.semis;
    let tune = (semis / 12.0).exp2();
    let edge = s.place;
    let hit = snap * v * v;
    let mut r = Recipe {
        tune,
        ratio: [1.0, 1.593, 2.136, 2.653],
        fm: (1.71, 3.0 * metal * (0.4 + 0.6 * v)),
        squash: 1.2,
        cut: 1500.0 * 13f32.powf(v),
        burst_ms: 14.0,
        band: (600.0, 7000.0),
        ..Default::default()
    };
    let hats = (get(HAT_METAL) + 0.8 * (material - 0.25)).clamp(0.0, 1.0);
    match d {
        KICK => {
            let punch = get(PUNCH);
            r.hz = 47.0;
            r.amp = [1.0, 0.3 * skin, 0.22 * skin, 0.12 * skin];
            r.ms = [470.0, 130.0, 80.0, 45.0];
            r.fall = [(6.5 * punch * (0.45 + 0.55 * v), 6.0), (0.7 * punch, 38.0)];
            r.squash = 1.9;
            r.burst = 0.75 * hit;
            r.burst_ms = 10.0;
            r.band = (900.0, 6500.0);
            r.gain = 0.92;
        }
        RIM if pad.kind == 2 => {
            r.hz = 556.0;
            r.ratio = [1.0, 1.481, 2.71, 4.1];
            r.amp = [0.7, 0.8, 0.12, 0.08];
            r.ms = [330.0, 300.0, 60.0, 40.0];
            r.squash = 2.6;
            r.burst = 0.3 * hit;
            r.gain = 0.39;
        }
        RIM => {
            let wood = get(WOOD);
            r.hz = 455.0 * (1.0 + 0.25 * wood);
            r.ratio = [1.0, 3.67, 5.31, 2.22];
            r.amp = [0.35 + 0.65 * wood, 1.0 - 0.6 * wood, 0.3 * (1.0 - wood) + 0.15 * skin, 0.45 * skin];
            r.ms = [70.0, 42.0, 24.0, 34.0];
            r.squash = 1.8;
            r.burst = 0.7 * snap * (0.4 + 0.6 * v);
            r.burst_ms = 7.0;
            r.band = (1600.0, 11_000.0);
            r.gain = 0.74;
        }
        SNARE => {
            let wires = get(WIRES);
            r.hz = 182.0;
            r.ratio = [1.0, 1.78, 2.42, 3.13];
            r.amp = [0.85 - 0.45 * edge, 0.45 + 0.4 * edge, 0.3 * skin + 0.5 * edge, 0.18 * skin + 0.45 * edge];
            r.ms = [185.0, 125.0, 95.0, 70.0];
            r.fall = [(0.55 * (0.4 + 0.6 * v), 9.0), (0.08, 60.0)];
            r.squash = 1.5;
            r.noise = 2.1 * wires * (0.35 + 0.65 * v);
            r.hiss_ms = (110.0 + 190.0 * wires) * if pad.kind == 1 { 0.55 } else { 1.0 };
            r.burst = 1.5 * snap * (0.2 + 0.8 * v * v);
            r.burst_ms = 26.0;
            r.band = (900.0 + 700.0 * v + 900.0 * wires, 10_500.0);
            r.gain = 0.8;
        }
        CLAP => {
            r.noise = 0.55;
            r.hiss_ms = 190.0;
            r.burst = 1.1 * (0.5 + snap);
            r.burst_ms = 21.0;
            r.claps = (3, 5.0 + 13.0 * get(HANDS) + 2.0 * (1.0 - v));
            r.band = (780.0 * tune, 2900.0 * tune * (0.75 + 0.5 * v));
            r.gain = 1.75;
        }
        TOM => {
            r.hz = 131.0;
            r.amp = [1.0 - 0.5 * edge, 0.42 * skin + 0.5 * edge, 0.28 * skin + 0.4 * edge, 0.16 * skin + 0.3 * edge];
            r.ms = [560.0, 210.0, 140.0, 95.0];
            r.fall = [(0.9 * get(DROP) * (0.4 + 0.6 * v), 24.0), (0.22 * get(DROP), 110.0)];
            r.squash = 1.5;
            r.burst = 0.45 * hit;
            r.burst_ms = 18.0;
            r.band = (500.0, 5200.0);
            r.gain = 0.6;
        }
        CLOSED | OPEN => {
            let pedal = pad.kind == 1;
            (r.metal, r.noise) = (1.5 * hats, 0.5 * (1.0 - hats));
            // Moving out to the edge opens a closed hat.
            r.hiss_ms = if d == OPEN { 560.0 } else if pedal { 52.0 } else { 82.0 * 9f32.powf(edge) };
            r.burst = 0.45 * snap * v;
            r.burst_ms = 9.0;
            r.band = (if pedal { 5200.0 } else { 6900.0 } * tune.sqrt(), 17_500.0);
            r.gain = if pedal { 1.45 } else if d == OPEN { 1.35 } else { 1.9 };
        }
        _ => {
            let ping = get(PING);
            let (ride, bell) = (pad.kind == 1, pad.kind == 2);
            r.hz = if bell { 871.0 } else { 2110.0 };
            r.ratio = [1.0, 1.583, 2.177, 2.791];
            let p = if bell { 0.5 } else if ride { 0.12 + 0.3 * ping } else { 0.12 * ping };
            r.amp = [p, 0.8 * p, 0.7 * p, 0.5 * p];
            r.ms = [1300.0, 1000.0, 760.0, 520.0];
            r.squash = 1.0;
            let wash = if bell { 0.16 } else if ride { 0.36 } else { 1.0 };
            (r.metal, r.noise) = (0.9 * (0.4 + 0.6 * hats) * wash, 0.42 * (1.3 - hats) * wash);
            r.hiss_ms = if ride || bell { 1500.0 } else { 2100.0 };
            r.burst = 0.5 * snap * v * wash;
            r.burst_ms = 160.0;
            r.band = (if ride || bell { 4300.0 } else { 2900.0 } * tune.sqrt(), 17_500.0);
            r.cut *= 1.4;
            r.gain = if bell { 0.27 } else if ride { 0.33 } else { 0.35 };
        }
    }
    if pad.kind == 1 && d == SNARE {
        r.ms = r.ms.map(|m| m * 0.7);
    }
    r.hz *= tune;
    let shorter = if d < CLOSED { 1.0 - 0.45 * edge } else { 1.0 };
    r.ms = r.ms.map(|m| m * length * shorter);
    r.hiss_ms *= length;
    r
}

pub fn level_param(d: usize) -> usize {
    [KICK_LEVEL, RIM_LEVEL, SNARE_LEVEL, CLAP_LEVEL, TOM_LEVEL, CLOSED_LEVEL, OPEN_LEVEL, CYMBAL_LEVEL][d]
}
