//! One key: a hammer, a tine (or reed) with its overtones, and what the pickup makes of it.
//!
//! Runs at twice the host rate, because the pickup is a strongly curved function.

use ct_dsp::util::{Rng, midi_to_hz, sin_turns};

pub const MODES: usize = 4;
/// Longest piece at twice the rate.
const WIDE: usize = 2 * ct_core::CHUNK;
/// 1, 2, 3 ... as numbers a processor can load four at a time; turning a counter into them is slow.
const STEPS: [f32; WIDE] = {
    let mut s = [0.0; WIDE];
    let mut k = 0;
    while k < WIDE {
        s[k] = (k + 1) as f32;
        k += 1;
    }
    s
};
/// Frequencies relative to the note. A clamped bar has modes at 1 : 6.267 : 17.55 (Euler-Bernoulli).
/// The second entry is the tone bar, tuned to the tine, which stores energy and gives it back.
/// The reed carries solder at its tip, which pulls the overtones together.
const RATIO: [[f32; MODES]; 2] = [[1.0, 1.000_15, 6.267, 17.55], [1.0, 1.0001, 5.4, 14.2]];
/// Swing of each mode for the same blow.
const SWING: [[f32; MODES]; 2] = [[1.0, 0.28, 0.17, 0.05], [1.15, 0.12, 0.08, 0.015]];
/// Ring time of each mode relative to Decay, at C2. The first two together reach -60 dB at 1 for the
/// tine and at 0.5 for the reed.
const RING: [[f32; MODES]; 2] = [[0.72, 1.27, 0.16, 0.05], [0.44, 0.75, 0.08, 0.03]];

/// Largest swing in millimetres for a full blow on key `hz`. Short tines move less.
pub fn swing_mm(hz: f32) -> f32 {
    (1.9 * (hz / 130.81).powf(-0.6)).clamp(0.12, 3.2)
}

/// Width of the region the pickup hears, in millimetres, at gap `distance`.
fn field(distance: f32) -> f32 {
    distance + 0.35
}
/// What the pickup gives for a displacement `y` and speed `v` (both in mm, speed divided by the
/// angular frequency of the note).
///
/// Tine: a magnetic pole. Flux through it is that of a point pole seen from height `y`,
/// (1 + u^2)^-1.5, and the voltage is its rate of change. Reed: a charged plate. The voltage
/// follows the capacitance, which peaks as the reed passes the plate.
pub fn pickup(reed: f32, y: f32, v: f32, distance: f32, offset: f32) -> f32 {
    if reed > 0.5 { plate(y, distance, offset) } else { pole(y, v, distance, offset) }
}
#[inline(always)]
fn pole(y: f32, v: f32, distance: f32, offset: f32) -> f32 {
    let w = field(distance);
    let u = (y - offset) / w;
    let q = 1.0 + u * u;
    -3.0 * u * v * (0.35 + 0.65 * w) / (q * q * q.sqrt() * w)
}
#[inline(always)]
fn plate(y: f32, distance: f32, offset: f32) -> f32 {
    let w = field(distance);
    let c = |y: f32| {
        let u = 1.0 - (y + offset) / (0.9 * w);
        1.0 / (u * u + 0.04).sqrt()
    };
    0.4 * (c(y) - c(0.0)) * (0.35 + 0.65 * w)
}

/// How one key differs from the plan: no two were set up alike. Always the same for the same key.
#[derive(Clone, Copy)]
struct Setup {
    /// Factor on the pickup distance.
    distance: f32,
    /// Added to the pickup offset, in mm.
    offset: f32,
    bell: f32,
    ring: f32,
    level: f32,
}
impl Setup {
    fn of(key: u8, wear: f32) -> Self {
        let odd = |what: u64| {
            let mut r = Rng::new(0x5E7 + key as u64 * 64 + what);
            r.bipolar();
            // Two throws: most keys are nearly right, few are far off.
            0.5 * (r.bipolar() + r.bipolar()) * wear
        };
        // Key 48 rings as long as Decay says.
        let ring = if key == 48 { 0.0 } else { odd(3) };
        Self { distance: (0.3 * odd(0)).exp(), offset: 0.18 * odd(1), bell: (1.4 * odd(2)).exp(), ring: (0.8 * ring).exp(), level: (0.3 * odd(4)).exp() }
    }
}

pub struct Common {
    /// Twice the host rate.
    pub sr: f32,
    pub kind: usize,
    pub hardness: f32,
    pub distance: f32,
    pub offset: f32,
    pub t60: f32,
    pub release: f32,
    pub bell: f32,
    pub action: f32,
    pub velocity: f32,
    pub tune: f32,
    pub wear: f32,
    pub moved: bool,
}
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Play {
    pub bend: f32,
    /// Moves the pickup closer, as a factor on the distance.
    pub near: f32,
    /// 0..1: how much of the lost energy is fed back.
    pub feed: f32,
    /// Swing the note is driven to, or 0.
    pub drive_to: f32,
    pub mute: f32,
    pub offset: f32,
    pub bell: f32,
    /// 0..1: how much of the hammer is taken away, for pressure to make up.
    pub swell: f32,
}

