//! Six oscillators that bend each other's phase, and the loop of delays they play into.

use ct_dsp::util::fast_tanh;

pub const NODES: usize = 6;
pub const WIRINGS: &[&str] = &["Ring", "Pairs", "Star", "Web"];
/// The network runs at twice the host's rate, because bent phases make overtones above it.
pub const OVER: usize = 2;

/// How strongly node `from` bends node `to` in a wiring of `n` nodes.
pub fn wire(wiring: usize, n: usize, from: usize, to: usize) -> f32 {
    if from == to || from >= n || to >= n {
        return 0.0;
    }
    let on = match wiring {
        0 => to == (from + 1) % n,
        1 => from / 2 == to / 2,
        2 => from == 0 || to == 0,
        _ => true,
    };
    // Many weak inputs weigh as much as one strong one.
    let inputs = match wiring {
        2 if to == 0 => n - 1,
        3 => n - 1,
        _ => 1,
    };
    if on { 1.0 / (inputs as f32).sqrt() } else { 0.0 }
}

/// Eight lanes, of which the last two rest, so that the compiler can work four nodes at a time.
pub const LANES: usize = 8;
pub type Lanes = [f32; LANES];
/// Longest chunk at the network's rate.
pub const LONG: usize = OVER * ct_core::CHUNK;

/// Sine of `x` turns. The series is that of ct-dsp's `sin_turns`; the rounding is done by adding and
/// taking away a large number, because calling `round` would keep the lanes from running side by side.
#[inline(always)]
fn sine(x: f32) -> f32 {
    const BIG: f32 = 12_582_912.0;
    let t = x - ((x + BIG) - BIG);
    let u = (0.25 - (t.abs() - 0.25).abs()) * std::f32::consts::TAU;
    let q = u * u;
    let y = u * (1.0 + q * (-1.0 / 6.0 + q * (1.0 / 120.0 + q * (-1.0 / 5040.0 + q * (1.0 / 362_880.0 - q * (1.0 / 39_916_800.0))))));
    y.copysign(t)
}
/// Share of the way to go in `secs` for a first-order high-pass at `hz`.
fn slow(hz: f32, secs: f32) -> f32 {
    (std::f32::consts::TAU * hz * secs).min(1.0)
}

/// What the camera sees of all nodes at one sample of the host's rate.
#[derive(Clone, Copy, Default)]
pub struct Sight {
    pub phase: Lanes,
    pub out: Lanes,
}

