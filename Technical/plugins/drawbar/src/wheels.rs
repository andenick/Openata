//! Ninety-one tonewheels on one shaft, and the nine contacts under every key.
//!
//! The angle of every wheel follows from the angle of the shaft, so wheels are always locked to
//! each other and cost nothing while no contact uses them.

use crate::hands::{Bank, Hand};
use ct_core::CHUNK;
use ct_dsp::synth::StartKind;
use ct_dsp::util::Rng;

pub const KEYS: usize = 24;
pub const WHEELS: usize = 91;
/// Revolutions of the shaft per second.
const SHAFT: f64 = 20.0;
/// Driving and driven teeth for C to B. Published figures for the classic generator; they put
/// every note within 0.7 cents of equal temperament.
const GEARS: [(f64, f64); 12] = [
    (85.0, 104.0), (71.0, 82.0), (67.0, 73.0), (35.0, 36.0), (69.0, 67.0), (12.0, 11.0),
    (37.0, 32.0), (49.0, 40.0), (48.0, 37.0), (11.0, 8.0), (67.0, 46.0), (54.0, 35.0),
];
pub const FEET: [&str; 9] = ["16", "5 1/3", "8", "4", "2 2/3", "2", "1 3/5", "1 1/3", "1"];
/// Semitones from the wheel of the 16' bar.
const STEP: [usize; 9] = [0, 19, 12, 24, 31, 36, 40, 43, 48];
/// How each bar answers Brilliance.
const RANK: [f32; 9] = [-0.8, -0.35, 0.0, 0.25, 0.5, 0.65, 0.75, 0.9, 1.0];

/// Turns of a wheel for one turn of the shaft.
pub fn gear(wheel: usize) -> f64 {
    if wheel < 84 {
        let (a, b) = GEARS[wheel % 12];
        a / b * (2 << (wheel / 12)) as f64
    } else {
        // The top seven have 192 teeth and borrow the gears a fifth down.
        let (a, b) = GEARS[(wheel - 84 + 5) % 12];
        a / b * 192.0
    }
}
/// The wheel behind bar `bar` of a MIDI key. Bars that run off either end repeat the nearest octave.
pub fn wheel(key: u8, bar: usize) -> usize {
    let mut w = key as i32 - 36 + STEP[bar] as i32;
    while w < 12 {
        w += 12;
    }
    while w >= WHEELS as i32 {
        w -= 12;
    }
    w as usize
}
/// The upper wheels are set weaker, so that the horn does not jump out above the drum.
fn taper(wheel: usize) -> f32 {
    1.0 - 0.32 * ((wheel as f32 - 46.0) / 16.0).clamp(0.0, 1.0)
}
/// Position of a bar after Brilliance, 0..=8.
pub fn reach(bar: usize, pulled: f32, tilt: f32) -> f32 {
    (pulled + 7.0 * tilt * RANK[bar]).clamp(0.0, 8.0)
}
/// 3 dB per step, fading to nothing below the first.
#[inline]
pub fn bar_gain(steps: f32) -> f32 {
    ((steps - 8.0) * 0.5).exp2() * steps.min(1.0)
}

#[inline(always)]
fn sine(x: f32) -> f32 {
    const ROUND: f32 = 12_582_912.0;
    let t = x - ((x + ROUND) - ROUND);
    let a = t.abs();
    let q = a.min(0.5 - a);
    let z = q * q;
    (q * (6.283_185_3 + z * (-41.341_702 + z * (81.605_25 + z * (-76.705_86 + z * (42.058_693 - z * 15.094_643)))))).copysign(t)
}

#[derive(Clone, Copy, Default)]
pub struct Sound {
    pub bars: [f32; 9],
    pub tilt: f32,
    pub percussion: f32,
    /// Bar whose wheel the percussion borrows.
    pub perc_bar: usize,
    pub perc_ms: f32,
    pub click: f32,
    pub leak: f32,
    pub velocity: f32,
    pub release: f32,
    pub press_to: usize,
    pub press: f32,
    pub slide_to: usize,
    pub slide: f32,
}

#[derive(Clone, Copy, Default)]
struct Key {
    down: bool,
    quick: bool,
    vel: f32,
    age: f32,
    /// Milliseconds until each contact closes.
    wait: [f32; 9],
    contact: [f32; 9],
    /// Contacts that have already clicked.
    clicked: u16,
    level: [f32; 9],
    /// This key's own shaft, used once its finger bends the note.
    shaft: f64,
    own: bool,
}

