//! Three bands, each pushed down from above and up from below.

use crate::*;
use ct_core::viz::HIST;
use ct_dsp::filter::{Biquad, Crossover};
use ct_dsp::meter::k_weighting;
use ct_dsp::util::{OnePoleSmoother, db_to_lin, flush, lerp, smoothstep, time_coef};

/// Seconds shown in each column. History slots hold input and output level in turn.
pub const SECONDS: f32 = 1.6;
pub const SILENT: f32 = -120.0;
/// Most the lift may ever add.
const MAX_LIFT: f32 = 36.0;
/// Milliseconds at Time 100 %, low to high.
const ATTACK: [f32; 3] = [30.0, 15.0, 8.0];
const RELEASE: [f32; 3] = [260.0, 180.0, 120.0];
/// How long a peak is remembered: a little over half a cycle of the lowest note in the band.
const HOLD: [f32; 3] = [40.0, 12.0, 4.0];

pub fn to_db(x: f32) -> f32 {
    20.0 * x.max(1e-6).log10()
}

/// Bend of 6 dB around zero, so that crossing a plate is not heard as an edge.
fn soft(over: f32) -> f32 {
    const W: f32 = 6.0;
    if over <= -W / 2.0 {
        0.0
    } else if over < W / 2.0 {
        (over + W / 2.0).powi(2) / (2.0 * W)
    } else {
        over
    }
}

/// What one band does to a steady level. `down` and `up` are 0..=1, where 1 holds the level at the
/// plate.
#[derive(Clone, Copy)]
pub struct Window {
    pub ceiling: f32,
    pub floor: f32,
    pub down: f32,
    pub up: f32,
    pub guard: f32,
}
impl Window {
    pub fn gain_db(&self, level: f32) -> f32 {
        let trust = smoothstep(((level - self.guard) / 12.0 + 1.0).clamp(0.0, 1.0));
        (self.up * soft(self.floor - level)).min(MAX_LIFT) * trust - self.down * soft(level - self.ceiling)
    }
}

/// Compares K-weighted energy before and after, and returns the gain that evens them out. Listens
/// over a short window after a change, then over an ever longer one, so it settles and stays.
struct Match {
    base: [f32; MATCH],
    settling: usize,
    k: [[Biquad; 2]; 4],
    e: [f64; 2],
    short: f64,
    all: f64,
    wait: f64,
    age: f64,
    gain: OnePoleSmoother,
}
impl Match {
    fn new() -> Self {
        Self {
            base: [0.0; MATCH],
            settling: 0,
            k: std::array::from_fn(|_| [Biquad::new(), Biquad::new()]),
            e: [1e-3; 2],
            short: 0.0,
            all: 0.0,
            wait: 0.1,
            age: 0.0,
            gain: OnePoleSmoother::new(0.0),
        }
    }
    fn prepare(&mut self, sr: f32) {
        for ch in &mut self.k {
            for (f, c) in ch.iter_mut().zip(k_weighting(sr)) {
                f.prepare(sr);
                f.set(c);
            }
        }
        self.gain.prepare(sr, 40.0);
        self.start();
    }
    fn start(&mut self) {
        self.k.iter_mut().flatten().for_each(|f| f.reset());
        (self.e, self.short, self.all, self.wait, self.age) = ([1e-3; 2], 0.0, 0.0, 0.1, 0.0);
        self.gain.reset(0.0);
    }
    /// Only shorten the integration window once the knobs have stopped moving for 150 ms.
    /// The input and output meters still hear every change made by a movement or camera route.
    fn controls(&mut self, c: &Ctx, first: bool) {
        let mut moved = false;
        for (i, last) in self.base.iter_mut().enumerate() {
            let base = c.base_norm(i);
            moved |= i != OUTPUT && i != MIX && *last != base;
            *last = base;
        }
        if first {
            self.settling = 0;
        } else if moved {
            self.settling = (0.15 * c.sr) as usize;
        } else if self.settling > 0 {
            self.settling = self.settling.saturating_sub(c.n);
            if self.settling == 0 {
                self.age = self.age.min(0.3);
            }
        }
    }
    #[inline]
    fn listen(&mut self, x: [f32; 4], dt: f64) {
        let e: [f64; 4] = std::array::from_fn(|i| {
            let [a, b] = &mut self.k[i];
            let y = b.tick(a.tick(x[i])) as f64;
            y * y
        });
        let (a, b) = (e[0] + e[1], e[2] + e[3]);
        self.short += dt / 0.1 * (a - self.short);
        if self.short < 1e-7 {
            self.wait = 0.1;
            return;
        }
        let c = dt / (0.5 * self.age + 0.2);
        self.all += c * (a - self.all);
        self.wait -= dt;
        if self.wait <= 0.0 && self.short > 0.1 * self.all {
            self.age = (self.age + dt).min(20.0);
            self.e[0] += c * (a - self.e[0]);
            self.e[1] += c * (b - self.e[1]);
        }
    }
    fn wanted_db(&self) -> f32 {
        (10.0 * ((self.e[0] + 1e-15) / (self.e[1] + 1e-15)).log10()) as f32
    }
}

