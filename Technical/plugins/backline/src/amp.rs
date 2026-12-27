//! Preamp stages, passive tone network and power stage. Runs per channel inside the oversampler.

use ct_dsp::shape::{Adaa1, Shaper};
use std::f64::consts::TAU;

pub const NAMES: &[&str] = &["Clean", "Crunch", "Lead", "Bass"];

/// A valve stage: the grid conducts and rounds the top quickly, the bottom runs out of current
/// slowly. Slope 1 at rest.
#[derive(Clone, Copy)]
struct Valve;
/// Curvature of the top and bottom halves; the ceilings are one over their roots.
const TOP: f64 = 2.2;
const BOTTOM: f64 = 0.55;
/// Resting point of each valve.
const BIAS: f64 = 0.14;
impl Shaper for Valve {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        x / (1.0 + if x > 0.0 { TOP } else { BOTTOM } * x * x).sqrt()
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        let k = if x > 0.0 { TOP } else { BOTTOM };
        ((1.0 + k * x * x).sqrt() - 1.0) / k
    }
}
/// Push-pull pair: nearly symmetrical, with a firmer knee than a single valve.
#[derive(Clone, Copy)]
struct Pair;
impl Shaper for Pair {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        x.tanh()
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        let a = x.abs();
        a + (-2.0 * a).exp().ln_1p() - std::f64::consts::LN_2
    }
}

/// Parts of the classic three-knob passive network: treble, bass and middle pots, slope resistor
/// (ohms), then the three capacitors (farads).
pub struct Parts {
    r: [f64; 4],
    c: [f64; 3],
}
pub struct Model {
    parts: Parts,
    /// Gain range of the knob in dB, before the first valve.
    gain: (f32, f32),
    /// Valves before and after the tone network.
    pre: usize,
    post: usize,
    /// Bass cut in front of each later valve: `(corner Hz, share removed)`.
    shelf: (f64, f64),
    /// Treble loss at each valve.
    dark: f64,
    /// Lift of highs at low gain settings, dB: the bright capacitor.
    bright: f64,
    /// Drive of the power stage at noon, dB.
    power: f32,
}
pub static MODELS: [Model; 4] = [
    Model { parts: Parts { r: [250e3, 250e3, 10e3, 100e3], c: [250e-12, 100e-9, 47e-9] }, gain: (-6.0, 26.0), pre: 1, post: 1, shelf: (120.0, 0.3), dark: 6_000.0, bright: 3.0, power: -7.0 },
    Model { parts: Parts { r: [220e3, 1e6, 25e3, 33e3], c: [470e-12, 22e-9, 22e-9] }, gain: (6.0, 46.0), pre: 2, post: 0, shelf: (420.0, 0.62), dark: 9_500.0, bright: 6.0, power: 1.0 },
    Model { parts: Parts { r: [250e3, 1e6, 25e3, 47e3], c: [500e-12, 20e-9, 20e-9] }, gain: (24.0, 70.0), pre: 3, post: 0, shelf: (560.0, 0.72), dark: 7_500.0, bright: 2.0, power: -2.0 },
    Model { parts: Parts { r: [250e3, 1e6, 25e3, 56e3], c: [250e-12, 20e-9, 20e-9] }, gain: (-4.0, 34.0), pre: 1, post: 1, shelf: (60.0, 0.2), dark: 6_500.0, bright: 1.0, power: -3.0 },
];

