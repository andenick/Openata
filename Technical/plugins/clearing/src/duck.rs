//! Pulls the reverb down where and while the dry sound is louder than it.

use crate::bands::Bands;
use ct_dsp::util::{db_to_lin, lin_to_db, smoothstep};

pub const SPLITS: [f32; 3] = [250.0, 1200.0, 5000.0];
const N: usize = SPLITS.len() + 1;

pub struct Duck {
    sr: f32,
    bands: Bands,
    /// Mean power of this chunk and its smoothed level, dry and wet.
    sum: [[f32; N]; 2],
    env: [[f32; N]; 2],
    gain_db: [f32; N],
    now: [f32; N],
    step: [f32; N],
}

impl Duck {
    pub fn new() -> Self {
        Self { sr: 48_000.0, bands: Bands::new(48_000.0), sum: [[0.0; N]; 2], env: [[0.0; N]; 2], gain_db: [0.0; N], now: [1.0; N], step: [0.0; N] }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.bands = Bands::new(sr);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.bands.reset();
        (self.sum, self.env) = ([[0.0; N]; 2], [[0.0; N]; 2]);
        (self.gain_db, self.now, self.step) = ([0.0; N], [1.0; N], [0.0; N]);
    }
    /// Uses the levels gathered in the last chunk to aim the gains at the end of the next one.
    pub fn set(&mut self, depth_db: f32, focus: f32, return_ms: f32, n: usize) {
        let k = |ms: f32| 1.0 - (-(n as f32) / (ms * 0.001 * self.sr)).exp();
        let (up, down, body) = (k(3.0), k(35.0), k(60.0));
        for b in 0..N {
            let [dry, wet] = [self.sum[0][b], self.sum[1][b]];
            let e = &mut self.env[0][b];
            *e += (dry - *e) * if dry > *e { up } else { down };
            self.env[1][b] += (wet - self.env[1][b]) * body;
        }
        self.sum = [[0.0; N]; 2];
        // Full effect until the dry sound is 3 dB under the tail, none once it is 15 dB under it.
        let active = |dry: f32, wet: f32| {
            let (d, w) = (0.5 * lin_to_db(dry.max(1e-12)), 0.5 * lin_to_db(wet.max(1e-12)));
            smoothstep(((d - w + 15.0) / 12.0).clamp(0.0, 1.0)) * smoothstep(((d + 72.0) / 18.0).clamp(0.0, 1.0))
        };
        let whole = active(self.env[0].iter().sum(), self.env[1].iter().sum());
        let (attack, back) = (k(9.0), k(return_ms / 2.3));
        for b in 0..N {
            let own = active(self.env[0][b], self.env[1][b]);
            let goal = -depth_db * (whole + (own - whole) * focus);
            let g = &mut self.gain_db[b];
            *g += (goal - *g) * if goal < *g { attack } else { back };
            self.step[b] = (db_to_lin(*g) - self.now[b]) / n as f32;
        }
    }
    pub fn mean_db(&self) -> f32 {
        self.gain_db.iter().sum::<f32>() / N as f32
    }
    pub fn gains_db(&self) -> [f32; N] {
        self.gain_db
    }
    #[inline]
    pub fn tick(&mut self, mid: f32, side: f32, w: [f32; 2]) -> [f32; 2] {
        let bands = self.bands.tick([mid, side, w[0], w[1]]);
        let mut out = [0.0; 2];
        for (k, [m, s, a, b]) in bands.into_iter().enumerate() {
            // Scaled so that both sides read the mean square of one channel per 32-sample chunk.
            self.sum[0][k] += (m * m + s * s) * (1.0 / 32.0);
            self.sum[1][k] += (a * a + b * b) * (0.5 / 32.0);
            self.now[k] += self.step[k];
            out[0] += a * self.now[k];
            out[1] += b * self.now[k];
        }
        out
    }
}
