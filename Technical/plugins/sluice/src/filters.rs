//! One filter of the pair: eight types behind one cutoff and one resonance.

use ct_dsp::filter::{Comb, FormantBank, Ladder, LadderMode, Svf, SvfMode, VOWELS};

pub const TYPES: &[&str] =
    &["Low-pass 24", "Low-pass 12", "Band-pass", "High-pass 12", "High-pass 24", "Notch", "Comb", "Vowel"];
const BAND: usize = 2;
const NOTCH: usize = 5;
const COMB: usize = 6;
const VOWEL: usize = 7;

/// Input level into the ladder's transistors: clean at normal levels, but the resonance is caught
/// near full scale instead of growing without end.
const LADDER_DB: f32 = -4.0;

#[derive(Clone)]
pub struct Cell {
    pub kind: usize,
    ladder: Ladder,
    svf: Svf,
    comb: Comb,
    comb_gain: f32,
    band_gain: f32,
    vowel: FormantBank,
    /// Vowels cost more to retune, so they follow every 16th call.
    count: u32,
    /// What the filter is tuned to: frequency, resonance, bass.
    tuned: [f32; 3],
}

impl Cell {
    pub fn new(sr: f32) -> Self {
        let mut u = Self {
            kind: 0,
            ladder: Ladder::new(),
            svf: Svf::new(),
            comb: Comb::new(),
            comb_gain: 1.0,
            band_gain: 1.0,
            vowel: FormantBank::new(),
            count: 0,
            tuned: [f32::NAN; 3],
        };
        u.ladder.prepare(sr);
        u.ladder.set_drive_db(LADDER_DB);
        u.svf.prepare(sr);
        u.comb.prepare(sr, 18.0);
        u.vowel.prepare(sr);
        u
    }
    pub fn reset(&mut self) {
        self.ladder.reset();
        self.svf.reset();
        self.comb.reset();
        self.vowel.reset();
        self.count = 0;
    }
    pub fn set_kind(&mut self, kind: usize) {
        self.kind = kind;
        self.tuned = [f32::NAN; 3];
        use LadderMode::*;
        if let Some(m) = [Lp24, Lp12, Bp12, Hp12, Hp24].get(kind) {
            self.ladder.set_mode(*m);
        }
        self.reset();
    }
    #[inline]
    pub fn set(&mut self, hz: f32, res: f32, keep: f32) {
        if self.tuned == [hz, res, keep] && self.kind != VOWEL {
            return;
        }
        self.tuned = [hz, res, keep];
        match self.kind {
            NOTCH => self.svf.set(SvfMode::Notch, hz, notch_q(res), 0.0),
            COMB => {
                let fb = comb_feedback(res);
                self.comb.set(hz, fb, 0.0, 0.12);
                self.comb_gain = (1.0 - fb * fb).sqrt();
            }
            VOWEL => {
                if self.count & 15 == 0 {
                    self.vowel.set(vowel_position(hz), 1.0, vowel_sharpness(res));
                }
                self.count = self.count.wrapping_add(1);
            }
            _ => {
                self.ladder.set(hz, ladder_res(res));
                self.ladder.set_bass_compensation(keep);
                self.band_gain = band_gain(res);
            }
        }
    }
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        match self.kind {
            NOTCH => self.svf.tick(x),
            // The loop is linear, so a soft ceiling after it keeps ringing chords in hand.
            COMB => ceiling(self.comb.tick(x) * self.comb_gain),
            VOWEL => ceiling(self.vowel.tick(x) * VOWEL_GAIN),
            BAND => self.ladder.tick(x) * self.band_gain,
            _ => self.ladder.tick(x),
        }
    }
}

/// Straight up to 0 dBFS, then bends towards +9.5 dBFS.
#[inline]
fn ceiling(x: f32) -> f32 {
    let a = x.abs();
    if a <= 1.0 { x } else { x.signum() * (1.0 + 2.0 * ((a - 1.0) / 2.0).tanh()) }
}

