//! What speed, head and tape do to the spectrum. The sound and the picture share these formulas.

pub const SPEEDS: &[&str] = &["30 ips", "15 ips", "7.5 ips", "3.75 ips", "1.875 ips"];
pub const IPS: [f32; 5] = [30.0, 15.0, 7.5, 3.75, 1.875];
/// Centre of the low-frequency bump. Faster tape puts it higher.
pub const BUMP_HZ: [f32; 5] = [98.0, 60.0, 45.0, 38.0, 34.0];
/// Treble boost while recording, undone at playback. Slow machines need more, so their highs run
/// out of tape first.
pub const EMPHASIS_DB: [f32; 5] = [3.0, 6.0, 9.0, 12.0, 14.0];
pub const EMPHASIS_HZ: f32 = 3500.0;
/// Hiss relative to 15 ips.
pub const HISS_DB: [f32; 5] = [-3.0, 0.0, 3.0, 6.0, 9.0];

pub struct Formula {
    /// How much sooner than Studio it saturates, dB.
    pub hot: f32,
    pub hiss: f32,
    /// Added to the width of the hysteresis loop.
    pub width: f32,
}
pub const TAPES: &[&str] = &["Studio", "Vintage", "Modern", "Cassette"];
pub const FORMULAS: [Formula; 4] = [
    Formula { hot: 0.0, hiss: 0.0, width: 0.0 },
    Formula { hot: 4.0, hiss: 5.0, width: 0.2 },
    Formula { hot: -4.0, hiss: -3.0, width: -0.12 },
    Formula { hot: 7.0, hiss: 8.0, width: 0.1 },
];

/// Head gap, micrometres.
const GAP: f32 = 4.0;

/// Distance between tape and head for a given wear, micrometres.
pub fn spacing(age: f32) -> f32 {
    0.5 + 9.0 * age * age
}
/// Playback loss (linear gain) from spacing and gap after the machine's own equalisation:
/// `exp(-k d) * sin(k g / 2) / (k g / 2)` with `k = 2 pi f / v`.
pub fn loss(hz: f32, speed: usize, age: f32) -> f32 {
    let um = IPS[speed] * 25_400.0;
    let k = std::f32::consts::TAU * hz / um;
    let x = 0.5 * k * GAP;
    if x >= std::f32::consts::PI {
        return 0.0;
    }
    let gap = if x < 1e-3 { 1.0 } else { x.sin() / x };
    (-k * spacing(age)).exp() * gap
}

/// Linear-phase filter with the magnitude of [`loss`], by frequency sampling.
pub struct LossFir {
    half: usize,
    table: Vec<f32>,
    /// One side of the response, centre first.
    target: Vec<f32>,
    now: Vec<f32>,
    hist: [Vec<f32>; 2],
    pos: usize,
    key: (usize, f32),
    glide: f32,
}
impl LossFir {
    pub fn new() -> Self {
        Self { half: 1, table: vec![], target: vec![], now: vec![], hist: [vec![], vec![]], pos: 0, key: (9, 0.0), glide: 1.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.half = (sr * 0.000_66) as usize;
        let n = 2 * self.half + 1;
        self.table = (0..n).map(|i| (i as f32 / n as f32 * std::f32::consts::TAU).cos()).collect();
        self.target = vec![0.0; self.half + 1];
        self.now = vec![0.0; self.half + 1];
        self.hist = [vec![0.0; 2 * n], vec![0.0; 2 * n]];
        self.glide = 1.0;
        self.key = (9, 0.0);
        self.pos = 0;
    }
    pub fn reset(&mut self) {
        self.hist.iter_mut().for_each(|h| h.fill(0.0));
        self.now.copy_from_slice(&self.target);
    }
    pub fn latency(&self) -> usize {
        self.half
    }
    /// Cheap if nothing moved. Allocation free.
    pub fn set(&mut self, speed: usize, age: f32, sr: f32) {
        if self.key == (speed, age) {
            return;
        }
        let first = self.key.0 == 9;
        self.key = (speed, age);
        let n = self.table.len();
        for t in 0..=self.half {
            let mut s = 1.0;
            for k in 1..=self.half {
                let hz = k as f32 * sr / n as f32;
                // Everything above hearing is left at the 21 kHz value: no sharp corners.
                s += 2.0 * loss(hz.min(21_000.0), speed, age) * self.table[k * t % n];
            }
            let w = 0.5 + 0.5 * (std::f32::consts::PI * t as f32 / (self.half + 1) as f32).cos();
            self.target[t] = s / n as f32 * w;
        }
        let dc = self.target[0] + 2.0 * self.target[1..].iter().sum::<f32>();
        self.target.iter_mut().for_each(|v| *v /= dc);
        if first {
            self.now.copy_from_slice(&self.target);
        }
    }
    /// Moves the coefficients towards the target. Once per chunk.
    pub fn glide(&mut self, n: usize, sr: f32) {
        let k = 1.0 - (-(n as f32) / (0.02 * sr)).exp();
        for (a, b) in self.now.iter_mut().zip(&self.target) {
            *a += (b - *a) * k;
        }
    }
    #[inline]
    pub fn push(&mut self) {
        let n = self.table.len();
        self.pos = if self.pos == 0 { n - 1 } else { self.pos - 1 };
    }
    #[inline]
    pub fn tick(&mut self, ch: usize, x: f32) -> f32 {
        let n = self.table.len();
        let h = &mut self.hist[ch];
        h[self.pos] = x;
        h[self.pos + n] = x;
        let w = &h[self.pos..self.pos + n];
        let mid = self.half;
        let mut y = self.now[0] * w[mid];
        for t in 1..=mid {
            y += self.now[t] * (w[mid - t] + w[mid + t]);
        }
        y
    }
}
