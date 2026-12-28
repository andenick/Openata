//! Reverberation: feedback delay networks, diffusers, Dattorro plate, early reflections.
//! All return the wet signal only.

use crate::delay::{DelayLine, hermite};
use crate::osc::Lfo;
use crate::util::{PanLaw, flush, flush32, time_coef};
use std::f64::consts::{LN_10, PI};

/// Smallest prime not below `n`.
fn next_prime(n: usize) -> usize {
    let mut n = n.max(2);
    loop {
        if (2..)
            .take_while(|d| d * d <= n)
            .all(|d| !n.is_multiple_of(d))
        {
            return n;
        }
        n += 1;
    }
}

/// One first-order shelf per delay line, with gain `low` at DC and `high` at high frequencies:
/// `H(s) = low·(1 + √a·s)/(1 + s/√a)`, `a = high/low`.
/// Its dB curve scales almost linearly with the dB gains, which keeps decay consistent between
/// delay lines of different length. Kept as separate arrays so that `tick` vectorises.
#[derive(Clone, Debug)]
struct Shelves<const N: usize> {
    pole: [f64; N],
    low: [f64; N],
    high: [f64; N],
    s: [f64; N],
}

impl<const N: usize> Shelves<N> {
    fn new() -> Self {
        let zero = [0.0; N];
        Self {
            pole: zero,
            low: zero,
            high: zero,
            s: zero,
        }
    }
    fn set(&mut self, line: usize, freq: f32, low_db: f64, high_db: f64, sr: f32) {
        let lin = |db: f64| (db / 20.0 * LN_10).exp();
        let g = (PI * (freq as f64 / sr as f64).clamp(1e-5, 0.49)).tan();
        let g = g * lin(0.5 * (high_db - low_db));
        self.pole[line] = g / (1.0 + g);
        self.low[line] = lin(low_db);
        self.high[line] = lin(high_db);
    }
    #[inline]
    fn tick(&mut self, x: &mut [f64; N]) {
        for i in 0..N {
            let v = (x[i] - self.s[i]) * self.pole[i];
            let lp = v + self.s[i];
            self.s[i] = flush(lp + v);
            x[i] = self.low[i] * lp + self.high[i] * (x[i] - lp);
        }
    }
}

/// Samples between two values of the slow delay modulation; it glides in between.
const SWING: usize = 16;

/// How an [`Fdn`] mixes its delay lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FdnMix {
    /// Every line feeds every other equally: fastest build-up of density.
    Hadamard,
    /// Each line mostly feeds itself: slower build-up, more audible individual echoes.
    Householder,
}

/// Feedback delay network with `N` lines (a power of two) and calibrated, frequency-dependent decay.
///
/// Each line is followed by filters whose dB loss is proportional to its length, so all modes decay
/// at the requested RT60 (J.-M. Jot and A. Chaigne, "Digital Delay Networks for Designing Artificial
/// Reverberators", AES 90, 1991). Lengths are distinct primes spread geometrically over a 1:2.6 range.
///
/// Put a [`Diffuser`] in front for smooth onsets.
#[derive(Clone, Debug)]
pub struct Fdn<const N: usize> {
    sr: f32,
    lines: [DelayLine; N],
    len: [f32; N],
    goal: [f32; N],
    slew: f32,
    low: Shelves<N>,
    high: Shelves<N>,
    /// Run at `sr / SWING`, a few lines per sample in turn.
    lfo: [Lfo; N],
    swing: [f32; N],
    swing_step: [f32; N],
    turn: usize,
    depth: f32,
    mix: FdnMix,
    decay: Decay,
    max_ms: f32,
    freeze: bool,
}

/// Eight-line network: light, good for rooms and effects.
pub type Fdn8 = Fdn<8>;
/// Sixteen-line network: dense, for halls.
pub type Fdn16 = Fdn<16>;

/// Decay times of an [`Fdn`] in three bands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decay {
    /// RT60 in seconds well below `low_hz`.
    pub low_s: f32,
    /// RT60 in seconds between the corners.
    pub mid_s: f32,
    /// RT60 in seconds well above `high_hz`.
    pub high_s: f32,
    /// Corner between low and mid.
    pub low_hz: f32,
    /// Corner between mid and high.
    pub high_hz: f32,
}

