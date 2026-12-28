//! Eight tables of twelve waves, computed when the plugin is loaded, and the ways to bend a wave
//! while it is read.

use ct_dsp::Complex;
use ct_dsp::util::{Rng, sin_turns};
use realfft::RealFftPlanner;
use std::sync::LazyLock;

pub const FRAMES: usize = 12;
/// Longest chunk at the voices' own rate.
pub const LONG: usize = 2 * ct_core::CHUNK;
const PARTIALS: usize = 1024;
/// Band-limited copies, half an octave apart.
const LEVELS: usize = 21;

struct Level {
    size: usize,
    /// All frames of one phase lie next to each other, so that a read touches few cache lines.
    data: Vec<f32>,
}
impl Level {
    /// One place, for drawing and for the start of a note.
    fn look(&self, p: f32, at: Place) -> f32 {
        let x = p * self.size as f32;
        let i = (x as usize).min(self.size - 1);
        let from = i * FRAMES + at.frame;
        let s = &self.data[from..from + 3 * FRAMES + 2];
        let mix = |k: usize| s[k] + at.t * (s[k + 1] - s[k]);
        ct_dsp::delay::hermite(mix(0), mix(FRAMES), mix(2 * FRAMES), mix(3 * FRAMES), x - i as f32)
    }
    /// The same for a chunk. The table is read first and the arithmetic done afterwards, so that
    /// only the reading goes one sample at a time.
    fn read(&self, at: &[f32], place: &Places, out: &mut [f32]) {
        let n = at.len();
        let (mut whole, mut part) = ([0i32; LONG], [0.0f32; LONG]);
        for ((p, w), t) in at.iter().zip(&mut whole).zip(&mut part) {
            let x = p * self.size as f32;
            *w = x as i32;
            *t = x - *w as f32;
        }
        let mut a = [[0.0f32; LONG]; 4];
        let mut b = [[0.0f32; LONG]; 4];
        for i in 0..n {
            let from = (whole[i] as usize).min(self.size - 1) * FRAMES + place.frame[i] as usize;
            let s = &self.data[from..from + 3 * FRAMES + 2];
            for k in 0..4 {
                (a[k][i], b[k][i]) = (s[k * FRAMES], s[k * FRAMES + 1]);
            }
        }
        let ([a0, a1, a2, a3], [b0, b1, b2, b3]) = (&a, &b);
        let (a0, a1, a2, a3) = (&a0[..n], &a1[..n], &a2[..n], &a3[..n]);
        let (b0, b1, b2, b3) = (&b0[..n], &b1[..n], &b2[..n], &b3[..n]);
        let (mix, part, out) = (&place.mix[..n], &part[..n], &mut out[..n]);
        for i in 0..n {
            let (m, t) = (mix[i], part[i]);
            let p = a0[i] + m * (b0[i] - a0[i]);
            let q = a1[i] + m * (b1[i] - a1[i]);
            let r = a2[i] + m * (b2[i] - a2[i]);
            let s = a3[i] + m * (b3[i] - a3[i]);
            // Cubic through four points (Hermite), as in ct-dsp.
            let (c, d, e) = (0.5 * (r - p), p - 2.5 * q + 2.0 * r - 0.5 * s, 0.5 * (s - p) + 1.5 * (q - r));
            out[i] = ((e * t + d) * t + c) * t + q;
        }
    }
}
pub struct Table {
    levels: Vec<Level>,
}
/// The brightest copy that suits a pitch; `inc`: turns per sample. Partials reach between 0.21 and
/// 0.3 of the sample rate, which leaves room for the drive behind them. At 96 kHz both ends lie
/// beyond hearing, so one read is enough; only a change of copy fades, because a warp may bring the
/// ends down to where they are heard.
pub fn copy(inc: f32) -> usize {
    let x = (2.0 * (inc * PARTIALS as f32 / 0.3).max(1e-6).log2()).max(0.0);
    (x.ceil() as usize).min(LEVELS - 1)
}
/// The copy a reader reads, and the one it comes from while it changes.
#[derive(Clone, Copy, Default)]
pub struct Copies {
    from: usize,
    to: usize,
    /// How far the change has come, and what each sample adds.
    fade: f32,
    step: f32,
}
impl Copies {
    pub fn only(to: usize) -> Self {
        Self { from: to, to, fade: 1.0, step: 0.0 }
    }
    /// What to read in the next `n` samples, if `want` suits best. A change takes `long` samples.
    pub fn next(&mut self, want: usize, n: usize, long: f32) -> Self {
        if self.fade >= 1.0 && want != self.to {
            *self = Self { from: self.to, to: want, fade: 0.0, step: 1.0 / long };
        }
        let now = *self;
        self.fade += self.step * n as f32;
        now
    }
}
/// Place between two frames.
#[derive(Clone, Copy)]
pub struct Place {
    frame: usize,
    t: f32,
}
impl Place {
    pub fn new(position: f32) -> Self {
        let x = position.clamp(0.0, 1.0) * (FRAMES - 1) as f32;
        let frame = (x as usize).min(FRAMES - 2);
        Self { frame, t: x - frame as f32 }
    }
}
/// Places for a chunk, worked out once for all readers.
pub struct Places {
    frame: [i32; LONG],
    mix: [f32; LONG],
}
impl Places {
    /// `n` places on the way from one position to another, both in 0..=1.
    pub fn new(from: f32, to: f32, n: usize) -> Self {
        let mut s = Self { frame: [0; LONG], mix: [0.0; LONG] };
        let most = (FRAMES - 1) as f32;
        let (from, step) = (from * most, (to - from) * most / n as f32);
        for (i, (f, m)) in s.frame[..n].iter_mut().zip(&mut s.mix).enumerate() {
            let x = (from + step * (i as i32 + 1) as f32).clamp(0.0, most);
            *f = (x as i32).min(FRAMES as i32 - 2);
            *m = x - *f as f32;
        }
        s
    }
}
impl Table {
    fn new(frames: &[Spectrum]) -> Self {
        let mut planner = RealFftPlanner::<f32>::new();
        let levels = (0..LEVELS)
            .map(|l| {
                let count = (PARTIALS as f32 * (-(l as f32) / 2.0).exp2()).round() as usize;
                let size = (count * 5).max((count * 32).min(2048)).next_power_of_two();
                let ifft = planner.plan_fft_inverse(size);
                let (mut bins, mut time) = (ifft.make_input_vec(), ifft.make_output_vec());
                let mut data = vec![0.0; (size + 3) * FRAMES];
                for (f, frame) in frames.iter().enumerate() {
                    bins.fill(Complex::new(0.0, 0.0));
                    for (h, c) in frame.iter().take(count).enumerate() {
                        bins[h + 1] = Complex::new(c.im * 0.5, -c.re * 0.5);
                    }
                    let _ = ifft.process(&mut bins, &mut time);
                    for i in 0..size + 3 {
                        data[i * FRAMES + f] = time[(i + size - 1) % size];
                    }
                }
                Level { size, data }
            })
            .collect();
        Self { levels }
    }
    /// Adds the wave at each of the phases `at`, times `loud`, to both sides.
    #[allow(clippy::too_many_arguments)]
    pub fn add(&self, copy: Copies, at: &[f32], loud: &[f32], place: &Places, pan: [f32; 2], l: &mut [f32], r: &mut [f32]) {
        let n = at.len();
        let mut wave = [0.0f32; LONG];
        self.levels[copy.to].read(at, place, &mut wave);
        if copy.fade < 1.0 {
            let mut old = [0.0f32; LONG];
            self.levels[copy.from].read(at, place, &mut old);
            for (i, (w, o)) in wave[..n].iter_mut().zip(&old).enumerate() {
                *w = o + (copy.fade + copy.step * i as f32).min(1.0) * (*w - o);
            }
        }
        for (((w, g), l), r) in wave[..n].iter().zip(loud).zip(l).zip(r) {
            let v = w * g;
            *l += v * pan[0];
            *r += v * pan[1];
        }
    }
    /// The full wave, for drawing.
    pub fn draw(&self, position: f32, p: f32) -> f32 {
        self.levels[2].look(p - p.floor(), Place::new(position))
    }
}

