//! One note: up to seven readers on the same table, a drive, a filter for each side.
//!
//! Everything runs a chunk at a time: first the envelope, then one reader after the other, then the
//! drive, the filter and the ceiling. Short loops over arrays are several times quicker than one
//! long loop that does it all for each sample.

use crate::waves::{Copies, LONG, Place, Places, Table, Warp, copy, sine};
use ct_dsp::synth::Adsr;
use ct_dsp::util::{Rng, fast_tanh, sin_turns};

pub const MOST: usize = 7;

/// Goals for the end of a chunk; the voice glides to them.
#[derive(Clone, Copy, Default)]
pub struct Aim {
    pub semis: f32,
    pub position: f32,
    pub warp_kind: usize,
    pub warp: f32,
    pub unison: usize,
    /// Cents from the middle to the outermost reader.
    pub detune: f32,
    pub spread: f32,
    /// log2 of Hz, before the envelope.
    pub cutoff: f32,
    pub env_cutoff: f32,
    pub env_position: f32,
    pub env_warp: f32,
    pub q: f32,
    /// 0 low 24, 1 low 12, 2 band, 3 high.
    pub mode: usize,
    pub drive: f32,
    pub sub: f32,
    pub level: f32,
    pub glide: f32,
    pub env: [f32; 4],
}

/// Takes the constant part out of one side: a first-order high-pass that follows the mean of four
/// samples at a time, which costs a third of doing it for each. Longer pieces would be cheaper
/// still, but they turn the partials near their own rate into a faint second tone.
#[derive(Clone, Copy, Default)]
struct Lean(f32);
impl Lean {
    /// `k`: share of the way it goes in one sample.
    fn take(&mut self, x: &mut [f32], k: f32) {
        let mut lean = self.0;
        let mut fours = x.chunks_exact_mut(4);
        for c in &mut fours {
            let step = ((c[0] + c[1] + c[2] + c[3]) * 0.25 - lean) * k;
            for (v, i) in c.iter_mut().zip([1.0, 2.0, 3.0, 4.0]) {
                *v -= lean + step * i;
            }
            lean += 4.0 * step;
        }
        for v in fours.into_remainder() {
            lean += (*v - lean) * k;
            *v -= lean;
        }
        self.0 = lean;
    }
}

/// tan(x) for 0..1.26, to four parts in a million, which is far less than a cent of the corner.
fn tan(x: f64) -> f64 {
    let q = x * x;
    x * (945.0 + q * (q - 105.0)) / (945.0 + q * (15.0 * q - 420.0))
}

/// Coefficients of a state-variable filter by the trapezoidal rule (A. Simper, 2013), worked out
/// once for both sides and both stages. Written as a matrix on the two states, which gives the same
/// numbers as ct-dsp's `Svf` with fewer steps that wait for each other.
#[derive(Clone, Copy)]
struct Cut {
    a: [f64; 3],
    b: [f64; 3],
    m: [f64; 3],
}
impl Cut {
    /// `g`: tan(pi f / rate). Modes as in [`Aim`].
    fn new(mode: usize, g: f64, q: f32) -> Self {
        let k = 1.0 / (q as f64).max(0.025);
        let a = 1.0 / (1.0 + g * (g + k));
        let m = match mode {
            2 => [0.0, 0.5 * k, 0.0],
            3 => [1.0, -0.5 * k, -0.5],
            _ => [0.0, 0.0, 0.5],
        };
        let ga = 2.0 * g * a;
        Self { a: [2.0 * a - 1.0, -ga, ga], b: [ga, 1.0 - g * ga, g * ga], m }
    }
}
/// What one stage remembers of both sides.
#[derive(Clone, Copy, Default)]
struct Stage {
    a: [f64; 2],
    b: [f64; 2],
}
impl Stage {
    #[inline(always)]
    fn tick(&mut self, c: &Cut, x: [f64; 2]) -> [f64; 2] {
        let mut out = [0.0; 2];
        for s in 0..2 {
            let (a, b) = (self.a[s], self.b[s]);
            self.a[s] = (c.a[0] * a + c.a[1] * b) + c.a[2] * x[s];
            self.b[s] = (c.b[0] * a + c.b[1] * b) + c.b[2] * x[s];
            out[s] = c.m[0] * x[s] + c.m[1] * (self.a[s] + a) + c.m[2] * (self.b[s] + b);
        }
        out
    }
}

