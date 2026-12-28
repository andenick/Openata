//! The duck: a clock or a trigger, a curve, and one or two bands to turn down.

use crate::*;
use ct_core::viz::CURVE;
use ct_dsp::dynamics::TransientDetector;
use ct_dsp::filter::{LinkwitzRiley4, Svf, SvfMode};
use ct_dsp::util::{OnePoleSmoother, lerp, smoothstep};

/// Rounds the corners of the curve, and any jump of the playhead.
const ROUND_MS: f32 = 0.7;

/// One duck, with time as a fraction of the cycle. 1 is fully down, 0 is untouched.
#[derive(Clone, Copy)]
pub struct Shape {
    /// Where the recovery starts and ends.
    pub hold: f32,
    pub length: f32,
    /// Exponent of the recovery: under 1 comes back early, over 1 late.
    pub bend: f32,
    /// Length of the drop. On a clock it ends on the beat; on a trigger it starts there.
    pub drop: f32,
    /// A clocked drop ends this much early, because the corner rounding lags behind.
    lead: f32,
}
impl Shape {
    pub fn new(length: f32, hold: f32, shape: f32, drop_ms: f32, cycle_ms: f32) -> Self {
        Self {
            hold: hold * length,
            length,
            bend: bend_of(shape),
            drop: (drop_ms / cycle_ms).clamp(1e-4, 0.5),
            lead: (3.0 * ROUND_MS / cycle_ms).min(0.1),
        }
    }
    pub fn recovery(&self, u: f32) -> f32 {
        if u <= self.hold {
            return 1.0;
        }
        let r = ((u - self.hold) / (self.length - self.hold).max(1e-4)).min(1.0);
        1.0 - (0.5 * (r + smoothstep(r))).powf(self.bend)
    }
    /// On a clock the next drop is known in advance.
    pub fn clocked(&self, u: f32) -> f32 {
        let d = self.recovery(u);
        let s = (u + self.lead - (1.0 - self.drop)) / self.drop;
        if s > 0.0 { lerp(d, 1.0, smoothstep(s.min(1.0))) } else { d }
    }
}
/// -1..=1 to an exponent of 0.25..=4.
pub fn bend_of(shape: f32) -> f32 {
    4f32.powf(shape)
}

pub struct Pump {
    sr: f32,
    first: bool,
    /// Cycle fraction since the last trigger; past 1 nothing happens until the next one.
    since: f32,
    /// How far down the gain was when the trigger came.
    from: f32,
    /// Samples until a trigger that Offset holds back.
    wait: f32,
    free: f64,
    duck: OnePoleSmoother,
    split: [LinkwitzRiley4; 2],
    split_on: OnePoleSmoother,
    key_cut: [Svf; 2],
    hits: TransientDetector,
    bin: usize,
    peaks: [f32; 3],
    hit_count: f32,
}

impl Pump {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            first: true,
            since: 9.0,
            from: 0.0,
            wait: -1.0,
            free: 0.0,
            duck: OnePoleSmoother::new(0.0),
            split: [LinkwitzRiley4::new(), LinkwitzRiley4::new()],
            split_on: OnePoleSmoother::new(0.0),
            key_cut: [Svf::new(), Svf::new()],
            hits: TransientDetector::new(),
            bin: 0,
            peaks: [0.0; 3],
            hit_count: 0.0,
        }
    }
}