impl Decay {
    /// The same decay at all frequencies.
    pub fn flat(seconds: f32) -> Self {
        Self {
            low_s: seconds,
            mid_s: seconds,
            high_s: seconds,
            low_hz: 250.0,
            high_hz: 4000.0,
        }
    }
}

impl<const N: usize> Fdn<N> {
    /// Creates a network; call [`prepare`](Self::prepare) before use.
    pub fn new() -> Self {
        const { assert!(N.is_power_of_two() && N >= 2 && N <= 32) }
        Self {
            sr: 48000.0,
            lines: std::array::from_fn(|_| DelayLine::new()),
            len: [1.0; N],
            goal: [1.0; N],
            slew: 1.0,
            low: Shelves::new(),
            high: Shelves::new(),
            lfo: std::array::from_fn(|i| Lfo::new(i as u64)),
            swing: [0.0; N],
            swing_step: [0.0; N],
            turn: 0,
            depth: 0.0,
            mix: FdnMix::Hadamard,
            decay: Decay::flat(2.0),
            max_ms: 100.0,
            freeze: false,
        }
    }
    /// Allocates. `max_ms` is the longest delay line at size 1: about 40 for a room, 100 for a hall.
    pub fn prepare(&mut self, sample_rate: f32, max_ms: f32) {
        self.sr = sample_rate;
        self.max_ms = max_ms.max(5.0);
        for (i, l) in self.lines.iter_mut().enumerate() {
            l.prepare(sample_rate, self.max_ms + 10.0);
            self.lfo[i].prepare(sample_rate / SWING as f32);
            self.lfo[i].set_phase_offset(i as f32 / N as f32);
            self.lfo[i].set_rate(0.31 + 0.057 * i as f32);
            self.swing[i] = self.lfo[i].peek(0.0);
        }
        self.slew = time_coef(100.0, sample_rate) as f32;
        self.set_size(1.0);
        self.reset();
    }
    /// Clears the tail and completes size changes.
    pub fn reset(&mut self) {
        self.lines.iter_mut().for_each(DelayLine::reset);
        self.len = self.goal;
        self.low.s = [0.0; N];
        self.high.s = [0.0; N];
    }
    /// Scales the delay lengths, 0.05..1 of the prepared maximum. Lines glide to the new length
    /// (with a pitch bend, as in classic hardware). Decay times are preserved.
    pub fn set_size(&mut self, size: f32) {
        let longest = self.max_ms * 0.001 * self.sr * size.clamp(0.05, 1.0);
        let mut last = 0;
        for i in 0..N {
            let x = 2.6f32.powf(i as f32 / (N - 1) as f32 - 1.0);
            // Distinct primes, so echoes from different lines never coincide.
            last = next_prime(((longest * x) as usize).max(last + 1));
            self.goal[i] = (last as f32).min(self.lines[i].max_delay() as f32);
        }
        self.set_decay(self.decay);
    }
    /// Sets the decay times (each 0.05 s or more).
    pub fn set_decay(&mut self, decay: Decay) {
        self.decay = decay;
        for i in 0..N {
            // dB lost per pass for a given RT60. Neighbouring bands are kept within 24 dB, so that
            // the filters stay calm when settings jump.
            let db = |t: f32| -60.0 * self.goal[i] as f64 / (t.max(0.05) as f64 * self.sr as f64);
            let mid = db(decay.mid_s);
            let lo = crate::util::limit64(db(decay.low_s), mid - 24.0, mid + 24.0);
            let hi = crate::util::limit64(db(decay.high_s), mid - 24.0, mid + 24.0);
            // Share the loss so that neither filter amplifies, except when lows and highs both
            // outlast the mids, which two shelves cannot do otherwise.
            let part = mid.max(hi);
            let rest = mid - part;
            self.low.set(i, decay.low_hz, lo - rest, part, self.sr);
            self.high.set(i, decay.high_hz, rest, hi - part, self.sr);
        }
    }
    /// Chooses the mixing matrix.
    pub fn set_mix(&mut self, mix: FdnMix) {
        self.mix = mix;
    }
    /// Slow delay modulation, ± ms (0.1..0.5 is subtle). It breaks up metallic ringing, but its
    /// interpolation shortens the decay above about 10 kHz.
    pub fn set_modulation(&mut self, depth_ms: f32) {
        self.depth = depth_ms.clamp(0.0, 5.0) * 0.001 * self.sr;
    }
    /// Holds the current tail without loss and ignores new input.
    pub fn set_freeze(&mut self, on: bool) {
        self.freeze = on;
    }
    /// Reads every line at its own fractional delay.
    #[inline]
    fn read(&self, delay: &[f32; N]) -> [f64; N] {
        // Collect first, interpolate after: the second loop vectorises.
        let (mut x, mut t) = ([[0.0f32; N]; 4], [0.0f32; N]);
        for i in 0..N {
            let (s, frac) = self.lines[i].around(delay[i]);
            for k in 0..4 {
                x[k][i] = s[k];
            }
            t[i] = frac;
        }
        let mut y = [0.0; N];
        for i in 0..N {
            y[i] = hermite(x[0][i], x[1][i], x[2][i], x[3][i], t[i]) as f64;
        }
        y
    }
    /// Processes one stereo sample.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        for i in 0..N {
            let gap = self.goal[i] - self.len[i];
            self.len[i] = if gap.abs() < 0.01 {
                self.goal[i]
            } else {
                self.len[i] + self.slew * gap
            };
        }
        let mut v = if self.depth > 0.0 && !self.freeze {
            self.turn = (self.turn + 1) % SWING;
            for i in (self.turn..N).step_by(SWING) {
                self.swing_step[i] = (self.lfo[i].tick() - self.swing[i]) / SWING as f32;
            }
            let mut at = [0.0; N];
            for i in 0..N {
                self.swing[i] += self.swing_step[i];
                at[i] = (self.len[i] + self.depth * self.swing[i] - 1.0).max(1.0);
            }
            self.read(&at)
        } else if self.freeze || self.len == self.goal {
            // Whole-sample reads once settled: exact and lossless.
            std::array::from_fn(|i| self.lines[i].read((self.goal[i] as usize).saturating_sub(1)) as f64)
        } else {
            self.read(&self.len.map(|d| d - 1.0))
        };
        if !self.freeze {
            self.low.tick(&mut v);
            self.high.tick(&mut v);
        }
        // Even lines to the left, odd to the right, alternating signs to decorrelate.
        let (mut ol, mut or) = (0.0, 0.0);
        for i in 0..N {
            let s = if i & 2 == 0 { v[i] } else { -v[i] };
            if i & 1 == 0 { ol += s } else { or += s }
        }
        match self.mix {
            FdnMix::Hadamard => {
                let mut h = 1;
                while h < N {
                    for i in (0..N).step_by(h * 2) {
                        for j in i..i + h {
                            let (a, b) = (v[j], v[j + h]);
                            v[j] = a + b;
                            v[j + h] = a - b;
                        }
                    }
                    h *= 2;
                }
                let k = 1.0 / (N as f64).sqrt();
                v.iter_mut().for_each(|x| *x *= k);
            }
            FdnMix::Householder => {
                let s = v.iter().sum::<f64>() * 2.0 / N as f64;
                v.iter_mut().for_each(|x| *x -= s);
            }
        }
        for i in 0..N {
            let x = if self.freeze {
                0.0
            } else if i & 1 == 0 {
                l
            } else {
                r
            };
            self.lines[i].push(x + v[i] as f32);
        }
        let k = (2.0 / N as f64).sqrt();
        ((ol * k) as f32, (or * k) as f32)
    }
}

