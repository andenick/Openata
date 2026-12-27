//! Twelve voices, each a complete six-operator patch of our own. Operators are numbered from 0;
//! a modulator always has a higher number than what it feeds.

/// One operator. `level` is the modulation index in radians, or the amplitude of a carrier.
#[derive(Clone, Copy)]
pub struct Op {
    pub ratio: f32,
    /// Detuning at Width 100 %.
    pub cents: f32,
    pub level: f32,
    /// Bit mask of the operators it feeds; 0 is heard directly.
    pub to: u8,
    /// Self-modulation in radians.
    pub fb: f32,
    /// Attack, decay, in ms.
    pub a: f32,
    pub d: f32,
    /// Sustain level, and how slowly that fades (ms to -60 dB, 0 holds).
    pub s: f32,
    pub hold: f32,
    /// Velocity on index, and octaves of index lost per octave up the keyboard.
    pub vel: f32,
    pub key: f32,
    pub pan: f32,
}

pub struct Recipe {
    pub gain: f32,
    /// Release of the carriers in ms.
    pub release: f32,
    pub op: [Op; 6],
}

const fn c(ratio: f32, cents: f32, level: f32, a: f32, d: f32, s: f32, hold: f32, pan: f32) -> Op {
    Op { ratio, cents, level, to: 0, fb: 0.0, a, d, s, hold, vel: 0.0, key: 0.0, pan }
}
#[allow(clippy::too_many_arguments)]
const fn m(to: u8, ratio: f32, cents: f32, level: f32, a: f32, d: f32, s: f32, hold: f32, vel: f32, key: f32) -> Op {
    Op { ratio, cents, level, to, fb: 0.0, a, d, s, hold, vel, key, pan: 0.0 }
}
const fn fb(mut o: Op, amount: f32) -> Op {
    o.fb = amount;
    o
}
const A: u8 = 1;
const B: u8 = 2;
const C: u8 = 4;
const D: u8 = 8;

pub const NAMES: &[&str] =
    &["Tine keys", "Glass bell", "Wood mallet", "Wire pluck", "Thumb piano", "Round bass", "Growl bass", "Brass", "Hollow reed", "Warm strings", "Choir", "Gong"];