/// Transfer function of the tone network: numerator and denominator in powers of `s`, from
/// D. Yeh and J. Smith, "Discretization of the '59 Fender Bassman Tone Stack" (DAFx-06). A unit test
/// compares it with a direct solution of the circuit.
fn network(p: &Parts, bass: f64, mid: f64, treble: f64) -> ([f64; 4], [f64; 4]) {
    let ([r1, r2, r3, r4], [c1, c2, c3]) = (p.r, p.c);
    // The bass pot is logarithmic.
    let (t, m, l) = (treble, mid, ((3.6 * bass).exp() - 1.0) / (3.6f64.exp() - 1.0));
    let ccc = c1 * c2 * c3;
    let b1 = t * c1 * r1 + m * c3 * r3 + l * (c1 * r2 + c2 * r2) + (c1 * r3 + c2 * r3);
    let b2 = t * (c1 * c2 * r1 * r4 + c1 * c3 * r1 * r4) - m * m * (c1 * c3 * r3 * r3 + c2 * c3 * r3 * r3)
        + m * (c1 * c3 * r1 * r3 + c1 * c3 * r3 * r3 + c2 * c3 * r3 * r3)
        + l * (c1 * c2 * r1 * r2 + c1 * c2 * r2 * r4 + c1 * c3 * r2 * r4)
        + l * m * (c1 * c3 * r2 * r3 + c2 * c3 * r2 * r3)
        + (c1 * c2 * r1 * r3 + c1 * c2 * r3 * r4 + c1 * c3 * r3 * r4);
    let b3 = l * m * ccc * (r1 * r2 * r3 + r2 * r3 * r4) - m * m * ccc * (r1 * r3 * r3 + r3 * r3 * r4)
        + m * ccc * (r1 * r3 * r3 + r3 * r3 * r4)
        + t * ccc * r1 * r3 * r4
        - t * m * ccc * r1 * r3 * r4
        + t * l * ccc * r1 * r2 * r4;
    let a1 = (c1 * r1 + c1 * r3 + c2 * r3 + c2 * r4 + c3 * r4) + m * c3 * r3 + l * (c1 * r2 + c2 * r2);
    let a2 = m * (c1 * c3 * r1 * r3 - c2 * c3 * r3 * r4 + c1 * c3 * r3 * r3 + c2 * c3 * r3 * r3)
        + l * m * (c1 * c3 * r2 * r3 + c2 * c3 * r2 * r3)
        - m * m * (c1 * c3 * r3 * r3 + c2 * c3 * r3 * r3)
        + l * (c1 * c2 * r2 * r4 + c1 * c2 * r1 * r2 + c1 * c3 * r2 * r4 + c2 * c3 * r2 * r4)
        + (c1 * c2 * r1 * r4 + c1 * c3 * r1 * r4 + c1 * c2 * r3 * r4 + c1 * c2 * r1 * r3 + c1 * c3 * r3 * r4 + c2 * c3 * r3 * r4);
    let a3 = l * m * ccc * (r1 * r2 * r3 + r2 * r3 * r4) - m * m * ccc * (r1 * r3 * r3 + r3 * r3 * r4)
        + m * ccc * (r3 * r3 * r4 + r1 * r3 * r3 - r1 * r3 * r4)
        + l * ccc * r1 * r2 * r4
        + ccc * r1 * r3 * r4;
    ([0.0, b1, b2, b3], [1.0, a1, a2, a3])
}
fn magnitude(b: &[f64; 4], a: &[f64; 4], hz: f64) -> f64 {
    let w = TAU * hz;
    let at = |p: &[f64; 4]| ((p[0] - p[2] * w * w).powi(2) + (p[1] * w - p[3] * w * w * w).powi(2)).sqrt();
    at(b) / at(a)
}
/// Gain that puts the network's average between 150 Hz and 3 kHz at unity with all knobs at noon.
fn insertion(model: &Model) -> f64 {
    let (b, a) = network(&model.parts, 0.5, 0.5, 0.5);
    let n = 24;
    let s: f64 = (0..n).map(|k| magnitude(&b, &a, 150.0 * 20f64.powf(k as f64 / (n - 1) as f64)).ln()).sum();
    (-s / n as f64).exp()
}
/// Linear response of the tone knobs (0..=1 each).
pub fn tone_at(kind: usize, bass: f32, mid: f32, treble: f32, hz: f32) -> f32 {
    let m = &MODELS[kind];
    let (b, a) = network(&m.parts, bass as f64, mid as f64, treble as f64);
    (magnitude(&b, &a, hz as f64) * insertion(m)) as f32
}