/// Chain of Schroeder allpasses that smears transients into dense noise without colouring the
/// long-term spectrum. Reference: M. Schroeder, "Natural Sounding Artificial Reverberation" (1962).
#[derive(Clone, Debug)]
pub struct Diffuser {
    stages: Vec<(DelayLine, usize)>,
    g: f32,
}

impl Diffuser {
    /// Creates an empty chain.
    pub fn new() -> Self {
        Self {
            stages: Vec::new(),
            g: 0.6,
        }
    }
    /// Allocates one allpass per entry of `times_ms`, e.g. `&[4.7, 3.6, 12.7, 9.3]`. Use different
    /// times for left and right to widen.
    pub fn prepare(&mut self, sample_rate: f32, times_ms: &[f32]) {
        self.stages = times_ms
            .iter()
            .map(|&t| {
                let n = next_prime(((t * 0.001 * sample_rate) as usize).max(2));
                (DelayLine::with_capacity(n), n)
            })
            .collect();
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.stages.iter_mut().for_each(|s| s.0.reset());
    }
    /// Diffusion 0..0.9; 0.5 to 0.7 is usual.
    pub fn set_amount(&mut self, g: f32) {
        self.g = g.clamp(0.0, 0.9);
    }
    /// Processes one sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        self.stages
            .iter_mut()
            .fold(x, |x, (line, n)| allpass(line, *n as f32, x, self.g, false))
    }
}

