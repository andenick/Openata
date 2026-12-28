//! The places: what each one's impulse response is made of, and how it is rendered.
//!
//! A response is a texture (sound of constant level: noise, sparse reflections, a spring, bells)
//! in four bands, each band following its own level curve. Two places blend by blending those curves'
//! decay times, levels and arrival, so the space between a small room and a cathedral is a medium hall
//! instead of both at once.

use crate::conv::Convolver;
use ct_dsp::delay::hermite;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::util::{Rng, db_to_lin};
use realfft::{RealFftPlanner, num_complex::Complex};
use std::sync::{Arc, OnceLock};

pub const LONGEST_S: f32 = 8.0;
/// Below this a response is over.
pub const FLOOR_DB: f32 = -72.0;
const SILENCE: f32 = -100.0;
const SPLITS: [f32; 3] = [250.0, 1500.0, 6000.0];
/// How much each band counts for loudness, roughly the balance of music.
const WEIGHT: [f32; 4] = [0.2, 0.45, 0.27, 0.08];
/// Samples between two points of the level curves.
const GRAIN: usize = 32;

#[derive(Clone, Copy, PartialEq)]
enum Texture {
    /// Reflections whose rate grows with the square of time, as in any room: `rate` per second at
    /// one second and size 1. `flutter_ms` adds a ping between two hard walls.
    Room { rate: f32, flutter_ms: f32 },
    /// Dense from the first moment.
    Dense,
    /// Single echoes at a steady rate per second.
    Drops(f32),
    /// Rendered once: 0 is a pair of springs, 1 is a set of bells.
    Stored(usize),
}

pub struct Place {
    pub name: &'static str,
    texture: Texture,
    /// First arrival and rise, in ms at size 1.
    start: f32,
    rise: f32,
    /// Seconds of slow swell before the peak.
    swell: f32,
    /// RT60 in seconds and level in dB for the four bands.
    t60: [f32; 4],
    level: [f32; 4],
    /// Loudness correction found by measuring, in dB.
    trim: f32,
}

const fn place(name: &'static str, texture: Texture, start: f32, rise: f32, swell: f32, t60: [f32; 4], level: [f32; 4], trim: f32) -> Place {
    Place { name, texture, start, rise, swell, t60, level, trim }
}

pub static PLACES: [Place; 10] = [
    place("Wooden room", Texture::Room { rate: 8.0e6, flutter_ms: 0.0 }, 3.0, 0.0, 0.0, [0.55, 0.5, 0.42, 0.28], [0.0, 0.0, -2.0, -6.0], -2.0),
    place("Tiled room", Texture::Room { rate: 1.2e7, flutter_ms: 8.7 }, 2.0, 0.0, 0.0, [0.7, 1.2, 1.3, 0.8], [-8.0, -1.0, 1.0, 0.0], 0.0),
    place("Concert hall", Texture::Room { rate: 9.0e5, flutter_ms: 0.0 }, 16.0, 35.0, 0.0, [2.6, 2.2, 1.7, 0.9], [0.0, 0.0, -2.0, -6.0], -1.0),
    place("Cathedral", Texture::Room { rate: 2.5e5, flutter_ms: 0.0 }, 28.0, 160.0, 0.0, [6.5, 6.0, 4.0, 1.7], [0.0, 0.0, -2.0, -8.0], 0.0),
    place("Steel plate", Texture::Dense, 0.0, 3.0, 0.0, [3.4, 2.6, 2.0, 1.3], [-4.0, 0.0, 0.0, -1.0], 0.0),
    place("Thin foil", Texture::Dense, 0.0, 1.0, 0.0, [0.7, 1.3, 2.3, 2.1], [-7.5, -3.0, 0.0, 2.0], -1.35),
    place("Spring tank", Texture::Stored(0), 0.0, 0.0, 0.0, [2.6, 2.6, 2.1, 0.8], [-6.0, 0.0, 0.0, -10.0], -6.0),
    place("Glass bells", Texture::Stored(1), 0.0, 4.0, 0.0, [2.5, 4.0, 3.6, 2.0], [0.0, 0.0, 0.0, 0.0], -7.0),
    place("Rain", Texture::Drops(55.0), 12.0, 0.0, 0.0, [1.2, 2.2, 2.6, 2.2], [-6.0, 0.0, 0.0, -2.0], -0.5),
    place("Bloom", Texture::Dense, 0.0, 0.0, 1.1, [0.7, 0.6, 0.5, 0.4], [-2.0, 0.0, -1.0, -5.0], -0.5),
];