/// Three stacks of two are laid out carrier, modulator, carrier, modulator, ...
#[rustfmt::skip]
pub static RECIPES: [Recipe; 12] = [
    // Tine keys: a round body, a tine that rings at the fourteenth harmonic, a slightly late bark.
    Recipe { gain: 0.56, release: 260.0, op: [
        c(1.0, -3.0, 0.50, 1.0, 3400.0, 0.0, 0.0, -0.5), m(A, 1.0, 0.0, 1.15, 1.0, 1700.0, 0.2, 6000.0, 1.0, 0.25),
        c(1.0,  3.0, 0.42, 1.0, 2600.0, 0.0, 0.0,  0.5), m(C, 14.0, 0.0, 0.40, 1.0, 230.0, 0.03, 2500.0, 1.5, 0.55),
        c(1.0,  0.0, 0.26, 1.0, 1800.0, 0.0, 0.0,  0.0), fb(m(16, 1.0, 2.0, 1.15, 3.0, 650.0, 0.10, 3000.0, 1.6, 0.3), 0.6),
    ]},
    // Glass bell: ratios between the harmonics, each partial with its own life.
    Recipe { gain: 0.61, release: 1600.0, op: [
        c(1.0,  0.0, 0.46, 1.0, 6000.0, 0.0, 0.0, -0.4), m(A, 3.5, 0.0, 1.35, 1.0, 3600.0, 0.0, 0.0, 0.9, 0.35),
        c(1.0,  4.0, 0.34, 1.0, 4600.0, 0.0, 0.0,  0.4), m(C, 7.07, 0.0, 0.55, 1.0, 1100.0, 0.0, 0.0, 1.3, 0.45),
        c(2.76, 0.0, 0.16, 1.0, 1500.0, 0.0, 0.0,  0.0), m(16, 5.4, 0.0, 0.8, 1.0, 420.0, 0.0, 0.0, 1.4, 0.5),
    ]},
    // Wood mallet: the bar's fourth harmonic, and a knock that is gone in 20 ms.
    Recipe { gain: 0.85, release: 220.0, op: [
        c(1.0,  0.0, 0.62, 0.5, 900.0, 0.0, 0.0, -0.2), m(A, 4.0, 0.0, 0.75, 0.5, 170.0, 0.0, 0.0, 1.1, 0.3),
        c(3.93, 0.0, 0.17, 0.5, 260.0, 0.0, 0.0,  0.4), m(C, 2.5, 0.0, 0.7, 0.5, 70.0, 0.0, 0.0, 1.2, 0.3),
        c(1.0,  2.0, 0.26, 0.5, 420.0, 0.0, 0.0,  0.2), m(16, 11.3, 0.0, 1.5, 0.5, 38.0, 0.0, 0.0, 1.6, 0.6),
    ]},
    // Wire pluck: a stack with feedback for the body, a nasal pair for the pick.
    Recipe { gain: 0.67, release: 110.0, op: [
        c(1.0, -3.0, 0.55, 0.5, 2300.0, 0.0, 0.0, -0.3), m(A, 1.0, 0.0, 1.7, 0.5, 900.0, 0.18, 3000.0, 0.9, 0.35),
        c(1.0,  3.0, 0.40, 0.5, 1700.0, 0.0, 0.0,  0.3), m(C, 4.0, 0.0, 1.25, 0.5, 520.0, 0.08, 2500.0, 1.1, 0.5),
        fb(m(B, 3.0, 0.0, 0.9, 0.5, 300.0, 0.1, 2000.0, 1.3, 0.4), 0.5), m(D, 1.0, 0.0, 0.8, 0.5, 700.0, 0.2, 2500.0, 0.9, 0.3),
    ]},
    // Thumb piano: a pure tongue, a bright flick, and the clamped overtone near 6.3.
    Recipe { gain: 0.71, release: 350.0, op: [
        c(1.0,  0.0, 0.60, 0.5, 2100.0, 0.0, 0.0, -0.3), m(A, 5.4, 0.0, 0.5, 0.5, 120.0, 0.0, 0.0, 1.3, 0.4),
        c(1.0,  5.0, 0.30, 0.5, 1300.0, 0.0, 0.0,  0.3), m(C, 2.0, 0.0, 0.6, 0.5, 800.0, 0.0, 0.0, 1.1, 0.3),
        c(6.27, 0.0, 0.10, 0.5, 280.0, 0.0, 0.0,  0.5), m(16, 1.4, 0.0, 0.9, 0.5, 110.0, 0.0, 0.0, 1.4, 0.4),
    ]},
    // Round bass: a sub, a stack that snaps shut, a click of pick.
    Recipe { gain: 0.55, release: 120.0, op: [
        c(1.0,  0.0, 0.62, 1.0, 5000.0, 0.45, 8000.0, 0.0), c(0.5, 0.0, 0.36, 1.0, 6000.0, 0.5, 9000.0, 0.0),
        m(A, 1.0, 0.0, 1.5, 1.0, 620.0, 0.22, 5000.0, 1.1, 0.3), fb(m(C, 1.0, 1.0, 0.9, 1.0, 420.0, 0.25, 4000.0, 1.0, 0.3), 0.5),
        m(A, 5.0, 0.0, 0.42, 0.5, 90.0, 0.0, 0.0, 1.6, 0.5), m(B, 2.0, 0.0, 0.35, 1.0, 800.0, 0.2, 4000.0, 1.0, 0.3),
    ]},
    // Growl bass: two stacks of three an octave apart, made to be pressed.
    Recipe { gain: 0.52, release: 130.0, op: [
        c(1.0,  3.0, 0.52, 2.0, 4000.0, 0.85, 0.0, 0.35), c(0.5, -3.0, 0.46, 2.0, 4000.0, 0.9, 0.0, -0.35),
        m(A, 1.0, 0.0, 1.55, 2.0, 1300.0, 0.5, 0.0, 0.9, 0.3), m(B, 1.0, 2.0, 1.35, 4.0, 1600.0, 0.5, 0.0, 0.9, 0.3),
        fb(m(C, 1.0, 0.0, 1.0, 2.0, 900.0, 0.45, 0.0, 1.0, 0.35), 0.9), m(D, 2.0, 0.0, 0.8, 2.0, 700.0, 0.35, 0.0, 1.2, 0.35),
    ]},
    // Brass: brightness arrives after the note does, as the player's breath builds.
    Recipe { gain: 0.59, release: 190.0, op: [
        c(1.0, -5.0, 0.42, 24.0, 1500.0, 0.85, 0.0, -0.6), fb(m(A, 1.0, 0.0, 1.75, 75.0, 1100.0, 0.72, 0.0, 1.1, 0.4), 0.55),
        c(1.0,  5.0, 0.42, 30.0, 1500.0, 0.85, 0.0,  0.6), m(C, 1.0, 1.0, 1.9, 95.0, 1300.0, 0.72, 0.0, 1.1, 0.4),
        c(1.0,  0.0, 0.26, 20.0, 1500.0, 0.85, 0.0,  0.0), m(16, 2.0, 0.0, 0.8, 55.0, 900.0, 0.55, 0.0, 1.3, 0.45),
    ]},
    // Hollow reed: modulators at even ratios leave the odd harmonics, like a stopped pipe.
    Recipe { gain: 0.63, release: 130.0, op: [
        c(1.0,  0.0, 0.62, 28.0, 900.0, 0.9, 0.0, -0.15), m(A, 2.0, 0.0, 1.15, 34.0, 700.0, 0.75, 0.0, 0.9, 0.35),
        c(1.0,  3.0, 0.30, 40.0, 900.0, 0.9, 0.0,  0.4), m(C, 4.0, 0.0, 0.7, 55.0, 700.0, 0.6, 0.0, 1.2, 0.45),
        fb(m(B, 2.0, 0.0, 0.5, 20.0, 260.0, 0.3, 0.0, 1.2, 0.4), 0.4), m(A, 6.0, 0.0, 0.2, 8.0, 120.0, 0.12, 0.0, 1.5, 0.5),
    ]},
    // Warm strings: three slow pairs, spread and detuned.
    Recipe { gain: 0.61, release: 900.0, op: [
        c(1.0, -8.0, 0.38, 380.0, 2000.0, 0.95, 0.0, -0.9), fb(m(A, 1.0, 0.0, 1.1, 520.0, 2500.0, 0.8, 0.0, 0.9, 0.35), 0.75),
        c(1.0,  8.0, 0.38, 430.0, 2000.0, 0.95, 0.0,  0.9), fb(m(C, 1.0, 3.0, 1.1, 600.0, 2500.0, 0.8, 0.0, 0.9, 0.35), 0.75),
        c(1.0,  0.0, 0.30, 340.0, 2000.0, 0.95, 0.0,  0.0), m(16, 2.0, -2.0, 0.7, 700.0, 2500.0, 0.75, 0.0, 1.1, 0.45),
    ]},
    // Choir: a soft fundamental and two carriers parked where a sung "ah" is loud.
    Recipe { gain: 0.77, release: 600.0, op: [
        c(1.0, -6.0, 0.46, 150.0, 1500.0, 0.95, 0.0, -0.5), m(A, 1.0, 0.0, 0.75, 220.0, 1500.0, 0.8, 0.0, 0.8, 0.3),
        c(3.0,  6.0, 0.17, 190.0, 1500.0, 0.9, 0.0,  0.6), m(C, 1.0, 0.0, 0.9, 240.0, 1500.0, 0.85, 0.0, 0.9, 0.35),
        c(5.0,  0.0, 0.07, 230.0, 1500.0, 0.85, 0.0,  0.1), m(16, 1.0, 4.0, 1.2, 260.0, 1500.0, 0.85, 0.0, 1.0, 0.4),
    ]},
    // Gong: slow swelling side bands at irrational ratios.
    Recipe { gain: 0.64, release: 3200.0, op: [
        c(1.0,  0.0, 0.48, 3.0, 9000.0, 0.0, 0.0, -0.3), m(A, 1.41, 0.0, 1.9, 90.0, 4200.0, 0.0, 0.0, 0.9, 0.35),
        c(1.73, 0.0, 0.27, 3.0, 6000.0, 0.0, 0.0,  0.7), m(C, 2.17, 0.0, 1.3, 40.0, 2600.0, 0.0, 0.0, 1.1, 0.4),
        c(2.41, 0.0, 0.20, 2.0, 4200.0, 0.0, 0.0, -0.7), m(16, 0.71, 0.0, 1.6, 2.0, 1500.0, 0.0, 0.0, 1.2, 0.4),
    ]},
];
