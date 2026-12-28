//! Four ways to make a column of air speak, on one tube at one internal rate.
//!
//! The tube is a delay line: what the player does at the mouth travels to the bell, loses some
//! treble there and comes back. Everything runs at 96 kHz and is read out at the host's rate, so an
//! instrument is the same at every sample rate and its sharp edges alias little.
//!
//! Pipes of one kind are computed four abreast, in step with each other: see [`run`].

use ct_dsp::delay::hermite;
use ct_dsp::util::{Rng, fast_tanh, flush32};
use std::f32::consts::TAU;

pub const RATE: f32 = 96_000.0;
/// Longest tube, in samples: just under 24 Hz.
const LONG: usize = 4096;
const SHOCK: usize = 1024;
/// Longest chunk.
pub const CHUNK: usize = 32;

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
#[derive(Clone, Copy)]
struct Ear {
    /// The oscillator, a pointer turned by a fixed angle.
    hand: (f32, f32),
    re: [f32; 2],
    im: [f32; 2],
    last: (f32, f32),
    count: u32,
    /// Correction of the tube length in octaves.
    fix: f32,
}
impl Ear {
    const NEW: Self = Self { hand: (1.0, 0.0), re: [0.0; 2], im: [0.0; 2], last: (0.0, 0.0), count: 0, fix: 0.0 };
    /// Compares angles, once per about two periods.
    fn judge(&mut self, hz: f32, most: f32) {
        let (a, b) = (self.last, (self.re[1], self.im[1]));
        let (power, was) = (b.0 * b.0 + b.1 * b.1, a.0 * a.0 + a.1 * a.1);
        if power > 1e-6 && was > 1e-6 && power < 4.0 * was && was < 4.0 * power {
            let turn = (a.0 * b.1 - a.1 * b.0).atan2(a.0 * b.0 + a.1 * b.1) / TAU;
            let off = turn * RATE / (4.0 * self.count as f32 * hz);
            // Time constant of about 60 ms, whatever the pitch.
            let k = (self.count as f32 * 4.0 / RATE / 0.06).min(0.35);
            self.fix = (self.fix - k * off * 1.4427).clamp(-most, most);
        }
        self.last = b;
        self.count = 0;
    }
}

#[derive(Clone)]
pub struct Tube {
    kind: Kind,
    line: Box<[f32; LONG]>,
    at: usize,
    len: f32,
    /// The loss at the twelfth, see [`Hole`].
    hole: [f32; 2],
    /// Reflection at the bell.
    lp: f32,
    lp2: f32,
    /// Reed or lip position and speed.
    y: f32,
    v: f32,
    /// Pressure in the mouthpiece one step ago.
    jet: f32,
    dc: f32,
    breath: f32,
    lip: f32,
    ear: Ear,
    hum: f32,
    rng: Rng,
    noise: f32,
    out: [f32; 2],
    hist: [f32; 4],
    fresh: bool,
    /// What the player does in this chunk, and what is heard of it.
    pub blow: Blow,
    pub heard: [f32; CHUNK],
    /// Recent output, for the bend that loudness puts into it.
    shock: Box<[f32; SHOCK]>,
    body: f32,
}