/// Everything a response depends on.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Spec {
    pub a: usize,
    pub b: usize,
    pub morph: f32,
    pub size: f32,
    pub decay: f32,
    /// Seconds of extra swell, and the time at which the response is cut off.
    pub build: f32,
    pub cut: f32,
    pub bass: f32,
    pub treble: f32,
    pub reverse: bool,
}

impl Spec {
    /// Close enough that rendering again would not be heard.
    pub fn same(&self, o: &Spec) -> bool {
        let near = |a: f32, b: f32| (a - b).abs() <= 1e-3 * b.abs().max(0.02);
        (self.a, self.b, self.reverse) == (o.a, o.b, o.reverse)
            && [(self.morph, o.morph), (self.size, o.size), (self.decay, o.decay), (self.build, o.build), (self.cut, o.cut), (self.bass, o.bass), (self.treble, o.treble)]
                .iter()
                .all(|&(a, b)| near(a, b))
    }
    fn pair(&self) -> [&'static Place; 2] {
        [&PLACES[self.a.min(9)], &PLACES[self.b.min(9)]]
    }
    /// First arrival in seconds.
    fn start(&self) -> f32 {
        let [a, b] = self.pair();
        (a.start + (b.start - a.start) * self.morph) * 0.001 * self.size
    }
    /// Level in dB `t` seconds after the first arrival, `m` of the way from place A to place B.
    /// Decay times blend by ratio, everything else in a straight line.
    fn curve(&self, m: f32, band: usize, t: f32) -> f32 {
        let [a, b] = self.pair();
        let mid = |a: f32, b: f32| a + (b - a) * m;
        let p = (
            a.t60[band] * (b.t60[band] / a.t60[band]).powf(m),
            mid(a.level[band], b.level[band]),
            mid(a.rise, b.rise),
            mid(a.swell, b.swell),
        );
        let (natural, level, rise, swell) = p;
        let trim = [self.bass, 1.0, self.treble.sqrt(), self.treble][band];
        let t60 = (natural * self.decay * trim).min(12.0);
        let mut db = level - 60.0 * t / t60;
        if rise > 0.0 {
            db += 20.0 * (1.0 - (-3.0 * (t + 0.0005) * 1000.0 / (rise * self.size)).exp()).max(1e-4).log10();
        }
        let swell = swell * self.size;
        if t < swell {
            // Up to the peak in a straight line, then down with the decay.
            db = level - 38.0 * (1.0 - t / swell);
        } else {
            db += 60.0 * swell / t60;
        }
        db
    }
    /// Level in dB of the response at `t` seconds, for place A (0), B (1) or the blend.
    pub fn level(&self, who: Option<usize>, band: usize, t: f32) -> f32 {
        let t = if self.reverse { self.cut - t } else { t };
        if t < 0.0 {
            return SILENCE;
        }
        let u = (t - self.start()).max(0.0);
        let m = match who {
            Some(k) => k as f32,
            None => self.morph,
        };
        let mut db = self.curve(m, band, u);
        if u < self.build {
            db -= 40.0 * (1.0 - u / self.build).powi(2);
        }
        // Twenty milliseconds from full to nothing.
        db - 100.0 * ((t - self.cut + 0.02) / 0.02).clamp(0.0, 1.0)
    }
    /// Loudest band at `t` seconds.
    pub fn peak(&self, who: Option<usize>, t: f32) -> f32 {
        (0..4).fold(SILENCE, |m, b| m.max(self.level(who, b, t)))
    }
    /// Level of the whole waveform at `t` seconds, with every band as strong as its share of noise.
    pub fn outline(&self, who: Option<usize>, t: f32) -> f32 {
        const PART: [f32; 4] = [0.0104, 0.052, 0.1875, 0.75];
        let e: f32 = (0..4).map(|b| PART[b] * 10f32.powf(0.1 * self.level(who, b, t))).sum();
        10.0 * e.max(1e-12).log10()
    }
    /// Length in seconds and the gain that evens out loudness.
    fn measure(&self, sr: f32) -> (f32, f32) {
        let end = LONGEST_S.min(self.cut);
        let (mut len, mut energy, mut last, mut was) = (0.02, 0.0f64, 0.0, 0.0f64);
        for k in 1..=120 {
            let t = end * (k as f32 / 120.0).powi(2);
            // Use the same four band levels for the energy and tail-length tests.
            let db: [f32; 4] = std::array::from_fn(|b| self.level(None, b, t));
            let e: f64 = (0..4).map(|b| (WEIGHT[b] * 10f32.powf(0.1 * db[b])) as f64).sum();
            energy += 0.5 * (e + was) * (t - last) as f64;
            if db.into_iter().fold(SILENCE, f32::max) > FLOOR_DB {
                len = end * ((k + 1).min(120) as f32 / 120.0).powi(2);
            }
            (last, was) = (t, e);
        }
        let [a, b] = self.pair();
        let trim = db_to_lin(a.trim + (b.trim - a.trim) * self.morph);
        (len, trim * (1.0 / (energy * sr as f64).max(1e-9)).sqrt() as f32)
    }
}

