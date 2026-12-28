//! Copied from the Sway plugin of this suite; only the way the wanted length is handed over differs, see NOTES.md.
//!
//! A bucket-brigade delay between two continuous-time filters.
//!
//! Method: M. Holters and J. Parker, "A Combined Model for a Bucket Brigade Device and its Input
//! and Output Filters", DAFx-18. Each filter is a sum of first-order modes `R / (s - P)`. A mode
//! can be evaluated at any instant between two samples, so audio is taken into and out of the
//! chain exactly when its clock ticks, whatever the clock does, with no oversampling. The clock is
//! what gets modulated, as in the hardware. Filter values are those of the 256-stage chorus in
//! Inputs/research/04_dsp.md section 18, scaled in frequency by `set_tone`.

use ct_dsp::util::flush;

/// Values as published in jpcima/bbd-delay-experimental, Boost Software License 1.0
/// (https://www.boost.org/LICENSE_1_0.txt); no code was taken from it.
/// Residue and pole per mode, in rad/s. The first is real; the others stand for conjugate pairs.
const IN: [[f64; 4]; 3] = [[251_589.0, 0.0, -46_580.0, 0.0], [-130_428.0, -4165.0, -55_482.0, 25_082.0], [4634.0, -22_873.0, -26_292.0, -59_437.0]];
const OUT: [[f64; 4]; 3] = [[5092.0, 0.0, -176_261.0, 0.0], [11_256.0, -99_566.0, -51_468.0, 21_437.0], [-13_802.0, -24_606.0, -26_276.0, -59_699.0]];
/// The pair is 3 dB down here when not scaled (computed, both filters in series).
pub const NATURAL_HZ: f32 = 5400.0;
/// Clock of the unscaled chain at the middle of its sweep.
const CLOCK: f64 = 45_000.0;
const GRID: usize = 128;

type C = (f64, f64);
fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn div(a: C, b: C) -> C {
    let n = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / n, (a.1 * b.0 - a.0 * b.1) / n)
}
fn exp(a: C) -> C {
    let (s, c) = a.1.sin_cos();
    (a.0.exp() * c, a.0.exp() * s)
}

/// Mode gains tabulated over the fraction of a sample at which a tick falls. Shared by all lines.
pub struct Filters {
    sr: f64,
    step_in: [C; 3],
    step_out: [C; 3],
    gain_in: [[C; GRID + 1]; 3],
    gain_out: [[C; GRID + 1]; 3],
    clock: f64,
}
impl Filters {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            step_in: [(0.0, 0.0); 3],
            step_out: [(0.0, 0.0); 3],
            gain_in: [[(0.0, 0.0); GRID + 1]; 3],
            gain_out: [[(0.0, 0.0); GRID + 1]; 3],
            clock: CLOCK,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr as f64;
    }
    /// Moves the corner of the filter pair to `hz` and the clock along with it.
    pub fn set_tone(&mut self, hz: f32) {
        let scale = (hz / NATURAL_HZ) as f64;
        let ts = scale / self.sr;
        self.clock = CLOCK * scale.clamp(0.75, 2.0);
        let dc = |t: &[[f64; 4]; 3]| -> f64 {
            t.iter().enumerate().map(|(m, [a, b, c, d])| -div((*a, *b), (*c, *d)).0 * if m == 0 { 1.0 } else { 2.0 }).sum()
        };
        let (dc_in, dc_out) = (dc(&IN), dc(&OUT));
        for m in 0..3 {
            let pair = if m == 0 { 1.0 } else { 2.0 };
            let ([ra, rb, pa, pb], [qa, qb, oa, ob]) = (IN[m], OUT[m]);
            self.step_in[m] = exp((pa * ts, pb * ts));
            self.step_out[m] = exp((oa * ts, ob * ts));
            let (di, d_o) = (exp((pa * ts / GRID as f64, pb * ts / GRID as f64)), exp((oa * ts / GRID as f64, ob * ts / GRID as f64)));
            let g = pair * ts / dc_in;
            let mut a = (ra * g, rb * g);
            let h = div((qa, qb), (oa, ob));
            let mut b = (h.0 * pair / dc_out, h.1 * pair / dc_out);
            for k in 0..=GRID {
                self.gain_in[m][k] = a;
                self.gain_out[m][GRID - k] = b;
                a = mul(a, di);
                b = mul(b, d_o);
            }
        }
    }
    /// Stages needed for `seconds` of delay at the resting clock.
    pub fn stages(&self, seconds: f64) -> f64 {
        (seconds * self.clock).round().max(8.0)
    }
}

