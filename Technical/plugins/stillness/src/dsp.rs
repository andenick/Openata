//! One spectral frame at a time: follow, hold, wander, spread.
//!
//! Every bin remembers a level and a direction per channel. While the input is as loud as what is
//! remembered, the memory follows it exactly. When the input falls away, the memory keeps turning
//! at the speed last measured and fades at the rate of Blur, or not at all under Freeze.

use crate::*;
use ct_dsp::Complex;
use ct_dsp::delay::DelayLine;
use ct_dsp::spectral::StereoStft;
use ct_dsp::util::{Ramp, Rng, db_to_lin, smoothstep};
use std::f32::consts::{FRAC_PI_2, TAU};

type C32 = Complex<f32>;

const OVERLAP: usize = 8;
/// Rows of the spectrogram, logarithmic from `BOTTOM` to `TOP` Hz.
pub const ROWS: usize = 96;
pub const BOTTOM: f32 = 60.0;
pub const TOP: f32 = 16_000.0;
/// Columns kept, and frames per column.
pub const COLUMNS: usize = 64;
const EVERY: usize = 4;
/// Each published number packs three cells of eight bits; four histories take eight numbers each.
pub const PACKED: usize = ROWS / 3 / 4;
/// Level of the darkest and the lightest code, in dB.
pub const DARK: f32 = -14.0;
pub const PALE: f32 = -76.0;

/// Settings of one frame.
struct Set {
    freeze: bool,
    decay: f32,
    attack: f32,
    smear: f32,
    tilt: f32,
    low: f32,
    high: f32,
    drift: f32,
    spread: f32,
    dry: f32,
    wet: f32,
}

/// Slow random motion of one partial: pitch and level, common and per side.
#[derive(Clone, Copy, Default)]
struct Wander {
    v: [f32; 4],
}

struct Memory {
    sr: f32,
    hop: f32,
    scale: f32,
    held: [Vec<C32>; 2],
    last: [Vec<C32>; 2],
    /// Smoothed product of successive frames; its angle is the turn per hop.
    turn: Vec<C32>,
    level: Vec<f32>,
    /// 1 where the memory is just the present input.
    live: Vec<f32>,
    /// Output gain of the wandering level, per side.
    sway: [Vec<f32>; 2],
    wander: Vec<Wander>,
    /// Running sums of held energy per side, for Smear.
    sums: [Vec<f64>; 2],
    circle: Vec<C32>,
    /// Share in the held band and Tilt gain per bin, and the settings they were made for.
    mask: Vec<f32>,
    colour: Vec<f32>,
    made_for: [f32; 3],
    /// Bin range of each picture row.
    rows: Vec<(f32, f32)>,
    rng: Rng,
    frozen: bool,
    frames: u32,
    before: f32,
    frame: usize,
}