/// Fixes the part of `spec` that a reversed response needs: it must have an end.
pub fn settle(mut s: Spec, sr: f32) -> Spec {
    if s.reverse {
        let forward = Spec { reverse: false, ..s };
        let mut end = 0.05;
        for k in 1..=160 {
            let t = forward.cut.min(LONGEST_S) * k as f32 / 160.0;
            if forward.peak(None, t) > -42.0 {
                end = t;
            }
        }
        s.cut = end.min(LONGEST_S - 64.0 / sr);
    }
    s
}

type Stored = [Vec<[f32; 2]>; 2];
const TEXTURE_SR: f32 = 48_000.0;

/// Springs and bells have a fixed spectrum. Share one render at all host rates, and
/// resample on the same fractional read used to change the size of the space.
fn stored() -> Arc<Stored> {
    static TEXTURES: OnceLock<Arc<Stored>> = OnceLock::new();
    TEXTURES.get_or_init(|| Arc::new([springs(TEXTURE_SR), bells(TEXTURE_SR)])).clone()
}

fn even(mut v: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    let e: f32 = v.iter().map(|x| x[0] * x[0] + x[1] * x[1]).sum::<f32>() / (2 * v.len()) as f32;
    let g = 1.0 / e.sqrt().max(1e-9);
    v.iter_mut().flatten().for_each(|x| *x *= g);
    v
}

/// Two springs: a chain of stretched allpasses in a loop, so every echo is a longer chirp than the
/// last (V. Välimäki, J. Parker and J. Abel, "Parametric Spring Reverberation Effect", JAES 2010).
fn springs(sr: f32) -> Vec<[f32; 2]> {
    const CHAIN: usize = 64;
    let n = (3.0 * sr) as usize;
    let mut out = vec![[0.0f32; 2]; n];
    for (which, (delay, corner)) in [(0.0371, 4300.0), (0.0433, 3900.0)].into_iter().enumerate() {
        let k = ((sr / (2.0 * corner)).round() as usize).max(1);
        let d = (delay * sr) as usize;
        let a = 0.62f32;
        let mut mem = vec![[0.0f32; 2]; CHAIN * k];
        let mut line = vec![0.0f32; d];
        let mut low = [Svf::new(), Svf::new()];
        for (f, q) in low.iter_mut().zip([0.541, 1.307]) {
            f.prepare(sr);
            f.set(SvfMode::Lowpass, corner, q, 0.0);
        }
        for i in 0..n {
            let mut x = line[i % d] + if i == 0 { 1.0 } else { 0.0 };
            for m in 0..CHAIN {
                let z = &mut mem[m * k + i % k];
                let y = a * x + z[0] - a * z[1];
                *z = [x, y];
                x = y;
            }
            line[i % d] = x;
            let y = low.iter_mut().fold(x, |v, f| f.tick(v));
            out[i][0] += y * [0.8, 0.6][which];
            out[i][1] += y * [0.6, -0.8][which];
        }
    }
    even(out)
}