pub struct Net {
    phase: Lanes,
    /// Turns per sample at the network's rate.
    pub step: Lanes,
    /// What the others hear: the output without its sharpest edges.
    heard: Lanes,
    /// How far the others push a node, in turns, and its level, before and after this chunk.
    pub depth: [Lanes; 2],
    pub level: [Lanes; 2],
    pub left: Lanes,
    pub right: Lanes,
    /// `wires[from][to]`.
    pub wires: [Lanes; NODES],
    /// One-pole of `heard`.
    pub ease: f32,
    /// How far each node leans to one side, and the power in that.
    lean: Lanes,
    lost: Lanes,
    /// What makes up for it, before and after this chunk.
    lift: [Lanes; 2],
}
impl Net {
    pub fn new() -> Self {
        let none = [0.0; LANES];
        Self {
            phase: none,
            step: none,
            heard: none,
            depth: [none; 2],
            level: [none; 2],
            left: none,
            right: none,
            wires: [none; NODES],
            ease: 0.3,
            lean: none,
            lost: none,
            lift: [[1.0; LANES]; 2],
        }
    }
    /// One chunk of `loops.len()` samples at the host's rate; `loops` comes back from the delays.
    ///
    /// Nodes of the same pitch or an octave apart that bend each other lean: their waves spend more
    /// time on one side. The lean is inaudible, eats headroom, and its energy is missing from the
    /// sound, because a sine keeps its total energy however its phase is bent. So the mean of every
    /// node is followed, taken out, and what is left is raised to the energy it would have had.
    pub fn run(&mut self, shape: f32, loops: &[f32], secs: f32, l: &mut [f32; LONG], r: &mut [f32; LONG], seen: &mut [Sight]) {
        let n = loops.len();
        let follow = slow(4.0, secs / (n * OVER) as f32);
        for (t, back) in loops.iter().enumerate() {
            let at = (t + 1) as f32 / n as f32;
            let now = |p: &[Lanes; 2]| -> Lanes { std::array::from_fn(|i| p[0][i] + (p[1][i] - p[0][i]) * at) };
            let (level, depth, lift) = (now(&self.level), now(&self.depth), now(&self.lift));
            let mut out = [0.0f32; LANES];
            for k in 0..OVER {
                let mut push = [*back; LANES];
                for (w, h) in self.wires.iter().zip(self.heard) {
                    for (p, w) in push.iter_mut().zip(w) {
                        *p += w * h;
                    }
                }
                let (mut a, mut b) = ([0.0f32; LANES], [0.0f32; LANES]);
                for i in 0..LANES {
                    let p = self.phase[i] + self.step[i];
                    let p = p - (p as i32) as f32;
                    self.phase[i] = p;
                    let p = p + depth[i] * push[i];
                    // Bending a sine with its own octave squares it off: odd harmonics, a hollow tone.
                    let y = sine(p + shape * sine(2.0 * p));
                    self.heard[i] += (y * level[i].min(1.0) - self.heard[i]) * self.ease;
                    self.lean[i] += (y - self.lean[i]) * follow;
                    let v = (y - self.lean[i]) * lift[i] * level[i];
                    a[i] = v * self.left[i];
                    b[i] = v * self.right[i];
                    out[i] = y;
                }
                l[t * OVER + k] = a.iter().sum();
                r[t * OVER + k] = b.iter().sum();
            }
            seen[t] = Sight { phase: self.phase, out };
        }
        self.depth[0] = self.depth[1];
        self.lift[0] = self.lift[1];
        let k = slow(4.0, secs);
        for i in 0..LANES {
            self.lost[i] += (self.lean[i] * self.lean[i] - self.lost[i]) * k;
            self.lift[1][i] = (1.0 - 2.0 * self.lost[i]).max(0.2).sqrt().recip();
        }
    }
}

/// Takes the constant part out of one side after the drive, which makes one from any wave that is
/// taller on one side: a first-order high-pass at 3 Hz.
#[derive(Clone, Copy, Default)]
pub struct Lean(f32);
impl Lean {
    pub fn take(&mut self, x: &mut [f32], secs: f32) {
        let k = slow(3.0, secs / x.len() as f32);
        for v in x {
            self.0 += (*v - self.0) * k;
            *v -= self.0;
        }
    }
}

/// Low-pass for both sides: ct-dsp's `Svf` with the two channels side by side.
#[derive(Clone, Copy, Default)]
pub struct Tone {
    a: [f64; 2],
    b: [f64; 2],
}
impl Tone {
    /// `gain` runs from the first to the second value over the chunk and is applied before the filter.
    pub fn run(&mut self, hz: f32, q: f32, sr: f32, gain: (f32, f32), x: &mut [f32], y: &mut [f32]) {
        let g = (std::f64::consts::PI * hz as f64 / sr as f64).tan();
        let a1 = 1.0 / (1.0 + g * (g + 1.0 / q as f64));
        let (a2, a3) = (g * a1, g * g * a1);
        let step = (gain.1 - gain.0) / x.len() as f32;
        for (t, (x, y)) in x.iter_mut().zip(y).enumerate() {
            let e = gain.0 + step * (t + 1) as f32;
            let v = [(*x * e) as f64, (*y * e) as f64];
            let mut out = [0.0; 2];
            for s in 0..2 {
                let v3 = v[s] - self.b[s];
                let v1 = a1 * self.a[s] + a2 * v3;
                out[s] = self.b[s] + a2 * self.a[s] + a3 * v3;
                self.a[s] = 2.0 * v1 - self.a[s];
                self.b[s] = 2.0 * out[s] - self.b[s];
            }
            (*x, *y) = (out[0] as f32, out[1] as f32);
        }
    }
}

