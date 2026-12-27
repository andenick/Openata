//! Phase distortion: a cosine read at an uneven speed. Every shape is a continuous function of the
//! phase and of `d`, the distortion, so nothing clicks while it moves.

use crate::hands::{Bank, Hand};
use ct_core::CHUNK;
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_dsp::synth::{Adsr, StartKind};
use ct_dsp::util::midi_to_hz;

pub const VOICES: usize = 10;
const MAX: usize = CHUNK * 4;
const TURN: f32 = 4_294_967_296.0;
/// Fastest the fast part of a cycle may run, in Hz. Sets how bright the shapes get.
const FASTEST: f32 = 11_000.0;
/// The resonance climbs from the first to this harmonic as the distortion opens.
pub const TOP: f32 = 15.0;

pub const NAMES: &[&str] = &["Saw", "Square", "Pulse", "Double", "Half saw", "Comb saw", "Comb triangle", "Comb round"];

/// Cosine of a phase in turns, |error| < 5e-7. No branches and no library calls.
#[inline(always)]
pub fn cosine(x: f32) -> f32 {
    const ROUND: f32 = 12_582_912.0;
    let x = x + 0.25;
    let t = x - ((x + ROUND) - ROUND);
    let a = t.abs();
    let q = a.min(0.5 - a);
    let z = q * q;
    (q * (6.283_185_3 + z * (-41.341_702 + z * (81.605_25 + z * (-76.705_86 + z * (42.058_693 - z * 15.094_643)))))).copysign(t)
}
/// Triangle that falls to 0 where the cycle starts again.
#[inline(always)]
fn saw_window(p: f32) -> f32 {
    1.0 - p
}

/// The phase that shape `s` reads at phase `p`, for distortion `d` in 0..1. This is the picture's curve.
#[inline(always)]
pub fn read(s: usize, p: f32, d: f32) -> f32 {
    let w = 1.0 - d;
    match s {
        // One knee: a fast half, then a slow half.
        0 | 3 => {
            let k = 0.5 * w;
            (p * 0.5 / k).min(0.5 + (p - k).max(0.0) * 0.5 / (1.0 - k))
        }
        // Two fast halves with a rest after each.
        1 => (p * 0.5 / (0.5 * w)).min(0.5) + ((p - 0.5).max(0.0) / w).min(0.5),
        // One fast cycle, then rest.
        2 => (p / w).min(1.0),
        // An even half, a fast half, rest.
        4 => p.min(0.5) + ((p - 0.5).max(0.0) / w).min(0.5),
        _ => p * (1.0 + d * TOP),
    }
}
/// One line's output. `res` adds a whistle whose pitch rises with `d`.
#[inline(always)]
pub fn wave(s: usize, p: f32, d: f32, res: f32) -> f32 {
    let r = 1.0 + d * TOP;
    if s >= 5 {
        let w = match s {
            5 => saw_window(p),
            6 => 1.0 - (2.0 * p - 1.0).abs(),
            _ => (2.0 - 2.0 * p).min(1.0),
        };
        // The window hides the jump of the inner cosine where the cycle ends.
        let comb = 1.0 - w * (1.0 - cosine(p * r));
        let plain = cosine(read(0, p, 0.9 * d));
        let m = 0.35 + 0.65 * res;
        return plain + (comb - plain) * m;
    }
    let f = read(s, p, d);
    let y = if s == 3 {
        let y = cosine(f);
        y + (cosine(2.0 * f) - y) * d
    } else {
        cosine(f)
    };
    let w = saw_window(p);
    // Starts at 0 and is closed by the window, so it is continuous for any ratio.
    y + res * w * w * 1.1 * cosine(p * r - 0.25)
}

#[derive(Clone, Copy, Default)]
pub struct Sound {
    pub shape: [usize; 2],
    pub dist: f32,
    /// Added to line B's distortion.
    pub offset: f32,
    pub res: f32,
    pub sweep: f32,
    /// Fall and rise of the sweep, ms.
    pub time: f32,
    pub rise: f32,
    pub blend: f32,
    pub interval: f32,
    pub detune: f32,
    pub ring: f32,
    pub width: f32,
    /// Attack, decay, sustain, release.
    pub env: [f32; 4],
    pub velocity: f32,
    pub press_to: usize,
    pub press: f32,
    pub slide_to: usize,
    pub slide: f32,
    pub wheel: f32,
}

#[derive(Clone)]
struct Voice {
    phase: [u32; 2],
    env: Adsr,
    vel: f32,
    quick: bool,
    /// Sweep envelope: rising or falling, and where it is.
    rising: bool,
    bend: f32,
    /// Distortion of both lines, resonance of A, gains of A, B and ring, resonance of B at the end of the last segment.
    was: Option<[f32; 7]>,
    loud: f32,
    shape: [usize; 2],
    swap: f32,
}
impl Voice {
    fn new() -> Self {
        Self { phase: [0; 2], env: Adsr::new(), vel: 0.0, quick: false, rising: false, bend: 0.0, was: None, loud: 0.0, shape: [0; 2], swap: 1.0 }
    }
}

