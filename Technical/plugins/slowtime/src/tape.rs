//! A stereo ring buffer read at any speed through a windowed-sinc interpolator.
//!
//! Hermite reads leave images only 30 to 40 dB down on bright material played at half speed, so
//! the read heads here use 32-tap Kaiser-windowed sinc kernels, with narrower ones for playback
//! above normal speed so that nothing folds back.

/// Samples of future each read needs on either side; the plugin reports this as latency.
pub const HALF: usize = 16;
const TAPS: usize = 2 * HALF;
const PHASES: usize = 256;
/// Kernel cutoffs relative to Nyquist. The first passes whole-sample positions untouched.
const CUTS: [f64; 5] = [1.0, 0.84, 0.707, 0.595, 0.5];

pub struct Tape {
    buf: Vec<[f32; 2]>,
    mask: i64,
    written: i64,
    kernels: Vec<[f32; TAPS]>,
}

fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
    while term > 1e-12 * sum {
        term *= (x / (2.0 * k)).powi(2);
        sum += term;
        k += 1.0;
    }
    sum
}

impl Tape {
    pub fn new() -> Self {
        Self { buf: vec![[0.0; 2]; 1 + TAPS], mask: 0, written: 0, kernels: vec![] }
    }
    pub fn prepare(&mut self, samples: usize) {
        let n = (samples + 4 * TAPS).next_power_of_two();
        // The first few samples are mirrored past the end, so a kernel never has to wrap.
        self.buf = vec![[0.0; 2]; n + TAPS];
        self.mask = n as i64 - 1;
        self.written = 0;
        self.kernels.clear();
        for cut in CUTS {
            for p in 0..=PHASES {
                let frac = p as f64 / PHASES as f64;
                let mut k = [0.0f64; TAPS];
                for (j, k) in k.iter_mut().enumerate() {
                    let x = j as f64 - (HALF - 1) as f64 - frac;
                    let w = 1.0 - (x / HALF as f64).powi(2);
                    let sinc = if x.abs() < 1e-9 { cut } else { (std::f64::consts::PI * cut * x).sin() / (std::f64::consts::PI * x) };
                    *k = if w > 0.0 { sinc * bessel_i0(8.0 * w.sqrt()) / bessel_i0(8.0) } else { 0.0 };
                }
                // Unity gain at DC for every phase: no ripple at the read rate.
                let sum: f64 = k.iter().sum();
                self.kernels.push(k.map(|v| (v / sum) as f32));
            }
        }
    }
    pub fn reset(&mut self) {
        // Only what was written since the last time: clearing all of it takes longer than a buffer.
        let n = self.buf.len() - TAPS;
        self.buf[..n.min(self.written as usize)].fill([0.0; 2]);
        self.buf[n..].fill([0.0; 2]);
        self.written = 0;
    }
    #[inline]
    pub fn push(&mut self, l: f32, r: f32) {
        let i = (self.written & self.mask) as usize;
        self.buf[i] = [l, r];
        if i < TAPS {
            let n = self.mask as usize + 1;
            self.buf[n + i] = [l, r];
        }
        self.written += 1;
    }
    /// The newest position that can be read: the present, as far as the plugin is concerned.
    #[inline]
    pub fn now(&self) -> i64 {
        self.written - 1 - HALF as i64
    }
    #[inline]
    pub fn at(&self, pos: i64) -> [f32; 2] {
        self.buf[(pos & self.mask) as usize]
    }
    /// Which kernel suits a playback speed.
    pub fn kernel(speed: f64) -> usize {
        CUTS.iter().position(|c| c * speed.abs() <= 1.001).unwrap_or(CUTS.len() - 1)
    }
    #[inline]
    pub fn read(&self, pos: f64, kernel: usize) -> [f32; 2] {
        let pos = pos.min(self.now() as f64);
        let i = pos.floor();
        let ph = (pos - i) * PHASES as f64;
        let p = (ph as usize).min(PHASES - 1);
        let t = (ph - p as f64) as f32;
        let base = kernel * (PHASES + 1) + p;
        let (Some(a), Some(b)) = (self.kernels.get(base), self.kernels.get(base + 1)) else { return [0.0; 2] };
        let start = ((i as i64 - (HALF as i64 - 1)) & self.mask) as usize;
        let x = &self.buf[start..start + TAPS];
        let (mut l, mut r) = ([0.0f32; 4], [0.0f32; 4]);
        for ((x, a), b) in x.chunks_exact(4).zip(a.chunks_exact(4)).zip(b.chunks_exact(4)) {
            for m in 0..4 {
                let k = a[m] + t * (b[m] - a[m]);
                l[m] += k * x[m][0];
                r[m] += k * x[m][1];
            }
        }
        [l.iter().sum(), r.iter().sum()]
    }
}
