//! Convolution without added delay. The first 64 samples of the response run as a direct filter,
//! the rest in three sizes of FFT block, each starting late enough that its work can be spread
//! evenly over time (W. G. Gardner, "Efficient Convolution without Input-Output Delay", JAES 1995).
//! Two responses can be loaded, so a new one fades in while the old one is still running.

use realfft::num_complex::Complex;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

type C32 = Complex<f32>;
const HEAD: usize = 64;
/// Samples over which the direct filter fades to a new response.
const HEAD_FADE: usize = 1024;
/// Partitions multiplied per step of spread work: about as much work as one of the transforms.
const STRIDE: usize = 4;

/// One block length: partitions of `n` samples covering the response from `start` on.
struct Stage {
    n: usize,
    start: usize,
    parts: usize,
    /// Work is spread over the block after the one it belongs to.
    spread: bool,
    fwd: Arc<dyn RealToComplex<f32>>,
    inv: Arc<dyn ComplexToReal<f32>>,
    scratch: Vec<C32>,
    time: Vec<f32>,
    input: [Vec<f32>; 2],
    frame: [Vec<f32>; 2],
    /// Past input spectra, newest at `at`.
    x: [Vec<C32>; 2],
    at: usize,
    /// Consecutive spectra written since reset, starting with the newest.
    valid: usize,
    h: [[Vec<C32>; 2]; 2],
    used: [usize; 2],
    acc: [[Vec<C32>; 2]; 2],
    /// Output blocks: [playing or next][response][channel].
    out: [[[Vec<f32>; 2]; 2]; 2],
    /// Fade of each output block: start and step of the new response's share.
    fade: [(f32, f32); 2],
    pos: usize,
    step: usize,
    live: usize,
    want: bool,
    fading: usize,
    fades: usize,
}

