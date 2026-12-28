//! A bowed string at one internal rate, with the bow kept where a player would keep it.
//!
//! Two travelling waves meet under the bow. While it grips, the string moves with the hair; when the
//! pull gets too strong it lets go, slides back, and is caught again, once per period.

use ct_dsp::delay::hermite;
use ct_dsp::util::flush32;
use std::f32::consts::TAU;

pub const RATE: f32 = 96_000.0;
/// Room for one period of 30 Hz.
const LONG: usize = 4096;
/// Steps taken at once. The first `BLOCK + 4` places of each line are repeated behind its end, so
/// that a stretch of this length can always be read in one piece.
const BLOCK: usize = 32;
const ROOM: usize = LONG + BLOCK + 4;
/// Most steps in a chunk of 32 samples: enough down to a host rate of 16 kHz. Below that the string is
/// too low, but nothing breaks.
const MOST: usize = 200;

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
    /// How much of the string's own motion under the bow is heard with the wave at the bridge.
    /// 1 leaves short pulses, thin and glassy; below 0 every third partial or so is hollowed out.
    pub thin: f32,
    /// Treble taken away after the string, 0 to 1.
    pub soft: f32,
    /// Hiss of the hair while the string slides under it, against the height of the wave.
    pub grain: f32,
    /// How unsteadily the hair grips. Scratches at the start of a stroke.
    pub scratch: f32,
}

