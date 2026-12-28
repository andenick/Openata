//! The grain cloud: a recording of the last ten seconds and up to 128 short windows into it.
//!
//! `ct_dsp::grain` has the same job, but keeps grain positions to itself (the picture needs them)
//! and aliases when pitched up, so this engine reads through an 8-point windowed sinc and keeps
//! band-limited copies of the recording for higher pitches.

use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::util::{Rng, semitones_to_ratio};

pub const POOL: usize = 128;
pub const BUFFER_S: f32 = 10.0;
const TAPS: usize = 8;
const PHASES: usize = 1024;
/// Highest speed served by each copy of the recording.
const SPEEDS: [f32; 4] = [1.03, 1.6, 2.6, 4.2];

/// Settings read when a grain starts.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// Seconds behind the present, and random extra seconds.
    pub position: f32,
    pub spray: f32,
    pub size: f32,
    pub density: f32,
    /// Semitones.
    pub pitch: f32,
    /// 0 = even timing and equal lengths, 1 = random.
    pub texture: f32,
    pub spread: f32,
    /// Chance of another note, and which notes; an empty slice means free detuning.
    pub scatter: f32,
    pub notes: &'static [f32],
    pub backwards: f32,
    /// -1 = pluck, 0 = even, 1 = swell.
    pub envelope: f32,
}

#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    /// Position in the recording, in samples since the start, and speed.
    pos: f64,
    rate: f64,
    age: f32,
    step: f32,
    attack: f32,
    gain: [f32; 2],
    copy: usize,
    semis: f32,
    pan: f32,
}

/// What the picture needs to know about a grain.
#[derive(Clone, Copy, Default)]
pub struct Sight {
    /// Seconds behind the present.
    pub back: f32,
    pub semis: f32,
    pub pan: f32,
    /// Window now, 0..=1.
    pub level: f32,
}

pub struct Cloud {
    sr: f32,
    /// The recording and its band-limited copies, interleaved stereo.
    tape: [Vec<[f32; 2]>; 4],
    filters: [[[Svf; 3]; 2]; 3],
    mask: usize,
    written: u64,
    /// 1 while recording, 0 while frozen; in between the seam is faded.
    record: f32,
    sinc: Vec<[f32; TAPS]>,
    grains: Vec<Grain>,
    until: f32,
    /// The grain that started last, which the next one lines up with.
    newest: usize,
    rng: Rng,
}