/// `H(z) = (z^-n - g) / (1 - g·z^-n)`.
#[inline]
fn allpass(line: &mut DelayLine, n: f32, x: f32, g: f32, interpolate: bool) -> f32 {
    let d = if interpolate {
        line.read_cubic(n - 1.0)
    } else {
        line.read((n as usize).saturating_sub(1))
    };
    let v = x + g * d;
    line.push(v);
    d - g * v
}

/// Plate reverb after J. Dattorro, "Effect Design, Part 1" (JAES, 1997), with the paper's delay
/// lengths, taps and coefficients scaled from 29761 Hz to the running sample rate.
#[derive(Clone, Debug)]
pub struct Plate {
    sr: f32,
    scale: f32,
    pre: DelayLine,
    pre_len: f32,
    band: f32,
    bandwidth: f32,
    diff: [DelayLine; 4],
    tank: [Tank; 2],
    damping: f32,
    decay: f32,
    lfo: [Lfo; 2],
    excursion: f32,
}

#[derive(Clone, Debug)]
struct Tank {
    ap1: DelayLine,
    d1: DelayLine,
    lp: f32,
    ap2: DelayLine,
    d2: DelayLine,
}

const PLATE_SR: f32 = 29761.0;
const PLATE_DIFF: [f32; 4] = [142.0, 107.0, 379.0, 277.0];
/// ap1, d1, ap2, d2 of each half of the tank.
const PLATE_TANK: [[f32; 4]; 2] = [
    [672.0, 4453.0, 1800.0, 3720.0],
    [908.0, 4217.0, 2656.0, 3163.0],
];

