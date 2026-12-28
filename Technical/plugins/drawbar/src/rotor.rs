//! Two turning loudspeakers in a box, heard by two microphones. Adapted from Whirl in this suite.

use ct_core::CHUNK;
use ct_dsp::filter::{Biquad, BiquadCoeffs, LinkwitzRiley4, OnePole};
use ct_dsp::util::{flush32, sin_turns};
use std::f32::consts::{PI, TAU};

/// Speed of sound, m/s.
const SOUND: f32 = 343.0;
/// Radius of the circle that the horn mouth and the drum's opening travel on, m.
const RADIUS: [f32; 2] = [0.19, 0.14];
/// Seconds to speed up and to slow down at Ramp 1: horn, drum. From measurements of a 122.
const RAMP: [[f32; 2]; 2] = [[0.9, 1.0], [5.5, 4.8]];
/// Reflections off the box and the wall behind it: `(mirrored, angle, extra ms, gain)`.
const IMAGES: [(bool, f32, f32, f32); 3] = [(true, PI, 2.7, 0.5), (true, 1.9, 1.3, 0.38), (false, -1.7, 4.3, 0.3)];
/// Beaming per rotor, at the bottom and top of its range: share of level lost on the far side.
const BEAM: [[f32; 2]; 2] = [[0.55, 0.96], [0.12, 0.72]];

#[derive(Clone, Copy)]
pub struct Setup {
    /// Metres.
    pub distance: f32,
    /// Radians between the microphones.
    pub spread: f32,
    pub doppler: f32,
    pub tremolo: f32,
    pub reflect: f32,
    /// -1 drum only, 1 horn only.
    pub balance: f32,
}

/// Level towards an angle away from the mouth, 0..=1.
#[inline]
fn beam(cos: f32, lost: f32) -> f32 {
    let h = 0.5 + 0.5 * cos;
    1.0 - lost * (1.0 - h * h)
}
/// Level of the horn's top end towards an angle, for the picture.
pub fn horn_beam(angle: f32, tremolo: f32) -> f32 {
    beam(angle.cos(), BEAM[0][1] * tremolo)
}
/// Samples between two exact positions of a rotor. In between, delays and gains move in straight
/// lines: at full speed that puts the horn 0.0004 samples off at most.
const STEP: usize = 8;
/// Ways from a rotor to the microphones: the direct one and three reflections, for each.
const PATHS: usize = 8;
/// Delay in samples, gain of the low and of the high part, for every way.
#[derive(Clone, Copy, Default)]
struct Ways {
    at: [f32; PATHS],
    low: [f32; PATHS],
    high: [f32; PATHS],
}
struct Rotor {
    /// Radians, and radians per second.
    angle: f32,
    speed: f32,
    /// +1 or -1: the two turn against each other.
    dir: f32,
    split: OnePole,
    /// The last 10 ms, low and high part side by side.
    line: Vec<[f32; 2]>,
    level: [f32; 2],
    ways: Ways,
}

pub struct Rotors {
    sr: f32,
    cross: LinkwitzRiley4,
    voice: [Biquad; 3],
    rumble: Biquad,
    r: [Rotor; 2],
    now: Setup,
    to: Setup,
    base: f32,
    glide: f32,
    /// Gain that keeps the average level when beaming changes, `[rotor][low, high]`.
    even: [[f32; 2]; 2],
    /// Newest entry of both lines.
    at: usize,
    /// The ways are known for where the rotors are now.
    known: bool,
    /// The lines still hold what went in before a pause.
    stale: bool,
}