impl Memory {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            hop: 512.0,
            scale: 1.0,
            held: [vec![], vec![]],
            last: [vec![], vec![]],
            turn: vec![],
            level: vec![],
            live: vec![],
            sway: [vec![], vec![]],
            wander: vec![],
            sums: [vec![], vec![]],
            mask: vec![],
            colour: vec![],
            made_for: [0.0; 3],
            circle: (0..256).map(|k| C32::from_polar(1.0, k as f32 / 256.0 * TAU)).collect(),
            rows: vec![(0.0, 0.0); ROWS],
            rng: Rng::new(77),
            frozen: false,
            frames: 0,
            before: 0.0,
            frame: 0,
        }
    }
    fn prepare(&mut self, sr: f32, stft: &StereoStft) {
        let n = stft.bins();
        (self.sr, self.hop, self.scale) = (sr, stft.hop() as f32, stft.amplitude_scale());
        for v in self.held.iter_mut().chain(&mut self.last).chain([&mut self.turn]) {
            *v = vec![C32::default(); n];
        }
        for v in self.sway.iter_mut().chain([&mut self.level, &mut self.live, &mut self.mask, &mut self.colour]) {
            *v = vec![0.0; n];
        }
        self.sums = [vec![0.0; n + 1], vec![0.0; n + 1]];
        self.wander = vec![Wander::default(); n];
        let step = (TOP / BOTTOM).ln() / ROWS as f32;
        for (k, r) in self.rows.iter_mut().enumerate() {
            // Below 32 kHz the picture reaches higher than the sound.
            let bin = |k: f32| (BOTTOM * (k * step).exp() / stft.bin_hz(1)).min(n as f32 - 2.0);
            *r = (bin(k as f32), bin(k as f32 + 1.0));
        }
        self.made_for = [0.0; 3];
        self.reset();
    }
    fn reset(&mut self) {
        for v in self.held.iter_mut().chain(&mut self.last).chain([&mut self.turn]) {
            v.fill(C32::default());
        }
        self.level.fill(0.0);
        self.live.fill(0.0);
        self.sway.iter_mut().for_each(|v| v.fill(1.0));
        self.rng = Rng::new(77);
        for w in &mut self.wander {
            w.v = std::array::from_fn(|_| self.rng.gaussian());
        }
        (self.frozen, self.frames, self.before, self.frame) = (false, 0, 0.0, 0);
    }

    /// How much of bin `k` belongs to the held band: 0 to 1 over a third of an octave.
    fn band(&self, k: f32, s: &Set) -> f32 {
        let hz = (k * self.sr / ((self.level.len() - 1) as f32 * 2.0)).max(1.0);
        let up = if s.low <= 20.5 { 1.0 } else { smoothstep((hz / s.low).log2() * 3.0 + 0.5) };
        let down = if s.high >= 19_500.0 { 1.0 } else { smoothstep((s.high / hz).log2() * 3.0 + 0.5) };
        up * down
    }

    /// Bins to either side over which Smear spreads: up to nearly a semitone, and three bins.
    fn reach(smear: f32, k: f32) -> usize {
        1 + (smear * 3.0 + smear * smear * 0.05 * k) as usize
    }

    /// Lets the memory run on by one hop, partial by partial, so that all bins of a partial turn
    /// together and its shape in the spectrum stays intact. Called half way between two frames,
    /// because it is as much work as a frame itself.
    fn advance(&mut self, s: &Set) {
        let n = self.level.len();
        let keep = (-self.hop / (0.8 * self.sr)).exp();
        let push = (1.0 - keep * keep).sqrt();
        // Up to about 25 cents and 5 dB at full.
        let cents = 25.0 * s.drift.powf(1.4);
        let dbs = 5.0 * s.drift;
        let mut from = 0;
        let mut peak = 0;
        let mut k = 1;
        while k <= n {
            // A region ends at the valley between two peaks.
            let edge = k == n || (k + 1 < n && self.level[k] <= self.level[k - 1] && self.level[k] < self.level[k + 1]);
            if k < n && self.level[k] > self.level[peak.max(from)] {
                peak = k;
            }
            if edge {
                let p = peak.max(from);
                let (lo, hi) = (p.saturating_sub(1).max(from), (p + 1).min(k - 1).max(p));
                let sum: C32 = self.turn[lo..=hi].iter().sum();
                let size = sum.norm();
                let mut rot = [if size > 1e-20 { sum / size } else { C32::new(1.0, 0.0) }; 2];
                let mut sway = [1.0; 2];
                if s.drift > 0.0 {
                    let w = &mut self.wander[p];
                    for v in &mut w.v {
                        *v = *v * keep + push * self.rng.gaussian();
                    }
                    let hz = p as f32 * self.sr / ((n - 1) as f32 * 2.0);
                    let turn = TAU * hz * cents * 5.78e-4 * self.hop / self.sr;
                    for c in 0..2 {
                        let side = if c == 0 { s.spread } else { -s.spread };
                        rot[c] *= C32::from_polar(1.0, turn * (w.v[0] + side * w.v[1]));
                        sway[c] = db_to_lin(dbs * (w.v[2] + side * w.v[3]) * 0.7);
                    }
                }
                for c in 0..2 {
                    for h in &mut self.held[c][from..k] {
                        *h *= rot[c];
                    }
                    self.sway[c][from..k].fill(sway[c]);
                }
                from = k;
                peak = k;
            }
            k += 1;
        }
    }

    /// Lets the memory follow the input wherever that is louder, and fade elsewhere.
    fn follow(&mut self, x: [&[C32]; 2], s: &Set) {
        for k in 0..self.level.len() {
            let (a, b) = (x[0][k], x[1][k]);
            let t = (a.norm_sqr() + b.norm_sqr()).sqrt();
            let old = self.level[k];
            let new = if t < old { t.max(old * s.decay) } else { old + (t - old) * s.attack };
            let near = if new > 1e-9 { (t / new).min(1.0) } else { 1.0 };
            self.live[k] = near;
            if near > 0.6 {
                let c = a * self.last[0][k].conj() + b * self.last[1][k].conj();
                self.turn[k] = self.turn[k] * 0.5 + c;
            }
            let lock = smoothstep((near - 0.6) * 2.5);
            let grown = if old > 1e-12 { new / old } else { 0.0 };
            let given = if t > 1e-12 { new / t } else { 0.0 };
            let mut h = [self.held[0][k] * (grown * (1.0 - lock)) + a * (given * lock), self.held[1][k] * (grown * (1.0 - lock)) + b * (given * lock)];
            if lock > 0.0 && lock < 1.0 {
                // Two directions blended are shorter than either.
                let size = (h[0].norm_sqr() + h[1].norm_sqr()).sqrt();
                let g = if size > 1e-12 { new / size } else { 0.0 };
                h = h.map(|v| v * g);
            }
            (self.held[0][k], self.held[1][k]) = (h[0], h[1]);
            self.level[k] = if new > 1e-9 { new } else { 0.0 };
        }
    }

    fn run(&mut self, l: &mut [C32], r: &mut [C32], s: &Set, viz: &Viz) {
        let n = l.len();
        let bin = self.sr / ((n - 1) as f32 * 2.0);
        if self.made_for != [s.low, s.high, s.tilt] {
            self.made_for = [s.low, s.high, s.tilt];
            for k in 0..n {
                self.mask[k] = self.band(k as f32, s);
                self.colour[k] = db_to_lin(s.tilt * ((k as f32 * bin).max(40.0) / 1000.0).log2());
            }
        }
        if !(self.frozen && s.freeze) {
            self.follow([l, r], s);
            for (v, x) in self.last.iter_mut().zip([&*l, &*r]) {
                v.copy_from_slice(x);
            }
        }
        let (mut now, mut held_now) = (0.0, 0.0);
        for k in 1..n - 1 {
            let b = self.mask[k];
            now += b * (l[k].norm_sqr() + r[k].norm_sqr());
            held_now += b * self.level[k] * self.level[k];
        }
        // Sine-peak power to mean power is a half; the squared window spreads each partial's
        // energy over neighbours by half as much again.
        let to_db = |e: f32| (10.0 * (e * self.scale * self.scale / 3.0).max(1e-12).log10()).max(-120.0);
        if s.freeze && !self.frozen {
            // Wait for a sound, and for its attack to be over.
            self.frozen = to_db(held_now) > -66.0 && now < 1.26 * self.before && self.before > 0.0;
        } else if !s.freeze {
            self.frozen = false;
        }
        self.before = now;
        self.frames = if self.frozen { self.frames + 1 } else { 0 };
        if self.frozen {
            self.live.fill(0.0);
        }

        let theta = s.smear * FRAC_PI_2;
        let (plain, noisy) = (theta.cos(), if s.smear > 0.0 { theta.sin() * (OVERLAP as f32).sqrt() } else { 0.0 });
        if noisy > 0.0 {
            for c in 0..2 {
                let mut sum = 0.0;
                for k in 0..n {
                    sum += self.held[c][k].norm_sqr() as f64;
                    self.sums[c][k + 1] = sum;
                }
            }
        }
        let (mut lingering, mut total) = (0.0, 0.0);
        for k in 0..n {
            let band = self.mask[k];
            let x = [l[k], r[k]];
            if band <= 0.0 {
                (l[k], r[k]) = (x[0] * (1.0 - s.dry), x[1] * (1.0 - s.dry));
                continue;
            }
            let near = self.live[k];
            let colour = self.colour[k];
            // Up to half way the original is there in full, and the memory only adds what the
            // original no longer has. Beyond, the memory takes over.
            let g = (1.0 - near) * s.wet + near * (1.0 - s.dry);
            let e = self.level[k] * self.level[k] * band * band;
            total += e;
            lingering += e * (1.0 - near);
            let mut phase = 0usize;
            for c in 0..2 {
                let sway = 1.0 + (self.sway[c][k] - 1.0) * (1.0 - near);
                let mut y = self.held[c][k] * (plain * g);
                if noisy > 0.0 {
                    let half = Self::reach(s.smear, k as f32);
                    let (a, b) = (k.saturating_sub(half), (k + half + 1).min(n));
                    let size = ((self.sums[c][b] - self.sums[c][a]).max(0.0) as f32 / (b - a) as f32).sqrt();
                    let any = (self.rng.next_u32() >> 24) as usize;
                    phase = if c == 0 { any } else { phase + (any as f32 * s.spread) as usize };
                    y += self.circle[phase & 255] * (size * noisy * s.wet);
                }
                let out = x[c] * ((1.0 - s.dry) * (1.0 - band)) + y * (band * colour * sway);
                if c == 0 { l[k] = out } else { r[k] = out }
            }
        }

        viz.set(slot::FROZEN, self.frozen as u8 as f32);
        viz.set(slot::WAITING, (s.freeze && !self.frozen) as u8 as f32);
        viz.set(slot::SECONDS, self.frames as f32 * self.hop / self.sr);
        viz.set(slot::HELD, if total > 1e-9 { 100.0 * lingering / total } else { 0.0 });
        viz.set(slot::HELD_DB, to_db(held_now));
        viz.set(slot::LIVE_DB, to_db(now));
        self.frame += 1;
        if self.frame % EVERY == 0 {
            self.draw(s, viz);
        }
    }

    /// Publishes one column of the spectrogram: level in five bits, liveness in three.
    fn draw(&self, s: &Set, viz: &Viz) {
        let mut word = 0u32;
        for (row, &(a, b)) in self.rows.iter().enumerate() {
            let (lo, hi) = (a.floor() as usize, b.ceil() as usize);
            let (mut e, mut near) = (0.0, 0.0);
            if hi - lo <= 3 {
                // Rows finer than bins: interpolate.
                let at = 0.5 * (a + b);
                let (i, f) = (at as usize, at.fract());
                e = self.level[i] + (self.level[i + 1] - self.level[i]) * f;
                near = self.live[i] + (self.live[i + 1] - self.live[i]) * f;
            } else {
                for k in lo..hi {
                    if self.level[k] > e {
                        (e, near) = (self.level[k], self.live[k]);
                    }
                }
            }
            if s.smear > 0.0 {
                // What Smear spreads shows as spread.
                let mid = 0.5 * (a + b);
                let half = Self::reach(s.smear, mid) as f32 + 0.5 * (b - a);
                let (i, j) = ((mid - half).max(0.0) as usize, ((mid + half) as usize + 1).min(self.level.len()));
                let all: f64 = self.sums.iter().map(|v| v[j] - v[i]).sum();
                let (sin, cos) = (s.smear * FRAC_PI_2).sin_cos();
                e = (e * e * cos * cos + (all.max(0.0) as f32 / (j - i) as f32) * sin * sin).sqrt();
                near *= cos;
            }
            let band = self.band(0.5 * (a + b), s);
            let level = 20.0 * (e * self.scale).max(1e-6).log10();
            let code = ((level - PALE) / (DARK - PALE) * 31.0).round().clamp(0.0, 31.0) as u32;
            // Outside the held band nothing is remembered; what is there is live by definition.
            let show = if self.live[lo] >= 1.0 && band < 0.5 { 1.0 } else { near };
            let gone = band < 0.5 && show < 0.9;
            let cell = if gone { 7 } else { code << 3 | (show * 7.0).round() as u32 };
            word = word << 8 | cell;
            if row % 3 == 2 {
                viz.push(row / 3 / PACKED, word as f32);
                word = 0;
            }
        }
    }
}

