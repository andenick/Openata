//! A bowed string at one internal rate, with the bow kept where a player would keep it.
//!
//! Two travelling waves meet under the bow. While it grips, the string moves with the hair; when the
//! pull gets too strong it lets go, slides back, and is caught again, once per period.

use ct_dsp::delay::hermite;
use ct_dsp::util::{Rng, flush32, sin_turns};
use std::f32::consts::TAU;

pub const RATE: f32 = 96_000.0;
/// Room for one period of 30 Hz.
const LONG: usize = 4096;

/// What the right hand and the left hand do during one chunk.
#[derive(Clone, Copy, Debug)]
pub struct Bow {
    pub hz: f32,
    /// Speed, 0 at rest, 1 fast, negative on the way back.
    pub speed: f32,
    /// 0 barely touching, 1 as hard as the string stands.
    pub force: f32,
    /// Distance from the bridge as a share of the string.
    pub place: f32,
    /// Treble kept at each trip: 0 gut, 1 steel.
    pub bright: f32,
    pub rosin: f32,
}

/// Follows the pitch the string really makes and tells the player how far off it is: the angle of
/// the output against an oscillator at the wanted pitch turns at the frequency error.
#[derive(Clone)]
struct Ear {
    phase: f32,
    re: [f32; 2],
    im: [f32; 2],
    last: (f32, f32),
    count: u32,
    /// Correction in octaves.
    fix: f32,
}
impl Ear {
    fn new() -> Self {
        Self { phase: 0.0, re: [0.0; 2], im: [0.0; 2], last: (0.0, 0.0), count: 0, fix: 0.0 }
    }
    /// Called every fourth step.
    #[inline]
    fn listen(&mut self, x: f32, hz: f32) {
        self.phase += hz * 4.0 / RATE;
        self.phase -= self.phase.floor();
        let (c, s) = (sin_turns(self.phase + 0.25), sin_turns(self.phase));
        let k = (hz * TAU * 0.12 * 4.0 / RATE).min(0.2);
        self.re[0] += k * (x * c - self.re[0]);
        self.im[0] -= k * (x * s + self.im[0]);
        self.re[1] += k * (self.re[0] - self.re[1]);
        self.im[1] += k * (self.im[0] - self.im[1]);
        self.count += 1;
        if self.count >= (2.0 * RATE / 4.0 / hz) as u32 + 1 {
            let (a, b) = (self.last, (self.re[1], self.im[1]));
            let (power, was) = (b.0 * b.0 + b.1 * b.1, a.0 * a.0 + a.1 * a.1);
            if power > 1e-6 && was > 1e-6 && power < 4.0 * was && was < 4.0 * power {
                let turn = (a.0 * b.1 - a.1 * b.0).atan2(a.0 * b.0 + a.1 * b.1) / TAU;
                let off = turn * RATE / (4.0 * self.count as f32 * hz);
                let k = (self.count as f32 * 4.0 / RATE / 0.06).min(0.35);
                self.fix = (self.fix - k * off * 1.4427).clamp(-0.08, 0.08);
            }
            self.last = b;
            self.count = 0;
        }
    }
}

#[derive(Clone)]
pub struct Bowed {
    /// Waves that left the bow towards the nut and towards the bridge.
    neck: Box<[f32; LONG]>,
    body: Box<[f32; LONG]>,
    at: usize,
    len: f32,
    place: f32,
    speed: f32,
    force: f32,
    lp: f32,
    grips: bool,
    ear: Ear,
    tick: u32,
    rng: Rng,
    noise: f32,
    out: [f32; 2],
    hist: [f32; 4],
    pos: f32,
    fresh: bool,
    /// Speed the string already has when the note starts.
    start: f32,
}

/// Friction at rest and at speed, and how fast it falls (J. Smith and J. Woodhouse, "The
/// tribology of rosin", 2000, simplified to a hyperbola).
const HOLD: f32 = 0.8;
const SLIDE: f32 = 0.3;
const FALL: f32 = 0.1;

/// How much faster the bow moves than it sounds.
pub fn hurry(speed: f32) -> f32 {
    1.0 + 0.25 / (speed.abs() + 0.1)
}

