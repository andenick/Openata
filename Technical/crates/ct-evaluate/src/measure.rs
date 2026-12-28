//! What a sound is, in numbers a musician could check, and how far two sounds lie apart in steps a
//! listener just notices. Loudness, pitch and spectra come from `ct-analysis` and `ct-dsp`; only
//! what those do not have is worked out here. Every function is proven on a signal with a known
//! answer in `tests/measures.rs`.

use crate::limits::*;
use ct_dsp::measure::spectrum;
use realfft::RealFftPlanner;
use std::cell::RefCell;
use std::f64::consts::{PI, TAU};

pub type Stereo = (Vec<f32>, Vec<f32>);

/// Bands of the mel picture, 40 Hz to 16 kHz.
pub const BANDS: usize = 32;
const LOW_HZ: f64 = 40.0;
const HIGH_HZ: f64 = 16_000.0;
/// Seconds between two readings of the level curve.
pub const LEVEL_HOP: f32 = 0.0025;
/// Level of silence in all results.
pub const SILENT: f32 = -120.0;

pub fn power_db(p: f64) -> f32 {
    (10.0 * p.max(1e-12).log10()) as f32
}
fn mean_square(x: &[f32]) -> f64 {
    x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64
}
pub fn median(v: &[f32]) -> f32 {
    let mut v: Vec<f32> = v.iter().copied().filter(|x| x.is_finite()).collect();
    v.sort_by(f32::total_cmp);
    match v.len() {
        0 => f32::NAN,
        n if n % 2 == 1 => v[n / 2],
        n => 0.5 * (v[n / 2 - 1] + v[n / 2]),
    }
}
/// A piece of a sound, in seconds.
pub fn cut(s: &Stereo, sr: f32, from: f32, to: f32) -> Stereo {
    let at = |t: f32| ((t * sr) as usize).min(s.0.len());
    let r = at(from)..at(to).max(at(from));
    (s.0[r.clone()].to_vec(), s.1[r].to_vec())
}

// ---------------------------------------------------------------------------------------------
// The profile of a sound

/// Where the first note is held and where the sound is left to die away, in seconds. An empty
/// `held` says that there is no single note, so attack, decay, pitch and vibrato are not read.
#[derive(Clone, Copy, Debug)]
pub struct Marks {
    pub held: (f32, f32),
    pub tail: (f32, f32),
}

#[derive(Clone, Debug)]
pub struct Profile {
    /// Loudness, [`SILENT`] if there is none.
    pub lufs: f32,
    /// True peak.
    pub peak_db: f32,
    /// Centre of the spectrum, octaves above 1 Hz.
    pub bright: Option<f32>,
    /// Hz, of the held note.
    pub pitch: Option<f32>,
    /// Time from 20 dB to 3 dB under the loudest moment of the held note. The last 3 dB are left
    /// out, because voices that beat reach their loudest moment at any time.
    pub attack_ms: Option<f32>,
    /// Seconds to fall by 60 dB, from the slope while held. 60 means "does not fall".
    pub decay_s: Option<f32>,
    /// The same after letting go.
    pub release_s: Option<f32>,
    /// Mean level after letting go, in dB.
    pub left_db: f32,
    /// Mean level of the first tenth of a second, in dB.
    pub early_db: f32,
    /// Seconds in which decay and release could be heard.
    pub heard_s: (f32, f32),
    /// Share of the sides, 0 for mono, 0.5 for unrelated channels.
    pub width: f32,
    /// How much the level wobbles, in dB rms, from 2 to 4, 8, 16 and 40 Hz.
    pub sway: [f32; 4],
    /// The same for the balance of left and right: how much the sound swings from side to side.
    pub swing: [f32; 4],
    /// Left against right over time, see [`balance_curve`].
    balance: Vec<f32>,
    /// How much the pitch of the held note wobbles, in cents rms.
    pub vibrato: Option<f32>,
    /// Level every [`LEVEL_HOP`], in dB.
    pub level: Vec<f32>,
    /// Power per band, two frames (43 ms) at a time.
    pub mel: Vec<[f32; BANDS]>,
}