pub struct Generator {
    sr: f32,
    pub sound: Sound,
    key: [Key; KEYS],
    shaft: f64,
    /// Gains of all wheels at the end of the last chunk and of this one.
    was: [f32; WHEELS],
    now: [f32; WHEELS],
    /// Shared percussion envelope and how many keys are down.
    perc: f32,
    perc_vel: f32,
    down: usize,
    /// Click energy, and the filter that shapes it.
    spark: f32,
    band: [f32; 3],
    rng: Rng,
    out: [f32; CHUNK],
    /// What the bars give on keys whose finger leaves them alone.
    gains: [f32; 9],
    /// Samples in this chunk.
    n: usize,
    /// Press and slide of the most pressed key, for controls the whole organ shares.
    pub press: f32,
    pub slide: f32,
}

impl Generator {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            sound: Sound::default(),
            key: [Key::default(); KEYS],
            shaft: 0.0,
            was: [0.0; WHEELS],
            now: [0.0; WHEELS],
            perc: 0.0,
            perc_vel: 1.0,
            down: 0,
            spark: 0.0,
            band: [0.0; 3],
            rng: Rng::new(91),
            out: [0.0; CHUNK],
            gains: [0.0; 9],
            n: CHUNK,
            press: 0.0,
            slide: 0.0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        *self = Self { sr, ..Self::new() };
    }
    pub fn sample_rate(&self) -> f32 {
        self.sr
    }
    pub fn begin(&mut self, sound: Sound, n: usize) {
        self.sound = sound;
        self.n = n;
        self.gains = std::array::from_fn(|b| bar_gain(reach(b, sound.bars[b], sound.tilt)));
        self.now = [0.0; WHEELS];
        self.out = [0.0; CHUNK];
        (self.press, self.slide) = (0.0, 0.0);
    }
    pub fn percussion_level(&self) -> f32 {
        self.perc * self.sound.percussion
    }
    /// Sum of the wheels in use, with percussion and clicks already in it.
    pub fn finish(&mut self, out: &mut [f32]) {
        let (n, sr) = (self.n, self.sr as f64);
        let turn = SHAFT / sr;
        let over = 1.0 / n as f32;
        for w in 0..WHEELS {
            // Several keys on one wheel load it, so it grows by less than their number.
            let more = (self.now[w] - 1.0).max(0.0);
            let g1 = self.now[w].min(1.0) + more / (1.0 + 0.16 * more);
            let g0 = std::mem::replace(&mut self.was[w], g1);
            if g0 < 1e-6 && g1 < 1e-6 {
                continue;
            }
            let k = gear_of(w);
            add(&mut self.out[..n], self.shaft * k, turn * k, g0, (g1 - g0) * over);
        }
        self.shaft += turn * n as f64;
        self.perc *= (-6.9 * n as f32 * 1000.0 / (self.sound.perc_ms * self.sr)).exp();
        if self.perc < 1e-5 {
            self.perc = 0.0;
        }
        let fade = 1.0 - (1.0 / (0.0011 * self.sr)).min(1.0);
        let (hi, lo) = ((1800.0 / self.sr * 6.28).min(0.8), (6500.0 / self.sr * 6.28).min(0.8));
        for (y, x) in out.iter_mut().zip(&self.out[..n]) {
            *y = *x;
            if self.spark > 1e-5 {
                self.spark *= fade;
                let v = self.rng.bipolar() * self.spark;
                self.band[0] += lo * (v - self.band[0]);
                self.band[1] += hi * (self.band[0] - self.band[1]);
                *y += self.band[0] - self.band[1];
            }
        }
    }
}
fn gear_of(w: usize) -> f64 {
    static T: std::sync::OnceLock<[f64; WHEELS]> = std::sync::OnceLock::new();
    T.get_or_init(|| std::array::from_fn(gear))[w]
}
#[inline(always)]
fn add(out: &mut [f32], phase: f64, inc: f64, g0: f32, slope: f32) {
    let (p, inc) = (phase.fract() as f32, inc as f32);
    for (j, y) in out.iter_mut().enumerate() {
        let t = (j + 1) as f32;
        *y += sine(p + inc * t) * (g0 + slope * t);
    }
}

