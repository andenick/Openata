//! One key: its string, the wave read from it, and two scanners.

use crate::string::{Law, STEPS, Slow, WAVES, bump, path};
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::synth::Adsr;
use ct_dsp::util::{Rng, midi_to_hz};
use realfft::num_complex::Complex;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

const SHAPE: usize = 512;
const TABLE: usize = 1024;

/// Transforms and work space, shared by the voices.
pub struct Kit {
    shape: Arc<dyn ComplexToReal<f32>>,
    look: Arc<dyn RealToComplex<f32>>,
    table: Arc<dyn ComplexToReal<f32>>,
    small: Vec<Complex<f32>>,
    large: Vec<Complex<f32>>,
    /// The shape, with one place before and two behind it, so that reading needs no wrap.
    line: Vec<f32>,
    read: Vec<f32>,
    /// Where the scanner reads, for the path and amount in `walked`.
    walk: Vec<(u16, f32)>,
    walked: (usize, f32),
    scratch: Vec<Complex<f32>>,
}
impl Kit {
    pub fn new() -> Self {
        let mut p = RealFftPlanner::new();
        let (shape, look, table) = (p.plan_fft_inverse(SHAPE), p.plan_fft_forward(SHAPE), p.plan_fft_inverse(TABLE));
        let n = shape.get_scratch_len().max(look.get_scratch_len()).max(table.get_scratch_len());
        Self {
            small: shape.make_input_vec(),
            large: table.make_input_vec(),
            line: vec![0.0; SHAPE + 3],
            read: vec![0.0; SHAPE],
            walk: vec![(0, 0.0); SHAPE],
            walked: (0, 0.0),
            scratch: vec![Complex::default(); n],
            shape,
            look,
            table,
        }
    }
    /// Reads `slow` along the path and writes one clean cycle: no partial above `limit`.
    fn scan(&mut self, slow: &Slow, kind: usize, amount: f32, limit: usize, out: &mut [f32]) {
        let limit = limit.clamp(1, SHAPE / 2 - 1);
        self.large.fill(Complex::default());
        if amount < 1e-3 {
            for (k, x) in slow.x.iter().enumerate().take(limit) {
                self.large[k + 1] = Complex::new(0.5 * x.0, -0.5 * x.1);
            }
        } else {
            self.small.fill(Complex::default());
            for (k, x) in slow.x.iter().enumerate() {
                self.small[k + 1] = Complex::new(0.5 * x.0, -0.5 * x.1);
            }
            let _ = self.shape.process_with_scratch(&mut self.small, &mut self.line[1..=SHAPE], &mut self.scratch);
            self.line[0] = self.line[SHAPE];
            self.line[SHAPE + 1] = self.line[1];
            self.line[SHAPE + 2] = self.line[2];
            if self.walked != (kind, amount) {
                self.walked = (kind, amount);
                for (i, w) in self.walk.iter_mut().enumerate() {
                    let at = path(kind, amount, i as f32 / SHAPE as f32).rem_euclid(1.0) * SHAPE as f32;
                    *w = ((at as usize & (SHAPE - 1)) as u16, at.fract());
                }
            }
            for (y, (j, u)) in self.read.iter_mut().zip(&self.walk) {
                let p = &self.line[*j as usize..*j as usize + 4];
                *y = ct_dsp::delay::hermite(p[0], p[1], p[2], p[3], *u);
            }
            let _ = self.look.process_with_scratch(&mut self.read, &mut self.small, &mut self.scratch);
            for k in 1..=limit {
                self.large[k] = self.small[k] / SHAPE as f32;
            }
        }
        let _ = self.table.process_with_scratch(&mut self.large, &mut out[1..=TABLE], &mut self.scratch);
        // Margins, so that reading needs no wrap.
        out[0] = out[TABLE];
        out[TABLE + 1] = out[1];
        out[TABLE + 2] = out[2];
    }
}

pub struct Common {
    pub sr: f32,
    pub hammer: f32,
    pub place: f32,
    pub path: f32,
    pub path_kind: usize,
    pub cutoff: f32,
    pub resonance: f32,
    pub follow: f32,
    pub env: [f32; 4],
    pub ratios: [f32; 2],
    pub swell_k: f32,
    pub velocity: f32,
    pub tune: f32,
    /// Vibrato, -1..1.
    pub wave: f32,
}
#[derive(Clone, Copy, Default)]
pub struct Play {
    pub bend: f32,
    pub push: f32,
    pub storm: f32,
    pub bright: f32,
    pub vibrato: f32,
    pub place: f32,
    pub path: f32,
    /// Level given by pressure, for notes that swell.
    pub swell: Option<f32>,
}