/// Difference of two profiles, each part in audible steps.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Steps {
    pub level: f32,
    /// Positive is brighter; see [`Steps::size`] for the plain amount.
    pub bright: f32,
    pub pitch: f32,
    pub attack: f32,
    pub decay: f32,
    pub release: f32,
    pub width: f32,
    pub timbre: f32,
    /// Tremolo, swinging from side to side, and vibrato.
    pub sway: f32,
    /// One overtone, noise or click that comes or goes for a moment.
    pub detail: f32,
}
impl Steps {
    fn parts(&self) -> [(&'static str, f32); 10] {
        [
            ("level", self.level.abs()),
            ("brightness", self.bright.abs()),
            // Two notes a half tone apart are as different as two notes can be.
            ("pitch", self.pitch.abs().min(100.0 / STEP_PITCH_CENTS)),
            ("attack", self.attack.abs()),
            ("decay", self.decay.abs()),
            ("release", self.release.abs()),
            ("width", self.width.abs()),
            ("timbre", self.timbre.abs()),
            ("wobble", self.sway.abs()),
            ("one band", self.detail.abs()),
        ]
    }
    /// The largest part, so that one strong change is not hidden by seven that stay.
    pub fn size(&self) -> f32 {
        self.parts().iter().fold(0.0, |a, b| a.max(b.1))
    }
    /// The same at equal loudness.
    pub fn colour(&self) -> f32 {
        self.parts()[1..].iter().fold(0.0, |a, b| a.max(b.1))
    }
    pub fn largest(&self) -> &'static str {
        self.parts().iter().fold(("nothing", 0.0), |a, b| if b.1 > a.1 { *b } else { a }).0
    }
    /// What is left once the sound's own variation from one start to the next is taken off.
    pub fn beyond(&self, own: &Steps) -> Steps {
        let f = |a: f32, b: f32| (a.abs() - b.abs()).max(0.0).copysign(a);
        Steps {
            level: f(self.level, own.level),
            bright: f(self.bright, own.bright),
            pitch: f(self.pitch, own.pitch),
            attack: f(self.attack, own.attack),
            decay: f(self.decay, own.decay),
            release: f(self.release, own.release),
            width: f(self.width, own.width),
            timbre: f(self.timbre, own.timbre),
            sway: f(self.sway, own.sway),
            detail: f(self.detail, own.detail),
        }
    }
    pub fn times(&self, k: f32) -> Steps {
        Steps {
            level: k * self.level,
            bright: k * self.bright,
            pitch: k * self.pitch,
            attack: k * self.attack,
            decay: k * self.decay,
            release: k * self.release,
            width: k * self.width,
            timbre: k * self.timbre,
            sway: k * self.sway,
            detail: k * self.detail,
        }
    }
    pub fn max(&self, o: &Steps) -> Steps {
        let f = |a: f32, b: f32| if a.abs() >= b.abs() { a } else { b };
        Steps {
            level: f(self.level, o.level),
            bright: f(self.bright, o.bright),
            pitch: f(self.pitch, o.pitch),
            attack: f(self.attack, o.attack),
            decay: f(self.decay, o.decay),
            release: f(self.release, o.release),
            width: f(self.width, o.width),
            timbre: f(self.timbre, o.timbre),
            sway: f(self.sway, o.sway),
            detail: f(self.detail, o.detail),
        }
    }
}

thread_local! { static PLANNER: RefCell<RealFftPlanner<f32>> = RefCell::new(RealFftPlanner::new()); }

struct Bands {
    n: usize,
    hop: usize,
    window: Vec<f32>,
    /// Weight of each bin in the two bands it lies between: (lower band + 1, share of the upper).
    bin: Vec<(usize, f32)>,
    log_hz: Vec<f32>,
    scale: f64,
}
impl Bands {
    fn new(sr: f32) -> Self {
        let n = ((sr as f64 * 0.0427) as usize).next_power_of_two();
        // 0.0427 s is 2049.6 samples at 48 kHz, which would round up to 4096.
        let n = if n as f64 > sr as f64 * 0.06 { n / 2 } else { n };
        let window: Vec<f32> = (0..n).map(|i| (0.5 - 0.5 * (TAU * i as f64 / n as f64).cos()) as f32).collect();
        let mel = |f: f64| 2595.0 * (1.0 + f / 700.0).log10();
        let (lo, hi) = (mel(LOW_HZ), mel(HIGH_HZ));
        let step = (hi - lo) / (BANDS + 1) as f64;
        let hz = |i: usize| i as f64 * sr as f64 / n as f64;
        let bin = (0..n / 2 + 1)
            .map(|i| {
                let x = (mel(hz(i)) - lo) / step;
                if x <= 0.0 || x >= (BANDS + 1) as f64 { (usize::MAX, 0.0) } else { (x as usize, x.fract() as f32) }
            })
            .collect();
        let energy: f64 = window.iter().map(|w| (*w as f64).powi(2)).sum();
        Self {
            n,
            hop: (sr as f64 * 0.021_333) as usize,
            window,
            bin,
            log_hz: (0..n / 2 + 1).map(|i| hz(i).max(1.0).log2() as f32).collect(),
            scale: 2.0 / (n as f64 * energy),
        }
    }
    /// Band powers, power and centre of the spectrum of every frame.
    fn run(&self, l: &[f32], r: &[f32]) -> Vec<([f32; BANDS], f64, Option<f32>)> {
        let fft = PLANNER.with(|p| p.borrow_mut().plan_fft_forward(self.n));
        let mut buf = fft.make_input_vec();
        let mut spec = fft.make_output_vec();
        let mut power = vec![0.0f32; self.n / 2 + 1];
        let mut out = vec![];
        let mut at = 0;
        while at < l.len() {
            power.fill(0.0);
            let same = l.get(at..).zip(r.get(at..)).is_some_and(|(a, b)| a[..a.len().min(self.n)] == b[..b.len().min(self.n)]);
            for x in &[l, r][..if same { 1 } else { 2 }] {
                for (i, (b, w)) in buf.iter_mut().zip(&self.window).enumerate() {
                    *b = x.get(at + i).copied().unwrap_or(0.0) * w;
                }
                fft.process(&mut buf, &mut spec).expect("buffer lengths come from the planner");
                let g = if same { 1.0 } else { 0.5 };
                for (p, c) in power.iter_mut().zip(&spec) {
                    *p += g * c.norm_sqr();
                }
            }
            let top = power.iter().fold(0.0f32, |a, b| a.max(*b)) * 1e-6;
            let (mut bands, mut all, mut num, mut den) = ([0.0f32; BANDS], 0.0f64, 0.0f64, 0.0f64);
            for ((p, (b, up)), lh) in power.iter().zip(&self.bin).zip(&self.log_hz) {
                if *b == usize::MAX {
                    continue;
                }
                all += *p as f64;
                if *b >= 1 {
                    bands[*b - 1] += p * (1.0 - up);
                }
                if *b < BANDS {
                    bands[*b] += p * up;
                }
                if *p > top {
                    let m = p.sqrt() as f64;
                    num += m * (*lh as f64).exp2();
                    den += m;
                }
            }
            for b in &mut bands {
                *b = (*b as f64 * self.scale) as f32;
            }
            out.push((bands, all * self.scale, (den > 0.0).then(|| (num / den).log2() as f32)));
            at += self.hop;
        }
        out
    }
}

