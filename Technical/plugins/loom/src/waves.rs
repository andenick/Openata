//! Eight tables of twelve waves, computed when the plugin is loaded, and the ways to bend a wave
//! while it is read.

use ct_dsp::util::{Rng, sin_turns};
use ct_dsp::Complex;
use realfft::RealFftPlanner;
use std::sync::LazyLock;

pub const FRAMES: usize = 12;
const PARTIALS: usize = 1024;
/// Band-limited copies, half an octave apart.
const LEVELS: usize = 21;

struct Level {
    size: usize,
    /// All frames of one phase lie next to each other, so that a read touches few cache lines.
    data: Vec<f32>,
}
pub struct Table {
    levels: Vec<Level>,
}
/// Which copy suits a pitch, and how far to fade to the next darker one.
#[derive(Clone, Copy, Default)]
pub struct Choice {
    level: usize,
    fade: f32,
}
impl Choice {
    /// `inc`: turns per sample. Partials reach 0.3 of the sample rate at most, which leaves room
    /// for the drive behind them and still covers what can be heard at 96 kHz.
    pub fn new(inc: f32) -> Self {
        let x = (2.0 * (inc * PARTIALS as f32 / 0.3).max(1e-6).log2()).max(0.0);
        let level = (x.ceil() as usize).min(LEVELS - 1);
        let into = if x > 0.0 { 1.0 - (level as f32 - x) } else { 0.0 };
        Self { level, fade: if level + 1 < LEVELS { ((into - 0.5) * 2.0).clamp(0.0, 1.0) } else { 0.0 } }
    }
}
/// Place between two frames, worked out once per sample for all readers.
#[derive(Clone, Copy)]
pub struct Place {
    frame: usize,
    t: f32,
}
impl Place {
    #[inline]
    pub fn new(position: f32) -> Self {
        let x = position.clamp(0.0, 1.0) * (FRAMES - 1) as f32;
        let frame = (x as usize).min(FRAMES - 2);
        Self { frame, t: x - frame as f32 }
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
    #[inline]
    fn look(&self, level: usize, p: f32, at: Place) -> f32 {
        let l = &self.levels[level];
        let x = p * l.size as f32;
        let i = (x as usize).min(l.size - 1);
        let from = i * FRAMES + at.frame;
        let s = &l.data[from..from + 3 * FRAMES + 2];
        let mix = |k: usize| s[k] + at.t * (s[k + 1] - s[k]);
        ct_dsp::delay::hermite(mix(0), mix(FRAMES), mix(2 * FRAMES), mix(3 * FRAMES), x - i as f32)
    }
    /// The wave at phase `p` in 0..1.
    #[inline]
    pub fn read(&self, c: Choice, p: f32, at: Place) -> f32 {
        let a = self.look(c.level, p, at);
        if c.fade > 0.0 { a + c.fade * (self.look(c.level + 1, p, at) - a) } else { a }
    }
    /// The full wave, for drawing.
    pub fn draw(&self, position: f32, p: f32) -> f32 {
        self.look(2, p - p.floor(), Place::new(position))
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
    /// Where to read the wave for phase `p`, and how loud.
    #[inline]
    pub fn at(&self, p: f32) -> (f32, f32) {
        match self.kind {
            1 => (if p < self.a { p * 0.5 / self.a } else { 0.5 + (p - self.a) * 0.5 / (1.0 - self.a) }, 1.0),
            2 => {
                let w = p * self.a;
                // Closes shortly before the restart, so that the cut is not a click.
                let end = ((1.0 - p) * 12.0).min(1.0);
                (w - w.floor(), 1.0 + (end * end * (3.0 - 2.0 * end) - 1.0) * (self.a - 1.0).min(1.0))
            }
            // Round corners, or they would alias.
            3 => ((0.5 + 0.5 * squeeze((p - 0.5) * self.a) * self.b).clamp(0.0, 0.999_999), 1.0),
            4 => (wrap(p + self.a * sin_turns(p)), 1.0),
            5 => (wrap(p + self.a * sin_turns(wrap(self.b * p))), 1.0),
            6 => {
                let x = p * self.a;
                let i = x.floor();
                let u = ((x - i - 0.5) * self.b).clamp(-0.5, 0.5) + 0.5;
                (wrap((i + u * u * (3.0 - 2.0 * u)) / self.a), 1.0)
            }
            _ => (p, 1.0),
        }
    }
}
/// Straight through the middle, resting at -1 and 1 outside -0.5..0.5.
#[inline]
fn squeeze(x: f32) -> f32 {
    let y = 2.0 * x;
    let q = y * y;
    y / (1.0 + q * q).sqrt().sqrt()
}
#[inline]
fn wrap(p: f32) -> f32 {
    p - p.floor()
}