impl Plate {
    /// Creates a plate; call [`prepare`](Self::prepare) before use.
    pub fn new() -> Self {
        let l = DelayLine::new;
        let tank = || Tank {
            ap1: l(),
            d1: l(),
            lp: 0.0,
            ap2: l(),
            d2: l(),
        };
        Self {
            sr: 48000.0,
            scale: 1.0,
            pre: l(),
            pre_len: 0.0,
            band: 0.0,
            bandwidth: 1.0,
            diff: std::array::from_fn(|_| l()),
            tank: [tank(), tank()],
            damping: 0.0,
            decay: 0.5,
            lfo: [Lfo::new(1), Lfo::new(2)],
            excursion: 0.0,
        }
    }
    /// Allocates (up to 500 ms of predelay).
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        self.scale = sample_rate / PLATE_SR;
        let line = |n: f32| {
            DelayLine::with_capacity((n * self.scale) as usize + 40 * self.scale as usize + 8)
        };
        self.pre = DelayLine::with_capacity((0.5 * sample_rate) as usize);
        self.diff = PLATE_DIFF.map(line);
        self.tank = PLATE_TANK.map(|t| Tank {
            ap1: line(t[0]),
            d1: line(t[1]),
            lp: 0.0,
            ap2: line(t[2]),
            d2: line(t[3]),
        });
        for l in &mut self.lfo {
            l.prepare(sample_rate);
        }
        self.lfo[1].set_phase_offset(0.25);
        self.set(2.0, 0.0, 10000.0, 6000.0, 0.5);
    }
    /// Clears the tail.
    pub fn reset(&mut self) {
        self.pre.reset();
        self.band = 0.0;
        self.diff.iter_mut().for_each(DelayLine::reset);
        for t in &mut self.tank {
            t.lp = 0.0;
            for l in [&mut t.ap1, &mut t.d1, &mut t.ap2, &mut t.d2] {
                l.reset();
            }
        }
    }
    /// `rt60_s` is the decay below the damping corner, `predelay_ms` up to 500, `bandwidth_hz` a
    /// lowpass on the input, `damping_hz` a lowpass inside the tank, `modulation` 0..1.
    pub fn set(
        &mut self,
        rt60_s: f32,
        predelay_ms: f32,
        bandwidth_hz: f32,
        damping_hz: f32,
        modulation: f32,
    ) {
        let coef = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz / self.sr).exp();
        self.bandwidth = coef(bandwidth_hz);
        self.damping = coef(damping_hz);
        self.pre_len = (predelay_ms.max(0.0) * 0.001 * self.sr).min(self.pre.max_delay() as f32);
        // One trip round both halves takes 21589 samples at the paper's rate and passes four decay
        // gains. The allpasses hold energy a little longer than their mean delay suggests; 0.92 is the
        // measured correction.
        let trip: f32 = PLATE_TANK.iter().flatten().sum::<f32>() / PLATE_SR;
        self.decay = 10f32
            .powf(-3.0 * trip / (4.0 * 0.92 * rt60_s.max(0.1)))
            .min(0.9999);
        self.excursion = 12.0 * self.scale * modulation.clamp(0.0, 1.0);
        self.lfo[0].set_rate(0.9);
        self.lfo[1].set_rate(1.1);
    }
    /// Processes one stereo sample (the input is summed to mono, as in the original).
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        let k = self.scale;
        self.pre.push(0.5 * (l + r));
        let x = self.pre.read(self.pre_len as usize);
        self.band = flush32(self.band + self.bandwidth * (x - self.band));
        let mut x = self.band;
        for (i, line) in self.diff.iter_mut().enumerate() {
            x = allpass(
                line,
                (PLATE_DIFF[i] * k).round(),
                x,
                if i < 2 { 0.75 } else { 0.625 },
                false,
            );
        }
        let g2 = (self.decay + 0.15).clamp(0.25, 0.5);
        let len = |v: f32| (v * k).round();
        let ends = [0, 1].map(|i| {
            self.tank[i]
                .d2
                .read((len(PLATE_TANK[i][3]) as usize).saturating_sub(1))
        });
        for i in 0..2 {
            let n = PLATE_TANK[i];
            let t = &mut self.tank[i];
            // Each half is fed by the end of the other.
            let mut v = x + self.decay * ends[1 - i];
            let modulated = n[0] * k + self.excursion * self.lfo[i].tick();
            v = allpass(&mut t.ap1, modulated, v, -0.7, self.excursion > 0.0);
            let d = t.d1.read((len(n[1]) as usize).saturating_sub(1));
            t.d1.push(v);
            t.lp = flush32(t.lp + self.damping * (d - t.lp));
            let v = allpass(&mut t.ap2, len(n[2]), t.lp * self.decay, g2, false);
            t.d2.push(v);
        }
        let [a, b] = &self.tank;
        let at = |line: &DelayLine, n: f32| line.read((n * k) as usize);
        let wl = at(&b.d1, 266.0) + at(&b.d1, 2974.0) - at(&b.ap2, 1913.0) + at(&b.d2, 1996.0)
            - at(&a.d1, 1990.0)
            - at(&a.ap2, 187.0)
            - at(&a.d2, 1066.0);
        let wr = at(&a.d1, 353.0) + at(&a.d1, 3627.0) - at(&a.ap2, 1228.0) + at(&a.d2, 2673.0)
            - at(&b.d1, 2111.0)
            - at(&b.ap2, 335.0)
            - at(&b.d2, 121.0);
        (0.6 * wl, 0.6 * wr)
    }
}

/// First reflections of a rectangular room by the image-source method (J. Allen and D. Berkley,
/// JASA, 1979), up to second order, as a stereo tapped delay. The direct sound is not included.
#[derive(Clone, Debug)]
pub struct EarlyReflections {
    sr: f32,
    line: DelayLine,
    taps: [(u32, f32, f32); Self::MAX_TAPS],
    count: usize,
    lp: (f32, f32),
    damp: f32,
}

