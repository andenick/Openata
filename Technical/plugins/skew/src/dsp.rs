use crate::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::dynamics::{Detector, EnvelopeFollower};
use ct_dsp::filter::{LinkwitzRiley4, OnePole};
use ct_dsp::osc::{Lfo, LfoShape};
use ct_dsp::pitch::FreqShifter;
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_dsp::util::{DcBlock, OnePoleSmoother, sin_turns};

/// Loop level above which feedback is turned down rather than clipped.
const CEILING: f32 = 0.7;
/// Longest loop in ms.
pub const MAX_MS: f32 = 2000.0;

struct Side {
    /// Runs at twice the rate, so partials pushed past the top are removed instead of folding back.
    os: Oversampler,
    quad: FreqShifter,
    phase: f64,
    split: LinkwitzRiley4,
    line: DelayLine,
    dry: DelayLine,
    low: DelayLine,
    dc: DcBlock,
    lp: OnePole,
    hp: OnePole,
}

pub struct Skew {
    sr: f32,
    side: [Side; 2],
    lfo: Lfo,
    env: EnvelopeFollower,
    follow: f32,
    time: OnePoleSmoother,
    next_tap: f32,
    crossfade: u32,
    late: OnePoleSmoother,
    low_on: OnePoleSmoother,
    ring: OnePoleSmoother,
    sign: OnePoleSmoother,
    loop_level: f32,
    first: bool,
    tone: OnePoleSmoother,
    edge: OnePoleSmoother,
    toned: f32,
}

impl Skew {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            side: std::array::from_fn(|_| Side {
                os: Oversampler::new(),
                quad: FreqShifter::new(),
                phase: 0.0,
                split: LinkwitzRiley4::new(),
                line: DelayLine::new(),
                dry: DelayLine::new(),
                low: DelayLine::new(),
                dc: DcBlock::new(),
                lp: OnePole::new(),
                hp: OnePole::new(),
            }),
            lfo: Lfo::new(0x536B_6577),
            env: EnvelopeFollower::new(Detector::Peak),
            follow: 0.0,
            time: OnePoleSmoother::new(1.0),
            next_tap: 0.0,
            crossfade: 0,
            late: OnePoleSmoother::new(0.0),
            low_on: OnePoleSmoother::new(0.0),
            ring: OnePoleSmoother::new(0.0),
            sign: OnePoleSmoother::new(1.0),
            loop_level: 0.0,
            first: true,
            tone: OnePoleSmoother::new(0.0),
            edge: OnePoleSmoother::new(21.0),
            toned: f32::NAN,
        }
    }
    /// Small adjustments still slide the read head. For a large jump, sweeping
    /// through the entire buffer would turn even a low note into a sharp chirp.
    /// Fade between two stationary taps instead. If the control keeps moving,
    /// finish this fade before picking the latest destination. Complementary
    /// weights keep a correlated pair from adding gain inside the feedback loop.
    fn taps(&mut self, goal: f32) -> (f32, f32, f32) {
        let old = self.time.value();
        let length = (self.sr * 0.016).round().max(1.0) as u32;
        if self.crossfade == 0 && (goal - old).abs() > 0.004 * self.sr {
            self.next_tap = goal;
            self.crossfade = length;
        }
        if self.crossfade != 0 {
            self.crossfade -= 1;
            let u = 1.0 - self.crossfade as f32 / length as f32;
            if self.crossfade == 0 {
                self.time.reset(self.next_tap);
            }
            return (old, self.next_tap, u * u * (3.0 - 2.0 * u));
        }
        let time = self.time.tick(goal);
        if (time - goal).abs() < 0.02 {
            self.time.reset(goal);
        }
        (self.time.value(), 0.0, 0.0)
    }
    fn delay_samples(&self, c: &Ctx) -> f32 {
        let ms = match c.choice(SYNC) {
            0 => c.get(DELAY) as f64,
            k => {
                let mut b = SYNC_BEATS[k - 1] * 60_000.0 / c.transport.bpm;
                while b > MAX_MS as f64 {
                    b *= 0.5;
                }
                b
            }
        };
        // Whole samples: a fractional delay would dull the sound a little on every round.
        (ms * 1e-3 * c.sr as f64).round().max(8.0) as f32
    }
}