impl Bowed {
    pub fn new(seed: u64) -> Self {
        Self { neck: Box::new([0.0; LONG]), body: Box::new([0.0; LONG]), at: 0, len: 400.0, place: 0.12, speed: 0.0, force: 0.0, lp: 0.0, grips: true, ear: Ear::new(), tick: 0, rng: Rng::new(seed), noise: 0.0, out: [0.0; 2], hist: [0.0; 4], pos: 0.0, fresh: true, start: 0.0 }
    }
    /// Silence, except that the string already moves as if a bow of speed `start` had been on it.
    /// Real players need years to make a note speak at once; this is the shortcut.
    pub fn reset(&mut self, start: f32) {
        self.start = start;
        self.neck.fill(0.0);
        self.body.fill(0.0);
        (self.lp, self.grips, self.out, self.hist, self.fresh, self.speed) = (0.0, true, [0.0; 2], [0.0; 4], true, 0.0);
        self.ear = Ear::new();
    }
    #[inline]
    fn read(line: &[f32; LONG], at: usize, back: f32) -> f32 {
        let i = back as usize;
        let g = |k: usize| line[(at + LONG - k) & (LONG - 1)];
        hermite(g(i.max(1) - 1), g(i), g(i + 1), g(i + 2), back - i as f32)
    }
    /// The wave reaching the bridge `t` periods ago, 0..1, for the picture.
    pub fn period(&self, t: f32) -> f32 {
        Self::read(&self.body, self.at, (self.len * (self.place + t)).clamp(1.0, LONG as f32 - 8.0))
    }
    /// Adds one chunk to `out`.
    pub fn run(&mut self, b: &Bow, sr: f32, out: &mut [f32]) {
        let step = RATE / sr;
        let n = 1.0 / (out.len() as f32 * step);
        let hz = b.hz.clamp(30.0, 4500.0);
        let corner = (3000.0 * 4.0f32.powf(b.bright)).max(hz * 2.5);
        let a = (-TAU * corner / RATE).exp();
        let w = TAU * hz / RATE;
        let late = (a * w.sin()).atan2(1.0 - a * w.cos()) / w;
        let want = RATE / hz - late;
        // Keep the bow two steps clear of the bridge on the highest notes.
        let place = b.place.clamp(3.0 / want, 0.5);
        if self.fresh {
            (self.len, self.place, self.force, self.fresh) = (want, place, b.force, false);
            // The wave Helmholtz saw in 1863: a corner running round the string.
            let tall = 0.1 * self.start / place;
            let wave = |back: f32| 2.0 * tall * ((0.7 - back / want).rem_euclid(1.0) - 0.5);
            for k in 0..(want as usize + 4).min(LONG) {
                let i = (self.at + LONG - k) & (LONG - 1);
                self.body[i] = wave(k as f32);
                self.neck[i] = -wave(k as f32 + place * want);
            }
        }
        let (dl, dp, ds, df) = ((want - self.len) * n, (place - self.place) * n, (b.speed - self.speed) * n, (b.force - self.force) * n);
        // The string alone would ring for about a second.
        let keep = 10f32.powf(-3.0 / (hz * (0.35 + 90.0 / hz)));
        for o in out {
            self.pos += step;
            while self.pos >= 1.0 {
                self.pos -= 1.0;
                self.len += dl;
                self.place += dp;
                self.speed += ds;
                self.force += df;
                let len = (self.len * (1.0 - 0.693 * self.ear.fix)).min(LONG as f32 - 8.0);
                let near = len * self.place;
                let end = Self::read(&self.body, self.at, near - 1.0);
                self.lp = flush32(end + a * (self.lp - end));
                let left = -keep * self.lp;
                let right = -Self::read(&self.neck, self.at, len - near - 1.0);
                let free = left + right;
                let white = self.rng.bipolar();
                self.noise += 0.35 * (white - self.noise);
                // Rosin that hardly slides hardly changes its grip, and the corner washes out. So the
                // bow never crawls: slow strokes move faster than they sound.
                let hurry = hurry(self.speed);
                let v = self.touch(free, 0.2 * self.speed * hurry, b.rosin);
                self.at = (self.at + 1) & (LONG - 1);
                self.neck[self.at] = left + v - free;
                self.body[self.at] = right + v - free;
                // Near the bridge the same speed makes a taller wave; a player hears it even.
                let y = end * (0.35 + 5.0 * self.place) * 1.7 / hurry;
                if self.tick & 3 == 0 {
                    self.ear.listen(y, hz);
                }
                self.tick = self.tick.wrapping_add(1);
                self.out[0] += 0.73 * (y - self.out[0]);
                self.out[1] += 0.73 * (self.out[0] - self.out[1]);
                let h = self.hist;
                self.hist = [h[1], h[2], h[3], flush32(self.out[1])];
            }
            let h = &self.hist;
            *o += hermite(h[0], h[1], h[2], h[3], self.pos);
        }
        (self.len, self.place, self.speed, self.force) = (want, place, b.speed, b.force);
    }
    /// Speed of the string under the bow, given what it would be without. Solved exactly, with the
    /// memory that real friction has: what grips goes on gripping
    /// (M. McIntyre, J. Woodhouse, "On the fundamentals of bowed-string dynamics", Acustica 1979).
    #[inline]
    fn touch(&mut self, free: f32, bow: f32, rosin: f32) -> f32 {
        // Schelleng's limits (JASA 1973): more force than this and the string cannot let go in
        // time. Force is a share of it, so no setting chokes the note.
        let most = (bow.abs() + 0.004) / (self.place * (HOLD - SLIDE));
        let push = most * self.force * (1.0 + rosin * self.noise * if self.grips { 0.3 } else { 2.0 });
        if push < 1e-6 {
            return free;
        }
        let pull = bow - free;
        let d = pull.abs();
        if self.grips && d <= HOLD * push {
            return bow;
        }
        let q = d - push * SLIDE;
        let r = push * (HOLD - SLIDE) * FALL;
        let root = (FALL + q) * (FALL + q) - 4.0 * r;
        if root < 0.0 || q <= 0.0 {
            self.grips = true;
            return bow;
        }
        let slip = 0.5 * (q - FALL + root.sqrt());
        if slip <= 0.0 {
            self.grips = true;
            return bow;
        }
        self.grips = false;
        bow - slip.copysign(pull)
    }
}