impl Stage {
    fn new(n: usize, start: usize, parts: usize, spread: bool, plan: &mut RealFftPlanner<f32>) -> Self {
        let (fwd, inv) = (plan.plan_fft_forward(2 * n), plan.plan_fft_inverse(2 * n));
        let bins = n + 1;
        let real = |k: usize| vec![0.0f32; k];
        let cplx = |k: usize| vec![C32::default(); k];
        Self {
            n,
            start,
            parts,
            spread,
            scratch: cplx(fwd.get_scratch_len().max(inv.get_scratch_len())),
            fwd,
            inv,
            time: real(2 * n),
            input: [real(2 * n), real(2 * n)],
            frame: [real(2 * n), real(2 * n)],
            x: [cplx(parts * bins), cplx(parts * bins)],
            at: 0,
            valid: 0,
            h: std::array::from_fn(|_| [cplx(parts * bins), cplx(parts * bins)]),
            used: [0; 2],
            acc: std::array::from_fn(|_| [cplx(bins), cplx(bins)]),
            out: std::array::from_fn(|_| std::array::from_fn(|_| [real(n), real(n)])),
            fade: [(0.0, 0.0); 2],
            pos: 0,
            step: usize::MAX,
            live: 0,
            want: false,
            fading: 0,
            fades: HEAD_FADE.div_ceil(n),
        }
    }
    fn reset(&mut self, start: usize) {
        self.input.iter_mut().for_each(|v| v.fill(0.0));
        // The next turn replaces the entire FFT frame. Do not clear eight
        // seconds of spectra when a mode fades out on the audio thread.
        self.valid = 0;
        self.out.iter_mut().flatten().flatten().for_each(|v| v.fill(0.0));
        self.pos = start % self.n;
        self.step = usize::MAX;
    }
    /// Loads partition `p` of response `set` from `n` samples.
    fn load(&mut self, set: usize, ch: usize, p: usize, seg: &[f32]) {
        let (n, bins) = (self.n, self.n + 1);
        let scale = 0.5 / n as f32;
        for (t, s) in self.time.iter_mut().zip(seg.iter().map(|s| s * scale).chain(std::iter::repeat(0.0))) {
            *t = s;
        }
        let out = &mut self.h[set][ch][p * bins..(p + 1) * bins];
        let _ = self.fwd.process_with_scratch(&mut self.time, out, &mut self.scratch);
        debug_assert!(seg.len() == n);
    }
    /// Steps of work per block: two transforms in, the products, up to four transforms out.
    fn steps(&self) -> usize {
        2 + 2 * self.parts.div_ceil(STRIDE) + 4
    }
    fn work(&mut self, step: usize) {
        let (n, bins) = (self.n, self.n + 1);
        let both = self.fading > 0;
        let on = |set: usize| both || set == self.live;
        let runs = self.parts.div_ceil(STRIDE);
        if step < 2 {
            let x = &mut self.x[step][self.at * bins..(self.at + 1) * bins];
            let _ = self.fwd.process_with_scratch(&mut self.frame[step], x, &mut self.scratch);
        } else if step < 2 + 2 * runs {
            let (ch, run) = ((step - 2) % 2, (step - 2) / 2);
            for set in (0..2).filter(|s| on(*s)) {
                if run == 0 {
                    self.acc[set][ch].fill(C32::default());
                }
                for p in run * STRIDE..((run + 1) * STRIDE).min(self.used[set]).min(self.valid) {
                    let q = (self.at + p) % self.parts;
                    let x = &self.x[ch][q * bins..(q + 1) * bins];
                    let h = &self.h[set][ch][p * bins..(p + 1) * bins];
                    for ((a, x), h) in self.acc[set][ch].iter_mut().zip(x).zip(h) {
                        a.re += x.re * h.re - x.im * h.im;
                        a.im += x.re * h.im + x.im * h.re;
                    }
                }
            }
        } else {
            let (set, ch) = ((step - 2 - 2 * runs) / 2, (step - 2 - 2 * runs) % 2);
            if on(set) {
                let acc = &mut self.acc[set][ch];
                // The transform insists on real first and last bins.
                acc[0].im = 0.0;
                acc[n].im = 0.0;
                let _ = self.inv.process_with_scratch(acc, &mut self.time, &mut self.scratch);
                self.out[1][set][ch].copy_from_slice(&self.time[n..]);
            }
        }
    }
    /// Finishes the running block and starts the next one.
    fn turn(&mut self) {
        let total = self.steps();
        if self.spread {
            while self.step < total {
                self.work(self.step);
                self.step += 1;
            }
            self.close();
        }
        for (f, i) in self.frame.iter_mut().zip(&mut self.input) {
            f.copy_from_slice(i);
            i.copy_within(self.n.., 0);
        }
        self.at = (self.at + self.parts - 1) % self.parts;
        // Both forward transforms always precede the first product step.
        self.valid = (self.valid + 1).min(self.parts);
        if self.want && self.fading == 0 {
            self.want = false;
            self.fading = self.fades;
        }
        self.step = 0;
        if !self.spread {
            (0..total).for_each(|s| self.work(s));
            self.close();
        }
        self.pos = 0;
    }
    /// Hands the finished block to the output.
    fn close(&mut self) {
        let [a, b] = &mut self.out;
        std::mem::swap(a, b);
        let from = if self.live == 0 { 0.0 } else { 1.0 };
        let sign = 1.0 - 2.0 * from;
        if self.fading > 0 && self.step != usize::MAX {
            let k = (self.fades - self.fading) as f32;
            let one = sign / self.fades as f32;
            self.fade[0] = (from + k * one, one / self.n as f32);
            self.fading -= 1;
            if self.fading == 0 {
                self.live = 1 - self.live;
            }
        } else {
            self.fade[0] = (from, 0.0);
        }
    }
    #[inline]
    fn tick(&mut self, x: [f32; 2]) -> [f32; 2] {
        let k = self.pos;
        let (from, slope) = self.fade[0];
        let w = from + slope * k as f32;
        let o = &self.out[0];
        let y = [0, 1].map(|c| {
            if slope == 0.0 {
                o[if from > 0.5 { 1 } else { 0 }][c][k]
            } else {
                o[0][c][k] + w * (o[1][c][k] - o[0][c][k])
            }
        });
        self.input[0][self.n + k] = x[0];
        self.input[1][self.n + k] = x[1];
        self.pos += 1;
        if self.spread && self.step < self.steps() && self.pos * self.steps() >= (self.step + 1) * self.n {
            self.work(self.step);
            self.step += 1;
        }
        if self.pos == self.n {
            self.turn();
        }
        y
    }
    fn busy(&self) -> bool {
        self.want || self.fading > 0
    }
}

pub struct Convolver {
    head: [[[f32; HEAD]; 2]; 2],
    /// Last inputs, written twice so that any 64 in a row are contiguous.
    line: [[f32; 2 * HEAD]; 2],
    at: usize,
    live: usize,
    fade: usize,
    stages: Vec<Stage>,
    seg: [Vec<f32>; 2],
    len: usize,
    /// Samples into a block after a reset.
    pub start: usize,
}