pub struct Voice {
    pub slow: Slow,
    rng: Rng,
    old: Box<[f32; TABLE + 3]>,
    new: Box<[f32; TABLE + 3]>,
    /// Samples since the last step of the string, and until the next.
    since: usize,
    hop: usize,
    phase: [f32; 2],
    filter: [Svf; 2],
    filter_at: (f32, f32),
    env: Adsr,
    env_at: [f32; 4],
    /// The finger's bump on the string, and the place and width it was made for.
    bump: [(f32, f32); WAVES],
    bumped: (f32, f32),
    key: f32,
    pub hz: f32,
    vel: f32,
    swell: f32,
    pub awake: bool,
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        Self {
            slow: Slow::new(),
            rng: Rng::new(seed),
            old: Box::new([0.0; TABLE + 3]),
            new: Box::new([0.0; TABLE + 3]),
            since: 0,
            hop: 128,
            phase: [0.0; 2],
            filter: [Svf::new(), Svf::new()],
            filter_at: (f32::NAN, 0.),
            env: Adsr::new(),
            env_at: [f32::NAN; 4],
            bump: [(0.0, 0.0); WAVES],
            bumped: (f32::NAN, 0.0),
            key: 60.0,
            hz: 261.6,
            vel: 0.0,
            swell: 0.0,
            awake: false,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.hop = (sr / STEPS).round() as usize;
        self.env_at = [f32::NAN; 4];
        self.filter_at = (f32::NAN, 0.);
        self.env.prepare(sr);
        self.filter.iter_mut().for_each(|f| f.prepare(sr));
    }
    pub fn clear(&mut self, seed: u64) {
        self.rng = Rng::new(seed);
        self.slow.clear();
        self.env.reset();
        self.filter.iter_mut().for_each(|f| f.reset());
        (self.awake, self.since) = (false, 0);
    }
    fn limit(&self, c: &Common) -> usize {
        ((0.43 * c.sr).min(20_000.0) / self.hz) as usize
    }
    fn pitch(&mut self, c: &Common, p: &Play) {
        self.hz = midi_to_hz(self.key + c.tune + p.bend + p.vibrato * c.wave).clamp(8.0, 0.4 * c.sr);
    }
    // Reset clears the envelope state but retains its coefficients. Preparing
    // at a new sample rate invalidates these and the two filter coefficients.
    fn envelope(&mut self, env: [f32; 4]) {
        if self.env_at != env {
            self.env.set(env[0], env[1], env[2], env[3]);
            self.env_at = env;
        }
    }
    /// `late` is how many samples ago this voice's turn to move its string was.
    pub fn start(&mut self, kit: &mut Kit, law: &Law, late: usize, c: &Common, p: &Play, key: u8, vel: f32, fresh: bool) {
        self.key = key as f32;
        self.vel = 1.0 - c.velocity * (1.0 - vel);
        self.pitch(c, p);
        if fresh {
            self.slow.settle(law);
            self.env.reset();
            self.filter.iter_mut().for_each(|f| f.reset());
            self.phase = [0.0; 2];
            self.swell = 0.0;
        }
        // A harder blow is louder and narrower, so it carries more overtones.
        let narrow = (c.hammer + 0.45 * c.velocity * (vel - 0.75)).clamp(0.0, 1.0);
        self.slow.hit(&bump(c.place + p.place, narrow), 0.5 + 0.5 * self.vel);
        if fresh {
            let limit = self.limit(c);
            kit.scan(&self.slow, c.path_kind, (c.path + p.path).clamp(0.0, 1.0), limit, &mut self.new[..]);
            self.old.copy_from_slice(&self.new[..]);
            self.since = late % self.hop;
        }
        self.envelope(c.env);
        self.env.trigger();
        self.awake = true;
    }
    pub fn release(&mut self) {
        self.env.release();
    }
    pub fn render(&mut self, kit: &mut Kit, law: &Law, c: &Common, p: &Play, l: &mut [f32], r: &mut [f32], gain: (f32, f32)) -> bool {
        self.pitch(c, p);
        self.envelope(c.env);
        let n = l.len();
        let inc = c.ratios.map(|ratio| self.hz * ratio / c.sr);
        let open = (self.hz / 261.6).powf(c.follow) * 2f32.powf(p.bright + 2.4 * (self.vel - 0.8));
        let cutoff = (c.cutoff * open).clamp(20.0, 0.45 * c.sr);
        if self.filter_at != (cutoff, c.resonance) {
            for f in &mut self.filter {
                f.set(SvfMode::Lowpass, cutoff, 0.6 + 7.0 * c.resonance * c.resonance, 0.0);
            }
            self.filter_at = (cutoff, c.resonance);
        }
        let swell_k = if p.swell.is_some() { c.swell_k } else { 1.0 };
        let level = 0.05 + 0.95 * self.vel * self.vel;
        let (mut g, dg) = (gain.0, (gain.1 - gain.0) / n as f32);
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            if self.since >= self.hop {
                self.since = 0;
                std::mem::swap(&mut self.old, &mut self.new);
                let at = (c.place + p.place, (c.hammer + 0.25).min(1.0));
                if self.bumped != at {
                    (self.bump, self.bumped) = (bump(at.0, at.1), at);
                }
                self.slow.step(law, &self.bump, p.push, p.storm, &mut self.rng);
                let limit = self.limit(c);
                kit.scan(&self.slow, c.path_kind, (c.path + p.path).clamp(0.0, 1.0), limit, &mut self.new[..]);
            }
            let t = self.since as f32 / self.hop as f32;
            self.since += 1;
            self.swell += (p.swell.unwrap_or(1.0) - self.swell) * swell_k;
            g += dg;
            let a = self.env.tick() * level * g * self.swell;
            let mut y = [0.0f32; 2];
            for k in 0..2 {
                let at = self.phase[k] * TABLE as f32;
                // Phase stays in [0, 1). Reuse the integer part for the
                // fractional offset, with three wrap samples in both tables.
                let whole = at as i32;
                let (i, u) = (whole as usize & (TABLE - 1), at - whole as f32);
                let q = |o: usize| self.old[i + o] + (self.new[i + o] - self.old[i + o]) * t;
                y[k] = self.filter[k].tick_multi(ct_dsp::delay::hermite(q(0), q(1), q(2), q(3), u)).lp * a;
                self.phase[k] += inc[k];
                if self.phase[k] >= 1.0 {
                    self.phase[k] -= 1.0;
                }
            }
            *l += y[0];
            *r += y[1];
        }
        self.awake = self.env.is_active();
        self.awake
    }
    /// The wave that is heard right now, 0..1 of a cycle.
    pub fn heard(&self, t: f32) -> f32 {
        self.new[1 + (t * TABLE as f32) as usize % TABLE]
    }
}