impl Tube {
    pub fn new(seed: u64) -> Self {
        Self::with(Box::new([0.0; LONG]), Box::new([0.0; SHOCK]), seed)
    }
    /// As new, in the memory it has: resets come on the audio thread.
    pub fn renewed(mut self, seed: u64) -> Self {
        self.line.fill(0.0);
        self.shock.fill(0.0);
        Self::with(self.line, self.shock, seed)
    }
    fn with(line: Box<[f32; LONG]>, shock: Box<[f32; SHOCK]>, seed: u64) -> Self {
        Self {
            kind: Kind::Cane,
            line,
            at: 0,
            len: 200.0,
            hole: [0.0; 2],
            lp: 0.0,
            lp2: 0.0,
            y: 0.0,
            v: 0.0,
            jet: 0.0,
            dc: 0.0,
            breath: 0.0,
            lip: 0.5,
            ear: Ear::NEW,
            hum: 0.0,
            rng: Rng::new(seed),
            noise: 0.0,
            out: [0.0; 2],
            hist: [0.0; 4],
            fresh: true,
            blow: Blow { hz: 220.0, breath: 0.3, lip: 0.5, bell: 0.5, air: 0.0, growl: 0.0, blare: 0.0 },
            heard: [0.0; CHUNK],
            shock,
            body: 0.0,
        }
    }
    pub fn reset(&mut self, kind: Kind) {
        self.kind = kind;
        self.line.fill(0.0);
        (self.lp, self.lp2, self.y, self.v, self.jet) = (0.0, 0.0, 0.0, 0.0, 0.0);
        (self.dc, self.out, self.hist, self.breath, self.fresh) = (0.0, [0.0; 2], [0.0; 4], 0.0, true);
        (self.body, self.hole) = (0.0, [0.0; 2]);
        self.shock.fill(0.0);
        self.ear = Ear::NEW;
    }
    /// Starts the air moving at the note, so that soft notes speak at once instead of building up
    /// from nothing over a quarter of a second.
    fn tongue(&mut self, amount: f32) {
        let n = self.len as usize;
        let turns = if self.kind == Kind::Cane { 0.5 } else { 1.0 };
        // A pointer turned step by step: a section striking a low chord fills some 20,000 samples in one block.
        let (sin, cos) = (std::f64::consts::TAU * turns / n as f64).sin_cos();
        let (mut c, mut s) = (amount as f64, 0.0);
        for i in 0..n.min(LONG) {
            self.line[(self.at + LONG - i) & (LONG - 1)] = s as f32;
            (c, s) = (c * cos - s * sin, s * cos + c * sin);
        }
    }
    /// The wave that left the mouth `t` periods ago, 0..1, for the picture.
    pub fn period(&self, t: f32) -> f32 {
        let trips = if self.kind == Kind::Cane { 2.0 } else { 1.0 };
        self.read((t * trips * self.len).clamp(1.0, LONG as f32 - 8.0))
    }
    #[inline]
    fn read(&self, back: f32) -> f32 {
        let i = back as usize;
        let t = back - i as f32;
        let g = |k: usize| self.line[(self.at + LONG - k) & (LONG - 1)];
        hermite(g(i.max(1) - 1), g(i), g(i + 1), g(i + 2), t)
    }
    pub fn kind(&self) -> Kind {
        self.kind
    }
}

/// Where all pipes are between two samples of the host, and how many steps they have made. They share it, so that
/// they can be computed side by side.
#[derive(Clone, Copy, Default)]
pub struct Clock {
    at: f32,
    steps: u32,
}

/// Sine of a phase in -0.5..=0.5 turns.
#[inline(always)]
fn sine(t: f32) -> f32 {
    let t = if t > 0.25 { 0.5 - t } else if t < -0.25 { -0.5 - t } else { t };
    let x = t * TAU;
    let x2 = x * x;
    x * (1.0 + x2 * (-1.0 / 6.0 + x2 * (1.0 / 120.0 + x2 * (-1.0 / 5040.0 + x2 * (1.0 / 362_880.0)))))
}

/// Air through a slit of width `gap` between mouth pressure `m` and a tube whose wave coming back is half of `back`.
/// Solved exactly: `flow = gap sqrt(m - p)` with `p = back + flow` is a quadratic in the root.
#[inline(always)]
fn slit(m: f32, back: f32, gap: f32) -> f32 {
    let q = m - back;
    (gap * 0.5 * ((gap * gap + 4.0 * q.abs()).sqrt() - gap)).copysign(q)
}

