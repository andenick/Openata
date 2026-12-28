//! A round skin under a hand: its modes, the strokes, and the head that sounds.

use ct_core::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::util::{Rng, fast_tanh, sin_turns, smoothstep};

/// Skin modes, then the air inside the drum: as many as a processor adds side by side.
pub const MODES: usize = 16;
pub const AIR: usize = 15;
const LANES: usize = MODES;
/// Nodal diameters and zeros of the Bessel function for each mode of a round membrane.
///
/// The last three move only a narrow band along the rim. Nothing but a slap is narrow enough to
/// find them there, and they are what makes it ring out where an open tone has nothing.
pub const SKIN: [(u8, f32); 15] = [
    (0, 2.4048),
    (1, 3.8317),
    (2, 5.1356),
    (0, 5.5201),
    (3, 6.3802),
    (1, 7.0156),
    (4, 7.5883),
    (2, 8.4172),
    (0, 8.6537),
    (5, 8.7715),
    (3, 9.7610),
    (6, 9.9361),
    (12, 16.6982),
    (17, 22.1725),
    (23, 28.6402),
];
/// Where the same modes go when paste in the middle tunes the skin (Raman 1934).
const TUNED: [f32; 15] = [1.0, 2.0, 3.0, 3.0, 4.0, 4.0, 5.0, 5.0, 5.0, 6.0, 6.0, 7.0, 7.0, 9.0, 12.0];

/// Frequency of a mode over the fundamental: plain skin at 0, whole numbers at 1.
pub fn ratio(k: usize, skin: f32) -> f32 {
    if k == AIR {
        return 0.5;
    }
    let plain = SKIN[k].1 / SKIN[0].1;
    plain * (TUNED[k] / plain).powf(skin)
}
/// How long a mode rings against the fundamental.
pub fn ring_of(k: usize, skin: f32) -> f32 {
    ratio(k, skin).max(1.0).powf(-1.05 + 0.5 * skin)
}
/// Bessel function of the first kind, from its integral. Exact for these arguments.
pub fn bessel(m: u8, x: f32) -> f32 {
    let n = 96;
    (0..n).map(|i| {
        let t = i as f32 / n as f32 * std::f32::consts::TAU;
        (m as f32 * t - x * t.sin()).cos()
    })
    .sum::<f32>()
        / n as f32
}

const RADII: usize = 33;
/// Height of every mode along the radius, all scaled to the same energy.
pub struct Shapes([[f32; RADII]; 15]);
impl Shapes {
    pub fn new() -> Self {
        Self(SKIN.map(|(m, z)| {
            let size = bessel(m + 1, z).abs();
            std::array::from_fn(|i| bessel(m, z * i as f32 / (RADII - 1) as f32) / size)
        }))
    }
    pub fn at(&self, k: usize, r: f32) -> f32 {
        let x = r.clamp(0.0, 1.0) * (RADII - 1) as f32;
        let i = (x as usize).min(RADII - 2);
        self.0[k][i] + (x - i as f32) * (self.0[k][i + 1] - self.0[k][i])
    }
    /// How strongly a hand of width `w` at radius `r` moves mode `k`.
    pub fn hit(&self, k: usize, r: f32, w: f32) -> f32 {
        self.at(k, r) * (-0.5 * (SKIN[k].1 * w).powi(2)).exp()
    }
}

pub const BASS: usize = 0;
pub const OPEN: usize = 1;
pub const CRACK: usize = 2;
pub const MUTE: usize = 3;