const VOWEL_GAIN: f32 = 2.0;
/// The last few percent of the knob make the ladder sing by itself.
fn ladder_res(r: f32) -> f32 {
    1.06 * r
}
/// The band-pass tap rings 12 dB above the low-pass one; this keeps a morph from being a jump in level.
fn band_gain(r: f32) -> f32 {
    1.0 / (1.0 + 2.0 * r)
}
/// Wide at rest, a surgical slot at the top.
fn notch_q(r: f32) -> f32 {
    0.35 * 30f32.powf(r)
}
fn comb_feedback(r: f32) -> f32 {
    0.35 + 0.62 * r
}
/// Cutoff walks through the vowels, 100 Hz "ee" to 10 kHz "er".
fn vowel_position(hz: f32) -> f32 {
    ((hz / 100.0).log10() * 0.5 * (VOWELS.len() - 1) as f32).clamp(0.0, (VOWELS.len() - 1) as f32)
}
fn vowel_sharpness(r: f32) -> f32 {
    0.5 + 1.8 * r
}
pub fn vowel_name(hz: f32) -> &'static str {
    VOWELS[vowel_position(hz).round() as usize].name
}

/// Signs that keep the resonance alive halfway through a morph. At its cutoff a 24 dB filter turns
/// the signal over while a band-pass does not, so mixed as they are they would cancel exactly where
/// both ring. The band-pass is turned over to match.
pub fn polarity(a: usize, b: usize) -> [f32; 2] {
    let steep = |k: usize| k == 0 || k == 4;
    [if a == 2 && steep(b) { -1.0 } else { 1.0 }, if b == 2 && steep(a) { -1.0 } else { 1.0 }]
}

// ---- the same filters on paper, for the picture ----

#[derive(Clone, Copy)]
pub struct C(pub f64, pub f64);
impl C {
    fn mul(self, o: C) -> C {
        C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    fn add(self, o: C) -> C {
        C(self.0 + o.0, self.1 + o.1)
    }
    fn scale(self, k: f64) -> C {
        C(self.0 * k, self.1 * k)
    }
    fn inv(self) -> C {
        let d = self.0 * self.0 + self.1 * self.1;
        C(self.0 / d, -self.1 / d)
    }
    pub fn db(self) -> f32 {
        (10.0 * (self.0 * self.0 + self.1 * self.1).max(1e-12).log10()) as f32
    }
    /// `self` at 0, `o` at 1, with the signs from [`polarity`].
    pub fn mix(self, o: C, t: f32, sign: [f32; 2]) -> C {
        self.scale(((1.0 - t) * sign[0]) as f64).add(o.scale((t * sign[1]) as f64))
    }
}

/// Small-signal response of one filter, with phase, at the oversampled rate `sr`.
pub fn response(kind: usize, cutoff: f32, res: f32, keep: f32, hz: f32, sr: f32) -> C {
    use std::f64::consts::{PI, TAU};
    let sr = sr as f64;
    let svf = |s: &Svf| {
        let r = s.response_at(hz);
        C(r.re, r.im)
    };
    match kind {
        NOTCH => {
            let mut f = Svf::new();
            f.prepare(sr as f32);
            f.set(SvfMode::Notch, cutoff, notch_q(res), 0.0);
            svf(&f)
        }
        COMB => {
            let fb = comb_feedback(res) as f64;
            let damp = 0.12 * 0.95;
            let w = TAU * hz as f64 / sr;
            let d = (sr / cutoff as f64 - damp / (1.0 - damp)).max(2.0);
            let z = |t: f64| C((w * t).cos(), -(w * t).sin());
            let lp = C(1.0, 0.0).add(z(1.0).scale(-damp)).inv().scale(1.0 - damp);
            C(1.0, 0.0).add(z(d).mul(lp).scale(-fb)).inv().scale((1.0 - fb * fb).sqrt())
        }
        VOWEL => {
            // The bank reports magnitude only; its phase matters little beside its narrow peaks.
            let mut f = FormantBank::new();
            f.prepare(sr as f32);
            f.set(vowel_position(cutoff), 1.0, vowel_sharpness(res));
            C((f.magnitude_at(hz) * VOWEL_GAIN) as f64, 0.0)
        }
        _ => {
            let g = |f: f32| (PI * (f as f64 / sr).min(0.499)).tan();
            let p = C(1.0, g(hz) / g(cutoff)).inv();
            let (p2, k) = (p.mul(p), 4.0 * ladder_res(res) as f64);
            let (p3, p4) = (p2.mul(p), p2.mul(p2));
            let u = C(1.0, 0.0).add(p4.scale(k)).inv().scale(1.0 + k * keep as f64);
            let one = C(1.0, 0.0);
            let tap = match kind {
                0 => p4,
                1 => p2,
                BAND => p.scale(2.0).add(p2.scale(-2.0)).scale(band_gain(res) as f64),
                3 => one.add(p.scale(-2.0)).add(p2),
                _ => one.add(p.scale(-4.0)).add(p2.scale(6.0)).add(p3.scale(-4.0)).add(p4),
            };
            u.mul(tap)
        }
    }
}