/// Inharmonic partials that repeat exactly after four seconds. Give each one
/// a little width so a sustained note cannot excite a single giant peak.
fn bells(sr: f32) -> Vec<[f32; 2]> {
    let n = (4.0 * sr) as usize;
    let mut out = vec![[0.0f32; 2]; n];
    let mut rng = Rng::new(77);
    let mut power = vec![0.0f32; n / 2 + 1];
    for k in 0..40 {
        let hz = 180.0 * 2f32.powf(k as f32 * 0.137 + 0.09 * rng.bipolar());
        let width = (hz * 0.035).max(10.0);
        let start = ((hz - 4.0 * width) * 4.0) as usize;
        let end = ((hz + 4.0 * width) * 4.0) as usize;
        for i in start..end {
            let offset = (i as f32 * 0.25 - hz) / width;
            power[i] += (-0.5 * offset * offset).exp();
        }
    }
    let inverse = RealFftPlanner::<f32>::new().plan_fft_inverse(n);
    let mut spectrum = inverse.make_input_vec();
    let mut wave = inverse.make_output_vec();
    for c in 0..2 {
        for (bin, p) in spectrum.iter_mut().zip(&power) {
            let (sin, cos) = (std::f32::consts::TAU * rng.uniform()).sin_cos();
            *bin = Complex::new(cos, sin) * p.sqrt();
        }
        inverse.process(&mut spectrum, &mut wave).unwrap();
        for (v, x) in out.iter_mut().zip(&wave) {
            v[c] = *x;
        }
    }
    even(out)
}

/// Endless texture of one place.
struct Voice {
    rng: Rng,
    due: [f32; 2],
}

impl Voice {
    fn new(seed: u64) -> Self {
        Self { rng: Rng::new(seed), due: [0.0; 2] }
    }
    /// An event on average `p` times per sample, with as much energy as noise.
    #[inline]
    fn event(&mut self, c: usize, p: f32) -> f32 {
        if p >= 0.2 {
            return self.rng.bipolar() * 1.732;
        }
        self.due[c] -= p;
        if self.due[c] > 0.0 {
            return 0.0;
        }
        self.due[c] = 0.4 + 1.2 * self.rng.uniform();
        let v = 1.0 / p.max(1e-4).sqrt();
        if self.rng.uniform() < 0.5 { v } else { -v }
    }
    /// The texture `t` samples after the first arrival, for both channels.
    #[inline]
    fn tick(&mut self, p: &Place, store: &Stored, t: usize, size: f32, sr: f32) -> [f32; 2] {
        match p.texture {
            Texture::Dense => [self.rng.bipolar() * 1.732, self.rng.bipolar() * 1.732],
            Texture::Drops(rate) => [0, 1].map(|c| self.event(c, rate / (size * sr))),
            Texture::Room { rate, flutter_ms } => {
                let s = t as f32 / sr + p.start * 0.001 * size;
                let rate = rate * s * s / (size * size * size) / sr;
                let mut x = [0, 1].map(|c| self.event(c, rate));
                if flutter_ms > 0.0 {
                    let period = (flutter_ms * 0.001 * size * sr).max(2.0) as usize;
                    let ping = (0.45 * period as f32).sqrt();
                    for (c, x) in x.iter_mut().enumerate() {
                        *x = *x * 0.74 + if (t + c * period / 2).is_multiple_of(period) { ping } else { 0.0 };
                    }
                }
                x
            }
            Texture::Stored(which) => {
                let v = &store[which];
                // Bells go round for ever; the springs repeat their last half, where the chirps blur.
                let from = if which == 0 { v.len() / 2 } else { 0 };
                let at = t as f64 * TEXTURE_SR as f64 / (size as f64 * sr as f64);
                let wrap = |i: usize| if i < v.len() { i } else { from + (i - v.len()) % (v.len() - from) };
                let (i, f) = (at as usize, at.fract() as f32);
                let (a, b, c, d) = (v[wrap(i.max(1) - 1)], v[wrap(i)], v[wrap(i + 1)], v[wrap(i + 2)]);
                [0, 1].map(|ch| hermite(a[ch], b[ch], c[ch], d[ch], f))
            }
        }
    }
}