pub struct Bucket {
    cells: Vec<f32>,
    write: usize,
    /// Glides to a whole number, so that turning the delay knob does not step.
    stages: f64,
    phase: f64,
    x: [C; 3],
    y: [C; 3],
    held: f64,
}
impl Bucket {
    const CELLS: usize = 8192;
    pub fn new() -> Self {
        Self { cells: vec![], write: 0, stages: 0.0, phase: 0.0, x: [(0.0, 0.0); 3], y: [(0.0, 0.0); 3], held: 0.0 }
    }
    pub fn prepare(&mut self) {
        self.cells = vec![0.0; Self::CELLS];
    }
    pub fn reset(&mut self) {
        self.cells.fill(0.0);
        (self.stages, self.phase, self.held) = (0.0, 0.0, 0.0);
        (self.x, self.y) = ([(0.0, 0.0); 3], [(0.0, 0.0); 3]);
    }
    /// One sample. `delay` is where the sweep is now, in seconds, and `want` the stages for where it rests, see
    /// [`Filters::stages`]: rounding is slow, and once per chunk is enough.
    /// `cell` is applied to every charge on its way in.
    #[inline]
    pub fn tick(&mut self, f: &Filters, x: f32, delay: f64, want: f64, mut cell: impl FnMut(f32) -> f32) -> f32 {
        if self.stages == 0.0 {
            self.stages = want;
        }
        self.stages += (want - self.stages) * (30.0 / f.sr).min(1.0);
        if (want - self.stages).abs() < 1e-3 {
            self.stages = want;
        }
        for m in 0..3 {
            let s = mul(self.x[m], f.step_in[m]);
            self.x[m] = (flush(s.0 + x as f64), flush(s.1));
            let s = mul(self.y[m], f.step_out[m]);
            self.y[m] = (flush(s.0), flush(s.1));
        }
        let inc = (self.stages / delay.max(1e-4) / f.sr).min(12.0);
        self.phase += inc;
        while self.phase >= 1.0 {
            self.phase -= 1.0;
            // Fraction of this sample at which the clock ticked.
            let d = (1.0 - (self.phase / inc).clamp(0.0, 1.0)) * GRID as f64;
            let (k, t) = ((d as usize).min(GRID - 1), d - (d as usize).min(GRID - 1) as f64);
            let at = |g: &[C; GRID + 1]| (g[k].0 + t * (g[k + 1].0 - g[k].0), g[k].1 + t * (g[k + 1].1 - g[k].1));
            let whole = self.stages as usize;
            let part = (self.stages - whole as f64) as f32;
            let get = |n: usize| self.cells[self.write.wrapping_sub(n) & (Self::CELLS - 1)];
            let old = get(whole - 1);
            let read = (old + part * (get(whole) - old)) as f64;
            let step = read - self.held;
            self.held = read;
            let mut v = 0.0;
            for m in 0..3 {
                let (g, h) = (at(&f.gain_in[m]), at(&f.gain_out[m]));
                v += self.x[m].0 * g.0 - self.x[m].1 * g.1;
                self.y[m].0 += h.0 * step;
                self.y[m].1 += h.1 * step;
            }
            self.write = (self.write + 1) & (Self::CELLS - 1);
            self.cells[self.write] = cell(v as f32);
        }
        (self.held + self.y[0].0 + self.y[1].0 + self.y[2].0) as f32
    }
}