const LINES: usize = 4;
/// Lengths against the longest.
const LENGTH: [f32; LINES] = [0.421, 0.587, 0.773, 1.0];

/// Four delays that feed each other through an orthogonal matrix and a soft limit. Above unity
/// gain it sings on its own, held in place by the limit.
///
/// Even the shortest delay (8 ms times 0.421) is longer than a chunk, so a chunk is first read as a
/// whole and written later, when what the network makes of it is known.
pub struct Loops {
    line: Vec<Vec<f32>>,
    at: usize,
    mask: usize,
    length: f32,
    low: [f32; LINES],
    high: [f32; LINES],
    /// What the lines gave in this chunk.
    given: [[f32; LINES]; ct_core::CHUNK],
    /// Average size, for the picture.
    pub energy: f32,
}
impl Loops {
    pub const LONGEST_MS: f32 = 400.0;
    pub fn new() -> Self {
        Self {
            line: vec![vec![0.0; 2]; LINES],
            at: 0,
            mask: 1,
            length: 0.0,
            low: [0.0; LINES],
            high: [0.0; LINES],
            given: [[0.0; LINES]; ct_core::CHUNK],
            energy: 0.0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        let n = ((Self::LONGEST_MS * 0.001 * sr) as usize + 8).next_power_of_two();
        self.line = vec![vec![0.0; n]; LINES];
        self.mask = n - 1;
        self.reset();
    }
    pub fn reset(&mut self) {
        self.line.iter_mut().for_each(|l| l.fill(0.0));
        (self.low, self.high, self.length, self.energy) = ([0.0; LINES], [0.0; LINES], 0.0, 0.0);
    }
    /// Left and right of the coming chunk. `length` in samples of the longest line; it glides there.
    /// `lp` and `hp` are one-pole coefficients.
    pub fn read(&mut self, length: f32, lp: f32, hp: f32, l: &mut [f32], r: &mut [f32]) {
        if self.length == 0.0 {
            self.length = length;
        }
        for (t, (l, r)) in l.iter_mut().zip(r).enumerate() {
            self.length += (length - self.length) * 0.000_15;
            let mut x = [0.0f32; LINES];
            for (k, x) in x.iter_mut().enumerate() {
                let d = (self.length * LENGTH[k]).max(ct_core::CHUNK as f32);
                let whole = d as usize;
                let from = self.at.wrapping_add(t).wrapping_sub(whole);
                let line = &self.line[k];
                let (a, b) = (line[from & self.mask], line[from.wrapping_sub(1) & self.mask]);
                *x = a + (b - a) * (d - whole as f32);
            }
            let mut v = [0.0f32; LINES];
            for k in 0..LINES {
                self.low[k] += (x[k] - self.low[k]) * lp;
                self.high[k] += (self.low[k] - self.high[k]) * hp;
                v[k] = self.low[k] - self.high[k];
            }
            self.given[t] = v;
            (*l, *r) = (v[0] - 0.7 * v[2], v[1] - 0.7 * v[3]);
        }
    }
    /// Sends the chunk that was read, and `l` and `r` with it, round again.
    pub fn write(&mut self, gain: f32, l: &[f32], r: &[f32]) {
        let mut power = 0.0;
        for (v, (l, r)) in self.given.iter().zip(l.iter().zip(r)) {
            // Half of a 4 by 4 Hadamard matrix: keeps energy, mixes everything.
            let (a, b, c, d) = (v[0] + v[1], v[0] - v[1], v[2] + v[3], v[2] - v[3]);
            let m = [0.5 * (a + c), 0.5 * (b + d), 0.5 * (a - c), 0.5 * (b - d)];
            let x = [*l, *r, *l, *r];
            let mut to = [0.0f32; LINES];
            for k in 0..LINES {
                to[k] = fast_tanh(m[k] * gain + 0.5 * x[k]);
            }
            for (line, to) in self.line.iter_mut().zip(to) {
                line[self.at] = to;
            }
            self.at = (self.at + 1) & self.mask;
            power += v[0] * v[0] + v[3] * v[3];
        }
        let n = l.len() as f32;
        self.energy += (power / n - self.energy) * (0.001 * n);
    }
}
