//! Two turning loudspeakers in a box, heard by two microphones.

use ct_dsp::{
    delay::DelayLine,
    filter::{Biquad, BiquadCoeffs, LinkwitzRiley4, OnePole},
};
use std::f32::consts::{PI, TAU};

/// Speed of sound, m/s.
const SOUND: f32 = 343.0;
/// Radius of the circle that the horn mouth and the drum's opening travel on, m.
pub const RADIUS: [f32; 2] = [0.19, 0.14];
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
/// Greatest pitch bend in cents.
pub fn bend(rpm: f32, rotor: usize, doppler: f32) -> f32 {
    1200.0 * (1.0 + rpm / 60.0 * TAU * RADIUS[rotor] * doppler / SOUND).log2()
}

/// Where each path from a rotor to a microphone stands is worked out once in this many samples and
/// moves in a straight line in between. A rotor turns by a degree at most in that time.
const EVERY: usize = 8;

/// One way from a rotor to a microphone: read point in the delay lines, gain of lows and of highs.
#[derive(Clone, Copy, Default)]
struct Path {
    now: [f32; 3],
    step: [f32; 3],
}

struct Rotor {
    /// Radians, and radians per second.
    angle: f32,
    speed: f32,
    /// +1 or -1: the two turn against each other.
    dir: f32,
    split: OnePole,
    low: DelayLine,
    high: DelayLine,
    level: [f32; 2],
    /// Per microphone: the direct way, then the reflections.
    paths: [[Path; 1 + IMAGES.len()]; 2],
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
    /// Samples until the paths are worked out again, and whether they have a past to move from.
    due: usize,
    fresh: bool,
    /// Level of the horn's direct sound at each microphone, and its pitch bend at the left.
    pub heard: [f32; 2],
    pub cents: f32,
}

impl Rotors {
    pub fn new() -> Self {
        let r = |dir| Rotor { angle: 0.0, speed: 0.0, dir, split: OnePole::new(), low: DelayLine::new(), high: DelayLine::new(), level: [1.0; 2], paths: Default::default() };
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
            due: 0,
            fresh: true,
            heard: [1.0; 2],
            cents: 0.0,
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
            r.low.prepare(sr, 9.0);
            r.high.prepare(sr, 9.0);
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
            r.low.reset();
            r.high.reset();
            r.angle = a;
        }
        self.now = self.to;
        (self.due, self.fresh) = (0, true);
    }
    pub fn set_tone(&mut self, crossover: f32, top: f32) {
        self.cross.set_freq(crossover);
        self.voice[2].set(BiquadCoeffs::matched_lowpass(self.sr, top, 0.75));
    }
    pub fn set(&mut self, s: Setup, snap: bool) {
        self.to = s;
        if snap {
            self.now = s;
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
    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        let g = self.glide;
        let (n, t) = (&mut self.now, &self.to);
        n.distance += (t.distance - n.distance) * g;
        n.spread += (t.spread - n.spread) * g;
        n.doppler += (t.doppler - n.doppler) * g;
        n.tremolo += (t.tremolo - n.tremolo) * g;
        n.reflect += (t.reflect - n.reflect) * g;
        n.balance += (t.balance - n.balance) * g;
        let (lo, hi) = self.cross.tick(self.rumble.tick(x));
        let horn = self.voice.iter_mut().fold(hi, |v, f| f.tick(v));
        for ((r, x), even) in self.r.iter_mut().zip([horn, lo]).zip(self.even) {
            let low = r.split.tick_lp(x);
            r.low.push(low);
            r.high.push(x - low);
            r.angle = (r.angle + r.dir * r.speed / self.sr).rem_euclid(TAU);
            for (level, to) in r.level.iter_mut().zip(even) {
                *level += (to - *level) * g;
            }
        }
        if self.due == 0 {
            self.due = EVERY;
            self.aim();
        }
        self.due -= 1;
        let heard = if self.now.reflect > 1e-3 { 1 + IMAGES.len() } else { 1 };
        let mut out = [0.0f32; 2];
        for r in &mut self.r {
            for (out, paths) in out.iter_mut().zip(&mut r.paths) {
                for p in paths.iter_mut() {
                    p.now = [0, 1, 2].map(|i| p.now[i] + p.step[i]);
                }
                for p in &paths[..heard] {
                    let [at, low, high] = p.now;
                    *out += low * r.low.read_cubic(at) + high * r.high.read_cubic(at);
                }
            }
        }
        (out[0], out[1])
    }
    /// Sends every path to where it has to be on the last of the next EVERY samples.
    fn aim(&mut self) {
        let s = self.now;
        let fresh = std::mem::take(&mut self.fresh);
        let reflected: f32 = IMAGES.iter().map(|i| i.3 * i.3).sum();
        // The last factor makes up for the crossover and the limited horn.
        let keep = 1.13 / (1.0 + reflected * s.reflect * s.reflect).sqrt();
        for (k, r) in self.r.iter_mut().enumerate() {
            let share = if k == 0 { 1.0 + s.balance } else { 1.0 - s.balance }.min(1.0) * keep;
            let (rad, d) = (RADIUS[k], s.distance);
            let lost = [BEAM[k][0] * s.tremolo, BEAM[k][1] * s.tremolo];
            let ahead = r.angle + r.dir * r.speed / self.sr * (EVERY - 1) as f32;
            for (m, paths) in r.paths.iter_mut().enumerate() {
                let mic = if m == 0 { -0.5 } else { 0.5 } * s.spread;
                for (i, p) in paths.iter_mut().enumerate() {
                    let (angle, extra, gain, dull) = if i == 0 {
                        (mic, 0.0, share, 1.0)
                    } else {
                        let (mirrored, angle, ms, gain) = IMAGES[i - 1];
                        (if mirrored { angle - mic } else { angle + mic }, ms * 0.001 * self.sr, share * s.reflect * gain, 0.6)
                    };
                    let (sin, cos) = (ahead - angle).sin_cos();
                    let path = (d * d + rad * rad - 2.0 * d * rad * cos).sqrt();
                    let at = self.base + extra + (path - d) * s.doppler * self.sr / SOUND;
                    // Nearness raises the level as well, more so close up.
                    let near = 1.0 + (d / path - 1.0) * s.tremolo;
                    let (a, b) = (near * beam(cos, lost[0]) * r.level[0], near * beam(cos, lost[1]) * r.level[1]);
                    let to = [at, gain * a, gain * dull * b];
                    if fresh {
                        p.now = to;
                    }
                    p.step = [0, 1, 2].map(|i| (to[i] - p.now[i]) / EVERY as f32);
                    if k == 0 && i == 0 {
                        self.heard[m] = b;
                        if m == 0 {
                            self.cents = -r.dir * r.speed * rad * sin * d / path * s.doppler / SOUND * 1731.2;
                        }
                    }
                }
            }
        }
    }
}