impl Rotors {
    pub fn new() -> Self {
        let r = |dir| Rotor { angle: 0.0, speed: 0.0, dir, split: OnePole::new(), line: vec![[0.0; 2]; 16], level: [1.0; 2], ways: Ways::default() };
        let s = Setup { distance: 0.8, spread: 2.0, doppler: 1.0, tremolo: 1.0, reflect: 0.5, balance: 0.0 };
        Self {
            sr: 48_000.0,
            cross: LinkwitzRiley4::new(),
            voice: std::array::from_fn(|_| Biquad::new()),
            rumble: Biquad::new(),
            r: [r(1.0), r(-1.0)],
            now: s,
            to: s,
            base: 0.0,
            glide: 0.0,
            even: [[1.0; 2]; 2],
            at: 0,
            known: false,
            stale: false,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.cross.prepare(sr);
        self.voice.iter_mut().for_each(|v| v.prepare(sr));
        self.rumble.prepare(sr);
        self.rumble.set(BiquadCoeffs::highpass(sr, 38.0, 0.8));
        // The box and driver colour the horn: a hump in its throat, little above 8 kHz.
        self.voice[0].set(BiquadCoeffs::matched_peak(sr, 1900.0, 1.1, 4.0));
        self.voice[1].set(BiquadCoeffs::matched_peak(sr, 3600.0, 2.2, -3.0));
        for (r, hz) in self.r.iter_mut().zip([1800.0, 260.0]) {
            r.split.prepare(sr);
            r.split.set_freq(hz);
            r.line = vec![[0.0; 2]; ((0.01 * sr) as usize + 8).next_power_of_two()];
        }
        self.base = (RADIUS[0] / SOUND * sr).round() + 2.0;
        self.glide = 1.0 - (-1.0 / (0.03 * sr)).exp();
        self.reset();
    }
    /// Samples from in to out when nothing turns.
    pub fn latency(&self) -> usize {
        self.base as usize
    }
    pub fn reset(&mut self) {
        self.cross.reset();
        self.voice.iter_mut().for_each(Biquad::reset);
        self.rumble.reset();
        for (r, a) in self.r.iter_mut().zip([0.6, 2.4]) {
            r.split.reset();
            r.line.fill([0.0; 2]);
            r.angle = a;
        }
        self.now = self.to;
        self.known = false;
    }
    pub fn set_tone(&mut self, crossover: f32, top: f32) {
        self.cross.set_freq(crossover);
        self.voice[2].set(BiquadCoeffs::matched_lowpass(self.sr, top, 0.75));
    }
    pub fn set(&mut self, s: Setup, snap: bool) {
        self.to = s;
        if snap {
            self.now = s;
            self.known = false;
        }
        for (rotor, even) in self.even.iter_mut().enumerate() {
            for (band, e) in even.iter_mut().enumerate() {
                let lost = BEAM[rotor][band] * s.tremolo;
                let power: f32 = (0..16).map(|k| beam((k as f32 / 16.0 * TAU).cos(), lost).powi(2)).sum::<f32>() / 16.0;
                *e = power.sqrt().recip();
            }
        }
    }
    /// Moves the speeds towards `target` rpm (horn, drum). `span` is fast minus slow.
    pub fn turn(&mut self, target: [f32; 2], span: [f32; 2], ramp: f32, n: usize, snap: bool) {
        let dt = n as f32 / self.sr;
        for (i, r) in self.r.iter_mut().enumerate() {
            let (want, span) = (target[i] / 60.0 * TAU, span[i].max(20.0) / 60.0 * TAU);
            if snap {
                r.speed = want;
                continue;
            }
            let gap = want - r.speed;
            let t = RAMP[i][(gap < 0.0) as usize] * ramp;
            // Constant pull from the belt, easing in at the end: 95 % of the way after `t`.
            let top = 1.25 * span / t;
            r.speed += (gap * 4.0 / t).clamp(-top, top) * dt;
        }
    }
    pub fn rpm(&self, rotor: usize) -> f32 {
        self.r[rotor].speed * 60.0 / TAU
    }
    pub fn angle(&self, rotor: usize) -> f32 {
        self.r[rotor].angle
    }
    /// Moves both rotors on by `n` samples and works out what the microphones hear from there.
    fn advance(&mut self, n: usize) {
        let g = 1.0 - (1.0 - self.glide).powi(n as i32);
        let (s, t) = (&mut self.now, &self.to);
        s.distance += (t.distance - s.distance) * g;
        s.spread += (t.spread - s.spread) * g;
        s.doppler += (t.doppler - s.doppler) * g;
        s.tremolo += (t.tremolo - s.tremolo) * g;
        s.reflect += (t.reflect - s.reflect) * g;
        s.balance += (t.balance - s.balance) * g;
        let s = self.now;
        let per_metre = self.sr / SOUND;
        let reflected: f32 = IMAGES.iter().map(|i| i.3 * i.3).sum();
        // The last factor makes up for the crossover and the limited horn.
        let keep = 1.13 / (1.0 + reflected * s.reflect * s.reflect).sqrt();
        for (k, r) in self.r.iter_mut().enumerate() {
            r.angle = (r.angle + r.dir * r.speed * n as f32 / self.sr).rem_euclid(TAU);
            for (level, to) in r.level.iter_mut().zip(self.even[k]) {
                *level += (to - *level) * g;
            }
            let share = if k == 0 { 1.0 + s.balance } else { 1.0 - s.balance }.min(1.0) * keep;
            let (rad, d) = (RADIUS[k], s.distance);
            let lost = [BEAM[k][0] * s.tremolo, BEAM[k][1] * s.tremolo];
            for way in 0..PATHS {
                let mic = if way < PATHS / 2 { -0.5 } else { 0.5 } * s.spread;
                let (angle, extra, gain, dull) = match (way % (PATHS / 2)).checked_sub(1) {
                    None => (mic, 0.0, share, 1.0),
                    Some(i) => {
                        let (mirrored, angle, ms, gain) = IMAGES[i];
                        (if mirrored { angle - mic } else { angle + mic }, ms * 0.001 * self.sr, share * s.reflect * gain, 0.6)
                    }
                };
                let cos = sin_turns((r.angle - angle) * (1.0 / TAU) + 0.25);
                let path = (d * d + rad * rad - 2.0 * d * rad * cos).sqrt();
                // Nearness raises the level as well, more so close up.
                let near = (1.0 + (d / path - 1.0) * s.tremolo) * gain;
                r.ways.at[way] = (self.base + extra + (path - d) * s.doppler * per_metre).max(1.0);
                r.ways.low[way] = near * beam(cos, lost[0]) * r.level[0];
                r.ways.high[way] = near * beam(cos, lost[1]) * r.level[1] * dull;
            }
        }
    }
    /// Plays `x` through the speaker and gives what the two microphones hear.
    pub fn process(&mut self, x: &[f32], out: &mut [[f32; CHUNK]; 2]) {
        self.play(x, out, STEP);
    }
    fn play(&mut self, x: &[f32], out: &mut [[f32; CHUNK]; 2], step: usize) {
        if !self.known {
            self.advance(0);
            self.known = true;
        }
        if std::mem::take(&mut self.stale) {
            self.r.iter_mut().for_each(|r| r.line.fill([0.0; 2]));
        }
        for from in (0..x.len()).step_by(step) {
            let n = step.min(x.len() - from);
            let mut part = [[0.0f32; STEP]; 2];
            for (i, x) in x[from..from + n].iter().enumerate() {
                let (lo, hi) = self.cross.tick(self.rumble.tick(*x));
                part[0][i] = self.voice.iter_mut().fold(hi, |v, f| f.tick(v));
                part[1][i] = lo;
            }
            let was = [self.r[0].ways, self.r[1].ways];
            self.advance(n);
            let over = 1.0 / n as f32;
            for ((r, was), part) in self.r.iter_mut().zip(was).zip(&part) {
                let mask = r.line.len() - 1;
                for (i, x) in part[..n].iter().enumerate() {
                    let low = r.split.tick_lp(*x);
                    r.line[(self.at + 1 + i) & mask] = [flush32(low), flush32(*x - low)];
                }
                let slope = |a: &[f32; PATHS], b: &[f32; PATHS]| std::array::from_fn::<f32, PATHS, _>(|w| (b[w] - a[w]) * over);
                let (da, dl, dh) = (slope(&was.at, &r.ways.at), slope(&was.low, &r.ways.low), slope(&was.high, &r.ways.high));
                for i in 0..n {
                    let (now, t) = (self.at + 1 + i, (i + 1) as f32);
                    let mut heard = [0.0f32; PATHS];
                    for w in 0..PATHS {
                        let at = was.at[w] + da[w] * t;
                        let whole = at as usize;
                        let f = at - whole as f32;
                        // The same Hermite curve as `DelayLine::read_cubic`, once for both parts.
                        let (f2, f3) = (f * f, f * f * f);
                        let k = [-0.5 * f + f2 - 0.5 * f3, 1.0 - 2.5 * f2 + 1.5 * f3, 0.5 * f + 2.0 * f2 - 1.5 * f3, 0.5 * (f3 - f2)];
                        let (gl, gh) = (was.low[w] + dl[w] * t, was.high[w] + dh[w] * t);
                        let mut y = 0.0;
                        for (j, k) in k.into_iter().enumerate() {
                            let [low, high] = r.line[(now + 1).wrapping_sub(whole + j) & mask];
                            y += k * (gl * low + gh * high);
                        }
                        heard[w] = y;
                    }
                    let (a, b) = heard.split_at(PATHS / 2);
                    out[0][from + i] += a.iter().sum::<f32>();
                    out[1][from + i] += b.iter().sum::<f32>();
                }
            }
            self.at = self.at.wrapping_add(n);
        }
    }
    /// Nobody listens or nothing goes in: only the rotors turn.
    pub fn idle(&mut self, n: usize) {
        self.advance(n);
        (self.known, self.stale) = (true, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Straight lines between exact positions, against an exact position for every sample.
    #[test]
    fn straight_lines_are_close_enough() {
        for hz in [300.0, 1000.0, 3000.0, 8000.0] {
            let render = |step: usize| -> Vec<f32> {
                let mut r = Rotors::new();
                r.prepare(48_000.0);
                r.set(Setup { distance: 0.5, spread: 2.0, doppler: 1.0, tremolo: 1.0, reflect: 0.5, balance: 0.0 }, true);
                r.set_tone(800.0, 14_000.0);
                r.turn([405.0, 342.0], [357.0, 302.0], 1.0, CHUNK, true);
                let mut all = vec![];
                for k in 0..900 {
                    let x: [f32; CHUNK] = std::array::from_fn(|i| (((k * CHUNK + i) as f64 * hz / 48_000.0).fract() * std::f64::consts::TAU).sin() as f32);
                    let mut out = [[0.0; CHUNK]; 2];
                    r.play(&x, &mut out, step);
                    all.extend_from_slice(&out[0]);
                }
                all.split_off(4_800)
            };
            let (exact, quick) = (render(1), render(STEP));
            let power = |x: &mut dyn Iterator<Item = f32>| x.map(|v| v * v).sum::<f32>();
            let error = 10.0 * (power(&mut exact.iter().zip(&quick).map(|(a, b)| a - b)) / power(&mut exact.iter().copied())).log10();
            println!("assert {hz} Hz at full speed: the shortcut is {error:.0} dB away");
            assert!(error < -60.0);
        }
    }
}