/// What a hand does to the skin.
#[derive(Clone, Copy)]
pub struct Stroke {
    pub r: f32,
    pub w: f32,
    /// Contact time on a 200 Hz drum.
    pub ms: f32,
    pub amp: f32,
    pub noise: f32,
    pub noise_ms: f32,
    pub air: f32,
    /// Ring of the fundamental, and of everything, against a free skin.
    pub low: f32,
    pub all: f32,
    pub semis: f32,
}
impl Stroke {
    const ALL: [Stroke; 4] = [
        Stroke { r: 0.08, w: 0.24, ms: 3.4, amp: 1.15, noise: 0.14, noise_ms: 6.0, air: 1.2, low: 0.8, all: 0.8, semis: 0.0 },
        Stroke { r: 0.70, w: 0.10, ms: 1.3, amp: 1.0, noise: 0.28, noise_ms: 5.0, air: 0.25, low: 1.0, all: 1.0, semis: 0.0 },
        Stroke { r: 0.90, w: 0.03, ms: 0.35, amp: 1.0, noise: 2.9, noise_ms: 20.0, air: 0.05, low: 0.22, all: 0.5, semis: 0.35 },
        Stroke { r: 0.62, w: 0.15, ms: 2.2, amp: 0.75, noise: 0.30, noise_ms: 5.0, air: 0.1, low: 0.9, all: 0.14, semis: 0.5 },
    ];
    /// A mixture. Neighbouring strokes blend, so that playing across a border has no jump.
    pub fn blend(w: [f32; 4], place: f32) -> Stroke {
        let mix = |f: fn(&Stroke) -> f32| Self::ALL.iter().zip(w).map(|(s, w)| f(s) * w).sum::<f32>();
        let shift = place - Self::ALL[OPEN].r;
        Stroke {
            r: (mix(|s| s.r) + shift * (w[OPEN] + w[MUTE] + 0.3 * w[CRACK])).clamp(0.0, 0.96),
            w: mix(|s| s.w),
            ms: mix(|s| s.ms),
            amp: mix(|s| s.amp),
            noise: mix(|s| s.noise),
            noise_ms: mix(|s| s.noise_ms),
            air: mix(|s| s.air),
            low: mix(|s| s.low),
            all: mix(|s| s.all),
            semis: mix(|s| s.semis),
        }
    }
}
/// Shares of bass, open, slap and mute for a hit. `centre` is 1 with the finger on the bass side.
pub fn choose(vel: f32, centre: f32, mute_below: f32, slap_from: f32) -> [f32; 4] {
    let slap = smoothstep(((vel - slap_from) / 0.08 + 0.5).clamp(0.0, 1.0));
    let mute = smoothstep(((mute_below - vel) / 0.08 + 0.5).clamp(0.0, 1.0)) * (1.0 - slap);
    let bass = smoothstep(centre.clamp(0.0, 1.0));
    let edge = 1.0 - bass;
    [bass, edge * (1.0 - slap - mute), edge * slap, edge * mute]
}

/// Pitch, ring and loudness of every mode against the fundamental. The same for all heads and
/// costly to work out, so it is kept until Overtones moves.
#[derive(Clone, Copy)]
pub struct Table {
    skin: f32,
    ratio: [f32; MODES],
    ring: [f32; MODES],
    weight: [f32; MODES],
}
impl Table {
    pub fn new(skin: f32) -> Self {
        let ratio: [f32; MODES] = std::array::from_fn(|k| ratio(k, skin));
        Self {
            skin,
            ratio,
            ring: std::array::from_fn(|k| if k == AIR { 0.7 } else { ring_of(k, skin) }),
            weight: std::array::from_fn(|k| if k == AIR { 1.0 } else { ratio[k].powf(-0.45) }),
        }
    }
    pub fn follow(&mut self, skin: f32) {
        if skin != self.skin {
            *self = Self::new(skin);
        }
    }
}

/// Settings shared by all heads for one block.
pub struct Air {
    pub ring: f32,
    pub body: f32,
    pub slap: f32,
    pub buzz: f32,
    pub give: f32,
}
/// What the pressing hand does right now.
#[derive(Clone, Copy, Default)]
pub struct Palm {
    pub semis: f32,
    /// Extra damping in 1/s for the fundamental, growing with the mode.
    pub damp: f32,
    pub rub: f32,
}

/// Four sums side by side, which a processor can do at once.
#[inline(always)]
fn sum(y: &[f32; LANES]) -> f32 {
    let mut four = [0.0f32; 4];
    for q in y.chunks_exact(4) {
        for j in 0..4 {
            four[j] += q[j];
        }
    }
    four.iter().sum()
}

