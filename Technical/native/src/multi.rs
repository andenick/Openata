//! Twelve performance effects sharing a pair of interpolated delay lines.
use super::*;
use ct_core::Ctx;
use std::f32::consts::TAU;
pub fn param(id: &'static str, name: &'static str) -> P {
    match id {
        "tone" | "weight" => P::bipolar(id, name, 0.),
        "mix" => P::pct(id, name, 0.55),
        "beat" => P::choice(id, name, &["1/16", "1/8", "1/4", "1/2", "Bar", "2 bars", "4 bars"], 2),
        "output" => P::db(id, name, -36., 12., 0.),
        "keep_below" => P::db(id, name, -30., 0., -1.),
        "width" => P::lin(id, name, 0., 2., 1.),
        "level_match" => P::toggle(id, name, true),
        "push_over" => P::lin(id, name, 0., 8., 0.).unit(ct_core::Unit::Sec),
        "duck" => P::pct(id, name, 0.),
        "step_1" | "step_5" => P::pct(id, name, 1.),
        x if x.starts_with("step_") => P::pct(id, name, 0.35),
        _ => P::pct(id, name, 0.42),
    }
}
#[derive(Default)]
pub struct Line {
    ring: Vec<f32>,
    head: usize,
}
impl Line {
    pub fn prepare(&mut self, sr: f32) {
        self.ring.resize((sr * 4.) as usize + 2, 0.);
        self.clear();
    }
    pub fn clear(&mut self) {
        self.ring.fill(0.);
        self.head = 0;
    }
    pub fn tap(&self, delay: f32) -> f32 {
        let n = self.ring.len();
        let d = delay.clamp(1., (n - 2) as f32);
        let j = (self.head + n - d as usize) % n;
        self.ring[j] + d.fract() * (self.ring[(j + n - 1) % n] - self.ring[j])
    }
    pub fn put(&mut self, x: f32) {
        self.ring[self.head] = x;
        self.head = (self.head + 1) % self.ring.len();
    }
    fn shift(&self, phase: f32, size: f32) -> f32 {
        let b = (phase + 0.5).fract();
        let w = 0.5 - 0.5 * (TAU * phase).cos();
        w * self.tap(1. + phase * size) + (1. - w) * self.tap(1. + b * size)
    }
}
#[derive(Default)]
struct Multi {
    lines: [Line; 2],
    low: [f32; 2],
    bass: [f32; 2],
    phase: f32,
    age: f32,
    env: f32,
    power: [f32; 2],
    last: usize,
    ramp: f32,
    prev: [f32; 2],
    head: [f32; 2],
}
pub fn new() -> Box<dyn Processor> {
    Box::<Multi>::default()
}
impl Processor for Multi {
    fn prepare(&mut self, sr: f32) {
        for l in &mut self.lines {
            l.prepare(sr);
        }
        self.reset();
    }
    fn reset(&mut self) {
        let lines = std::mem::take(&mut self.lines);
        *self = Self {
            lines,
            ..Default::default()
        };
        for l in &mut self.lines {
            l.clear();
        }
    }
    fn tail(&self) -> f32 {
        28.
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let mode = c.choice(8);
        if self.last != mode {
            self.age = 0.;
            self.ramp = 1.;
            self.prev = self.head;
            self.last = mode;
        }
        let period = 0.25 * 2f32.powi(c.choice(11) as i32);
        let gain = 10f32.powf(c.get(9) * 0.05);
        let limit = 10f32.powf(c.get(12) * 0.05);
        let k = 1. - (-TAU * 4000. * (c.get(1) * 2.).exp2() / c.sr).exp();
        for i in 0..c.n {
            self.age += 1. / c.sr;
            let push = c.get(0) * (self.age / c.get(10).max(0.00001)).min(1.);
            let motion = c.get(3);
            self.phase = (self.phase + (0.13 + motion * 3.) / c.sr).fract();
            let beat = (c.beat_at(i) as f32 / period).rem_euclid(8.);
            let step = c.get(16 + beat as usize);
            let input = [l[i], r[i]];
            self.env = (self.env * (1. - 12. / c.sr)).max(l[i].abs().max(r[i].abs()));
            let mut wet = [0.; 2];
            for ch in 0..2 {
                let x = input[ch];
                let p = (self.phase + ch as f32 * 0.23 * c.get(14)).fract();
                let wave = (TAU * p).sin();
                let line = &mut self.lines[ch];
                let echo = line.tap((0.04 + 0.48 * c.get(5)) * c.sr);
                let grain = line.shift((self.age * (0.5 + 7. * motion)).fract(), c.sr * (0.02 + c.get(5) * 0.12));
                let voice = match mode {
                    0 => line.tap(c.sr * (0.012 + 0.006 * wave * push)) + 0.45 * line.tap(c.sr * (0.021 - 0.008 * wave)),
                    1 => line.shift(1. - (self.age * 20.).fract(), c.sr * 0.05) + echo * 0.4,
                    2 => line.tap(c.sr / ((110. + 55. * ch as f32) * (1. + 0.005 * wave))) * 0.75 + grain * 0.4,
                    3 => grain + line.shift(p, c.sr * (0.12 + 0.13 * push)) * 0.7,
                    4 => (x + push * line.tap(c.sr * (0.006 + wave * 0.002))) * 1.8,
                    5 => x * (1. + push * 4. * (-beat.fract() * 14.).exp()) + echo,
                    6 | 7 => line.shift(if mode == 6 { 1. - p } else { p }, c.sr * (0.04 + push * 0.15)),
                    8 => x * ((1. - push) + step * push),
                    9 => x * (TAU * self.age * (50. + push * 450.)).sin() + 0.5 * line.tap(c.sr / 397.),
                    10 => x * 6. + push * grain,
                    _ => {
                        let q = 256. / (1. + push * 31.);
                        (x * q).round() / q - self.bass[ch]
                    }
                };
                let fb = if mode == 2 { voice * 0.88 } else { echo * (0.15 + 0.73 * c.get(5)) };
                line.put((x + fb).tanh());
                self.bass[ch] += (x - self.bass[ch]) * 900. / c.sr;
                let w = voice * (0.5 + push) + echo * c.get(4) + self.bass[ch] * c.get(6);
                self.low[ch] += k * (w - self.low[ch]);
                wet[ch] = (self.low[ch] * (1. + c.get(2) * 5.)).tanh();
            }
            let mid = 0.5 * (wet[0] + wet[1]);
            for (e, v) in self.power.iter_mut().zip([input, wet]) {
                *e += (v[0] * v[0] + v[1] * v[1] - *e) * 4. / c.sr;
            }
            let matched = if c.on(15) {
                ((self.power[0] + 0.001) / (self.power[1] + 0.001)).sqrt().clamp(0.25, 3.)
            } else {
                1.
            };
            for ch in 0..2 {
                let w = (mid + (wet[ch] - mid) * c.get(14)) * matched / (1. + self.env * c.get(13) * 6.);
                let y = (input[ch] + (w - input[ch]) * c.get(7)) * gain;
                self.head[ch] = y.clamp(-limit, limit) * (1. - self.ramp) + self.prev[ch] * self.ramp;
            }
            self.ramp = (self.ramp - 1. / (c.sr * 0.01)).max(0.);
            l[i] = self.head[0];
            r[i] = self.head[1];
        }
    }
}
