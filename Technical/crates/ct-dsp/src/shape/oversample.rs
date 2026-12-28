use crate::util::{dot, flush, kaiser, kaiser_beta, sinc};

/// Filter type of an [`Oversampler`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OversamplePhase {
    /// Linear-phase FIR: exact integer latency, safe for parallel dry/wet mixing.
    Linear,
    /// Elliptic allpass IIR: about 3 to 5 samples of latency, but the phase bends near Nyquist, so
    /// mixing with a dry signal colours the top octave. Use it for live playing.
    LowLatency,
}

/// Runs a nonlinear process at 2, 4 or 8 times the sample rate.
///
/// Cascaded halfband stages; the first passes up to 0.4535 × sample rate (20 kHz at 44.1 kHz) and
/// rejects at least 90 dB from 0.5465 × sample rate. FIR designs are Kaiser-windowed sincs; the
/// IIR design follows R. Valenzuela and A. Constantinides, "Digital Signal Processing Schemes for
/// Efficient Interpolation and Decimation" (IEE Proc. G, 1983).
#[derive(Clone, Debug)]
pub struct Oversampler {
    stages: Vec<Stage>,
    factor: usize,
    pad: [f32; 8],
    pad_len: usize,
    pad_pos: usize,
    latency: usize,
}

#[derive(Clone, Debug)]
enum Stage {
    Fir {
        up: FirHalf,
        down: FirHalf,
        down_center: Vec<f32>,
        down_pos: usize,
    },
    Iir {
        up: [Vec<Section>; 2],
        down: [Vec<Section>; 2],
    },
}

#[derive(Clone, Debug)]
struct FirHalf {
    taps: Vec<f32>,
    hist: Vec<f32>, // written twice, so the last `taps.len()` samples are always contiguous
    pos: usize,
}