/// Third-order section, bilinear, transposed direct form II.
#[derive(Clone, Default)]
struct Stack {
    b: [f64; 4],
    a: [f64; 4],
    s: [f64; 3],
}
impl Stack {
    fn set(&mut self, (b, a): ([f64; 4], [f64; 4]), gain: f64, sr: f64) {
        let c = 2.0 * sr;
        let up = |p: &[f64; 4]| {
            let (p0, p1, p2, p3) = (p[0], p[1] * c, p[2] * c * c, p[3] * c * c * c);
            [p0 + p1 + p2 + p3, 3.0 * p0 + p1 - p2 - 3.0 * p3, 3.0 * p0 - p1 - p2 + 3.0 * p3, p0 - p1 + p2 - p3]
        };
        let (b, a) = (up(&b), up(&a));
        self.b = b.map(|v| v * gain / a[0]);
        self.a = a.map(|v| v / a[0]);
    }
    #[inline]
    fn tick(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.s[0];
        self.s[0] = self.b[1] * x - self.a[1] * y + self.s[1];
        self.s[1] = self.b[2] * x - self.a[2] * y + self.s[2];
        self.s[2] = self.b[3] * x - self.a[3] * y;
        y
    }
}

#[derive(Clone, Copy)]
pub struct Knobs {
    /// All 0..=1.
    pub gain: f32,
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub master: f32,
    pub presence: f32,
    pub sag: f32,
}

/// One valve with its coupling parts.
#[derive(Clone)]
struct Stage {
    curve: Adaa1<Valve>,
    shelf: f64,
    miller: f64,
    couple: f64,
    grid: f64,
}
impl Stage {
    fn new() -> Self {
        Self { curve: Adaa1::new(Valve), shelf: 0.0, miller: 0.0, couple: 0.0, grid: 0.0 }
    }
    fn reset(&mut self) {
        self.curve.reset();
        // Settled at the resting point, so silence stays silent.
        self.curve.tick(BIAS as f32);
        let rest = self.curve.tick(BIAS as f32) as f64;
        (self.shelf, self.miller, self.couple, self.grid) = (0.0, rest, rest, 0.0);
    }
}

/// Everything between the guitar cable and the speaker cable.
#[derive(Clone)]
pub struct Amp {
    sr: f64,
    kind: usize,
    stage: [Stage; 4],
    stack: Stack,
    power: Adaa1<Pair>,
    bright: f64,
    presence: f64,
    supply: f64,
    k: Rates,
    now: Gains,
    to: Gains,
    /// How far the valves were pushed past their knee, for the picture.
    pub hot: f32,
    pub drop: f32,
}
#[derive(Clone, Copy, Default)]
struct Rates {
    shelf: f64,
    miller: f64,
    couple: f64,
    bright: f64,
    presence: f64,
    grid: [f64; 2],
    supply: [f64; 2],
    glide: f64,
}
#[derive(Clone, Copy, Default)]
struct Gains {
    first: f64,
    each: f64,
    bright: f64,
    power: f64,
    presence: f64,
    sag: f64,
}