/// Left and right of both places, side by side: the compiler turns this into one vector.
type Four = [f32; 4];

/// Three low-passes of two poles, which split the textures into bands.
#[derive(Clone, Copy, Default)]
struct Split([[Four; 2]; 3]);

impl Split {
    #[inline]
    fn tick(&mut self, x: Four, k: &[f32; 3]) -> [Four; 4] {
        let mut l = [[0.0; 4]; 3];
        for ((z, k), l) in self.0.iter_mut().zip(k).zip(&mut l) {
            let [a, b] = z;
            for v in 0..4 {
                a[v] += (x[v] - a[v]) * k;
                b[v] += (a[v] - b[v]) * k;
            }
            *l = *b;
        }
        let less = |a: Four, b: Four| -> Four { std::array::from_fn(|v| a[v] - b[v]) };
        [l[0], less(l[1], l[0]), less(l[2], l[1]), less(x, l[2])]
    }
}

/// Renders a response a little at a time straight into a [`Convolver`].
pub struct Builder {
    sr: f32,
    store: Arc<Stored>,
    voices: [Voice; 2],
    split: [f32; 3],
    bands: Split,
    spec: Spec,
    gain: f32,
    share: [f32; 2],
    start: usize,
    t: usize,
    len: usize,
    part: usize,
    fill: usize,
    /// Channels of a finished partition that still have to be handed over.
    due: usize,
    now: [f32; 4],
    step: [f32; 4],
}