/// Follows the pitch the string really makes and tells the player how far off it is: the angle of
/// the output against an oscillator at the wanted pitch turns at the frequency error.
#[derive(Clone)]
struct Ear {
    /// The oscillator, as cosine and sine.
    at: (f32, f32),
    re: [f32; 2],
    im: [f32; 2],
    last: (f32, f32),
    count: u32,
    /// Correction in octaves.
    fix: f32,
}
impl Ear {
    fn new() -> Self {
        Self { at: (1.0, 0.0), re: [0.0; 2], im: [0.0; 2], last: (0.0, 0.0), count: 0, fix: 0.0 }
    }
    /// Called every fourth step. `turn` is how far the oscillator goes in that time, `k` how fast it
    /// averages.
    #[inline]
    fn listen(&mut self, x: f32, hz: f32, turn: (f32, f32), k: f32) {
        let (c, s) = self.at;
        self.at = (c * turn.0 - s * turn.1, s * turn.0 + c * turn.1);
        self.re[0] += k * (x * c - self.re[0]);
        self.im[0] -= k * (x * s + self.im[0]);
        self.re[1] += k * (self.re[0] - self.re[1]);
        self.im[1] += k * (self.im[0] - self.im[1]);
        self.count += 1;
        if self.count as f32 >= 2.0 * RATE / 4.0 / hz {
            // Rounding makes the oscillator grow or shrink by a hair.
            let size = (self.at.0 * self.at.0 + self.at.1 * self.at.1).sqrt();
            self.at = (self.at.0 / size, self.at.1 / size);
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
    neck: Box<[f32; ROOM]>,
    body: Box<[f32; ROOM]>,
    at: usize,
    /// Length of the string and of its part behind the bow, in steps.
    len: f32,
    near: f32,
    /// Speed of the bow, and the force at which it would choke the string times its weight.
    speed: f32,
    force: f32,
    gain: f32,
    thin: f32,
    grain: f32,
    lp: f32,
    grips: bool,
    ear: Ear,
    tick: u32,
    dust: u32,
    noise: f32,
    out: [f32; 2],
    hist: [f32; 4],
    pos: f32,
    fresh: bool,
    /// Steps of this note that the neck and the body hold; what is older belongs to the note before.
    known: [usize; 2],
    /// Speed the string already has when the note starts, and where its corner is, 0 to 1.
    start: f32,
    corner: f32,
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
        Self::with(Box::new([0.0; ROOM]), Box::new([0.0; ROOM]), seed)
    }
    /// As new, in the memory it has: resets come on the audio thread.
    pub fn renewed(mut self, seed: u64) -> Self {
        self.neck.fill(0.0);
        self.body.fill(0.0);
        Self::with(self.neck, self.body, seed)
    }
    fn with(neck: Box<[f32; ROOM]>, body: Box<[f32; ROOM]>, seed: u64) -> Self {
        Self { neck, body, at: 0, len: 400.0, near: 48.0, speed: 0.0, force: 0.0, gain: 0.0, thin: 0.0, grain: 0.0, lp: 0.0, grips: true, ear: Ear::new(), tick: 0, dust: (seed as u32).wrapping_mul(2_654_435_761) | 1, noise: 0.0, out: [0.0; 2], hist: [0.0; 4], pos: 0.0, fresh: true, known: [0; 2], start: 0.0, corner: 0.7 }
    }
    /// Silence, except that the string already moves as if a bow of speed `start` had been on it.
    /// Real players need years to make a note speak at once; this is the shortcut.
    pub fn reset(&mut self, start: f32, corner: f32) {
        (self.start, self.corner) = (start, corner);
        (self.lp, self.grips, self.out, self.hist, self.fresh, self.speed) = (0.0, true, [0.0; 2], [0.0; 4], true, 0.0);
        self.ear = Ear::new();
    }
    #[inline]
    fn put(line: &mut [f32; ROOM], at: usize, x: f32) {
        line[at] = x;
        if at < ROOM - LONG {
            line[at + LONG] = x;
        }
    }
    /// The next `out.len()` values `back` steps ago, while `back` moves by `slope` per step but stays
    /// within one step.
    #[inline]
    fn stretch(line: &[f32; ROOM], at: usize, back: f32, slope: f32, out: &mut [f32]) {
        let i = back as i32 as usize;
        let from = (at + LONG - i - 2) & (LONG - 1);
        let w = &line[from..from + out.len() + 3];
        let t = back - i as f32;
        for (j, (o, w)) in out.iter_mut().zip(w.windows(4)).enumerate() {
            *o = hermite(w[3], w[2], w[1], w[0], t + slope * j as f32);
        }
    }
    /// How many steps `back` stays between the same two whole numbers, moving by `slope` each.
    #[inline]
    fn steady(back: f32, slope: f32) -> usize {
        let t = back - back.floor();
        let n = if slope > 0.0 { (1.0 - t) / slope } else if slope < 0.0 { t / -slope } else { return BLOCK };
        (n.min(BLOCK as f32) as i32 as usize).max(1)
    }
    /// Fills the last `n` steps before the end of the ring with a saw that falls by `fall` per step
    /// back in time and starts at `turn`.
    fn lay(line: &mut [f32; ROOM], n: usize, turn: f32, fall: f32, tall: f32) {
        let mut x = (turn - (n - 1) as f32 * fall).rem_euclid(1.0);
        let mut rest = &mut line[LONG - n..LONG];
        while !rest.is_empty() {
            let run = (((1.0 - x) / fall) as usize + 1).min(rest.len());
            let (now, then) = rest.split_at_mut(run);
            for (i, o) in now.iter_mut().enumerate() {
                *o = tall * (x + i as f32 * fall - 0.5);
            }
            x = (x + run as f32 * fall).fract();
            rest = then;
        }
        line.copy_within(..ROOM - LONG, LONG);
    }
    fn read(line: &[f32; ROOM], at: usize, back: f32) -> f32 {
        let i = back as usize;
        let g = |k: usize| line[(at + LONG - k) & (LONG - 1)];
        hermite(g(i.max(1) - 1), g(i), g(i + 1), g(i + 2), back - i as f32)
    }
    /// The wave reaching the bridge `t` periods ago, 0..1, for the picture.
    pub fn period(&self, t: f32) -> f32 {
        Self::read(&self.body, self.at, (self.near + self.len * t).clamp(1.0, LONG as f32 - 8.0))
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
        let len = (want * (1.0 - 0.693 * self.ear.fix)).min(LONG as f32 - 8.0);
        let near = len * place;
        // Rosin that hardly slides hardly changes its grip, and the corner washes out. So the bow
        // never crawls: slow strokes move faster than they sound.
        let hurry = hurry(b.speed);
        let speed = 0.2 * b.speed * hurry;
        // Schelleng's limits (JASA 1973): more force than this and the string cannot let go in
        // time. Force is a share of it, so no setting chokes the note.
        let force = (speed.abs() + 0.004) / (place * (HOLD - SLIDE)) * b.force;
        // Near the bridge the same speed makes a taller wave; a player hears it even. Wave and
        // motion of the string add up to a power that follows from the two saws they consist of;
        // the box, which likes the middle partials, asks for the rest.
        let alike = 1.0 - 6.0 * place * (1.0 - place);
        let gain = (0.35 + 5.0 * place) * 1.7 / hurry / (1.0 + b.thin * b.thin - 2.0 * b.thin * alike).max(0.1).sqrt() * 10f32.powf(-0.3 * b.thin);
        let grain = b.grain * speed.abs() / place;
        // A string cannot get longer than what it remembers, so a dive right at the start takes a moment.
        let (len, near) = if self.fresh { (len, near) } else { (len.min((self.known[0] as f32 - 8.0) / (1.0 - place)), near.min(self.known[1] as f32 - 8.0)) };
        if self.fresh {
            (self.len, self.near, self.force, self.gain, self.thin, self.grain, self.fresh) = (len, near, force, gain, b.thin, grain, false);
            // The wave Helmholtz saw in 1863: a corner running round the string.
            let tall = 0.1 * self.start / place;
            self.at = LONG - 1;
            let more = |part: f32| ((want * (part + 0.2)) as usize + 40).min(LONG);
            self.known = [more(1.0 - place), more(place)];
            Self::lay(&mut self.neck, self.known[0], self.corner - place, 1.0 / want, -2.0 * tall);
            Self::lay(&mut self.body, self.known[1], self.corner, 1.0 / want, 2.0 * tall);
        }
        let (dl, dp, ds) = ((len - self.len) * n, (near - self.near) * n, (speed - self.speed) * n);
        let (df, dg, dt, dr) = ((force - self.force) * n, (gain - self.gain) * n, (b.thin - self.thin) * n, (grain - self.grain) * n);
        // The string alone would ring for about a second.
        let keep = 10f32.powf(-3.0 / (hz * (0.35 + 90.0 / hz)));
        let turn = {
            let (s, c) = (4.0 * TAU * hz / RATE).sin_cos();
            (c, s)
        };
        let ear_k = (hz * TAU * 0.12 * 4.0 / RATE).min(0.2);
        let open = 0.73 + (1.0 - (-TAU * (1200.0 + 2.5 * hz) / RATE).exp() - 0.73) * b.soft;
        // Which step each sample ends on, and how far it is past it.
        let mut stops = [(0usize, 0.0f32); 32];
        let mut total = 0;
        for s in stops.iter_mut().take(out.len()) {
            self.pos += step;
            while self.pos >= 1.0 {
                self.pos -= 1.0;
                total += 1;
            }
            *s = (total, self.pos);
        }
        let total = total.min(MOST);
        let mut heard = [0.0f32; MOST + 4];
        heard[..4].copy_from_slice(&self.hist);
        let (mut behind, mut before, mut moved) = ([0.0f32; BLOCK], [0.0f32; BLOCK], [0.0f32; BLOCK]);
        let (mut lp, mut noise, mut grips, mut low) = (self.lp, self.noise, self.grips, self.out);
        let mut done = 0;
        while done < total {
            // Both waves come back after no fewer steps than this, so so many can be read at once.
            let (x, y) = (self.near + dp - 1.0, self.len + dl - self.near - dp - 1.0);
            let m = (total - done).min(BLOCK).min(x as i32 as usize).min(y as i32 as usize).min(Self::steady(x, dp)).min(Self::steady(y, dl - dp)).max(1);
            let (behind, before, moved) = (&mut behind[..m], &mut before[..m], &mut moved[..m]);
            Self::stretch(&self.body, self.at, x, dp, behind);
            Self::stretch(&self.neck, self.at, y, dl - dp, before);
            let mut at = self.at;
            let (mut speed, mut force, mut grain) = (self.speed, self.force, self.grain);
            for ((end, right), s) in behind.iter().zip(before.iter()).zip(moved.iter_mut()) {
                (speed, force, grain) = (speed + ds, force + df, grain + dr);
                lp = end + a * (lp - end);
                let (left, right) = (-keep * lp, -right);
                // A plain congruential generator is random enough for dust, and cheap.
                self.dust = self.dust.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                noise += 0.35 * (self.dust as i32 as f32 * (1.0 / 2_147_483_648.0) - noise);
                let push = force * (1.0 + b.scratch * noise * if grips { 0.3 } else { 2.0 });
                let v = touch(left + right, speed, push, &mut grips);
                // The hair hisses while the string slides under it, once per period.
                let v = v + grain * noise * if grips { 0.05 } else { 1.0 };
                at = (at + 1) & (LONG - 1);
                Self::put(&mut self.neck, at, v - right);
                *s = v - left;
                Self::put(&mut self.body, at, *s);
                if self.tick & 3 == 0 {
                    self.ear.listen(*end, hz, turn, ear_k);
                }
                self.tick = self.tick.wrapping_add(1);
            }
            for (j, (end, s)) in behind.iter_mut().zip(moved.iter()).enumerate() {
                let u = (j + 1) as f32;
                *end = (*end - (self.thin + dt * u) * s) * (self.gain + dg * u);
            }
            for (y, o) in behind.iter().zip(&mut heard[4 + done..]) {
                low[0] += open * (y - low[0]);
                low[1] += open * (low[0] - low[1]);
                *o = low[1];
            }
            (self.speed, self.force, self.grain) = (speed, force, grain);
            (self.at, self.thin, self.gain) = (at, self.thin + dt * m as f32, self.gain + dg * m as f32);
            self.near += dp * m as f32;
            self.len += dl * m as f32;
            done += m;
            self.known = self.known.map(|k| (k + m).min(LONG));
        }
        for (o, (k, t)) in out.iter_mut().zip(stops) {
            let k = k.min(MOST);
            *o += hermite(heard[k], heard[k + 1], heard[k + 2], heard[k + 3], t);
        }
        self.hist.copy_from_slice(&heard[done..done + 4]);
        (self.lp, self.noise, self.grips, self.out) = (flush32(lp), noise, grips, low);
        (self.len, self.near, self.speed, self.force, self.gain, self.thin, self.grain) = (len, near, speed, force, gain, b.thin, grain);
    }
}

/// Speed of the string under the bow, given what it would be without. Solved exactly, with the
/// memory that real friction has: what grips goes on gripping
/// (M. McIntyre, J. Woodhouse, "On the fundamentals of bowed-string dynamics", Acustica 1979).
#[inline]
fn touch(free: f32, bow: f32, push: f32, grips: &mut bool) -> f32 {
    if push < 1e-6 {
        return free;
    }
    let pull = bow - free;
    let d = pull.abs();
    if *grips && d <= HOLD * push {
        return bow;
    }
    let q = d - push * SLIDE;
    let r = push * (HOLD - SLIDE) * FALL;
    let root = (FALL + q) * (FALL + q) - 4.0 * r;
    if root < 0.0 || q <= 0.0 {
        *grips = true;
        return bow;
    }
    let slip = 0.5 * (q - FALL + root.sqrt());
    if slip <= 0.0 {
        *grips = true;
        return bow;
    }
    *grips = false;
    bow - slip.copysign(pull)
}