impl Processor for Skew {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for s in &mut self.side {
            s.os.prepare(sr, 2, OversamplePhase::LowLatency);
            s.quad.prepare(2.0 * sr);
            s.split.prepare(sr);
            s.line.prepare(sr, MAX_MS + 5.0);
            s.dry.prepare(sr, 5.0);
            s.low.prepare(sr, 5.0);
            s.dc.prepare(sr);
            s.lp.prepare(sr);
            s.hp.prepare(sr);
        }
        self.lfo.prepare(sr);
        self.env.prepare(sr);
        self.env.set_times(3.0, 160.0);
        self.time.prepare(sr, 60.0);
        for s in [&mut self.late, &mut self.low_on, &mut self.ring, &mut self.sign, &mut self.tone, &mut self.edge] {
            s.prepare(sr, 15.0);
        }
        self.reset();
    }
    fn reset(&mut self) {
        for s in &mut self.side {
            s.os.reset();
            s.quad.reset();
            s.phase = 0.0;
            s.split.reset();
            s.line.reset();
            s.dry.reset();
            s.low.reset();
            s.dc.reset();
            s.lp.reset();
            s.hp.reset();
        }
        self.crossfade = 0;
        self.lfo.reset();
        self.env.reset();
        (self.first, self.loop_level, self.follow) = (true, 0.0, 0.0);
    }
    fn latency(&self) -> usize {
        self.side[0].os.latency()
    }
    fn tail(&self) -> f32 {
        20.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let lat = self.latency();
        let goal = self.delay_samples(c);
        let (ring, sign) = ((c.choice(DIRECTION) == 2) as u8 as f32, if c.choice(DIRECTION) == 1 { -1.0 } else { 1.0 });
        let late = c.on(LATE) as u8 as f32;
        let low = (c.get(LOW) > 20.5) as u8 as f32;
        if self.first {
            self.time.reset(goal);
            self.late.reset(late);
            self.low_on.reset(low);
            self.ring.reset(ring);
            self.sign.reset(sign);
            self.tone.reset(c.get(TONE));
            self.edge.reset(c.get(LOW).max(40.0));
            self.first = false;
        }
        if c.changed(LFO_RATE) {
            self.lfo.set_rate(c.get(LFO_RATE));
        }
        if c.changed(LFO_SHAPE) {
            self.lfo.set_shape([LfoShape::Sine, LfoShape::Triangle, LfoShape::SawUp, LfoShape::SmoothRandom, LfoShape::SampleHold][c.choice(LFO_SHAPE)]);
        }
        let tone = c.get(TONE);
        // Switched off, the split fades out where it is.
        let edge = if low > 0.0 { c.get(LOW) } else { self.edge.value() };
        let (mut dark_on, mut thin_on) = (0.0, 0.0);
        let (mut shift, mut fb, mut motion, mut width, mut mix) = (c.ramp(SHIFT), c.ramp(FEEDBACK), c.ramp(MOTION), c.ramp(WIDTH), c.ramp(MIX));
        let reach = 4.0 * c.get(FOLLOW);
        let release = (-1.0 / (0.08 * c.sr)).exp();
        let twice = 0.5 / c.sr as f64;
        let mut hz = [0.0f32; 2];
        let mut hold = 1.0;

        for i in 0..c.n {
            let input = [l[i], r[i]];
            let level = self.env.tick(input[0].abs().max(input[1].abs()));
            let (tone, edge) = (self.tone.tick(tone), self.edge.tick(edge));
            if i % 8 == 0 {
                let (dark, thin) = ((-tone).max(0.0), tone.max(0.0));
                (dark_on, thin_on) = ((dark * 20.0).min(1.0), (thin * 20.0).min(1.0));
                for s in &mut self.side {
                    if tone != self.toned {
                        s.lp.set_freq((20_000.0 * 0.02f32.powf(dark)).min(0.45 * c.sr));
                        s.hp.set_freq(20.0 * 150f32.powf(thin));
                    }
                    if low > 0.0 {
                        s.split.set_freq(edge);
                    }
                }
                self.toned = tone;
                self.follow = if reach == 0.0 { 1.0 } else { (reach * ((20.0 * level.max(1e-5).log10() + 45.0) / 45.0).clamp(0.0, 1.0)).exp2() };
            }
            let (ring, sign) = (self.ring.tick(ring), self.sign.tick(sign));
            let base = shift.tick() * (1.0 + motion.tick() * self.lfo.tick()) * self.follow * sign;
            let w = width.tick();
            // Width turns the right side's shift around until it runs the other way.
            hz = [base, base * (1.0 - 2.0 * w * (1.0 - ring))];
            let apart = (0.25 * w * ring) as f64;
            let (time, next, blend) = self.taps(goal);
            let (late, low_on) = (self.late.tick(late), self.low_on.tick(low));
            hold = if self.loop_level > CEILING { CEILING / self.loop_level } else { 1.0 };
            let fb = fb.tick() * hold;
            let x = mix.tick();
            let mut loudest = 0.0f32;
            if w == 0.0 && hz[0] == hz[1] {
                // Bring both carriers back together, slowly enough not to be heard.
                let gap = self.side[0].phase - self.side[1].phase;
                self.side[1].phase += (gap - gap.round()) * 2.0 / c.sr as f64;
            }
            for (k, s) in self.side.iter_mut().enumerate() {
                let mut back = s.line.read_cubic(time - 1.0 - lat as f32);
                if blend > 0.0 {
                    back += blend * (s.line.read_cubic(next - 1.0 - lat as f32) - back);
                }
                let mut x_in = input[k];
                let mut keep = 0.0;
                if low_on > 1e-4 {
                    let (lo, hi) = s.split.tick(x_in);
                    keep = low_on * lo;
                    x_in += low_on * (hi - x_in);
                }
                s.low.push(keep);
                s.dry.push(input[k]);
                let inc = hz[k] as f64 * twice;
                let offset = apart * k as f64;
                let (quad, phase) = (&mut s.quad, &mut s.phase);
                // Two samples per host sample: work the carrier out once and turn it by the step.
                let p = (*phase + offset) as f32;
                let (mut cos, mut sin) = (sin_turns(p + 0.25), sin_turns(p));
                let turn = std::f32::consts::TAU * inc as f32;
                let (turn_c, turn_s) = (1.0 - 0.5 * turn * turn * (1.0 - turn * turn / 12.0), turn * (1.0 - turn * turn / 6.0 * (1.0 - turn * turn / 20.0)));
                *phase += 2.0 * inc;
                *phase -= phase.floor();
                let y = s.os.tick(x_in + fb * back, |v| {
                    let (i, q) = quad.quadrature(v);
                    (cos, sin) = (cos * turn_c - sin * turn_s, sin * turn_c + cos * turn_s);
                    // Leaving out the quadrature half gives both sidebands: a ring modulator.
                    i * cos * (1.0 + 0.414 * ring) - q * sin * (1.0 - ring)
                });
                let mut z = s.dc.tick(y);
                let (dull, sharp) = (s.lp.tick_lp(z), s.hp.tick_hp(z));
                z += dark_on * (dull - z) + thin_on * (sharp - z);
                loudest = loudest.max(z.abs());
                s.line.push(z.clamp(-4.0, 4.0));
                let wet = y + late * (back - y) + s.low.read(lat);
                let out = [&mut l[i], &mut r[i]];
                let (gd, gw) = gains(x);
                *out[k.min(1)] = gd * s.dry.read(lat) + gw * wet;
            }
            self.loop_level = loudest.max(self.loop_level * release);
        }
        c.viz.set(0, hz[0]);
        c.viz.set(1, hz[1]);
        c.viz.set(2, 20.0 * hold.log10());
        c.viz.set(3, self.follow);
        c.viz.set(4, self.side[0].phase as f32);
    }
}

/// Between equal gain and equal power: the shifted copy is only partly related to the original.
pub fn gains(x: f32) -> (f32, f32) {
    let law = |x: f32| 0.5 * (x + sin_turns(0.25 * x));
    (law(1.0 - x), law(x))
}
