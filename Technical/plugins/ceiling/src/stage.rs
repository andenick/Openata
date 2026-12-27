//! A true-peak limiting stage: a precise peak finder in front of the shared look-ahead limiter.
//!
//! The shared limiter's own detector (32 taps) reads clipped noise up to 1 dB low, because much of
//! its energy sits right below half the sample rate. Here the peak is found with 96 taps at 8
//! points per sample and a parabola between those, and the limiter only turns that number into a gain.

use ct_dsp::delay::DelayLine;
use ct_dsp::dynamics::Limiter;
use ct_dsp::util::db_to_lin;

/// Points looked at between two samples.
const POINTS: usize = 8;

/// Kaiser-windowed sinc: `POINTS` positions between two samples, each a run of `taps` weights.
fn table(taps: usize, beta: f64) -> Vec<f32> {
    use std::f64::consts::PI;
    let bessel = |x: f64| {
        let (mut sum, mut term) = (1.0, 1.0);
        for k in 1..40 {
            term *= (x / (2.0 * k as f64)).powi(2);
            sum += term;
        }
        sum
    };
    let half = (taps / 2) as f64;
    (0..POINTS * taps)
        .map(|n| {
            // Tap i is i samples old; the point lies between the samples half and half - 1 old.
            let at = half - (n / taps + 1) as f64 / (POINTS + 1) as f64;
            let d = (n % taps) as f64 - at;
            let window = bessel(beta * (1.0 - (d / half).powi(2)).max(0.0).sqrt()) / bessel(beta);
            ((PI * d).sin() / (PI * d) * window) as f32
        })
        .collect()
}

/// Largest magnitude between two neighbouring samples.
struct Finder {
    /// Written twice, so the newest `taps` samples are always in one piece.
    hist: Vec<f32>,
    pos: usize,
    last: f32,
    /// Samples since the last one worth a closer look.
    quiet: u32,
}
impl Finder {
    fn new(taps: usize) -> Self {
        Self { hist: vec![0.0; 2 * taps], pos: 0, last: 0.0, quiet: u32::MAX }
    }
    fn reset(&mut self) {
        self.hist.fill(0.0);
        (self.pos, self.last, self.quiet) = (0, 0.0, u32::MAX);
    }
    /// True peak around the sample half a table ago. Skips the sum in quiet passages, where no
    /// sample within reach of the table exceeds `care`.
    #[inline]
    fn tick(&mut self, x: f32, table: &[f32], care: f32) -> f32 {
        let taps = self.hist.len() / 2;
        let half = taps / 2;
        self.pos = if self.pos == 0 { taps - 1 } else { self.pos - 1 };
        self.quiet = if x.abs() > care { 0 } else { self.quiet.saturating_add(1) };
        self.hist[self.pos] = x;
        self.hist[self.pos + taps] = x;
        let h: &[f32] = &self.hist[self.pos..self.pos + taps];
        let mut peak = h[half].abs().max(h[half - 1].abs());
        if self.quiet < 2 * taps as u32 {
            let mut y = [0.0f32; POINTS + 2];
            (y[0], y[POINTS + 1]) = (h[half], h[half - 1]);
            let h = h.as_chunks::<8>().0;
            for (y, row) in y[1..].iter_mut().zip(table.chunks_exact(taps)) {
                let mut sum = [0.0f32; 8];
                for (x, t) in h.iter().zip(row.as_chunks::<8>().0) {
                    for k in 0..8 {
                        sum[k] += x[k] * t[k];
                    }
                }
                *y = sum.iter().sum();
            }
            // The top of a parabola through three neighbours fills in what lies between the points.
            for k in 1..=POINTS {
                let (a, b, c) = (y[k - 1].abs(), y[k].abs(), y[k + 1].abs());
                if b >= a && b >= c {
                    let bend = a - 2.0 * b + c;
                    peak = peak.max(if bend < -1e-9 { b - (a - c) * (a - c) / (8.0 * bend) } else { b });
                }
            }
        }
        // A peak between two samples needs both of them turned down.
        let both = peak.max(self.last);
        self.last = peak;
        both
    }
}

/// Stereo stage. Each side hears itself in full and the other side scaled by `link`, so neither is
/// ever turned down less than it needs.
pub struct Stage {
    table: Vec<f32>,
    /// Samples under this share of the ceiling cannot make a peak over it, whatever their order.
    care: f32,
    find: [Finder; 2],
    limit: [Limiter; 2],
    line: [DelayLine; 2],
    ceiling: f32,
}
impl Stage {
    /// `taps` is a multiple of 8 and sets how close to half the sample rate peaks are still read right.
    pub fn new(taps: usize, beta: f64) -> Self {
        let table = table(taps, beta);
        let most = table.chunks_exact(taps).map(|r| r.iter().map(|t| t.abs()).sum::<f32>()).fold(1.0, f32::max);
        Self {
            table,
            care: 0.98 / most,
            find: std::array::from_fn(|_| Finder::new(taps)),
            limit: std::array::from_fn(|_| Limiter::new()),
            line: std::array::from_fn(|_| DelayLine::new()),
            ceiling: 1.0,
        }
    }
    pub fn prepare(&mut self, sr: f32, look_ahead_ms: f32) {
        for l in &mut self.limit {
            l.prepare(sr, look_ahead_ms);
            l.set_true_peak(false);
        }
        let n = self.latency() + 4;
        self.line = std::array::from_fn(|_| DelayLine::with_capacity(n));
    }
    pub fn reset(&mut self) {
        self.find.iter_mut().for_each(Finder::reset);
        self.limit.iter_mut().for_each(Limiter::reset);
        self.line.iter_mut().for_each(DelayLine::reset);
    }
    pub fn latency(&self) -> usize {
        self.limit[0].latency() + self.find[0].hist.len() / 4
    }
    pub fn set_ceiling_db(&mut self, db: f32) {
        self.ceiling = db_to_lin(db);
        self.limit.iter_mut().for_each(|l| l.set_ceiling_db(db));
    }
    pub fn set_release_ms(&mut self, ms: f32) {
        self.limit.iter_mut().for_each(|l| l.set_release_ms(ms));
    }
    /// Deeper of the two sides, 0 or negative.
    pub fn gain_db(&self) -> f32 {
        self.limit[0].gain_db().min(self.limit[1].gain_db())
    }
    #[inline]
    pub fn tick(&mut self, x: [f32; 2], link: f32) -> [f32; 2] {
        let d = self.latency();
        let care = self.care * self.ceiling;
        let p: [f32; 2] = std::array::from_fn(|k| self.find[k].tick(x[k], &self.table, care));
        std::array::from_fn(|k| {
            let key = p[k].max(p[1 - k] * link);
            self.limit[k].tick(key, key);
            self.line[k].push(x[k]);
            let y = self.line[k].read(d);
            let g = self.limit[k].gain_db();
            if g == 0.0 { y } else { (y * db_to_lin(g)).clamp(-self.ceiling, self.ceiling) }
        })
    }
}