pub struct Stillness {
    stft: StereoStft,
    memory: Memory,
    dry: [DelayLine; 2],
    /// Dry gain, ramped over one hop so that it moves with the frames.
    level: Ramp,
    first: bool,
    /// Samples until the memory runs on.
    rest: usize,
    start: usize,
}

impl Stillness {
    pub fn new() -> Self {
        Self {
            stft: StereoStft::new(),
            memory: Memory::new(),
            dry: std::array::from_fn(|_| DelayLine::new()),
            level: Ramp::new(1.0),
            first: true,
            rest: 0,
            start: 0,
        }
    }
}

impl Processor for Stillness {
    fn prepare(&mut self, sr: f32) {
        // 85 to 93 ms at every rate.
        let n = if sr < 50_000.0 { 4096 } else if sr < 100_000.0 { 8192 } else { 16_384 };
        self.stft.prepare(sr, n, OVERLAP);
        self.memory.prepare(sr, &self.stft);
        self.dry = std::array::from_fn(|_| DelayLine::with_capacity(n + 4));
        self.level.prepare(sr, 20.0);
        self.reset();
    }
    fn reset(&mut self) {
        self.stft.reset();
        self.memory.reset();
        self.dry.iter_mut().for_each(DelayLine::reset);
        self.first = true;
        self.rest = (self.stft.hop() / 2).saturating_sub(self.start);
    }
    fn set_start(&mut self, samples: usize) -> bool {
        self.start = samples % self.stft.hop();
        self.stft.set_start(samples);
        true
    }
    fn latency(&self) -> usize {
        self.stft.latency()
    }
    fn tail(&self) -> f32 {
        30.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let hop = self.stft.hop() as f32 / c.sr;
        let mix = c.get(MIX);
        let blur = c.get(BLUR);
        let fade = c.get(FADE_IN) * 1e-3;
        let (low, high) = (c.get(LOW), c.get(HIGH));
        let set = Set {
            freeze: c.on(FREEZE),
            decay: if blur < 0.02 { 0.0 } else { 10f32.powf(-3.0 * hop / blur) },
            // The time in which a new note has nearly arrived.
            attack: if fade < 0.005 { 1.0 } else { 1.0 - (-2.5 * hop / fade).exp() },
            smear: c.get(SMEAR),
            tilt: c.get(TILT),
            low: low.min(high),
            high: high.max(low),
            drift: c.get(DRIFT),
            spread: c.get(SPREAD),
            dry: (2.0 - 2.0 * mix).min(1.0),
            wet: (2.0 * mix).min(1.0),
        };
        if self.first {
            self.level.reset(set.dry);
            self.first = false;
        }
        self.level.set_target(set.dry);
        let mut out = c.ramp_db(OUTPUT);
        let n = self.stft.latency();
        let viz = c.viz;
        for i in 0..c.n {
            self.dry[0].push(l[i]);
            self.dry[1].push(r[i]);
            if self.rest > 0 {
                self.rest -= 1;
                if self.rest == 0 {
                    self.memory.advance(&set);
                }
            }
            let (memory, rest, half) = (&mut self.memory, &mut self.rest, self.stft.hop() / 2);
            let (a, b) = self.stft.tick(l[i], r[i], |x, y| {
                memory.run(x, y, &set, viz);
                *rest = half;
            });
            let (d, g) = (self.level.tick(), out.tick());
            l[i] = (self.dry[0].read(n) * d + a) * g;
            r[i] = (self.dry[1].read(n) * d + b) * g;
        }
    }
}
