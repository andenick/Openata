//! The gate itself, working on the spectrum of one frame.

use ct_dsp::Complex;
use ct_dsp::util::{fast_db_to_lin, fast_exp2, fast_power_db};

/// Rows of the picture, 20 Hz to 20 kHz in even steps of pitch.
pub const ROWS: usize = 64;
/// Pieces of the spectrum that trade places, each a fifth of an octave.
const TILES: usize = 50;
const TILES_PER_OCT: f32 = 5.0;

pub fn row_hz(k: f32) -> f32 {
    20.0 * 1000f32.powf(k / ROWS as f32)
}

pub struct Settings {
    pub thresh: f32,
    pub contrast: f32,
    pub attack: f32,
    pub release: f32,
    pub low: f32,
    pub high: f32,
    pub scramble: f32,
    pub quiet: bool,
    pub follow: bool,
    pub tilt: f32,
    pub smooth: f32,
    pub range: f32,
    pub reach: f32,
    pub link: bool,
    /// Number of the current shuffle.
    pub round: i64,
}

pub struct Gate {
    hop_s: f32,
    bin_hz: f32,
    scale2: f32,
    size: usize,
    hop: usize,
    /// Octaves above 1 kHz for each bin, not counting below 62 Hz.
    octave: Vec<f32>,
    /// How far each bin lies inside Low and High, and the limits this was worked out for.
    inside: Vec<f32>,
    limits: (f32, f32),
    apply: Vec<f32>,
    side: [Side; 2],
    sum: Vec<f64>,
    copy: Vec<Complex<f32>>,
    tiles: [usize; TILES + 1],
    peak: f32,
    frame: usize,
    first: bool,
    /// Level the threshold counts from, dBFS.
    pub reference: f32,
    /// Share of bins that are open to -12 dB or more.
    pub open_share: f32,
    pub taken_db: f32,
    /// Level before and after in dB under the reference, for the picture.
    pub rows: [(f32, f32); ROWS],
}

struct Side {
    level: Vec<f32>,
    gain: Vec<f32>,
}