pub struct Head {
    sr: f32,
    pub on: bool,
    pub held: bool,
    /// The key, or 128 and up for one of the two drums of the pad layout.
    pub id: u8,
    /// The key whose finger is followed.
    pub key: u8,
    pub note: f32,
    pub low: bool,
    pub finger: Finger,
    pub slide_at: f32,
    pub rolled: i64,
    pub age: u32,
    pub vel: f32,
    pub kind: usize,
    pub hz: f32,
    pub level: f32,
    stroke: Stroke,
    re: [f32; LANES],
    pub im: [f32; LANES],
    push: [f32; LANES],
    rubbed: [f32; LANES],
    contact: f32,
    contact_len: f32,
    rub: f32,
    grit: f32,
    burst: f32,
    burst_now: f32,
    crack: Svf,
    rattle: Svf,
    rng: Rng,
}

impl Head {
    pub fn new(seed: u64) -> Self {
        Self {
            sr: 48_000.0,
            on: false,
            held: false,
            id: 255,
            key: 60,
            note: 60.0,
            low: false,
            finger: Finger::default(),
            slide_at: 0.0,
            rolled: i64::MIN,
            age: 0,
            vel: 0.0,
            kind: OPEN,
            hz: 200.0,
            level: 0.0,
            stroke: Stroke::ALL[OPEN],
            re: [0.0; LANES],
            im: [0.0; LANES],
            push: [0.0; LANES],
            rubbed: [0.0; LANES],
            contact: 0.0,
            contact_len: 0.0,
            rub: 0.0,
            grit: 0.0,
            burst: 0.0,
            burst_now: 0.0,
            crack: Svf::new(),
            rattle: Svf::new(),
            rng: Rng::new(0x7061_6C6D + seed),
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.crack.prepare(sr);
        self.rattle.prepare(sr);
        self.rattle.set(SvfMode::Highpass, 3800.0_f32.min(sr * 0.4), 0.8, 0.0);
        self.reset();
    }
    pub fn reset(&mut self) {
        (self.on, self.held, self.id, self.rolled) = (false, false, 255, i64::MIN);
        self.silence();
        self.crack.reset();
        self.rattle.reset();
    }
    fn silence(&mut self) {
        (self.re, self.im) = ([0.0; LANES], [0.0; LANES]);
        (self.contact, self.rub, self.burst, self.burst_now, self.level) = (0.0, 0.0, 0.0, 0.0, 0.0);
    }
    /// Loudness that is left, for choosing which head to take away.
    pub fn energy(&self) -> f32 {
        self.re.iter().chain(&self.im).map(|v| v * v).sum()
    }
    /// A hand lands. Whatever still rings goes on, half as loud: the hand is in its way.
    pub fn strike(&mut self, shapes: &Shapes, s: Stroke, kind: usize, vel: f32, loud: f32, hand: f32, air: &Air, luck: [f32; 4]) {
        let hz = 440.0 * ((self.note - 69.0) / 12.0).exp2();
        let r = (s.r + 0.05 * luck[0]).clamp(0.0, 0.97);
        // Hard hands and hard hits touch the skin for less time, so more overtones start.
        let big = if self.low { 1.3 } else { 1.0 };
        let ms = s.ms * big * (200.0 / hz).sqrt().min(2.0) * (1.6 - 2.4 * hand).exp2() * (1.0 - 1.5 * vel).exp2() * (1.0 + 0.15 * luck[1]);
        self.contact_len = (ms * 1e-3 * self.sr).max(3.0);
        self.contact = 1.0;
        // Small, high drums move less air for the same blow; this keeps the keyboard even.
        let gain = 1.2 * (hz / 130.0).powf(0.4).clamp(0.8, 3.0) * s.amp * loud * (1.0 + 0.12 * luck[2]);
        for k in 0..AIR {
            self.push[k] = shapes.hit(k, r, s.w) * gain;
            self.rubbed[k] = shapes.hit(k, 0.62, 0.06);
        }
        // Fingers that stop the fundamental from ringing also keep it from starting.
        self.push[0] *= s.low;
        self.push[AIR] = s.air * air.body * 1.6 * gain;
        self.rubbed[AIR] = 0.3 * air.body;
        self.burst = s.noise * air.slap * loud * 0.9;
        self.stroke = Stroke { semis: s.semis + 0.12 * luck[3], ..s };
        self.crack.set(SvfMode::Bandpass, (hz * 12.0).clamp(1800.0, 5200.0).min(self.sr * 0.4), 0.9, 0.0);
        (self.on, self.age, self.vel, self.kind) = (true, 0, vel, kind);
    }
    /// Adds nothing: writes the head's sound to `out`.
    pub fn render(&mut self, a: &Air, table: &Table, palm: Palm, out: &mut [f32]) {
        let n = out.len();
        let ms = self.age as f32 * 1000.0 / self.sr;
        self.age = self.age.saturating_add(n as u32);
        // A hard hit stretches the skin: it starts sharp and falls back.
        let stretch = a.give * (if self.low { 4.0 } else { 2.4 }) * self.vel * self.vel * (-ms / 55.0).exp();
        let semis = self.note + self.stroke.semis + self.finger.bend + palm.semis + stretch;
        self.hz = (440.0 * ((semis - 69.0) / 12.0).exp2()).clamp(20.0, 6000.0);
        let ring = 0.68 * a.ring * (200.0 / self.hz).powf(0.4) * self.stroke.all * if self.low { 1.2 } else { 1.0 };
        let (mut cs, mut sn, mut weight) = ([0.0f32; LANES], [0.0f32; LANES], [0.0f32; LANES]);
        for k in 0..MODES {
            let q = table.ratio[k];
            let turn = self.hz * q / self.sr;
            if turn > 0.45 {
                continue;
            }
            let t60 = ring * table.ring[k] * if k == 0 { self.stroke.low } else { 1.0 };
            let rate = 6.91 / t60.max(0.01) + palm.damp * q;
            let d = (-rate / self.sr).exp();
            (cs[k], sn[k]) = (sin_turns((turn + 0.25).fract()) * d, sin_turns(turn) * d);
            weight[k] = table.weight[k];
        }
        let (dn, touching) = (1.0 / self.contact_len, (-0.7 / self.contact_len).exp());
        let burst_fall = (-6.91e3 / (self.stroke.noise_ms * self.sr)).exp();
        let rub_step = (palm.rub - self.rub) / n as f32;
        let mut top = 0.0f32;
        // Most of a drum's life the hand is gone and only the skin moves.
        let free = self.contact <= 0.0 && self.burst.max(self.burst_now) < 1e-6 && palm.rub <= 0.0 && self.rub.max(self.grit.abs()) < 1e-7 && a.buzz <= 0.0;
        if free {
            let (mut re, mut im) = (self.re, self.im);
            for o in out.iter_mut() {
                let mut y = [0.0f32; LANES];
                for k in 0..LANES {
                    let r = re[k] * cs[k] - im[k] * sn[k];
                    im[k] = re[k] * sn[k] + im[k] * cs[k];
                    re[k] = r;
                    y[k] = im[k] * weight[k];
                }
                *o = sum(&y);
                top = top.max(o.abs());
            }
            (self.re, self.im) = (re, im);
        }
        for o in out.iter_mut().filter(|_| !free) {
            let mut force = 0.0;
            let mut slow = 1.0;
            if self.contact > 0.0 {
                force = (1.0 - sin_turns((self.contact + 0.25).fract())) * dn;
                self.contact -= dn;
                slow = touching;
            }
            self.rub += rub_step;
            let hiss = self.rng.bipolar();
            self.grit += 0.12 * (hiss * self.rub - self.grit);
            let grit = self.grit;
            let mut y = [0.0f32; LANES];
            for k in 0..LANES {
                let re = (self.re[k] + self.push[k] * force + self.rubbed[k] * grit) * slow;
                let im = self.im[k] * slow;
                self.re[k] = re * cs[k] - im * sn[k];
                self.im[k] = re * sn[k] + im * cs[k];
                y[k] = self.im[k] * weight[k];
            }
            let x = sum(&y);
            self.burst *= burst_fall;
            self.burst_now += 0.12 * (self.burst - self.burst_now);
            let mut v = x + self.crack.tick(hiss * self.burst_now * 2.2);
            if a.buzz > 0.0 {
                // Jingles jump only while the skin moves far enough to throw them.
                v += self.rattle.tick(hiss * fast_tanh((x.abs() - 0.03).max(0.0) * 3.0)) * a.buzz * 0.9;
            }
            top = top.max(v.abs());
            *o = v;
        }
        self.level = top.max(self.level * (-(n as f32) / (0.15 * self.sr)).exp());
        if top < 2e-5 && self.contact <= 0.0 && self.burst < 1e-5 && palm.rub <= 0.0 {
            self.on = false;
            self.silence();
        }
    }
}