/// Shoebox room for [`EarlyReflections`]. Positions are fractions 0..1 of each dimension.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// Width (left-right), depth (front-back) and height in metres.
    pub size_m: [f32; 3],
    /// Source position.
    pub source: [f32; 3],
    /// Listener position; the listener faces towards larger depth.
    pub listener: [f32; 3],
    /// Wall reflection coefficient, 0..0.98.
    pub reflection: f32,
    /// Lowpass applied to the reflections, in Hz.
    pub damping_hz: f32,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            size_m: [6.0, 9.0, 3.2],
            source: [0.42, 0.75, 0.5],
            listener: [0.55, 0.3, 0.5],
            reflection: 0.8,
            damping_hz: 8000.0,
        }
    }
}

impl EarlyReflections {
    /// Number of reflections computed: all images of first and second order.
    pub const MAX_TAPS: usize = 24;
    /// Creates a generator; call [`prepare`](Self::prepare) before use.
    pub fn new() -> Self {
        Self {
            sr: 48000.0,
            line: DelayLine::new(),
            taps: [(0, 0.0, 0.0); Self::MAX_TAPS],
            count: 0,
            lp: (0.0, 0.0),
            damp: 1.0,
        }
    }
    /// Allocates for reflections up to 300 ms and installs the default room.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        self.line.prepare(sample_rate, 300.0);
        self.lp = (0.0, 0.0);
        self.set_room(&Room::default());
    }
    /// Clears state.
    pub fn reset(&mut self) {
        self.line.reset();
        self.lp = (0.0, 0.0);
    }
    /// Computes the taps. Delays are relative to the direct sound, gains follow 1/distance relative
    /// to it. Changing the room while sounding clicks; crossfade two instances if that matters.
    pub fn set_room(&mut self, room: &Room) {
        let dims = room.size_m.map(|d| d.max(0.5));
        let at =
            |p: [f32; 3]| -> [f32; 3] { std::array::from_fn(|i| p[i].clamp(0.01, 0.99) * dims[i]) };
        let (src, ear) = (at(room.source), at(room.listener));
        let dist = |p: [f32; 3]| {
            (0..3)
                .map(|i| (p[i] - ear[i]).powi(2))
                .sum::<f32>()
                .sqrt()
                .max(0.3)
        };
        let direct = dist(src);
        let refl = room.reflection.clamp(0.0, 0.98);
        self.damp = 1.0 - (-std::f32::consts::TAU * room.damping_hz / self.sr).exp();
        self.count = 0;
        for x in -2i32..=2 {
            for y in -2i32..=2 {
                for z in -2i32..=2 {
                    let order = x.abs() + y.abs() + z.abs();
                    if !(1..=2).contains(&order) || self.count == Self::MAX_TAPS {
                        continue;
                    }
                    let n = [x, y, z];
                    // Image n: the source mirrored |n| times along each axis.
                    let img: [f32; 3] = std::array::from_fn(|i| {
                        n[i] as f32 * dims[i]
                            + if n[i] & 1 == 0 {
                                src[i]
                            } else {
                                dims[i] - src[i]
                            }
                    });
                    let d = dist(img);
                    let delay = ((d - direct).max(0.0) / 343.0 * self.sr) as u32;
                    let gain = direct / d * refl.powi(order);
                    let (dx, dy) = (img[0] - ear[0], img[1] - ear[1]);
                    let pan = dx / (dx * dx + dy * dy).sqrt().max(0.1);
                    let (l, r) = PanLaw::EqualPower.gains(pan);
                    self.taps[self.count] = (delay, gain * l, gain * r);
                    self.count += 1;
                }
            }
        }
    }
    /// The taps as `(delay in samples, left gain, right gain)`, for drawing.
    pub fn taps(&self) -> &[(u32, f32, f32)] {
        &self.taps[..self.count]
    }
    /// Pushes a sample and returns the reflections.
    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        self.line.push(x);
        let (mut l, mut r) = (0.0, 0.0);
        for &(d, gl, gr) in &self.taps[..self.count] {
            let v = self.line.read(d as usize);
            l += v * gl;
            r += v * gr;
        }
        self.lp.0 = flush32(self.lp.0 + self.damp * (l - self.lp.0));
        self.lp.1 = flush32(self.lp.1 + self.damp * (r - self.lp.1));
        self.lp
    }
}