/// Two repeatable random numbers from 0 to 1 for a piece in a round.
fn dice(round: i64, tile: usize) -> (f32, f32) {
    let mut x = (round as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (tile as u64 + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    ((x & 0xFFFF) as f32 / 65536.0, (x >> 32 & 0xFFFF) as f32 / 65536.0)
}

/// Summed power, in eight lanes the compiler can do side by side.
fn energy(x: &[Complex<f32>]) -> f64 {
    let (eights, rest) = x.as_chunks::<8>();
    let mut sum = [0.0f32; 8];
    for v in eights {
        for i in 0..8 {
            sum[i] += v[i].norm_sqr();
        }
    }
    sum.into_iter().chain(rest.iter().map(|v| v.norm_sqr())).sum::<f32>() as f64
}

impl Gate {
    pub fn new(sr: f32, size: usize, hop: usize, amplitude_scale: f32) -> Self {
        let bins = size / 2 + 1;
        let bin_hz = sr / size as f32;
        Self {
            hop_s: hop as f32 / sr,
            bin_hz,
            scale2: amplitude_scale * amplitude_scale,
            size,
            hop,
            octave: (0..bins).map(|k| ((k as f32).max(0.5) * bin_hz * 0.001).log2().max(-4.0)).collect(),
            inside: vec![1.0; bins],
            limits: (0.0, 0.0),
            apply: vec![1.0; bins],
            side: std::array::from_fn(|_| Side { level: vec![0.0; bins], gain: vec![1.0; bins] }),
            sum: vec![0.0; bins + 1],
            copy: vec![Complex::new(0.0, 0.0); bins],
            tiles: std::array::from_fn(|t| ((20.0 * (t as f32 / TILES_PER_OCT).exp2() / bin_hz).round() as usize).clamp(1, bins)),
            peak: 0.0,
            frame: 0,
            first: true,
            reference: 0.0,
            open_share: 1.0,
            taken_db: 0.0,
            rows: [(-120.0, -120.0); ROWS],
        }
    }
    pub fn reset(&mut self) {
        for s in &mut self.side {
            s.level.fill(0.0);
            s.gain.fill(0.0);
        }
        self.peak = 0.0;
        self.frame = 0;
        self.first = true;
        self.taken_db = 0.0;
        self.open_share = 0.0;
        self.rows = [(-120.0, -120.0); ROWS];
    }

    pub fn run(&mut self, l: &mut [Complex<f32>], r: &mut [Complex<f32>], s: &Settings) {
        let bins = l.len();
        self.frame = self.frame.wrapping_add(1);
        let sides = if s.link { 1 } else { 2 };
        // The recent past: none at 0, 90 ms at 100 %.
        let keep = (-self.hop_s / (0.09 * s.smooth * s.smooth).max(1e-4)).exp();
        let keep = if self.first { 0.0 } else { keep };
        self.first = false;
        // The neighbours: at 100 % a third of an octave and never less than five bins.
        let (wide, least) = (0.115 * s.smooth, 2.5 * s.smooth);
        let mut loudest = 0.0f32;
        for (n, side) in self.side.iter_mut().enumerate().take(sides) {
            let power = |k: usize| self.scale2 * if s.link { l[k].norm_sqr().max(r[k].norm_sqr()) } else if n == 0 { l[k].norm_sqr() } else { r[k].norm_sqr() };
            if s.smooth <= 0.0 {
                side.level.iter_mut().enumerate().for_each(|(k, v)| *v = power(k));
                continue;
            }
            let mut run = 0.0f64;
            for k in 0..bins {
                run += power(k) as f64;
                self.sum[k + 1] = run;
            }
            for k in 0..bins {
                let w = (k as f32 * wide + least).max(0.0);
                let (a, b) = ((k as f32 - w).max(0.0), (k as f32 + w + 1.0).min(bins as f32));
                let at = |x: f32| {
                    let i = (x as usize).min(bins - 1);
                    self.sum[i] + (self.sum[i + 1] - self.sum[i]) * (x - i as f32) as f64
                };
                let p = ((at(b) - at(a)) / (b - a) as f64).max(0.0) as f32;
                side.level[k] = p + (side.level[k] - p) * keep;
            }
        }
        // The loudest level between Low and High after the tilt.
        let to = ((s.high / self.bin_hz) as usize + 1).min(bins);
        let from = ((s.low / self.bin_hz).ceil() as usize).clamp(1, to.max(1));
        for side in self.side.iter().take(sides) {
            let (levels, rest) = side.level[from..to.max(from)].as_chunks::<8>();
            let (octaves, high) = self.octave[from..to.max(from)].as_chunks::<8>();
            let lift = |p: f32, octave: f32| p * fast_exp2(0.332_193 * s.tilt * octave);
            let mut top = [0.0f32; 8];
            for (p, o) in levels.iter().zip(octaves) {
                for i in 0..8 {
                    let v = lift(p[i], o[i]);
                    top[i] = if v > top[i] { v } else { top[i] };
                }
            }
            loudest = rest.iter().zip(high).map(|(p, o)| lift(*p, *o)).chain(top).fold(loudest, f32::max);
        }
        // Follows up in 5 ms and down over two seconds, so a pause does not open the gate.
        let t = if loudest > self.peak { 0.005 } else { 2.0 };
        self.peak += (loudest - self.peak) * (1.0 - (-self.hop_s / t).exp());
        self.reference = if s.follow { (10.0 * (self.peak + 1e-12).log10()).max(-80.0) } else { 0.0 };

        let line = self.reference + s.thresh;
        // From half a dB for each dB under the line, to 60.
        let slope = 0.5 * 120f32.powf(s.contrast);
        // The labelled time is when nine tenths of the way are done.
        let pole = |ms: f32| 1.0 - (-2.303 * self.hop_s / (ms * 0.001)).exp();
        let (up, down) = (pole(s.attack), pole(s.release));
        if self.limits != (s.low, s.high) {
            self.limits = (s.low, s.high);
            self.inside.iter_mut().enumerate().for_each(|(k, v)| *v = seam(k as f32 * self.bin_hz, s.low, s.high));
        }
        let (mut open, mut count) = (0u32, 0u32);
        let before = 1e-12 + energy(l) + energy(r);
        for (n, side) in self.side.iter_mut().enumerate().take(sides) {
            // Plain loops over slices, which the compiler turns into vector code.
            for ((g, p), octave) in side.gain.iter_mut().zip(&side.level).zip(&self.octave) {
                let level = fast_power_db(*p + 1e-14) + s.tilt * octave;
                let under = (line - level) * slope;
                let under = if under < 0.0 { 0.0 } else { under };
                let under = if under > s.range { s.range } else { under };
                let aim = fast_db_to_lin(-under);
                *g += (aim - *g) * if aim > *g { up } else { down };
            }
            // Outside Low and High nothing changes; the seam is a sixth of an octave.
            for ((apply, g), inside) in self.apply.iter_mut().zip(&side.gain).zip(&self.inside) {
                let kept = if s.quiet { 1.0 - *g } else { *g };
                *apply = 1.0 + inside * (kept - 1.0);
                count += (*inside > 0.5) as u32;
                open += ((*inside > 0.5) & (kept > 0.25)) as u32;
            }
            if s.link || n == 0 {
                l.iter_mut().zip(&self.apply).for_each(|(x, g)| *x *= *g);
            }
            if s.link || n == 1 {
                r.iter_mut().zip(&self.apply).for_each(|(x, g)| *x *= *g);
            }
        }
        let after = 1e-12 + energy(l) + energy(r);
        // The side that did not run keeps up, so that Link can be switched at any time.
        if s.link {
            let (a, b) = self.side.split_at_mut(1);
            b[0].gain.copy_from_slice(&a[0].gain);
            b[0].level.copy_from_slice(&a[0].level);
        }
        let ease = 1.0 - (-self.hop_s / 0.15).exp();
        self.open_share += (open as f32 / count.max(1) as f32 - self.open_share) * ease;
        let taken = if before > 1e-9 { (10.0 * (before / after).log10()) as f32 } else { 0.0 };
        self.taken_db += (taken.clamp(0.0, 80.0) - self.taken_db) * ease;

        if s.scramble > 0.0 {
            self.scramble(l, s);
            self.scramble(r, s);
        }
        self.picture(l, r, s);
    }

    /// Moves whole pieces of the spectrum. A shift by d bins turns the phase by d * hop / size of
    /// a circle more in each frame; with that added, a moved tone stays a steady tone.
    fn scramble(&mut self, x: &mut [Complex<f32>], s: &Settings) {
        self.copy.copy_from_slice(x);
        let turns = self.size / self.hop;
        for t in 0..TILES {
            let (a, b) = dice(s.round, t);
            if a >= s.scramble {
                continue;
            }
            let far = ((2.0 * b - 1.0) * s.reach * TILES_PER_OCT).round() as i64;
            let from = (t as i64 + if far == 0 { 1 } else { far }).clamp(0, TILES as i64 - 1) as usize;
            let (to, end) = (self.tiles[t], self.tiles[t + 1]);
            let (src, src_end) = (self.tiles[from], self.tiles[from + 1]);
            let shift = to as i64 - src as i64;
            let turn = (shift * self.frame as i64).rem_euclid(turns as i64) as f32 / turns as f32;
            let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
            let spin = Complex::new(cos, sin);
            for k in to..end {
                // Leave the gated bass in place. A high partial landing in one of the first
                // few bins can otherwise move most of its energy into a single rumbling note.
                let w = self.inside[k] * ((k as f32 * self.bin_hz - 100.0) / 100.0).clamp(0.0, 1.0);
                let i = src + (k - to);
                // What lies outside the limits stays there and is not carried in.
                let moved = if i < src_end { self.copy[i] * spin * self.inside[i] } else { Complex::new(0.0, 0.0) };
                x[k] = x[k] * (1.0 - w) + moved * w;
            }
        }
    }

    fn picture(&mut self, l: &[Complex<f32>], r: &[Complex<f32>], s: &Settings) {
        let last = l.len() - 1;
        for (k, row) in self.rows.iter_mut().enumerate() {
            let at = |k: f32| row_hz(k) / self.bin_hz;
            let mid = (at(k as f32 + 0.5).round() as usize).min(last);
            let (a, b) = ((at(k as f32).ceil() as usize).min(mid), (at(k as f32 + 1.0) as usize).clamp(mid, last));
            let (mut before, mut after) = (0.0f32, 0.0f32);
            for i in a..=b {
                before = before.max(self.side[0].level[i]).max(self.side[1].level[i]);
                after = after.max(l[i].norm_sqr().max(r[i].norm_sqr()) * self.scale2);
            }
            let tilt = s.tilt * self.octave[mid] - self.reference;
            let db = |p: f32| (10.0 * (p + 1e-14).log10() + tilt).max(-120.0);
            *row = (db(before), db(after));
        }
    }
}

/// 1 between the limits, falling to 0 over a sixth of an octave outside them.
fn seam(hz: f32, low: f32, high: f32) -> f32 {
    let lower = if low <= 20.5 { 1.0 } else { 1.0 - 8.7 * (low - hz) / low };
    let upper = if high >= 19_500.0 { 1.0 } else { 1.0 - 8.7 * (hz - high) / high };
    lower.min(upper).clamp(0.0, 1.0)
}