impl Builder {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            store: Arc::new([vec![], vec![]]),
            voices: [Voice::new(1), Voice::new(1)],
            split: [0.0; 3],
            bands: Split::default(),
            spec: Spec::default(),
            gain: 0.0,
            share: [1.0, 0.0],
            start: 0,
            t: 0,
            len: 0,
            part: 0,
            fill: 0,
            due: 0,
            now: [0.0; 4],
            step: [0.0; 4],
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.store = stored();
        self.split = SPLITS.map(|f| 1.0 - (-std::f32::consts::TAU * f / sr).exp());
        (self.t, self.len) = (0, 0);
    }
    pub fn start(&mut self, spec: Spec, conv: &Convolver) {
        self.spec = spec;
        let (secs, gain) = spec.measure(self.sr);
        self.gain = gain;
        self.len = ((secs * self.sr) as usize).min(conv.capacity());
        let (s, c) = (spec.morph * std::f32::consts::FRAC_PI_2).sin_cos();
        self.share = [c, s];
        // The same place on both sides is one sound, not two uncorrelated ones.
        self.voices = [spec.a, spec.b].map(|p| Voice::new(11 + 101 * p as u64));
        self.bands = Split::default();
        if spec.a == spec.b {
            self.share = [1.0, 0.0];
        }
        // The energy model assumes uncorrelated samples. Resampled textures instead
        // add coherently in the convolution, so scale their weights with the rate.
        for (weight, p) in self.share.iter_mut().zip(spec.pair()) {
            if matches!(p.texture, Texture::Stored(_)) {
                *weight *= (TEXTURE_SR / self.sr).sqrt();
            }
        }
        self.start = if spec.reverse { 0 } else { (spec.start() * self.sr) as usize };
        (self.t, self.fill, self.due) = (0, 0, 0);
        self.part = conv.partition(0);
        self.now = self.goal(0);
    }
    pub fn done(&self) -> bool {
        self.t >= self.len && self.fill == 0
    }
    fn goal(&self, t: usize) -> [f32; 4] {
        std::array::from_fn(|b| {
            let db = self.spec.level(None, b, t as f32 / self.sr);
            if db < -88.0 { 0.0 } else { self.gain * db_to_lin(db) }
        })
    }
    /// Renders about `frames` samples of the response. `paint(seconds, level)` sees each group.
    pub fn run(&mut self, frames: usize, conv: &mut Convolver, mut paint: impl FnMut(f32, f32)) {
        // The transform of a long partition costs as much as rendering does, so it has a turn of its
        // own for each channel.
        if self.due > 0 {
            self.due -= 1;
            conv.load(self.t - self.part, self.due);
            if self.due == 0 {
                self.next_part(conv);
            }
            return;
        }
        let pair = self.spec.pair();
        let mut left = frames.div_ceil(GRAIN);
        while left > 0 && !self.done() {
            left -= 1;
            let next = self.goal(self.t + GRAIN);
            for b in 0..4 {
                self.step[b] = (next[b] - self.now[b]) / GRAIN as f32;
            }
            let mut peak = 0.0f32;
            let seg = conv.segment();
            for i in 0..GRAIN {
                let mut y = [0.0f32; 2];
                let t = self.t + i;
                if t < self.len && t >= self.start {
                    let u = if self.spec.reverse { ((self.spec.cut * self.sr) as usize).saturating_sub(t) } else { t - self.start };
                    let mut x = [0.0; 4];
                    for (k, p) in pair.iter().enumerate().filter(|(k, _)| self.share[*k] >= 1e-4) {
                        [x[2 * k], x[2 * k + 1]] = self.voices[k].tick(p, &self.store, u, self.spec.size, self.sr);
                    }
                    let mut sum = [0.0f32; 4];
                    for (b, band) in self.bands.tick(x, &self.split).iter().enumerate() {
                        let g = self.now[b] + i as f32 * self.step[b];
                        for v in 0..4 {
                            sum[v] += band[v] * g;
                        }
                    }
                    y = [0, 1].map(|c| self.share[0] * sum[c] + self.share[1] * sum[c + 2]);
                }
                seg[0][self.fill + i] = y[0];
                seg[1][self.fill + i] = y[1];
                peak = peak.max(y[0].abs()).max(y[1].abs());
            }
            paint(self.t as f32 / self.sr, peak / self.gain);
            self.now = next;
            self.t += GRAIN;
            self.fill += GRAIN;
            if self.fill >= self.part {
                if self.part > frames {
                    self.due = 2;
                    return;
                }
                conv.commit(self.t - self.part);
                self.next_part(conv);
            }
        }
    }
    fn next_part(&mut self, conv: &Convolver) {
        self.fill = 0;
        self.part = conv.partition(self.t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_rate_changes_reuse_the_textures_and_keep_their_timing() {
        let mut builder = Builder::new();
        builder.prepare(48_000.0);
        let store = builder.store.clone();
        for sr in [44_100.0, 96_000.0, 192_000.0, 768_000.0] {
            builder.prepare(sr);
            assert!(Arc::ptr_eq(&store, &builder.store));
            for p in &PLACES[6..=7] {
                let mut voice = Voice::new(1);
                for tenth in [1, 23, 34, 47] {
                    let at = |voice: &mut Voice, rate: f32| {
                        voice.tick(p, &store, tenth * rate as usize / 10, 1.0, rate)
                    };
                    assert_eq!(at(&mut voice, sr), at(&mut voice, 48_000.0));
                }
            }
        }
    }
}