/// RMS over 12.5 ms, every 2.5 ms, in dB.
pub fn level_curve(l: &[f32], r: &[f32], sr: f32) -> Vec<f32> {
    let hop = (LEVEL_HOP * sr) as usize;
    let parts: Vec<f64> = l.chunks(hop).zip(r.chunks(hop)).map(|(a, b)| 0.5 * (mean_square(a) + mean_square(b))).collect();
    (0..parts.len())
        .map(|i| {
            let w = &parts[i.saturating_sub(2)..(i + 3).min(parts.len())];
            power_db(w.iter().sum::<f64>() / w.len() as f64)
        })
        .collect()
}

/// Mean power of a piece of a level curve, in dB.
fn mean_level(t: &[f32]) -> f32 {
    power_db(t.iter().map(|v| 10f64.powf(*v as f64 / 10.0)).sum::<f64>() / t.len().max(1) as f64)
}

/// How much louder the left is than the right, in dB, over the same pieces. From 12 dB on a sound
/// sits wholly on one side. What lies 40 dB under the loudest piece counts as neither.
fn balance_curve(l: &[f32], r: &[f32], sr: f32) -> Vec<f32> {
    let (a, b) = (level_curve(l, l, sr), level_curve(r, r, sr));
    let power = |v: f32| 10f64.powf(v as f64 / 10.0);
    let least = 1e-4 * a.iter().chain(&b).copied().fold(0.0, |m: f64, v| m.max(power(v)));
    a.iter().zip(&b).map(|(a, b)| (power_db(power(*a) + least) - power_db(power(*b) + least)).clamp(-12.0, 12.0)).collect()
}

/// Seconds to fall by 60 dB, from a straight line through the first 30 dB of a level curve. That is
/// the part one hears; further down a room or the tail of an echo takes over. Stops at -100 dBFS. Anything slower than 60 s counts as 60: it does not fall.
fn fall(level: &[f32], hop_s: f32) -> Option<f32> {
    let top = level.iter().copied().fold(SILENT, f32::max);
    if top < -80.0 {
        return None;
    }
    let from = level.iter().position(|v| *v >= top - 0.5)?;
    let floor = (top - 30.0).max(-100.0);
    let to = level[from..].iter().position(|v| *v < floor).map_or(level.len(), |k| from + k);
    let part = &level[from..to];
    if (part.len() as f32) * hop_s < 0.02 {
        return Some(0.02);
    }
    let n = part.len() as f64;
    let (mx, my) = ((n - 1.0) / 2.0, part.iter().map(|v| *v as f64).sum::<f64>() / n);
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for (i, v) in part.iter().enumerate() {
        sxy += (i as f64 - mx) * (*v as f64 - my);
        sxx += (i as f64 - mx).powi(2);
    }
    let per_second = sxy / sxx / hop_s as f64;
    Some(if per_second > -1.0 { 60.0 } else { (-60.0 / per_second).clamp(0.02, 60.0) as f32 })
}

fn rise_ms(level: &[f32]) -> Option<f32> {
    let top = level.iter().copied().fold(SILENT, f32::max);
    if top < -80.0 {
        return None;
    }
    let at = |db: f32| {
        let k = level.iter().position(|v| *v >= top + db)?;
        // Between two readings, so that a slow change does not move in jumps of 2.5 ms.
        let (a, b) = (level[k.max(1) - 1], level[k.max(1)]);
        Some(if k == 0 || b <= a { k as f32 } else { k as f32 - 1.0 + ((top + db - a) / (b - a)).clamp(0.0, 1.0) })
    };
    Some((at(-3.0)? - at(-20.0)?).max(0.0) * LEVEL_HOP * 1000.0)
}