/// The envelope takes a step every four samples and runs straight in between.
#[derive(Clone, Copy, Default)]
struct Stairs {
    now: f32,
    rise: f32,
    left: u32,
}

pub struct Voice {
    rate: f32,
    pub note: f32,
    pub vel: f32,
    /// Pitch now, on its way to `note`.
    pitch: f32,
    phase: [f32; MOST],
    copy: [Copies; MOST],
    sub: f32,
    pub amp: Adsr,
    /// Times the envelope is set to.
    times: [f32; 4],
    stairs: Stairs,
    filter: [Stage; 2],
    /// Offset of the bent wave, left and right, and of what drive and ceiling make of it.
    lean: [[Lean; 2]; 2],
    /// The wave has been bent in this note, so the first of the two is at work.
    bent: bool,
    /// 1 at the start of a note, 0 after 60 ms.
    young: f32,
    now: Aim,
    fresh: bool,
    rng: Rng,
    /// The voice's own slow life: two wandering clocks.
    pub drift: [f32; 2],
    speed: [f32; 2],
    pub shown: [f32; 3],
    count: f32,
    mirrored: bool,
}

/// Phases in 0..1, starting at `p` and going on by `inc`.
fn run(p: f32, inc: f32, out: &mut [f32]) {
    for (i, v) in out.iter_mut().enumerate() {
        let x = p + inc * (i as i32) as f32;
        *v = x - (x as i32) as f32;
    }
}
/// Resonance knob to Q.
pub fn quality(res: f32) -> f32 {
    0.6 * (res * 5.2).exp2()
}
/// Place of reader `k` of `n`, -1..=1.
fn seat(k: usize, n: usize) -> f32 {
    if n < 2 { 0.0 } else { 2.0 * k as f32 / (n - 1) as f32 - 1.0 }
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed.wrapping_mul(0x9e37_79b9).wrapping_add(77));
        Self {
            rate: 96_000.0,
            note: 60.0,
            vel: 0.0,
            pitch: 60.0,
            phase: [0.0; MOST],
            copy: [Copies::only(0); MOST],
            sub: 0.0,
            amp: Adsr::new(),
            times: [-1.0; 4],
            stairs: Stairs::default(),
            filter: [Stage::default(); 2],
            lean: [[Lean::default(); 2]; 2],
            bent: false,
            young: 0.0,
            now: Aim::default(),
            fresh: true,
            drift: [rng.uniform(), rng.uniform()],
            speed: [0.7 + 0.6 * rng.uniform(), 0.31 + 0.25 * rng.uniform()],
            rng,
            shown: [0.0; 3],
            count: 1.0,
            mirrored: seed % 2 == 0,
        }
    }
    pub fn prepare(&mut self, rate: f32) {
        self.rate = rate;
        self.amp.prepare(rate / 4.0);
        self.times = [-1.0; 4];
        self.reset();
    }
    pub fn reset(&mut self) {
        self.amp.reset();
        self.stairs = Stairs::default();
        (self.filter, self.lean, self.bent) = Default::default();
        self.vel = 0.0;
    }
    pub fn is_silent(&self) -> bool {
        !self.amp.is_active()
    }
    /// `from`: pitch to glide from.
    pub fn start(&mut self, note: u8, vel: f32, from: f32, fresh: bool) {
        (self.note, self.vel) = (note as f32, vel);
        if fresh {
            self.reset();
            self.pitch = from;
            // The middle reader always starts at the same point, so single waves hit alike.
            for p in &mut self.phase {
                *p = self.rng.uniform();
            }
            self.phase[0] = 0.0;
            self.sub = 0.0;
        }
        self.vel = vel;
        self.fresh = fresh;
        self.amp.trigger();
    }
    /// The voice's own movement, -1..=1, `rate` in Hz. Two unrelated sines never repeat.
    pub fn wander(&mut self, rate: f32, secs: f32) -> f32 {
        for (d, s) in self.drift.iter_mut().zip(self.speed) {
            *d = (*d + rate * s * secs).fract();
        }
        0.65 * sin_turns(self.drift[0]) + 0.35 * sin_turns(self.drift[1])
    }
    pub fn render(&mut self, table: &Table, aim: &Aim, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let secs = n as f32 / self.rate;
        if self.times != aim.env {
            self.times = aim.env;
            let [a, d, s, r] = aim.env;
            self.amp.set(a, d, s, r);
        }
        let glide = if aim.glide < 1.0 { 1.0 } else { 1.0 - (-secs * 3000.0 / aim.glide).exp() };
        self.pitch += (self.note - self.pitch) * glide;
        let first = std::mem::replace(&mut self.fresh, false);
        if first {
            self.now = *aim;
            self.count = aim.unison as f32;
        }
        let was = self.now;
        self.now = *aim;
        // Position and warp read the envelope once per chunk, the filter every eight samples.
        let mut s = self.stairs;
        let e0 = s.now;
        let mut env = [0.0f32; LONG];
        for e in &mut env[..n] {
            if s.left == 0 {
                (s.rise, s.left) = ((self.amp.tick() - s.now) * 0.25, 4);
            }
            s.now += s.rise;
            s.left -= 1;
            *e = s.now;
        }
        self.stairs = s;
        // Readers that join or leave do so over 20 ms.
        let count = self.count;
        let to = aim.unison as f32;
        self.count = count + (to - count).clamp(-secs * 50.0 * 6.0, secs * 50.0 * 6.0);
        let used = (count.max(self.count).ceil() as usize).clamp(1, MOST);

        let hz = ct_dsp::util::midi_to_hz(self.pitch + aim.semis).min(0.2 * self.rate);
        let place_warp = |a: &Aim, e: f32| (a.warp + a.env_warp * e).clamp(0.0, 1.0);
        let place_pos = |a: &Aim, e: f32| (a.position + a.env_position * e).clamp(0.0, 1.0);
        let w0 = place_warp(&was, e0);
        let warp = Warp::new(aim.warp_kind, 0.5 * (w0 + place_warp(aim, e0)), hz / self.rate);
        let norm = 1.0 / (0.35 + 0.65 * count).sqrt();
        let step = 1.0 / n as f32;

        let (position0, position) = (place_pos(&was, e0), place_pos(aim, e0));
        let place = Places::new(position0, position, n);
        self.bent |= warp.kind > 0;
        let mut out = [[0.0f32; LONG]; 2];
        // The first cycle in 32 points, to know at the start of a note where it leans.
        let mut cycle = [[0.0f32; 32]; 2];
        let [x, y] = &mut out;
        for k in 0..used {
            // Reader 0 sits in the middle; the others alternate outwards.
            let seat = if used < 2 { 0.0 } else { seat(if k == 0 { used / 2 } else if k <= used / 2 { k - 1 } else { k }, used) };
            let inc = hz * ct_dsp::util::semitones_to_ratio(0.01 * aim.detune * seat) / self.rate;
            let want = copy(inc * (1.0 + 0.8 * (warp.steep - 1.0)));
            if first {
                self.copy[k] = Copies::only(want);
            }
            let copy = self.copy[k].next(want, n, 0.008 * self.rate);
            // Neighbours in pitch stand on opposite sides, and every second voice is mirrored, so
            // that no speaker is always the flat one.
            let order = ((seat * 0.5 + 0.5) * (used - 1) as f32).round() as usize;
            let flip = if (order.min(used - 1 - order) % 2 == 0) == self.mirrored { 1.0 } else { -1.0 };
            let side = seat.signum() * seat.abs().sqrt() * aim.spread * flip;
            let weight = (count - k as f32).clamp(0.0, 1.0) * norm;
            let pan = [weight * (1.0 - side).min(1.0), weight * (1.0 + side).min(1.0)];
            if first && (self.bent || aim.drive > 1.0) {
                warp.sketch(table, self.phase[k], Place::new(position), pan, &mut cycle);
            }

            let (mut at, mut loud) = ([0.0f32; LONG], [1.0f32; LONG]);
            run(self.phase[k], inc, &mut at[..n]);
            self.phase[k] = (self.phase[k] + inc * n as f32).fract();
            warp.bend(&mut at[..n], &mut loud[..n]);
            table.add(copy, &at[..n], &loud[..n], &place, pan, &mut x[..n], &mut y[..n]);
        }
        let drive = aim.drive;
        let make = 1.0 / (1.0 + 0.55 * (drive - 1.0));
        // Bent waves lean to one side, and so does what drive makes of any uneven wave. Known before
        // the first sample, so that a note does not start with a thump; followed from then on.
        if first {
            for (s, x) in cycle.iter().enumerate() {
                let bent = x.iter().sum::<f32>() / x.len() as f32;
                let driven = x.iter().map(|x| fast_tanh((x - bent) * drive)).sum::<f32>() / x.len() as f32;
                self.lean[0][s] = Lean(bent);
                // Band and high-pass stop it by themselves.
                self.lean[1][s] = Lean(if aim.mode < 2 { 1.6 * fast_tanh(driven * make * 0.625) } else { 0.0 });
            }
        }
        let slow = |hz: f32| std::f32::consts::TAU * hz / self.rate;
        // What the filter does to a bent wave cannot be known beforehand, so the second one hurries
        // at first: its corner falls from 20 to 2.5 Hz. Unbent notes keep all of their bass.
        let hurry = if !self.bent { 0.0 } else if first { 1.0 } else { self.young };
        let settle = slow(2.5 + 17.5 * hurry);
        if self.bent {
            for (v, lean) in out.iter_mut().zip(&mut self.lean[0]) {
                lean.take(&mut v[..n], slow(4.0));
            }
        }

        let sub_inc = 0.5 * hz / self.rate;
        // The sub is mono. Keep its phase running when muted, but only
        // evaluate its polynomial once per sample when it contributes.
        if aim.sub != 0.0 {
            let mut turn = [0.0f32; LONG];
            run(self.sub, sub_inc, &mut turn[..n]);
            let [l, r] = &mut out;
            for ((l, r), t) in l[..n].iter_mut().zip(r).zip(&turn) {
                let v = aim.sub * sine(*t);
                *l += v;
                *r += v;
            }
        }
        self.sub = (self.sub + sub_inc * n as f32).fract();
        if drive > 1.0 {
            for v in &mut out {
                v[..n].iter_mut().for_each(|v| *v = fast_tanh(*v * drive) * make);
            }
        }

        let twice = aim.mode == 0;
        let (dcut, dq) = ((aim.cutoff - was.cutoff) * step, (aim.q - was.q) * step);
        let [x, y] = &mut out;
        for (b, (x, y)) in x[..n].chunks_mut(8).zip(y[..n].chunks_mut(8)).enumerate() {
            let i = (b * 8) as f32 + 1.0;
            let e = if b == 0 { e0 } else { env[b * 8 - 1] };
            let f = (was.cutoff + i * dcut + aim.env_cutoff * e).clamp(4.6, 14.2).exp2().min(0.4 * self.rate);
            let g = tan(std::f64::consts::PI * f as f64 / self.rate as f64);
            let ring = Cut::new(aim.mode, g, was.q + i * dq);
            // The first of two stages stays flat, the second rings.
            let flat = Cut::new(aim.mode, g, 0.56);
            let [one, two] = &mut self.filter;
            for (x, y) in x.iter_mut().zip(y) {
                let v = [*x as f64, *y as f64];
                let v = if twice { two.tick(&ring, one.tick(&flat, v)) } else { one.tick(&ring, v) };
                (*x, *y) = (v[0] as f32, v[1] as f32);
            }
        }
        // The level of a resonant filter's band output already follows its Q.
        let trim = if aim.mode == 2 { 1.3 } else { 1.0 };
        let dlevel = (aim.level - was.level) * step;
        for (v, (lean, to)) in out.iter_mut().zip(self.lean[1].iter_mut().zip([l, r])) {
            // Resonance is held in by a soft ceiling rather than by the output.
            v[..n].iter_mut().for_each(|v| *v = 1.6 * fast_tanh(*v * 0.625) * trim);
            lean.take(&mut v[..n], settle);
            for (i, ((to, v), e)) in to.iter_mut().zip(v).zip(&env).enumerate() {
                *to += *v * e * (was.level + dlevel * (i as i32 + 1) as f32);
            }
        }
        self.young = (hurry - secs / 0.06).max(0.0);
        let e = env[n - 1];
        self.shown = [e, position, (aim.cutoff + aim.env_cutoff * e).clamp(4.6, 14.2)];
    }
    pub fn release(&mut self) {
        self.amp.release();
    }
    pub fn at_pitch(&self) -> f32 {
        self.pitch
    }
}