pub struct Core {
    sr: f32,
    os: [Oversampler; 2],
    factor: usize,
    voice: Vec<Voice>,
    pub sound: Sound,
    bus: [[f32; MAX]; 2],
    /// Distortion of both lines and resonance in the voice that was rendered, for the picture.
    pub seen: [[f32; 3]; VOICES],
}

impl Core {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            os: [Oversampler::new(), Oversampler::new()],
            factor: 4,
            voice: vec![Voice::new(); VOICES],
            sound: Sound::default(),
            bus: [[0.0; MAX]; 2],
            seen: [[0.0; 3]; VOICES],
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.factor = if sr < 60_000.0 { 4 } else if sr < 120_000.0 { 2 } else { 1 };
        self.os.iter_mut().for_each(|o| o.prepare(sr, self.factor, OversamplePhase::LowLatency));
        self.reset();
    }
    pub fn reset(&mut self) {
        self.os.iter_mut().for_each(Oversampler::reset);
        for v in &mut self.voice {
            *v = Voice::new();
            v.env.prepare(self.sr);
        }
        self.bus = [[0.0; MAX]; 2];
        self.seen = [[0.0; 3]; VOICES];
    }
    pub fn finish(&mut self, l: &mut [f32], r: &mut [f32]) {
        let f = self.factor;
        for ((os, bus), out) in self.os.iter_mut().zip(&mut self.bus).zip([l, r]) {
            for (y, x) in out.iter_mut().zip(bus.chunks_exact_mut(f)) {
                let mut k = 0;
                *y = os.tick(0.0, |_| {
                    k += 1;
                    x[k - 1]
                });
                x.fill(0.0);
            }
        }
    }
}

/// Fill `out` with one line. A separate loop per shape keeps the choice outside the loop.
#[inline(always)]
fn fill<const S: usize>(out: &mut [f32], start: u32, inc: u32, d: [f32; 2], res: [f32; 2]) {
    let over = 1.0 / out.len() as f32;
    let (dd, dr) = ((d[1] - d[0]) * over, (res[1] - res[0]) * over);
    for (j, y) in out.iter_mut().enumerate() {
        let t = (j + 1) as f32;
        let p = start.wrapping_add(inc.wrapping_mul(j as u32 + 1));
        // The top 24 bits fit an f32 exactly, so p never reaches 1.
        let p = (p >> 8) as f32 * (1.0 / 16_777_216.0);
        *y = wave(S, p, d[0] + dd * t, res[0] + dr * t);
    }
}

