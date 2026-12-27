//! Four ways to make a column of air speak, on one tube at one internal rate.
//!
//! The tube is a delay line: what the player does at the mouth travels to the bell, loses some
//! treble there and comes back. Everything runs at 96 kHz and is read out at the host's rate, so an
//! instrument is the same at every sample rate and its sharp edges alias little.

use ct_dsp::delay::hermite;
use ct_dsp::util::{Rng, fast_tanh, flush32, sin_turns};
use std::f32::consts::TAU;

pub const RATE: f32 = 96_000.0;
/// Longest tube, in samples: just under 24 Hz.
const LONG: usize = 4096;
const SHOCK: usize = 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Cylinder with a beating reed: hollow, odd harmonics (clarinet).
    Cane,
    /// Cone with a beating reed: full, reedy (saxophone, oboe).
    Cone,
    /// Air jet across an edge (flute, pan pipe).
    Jet,
    /// Lips on a cup (trumpet, trombone, horn).
    Lips,
}
impl Kind {
    pub const ALL: [Kind; 4] = [Self::Cane, Self::Cone, Self::Jet, Self::Lips];
}

/// What the player does during one chunk.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub hz: f32,
    /// 0 silent, about 0.2 softest note, 1 as hard as it goes.
    pub breath: f32,
    /// 0 loose lip, dark; 1 tight lip, bright and nasal.
    pub lip: f32,
    /// Where the treble leaves the tube: 0 mellow, 1 brilliant.
    pub bell: f32,
    /// Air noise.
    pub air: f32,
    /// The player singing into the tube.
    pub growl: f32,
    /// How much loud notes steepen into a blare.
    pub blare: f32,
}

/// Follows the pitch the tube really makes and tells the player how far off it is.
///
/// The output is multiplied by a complex oscillator at the wanted pitch and smoothed; the angle of
/// the result turns at the frequency error. Players do the same by ear, all the time.
#[derive(Clone)]
struct Ear {
    phase: f32,
    re: [f32; 2],
    im: [f32; 2],
    last: (f32, f32),
    count: u32,
    /// Correction of the tube length in octaves.
    pub fix: f32,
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
        // Narrow enough to ignore the neighbouring harmonics.
        let k = (hz * TAU * 0.12 * 4.0 / RATE).min(0.2);
        self.re[0] += k * (x * c - self.re[0]);
        self.im[0] -= k * (x * s + self.im[0]);
        self.re[1] += k * (self.re[0] - self.re[1]);
        self.im[1] += k * (self.im[0] - self.im[1]);
        self.count += 1;
        // Once per about two periods, compare angles.
        let every = (2.0 * RATE / 4.0 / hz) as u32 + 1;
        if self.count >= every {
            let (a, b) = (self.last, (self.re[1], self.im[1]));
            let (power, was) = (b.0 * b.0 + b.1 * b.1, a.0 * a.0 + a.1 * a.1);
            if power > 1e-6 && was > 1e-6 && power < 4.0 * was && was < 4.0 * power {
                let turn = (a.0 * b.1 - a.1 * b.0).atan2(a.0 * b.0 + a.1 * b.1) / TAU;
                let off = turn * RATE / (4.0 * self.count as f32 * hz);
                // Time constant of about 60 ms, whatever the pitch.
                let k = (self.count as f32 * 4.0 / RATE / 0.06).min(0.35);
                self.fix = (self.fix - k * off * 1.4427).clamp(-0.12, 0.12);
            }
            self.last = b;
            self.count = 0;
        }
    }
}

#[derive(Clone)]
pub struct Tube {
    kind: Kind,
    line: Box<[f32; LONG]>,
    at: usize,
    len: f32,
    /// Reflection at the bell.
    lp: f32,
    lp2: f32,
    low: f32,
    /// Reed or lip position and speed.
    y: f32,
    v: f32,
    /// Pressure in the mouthpiece one step ago.
    jet: f32,
    dc: [f32; 2],
    breath: f32,
    lip: f32,
    ear: Ear,
    tick: u32,
    hum: f32,
    rng: Rng,
    noise: f32,
    noise2: f32,
    out: [f32; 2],
    hist: [f32; 4],
    pos: f32,
    fresh: bool,
    /// Recent output, for the bend that loudness puts into it.
    shock: Box<[f32; SHOCK]>,
    body: f32,
}