impl FirHalf {
    fn new(taps: &[f32]) -> Self {
        Self {
            taps: taps.to_vec(),
            hist: vec![0.0; taps.len() * 2],
            pos: 0,
        }
    }
    #[inline]
    fn push(&mut self, x: f32) {
        let n = self.taps.len();
        self.pos = if self.pos == 0 { n - 1 } else { self.pos - 1 };
        self.hist[self.pos] = x;
        self.hist[self.pos + n] = x;
    }
    #[inline]
    fn run(&self) -> f32 {
        dot(&self.taps, &self.hist[self.pos..self.pos + self.taps.len()])
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Section {
    c: f64,
    x1: f64,
    y1: f64,
}

impl Section {
    #[inline]
    fn tick(&mut self, x: f64) -> f64 {
        let y = self.c * (x - self.y1) + self.x1;
        self.x1 = x;
        self.y1 = flush(y);
        y
    }
}

/// Coefficients of an elliptic halfband filter as two allpass chains in z², for `n` sections and a
/// transition width given as a fraction of the (high) sample rate. Even entries belong to the
/// first branch, odd ones to the branch with the extra delay.
pub(crate) fn halfband_allpass(n: usize, transition: f64) -> Vec<f64> {
    use std::f64::consts::PI;
    let k = ((1.0 - 2.0 * transition) * PI / 4.0).tan().powi(2);
    // Elliptic nome q = exp(-π·K'/K) by the arithmetic-geometric mean. The usual power series loses
    // accuracy for the very narrow transitions a Hilbert pair needs.
    let agm = |mut b: f64| {
        let mut a = 1.0f64;
        for _ in 0..12 {
            (a, b) = (0.5 * (a + b), (a * b).sqrt());
        }
        a
    };
    let q = (-PI * agm(((1.0 - k) * (1.0 + k)).sqrt()) / agm(k)).exp();
    let order = (2 * n + 1) as f64;
    (1..=n)
        .map(|c| {
            let a = c as f64 * PI / order;
            let (mut num, mut den) = (0.0, 0.5);
            for i in 0..32i32 {
                let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                num += s * q.powi(i * (i + 1)) * ((2 * i + 1) as f64 * a).sin();
                if i > 0 {
                    den += s * q.powi(i * i) * ((2 * i) as f64 * a).cos();
                }
            }
            let w2 = (num * q.powf(0.25) / den).powi(2);
            let x = ((1.0 - w2 * k) * (1.0 - w2 / k)).sqrt() / (1.0 + w2);
            (1.0 - x) / (1.0 + x)
        })
        .collect()
}

/// Side taps of a halfband FIR of length `4k + 3`, scaled for a gain of 1 per polyphase branch.
fn halfband_fir(k: usize, atten: f64) -> Vec<f32> {
    let beta = kaiser_beta(atten);
    let c = (2 * k + 1) as f64;
    let taps: Vec<f64> = (0..2 * k + 2)
        .map(|j| {
            let t = 2.0 * j as f64 - c;
            sinc(t * 0.5) * kaiser(t / (c + 1.0), beta)
        })
        .collect();
    let sum: f64 = taps.iter().sum();
    taps.iter().map(|t| (t / sum) as f32).collect()
}

impl Stage {
    fn fir(k: usize, atten: f64) -> Self {
        let taps = halfband_fir(k, atten);
        Self::Fir {
            up: FirHalf::new(&taps),
            down: FirHalf::new(&taps),
            down_center: vec![0.0; k + 1],
            down_pos: 0,
        }
    }
    fn iir(n: usize, transition: f64) -> Self {
        let c = halfband_allpass(n, transition);
        let branch = |b: usize| -> Vec<Section> {
            c.iter()
                .skip(b)
                .step_by(2)
                .map(|&c| Section {
                    c,
                    x1: 0.0,
                    y1: 0.0,
                })
                .collect()
        };
        Self::Iir {
            up: [branch(0), branch(1)],
            down: [branch(0), branch(1)],
        }
    }
    fn copy_state(&mut self, from: &Self) {
        match (self, from) {
            (
                Self::Fir {
                    up,
                    down,
                    down_center,
                    down_pos,
                },
                Self::Fir {
                    up: u,
                    down: d,
                    down_center: c,
                    down_pos: p,
                },
            ) => {
                for (a, b) in [(up, u), (down, d)] {
                    a.hist.clone_from(&b.hist);
                    a.pos = b.pos;
                }
                down_center.clone_from(c);
                *down_pos = *p;
            }
            (Self::Iir { up, down }, Self::Iir { up: u, down: d }) => {
                let from = u.iter().chain(d);
                for (a, b) in up.iter_mut().chain(down).zip(from) {
                    a.clone_from(b);
                }
            }
            _ => {}
        }
    }
    fn reset(&mut self) {
        match self {
            Self::Fir {
                up,
                down,
                down_center,
                ..
            } => {
                up.hist.fill(0.0);
                down.hist.fill(0.0);
                down_center.fill(0.0);
            }
            Self::Iir { up, down } => {
                for s in up.iter_mut().chain(down.iter_mut()).flatten() {
                    s.x1 = 0.0;
                    s.y1 = 0.0;
                }
            }
        }
    }
    #[inline]
    fn up(&mut self, x: f32) -> (f32, f32) {
        match self {
            Self::Fir { up, .. } => {
                up.push(x);
                // The centre tap sits k samples back: taps.len() = 2k + 2.
                (up.run(), up.hist[up.pos + up.taps.len() / 2 - 1])
            }
            Self::Iir { up, .. } => {
                let run =
                    |b: &mut Vec<Section>| b.iter_mut().fold(x as f64, |v, s| s.tick(v)) as f32;
                (run(&mut up[0]), run(&mut up[1]))
            }
        }
    }
    #[inline]
    fn down(&mut self, a: f32, b: f32) -> f32 {
        match self {
            Self::Fir {
                down,
                down_center,
                down_pos,
                ..
            } => {
                down.push(a);
                // Centre branch: the odd samples, k + 1 output samples late.
                let c = down_center[*down_pos];
                down_center[*down_pos] = b;
                *down_pos = if *down_pos + 1 == down_center.len() {
                    0
                } else {
                    *down_pos + 1
                };
                0.5 * (down.run() + c)
            }
            Self::Iir { down, .. } => {
                let v0 = down[0].iter_mut().fold(b as f64, |v, s| s.tick(v));
                let v1 = down[1].iter_mut().fold(a as f64, |v, s| s.tick(v));
                (0.5 * (v0 + v1)) as f32
            }
        }
    }
    /// Delay of the up filter at low frequencies, in its own high-rate samples.
    fn delay(&self) -> f64 {
        match self {
            Self::Fir { up, .. } => (up.taps.len() - 1) as f64,
            Self::Iir { up, .. } => {
                let d = |b: &[Section]| {
                    b.iter()
                        .map(|s| 2.0 * (1.0 - s.c) / (1.0 + s.c))
                        .sum::<f64>()
                };
                0.5 * (d(&up[0]) + 1.0 + d(&up[1]))
            }
        }
    }
}

impl Oversampler {
    /// Creates a pass-through (factor 1).
    pub fn new() -> Self {
        Self {
            stages: Vec::new(),
            factor: 1,
            pad: [0.0; 8],
            pad_len: 0,
            pad_pos: 0,
            latency: 0,
        }
    }
    /// Builds filters for `factor` 1, 2, 4 or 8 (other values round up to the next of these).
    /// The filters scale with the sample rate, which is accepted only for uniformity.
    pub fn prepare(&mut self, _sample_rate: f32, factor: usize, phase: OversamplePhase) {
        let count = factor.clamp(1, 8).next_power_of_two().trailing_zeros() as usize;
        self.factor = 1 << count;
        self.stages.clear();
        for i in 0..count {
            self.stages.push(match (phase, i) {
                (OversamplePhase::Linear, 0) => Stage::fir(35, 100.0),
                (OversamplePhase::Linear, 1) => Stage::fir(7, 104.0),
                (OversamplePhase::Linear, _) => Stage::fir(5, 104.0),
                (OversamplePhase::LowLatency, 0) => Stage::iir(9, 0.0465),
                (OversamplePhase::LowLatency, 1) => Stage::iir(4, 0.23),
                (OversamplePhase::LowLatency, _) => Stage::iir(3, 0.36),
            });
        }
        let mut delay = 0.0;
        for (i, s) in self.stages.iter().enumerate() {
            let rate = (2usize << i) as f64;
            delay += match phase {
                OversamplePhase::Linear => 2.0 * s.delay() / rate,
                OversamplePhase::LowLatency => (2.0 * s.delay() - 1.0) / rate,
            };
        }
        self.pad_len = 0;
        if phase == OversamplePhase::Linear {
            // Round up to whole samples with a short delay at the high rate.
            self.pad_len = ((delay.ceil() - delay) * self.factor as f64).round() as usize;
            delay = delay.ceil();
        }
        self.latency = delay.round() as usize;
        self.reset();
    }
    /// Clears all filters.
    pub fn reset(&mut self) {
        self.stages.iter_mut().for_each(Stage::reset);
        self.pad = [0.0; 8];
        self.pad_pos = 0;
    }
    /// Takes over the filter memory of another one that was prepared the same way, without
    /// allocating.
    pub fn copy_state(&mut self, from: &Self) {
        for (a, b) in self.stages.iter_mut().zip(&from.stages) {
            a.copy_state(b);
        }
        (self.pad, self.pad_pos) = (from.pad, from.pad_pos);
    }
    /// Oversampling factor.
    pub fn factor(&self) -> usize {
        self.factor
    }
    /// Latency in samples at the outer rate: exact for linear phase, rounded low-frequency group
    /// delay for low latency.
    pub fn latency(&self) -> usize {
        self.latency
    }
    /// Processes one sample. `f` is called [`factor`](Self::factor) times at the high rate; prepare
    /// anything rate-dependent inside it with `sample_rate * factor`.
    #[inline]
    pub fn tick(&mut self, x: f32, mut f: impl FnMut(f32) -> f32) -> f32 {
        let mut buf = [0.0f32; 8];
        buf[0] = x;
        let mut n = 1;
        for s in &mut self.stages {
            let mut next = [0.0f32; 8];
            for i in 0..n {
                let (a, b) = s.up(buf[i]);
                next[2 * i] = a;
                next[2 * i + 1] = b;
            }
            buf = next;
            n *= 2;
        }
        for v in &mut buf[..n] {
            let mut s = *v;
            if self.pad_len > 0 {
                std::mem::swap(&mut s, &mut self.pad[self.pad_pos]);
                self.pad_pos = if self.pad_pos + 1 >= self.pad_len {
                    0
                } else {
                    self.pad_pos + 1
                };
            }
            *v = f(s);
        }
        for s in self.stages.iter_mut().rev() {
            n /= 2;
            for i in 0..n {
                buf[i] = s.down(buf[2 * i], buf[2 * i + 1]);
            }
        }
        buf[0]
    }
    /// Processes a block in place.
    pub fn process(&mut self, block: &mut [f32], mut f: impl FnMut(f32) -> f32) {
        for v in block {
            *v = self.tick(*v, &mut f);
        }
    }
}