impl Cloud {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            tape: std::array::from_fn(|_| vec![]),
            filters: std::array::from_fn(|_| std::array::from_fn(|_| std::array::from_fn(|_| Svf::new()))),
            mask: 0,
            written: 0,
            record: 1.0,
            sinc: kernel(),
            grains: vec![Grain::default(); POOL],
            until: 0.0,
            newest: 0,
            rng: Rng::new(0xC10D),
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        let n = ((BUFFER_S * sr) as usize).next_power_of_two();
        self.mask = n - 1;
        self.tape.iter_mut().for_each(|t| *t = vec![[0.0; 2]; n]);
        for (copy, speed) in self.filters.iter_mut().zip(&SPEEDS[1..]) {
            for side in copy {
                for (f, q) in side.iter_mut().zip([0.518, 0.707, 1.932]) {
                    f.prepare(sr);
                    f.set(SvfMode::Lowpass, 0.43 * sr / speed, q, 0.0);
                }
            }
        }
        self.reset();
    }
    pub fn reset(&mut self) {
        // Only what was written since the last time: clearing all of it takes longer than a buffer.
        let used = (self.written as usize).saturating_sub(self.mask + 1).min(self.mask + 1);
        self.tape.iter_mut().for_each(|t| t[..used].fill([0.0; 2]));
        self.filters.iter_mut().flatten().flatten().for_each(Svf::reset);
        self.grains.fill(Grain::default());
        self.written = (self.mask + 1) as u64;
        self.record = 1.0;
        self.until = 0.0;
        self.newest = 0;
        self.rng = Rng::new(0xC10D);
    }
    pub fn active(&self) -> usize {
        self.grains.iter().filter(|g| g.on).count()
    }
    pub fn sight(&self, k: usize) -> Option<Sight> {
        let g = &self.grains[k];
        g.on.then(|| Sight {
            back: ((self.written as f64 - g.pos) / self.sr as f64) as f32,
            semis: g.semis,
            pan: g.pan,
            level: window(g.age, g.attack),
        })
    }
    /// Records one sample unless frozen.
    #[inline]
    pub fn write(&mut self, x: [f32; 2], frozen: bool) {
        // Four milliseconds of fade on both sides of a freeze, so the seam cannot click.
        let step = 250.0 / self.sr;
        self.record = (self.record + if frozen { -step } else { step }).clamp(0.0, 1.0);
        if self.record <= 0.0 {
            return;
        }
        let x = x.map(|v| v * self.record);
        let at = self.written as usize & self.mask;
        self.tape[0][at] = x;
        for (copy, tape) in self.filters.iter_mut().zip(&mut self.tape[1..]) {
            tape[at] = [0, 1].map(|c| copy[c].iter_mut().fold(x[c], |v, f| f.tick(v)));
        }
        self.written += 1;
    }
    /// Seconds between grains for the timer; `trigger` can also be called directly.
    #[inline]
    pub fn clock(&mut self, s: &Shape) {
        self.until -= 1.0;
        while self.until <= 0.0 {
            let late = -self.until;
            let gap = self.sr / s.density.clamp(0.1, 1000.0);
            let loose = s.texture.min(1.0);
            self.until += (gap * (1.0 + 0.95 * loose * self.rng.bipolar())).max(1.0);
            self.trigger(s, late, s.density);
        }
    }
    /// Starts a grain that began `late` samples ago. `rate` is grains per second, for the level.
    pub fn trigger(&mut self, s: &Shape, late: f32, rate: f32) {
        let Some(slot) = self.grains.iter().position(|g| !g.on) else {
            return;
        };
        let sr = self.sr;
        let rng = &mut self.rng;
        let mut semis = s.pitch;
        if rng.uniform() < s.scatter.sqrt() {
            semis += if s.notes.is_empty() { 12.0 * s.scatter * s.scatter * rng.bipolar() } else { s.notes[(rng.uniform() * s.notes.len() as f32) as usize % s.notes.len()] };
        }
        let speed = semitones_to_ratio(semis.clamp(-36.0, 24.0)) as f64;
        // Lengths vary up to a factor of two and a half each way.
        let len = (s.size * 2.5f32.powf(s.texture * s.texture * rng.bipolar())).clamp(0.004, 2.0);
        let back = rng.uniform() < s.backwards;
        let span = len as f64 * speed * sr as f64;
        let reach = TAPS as f64;
        // Stay clear of the present: forwards at speed 1 a live grain runs along with it, a frozen
        // one must begin a whole length before the end.
        let run = if back {
            0.0
        } else if self.record < 1.0 {
            span
        } else {
            span - len as f64 * sr as f64
        };
        let least = run.max(0.0) + reach;
        // A reversed grain covers the same stretch from its far end, moving away from the present.
        let most = (self.mask as f64 - reach) - if back { span + len as f64 * sr as f64 } else { len as f64 * sr as f64 };
        let wish = (s.position + s.spray * rng.uniform()) as f64 * sr as f64;
        let mut pos = self.written as f64 - wish.max(least).min(most.max(least));
        let rate_now = if back { -speed } else { speed };
        // Smooth clouds: move the start by a few milliseconds to where the wave agrees with the
        // grain before, so overlapping grains of one note keep one pitch and one level.
        let mut agree = 0.0;
        let before = self.grains[self.newest];
        if s.texture < 1.0 && before.on && before.rate == rate_now && !back {
            let room = (0.016 * (1.0 - s.texture) * sr) as f64;
            let room = room.min(pos - (self.written as f64 - most)).max(0.0);
            let (shift, match_) = self.line_up(before.pos, pos, room as usize);
            pos -= shift as f64;
            agree = match_;
        }
        if speed == 1.0 {
            pos = pos.floor();
        }
        // Level. Aligned copies of the same sound add up in step, scattered ones by power.
        let overlap = (rate * s.size).min(POOL as f32);
        let detune = ((speed - 1.0).abs() * s.size as f64 * 400.0) as f32;
        let apart = s.spray * 150.0 + detune + 30.0 * s.scatter + 4.0 * s.texture * s.texture + 30.0 * s.backwards;
        let together = (-apart).exp().max(agree * agree);
        let in_step = (0.5 * overlap).max(1.0);
        let by_power = (0.375 * overlap).sqrt().max(0.7);
        let gain = 1.0 / (by_power + together * (in_step - by_power));
        let side = self.rng.bipolar();
        let pan = s.spread * side.abs().powf(0.6).copysign(side);
        let copy = SPEEDS.iter().position(|v| speed <= *v as f64).unwrap_or(3);
        let step = 1.0 / (len * sr);
        self.newest = slot;
        self.grains[slot] = Grain {
            on: true,
            pos: pos + rate_now * late as f64,
            rate: rate_now,
            age: late * step,
            step,
            attack: (0.5 + 0.5 * s.envelope).clamp(0.02, 0.98),
            gain: [gain * (1.0 - pan).min(1.0), gain * (1.0 + pan).min(1.0)],
            copy,
            semis,
            pan,
        };
    }
    /// Finds how far before `at` (up to `room` samples) the recording best matches the stretch from
    /// `like` on. Returns the distance and the correlation, 0..=1.
    fn line_up(&self, like: f64, at: f64, room: usize) -> (usize, f32) {
        const POINTS: usize = 80;
        // The darkest copy is band-limited to 5 kHz at 48 kHz, so every fourth sample will do.
        let tape = &self.tape[3];
        let hop = ((self.sr / 12_000.0) as usize).max(1);
        let get = |i: usize| {
            let v = tape[i & self.mask];
            v[0] + v[1]
        };
        let (a, b) = (like as i64 as usize, at as i64 as usize);
        let mut want = [0.0f32; POINTS];
        for (k, w) in want.iter_mut().enumerate() {
            *w = get(a.wrapping_add(k * hop));
        }
        let e: f32 = want.iter().map(|v| v * v).sum();
        let score = |shift: usize| {
            let (mut dot, mut own) = (0.0f32, 1e-9f32);
            for (k, w) in want.iter().enumerate() {
                let v = get(b.wrapping_sub(shift).wrapping_add(k * hop));
                dot += w * v;
                own += v * v;
            }
            dot / (own * e + 1e-12).sqrt()
        };
        let mut best = (0, score(0));
        for shift in (hop..=room).step_by(hop) {
            let c = score(shift);
            if c > best.1 + 1e-4 {
                best = (shift, c);
            }
        }
        // Then to the sample.
        let centre = best.0;
        for shift in centre.saturating_sub(hop - 1)..(centre + hop).min(room + 1) {
            let c = score(shift);
            if c > best.1 + 1e-5 {
                best = (shift, c);
            }
        }
        (best.0, best.1.clamp(0.0, 1.0))
    }
    /// Sum of all grains.
    #[inline]
    pub fn read(&mut self) -> [f32; 2] {
        let mut y = [0.0f32; 2];
        for g in self.grains.iter_mut().filter(|g| g.on) {
            let i = g.pos.floor();
            let k = &self.sinc[((g.pos - i) * PHASES as f64) as usize & (PHASES - 1)];
            let tape = &self.tape[g.copy];
            let from = (i as i64 as usize).wrapping_sub(TAPS / 2 - 1);
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for (j, k) in k.iter().enumerate() {
                let v = tape[from.wrapping_add(j) & self.mask];
                a += v[0] * k;
                b += v[1] * k;
            }
            let w = window(g.age, g.attack);
            // Panning turns one side down and never moves sound across, so the input's own width stays.
            y[0] += a * w * g.gain[0];
            y[1] += b * w * g.gain[1];
            g.pos += g.rate;
            g.age += g.step;
            g.on = g.age < 1.0;
        }
        y
    }
}