/// A small loss at three times the note, on every trip through the clarinet.
///
/// A cylinder answers its reed at the twelfth almost as readily as at the note itself. Without this the twelfth took
/// over within a fifth of a second at medium lip and breath, on some keys only: a wrong note under the finger. With
/// 1.5 dB there it never pays. A real clarinet has uneven walls and tone holes to the same effect.
#[derive(Clone, Copy, Default)]
struct Hole {
    b0: f32,
    b1: f32,
    b2: f32,
    a2: f32,
}
impl Hole {
    /// Parts of a period by which it delays the note itself.
    const LATE: f32 = 0.0040;
    /// From the sine and cosine of the note's angle per step.
    fn new(sin: f32, cos: f32) -> Self {
        // 1.5 dB, two fifths of an octave to either side.
        const DEEP: f32 = 0.9173;
        const Q: f32 = 2.5;
        let (sin3, cos3) = (sin * (3.0 - 4.0 * sin * sin), cos * (4.0 * cos * cos - 3.0));
        let wide = sin3 / (2.0 * Q);
        let all = 1.0 / (1.0 + wide / DEEP);
        Self { b0: (1.0 + wide * DEEP) * all, b1: -2.0 * cos3 * all, b2: (1.0 - wide * DEEP) * all, a2: (1.0 - wide / DEEP) * all }
    }
}

/// One number for every pipe in a group.
type Row<const W: usize> = [f32; W];
/// What the ends of the pipes are doing.
struct Mouths<const W: usize> {
    lp: Row<W>,
    lp2: Row<W>,
    y: Row<W>,
    v: Row<W>,
    jet: Row<W>,
}