pub struct Bank {
    pub name: &'static str,
    pub table: Table,
}
pub const NAMES: &[&str] = &["Daybreak", "Reeds", "Throat", "Glass", "Stairs", "Metal", "Tide", "Moss"];
/// About 11 MB, shared by all instances.
pub static BANKS: LazyLock<Vec<Bank>> = LazyLock::new(|| (0..NAMES.len()).map(|k| Bank { name: NAMES[k], table: build(k) }).collect());

fn bump(x: f32, centre: f32, width: f32) -> f32 {
    let d = (x - centre) / width;
    (-0.5 * d * d).exp()
}
/// Amplitudes of the partials as sine and cosine parts.
type Spectrum = Vec<Complex<f32>>;
fn partials(f: impl Fn(f32) -> (f32, f32)) -> Spectrum {
    (1..=PARTIALS)
        .map(|h| {
            let (s, c) = f(h as f32);
            Complex::new(s, c)
        })
        .collect()
}
/// Spectrum of one drawn cycle.
fn drawn(f: impl Fn(f32) -> f32) -> Spectrum {
    const N: usize = 8192;
    let fft = RealFftPlanner::<f32>::new().plan_fft_forward(N);
    let mut x: Vec<f32> = (0..N).map(|i| f(i as f32 / N as f32)).collect();
    let mut bins = fft.make_output_vec();
    let _ = fft.process(&mut x, &mut bins);
    bins[1..=PARTIALS].iter().map(|c| Complex::new(-c.im, c.re) * (2.0 / N as f32)).collect()
}
fn build(bank: usize) -> Table {
    let mut rng = Rng::new(0x100);
    let wild: Vec<[f32; 4]> = (0..PARTIALS).map(|_| [rng.uniform(), rng.uniform(), rng.uniform(), rng.uniform()]).collect();
    let mut frames: Vec<Spectrum> = (0..FRAMES)
        .map(|k| {
            let t = k as f32 / (FRAMES - 1) as f32;
            match bank {
                // A filter opening on a saw, with a ripple travelling at its edge.
                0 => {
                    let edge = (0.2 + 8.6 * t).exp2();
                    partials(|h| {
                        let x = (h / edge).log2();
                        let g = 1.0 / (1.0 + (4.0 * x).exp2());
                        (g * (1.0 + 2.2 * bump(x, -0.1, 0.35) * (1.0 - t)) / h, 0.0)
                    })
                }
                // Pulse from square to a thin reed, centred so that the edges move apart evenly.
                1 => {
                    let d = 0.5 - 0.46 * t.powf(0.8);
                    partials(|h| (0.0, (std::f32::consts::PI * (h * d) % std::f32::consts::TAU).sin() / h * (1.0 / (1.0 + (h / 500.0).powi(2)))))
                }
                // Five vowels, as formants on a voice near 130 Hz.
                2 => {
                    const V: [[f32; 3]; 5] = [[700.0, 1150.0, 2600.0], [530.0, 1850.0, 2500.0], [290.0, 2250.0, 3000.0], [500.0, 900.0, 2500.0], [320.0, 700.0, 2300.0]];
                    let x = t * 3.999;
                    let (a, u) = (x as usize, x.fract());
                    let f: [f32; 3] = std::array::from_fn(|i| V[a][i] + u * (V[a + 1][i] - V[a][i]));
                    partials(|h| {
                        let hz = h * 130.0;
                        let peaks = bump(hz, f[0], 95.0) + 0.6 * bump(hz, f[1], 130.0) + 0.4 * bump(hz, f[2], 200.0);
                        ((peaks * 1.6 + 0.12) / h.powf(0.75) / (1.0 + (hz / 5200.0).powi(4)), 0.0)
                    })
                }
                // Few partials, far apart, handing over to each other.
                3 => {
                    const P: [f32; 14] = [1.0, 2.0, 3.0, 5.0, 7.0, 9.0, 12.0, 15.0, 19.0, 23.0, 29.0, 34.0, 41.0, 53.0];
                    partials(|h| {
                        let at = P.iter().position(|p| *p == h);
                        let g = at.map_or(0.0, |i| if i == 0 { 0.8 } else { 1.1 * bump(i as f32, 1.0 + 12.0 * t, 1.5) / (1.0 + 0.12 * i as f32) });
                        (g, 0.0)
                    })
                }
                // A sine on ever fewer stairs.
                4 => {
                    let n = 14.0 * (-3.6 * t).exp2() + 0.9;
                    drawn(|p| {
                        let s = (std::f32::consts::TAU * p).sin() * n;
                        // Rounded stairs, so that the change between two frames is not abrupt.
                        let i = s.floor();
                        let u = ((s - i - 0.5) * (2.0 + 14.0 * t)).clamp(-0.5, 0.5) + 0.5;
                        (i + u * u * (3.0 - 2.0 * u)) / n
                    })
                }
                // Phase modulation by a third partial, ever deeper.
                5 => drawn(|p| (std::f32::consts::TAU * p + 5.5 * t.powf(1.3) * (std::f32::consts::TAU * 3.0 * p).sin() + 1.2 * t * (std::f32::consts::TAU * 7.0 * p).sin()).sin()),
                // A saw with notches that drift down through it.
                6 => {
                    let d = 0.02 + 0.3 * (1.0 - t) * (1.0 - t);
                    partials(|h| {
                        let c = (std::f32::consts::PI * ((h * d) % 2.0)).cos();
                        ((0.06 + c * c) / h.powf(0.9) / (1.0 + (h / 300.0).powi(2)), 0.0)
                    })
                }
                // Partials that come and go, each in its own time.
                _ => partials(|h| {
                    let [phase, speed, shift, a] = wild[h as usize - 1];
                    let g = (0.5 + 0.5 * sin_turns((shift + t * (0.7 + 1.5 * speed)).fract())).powi(3);
                    let g = if h < 2.0 { 0.7 } else { g * (0.3 + a) } / h.powf(0.62) / (1.0 + (h / 90.0).powi(2));
                    (g * (phase - 0.5) * 2.0, g * (1.0 - (2.0 * phase - 1.0).powi(2)).max(0.0).sqrt())
                }),
            }
        })
        .collect();
    // Equal energy, a little less for the bright ones, which sound louder.
    for f in &mut frames {
        let power: f32 = f.iter().map(|c| c.norm_sqr()).sum();
        let bright: f32 = f.iter().enumerate().map(|(k, c)| c.norm_sqr() * ((k + 1) as f32).ln()).sum::<f32>() / power.max(1e-9);
        let g = 0.42 / (0.5 * power).sqrt().max(1e-6) / (1.0 + 0.16 * bright);
        f.iter_mut().for_each(|c| *c *= g);
    }
    Table::new(&frames)
}