impl Amp {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            kind: 0,
            stage: std::array::from_fn(|_| Stage::new()),
            stack: Stack::default(),
            power: Adaa1::new(Pair),
            bright: 0.0,
            presence: 0.0,
            supply: 0.0,
            k: Rates::default(),
            now: Gains::default(),
            to: Gains::default(),
            hot: 0.0,
            drop: 0.0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr as f64;
        self.reset();
    }
    pub fn reset(&mut self) {
        self.stage.iter_mut().for_each(Stage::reset);
        self.stack.s = [0.0; 3];
        self.power.reset();
        (self.bright, self.presence, self.supply) = (0.0, 0.0, 0.0);
        self.now = self.to;
        (self.hot, self.drop) = (0.0, 0.0);
    }
    /// Cheap enough to call once per chunk. Gains glide; `snap` skips that.
    pub fn set(&mut self, kind: usize, p: &Knobs, snap: bool) {
        let m = &MODELS[kind];
        self.kind = kind;
        let one = |hz: f64| 1.0 - (-TAU * hz / self.sr).exp();
        let ms = |t: f64| 1.0 - (-1000.0 / (t * self.sr)).exp();
        self.k = Rates {
            shelf: one(m.shelf.0),
            miller: one(m.dark),
            couple: one(14.0),
            bright: one(1800.0),
            presence: one(2600.0),
            grid: [ms(1.5), ms(45.0)],
            supply: [ms(12.0), ms(170.0)],
            glide: ms(8.0),
        };
        self.stack.set(network(&m.parts, p.bass as f64, p.mid as f64, p.treble as f64), insertion(m), self.sr);
        let lin = |db: f64| 10f64.powf(db / 20.0);
        let total = (m.gain.0 + (m.gain.1 - m.gain.0) * p.gain) as f64;
        // The first valve sees a third of the gain more than the others, so it cleans up last.
        let valves = (m.pre + m.post) as f64;
        self.to = Gains {
            first: lin(total / valves + 2.0),
            each: lin(total / valves),
            bright: lin(m.bright * (1.0 - p.gain as f64)) - 1.0,
            power: lin(m.power as f64 + 30.0 * (p.master as f64 - 0.5)),
            presence: lin(10.0 * p.presence as f64) - 1.0,
            sag: p.sag as f64,
        };
        if snap {
            self.now = self.to;
        }
    }
    #[inline]
    fn valve(&mut self, i: usize, x: f64) -> f64 {
        let (k, shelf) = (self.k, MODELS[self.kind].shelf.1);
        let s = &mut self.stage[i];
        let mut v = x;
        if i > 0 {
            s.shelf += (v - s.shelf) * k.shelf;
            v -= s.shelf * shelf;
        }
        // Sustained positive grid drive charges the coupling capacitor and shifts the bias.
        let over = (v - 0.5).clamp(0.0, 3.0);
        s.grid += (over - s.grid) * if over > s.grid { k.grid[0] } else { k.grid[1] };
        let bias = BIAS - 0.3 * s.grid;
        let y = s.curve.tick((v + bias) as f32) as f64;
        s.miller += (y - s.miller) * k.miller;
        s.couple += (s.miller - s.couple) * k.couple;
        // Each valve turns the wave upside down.
        s.couple - s.miller
    }
    /// Returns `(preamp out, power stage out)`.
    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        let m = &MODELS[self.kind];
        let g = self.k.glide;
        let (n, t) = (&mut self.now, &self.to);
        n.first += (t.first - n.first) * g;
        n.each += (t.each - n.each) * g;
        n.bright += (t.bright - n.bright) * g;
        n.power += (t.power - n.power) * g;
        n.presence += (t.presence - n.presence) * g;
        n.sag += (t.sag - n.sag) * g;
        let now = self.now;
        let mut v = x as f64;
        self.bright += (v - self.bright) * self.k.bright;
        v += now.bright * (v - self.bright);
        for i in 0..m.pre {
            v *= if i == 0 { now.first } else { now.each };
            self.hot = self.hot.max(v.abs() as f32);
            v = self.valve(i, v);
        }
        v = self.stack.tick(v);
        for i in m.pre..m.pre + m.post {
            v *= now.each;
            self.hot = self.hot.max(v.abs() as f32);
            v = self.valve(i, v);
        }
        let pre = v;
        // Less feedback at the top of the range lets the power stage run open: presence.
        self.presence += (v - self.presence) * self.k.presence;
        v += now.presence * (v - self.presence);
        // The supply gives way under load and takes a moment to recover.
        let room = 1.0 / (1.0 + 1.8 * now.sag * self.supply);
        // The bias point moves with it, so quiet notes sink too and then swell back.
        let gain = 0.3 + 0.7 * room;
        let y = self.power.tick((1.5 * v * now.power / room * gain) as f32) as f64 * room;
        let load = y.abs();
        self.supply += (load - self.supply) * if load > self.supply { self.k.supply[0] } else { self.k.supply[1] };
        self.drop = room as f32;
        (pre as f32, y as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    type C = (f64, f64);
    fn mul(a: C, b: C) -> C {
        (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
    }
    fn div(a: C, b: C) -> C {
        let d = b.0 * b.0 + b.1 * b.1;
        ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
    }
    /// Solves the circuit node by node: A treble top, B after the slope resistor, C treble bottom
    /// and bass top, D bass bottom and middle top, W middle wiper.
    fn solve(p: &Parts, t: f64, m: f64, l: f64, hz: f64) -> f64 {
        let w = TAU * hz;
        let r = |v: f64| (1.0 / v.max(1e-3), 0.0);
        let c = |v: f64| (0.0, w * v);
        let edges = [(0, 2, r(p.r[0])), (1, 2, c(p.c[1])), (1, 4, c(p.c[2])), (2, 3, r(l * p.r[1])), (3, 4, r((1.0 - m) * p.r[2]))];
        let mut y = [[(0.0, 0.0); 6]; 5];
        let add = |a: &mut C, b: C, s: f64| *a = (a.0 + s * b.0, a.1 + s * b.1);
        for (i, j, g) in edges {
            add(&mut y[i][i], g, 1.0);
            add(&mut y[j][j], g, 1.0);
            add(&mut y[i][j], g, -1.0);
            add(&mut y[j][i], g, -1.0);
        }
        // From the source (1 V) and to ground.
        for (i, g) in [(0, c(p.c[0])), (1, r(p.r[3]))] {
            add(&mut y[i][i], g, 1.0);
            add(&mut y[i][5], g, 1.0);
        }
        add(&mut y[4][4], r(m * p.r[2]), 1.0);
        for i in 0..5 {
            let q = (i..5).max_by(|&a, &b| (y[a][i].0.hypot(y[a][i].1)).total_cmp(&y[b][i].0.hypot(y[b][i].1))).unwrap();
            y.swap(i, q);
            for j in 0..5 {
                if j != i {
                    let f = div(y[j][i], y[i][i]);
                    for k in i..6 {
                        let s = mul(f, y[i][k]);
                        y[j][k] = (y[j][k].0 - s.0, y[j][k].1 - s.1);
                    }
                }
            }
        }
        let v = |i: usize| div(y[i][5], y[i][i]);
        let (a, b) = (v(0), v(2));
        (t * a.0 + (1.0 - t) * b.0).hypot(t * a.1 + (1.0 - t) * b.1)
    }
    #[test]
    fn network_matches_the_circuit() {
        let mut worst = 0.0f64;
        for model in &MODELS {
            for (b, m, t) in [(0.5, 0.5, 0.5), (0.1, 0.9, 0.3), (1.0, 0.2, 1.0), (0.7, 0.99, 0.05)] {
                let l = ((3.6f64 * b).exp() - 1.0) / (3.6f64.exp() - 1.0);
                let (num, den) = network(&model.parts, b, m, t);
                for hz in [40.0, 120.0, 400.0, 1000.0, 3000.0, 9000.0] {
                    let e = 20.0 * (magnitude(&num, &den, hz) / solve(&model.parts, t, m, l, hz)).log10();
                    worst = worst.max(e.abs());
                }
            }
        }
        println!(" - tone network against a nodal solution: worst {worst:.4} dB");
        assert!(worst < 0.01);
    }
}