impl Tube {
    pub fn new(seed: u64) -> Self {
        Self {
            kind: Kind::Cane,
            line: Box::new([0.0; LONG]),
            at: 0,
            len: 200.0,
            lp: 0.0,
            lp2: 0.0,
            low: 0.001,
            y: 0.0,
            v: 0.0,
            jet: 0.0,
            dc: [0.0; 2],
            breath: 0.0,
            lip: 0.5,
            ear: Ear::new(),
            tick: 0,
            hum: 0.0,
            rng: Rng::new(seed),
            noise: 0.0,
            noise2: 0.0,
            out: [0.0; 2],
            hist: [0.0; 4],
            pos: 0.0,
            fresh: true,
            shock: Box::new([0.0; SHOCK]),
            body: 0.0,
        }
    }
    pub fn reset(&mut self, kind: Kind) {
        self.kind = kind;
        self.line.fill(0.0);
        (self.lp, self.lp2, self.y, self.v, self.jet) = (0.0, 0.0, 0.0, 0.0, 0.0);
        (self.dc, self.out, self.hist, self.breath, self.fresh) = ([0.0; 2], [0.0; 2], [0.0; 4], 0.0, true);
        (self.body, self.low) = (0.0, 0.001);
        self.shock.fill(0.0);
        self.ear = Ear::new();
    }
    /// Starts the air moving at the note, so that soft notes speak at once instead of building up
    /// from nothing over a quarter of a second.
    fn tongue(&mut self, amount: f32) {
        let n = self.len as usize;
        let turns = if self.kind == Kind::Cane { 0.5 } else { 1.0 };
        for i in 0..n.min(LONG) {
            self.line[(self.at + LONG - i) & (LONG - 1)] = amount * sin_turns(turns * i as f32 / n as f32);
        }
    }
    /// One trip through the tube as it is now, 0..1, for the picture.
    pub fn trip(&self, t: f32) -> f32 {
        self.read((t * self.len).max(1.0))
    }
    /// Cents the ear is correcting by, for the tests.
    pub fn correction(&self) -> f32 {
        self.ear.fix * 1200.0
    }
    #[inline]
    fn read(&self, back: f32) -> f32 {
        let i = back as usize;
        let t = back - i as f32;
        let g = |k: usize| self.line[(self.at + LONG - k) & (LONG - 1)];
        hermite(g(i.max(1) - 1), g(i), g(i + 1), g(i + 2), t)
    }
    /// Adds one chunk to `out`.
    pub fn run(&mut self, b: &Blow, sr: f32, out: &mut [f32]) {
        let step = RATE / sr;
        let n = 1.0 / (out.len() as f32 * step);
        let hz = b.hz.clamp(24.0, 4200.0);
        // Reflection at the bell: a one-pole low-pass that must leave the played note alive.
        let corner = (700.0 * 7f32.powf(b.bell)).max(hz * (1.4 + 1.6 * b.bell));
        let a = (-TAU * corner / RATE).exp();
        let w = TAU * hz / RATE;
        let late = (a * w.sin()).atan2(1.0 - a * w.cos()) / w;
        // How much of the tube one trip is, and what the mouth end adds, found by measurement.
        let trip = match self.kind {
            Kind::Cane => 0.5,
            _ => 1.0,
        };
        let want = (trip * RATE / hz - late - 1.0).max(3.0);
        if self.fresh {
            (self.len, self.lip, self.fresh) = (want, b.lip, false);
            self.tongue(match self.kind {
                Kind::Cane => 0.12,
                Kind::Cone => 0.12,
                Kind::Jet => 0.45,
                Kind::Lips => 0.10,
            });
        }
        let (dl, db, dlip) = ((want - self.len) * n, (b.breath - self.breath) * n, (b.lip - self.lip) * n);
        // A player hums about a fifth below, never in tune.
        let hum = (hz * 0.66).clamp(70.0, 160.0) / RATE;
        let reed_w = TAU * (1700.0 + 1800.0 * b.lip).max(hz * 2.6).min(9000.0) / RATE;
        let lip_w = TAU * hz * (0.72 + 0.09 * b.lip) / RATE;
        let quick = (hz * 2.0).min(8000.0) * TAU / RATE;
        self.low = TAU * hz * 0.12 / RATE;
        // Loud sound travels faster where the pressure is high, so its waves lean over: up to a
        // sixteenth of a period here.
        let reach = (RATE / hz * 0.10 * b.blare).min(400.0);
        let bright = 1.0 - (-TAU * 700.0 / RATE).exp();
        for o in out {
            self.pos += step;
            while self.pos >= 1.0 {
                self.pos -= 1.0;
                self.len += dl;
                self.breath += db;
                self.lip += dlip;
                self.at = (self.at + 1) & (LONG - 1);
                let white = self.rng.bipolar();
                self.noise += 0.18 * (white - self.noise);
                self.noise2 += quick.min(0.5) * (self.noise - self.noise2);
                let mut blow = self.breath;
                if b.growl > 0.0 {
                    self.hum += hum;
                    self.hum -= self.hum.floor();
                    blow *= 1.0 + 0.5 * b.growl * sin_turns(self.hum);
                }
                let len = (self.len * (1.0 - 0.693 * self.ear.fix)).clamp(3.0, LONG as f32 - 8.0);
                let y = match self.kind {
                    Kind::Cane => self.cane(blow, b.air, a, len, reed_w),
                    Kind::Cone => self.cone(blow, b.air, a, len, reed_w),
                    Kind::Jet => self.flue(blow, b.air, a, len),
                    Kind::Lips => self.lips(blow, b.air, a, len, lip_w),
                };
                self.dc[0] += 0.0015 * (y - self.dc[0]);
                let y = y - self.dc[0];
                let y = self.outside(y, reach, bright);
                if self.tick & 3 == 0 {
                    self.ear.listen(y, hz);
                }
                self.tick = self.tick.wrapping_add(1);
                // Two gentle poles at 20 kHz before the slower host rate reads it.
                self.out[0] += 0.73 * (y - self.out[0]);
                self.out[1] += 0.73 * (self.out[0] - self.out[1]);
                let h = self.hist;
                self.hist = [h[1], h[2], h[3], flush32(self.out[1])];
            }
            let h = &self.hist;
            *o += hermite(h[0], h[1], h[2], h[3], self.pos);
        }
        (self.len, self.breath, self.lip) = (want, b.breath, b.lip);
    }
    /// From the bell to the ear: steepening in the bore (R. Msallam and others, "Physical model of
    /// the trombone including nonlinear propagation effects", 1997), then radiation, which favours
    /// treble.
    #[inline]
    fn outside(&mut self, y: f32, reach: f32, bright: f32) -> f32 {
        let at = self.at & (SHOCK - 1);
        self.shock[at] = y;
        let y = if reach > 0.05 {
            let back = reach * (1.0 - y.clamp(-1.0, 1.0)) + 1.0;
            let i = back as usize;
            let g = |k: usize| self.shock[(at + SHOCK - k) & (SHOCK - 1)];
            hermite(g(i - 1), g(i), g(i + 1), g(i + 2), back - i as f32)
        } else {
            y
        };
        self.body += bright * (y - self.body);
        // Pressure swings are not symmetrical in a real mouthpiece: a little of the square.
        let skew = match self.kind {
            Kind::Cane => 0.25,
            Kind::Jet => 0.7,
            _ => 0.0,
        };
        y + (y - self.body) + skew * y * y
    }
    /// Air through a slit of width `gap` between mouth pressure `m` and a tube whose wave coming
    /// back is `back`. `z` is 1 at the end of a tube, 0.5 in the middle of one. Solved exactly:
    /// `flow = gap sqrt(m - p)` with `p = 2 back z + z flow` is a quadratic in the root.
    #[inline]
    fn slit(m: f32, back: f32, gap: f32, z: f32) -> f32 {
        let q = m - back;
        let g = gap * z;
        let root = 0.5 * (-g + (g * g + 4.0 * q.abs()).sqrt());
        gap * root * q.signum()
    }
    /// The reed: a light spring that pressure pushes shut (P. Guillemain, J. Kergomard and
    /// T. Voinier, "Real-time synthesis of clarinet-like instruments using digital impedance
    /// models", JASA 2005). Pressures are in units of the pressure that closes it.
    #[inline]
    fn reed(&mut self, push: f32, w: f32) -> f32 {
        self.v += w * (-push - self.y) - w * 0.7 * self.v;
        self.y += w * self.v;
        (1.0 + self.y).max(0.0)
    }
    fn cane(&mut self, blow: f32, air: f32, a: f32, len: f32, w: f32) -> f32 {
        let end = self.read(len);
        self.lp = end + a * (self.lp - end);
        let back = -0.965 * self.lp;
        // The note speaks at a third of the closing pressure and gets reedy past a half.
        let m = 0.30 + 0.62 * blow;
        let m = m * (blow * 12.0).min(1.0) * (1.0 + 0.35 * air * self.noise);
        let gap = self.reed(m - self.jet, w) * (0.62 - 0.36 * self.lip);
        let flow = Self::slit(m, 2.0 * back, gap, 1.0);
        let p = 2.0 * back + flow;
        self.jet = p;
        self.line[self.at] = p - back;
        // Heard: what leaves the bell, plus a little of the tube through the open holes.
        (end + back) * 0.9 + 0.35 * end + 0.10 * air * self.noise * flow
    }
    /// A cone answers its reed at every harmonic, with the pressure in step, and lets steady
    /// pressure escape (A. Benade, "Fundamentals of Musical Acoustics", ch. 21).
    fn cone(&mut self, blow: f32, air: f32, a: f32, len: f32, w: f32) -> f32 {
        let end = self.read(len);
        self.lp = end + a * (self.lp - end);
        self.lp2 += self.low * (self.lp - self.lp2);
        let back = 0.94 * (self.lp - self.lp2);
        let m = 0.55 + 0.42 * blow;
        let m = m * (blow * 12.0).min(1.0) * (1.0 + 0.4 * air * self.noise);
        let gap = self.reed(m - self.jet, w) * (0.78 - 0.33 * self.lip);
        let flow = Self::slit(m, 2.0 * back, gap, 1.0);
        let p = 2.0 * back + flow;
        self.jet = p;
        self.line[self.at] = p - back;
        (end - back) * 1.1 + 0.4 * end + 0.10 * air * self.noise * flow
    }
    /// A jet of air swings across an edge and feeds the tube on one side of it. The swing follows
    /// the tube's own breathing, late by the time the jet needs to cross (N. Fletcher and T. Rossing,
    /// "The Physics of Musical Instruments", ch. 16). Half a period late, it pushes in step.
    fn flue(&mut self, blow: f32, air: f32, a: f32, len: f32) -> f32 {
        let end = self.read(len);
        self.lp = end + a * (self.lp - end);
        self.lp2 += self.low * (self.lp - self.lp2);
        let back = 0.82 * (self.lp - self.lp2);
        // Harder blowing makes a faster jet; a tight lip a shorter one.
        let late = len * (0.52 - 0.08 * self.lip - 0.06 * blow);
        let swing = self.read(late);
        let gust = air * (0.35 + 0.65 * blow) * self.noise * 1.2;
        let drive = 1.6 + 2.2 * blow;
        let lean = 0.10 + 0.8 * self.lip;
        let jet = fast_tanh(-swing * drive + lean + gust * 0.8);
        let level = (blow * 9.0).min(1.0) * 0.2;
        self.line[self.at] = back + level * jet;
        0.5 * end + 0.5 * gust * level
    }
    /// Lips are a heavier spring that the breath pushes open, tuned by the player close to the note
    /// (S. Adachi and M. Sato, "Trumpet sound simulation using a two-dimensional lip vibration
    /// model", JASA 1996, reduced to one dimension).
    fn lips(&mut self, blow: f32, air: f32, a: f32, len: f32, w: f32) -> f32 {
        let end = self.read(len);
        self.lp = end + a * (self.lp - end);
        self.lp2 += self.low * (self.lp - self.lp2);
        let back = 0.86 * (self.lp - self.lp2);
        let m = (0.25 + 1.1 * blow) * (blow * 12.0).min(1.0) * (1.0 + 0.25 * air * self.noise);
        // The lip swings at the note and opens towards the tube.
        self.v += w * ((m - self.jet) - self.y) - w * 0.1 * self.v;
        self.y += w * self.v;
        let gap = 0.9 * self.y.clamp(0.0, 1.6);
        let flow = Self::slit(m, 2.0 * back, gap * 0.8, 1.0);
        let p = 2.0 * back + flow;
        self.jet = p;
        self.line[self.at] = p - back;
        (end - back) * 1.2 + 0.35 * end + 0.06 * air * self.noise * flow
    }
}