pub struct Press {
    sr: f32,
    first: bool,
    shown: bool,
    split: [Crossover; 2],
    peak: [f64; 3],
    gain: [f64; 3],
    tamed: f64,
    level: Match,
    solo: [OnePoleSmoother; 3],
    raw: OnePoleSmoother,
    seen: [f32; 3],
    count: f32,
}

impl Press {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            first: true,
            shown: false,
            split: [Crossover::new(), Crossover::new()],
            peak: [0.0; 3],
            gain: [0.0; 3],
            tamed: 0.0,
            level: Match::new(),
            solo: std::array::from_fn(|_| OnePoleSmoother::new(1.0)),
            raw: OnePoleSmoother::new(0.0),
            seen: [0.0; 3],
            count: 0.0,
        }
    }
}

impl Processor for Press {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.split.iter_mut().for_each(|s| s.prepare(sr, &[120.0, 2500.0]));
        self.level.prepare(sr);
        self.solo.iter_mut().for_each(|s| s.prepare(sr, 6.0));
        self.raw.prepare(sr, 20.0);
        self.shown = false;
        self.reset();
    }
    fn reset(&mut self) {
        self.split.iter_mut().for_each(|s| s.reset());
        (self.peak, self.gain, self.tamed) = ([0.0; 3], [0.0; 3], 0.0);
        self.level.start();
        (self.seen, self.count) = ([0.0; 3], 0.0);
        self.first = true;
    }
    fn tail(&self) -> f32 {
        0.2
    }

    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let sr = self.sr;
        if c.any_changed(&[LOW_SPLIT, HIGH_SPLIT]) {
            let f = [c.get(LOW_SPLIT), c.get(HIGH_SPLIT)];
            self.split.iter_mut().for_each(|s| s.set_freqs(&f));
        }
        let (depth, time, tame) = (c.get(DEPTH), c.get(TIME), c.get(TAME));
        let win: [Window; 3] = std::array::from_fn(|b| Window {
            ceiling: c.get(CEILING + b),
            floor: c.get(FLOOR + b),
            down: depth * c.get(DOWN),
            up: depth * c.get(UP),
            guard: c.get(GUARD),
        });
        let att = ATTACK.map(|t| time_coef(t * time, sr));
        let rel = RELEASE.map(|t| time_coef(t * time, sr));
        // Lift has to be gone before the next hit arrives, or every hit starts with a spike.
        let drop = ATTACK.map(|t| time_coef(t * time.min(1.0) * 0.12, sr));
        let fall = HOLD.map(|t| 1.0 - time_coef(t, sr));
        let tame_c = [time_coef(3.0, sr), time_coef(60.0, sr)];
        let listen = c.choice(LISTEN);
        let mixed = c.get(MIX) > 1e-4;
        self.level.controls(c, self.first);
        if self.first {
            for (b, s) in self.solo.iter_mut().enumerate() {
                s.reset((listen == 0 || listen == b + 1) as u8 as f32);
            }
            self.raw.reset(!mixed as u8 as f32);
            self.first = false;
        }
        if !self.shown {
            for h in 0..3 {
                (0..HIST).for_each(|_| c.viz.push(h, SILENT));
            }
            self.shown = true;
        }
        let mut trim: [ct_core::Ramp; 3] = std::array::from_fn(|b| c.ramp_db(LEVEL + b));
        let (mut out_gain, mut mix) = (c.ramp_db(OUTPUT), c.ramp(MIX));

        let want = if c.on(MATCH) { self.level.wanted_db().clamp(-24.0, 24.0) } else { 0.0 };
        let before = db_to_lin(self.level.gain.value());
        (0..c.n).for_each(|_| _ = self.level.gain.tick(want));
        let mut makeup = ct_core::Ramp::new(before, db_to_lin(self.level.gain.value()), c.n);
        let dt = 1.0 / sr as f64;
        let every = 2.0 * sr * SECONDS / HIST as f32;

        for i in 0..c.n {
            let x = [l[i], r[i]];
            let bands = [self.split[0].tick(x[0]), self.split[1].tick(x[1])];
            let mut lev = [0.0f32; 3];
            for b in 0..3 {
                let p = bands[0][b].abs().max(bands[1][b].abs()) as f64;
                self.peak[b] = flush(p.max(self.peak[b] * fall[b]));
                lev[b] = to_db(self.peak[b] as f32);
                let target = win[b].gain_db(lev[b]) as f64;
                let g = self.gain[b];
                let k = if target > g { rel[b] } else if g > 0.0 { drop[b] } else { att[b] };
                self.gain[b] = g + k * (target - g);
                self.seen[b] = self.seen[b].max(self.peak[b] as f32);
            }
            // Highs may only come so close to the mids. The more tame, the further they stay below.
            let gap = lev[2] + self.gain[2] as f32 - (lev[1] + self.gain[1] as f32) + 4.0 + 10.0 * tame;
            let hold_back = (soft(gap).min(18.0) * tame) as f64;
            self.tamed += tame_c[(hold_back < self.tamed) as usize] * (hold_back - self.tamed);

            let g: [f32; 3] = std::array::from_fn(|b| {
                let tamed = if b == 2 { self.tamed as f32 } else { 0.0 };
                db_to_lin(self.gain[b] as f32 - tamed) * trim[b].tick()
            });
            let s: [f32; 3] = std::array::from_fn(|b| {
                self.solo[b].tick((listen == 0 || listen == b + 1) as u8 as f32)
            });
            let mut dry = [0.0f32; 2];
            let mut wet = [0.0f32; 2];
            let mut heard = [0.0f32; 4];
            for ch in 0..2 {
                for b in 0..3 {
                    let v = bands[ch][b];
                    heard[ch] += v;
                    heard[2 + ch] += v * g[b];
                    dry[ch] += v * s[b];
                    wet[ch] += v * g[b] * s[b];
                }
            }
            self.level.listen(heard, dt);
            let (m, o, u) = (mix.tick(), out_gain.tick(), makeup.tick());
            // The split bends phase, so the dry half of the mix is the split signal put back
            // together. Only at 0 % is the untouched input used.
            let raw = self.raw.tick(!mixed as u8 as f32);
            l[i] = lerp(lerp(dry[0], wet[0] * u, m), x[0], raw) * o;
            r[i] = lerp(lerp(dry[1], wet[1] * u, m), x[1], raw) * o;

            self.count += 1.0;
            if self.count >= every {
                self.count -= every;
                for b in 0..3 {
                    let v = to_db(self.seen[b]);
                    let tamed = if b == 2 { self.tamed as f32 } else { 0.0 };
                    c.viz.push(b, v);
                    c.viz.push(b, v + self.gain[b] as f32 - tamed);
                    self.seen[b] = 0.0;
                }
            }
        }
        for b in 0..3 {
            let tamed = if b == 2 { self.tamed as f32 } else { 0.0 };
            c.viz.set(b, self.gain[b] as f32 - tamed);
            c.viz.set(5 + b, to_db(self.peak[b] as f32));
        }
        c.viz.set(3, self.tamed as f32);
        c.viz.set(4, self.level.gain.value());
    }
}