/// Wobble of a level curve in four bands.
fn sway(level: &[f32], lowest: f32) -> [f32; 4] {
    let n = level.len();
    if n < 80 {
        return [0.0; 4];
    }
    let y: Vec<f32> = level.iter().map(|v| v.max(lowest)).collect();
    let mean = y.iter().sum::<f32>() / n as f32;
    let mut p = RealFftPlanner::<f32>::new();
    let fft = p.plan_fft_forward(n);
    let (mut buf, mut spec) = (fft.make_input_vec(), fft.make_output_vec());
    let mut energy = 0.0;
    for (i, (b, v)) in buf.iter_mut().zip(&y).enumerate() {
        let w = (0.5 - 0.5 * (TAU * i as f64 / n as f64).cos()) as f32;
        energy += w * w;
        *b = (v - mean) * w;
    }
    fft.process(&mut buf, &mut spec).expect("buffer lengths come from the planner");
    let hz = 1.0 / (n as f32 * LEVEL_HOP);
    [(2.0, 4.0), (4.0, 8.0), (8.0, 16.0), (16.0, 40.0)].map(|(a, b)| {
        let sum: f32 = spec.iter().enumerate().filter(|(k, _)| (a..b).contains(&(*k as f32 * hz))).map(|(_, c)| c.norm_sqr()).sum();
        (2.0 * sum / n as f32 / energy).sqrt()
    })
}
/// Wobble of the pitch `f` in cents rms, slow drift and the first tenth of a second left out.
///
/// The tone is mixed down to zero and averaged over two of its periods, twice, which removes all
/// its other harmonics exactly.
fn vibrato(x: &[f32], f: f32, sr: f32, held: (f32, f32)) -> Option<f32> {
    let i = |t: f32| ((t * sr) as usize).min(x.len());
    let x = &x[i(held.0 + 0.1)..i(held.1).max(i(held.0 + 0.1))];
    let m = (2.0 * sr / f).round() as usize;
    if x.len() < 4 * m + 4_800 || m < 4 {
        return None;
    }
    let w = TAU * f as f64 / sr as f64;
    let mut z: Vec<(f64, f64)> = x.iter().enumerate().map(|(i, v)| (*v as f64 * (w * i as f64).cos(), -*v as f64 * (w * i as f64).sin())).collect();
    for _ in 0..2 {
        let old = z.clone();
        let (mut a, mut b) = (0.0, 0.0);
        for i in 0..z.len() {
            (a, b) = (a + old[i].0, b + old[i].1);
            if i >= m {
                (a, b) = (a - old[i - m].0, b - old[i - m].1);
            }
            z[i] = (a, b);
        }
    }
    let hop = (0.005 * sr) as usize;
    let at: Vec<(f64, f64)> = z.iter().skip(2 * m).step_by(hop).copied().collect();
    let size = |p: &(f64, f64)| p.0.hypot(p.1);
    let top = at.iter().map(size).fold(0.0, f64::max);
    let cents: Vec<f32> = at
        .windows(2)
        // Where the tone has faded, its phase means nothing.
        .filter(|p| size(&p[0]) > 0.05 * top && size(&p[1]) > 0.05 * top)
        .map(|p| {
            let mut d = p[1].1.atan2(p[1].0) - p[0].1.atan2(p[0].0);
            d -= (d / TAU).round() * TAU;
            (1200.0 * (1.0 + d / (hop as f64 * w)).max(1e-3).log2()) as f32
        })
        .collect();
    if cents.len() < 20 {
        return None;
    }
    let mid = median(&cents);
    // One wild reading where two voices cancel is no vibrato: half a semitone is the most.
    Some((cents.iter().map(|c| (c - mid).clamp(-50.0, 50.0).powi(2)).sum::<f32>() / cents.len() as f32).sqrt())
}

/// One pitch of a sound, or none, to a fraction of a cent for a steady one.
pub fn pitch(s: &Stereo, sr: f32) -> Option<f32> {
    let p = ct_analysis::analyse(&s.0, &s.1, sr).pitch?.hz as f32;
    // The louder channel, because a sum could cancel.
    let x = if mean_square(&s.0) >= mean_square(&s.1) { &s.0 } else { &s.1 };
    let n = x.len() & !1;
    if n < 4096 {
        return Some(p);
    }
    let fine = ct_dsp::measure::partial_hz(&x[..n], p, 0.7, sr);
    Some(if fine.is_finite() && (fine / p).log2().abs() < 0.06 { fine } else { p })
}