/// Blows `W` pipes of one kind for `n` samples, each as its `blow` says, into its `heard`.
///
/// All loops over `i` do the same to every pipe, which processors do in one go. A pipe alone takes the same code with
/// a width of one.
#[allow(clippy::needless_range_loop)] // rows of numbers, worked on side by side
pub fn run<const W: usize>(pipes: &mut [&mut Tube; W], clock: Clock, sr: f32, n: usize) -> Clock {
    const Z: f32 = 0.0;
    let step = RATE / sr;
    let per = 1.0 / (n as f32 * step);
    let kind = pipes[0].kind;
    // How much of the tube one trip is.
    let trip = if kind == Kind::Cane { 0.5 } else { 1.0 };
    let bright = 1.0 - (-TAU * 700.0 / RATE).exp();
    let (mut a, mut want, mut dl, mut db, mut dlip) = ([Z; W], [Z; W], [Z; W], [Z; W], [Z; W]);
    let (mut hum_step, mut stiff, mut low, mut reach) = ([Z; W], [Z; W], [Z; W], [Z; W]);
    let (mut turn_c, mut turn_s, mut keen, mut hz) = ([Z; W], [Z; W], [Z; W], [Z; W]);
    let mut every = [0u32; W];
    let (mut hole, mut firm) = ([Hole::default(); W], [Z; W]);
    // How far a player pulls a note into tune, in octaves. A loose reed drags a clarinet down by almost two semitones.
    let most = if kind == Kind::Cane { 0.25 } else { 0.12 };
    for (i, p) in pipes.iter_mut().enumerate() {
        let b = p.blow;
        hz[i] = b.hz.clamp(24.0, 4200.0);
        let hz = hz[i];
        // Reflection at the bell: a one-pole low-pass that must leave the played note alive.
        let corner = (700.0 * 7f32.powf(b.bell)).max(hz * (1.4 + 1.6 * b.bell));
        a[i] = (-TAU * corner / RATE).exp();
        let w = TAU * hz / RATE;
        let (sin, cos) = w.sin_cos();
        let mut late = (a[i] * sin).atan2(1.0 - a[i] * cos) / w;
        if kind == Kind::Cane {
            hole[i] = Hole::new(sin, cos);
            late += Hole::LATE * RATE / hz;
            // What a dark bell keeps from coming back, the breath has to make good, or high soft notes stay silent.
            firm[i] = 0.8 * (1.0 - (1.0 - a[i]) / (1.0 + a[i] * a[i] - 2.0 * a[i] * cos).sqrt());
        }
        // What the mouth end adds, found by measurement.
        want[i] = (trip * RATE / hz - late - 1.0).max(3.0);
        if p.fresh {
            (p.len, p.lip, p.fresh) = (want[i], b.lip, false);
            p.tongue(match kind {
                Kind::Cane => 0.12,
                Kind::Cone => 0.3,
                Kind::Jet => 0.45,
                Kind::Lips => 0.10,
            });
        }
        (dl[i], db[i], dlip[i]) = ((want[i] - p.len) * per, (b.breath - p.breath) * per, (b.lip - p.lip) * per);
        // A player hums about a fifth below, never in tune.
        hum_step[i] = (hz * 0.66).clamp(70.0, 160.0) / RATE;
        stiff[i] = if kind == Kind::Lips { TAU * hz * (0.72 + 0.09 * b.lip) } else { TAU * (1700.0 + 1800.0 * b.lip).max(hz * 2.6).min(9000.0) } / RATE;
        low[i] = TAU * hz * 0.12 / RATE;
        // Loud sound travels faster where the pressure is high, so its waves lean over: up to a
        // sixteenth of a period here.
        reach[i] = (RATE / hz * 0.10 * b.blare).min(400.0);
        let (sin, cos) = (std::f64::consts::TAU * hz as f64 * 4.0 / RATE as f64).sin_cos();
        (turn_c[i], turn_s[i]) = (cos as f32, sin as f32);
        // Narrow enough to ignore the neighbouring harmonics.
        keen[i] = (hz * TAU * 0.12 * 4.0 / RATE).min(0.2);
        every[i] = (2.0 * RATE / 4.0 / hz) as u32 + 1;
    }
    let row = |f: fn(&Tube) -> f32| -> Row<W> { std::array::from_fn(|i| f(&*pipes[i])) };
    let (air, growl) = (row(|p| p.blow.air), row(|p| p.blow.growl));
    let (mut len, mut breath, mut lip) = (row(|p| p.len), row(|p| p.breath), row(|p| p.lip));
    let mut ends = Mouths { lp: row(|p| p.lp), lp2: row(|p| p.lp2), y: row(|p| p.y), v: row(|p| p.v), jet: row(|p| p.jet) };
    let (mut noise, mut hum, mut dc, mut body) = (row(|p| p.noise), row(|p| p.hum), row(|p| p.dc), row(|p| p.body));
    let (mut hole0, mut hole1) = (row(|p| p.hole[0]), row(|p| p.hole[1]));
    let (mut o0, mut o1) = (row(|p| p.out[0]), row(|p| p.out[1]));
    let mut hist = [row(|p| p.hist[0]), row(|p| p.hist[1]), row(|p| p.hist[2]), row(|p| p.hist[3])];
    let (mut hand_c, mut hand_s) = (row(|p| p.ear.hand.0), row(|p| p.ear.hand.1));
    let (mut re0, mut re1, mut im0, mut im1) = (row(|p| p.ear.re[0]), row(|p| p.ear.re[1]), row(|p| p.ear.im[0]), row(|p| p.ear.im[1]));
    // How far the ear has the tube shortened.
    let mut fix = row(|p| 1.0 - 0.693 * p.ear.fix);
    let (sings, leans) = (growl.iter().any(|g| *g > 0.0), reach.iter().any(|r| *r > 0.05));
    let skew = match kind {
        Kind::Cane => 0.25,
        Kind::Jet => 0.7,
        _ => 0.0,
    };
    let Clock { at: mut pos, mut steps } = clock;
    let mut heard = [[Z; W]; CHUNK];
    for heard in &mut heard[..n.min(CHUNK)] {
        pos += step;
        while pos >= 1.0 {
            pos -= 1.0;
            let (mut blow, mut back) = ([Z; W], [Z; W]);
            let mut white = [Z; W];
            for (i, p) in pipes.iter_mut().enumerate() {
                p.at = (p.at + 1) & (LONG - 1);
                white[i] = p.rng.bipolar();
            }
            for i in 0..W {
                len[i] += dl[i];
                breath[i] += db[i];
                lip[i] += dlip[i];
                noise[i] += 0.18 * (white[i] - noise[i]);
                blow[i] = breath[i];
                back[i] = (len[i] * fix[i]).clamp(3.0, LONG as f32 - 8.0);
            }
            if sings {
                for i in 0..W {
                    hum[i] += hum_step[i];
                    hum[i] -= if hum[i] > 0.5 { 1.0 } else { 0.0 };
                    blow[i] *= 1.0 + 0.5 * growl[i] * sine(hum[i]);
                }
            }
            let end = read(pipes, &back);
            let mut y = [Z; W];
            let mut send = [Z; W];
            let e = &mut ends;
            let mut home = end;
            if kind == Kind::Cane {
                for i in 0..W {
                    let h = hole[i];
                    home[i] = h.b0 * end[i] + hole0[i];
                    hole0[i] = h.b1 * (end[i] - home[i]) + hole1[i];
                    hole1[i] = h.b2 * end[i] - h.a2 * home[i];
                }
            }
            for i in 0..W {
                e.lp[i] = home[i] + a[i] * (e.lp[i] - home[i]);
            }
            match kind {
                // The reed: a light spring that pressure pushes shut (P. Guillemain, J. Kergomard and
                // T. Voinier, "Real-time synthesis of clarinet-like instruments using digital impedance
                // models", JASA 2005). Pressures are in units of the pressure that closes it.
                Kind::Cane => {
                    for i in 0..W {
                        let back = -0.965 * e.lp[i];
                        // The note speaks at a third of the closing pressure and gets reedy past a half.
                        let m = 0.31 + 0.05 * lip[i] + 0.60 * blow[i] + firm[i] * (1.0 - blow[i]).max(0.0);
                        let m = m * (blow[i] * 12.0).min(1.0) * (1.0 + 0.35 * air[i] * noise[i]);
                        e.v[i] += stiff[i] * (e.jet[i] - m - e.y[i]) - stiff[i] * 0.7 * e.v[i];
                        e.y[i] += stiff[i] * e.v[i];
                        let gap = (1.0 + e.y[i]).max(0.0) * (0.62 - 0.36 * lip[i]);
                        let flow = slit(m, 2.0 * back, gap);
                        e.jet[i] = 2.0 * back + flow;
                        send[i] = back + flow;
                        // Heard: what leaves the bell, plus a little of the tube through the open holes.
                        y[i] = (end[i] + back) * 0.9 + 0.35 * end[i] + 0.10 * air[i] * noise[i] * flow;
                    }
                }
                // A cone answers its reed at every harmonic, with the pressure in step, and lets steady
                // pressure escape (A. Benade, "Fundamentals of Musical Acoustics", ch. 21).
                Kind::Cone => {
                    for i in 0..W {
                        e.lp2[i] += low[i] * (e.lp[i] - e.lp2[i]);
                        let back = 0.94 * (e.lp[i] - e.lp2[i]);
                        let m = 0.60 + 0.37 * blow[i];
                        let m = m * (blow[i] * 12.0).min(1.0) * (1.0 + 0.4 * air[i] * noise[i]);
                        e.v[i] += stiff[i] * (e.jet[i] - m - e.y[i]) - stiff[i] * 0.7 * e.v[i];
                        e.y[i] += stiff[i] * e.v[i];
                        let gap = (1.0 + e.y[i]).max(0.0) * (0.62 - 0.24 * lip[i]);
                        let flow = slit(m, 2.0 * back, gap);
                        e.jet[i] = 2.0 * back + flow;
                        send[i] = back + flow;
                        y[i] = (end[i] - back) * 1.1 + 0.4 * end[i] + 0.10 * air[i] * noise[i] * flow;
                    }
                }
                // A jet of air swings across an edge and feeds the tube on one side of it. The swing follows
                // the tube's own breathing, late by the time the jet needs to cross (N. Fletcher and T. Rossing,
                // "The Physics of Musical Instruments", ch. 16). Half a period late, it pushes in step.
                Kind::Jet => {
                    let mut late = [Z; W];
                    for i in 0..W {
                        // Harder blowing makes a faster jet; a tight lip a shorter one.
                        late[i] = back[i] * (0.52 - 0.05 * lip[i] - 0.04 * blow[i]);
                    }
                    let swing = read(pipes, &late);
                    for i in 0..W {
                        e.lp2[i] += low[i] * (e.lp[i] - e.lp2[i]);
                        let back = 0.82 * (e.lp[i] - e.lp2[i]);
                        let gust = air[i] * (0.35 + 0.65 * blow[i]) * noise[i] * 1.2;
                        let jet = fast_tanh(-swing[i] * (1.8 + 2.0 * blow[i]) + 0.10 + 0.55 * lip[i] + gust * 0.8);
                        let level = (blow[i] * 9.0).min(1.0) * 0.2;
                        send[i] = back + level * jet;
                        y[i] = 0.5 * end[i] + 0.5 * gust * level;
                    }
                }
                // Lips are a heavier spring that the breath pushes open, tuned by the player close to the note
                // (S. Adachi and M. Sato, "Trumpet sound simulation using a two-dimensional lip vibration
                // model", JASA 1996, reduced to one dimension).
                Kind::Lips => {
                    for i in 0..W {
                        e.lp2[i] += low[i] * (e.lp[i] - e.lp2[i]);
                        let back = 0.86 * (e.lp[i] - e.lp2[i]);
                        let m = (0.25 + 1.1 * blow[i]) * (blow[i] * 12.0).min(1.0) * (1.0 + 0.25 * air[i] * noise[i]);
                        // The lip swings at the note and opens towards the tube.
                        e.v[i] += stiff[i] * ((m - e.jet[i]) - e.y[i]) - stiff[i] * 0.1 * e.v[i];
                        e.y[i] += stiff[i] * e.v[i];
                        let flow = slit(m, 2.0 * back, 0.72 * e.y[i].clamp(0.0, 1.6));
                        e.jet[i] = 2.0 * back + flow;
                        send[i] = back + flow;
                        y[i] = (end[i] - back) * 1.2 + 0.35 * end[i] + 0.06 * air[i] * noise[i] * flow;
                    }
                }
            }
            for i in 0..W {
                dc[i] += 0.0015 * (y[i] - dc[i]);
                y[i] -= dc[i];
            }
            // From the bell to the ear: steepening in the bore (R. Msallam and others, "Physical model of
            // the trombone including nonlinear propagation effects", 1997), then radiation, which favours
            // treble.
            for (i, p) in pipes.iter_mut().enumerate() {
                p.line[p.at] = send[i];
                p.shock[p.at & (SHOCK - 1)] = y[i];
            }
            if leans {
                let mut back = [Z; W];
                for i in 0..W {
                    back[i] = reach[i] * (1.0 - y[i].clamp(-1.0, 1.0)) + 1.0;
                }
                let bent = taps(&back, |i, k| pipes[i].shock[(pipes[i].at + SHOCK - k) & (SHOCK - 1)]);
                for i in 0..W {
                    y[i] = if reach[i] > 0.05 { bent[i] } else { y[i] };
                }
            }
            for i in 0..W {
                body[i] += bright * (y[i] - body[i]);
                // Pressure swings are not symmetrical in a real mouthpiece: a little of the square.
                y[i] = y[i] + (y[i] - body[i]) + skew * y[i] * y[i];
            }
            if steps & 3 == 0 {
                for i in 0..W {
                    let (c, s) = (hand_c[i] * turn_c[i] - hand_s[i] * turn_s[i], hand_c[i] * turn_s[i] + hand_s[i] * turn_c[i]);
                    // Rounding must not make the pointer longer or shorter.
                    let fit = 1.5 - 0.5 * (c * c + s * s);
                    (hand_c[i], hand_s[i]) = (c * fit, s * fit);
                    re0[i] += keen[i] * (y[i] * hand_c[i] - re0[i]);
                    im0[i] -= keen[i] * (y[i] * hand_s[i] + im0[i]);
                    re1[i] += keen[i] * (re0[i] - re1[i]);
                    im1[i] += keen[i] * (im0[i] - im1[i]);
                }
                for (i, p) in pipes.iter_mut().enumerate() {
                    p.ear.count += 1;
                    if p.ear.count >= every[i] {
                        (p.ear.re[1], p.ear.im[1]) = (re1[i], im1[i]);
                        p.ear.judge(hz[i], most);
                        fix[i] = 1.0 - 0.693 * p.ear.fix;
                    }
                }
            }
            steps = steps.wrapping_add(1);
            // Two gentle poles at 20 kHz before the slower host rate reads it.
            for i in 0..W {
                o0[i] += 0.73 * (y[i] - o0[i]);
                o1[i] += 0.73 * (o0[i] - o1[i]);
            }
            hist = [hist[1], hist[2], hist[3], o1];
        }
        for i in 0..W {
            heard[i] = hermite(hist[0][i], hist[1][i], hist[2][i], hist[3][i], pos);
        }
    }
    for (i, p) in pipes.iter_mut().enumerate() {
        (p.len, p.breath, p.lip) = (want[i], p.blow.breath, p.blow.lip);
        (p.lp, p.lp2, p.y, p.v, p.jet) = (flush32(ends.lp[i]), flush32(ends.lp2[i]), flush32(ends.y[i]), flush32(ends.v[i]), flush32(ends.jet[i]));
        (p.noise, p.hum, p.dc, p.body) = (noise[i], hum[i], flush32(dc[i]), flush32(body[i]));
        (p.out, p.hist) = ([flush32(o0[i]), flush32(o1[i])], std::array::from_fn(|k| flush32(hist[k][i])));
        p.hole = [flush32(hole0[i]), flush32(hole1[i])];
        p.ear.hand = (hand_c[i], hand_s[i]);
        (p.ear.re, p.ear.im) = ([re0[i], re1[i]], [im0[i], im1[i]]);
        for (o, h) in p.heard.iter_mut().zip(&heard) {
            *o = h[i];
        }
    }
    Clock { at: pos, steps }
}
/// What went into every pipe `back` steps ago.
#[inline(always)]
fn read<const W: usize>(pipes: &[&mut Tube; W], back: &Row<W>) -> Row<W> {
    // The newest sample is not written yet when this is called, so the shortest way back is one step.
    taps(back, |i, k| pipes[i].line[(pipes[i].at + LONG - k) & (LONG - 1)])
}
/// Cubic interpolation of `get(pipe, steps back)` in every pipe.
#[inline(always)]
fn taps<const W: usize>(back: &Row<W>, get: impl Fn(usize, usize) -> f32) -> Row<W> {
    let (mut x, mut t) = ([[0.0; W]; 4], [0.0; W]);
    for i in 0..W {
        let whole = (back[i] as i32).max(1) as usize;
        t[i] = back[i] - whole as f32;
        for (k, x) in x.iter_mut().enumerate() {
            x[i] = get(i, whole + k - 1);
        }
    }
    let mut out = [0.0; W];
    for i in 0..W {
        out[i] = hermite(x[0][i], x[1][i], x[2][i], x[3][i], t[i]);
    }
    out
}