/// Raised cosine up over `attack` and down over the rest.
#[inline]
fn window(age: f32, attack: f32) -> f32 {
    let t = if age < attack { age / attack } else { (1.0 - age) / (1.0 - attack) };
    0.5 - 0.5 * ct_dsp::util::sin_turns(0.25 + 0.5 * t.clamp(0.0, 1.0))
}

/// Interpolation filters for every fraction of a sample (Kaiser window, beta 5).
fn kernel() -> Vec<[f32; TAPS]> {
    let bessel = |x: f64| (1..25).fold((1.0, 1.0), |(sum, t), k| { let t = t * (x / 2.0 / k as f64).powi(2); (sum + t, t) }).0;
    (0..PHASES)
        .map(|p| {
            let f = p as f64 / PHASES as f64;
            let mut h: [f64; TAPS] = std::array::from_fn(|j| {
                let x = j as f64 - (TAPS / 2 - 1) as f64 - f;
                let w = 1.0 - (x / (TAPS / 2) as f64).powi(2);
                let s = if x.abs() < 1e-9 { 1.0 } else { (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x) };
                s * bessel(5.0 * w.max(0.0).sqrt()) / bessel(5.0)
            });
            let sum: f64 = h.iter().sum();
            h.iter_mut().for_each(|v| *v /= sum);
            h.map(|v| v as f32)
        })
        .collect()
}