impl Profile {
    pub fn of(s: &Stereo, sr: f32, m: Marks) -> Self {
        let n = s.0.len().min(s.1.len());
        let (l, r) = (&s.0[..n], &s.1[..n]);
        let lv = ct_analysis::level_while(l, r, sr, &|| true).unwrap_or_default();
        let level = level_curve(l, r, sr);
        let balance = balance_curve(l, r, sr);
        let part = |(a, b): (f32, f32)| {
            let i = |t: f32| ((t / LEVEL_HOP) as usize).min(level.len());
            &level[i(a)..i(b).max(i(a))]
        };
        let frames = Bands::new(sr).run(l, r);
        let top = frames.iter().map(|f| f.1).fold(0.0, f64::max);
        let (mut num, mut den) = (0.0, 0.0);
        for (_, p, c) in &frames {
            if let Some(c) = c.filter(|_| *p > top * 1e-4) {
                num += *p * c as f64;
                den += *p;
            }
        }
        let mel = frames
            .chunks(2)
            .map(|f| std::array::from_fn(|b| f.iter().map(|x| x.0[b]).sum::<f32>() / f.len() as f32))
            .collect();
        let (mut mid, mut side) = (0.0f64, 0.0f64);
        for (a, b) in l.iter().zip(r) {
            mid += (0.5 * (a + b) as f64).powi(2);
            side += (0.5 * (a - b) as f64).powi(2);
        }
        let (mid, side) = (mid.sqrt(), side.sqrt());
        // The first tenth of a held note is still settling.
        let (a, b) = m.held;
        let steady = (a + 0.3 * (b - a), b);
        let held_pitch = if top > 1e-9 && b > a { pitch(&cut(s, sr, steady.0, steady.1), sr) } else { None };
        let mid_heavy = mean_square(l) >= mean_square(r);
        Self {
            lufs: lv.integrated_lufs.map_or(SILENT, |v| (v as f32).max(SILENT)),
            peak_db: lv.true_peak_dbtp.map_or(SILENT, |v| v as f32),
            bright: (den > 1e-12).then(|| (num / den) as f32),
            pitch: held_pitch,
            attack_ms: rise_ms(part(m.held)),
            decay_s: fall(part(m.held), LEVEL_HOP),
            release_s: fall(part(m.tail), LEVEL_HOP),
            left_db: mean_level(part(m.tail)),
            early_db: mean_level(part((m.held.0, m.held.1.min(m.held.0 + 0.1)))),
            heard_s: (b - a, m.tail.1 - m.tail.0),
            width: (side / (mid + side).max(1e-9)) as f32,
            sway: sway(&level, level.iter().copied().fold(SILENT, f32::max) - 40.0),
            swing: sway(&balance, -12.0),
            balance,
            vibrato: held_pitch.and_then(|f| vibrato(if mid_heavy { &s.0 } else { &s.1 }, f, sr, m.held)),
            level,
            mel,
        }
    }
    pub fn is_silent(&self) -> bool {
        self.lufs < -70.0
    }
    /// From `self` to `o`.
    pub fn steps_to(&self, o: &Profile) -> Steps {
        if self.is_silent() || o.is_silent() {
            // Next to silence only the level means anything.
            let level = if self.is_silent() && o.is_silent() { 0.0 } else { (o.lufs.max(-70.0) - self.lufs.max(-70.0)) / STEP_LEVEL_LU };
            return Steps { level, ..Default::default() };
        }
        // Two slow decays may differ by half and still be alike as long as they last: no more steps
        // than dB between them where they end or have faded by 30 dB.
        let fading = |a: Option<f32>, b: Option<f32>, heard: f32| {
            a.zip(b).map_or(0.0, |(a, b)| {
                let apart = 60.0 * heard.min(0.5 * a.max(b)) * (1.0 / a - 1.0 / b).abs();
                let v = (b / a).log2() / STEP_DECAY_OCT;
                v.abs().min(apart / STEP_LEVEL_LU).copysign(v)
            })
        };
        let bright = self.bright.zip(o.bright).map_or(0.0, |(a, b)| b - a);
        // When a second harmonic grows past the first, the pitch is read an octave higher although
        // the note stays. A real octave takes the brightness along.
        let mut pitch = self.pitch.zip(o.pitch).map_or(0.0, |(a, b)| (b / a).log2());
        let whole = pitch.round();
        if whole != 0.0 && (pitch - whole).abs() < 0.05 && bright / whole < 0.5 {
            pitch -= whole;
        }
        Steps {
            level: (o.lufs - self.lufs) / STEP_LEVEL_LU,
            bright: bright / STEP_BRIGHT_OCT,
            pitch: pitch * 1200.0 / STEP_PITCH_CENTS,
            // How many steps of a quarter and 5 ms lead from one to the other.
            attack: self.attack_ms.zip(o.attack_ms).map_or(0.0, |(a, b)| ((STEP_ATTACK_SHARE * b + STEP_ATTACK_MS) / (STEP_ATTACK_SHARE * a + STEP_ATTACK_MS)).ln() / STEP_ATTACK_SHARE),
            decay: fading(self.decay_s, o.decay_s, self.heard_s.0.min(o.heard_s.0)),
            release: fading(self.release_s, o.release_s, self.heard_s.1.min(o.heard_s.1)),
            width: (o.width - self.width) / STEP_WIDTH,
            timbre: mel_distance(self, o) / STEP_TIMBRE_DB,
            detail: largest_band(self, o),
            sway: {
                let far = |a: f32, b: f32, least: f32| (b - a) / (least + STEP_SWAY_SHARE * a.min(b));
                let level = self.sway.iter().zip(&o.sway).map(|(a, b)| far(*a, *b, STEP_SWAY_DB));
                let swing = self.swing.iter().zip(&o.swing).map(|(a, b)| far(*a, *b, STEP_PAN_DB));
                let v = level.chain(swing).chain(self.vibrato.zip(o.vibrato).map(|(a, b)| far(a, b, STEP_VIBRATO_CENTS))).fold(0.0, |m: f32, v| if v.abs() > m.abs() { v } else { m });
                v.abs().max(flow(self, o)).copysign(v)
            },
        }
    }
}

/// How differently two sounds swell and swing at the same moments, in steps, at equal loudness.
///
/// Drums hide a tremolo from [`sway`], because they wobble a lot themselves. Moment against moment
/// it shows. What changes more slowly than over 0.4 s is left to attack, decay and release.
fn flow(a: &Profile, b: &Profile) -> f32 {
    let n = a.level.len().min(b.level.len());
    let half = (0.2 / LEVEL_HOP) as usize;
    if n < 2 * half {
        return 0.0;
    }
    let at = |p: &Profile, i: usize| p.level[i] - p.lufs;
    let top = (0..n).fold(f32::MIN, |m, i| m.max(at(a, i)).max(at(b, i)));
    let loud: Vec<bool> = (0..n).map(|i| at(a, i).max(at(b, i)) > top - 20.0).collect();
    let mean = |d: Vec<f32>| -> f32 {
        let mut sums = vec![0.0f32];
        d.iter().for_each(|v| sums.push(sums[sums.len() - 1] + v));
        let quick = |i: usize| {
            let (x, y) = (i.saturating_sub(half), (i + half + 1).min(n));
            (d[i] - (sums[y] - sums[x]) / (y - x) as f32).abs()
        };
        let (sum, count) = (0..n).filter(|i| loud[*i]).fold((0.0, 0), |(s, c), i| (s + quick(i), c + 1));
        sum / count.max(1) as f32
    };
    let level = mean((0..n).map(|i| (at(b, i).max(top - 30.0) - at(a, i).max(top - 30.0)).clamp(-12.0, 12.0)).collect());
    let side = mean((0..n).map(|i| if loud[i] { b.balance[i] - a.balance[i] } else { 0.0 }).collect());
    (level / STEP_SWAY_DB).max(side / STEP_PAN_DB)
}