impl Convolver {
    pub fn new() -> Self {
        Self {
            head: [[[0.0; HEAD]; 2]; 2],
            line: [[0.0; 2 * HEAD]; 2],
            at: 0,
            live: 0,
            fade: 0,
            stages: vec![],
            seg: [vec![], vec![]],
            len: 0,
            start: 0,
        }
    }
    /// Allocates for responses of up to `seconds`.
    pub fn prepare(&mut self, sr: f32, seconds: f32) {
        let k = ((sr / 48_000.0).round() as usize).clamp(1, 4).next_power_of_two();
        let (mid, long) = (512 * k, 4096 * k);
        let mut plan = RealFftPlanner::new();
        let tail = (((seconds * sr) as usize).saturating_sub(2 * long)).div_ceil(long).max(1);
        self.stages = vec![
            Stage::new(HEAD, HEAD, 2 * mid / HEAD - 1, false, &mut plan),
            Stage::new(mid, 2 * mid, 2 * long / mid - 2, true, &mut plan),
            Stage::new(long, 2 * long, tail, true, &mut plan),
        ];
        self.seg = [vec![0.0; long], vec![0.0; long]];
        self.len = 2 * long + tail * long;
        (self.live, self.fade) = (0, 0);
        self.head = [[[0.0; HEAD]; 2]; 2];
        self.reset();
    }
    /// Silences the engine and keeps the responses.
    pub fn reset(&mut self) {
        self.line = [[0.0; 2 * HEAD]; 2];
        self.at = 0;
        self.stages.iter_mut().for_each(|s| s.reset(self.start));
    }
    /// Longest response in samples.
    pub fn capacity(&self) -> usize {
        self.len
    }
    /// False while a fade is still using the spare response.
    pub fn ready(&self) -> bool {
        self.fade == 0 && !self.stages.iter().any(Stage::busy)
    }
    /// Size of the partition that holds sample `t`, which must be the first of one.
    pub fn partition(&self, t: usize) -> usize {
        self.stages.iter().rev().find(|s| t >= s.start).map_or(HEAD, |s| s.n)
    }
    /// Where to write the partition starting at `t`, before [`Self::commit`].
    pub fn segment(&mut self) -> &mut [Vec<f32>; 2] {
        &mut self.seg
    }
    /// Loads the segment into the spare response. The caller goes through all partitions in order.
    pub fn commit(&mut self, t: usize) {
        (0..2).for_each(|c| self.load(t, c));
    }
    /// The same for one channel, to divide the work.
    pub fn load(&mut self, t: usize, c: usize) {
        let set = 1 - self.live;
        if t == 0 {
            self.head[set][c].copy_from_slice(&self.seg[c][..HEAD]);
            self.stages.iter_mut().for_each(|s| s.used[set] = 0);
            return;
        }
        if let Some(s) = self.stages.iter_mut().rev().find(|s| t >= s.start) {
            let p = (t - s.start) / s.n;
            s.load(set, c, p, &self.seg[c][..s.n]);
            s.used[set] = p + 1;
        }
    }
    /// Fades over to the response just loaded, or jumps to it with `now`.
    pub fn switch(&mut self, now: bool) {
        for s in &mut self.stages {
            if now {
                s.live = 1 - s.live;
                let w = s.live as f32;
                s.fade = [(w, 0.0); 2];
            } else {
                s.want = true;
            }
        }
        if now {
            self.live = 1 - self.live;
        } else {
            self.fade = HEAD_FADE;
        }
    }
    #[inline]
    pub fn tick(&mut self, x: [f32; 2]) -> [f32; 2] {
        self.at = (self.at + HEAD - 1) % HEAD;
        for (l, x) in self.line.iter_mut().zip(x) {
            l[self.at] = x;
            l[self.at + HEAD] = x;
        }
        let run = |set: usize, c: usize| {
            let x = &self.line[c][self.at..self.at + HEAD];
            let mut acc = [0.0f32; 4];
            for (x, h) in x.chunks_exact(4).zip(self.head[set][c].chunks_exact(4)) {
                for k in 0..4 {
                    acc[k] += x[k] * h[k];
                }
            }
            acc.iter().sum::<f32>()
        };
        let mut y = [run(self.live, 0), run(self.live, 1)];
        if self.fade > 0 {
            let w = 1.0 - self.fade as f32 / HEAD_FADE as f32;
            for (c, y) in y.iter_mut().enumerate() {
                *y += w * (run(1 - self.live, c) - *y);
            }
            self.fade -= 1;
            if self.fade == 0 {
                self.live = 1 - self.live;
            }
        }
        for s in &mut self.stages {
            let v = s.tick(x);
            y[0] += v[0];
            y[1] += v[1];
        }
        y
    }
}
