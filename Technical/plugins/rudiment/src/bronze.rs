//! A sheet of bronze: sixty-four partials that ring on their own, each as long as its pitch allows.
//!
//! A stick sets the low ones going at once and the high ones over the next twenty milliseconds, as
//! the bending of a real sheet passes its energy upwards. Then the high ones die first. Nothing is
//! ever restarted: the next hit adds to what still rings.

use ct_core::CHUNK;
use ct_dsp::util::Rng;

const PARTS: usize = 64;
/// Partials that share a build-up and run side by side in the processor.
const LOT: usize = 8;
const LOTS: usize = PARTS / LOT;

/// What makes one sheet differ from another.
#[derive(Clone, Copy)]
struct Sheet {
    /// Lowest and highest partial in Hz.
    from: f32,
    to: f32,
    /// Slope of the strengths below and above 3 kHz, as powers of the frequency.
    body: f32,
    air: f32,
    /// Milliseconds until the top has arrived, after a full blow.
    build: f32,
}
/// Crash, ride and bell.
const SHEETS: [Sheet; 3] = [
    Sheet { from: 310.0, to: 14_500.0, body: 1.3, air: 0.45, build: 24.0 },
    Sheet { from: 390.0, to: 12_000.0, body: 0.9, air: 0.1, build: 6.0 },
    Sheet { from: 520.0, to: 11_000.0, body: 0.35, air: -0.9, build: 3.0 },
];

pub struct Bronze {
    re: [f32; PARTS],
    im: [f32; PARTS],
    co: [f32; PARTS],
    si: [f32; PARTS],
    strength: [f32; PARTS],
    /// Energy still on its way into each lot, and the time it takes in ms.
    coming: [f32; LOTS],
    build: [f32; LOTS],
    /// Kind, pitch and ring time the partials are set to.
    set: (usize, f32, f32),
    loud: f32,
    rng: Rng,
}

impl Bronze {
    pub fn new(seed: u64) -> Self {
        let z = [0.0; PARTS];
        Self { re: z, im: z, co: z, si: z, strength: z, coming: [0.0; LOTS], build: [1.0; LOTS], set: (9, 0.0, 0.0), loud: 0.0, rng: Rng::new(0xB207 + seed) }
    }
    pub fn stop(&mut self) {
        (self.re, self.im, self.coming, self.loud) = ([0.0; PARTS], [0.0; PARTS], [0.0; LOTS], 0.0);
    }
    /// Largest sample of the last chunk; 0 when nothing rings.
    pub fn loud(&self) -> f32 {
        self.loud
    }
    fn hz(kind: usize, k: usize, r: &mut Rng) -> f32 {
        let s = SHEETS[kind];
        // Evenly spread over the octaves, but never regular.
        s.from * (s.to / s.from).powf((k as f32 + r.uniform()) / PARTS as f32)
    }
    /// `tune` is a factor on every partial, `ms` the time a partial of 2.5 kHz takes to fall 60 dB.
    pub fn aim(&mut self, kind: usize, tune: f32, ms: f32, sr: f32) {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3 * b;
        if self.set.0 == kind && near(self.set.1, tune) && near(self.set.2, ms) {
            return;
        }
        self.set = (kind, tune, ms);
        let mut r = Rng::new(0x5EE7 + kind as u64);
        for k in 0..PARTS {
            let hz = Self::hz(kind, k, &mut r);
            let long = ms * (hz / 2500.0).powf(-0.6).min(1.9) * r.range(0.7, 1.35);
            let fall = (-6907.755 / (long.max(3.0) * sr)).exp();
            let (s, c) = (std::f32::consts::TAU * hz * tune / sr).sin_cos();
            let audible = (hz * tune < 0.45 * sr) as u8 as f32;
            (self.co[k], self.si[k]) = (fall * c * audible, fall * s * audible);
        }
    }
    /// A stick lands. `power` is the level of the sum, `vel` decides how far up the energy gets.
    pub fn strike(&mut self, kind: usize, vel: f32, power: f32) {
        let s = SHEETS[kind];
        let mut r = Rng::new(0x5EE7 + kind as u64);
        let mut sum = 0.0;
        for k in 0..PARTS {
            let hz = Self::hz(kind, k, &mut r);
            r.uniform();
            let x = hz / 3000.0;
            // Where the stick lands decides which partials it finds.
            let found = self.rng.range(0.55, 1.45);
            self.strength[k] = found * if x < 1.0 { x.powf(s.body) } else { x.powf(s.air - 1.6 * (1.0 - vel)) };
            sum += self.strength[k] * self.strength[k];
        }
        let g = (2.0 / sum).sqrt();
        self.strength.iter_mut().for_each(|a| *a *= g);
        for (k, (c, b)) in self.coming.iter_mut().zip(&mut self.build).enumerate() {
            let up = k as f32 / (LOTS - 1) as f32;
            *b = 0.3 + s.build * (0.4 + 0.6 * vel) * up * up;
            *c += power * power;
        }
    }
    /// Adds a chunk to `out`.
    pub fn render(&mut self, sr: f32, out: &mut [f32]) {
        let ms = out.len() as f32 * 1000.0 / sr;
        for lot in 0..LOTS {
            if self.coming[lot] < 1e-9 {
                continue;
            }
            let now = self.coming[lot] * (1.0 - (-ms / self.build[lot]).exp());
            self.coming[lot] -= now;
            let push = now.sqrt();
            for k in lot * LOT..(lot + 1) * LOT {
                // Pushing the part that is not heard yet starts every partial from zero.
                let way = if self.rng.next_u32() & 1 == 0 { push } else { -push };
                self.re[k] += way * self.strength[k];
            }
        }
        let mut sum = [[0.0f32; LOT]; CHUNK];
        for lot in 0..LOTS {
            let at = lot * LOT;
            let pick = |v: &[f32; PARTS]| -> [f32; LOT] { std::array::from_fn(|j| v[at + j]) };
            let (mut re, mut im, co, si) = (pick(&self.re), pick(&self.im), pick(&self.co), pick(&self.si));
            for sum in &mut sum[..out.len()] {
                for j in 0..LOT {
                    let r = re[j] * co[j] - im[j] * si[j];
                    im[j] = re[j] * si[j] + im[j] * co[j];
                    re[j] = r;
                    sum[j] += im[j];
                }
            }
            self.re[at..at + LOT].copy_from_slice(&re);
            self.im[at..at + LOT].copy_from_slice(&im);
        }
        let mut loud = 0.0f32;
        for (o, s) in out.iter_mut().zip(&sum) {
            let y = s.iter().sum::<f32>();
            loud = loud.max(y.abs());
            *o += y;
        }
        if loud < 1e-5 && self.coming.iter().all(|c| *c < 1e-9) {
            self.stop();
        } else {
            self.loud = loud.max(1e-9);
        }
    }
}