/// Mean difference in dB between two mel pictures at equal loudness. Whatever lies 50 dB under the
/// loudest cell counts as silence, and cells silent in both are left out.
///
/// Slow differences in level, over a fifth of a second and more, are taken off first: attack, decay
/// and release already count them, and without this a decay 15 % longer, which nobody hears, would
/// read as a change of timbre.
pub fn mel_distance(a: &Profile, b: &Profile) -> f32 {
    const DEEP: f32 = 50.0;
    let cells = |p: &Profile| -> Vec<[f32; BANDS]> { p.mel.iter().map(|f| f.map(|v| power_db(v as f64) - p.lufs)).collect() };
    let (mut x, y) = (cells(a), cells(b));
    let floor = x.iter().chain(&y).flatten().copied().fold(f32::MIN, f32::max) - DEEP;
    let level = |f: &[f32; BANDS]| power_db(f.iter().map(|v| 10f64.powf(*v as f64 / 10.0)).sum()).max(floor);
    let n = x.len().min(y.len());
    let gap: Vec<f32> = (0..n).map(|i| level(&y[i]) - level(&x[i])).collect();
    for (i, f) in x.iter_mut().enumerate().take(n) {
        let w = &gap[i.saturating_sub(2)..(i + 3).min(n)];
        let slow = w.iter().sum::<f32>() / w.len() as f32;
        f.iter_mut().for_each(|v| *v += slow);
    }
    let (mut sum, mut count) = (0.0f32, 0);
    for (p, q) in x.iter().flatten().zip(y.iter().flatten()) {
        if *p > floor || *q > floor {
            sum += (p.max(floor) - q.max(floor)).abs();
            count += 1;
        }
    }
    sum / count.max(1) as f32
}

/// The largest difference that one band shows for a moment, in steps. The mean over all bands says
/// next to nothing about one overtone that comes or goes, or about the click of a key, although
/// both are easy to hear.
///
/// Each piece is compared at equal level. Loud bands hide others: 15 dB under themselves, 8 dB
/// deeper per band above them and 20 dB below them, a plain form of the usual masking curves, and
/// nothing deeper than 50 dB under the loudest counts.
pub fn largest_band(a: &Profile, b: &Profile) -> f32 {
    let n = a.mel.len().min(b.mel.len());
    let mut worst = 0.0f32;
    for (long, step) in [(5usize, STEP_BAND_DB), (1, STEP_BAND_SHORT_DB)] {
        let piece = |p: &Profile, i: usize| -> [f32; BANDS] { std::array::from_fn(|k| p.mel[i..i + long].iter().map(|f| f[k]).sum()) };
        let sum = |f: &[f32; BANDS]| f.iter().sum::<f32>();
        let pieces: Vec<_> = (0..(n + 1).saturating_sub(long)).step_by(long.div_ceil(2)).map(|i| (piece(a, i), piece(b, i))).collect();
        let top = pieces.iter().map(|p| (sum(&p.0), sum(&p.1))).fold((0.0f32, 0.0f32), |m, s| (m.0.max(s.0), m.1.max(s.1)));
        for (x, y) in &pieces {
            let (p, q) = (sum(x), sum(y));
            // Next to silence there is nothing to compare; attack, decay and release judge that.
            if p <= top.0 * 1e-3 || q <= top.1 * 1e-3 {
                continue;
            }
            let (x, y) = (x.map(|v| power_db((v / p) as f64)), y.map(|v| power_db((v / q) as f64)));
            let mut floor: [f32; BANDS] = std::array::from_fn(|k| x[k].max(y[k]));
            let loudest = floor.iter().copied().fold(SILENT, f32::max);
            for k in 1..BANDS {
                floor[k] = floor[k].max(floor[k - 1] - 8.0);
            }
            for k in (1..BANDS).rev() {
                floor[k - 1] = floor[k - 1].max(floor[k] - 20.0);
            }
            for k in 0..BANDS {
                let f = (floor[k] - 15.0).max(loudest - 50.0);
                worst = worst.max((x[k].max(f) - y[k].max(f)).abs() / step);
            }
        }
    }
    worst
}

// ---------------------------------------------------------------------------------------------
// Clicks

/// Eighth-order Butterworth high-pass.
fn high_pass(x: &[f32], hz: f64, sr: f32) -> Vec<f32> {
    let w = TAU * hz / sr as f64;
    let (sn, cs) = w.sin_cos();
    let mut y: Vec<f64> = x.iter().map(|v| *v as f64).collect();
    for k in 0..4 {
        let q = 1.0 / (2.0 * (PI * (2 * k + 1) as f64 / 16.0).cos());
        let al = sn / (2.0 * q);
        let a0 = 1.0 + al;
        let (b0, b1) = ((1.0 + cs) / 2.0 / a0, -(1.0 + cs) / a0);
        let (a1, a2) = (-2.0 * cs / a0, (1.0 - al) / a0);
        let (mut s1, mut s2) = (0.0, 0.0);
        for v in &mut y {
            let o = b0 * *v + s1;
            s1 = b1 * *v - a1 * o + s2;
            s2 = b0 * *v - a2 * o;
            *v = o;
        }
    }
    y.into_iter().map(|v| v as f32).collect()
}