impl Processor for Pump {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.split.iter_mut().for_each(|s| s.prepare(sr));
        self.split_on.prepare(sr, 8.0);
        self.key_cut.iter_mut().for_each(|s| s.prepare(sr));
        self.hits.prepare(sr);
        self.duck.prepare(sr, ROUND_MS);
        self.reset();
    }
    fn reset(&mut self) {
        self.split.iter_mut().for_each(|s| s.reset());
        self.key_cut.iter_mut().for_each(|s| s.reset());
        self.hits.reset();
        (self.since, self.from, self.wait, self.free) = (9.0, 0.0, -1.0, 0.0);
        (self.peaks, self.bin, self.hit_count) = ([0.0; 3], 0, 0.0);
        self.first = true;
    }
    fn tail(&self) -> f32 {
        0.1
    }

    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let sr = self.sr;
        let key = c.sidechain;
        let trigger = match c.choice(TRIGGER) {
            SIDECHAIN if key.is_none() => BEAT,
            t => t,
        };
        let beats = sync::in_meter(c.choice(RATE), c.transport.beats_per_bar);
        let seconds = if trigger == FREE { c.get(FREE_MS) / 1000.0 } else { (beats * 60.0 / c.transport.bpm) as f32 };
        let shape = Shape::new(c.get(LENGTH), c.get(HOLD), c.get(SHAPE), c.get(DROP), seconds * 1000.0);
        let step = 1.0 / (seconds * sr);
        let offset = c.get(OFFSET) / 1000.0;
        let offset_beats = offset as f64 * c.transport.bpm / 60.0;

        if c.changed(SPLIT) {
            self.split.iter_mut().for_each(|s| s.set_freq(c.get(SPLIT)));
        }
        if self.first || c.changed(KEY_CUT) {
            let hz = c.get(KEY_CUT).min(0.45 * sr);
            self.key_cut[0].set(SvfMode::Lowpass, hz, 0.541, 0.0);
            self.key_cut[1].set(SvfMode::Lowpass, hz, 1.307, 0.0);
        }
        self.hits.set_sensitivity(5.0, c.get(KEY_LEVEL));
        let (mut amount, mut highs) = (c.ramp(AMOUNT), c.ramp(HIGHS));
        let two_bands = (c.get(HIGHS) < 0.999) as u8 as f32;
        if self.first {
            self.split_on.reset(two_bands);
        }
        let mut position = 0.0;

        for i in 0..c.n {
            let side = key.map_or(0.0, |(a, b)| 0.5 * (a[i] + b[i]));
            let (u, target) = match trigger {
                SIDECHAIN => {
                    let k = self.key_cut.iter_mut().fold(side, |x, f| f.tick(x));
                    if self.hits.tick(k).onset {
                        self.wait = offset.max(0.0) * sr;
                        self.hit_count += 1.0;
                    }
                    if self.wait >= 0.0 {
                        self.wait -= 1.0;
                        if self.wait < 0.0 {
                            (self.since, self.from) = (0.0, self.duck.value());
                        }
                    }
                    self.since = (self.since + step).min(9.0);
                    let u = self.since;
                    let d = if u < shape.drop {
                        lerp(self.from, 1.0, smoothstep(u / shape.drop))
                    } else {
                        shape.recovery(u - shape.drop)
                    };
                    (u, d)
                }
                FREE => {
                    self.free = (self.free + step as f64).fract();
                    (self.free as f32, shape.clocked(self.free as f32))
                }
                _ => {
                    let at = c.beat_at(i);
                    let u = ((at - offset_beats) / beats).rem_euclid(1.0) as f32;
                    ((at / beats).rem_euclid(1.0) as f32, shape.clocked(u))
                }
            };
            if self.first {
                self.duck.reset(target);
                self.first = false;
            }
            let d = self.duck.tick(target);
            let a = amount.tick();
            let (g, gh) = (1.0 - a * d, 1.0 - a * d * highs.tick());
            let on = self.split_on.tick(two_bands);
            let was = l[i].abs().max(r[i].abs());
            for (x, split) in [&mut l[i], &mut r[i]].into_iter().zip(&mut self.split) {
                let (low, high) = split.tick(*x);
                // With both bands moving together the splitter is out of the path, phase and all.
                *x = lerp(*x * g, low * g + high * gh, on);
            }
            position = u;

            // The picture is folded onto one cycle, so it stands still like a triggered scope.
            let p = [was, l[i].abs().max(r[i].abs()), side.abs()];
            if u < 1.0 {
                let bin = (u * CURVE as f32) as usize;
                if bin != self.bin {
                    let mut b = self.bin;
                    // Short cycles skip bins; fill them all.
                    loop {
                        for (k, v) in self.peaks.iter().enumerate() {
                            c.viz.set_curve(k, b, *v);
                        }
                        b = (b + 1) % CURVE;
                        if b == bin || trigger == SIDECHAIN && bin < self.bin {
                            break;
                        }
                    }
                    self.bin = bin;
                    self.peaks = [0.0; 3];
                }
                for (m, v) in self.peaks.iter_mut().zip(p) {
                    *m = m.max(v);
                }
            }
        }
        c.viz.set(0, 20.0 * (1.0 - c.get(AMOUNT) * self.duck.value()).max(1e-4).log10());
        c.viz.set(1, 20.0 * (1.0 - c.get(AMOUNT)).max(1e-4).log10());
        c.viz.set(2, seconds * 1000.0);
        c.viz.set(3, if c.choice(TRIGGER) == SIDECHAIN { 1.0 + key.is_none() as u8 as f32 } else { 0.0 });
        c.viz.set(4, self.hit_count);
        c.viz.set(5, position.min(1.0));
    }
}