#[derive(Clone)]
pub struct Voice {
    re: [f32; MODES],
    im: [f32; MODES],
    c: [f32; MODES],
    s: [f32; MODES],
    into: [f32; MODES],
    ratio: [f32; MODES],
    key: f32,
    pub hz: f32,
    /// Swing of a full blow on this key, in mm.
    pub full: f32,
    vel: f32,
    left: f32,
    contact: f32,
    thump: f32,
    thump_low: [f32; 2],
    rng: Rng,
    held: bool,
    cut: bool,
    stale: bool,
    tuned: Play,
    set: Setup,
    distance: f32,
    offset: f32,
    bell: f32,
    out: [f32; 2],
    pub loud: f32,
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        let z = [0.0; MODES];
        Self {
            re: z,
            im: z,
            c: z,
            s: z,
            into: z,
            ratio: [1.0; MODES],
            key: 60.0,
            hz: 261.6,
            full: 1.0,
            vel: 0.0,
            left: 0.0,
            contact: 1.0,
            thump: 0.0,
            thump_low: [0.0; 2],
            rng: Rng::new(seed),
            held: false,
            cut: false,
            stale: true,
            tuned: Play::default(),
            set: Setup::of(60, 0.0),
            distance: 1.0,
            offset: 0.0,
            bell: 1.0,
            out: [0.0; 2],
            loud: 0.0,
        }
    }
    pub fn start(&mut self, c: &Common, p: &Play, key: u8, vel: f32, fresh: bool) {
        self.set = Setup::of(key, c.wear);
        if fresh {
            (self.re, self.im, self.thump_low, self.thump, self.out) = ([0.0; MODES], [0.0; MODES], [0.0; 2], 0.0, [0.0; 2]);
            (self.distance, self.offset, self.bell) = self.aim(c, p);
        }
        self.key = key as f32;
        // Keys feel best when level follows a curve a little steeper than linear.
        let v = 1.0 - c.velocity * (1.0 - vel.powf(1.4));
        self.vel = v;
        (self.held, self.cut) = (true, false);
        self.tune(c, p);
        self.full = swing_mm(self.hz);
        let hard = (c.hardness + 0.45 * c.velocity * (vel - 0.7)).clamp(0.0, 1.0);
        let ms = 5.5 * (-2.9 * hard).exp() * (self.hz / 130.81).powf(-0.55);
        self.contact = (ms * 0.001 * c.sr).min(0.8 * c.sr / self.hz).max(6.0);
        self.left = self.contact;
        // Even at full depth a trace of the hammer stays, so that no key is ever dead.
        let touch = 1.0 - 0.97 * p.swell;
        for i in 0..MODES {
            self.into[i] = SWING[c.kind][i] * self.full * v * touch * self.set.level;
        }
        self.thump = c.action * v * touch;
        self.loud = 1.0;
    }
    /// Where the pickup of this key belongs, and how much of the bell it gets.
    fn aim(&self, c: &Common, p: &Play) -> (f32, f32, f32) {
        (c.distance * p.near * self.set.distance, c.offset + p.offset + self.set.offset, (c.bell + p.bell).max(0.0) * self.set.bell)
    }
    pub fn release(&mut self, c: &Common) {
        (self.held, self.stale) = (false, true);
        self.thump = self.thump.max(0.25 * c.action);
    }
    pub fn cut(&mut self) {
        (self.held, self.cut, self.stale, self.left, self.thump) = (false, true, true, 0.0, 0.0);
    }
    fn tune(&mut self, c: &Common, p: &Play) {
        self.hz = midi_to_hz(self.key + c.tune + p.bend).clamp(10.0, 0.1 * c.sr);
        let scale = (self.hz / 130.81).powf(-0.42);
        for i in 0..MODES {
            self.ratio[i] = RATIO[c.kind][i];
            let hz = (self.hz * self.ratio[i]).min(0.45 * c.sr);
            let mut t60 = c.t60 * scale * RING[c.kind][i] * self.set.ring;
            if i < 2 {
                t60 /= 1.0 - 0.95 * p.feed;
            }
            t60 *= (-5.0 * p.mute).exp();
            if !self.held {
                t60 = t60.min(c.release * if i < 2 { 1.0 } else { 0.5 });
            }
            if self.cut {
                t60 = 0.02;
            }
            let r = (-6.907_755 / (t60.max(0.005) as f64 * c.sr as f64)).exp();
            let (s, co) = (std::f64::consts::TAU * hz as f64 / c.sr as f64).sin_cos();
            (self.c[i], self.s[i]) = ((r * co) as f32, (r * s) as f32);
        }
        (self.tuned, self.stale) = (*p, false);
    }
    /// Swing of the tine right now, in mm.
    pub fn swing(&self) -> f32 {
        self.re[0].hypot(self.im[0]) + self.re[1].hypot(self.im[1])
    }
    /// Adds samples to `l` and `r`, each weighted by its own gliding gain. False when silent.
    pub fn render(&mut self, c: &Common, p: &Play, l: &mut [f32], r: &mut [f32], gl: (f32, f32), gr: (f32, f32)) -> bool {
        if self.loud < 1e-5 && self.left <= 0.0 && p.drive_to <= 0.0 {
            return self.held;
        }
        let same = Play { near: self.tuned.near, drive_to: self.tuned.drive_to, offset: self.tuned.offset, bell: self.tuned.bell, swell: self.tuned.swell, ..*p } == self.tuned;
        if self.stale || c.moved || !same {
            self.tune(c, p);
        }
        let n = l.len();
        let per = 1.0 / n as f32;
        // Pressure can keep the tine moving, like a finger that never stops pushing a swing.
        let mut grow = 1.0;
        if p.drive_to > 0.0 && self.held {
            let (now, want) = (self.swing(), p.drive_to * self.full);
            if now < want {
                let lack = 1.0 - now / want;
                grow = 1.0 + lack * 55.0 / c.sr + 6.9 / (c.t60 * c.sr);
            }
        }
        let glide = |now: f32, to: f32, k: f32| (now, (to - now) * k.min(1.0) * per);
        let k = n as f32 / (0.006 * c.sr);
        let aim = self.aim(c, p);
        let (dist, dd) = glide(self.distance, aim.0, k);
        let (off, doff) = glide(self.offset, aim.1, k);
        let (bell, db) = glide(self.bell, aim.2, k);
        let (da, db_) = ((gl.1 - gl.0) * per, (gr.1 - gr.0) * per);
        let low = 1.0 - (-std::f32::consts::TAU * 420.0 / c.sr).exp();
        let thump_fall = (-1.0 / (0.012 * c.sr)).exp();
        // First where the tine is, then what the pickup hears of it: the second loop runs four
        // samples at a time.
        let (mut y, mut v, mut x) = ([0.0f32; WIDE], [0.0f32; WIDE], [0.0f32; WIDE]);
        let (mut re, mut im, co, si) = (self.re, self.im, self.c, self.s);
        let up = [self.ratio[2], self.ratio[3]];
        for ((y, v), k) in y[..n].iter_mut().zip(&mut v[..n]).zip(&STEPS) {
            if self.left > 0.0 {
                let w = sin_turns(0.5 * self.left / self.contact);
                let force = 2.0 / self.contact * w * w;
                self.left -= 1.0;
                for (re, into) in re.iter_mut().zip(&self.into) {
                    *re += into * force;
                }
            }
            let was = re;
            for i in 0..MODES {
                re[i] = was[i] * co[i] - im[i] * si[i];
                im[i] = was[i] * si[i] + im[i] * co[i];
            }
            if grow != 1.0 {
                for i in 0..2 {
                    re[i] *= grow;
                    im[i] *= grow;
                }
            }
            let bell = bell + db * k;
            *y = im[0] + im[1] + bell * (im[2] + im[3]);
            *v = re[0] + re[1] + bell * (up[0] * re[2] + up[1] * re[3]);
        }
        (self.re, self.im) = (re, im);
        if c.kind == 1 {
            for ((x, y), k) in x[..n].iter_mut().zip(&y[..n]).zip(&STEPS) {
                *x = plate(*y, dist + dd * k, off + doff * k);
            }
        } else {
            for (((x, y), v), k) in x[..n].iter_mut().zip(&y[..n]).zip(&v[..n]).zip(&STEPS) {
                *x = pole(*y, *v, dist + dd * k, off + doff * k);
            }
        }
        if self.thump > 1e-4 {
            for x in &mut x[..n] {
                self.thump_low[0] += (self.rng.bipolar() * self.thump - self.thump_low[0]) * low;
                self.thump_low[1] += (self.thump_low[0] - self.thump_low[1]) * low;
                *x += 2.5 * (self.thump_low[0] - 0.6 * self.thump_low[1]);
                self.thump *= thump_fall;
            }
        }
        for (((l, r), x), k) in l.iter_mut().zip(r.iter_mut()).zip(&x[..n]).zip(&STEPS) {
            *l += x * (gl.0 + da * k);
            *r += x * (gr.0 + db_ * k);
        }
        let loud = x[..n].iter().fold(0.0f32, |a, x| a.max(x.abs()));
        (self.distance, self.offset, self.bell) = (dist + dd * n as f32, off + doff * n as f32, bell + db * n as f32);
        // A slow note can pass through zero during a short chunk, so let the measure fall slowly.
        self.loud = loud.max(self.loud * (1.0 - 30.0 * n as f32 / c.sr).max(0.0));
        true
    }
}