/// Everything above 6 kHz, as RMS over each millisecond, read four times per millisecond.
pub struct Splash {
    ms: Vec<f32>,
    /// Peak of the whole sound.
    peak: f32,
    sr: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Click {
    /// dB against the peak of the sound.
    pub db: f32,
    /// The sound itself is as bright as this, so a click below that cannot be told apart. `db` is
    /// then the level of the sound, not of a click.
    pub masked: bool,
}
impl Splash {
    pub fn of(s: &Stereo, sr: f32) -> Self {
        let q = (sr / 4000.0) as usize;
        let one = |x: &[f32]| -> Vec<f64> { high_pass(x, 6000.0, sr).chunks(q).map(mean_square).collect() };
        let (a, b) = (one(&s.0), one(&s.1));
        let both: Vec<f64> = a.iter().zip(&b).map(|(x, y)| x.max(*y)).collect();
        let ms = both.windows(4).map(|w| (w.iter().sum::<f64>() / 4.0).sqrt() as f32).collect();
        let top = |x: &[f32]| x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        Self { ms, peak: top(&s.0).max(top(&s.1)), sr }
    }
    /// Loudest millisecond between two samples.
    pub fn top(&self, from: usize, to: usize) -> f32 {
        let i = |s: usize| (s as f32 / self.sr * 4000.0) as usize;
        let (a, b) = (i(from).saturating_sub(3).min(self.ms.len()), i(to).min(self.ms.len()));
        self.ms[a..b.max(a)].iter().fold(0.0, |m, v| m.max(*v))
    }
    /// How far the splash between `at` and `until` stands out of the loudest millisecond in
    /// `calm`, the stretches where nothing happens.
    pub fn click(&self, at: usize, until: usize, calm: &[(usize, usize)]) -> Click {
        let hit = self.top(at, until);
        let base = calm.iter().map(|(a, b)| self.top(*a, *b)).fold(0.0, f32::max);
        self.against(hit, base)
    }
    pub fn against(&self, hit: f32, base: f32) -> Click {
        let db = |v: f32| 20.0 * (v / self.peak.max(1e-6)).max(1e-7).log10();
        // Below 3 dB of difference the sound's own flicker decides.
        if hit > 1.41 * base { Click { db: db((hit * hit - base * base).sqrt()), masked: false } } else { Click { db: db(base), masked: true } }
    }
}

// ---------------------------------------------------------------------------------------------
// Noise, false tones

/// A-weighting as an amplitude factor, 1 at 1 kHz (IEC 61672).
pub fn a_weight(hz: f64) -> f64 {
    let f = hz * hz;
    let r = |x: f64| (12194.0f64.powi(2) * x * x) / ((x + 20.6f64.powi(2)) * ((x + 107.7f64.powi(2)) * (x + 737.9f64.powi(2))).sqrt() * (x + 12194.0f64.powi(2)));
    r(f) / r(1e6)
}
/// Equivalent noise width of the window in `ct_dsp::measure::spectrum`, in bins.
const WINDOW_BINS: f64 = 2.63;

/// A-weighted level up to 20 kHz. A full-scale sine at 1 kHz reads 0.
pub fn noise_dba(s: &Stereo, sr: f32) -> f32 {
    [&s.0, &s.1]
        .map(|x| {
            let n = x.len() & !1;
            let hz = sr as f64 / n.max(1) as f64;
            if n < 64 {
                return SILENT;
            }
            power_db(
                spectrum(&x[..n])
                    .iter()
                    .enumerate()
                    .take_while(|(i, _)| *i as f64 * hz < 20_000.0)
                    .skip(8)
                    .map(|(i, m)| (m * a_weight(i as f64 * hz)).powi(2))
                    .sum::<f64>()
                    / WINDOW_BINS,
            )
        })
        .into_iter()
        .fold(SILENT, f32::max)
}

/// False tones in `x`: lines that are missing in `clean`, the same sound made at a sample rate high
/// enough to have hardly any. A-weighted, against everything below 20 kHz, in dB. Both must cover
/// the same stretch of time, and both lengths must be even.
///
/// Comparing with a clean copy instead of a list of harmonics works for bells, chords and side
/// bands too. The second number is the frequency of the strongest false line, 0 if there is none.
/// Hidden are false tones within 5 cents of a true one, and those under a noisy sound.
pub fn false_tones(x: &[f32], sr: f32, clean: &[f32], clean_sr: f32) -> (f32, f32) {
    lasting_false_tones(&[x], sr, &[clean], clean_sr)
}

/// The same from several starts of the same sound, all of one length. A tone that folds back lies
/// at the same place each time. The voices of a chorus and the side bands of a turning speaker do
/// not: a line counts only if it is there every time and never in a clean copy.
pub fn lasting_false_tones(all_x: &[&[f32]], sr: f32, all_clean: &[&[f32]], clean_sr: f32) -> (f32, f32) {
    let a = spectrum(all_x[0]);
    let again: Vec<_> = all_x[1..].iter().map(|x| spectrum(x)).collect();
    let mut b = spectrum(all_clean[0]);
    for c in &all_clean[1..] {
        b.iter_mut().zip(spectrum(c)).for_each(|(b, c)| *b = b.max(c));
    }
    let hz = sr as f64 / all_x[0].len() as f64;
    let hz_b = clean_sr as f64 / all_clean[0].len() as f64;
    // A partial that is only louder than in the clean copy is no tone of its own: 12 dB apart.
    const APART: f64 = 4.0;
    let last = ((20_000.0 / hz) as usize).min(a.len() - 2);
    let all: f64 = a[8..last].iter().enumerate().map(|(i, m)| (m * a_weight((i + 8) as f64 * hz)).powi(2)).sum::<f64>() / WINDOW_BINS;
    let top = a[8..last].iter().copied().fold(0.0, f64::max);
    let (mut wrong, mut worst) = (0.0, (0.0, 0.0f32));
    for i in 9..last {
        let m = a[i];
        if m < top * 1e-5 || m < a[i - 1] || m <= a[i + 1] {
            continue;
        }
        // A line stands 18 dB out of what surrounds its foot.
        let near = |from: usize, to: usize| -> Vec<f32> { a[from.max(1)..to.min(a.len())].iter().map(|v| *v as f32).collect() };
        let mut around = near(i.saturating_sub(40), i.saturating_sub(8));
        around.extend(near(i + 9, i + 41));
        if m < 8.0 * median(&around) as f64 {
            continue;
        }
        if again.iter().any(|a| a[i - 2..=i + 2].iter().copied().fold(0.0, f64::max) < 0.5 * m) {
            continue;
        }
        let f = i as f64 * hz;
        let reach = (0.003 * f).max(9.0 * hz);
        let (p, q) = (((f - reach) / hz_b).max(1.0) as usize, (((f + reach) / hz_b) as usize + 1).min(b.len() - 1));
        if m > APART * b[p.min(q)..=q].iter().copied().fold(0.0, f64::max) {
            let p = (m * a_weight(f)).powi(2);
            wrong += p;
            if p > worst.0 {
                worst = (p, f as f32);
            }
        }
    }
    (power_db(wrong / all.max(1e-30)), worst.1)
}

// ---------------------------------------------------------------------------------------------
// Delay

/// Delay of `y` behind `x` in samples, and how alike they are at that delay (0 to 1). Whole
/// samples are exact; the fraction is an estimate.
pub fn delay(x: &[f32], y: &[f32], most: usize) -> (f32, f32) {
    let n = (x.len().max(y.len()) + most).next_power_of_two();
    let mut p = RealFftPlanner::<f64>::new();
    let (fw, bw) = (p.plan_fft_forward(n), p.plan_fft_inverse(n));
    let spec = |s: &[f32]| {
        let mut b: Vec<f64> = s.iter().map(|v| *v as f64).collect();
        b.resize(n, 0.0);
        let mut o = fw.make_output_vec();
        fw.process(&mut b, &mut o).expect("buffer lengths come from the planner");
        o
    };
    let (a, b) = (spec(x), spec(y));
    let mut c: Vec<_> = a.iter().zip(&b).map(|(a, b)| a.conj() * b).collect();
    (c[0].im, c[n / 2].im) = (0.0, 0.0);
    let mut out = bw.make_output_vec();
    bw.process(&mut c, &mut out).expect("buffer lengths come from the planner");
    // Up to 64 samples early, in case a delay is reported that does not exist.
    let at = |k: isize| out[k.rem_euclid(n as isize) as usize].abs();
    let best = (-64..=most as isize).max_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap_or(0);
    let (l, m, r) = (at(best - 1), at(best), at(best + 1));
    let frac = if m > 0.0 && 2.0 * m - l - r > 1e-12 * m { 0.5 * (r - l) / (2.0 * m - l - r) } else { 0.0 };
    let e = |s: &[f32]| s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>();
    let like = m / n as f64 / (e(x) * e(y)).sqrt().max(1e-30);
    (best as f32 + frac as f32, like as f32)
}

// ---------------------------------------------------------------------------------------------
// Slow movement and strings

/// Rate in Hz and depth of the strongest regular wobble in a curve read every `hop_s` seconds,
/// between `lo` and `hi` Hz. Depth is the swing each way, in the unit of the curve. The straight
/// line through the curve is taken off first, so a decay is not a wobble.
pub fn wobble(curve: &[f32], hop_s: f32, lo: f32, hi: f32) -> Option<(f32, f32)> {
    let n = curve.len();
    if (n as f32) * hop_s * lo < 1.5 {
        return None;
    }
    let mx = (n as f64 - 1.0) / 2.0;
    let my = curve.iter().map(|v| *v as f64).sum::<f64>() / n as f64;
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for (i, v) in curve.iter().enumerate() {
        sxy += (i as f64 - mx) * (*v as f64 - my);
        sxx += (i as f64 - mx).powi(2);
    }
    let flat: Vec<f32> = curve.iter().enumerate().map(|(i, v)| (*v as f64 - my - sxy / sxx * (i as f64 - mx)) as f32).collect();
    let rate = 1.0 / hop_s;
    // Steps of a quarter of the resolution, then finer around the best.
    let amp = |f: f64| ct_dsp::measure::goertzel(&flat, f as f32, rate) as f64;
    let step = 0.25 * rate as f64 / n as f64;
    let mut best = (0.0, 0.0);
    let mut f = lo as f64;
    while f <= hi as f64 {
        let a = amp(f);
        if a > best.1 {
            best = (f, a);
        }
        f += step;
    }
    let mut s = step;
    while s > 1e-5 * best.0 {
        s *= 0.5;
        for f in [best.0 - s, best.0 + s] {
            let a = amp(f);
            if a > best.1 {
                best = (f, a);
            }
        }
    }
    (best.1 > 0.0).then_some((best.0 as f32, best.1 as f32))
}

/// Constant offset over the whole of a sound. A window keeps a low note cut off in the middle of a
/// wave from looking like one.
pub fn offset(s: &Stereo) -> f32 {
    let one = |x: &[f32]| {
        let n = x.len().max(1) as f64;
        x.iter().enumerate().map(|(i, v)| *v as f64 * (1.0 - (TAU * (i as f64 + 0.5) / n).cos())).sum::<f64>().abs() / n
    };
    (20.0 * one(&s.0).max(one(&s.1)).max(1e-6).log10()) as f32
}