impl Bank for Core {
    fn start(&mut self, v: usize, hand: &Hand, kind: StartKind) {
        let s = &mut self.voice[v];
        if kind == StartKind::Fresh {
            s.env.reset();
            (s.phase, s.was, s.bend, s.loud) = ([0x4000_0000; 2], None, 0.0, 0.0);
            (s.shape, s.swap) = (self.sound.shape, 1.0);
        }
        if kind != StartKind::Legato {
            s.env.trigger();
            (s.vel, s.quick, s.rising) = (hand.vel, false, true);
        }
    }
    fn release(&mut self, v: usize, quick: bool) {
        self.voice[v].quick |= quick;
        self.voice[v].env.release();
    }
    fn render(&mut self, v: usize, hand: &Hand, from: usize, to: usize) -> bool {
        let (f, sr, k) = (self.factor, self.sr, self.sound);
        let n = (to - from) * f;
        let ms = (to - from) as f32 * 1000.0 / sr;
        let s = &mut self.voice[v];
        if s.shape != k.shape {
            s.swap -= ms / 4.0;
            if s.swap <= 0.0 {
                (s.swap, s.shape) = (0.0, k.shape);
            }
        } else {
            s.swap = (s.swap + ms / 4.0).min(1.0);
        }

        let press = |i: usize| if k.press_to == i { hand.press * k.press } else { 0.0 };
        let slide = |i: usize| if k.slide_to == i { hand.slide * k.slide } else { 0.0 };
        let vib = hand.vib * (press(2).abs() * 0.9 + k.wheel * 0.5);

        // The sweep climbs to 1 and falls away.
        if s.rising {
            s.bend += (1.2 - s.bend) * (1.0 - (-1.8 * ms / k.rise.max(0.3)).exp());
            if s.bend >= 1.0 {
                (s.bend, s.rising) = (1.0, false);
            }
        } else {
            s.bend *= (-4.6 * ms / k.time).exp();
        }
        let hit = (s.vel - 0.8) * k.velocity;
        let base = k.dist + 0.8 * hit + 0.9 * press(0) + slide(2);
        let open = base + k.sweep * s.bend * (3.0 * hit).exp2();
        let blend = (k.blend + slide(0)).clamp(0.0, 1.0);
        let res = (k.res + press(1) + slide(1)).clamp(0.0, 1.0);
        let ring = (k.ring + press(4)).clamp(0.0, 1.0);

        let pitch = hand.pitch + vib;
        let hz = [midi_to_hz(pitch - 0.005 * k.detune), midi_to_hz(pitch + k.interval + 0.005 * k.detune)].map(|h| h.min(0.4 * sr));
        // Never faster than FASTEST: the shapes get rounder towards the top of the keyboard.
        let most = |line: usize| {
            let h = hz[line];
            match s.shape[line] {
                // Double reads its fast half twice.
                3 => 1.0 - 2.0 * h / FASTEST,
                0..5 => 1.0 - h / FASTEST,
                _ => ((FASTEST / h - 1.0) / TOP).min(1.0 - h / FASTEST),
            }
            .clamp(0.0, 0.985)
        };
        // The ear hears the last tenth as much as the first half, so the knob is bent.
        let ear = |d: f32| {
            let d = d.clamp(0.0, 1.0);
            d * (2.0 - d)
        };
        let d = [ear(open).min(most(0)), ear(open + k.offset).min(most(1))];
        // The whistle fades before it climbs out of hearing.
        let sing = |i: usize| if s.shape[i] < 5 { res * ((15_000.0 - hz[i] * (1.0 + d[i] * TOP)) / 6_000.0).clamp(0.0, 1.0) } else { res };
        let now = [d[0], d[1], sing(0), 1.0 - blend, blend, ring, sing(1)];
        let was = s.was.replace(now).unwrap_or(now);
        self.seen[v] = [d[0], d[1], res];

        let e = {
            let [a, d, sus, r] = k.env;
            s.env.set(a.max(0.5), d, sus.max(if k.press_to == 3 { hand.press } else { 0.5 * press(0).max(0.0) }), if s.quick { 25.0 } else { r });
            (0..to - from).fold(0.0, |_, _| s.env.tick())
        };
        let swell = if k.press_to == 3 {
            let d = k.press.abs();
            1.0 - d + d * if k.press > 0.0 { 1.15 * hand.press } else { 1.0 - hand.press }
        } else {
            1.0 + 0.25 * press(0)
        };
        let loud = e * (3.6 * hit).exp2() * swell * s.swap;
        let (g0, g1) = (s.loud * hand.gain[0], loud * hand.gain[1]);
        s.loud = loud;

        let mut line = [[0.0f32; MAX]; 2];
        for (i, y) in line.iter_mut().enumerate() {
            let inc = (hz[i] / (f as f32 * sr) * TURN) as u32;
            let (start, y) = (s.phase[i], &mut y[..n]);
            s.phase[i] = start.wrapping_add(inc.wrapping_mul(n as u32));
            let quiet = 3 + i;
            if now[quiet] == 0.0 && was[quiet] == 0.0 && now[5] == 0.0 && was[5] == 0.0 {
                continue;
            }
            let (d, r) = ([was[i], now[i]], [was[[2, 6][i]], now[[2, 6][i]]]);
            match s.shape[i] {
                0 => fill::<0>(y, start, inc, d, r),
                1 => fill::<1>(y, start, inc, d, r),
                2 => fill::<2>(y, start, inc, d, r),
                3 => fill::<3>(y, start, inc, d, r),
                4 => fill::<4>(y, start, inc, d, r),
                5 => fill::<5>(y, start, inc, d, r),
                6 => fill::<6>(y, start, inc, d, r),
                _ => fill::<7>(y, start, inc, d, r),
            }
        }
        let over = 1.0 / n as f32;
        let ramp = |a: f32, b: f32| (a, (b - a) * over);
        let (a, b, x, g) = (ramp(was[3], now[3]), ramp(was[4], now[4]), ramp(was[5], now[5]), ramp(g0, g1));
        let (near, far) = (0.5 + 0.5 * k.width, 0.5 - 0.5 * k.width);
        let [bl, br] = &mut self.bus;
        let (bl, br) = (&mut bl[from * f..to * f], &mut br[from * f..to * f]);
        for j in 0..n {
            let t = (j + 1) as f32;
            let at = |r: (f32, f32)| r.0 + r.1 * t;
            let (ya, yb, x, g) = (line[0][j], line[1][j], at(x), at(g));
            let (pa, pb, both) = (ya * at(a) * (1.0 - x), yb * at(b) * (1.0 - x), ya * yb * x * 0.55);
            bl[j] += (pa * near + pb * far + both * 0.5) * g;
            br[j] += (pa * far + pb * near + both * 0.5) * g;
        }
        s.env.is_active()
    }
}