pub const WARPS: &[&str] = &["Off", "Bend", "Sync", "Pinch", "Feedback", "Ripple", "Steps"];

/// Everything about a warp that does not change within a sample.
#[derive(Clone, Copy)]
pub struct Warp {
    pub kind: usize,
    a: f32,
    b: f32,
    /// Steepest reading speed, which decides how band-limited the copy must be.
    pub steep: f32,
}
impl Warp {
    /// `inc`: turns per sample; high notes get softer stairs.
    pub fn new(kind: usize, amount: f32, inc: f32) -> Self {
        let x = amount.clamp(0.0, 1.0);
        let (a, b, steep) = match kind {
            1 => {
                let m = 0.5 * (-3.2 * x).exp2();
                (m, 0.0, 0.5 / m)
            }
            2 => {
                let k = (3.0 * x).exp2();
                (k, 0.0, k)
            }
            3 => {
                let k = (3.0 * x).exp2();
                (k, 1.0 / squeeze(0.5 * k), k)
            }
            4 => (0.42 * x * x + 0.08 * x, 0.0, 1.0 + std::f32::consts::TAU * (0.42 * x * x + 0.08 * x)),
            5 => {
                let d = 0.16 * x;
                (d, 5.0, 1.0 + std::f32::consts::TAU * 5.0 * d)
            }
            6 => {
                // From 48 stairs to 3; below a tenth they fade in.
                let n = 48.0 * (-4.0 * x).exp2();
                let s = (1.0 + 4.0 * (x * 10.0).min(1.0)).min(0.3 / (n * inc)).max(1.0);
                (n, s, 1.5 * s)
            }
            _ => (0.0, 0.0, 1.0),
        };
        Self { kind: if x <= 0.0 { 0 } else { kind }, a, b, steep }
    }
    /// Where to read the wave for phase `p` in 0..1, and how loud.
    #[inline(always)]
    pub fn at(&self, p: f32) -> (f32, f32) {
        match self.kind {
            1 => (if p < self.a { p * 0.5 / self.a } else { 0.5 + (p - self.a) * 0.5 / (1.0 - self.a) }, 1.0),
            2 => {
                let w = p * self.a;
                // Closes shortly before the restart, so that the cut is not a click.
                let end = ((1.0 - p) * 12.0).min(1.0);
                (w - whole(w), 1.0 + (end * end * (3.0 - 2.0 * end) - 1.0) * (self.a - 1.0).min(1.0))
            }
            // Round corners, or they would alias.
            3 => ((0.5 + 0.5 * squeeze((p - 0.5) * self.a) * self.b).clamp(0.0, 0.999_999), 1.0),
            4 => (wrap(p + self.a * sine(p)), 1.0),
            5 => {
                let q = self.b * p;
                (wrap(p + self.a * sine(q - whole(q))), 1.0)
            }
            6 => {
                let x = p * self.a;
                let i = whole(x);
                let u = ((x - i - 0.5) * self.b).clamp(-0.5, 0.5) + 0.5;
                (wrap((i + u * u * (3.0 - 2.0 * u)) / self.a), 1.0)
            }
            _ => (p, 1.0),
        }
    }
    /// [`Warp::at`] for a chunk: phases become places to read, `loud` is filled in where it is not 1.
    pub fn bend(&self, at: &mut [f32], loud: &mut [f32]) {
        // The kind is settled once, so that each loop does only its own arithmetic.
        macro_rules! each {
            ($($kind:literal)*) => {
                match self.kind {
                    $($kind => {
                        let own = Self { kind: $kind, ..*self };
                        for (p, g) in at.iter_mut().zip(loud) {
                            (*p, *g) = own.at(*p);
                        }
                    })*
                    _ => {}
                }
            };
        }
        each!(1 2 3 4 5 6)
    }
    /// Adds one cycle of the bent wave to both sides, starting at `phase`: enough to tell its mean.
    pub fn sketch(&self, table: &Table, phase: f32, place: Place, pan: [f32; 2], out: &mut [[f32; 32]; 2]) {
        // A copy dark enough for 32 points.
        let dark = &table.levels[copy(0.02 * self.steep)];
        for i in 0..32 {
            let (p, g) = self.at(wrap(phase + (i as f32 + 0.5) / 32.0));
            let v = g * dark.look(p, place);
            out[0][i] += v * pan[0];
            out[1][i] += v * pan[1];
        }
    }
}
/// The part before the point, for numbers from 0 up. `floor` is a function call on older processors.
#[inline(always)]
fn whole(x: f32) -> f32 {
    x as i32 as f32
}
/// Sine of `p` turns, for `p` in 0..=1. The series is that of ct-dsp's `sin_turns`, but without
/// rounding, so that a loop over it can be worked four at a time.
#[inline(always)]
pub fn sine(p: f32) -> f32 {
    let t = 0.5 - p;
    let x = (0.25 - (t.abs() - 0.25).abs()) * std::f32::consts::TAU;
    let q = x * x;
    let y = x * (1.0 + q * (-1.0 / 6.0 + q * (1.0 / 120.0 + q * (-1.0 / 5040.0 + q * (1.0 / 362_880.0 - q * (1.0 / 39_916_800.0))))));
    y.copysign(t)
}
/// Straight through the middle, resting at -1 and 1 outside -0.5..0.5.
#[inline(always)]
fn squeeze(x: f32) -> f32 {
    let y = 2.0 * x;
    let q = y * y;
    y / (1.0 + q * q).sqrt().sqrt()
}
#[inline(always)]
fn wrap(p: f32) -> f32 {
    let f = p - whole(p);
    if f < 0.0 { f + 1.0 } else { f }
}