impl Bank for Generator {
    fn start(&mut self, v: usize, hand: &Hand, kind: StartKind) {
        let s = self.sound;
        // Percussion sounds only when no other key is down.
        if self.down == 0 {
            (self.perc, self.perc_vel) = (1.0, 1.0 - s.velocity * 0.8 * (1.0 - hand.vel));
        }
        self.down += !self.key[v].down as usize;
        let k = &mut self.key[v];
        if kind == StartKind::Fresh {
            *k = Key { shaft: self.shaft, ..Default::default() };
        }
        (k.down, k.quick, k.vel, k.age, k.clicked) = (true, false, hand.vel, 0.0, 0);
        // The nine contacts close one after another; a slow finger spreads them.
        let spread = 1.0 + 11.0 * s.velocity * (1.0 - hand.vel).powi(2);
        for w in &mut k.wait {
            *w = spread * self.rng.uniform();
        }
    }
    fn release(&mut self, v: usize, quick: bool) {
        let k = &mut self.key[v];
        self.down -= k.down as usize;
        (k.down, k.quick, k.age, k.clicked) = (false, k.quick || quick, 0.0, 0);
    }
    fn render(&mut self, v: usize, hand: &Hand, from: usize, to: usize) -> bool {
        let s = self.sound;
        let ms = (to - from) as f32 * 1000.0 / self.sr;
        let k = &mut self.key[v];
        let press = |i: usize| if s.press_to == i { hand.press * s.press } else { 0.0 };
        let slide = |i: usize| if s.slide_to == i { hand.slide * s.slide } else { 0.0 };
        self.press = self.press.max(hand.press);
        self.slide = self.slide.max(hand.slide);
        let tilt = s.tilt + press(0) + slide(0);
        let swell = if s.press_to == 2 {
            let d = s.press.abs();
            1.0 - d + d * if s.press > 0.0 { 1.2 * hand.press } else { 1.0 - hand.press }
        } else {
            1.0 + 0.5 * press(0)
        } * (1.0 - 0.45 * s.velocity * (1.0 - k.vel));

        // A finger that bends takes its key off the common shaft. The angles agree at that moment.
        let bend = hand.pitch - hand.note as f32;
        if !k.own {
            k.shaft = self.shaft + SHAFT * from as f64 / self.sr as f64;
            if bend.abs() > 1e-3 {
                // Fades in here while the shared wheel fades out, in phase, so nothing is heard.
                (k.own, k.level) = (true, [0.0; 9]);
            }
        }
        let turn = SHAFT * if k.own { (bend as f64 / 12.0).exp2() } else { 1.0 } / self.sr as f64;
        let n = to - from;
        let over = 1.0 / n as f32;

        k.age += ms;
        let mut alive = k.down;
        // Closing takes 0.4 ms, opening the Release time.
        let open = if k.quick { 15.0 } else { s.release };
        let fall = if k.down { 1.0 } else { (-6.9 * ms / open).exp() };
        for b in 0..9 {
            if k.down {
                if k.age >= k.wait[b] {
                    k.contact[b] = (k.contact[b] + ms / 0.4).min(1.0);
                }
            } else if k.age >= 0.4 * k.wait[b] || k.quick {
                k.contact[b] *= fall;
                if k.contact[b] < 1e-4 {
                    k.contact[b] = 0.0;
                }
                alive |= k.contact[b] > 0.0;
            } else {
                alive = true;
            }
            let g = if tilt == s.tilt { self.gains[b] } else { bar_gain(reach(b, s.bars[b], tilt)) };
            if k.clicked & (1 << b) == 0 && k.age >= k.wait[b] * if k.down { 1.0 } else { 0.4 } {
                k.clicked |= 1 << b;
                let force = if k.down { 0.4 + 0.6 * k.vel } else { 0.35 * (12.0 / open).min(1.0) };
                self.spark += s.click * s.click * 1.5 * force * (g * 0.6 + 0.02) * swell;
            }
            let mut to_wheel = k.contact[b] * swell * hand.gain[1] * g;
            if b == s.perc_bar && k.down {
                to_wheel += k.contact[b] * self.perc * self.perc_vel * s.percussion * 1.5 * swell * hand.gain[1];
            }
            let w = wheel(hand.note, b);
            to_wheel *= taper(w);
            if k.own {
                let was = std::mem::replace(&mut k.level[b], to_wheel);
                if was > 1e-6 || to_wheel > 1e-6 {
                    let gear = gear_of(w);
                    add(&mut self.out[from..to], k.shaft * gear, turn * gear, was, (to_wheel - was) * over);
                }
                continue;
            }
            k.level[b] = to_wheel;
            if to == self.n {
                self.now[w] += to_wheel;
                if s.leak > 0.0 && to_wheel > 1e-3 {
                    // Neighbours in the same housing induce a little of themselves.
                    let l = to_wheel * s.leak * 0.05;
                    for near in [w.wrapping_sub(1), w + 1, w.wrapping_sub(24)] {
                        if near < WHEELS {
                            self.now[near] += l;
                        }
                    }
                }
            }
        }
        k.shaft += turn * n as f64;
        alive
    }
}
