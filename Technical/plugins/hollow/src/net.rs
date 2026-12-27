//! Six oscillators that bend each other's phase, and the loop of delays they play into.

use ct_dsp::util::{fast_tanh, sin_turns};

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

#[derive(Clone, Copy, Default)]
pub struct Node {
    pub phase: f32,
    /// Turns per sample at the network's rate.
    pub step: f32,
    /// What the others hear: the output without its sharpest edges.
    pub heard: f32,
    /// How far the others push this node, in turns, and its level; both glide over a chunk.
    pub depth: [f32; 2],
    pub level: [f32; 2],
    pub left: f32,
    pub right: f32,
    /// Output of the last sample.
    pub out: f32,
}

pub struct Net {
    pub node: [Node; NODES],
    pub wires: [[f32; NODES]; NODES],
    /// One-pole of `heard`.
    pub ease: f32,
}
impl Net {
    pub fn new() -> Self {
        Self { node: [Node::default(); NODES], wires: [[0.0; NODES]; NODES], ease: 0.3 }
    }
    /// One sample. `at` runs from 0 to 1 over the chunk, `loops` comes back from the delays.
    #[inline]
    pub fn tick(&mut self, at: f32, shape: f32, loops: f32) -> (f32, f32) {
        let heard: [f32; NODES] = std::array::from_fn(|j| self.node[j].heard);
        let (mut l, mut r) = (0.0, 0.0);
        for (n, w) in self.node.iter_mut().zip(&self.wires) {
            n.phase += n.step;
            n.phase -= n.phase.floor();
            let level = n.level[0] + (n.level[1] - n.level[0]) * at;
            let depth = n.depth[0] + (n.depth[1] - n.depth[0]) * at;
            let mut push = loops;
            for (w, h) in w.iter().zip(&heard) {
                push += w * h;
            }
            let p = n.phase + depth * push;
            // Bending a sine with its own octave squares it off: odd harmonics, a hollow tone.
            let y = sin_turns(p + shape * sin_turns(2.0 * p));
            n.heard += (y * level.min(1.0) - n.heard) * self.ease;
            n.out = y;
            l += y * level * n.left;
            r += y * level * n.right;
        }
        (l, r)
    }
}

const LINES: usize = 4;
/// Lengths against the longest.
const LENGTH: [f32; LINES] = [0.421, 0.587, 0.773, 1.0];

/// Four delays that feed each other through an orthogonal matrix and a soft limit. Above unity
/// gain it sings on its own, held in place by the limit.
pub struct Loops {
    line: Vec<Vec<f32>>,
    at: usize,
    mask: usize,
    length: f32,
    low: [f32; LINES],
    high: [f32; LINES],
    /// Average size, for the picture.
    pub energy: f32,
}
impl Loops {
    pub const LONGEST_MS: f32 = 400.0;
    pub fn new() -> Self {
        Self { line: vec![vec![0.0; 2]; LINES], at: 0, mask: 1, length: 0.0, low: [0.0; LINES], high: [0.0; LINES], energy: 0.0 }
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
    /// `length` in samples of the longest line; it glides there. `lp` and `hp` are one-pole
    /// coefficients. Returns left and right.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32, gain: f32, length: f32, lp: f32, hp: f32) -> (f32, f32) {
        if self.length == 0.0 {
            self.length = length;
        }
        self.length += (length - self.length) * 0.000_15;
        let mut v = [0.0f32; LINES];
        for (k, v) in v.iter_mut().enumerate() {
            let d = (self.length * LENGTH[k]).max(2.0);
            let whole = d as usize;
            let t = d - whole as f32;
            let line = &self.line[k];
            let a = line[(self.at.wrapping_sub(whole)) & self.mask];
            let b = line[(self.at.wrapping_sub(whole + 1)) & self.mask];
            let x = a + (b - a) * t;
            self.low[k] += (x - self.low[k]) * lp;
            self.high[k] += (self.low[k] - self.high[k]) * hp;
            *v = self.low[k] - self.high[k];
        }
        // Half of a 4 by 4 Hadamard matrix: keeps energy, mixes everything.
        let (a, b, c, d) = (v[0] + v[1], v[0] - v[1], v[2] + v[3], v[2] - v[3]);
        let m = [0.5 * (a + c), 0.5 * (b + d), 0.5 * (a - c), 0.5 * (b - d)];
        for (k, m) in m.into_iter().enumerate() {
            let x = if k % 2 == 0 { l } else { r };
            self.line[k][self.at] = fast_tanh(m * gain + 0.5 * x);
        }
        self.at = (self.at + 1) & self.mask;
        self.energy += (v[0] * v[0] + v[3] * v[3] - self.energy) * 0.001;
        (v[0] - 0.7 * v[2], v[1] - 0.7 * v[3])
    }
}
