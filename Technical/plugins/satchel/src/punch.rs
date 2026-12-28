//! Punch-in effects: what pressing the pad does to everything that sounds. All of them start from
//! the untouched sound and return to it, so they can be hit at any moment.

use ct_dsp::delay::hermite;
use ct_dsp::filter::{Ladder, LadderMode};
use ct_dsp::shape::Bitcrush;
use ct_dsp::util::DcBlock;

/// Loop lengths of the stutter in quarter notes, from a light to a hard press.
pub const LOOPS: [(f64, &str); 4] = [(0.5, "1/8"), (0.25, "1/16"), (0.125, "1/32"), (0.0625, "1/64")];
const SECONDS: f32 = 12.0;

pub struct Punch {
    sr: f32,
    tape: [Vec<f32>; 2],
    write: usize,
    // Stutter.
    looping: bool,
    /// Where the loop begins on the tape: the last eighth note that is complete, so that loops
    /// start on an attack and stay on the beat.
    begin: usize,
    len: usize,
    at: usize,
    wet: f32,
    pub zone: usize,
    /// Mean of the loop, and where it is gliding to. A loop shorter than a low note's wave holds
    /// only a piece of it, which leans to one side.
    lean: [f32; 2],
    lean_to: [f32; 2],
    // Half speed.
    lag: f64,
    speed: f64,
    slow: f32,
    // Crush and dive.
    crush: [Bitcrush; 2],
    crushed: f32,
    dive: [Ladder; 2],
    dive_dc: [DcBlock; 2],
    dived: f32,
    high: bool,
}
/// How far each effect is pressed, 0..=1. Dive goes both ways.
#[derive(Clone, Copy, Default)]
pub struct Press {
    pub stutter: f32,
    pub dive: f32,
    pub half: f32,
    pub crush: f32,
}
impl Punch {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            tape: [vec![], vec![]],
            write: 0,
            looping: false,
            begin: 0,
            len: 6000,
            at: 0,
            wet: 0.0,
            zone: 0,
            lean: [0.0; 2],
            lean_to: [0.0; 2],
            lag: 0.0,
            speed: 1.0,
            slow: 0.0,
            crush: [Bitcrush::new(), Bitcrush::new()],
            crushed: 0.0,
            dive: [Ladder::new(), Ladder::new()],
            dive_dc: [DcBlock::new(), DcBlock::new()],
            dived: 0.0,
            high: false,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        let n = ((SECONDS * sr) as usize).next_power_of_two();
        self.tape = [vec![0.0; n], vec![0.0; n]];
        self.crush.iter_mut().for_each(|c| c.prepare(sr));
        self.dive.iter_mut().for_each(|d| {
            d.prepare(sr);
            d.set_bass_compensation(0.7);
        });
        self.dive_dc.iter_mut().for_each(|d| d.prepare(sr));
    }
    pub fn reset(&mut self) {
        let tape = std::mem::take(&mut self.tape);
        let (sr, mut crush, mut dive) = (self.sr, std::mem::replace(&mut self.crush, [Bitcrush::new(), Bitcrush::new()]), std::mem::replace(&mut self.dive, [Ladder::new(), Ladder::new()]));
        crush.iter_mut().for_each(Bitcrush::reset);
        dive.iter_mut().for_each(Ladder::reset);
        let mut dive_dc = std::mem::replace(&mut self.dive_dc, [DcBlock::new(), DcBlock::new()]);
        dive_dc.iter_mut().for_each(DcBlock::reset);
        *self = Self { sr, tape, crush, dive, dive_dc, ..Self::new() };
        self.tape.iter_mut().for_each(|t| t.fill(0.0));
    }
    /// Mean of what the loop plays. Long loops have none worth the reading.
    fn measure(&mut self) {
        let mask = self.tape[0].len() - 1;
        self.lean_to = if self.zone < 2 { [0.0; 2] } else { [0, 1].map(|k| (1..=self.len).map(|t| self.tape[k][(self.begin + mask + t) & mask]).sum::<f32>() / self.len as f32) };
    }
    /// `beat`: samples per quarter note. `song`: position in quarter notes.
    pub fn process(&mut self, p: &Press, beat: f64, song: f64, l: &mut [f32], r: &mut [f32]) {
        let mask = self.tape[0].len() - 1;
        let n = l.len();
        // Stutter.
        let zone = ((p.stutter * 4.0) as usize).min(3);
        let want = ((LOOPS[zone].0 * beat) as usize).clamp(64, mask / 3);
        if !self.looping && p.stutter > 0.05 {
            self.looping = true;
            let into = (song * 2.0).rem_euclid(1.0) * 0.5 * beat;
            let back = (into + 0.5 * beat) as usize;
            self.begin = (self.write + mask + 1 - back.min(mask / 2)) & mask;
            (self.len, self.at, self.zone) = (want, into as usize % want, zone);
            self.measure();
            self.lean = self.lean_to;
        } else if self.looping && p.stutter < 0.03 {
            self.looping = false;
        }
        let (up, down) = (1.0 / (0.002 * self.sr), 1.0 / (0.008 * self.sr));
        let seam = ((0.002 * self.sr) as usize).min(self.len / 4).max(1);
        // Half speed.
        let goal = 1.0 - 0.5 * (p.half / 0.45).min(1.0) as f64;
        let ease = 1.0 - (-(n as f64) / (0.05 * self.sr as f64)).exp();
        self.speed += (goal - self.speed) * ease;
        let lagging = p.half > 0.03;
        let last = (mask - 8) as f64 - 0.02 * self.sr as f64;
        if lagging && self.slow == 0.0 {
            self.lag = 0.0;
        }
        // Crush: fewer bits and a lower rate together.
        let crush_to = (p.crush * 8.0).min(1.0);
        if p.crush > 0.0 {
            let bits = 11.0 - 8.0 * p.crush;
            let rate = 26_000.0 * (-2.8 * p.crush).exp();
            self.crush.iter_mut().for_each(|c| c.set(bits, rate, false));
        }
        // Dive: a resonant lowpass falls, or with negative depth a highpass climbs.
        let deep = p.dive.abs();
        let dive_to = (deep * 10.0).min(1.0);
        if deep > 0.0 {
            let high = p.dive < 0.0;
            if self.dived == 0.0 {
                self.dive.iter_mut().for_each(Ladder::reset);
                self.dive_dc.iter_mut().for_each(DcBlock::reset);
            }
            if high != self.high || self.dived == 0.0 {
                self.high = high;
                self.dive.iter_mut().for_each(|d| d.set_mode(if high { LadderMode::Hp24 } else { LadderMode::Lp24 }));
            }
            let hz = if high { 30.0 * (7.6 * deep).exp2() } else { 17_000.0 * (-7.4 * deep).exp2() };
            self.dive.iter_mut().for_each(|d| d.set(hz.min(0.4 * self.sr), 0.3 + 0.45 * deep));
        }
        let glide = 1.0 / (0.005 * self.sr);
        let settle = 1.0 - (-1.0 / (0.002 * self.sr)).exp();
        let toward = |x: &mut f32, to: f32| *x += (to - *x).clamp(-glide, glide);

        for i in 0..n {
            let dry = [l[i], r[i]];
            self.write = (self.write + 1) & mask;
            self.tape[0][self.write] = dry[0];
            self.tape[1][self.write] = dry[1];
            self.wet = if self.looping { (self.wet + up).min(1.0) } else { (self.wet - down).max(0.0) };
            let mut y = dry;
            if self.wet > 0.0 {
                let t = self.at;
                let base = self.begin + mask;
                let fade = (t + seam).saturating_sub(self.len) as f32 / seam as f32;
                for (lean, to) in self.lean.iter_mut().zip(self.lean_to) {
                    *lean += (to - *lean) * settle;
                }
                for ((y, tape), lean) in y.iter_mut().zip(&self.tape).zip(self.lean) {
                    let mut x = tape[(base + 1 + t) & mask] - lean;
                    if fade > 0.0 {
                        x += (tape[(base + mask + 2 + t - self.len) & mask] - lean - x) * fade;
                    }
                    *y += (x - *y) * self.wet;
                }
                self.at += 1;
                if self.at >= self.len {
                    self.at = 0;
                    if self.looping && want != self.len {
                        (self.len, self.zone) = (want, zone);
                        self.measure();
                    }
                }
            }
            if lagging || self.slow > 0.0 {
                // When the tape is used up, fade to the present and fall behind anew from there.
                let spent = self.lag > last;
                toward(&mut self.slow, if lagging && !spent { 1.0 } else { 0.0 });
                self.lag = if spent && self.slow == 0.0 { 0.0 } else { self.lag + 1.0 - self.speed };
                // Two samples of delay are needed to look ahead of the read point.
                let d = self.lag + 2.0;
                let whole = d.ceil();
                let (k, t) = (whole as usize, (whole - d) as f32);
                for (y, tape) in y.iter_mut().zip(&self.tape) {
                    let at = |j: usize| tape[(self.write + mask + 1 - j) & mask];
                    let x = hermite(at(k + 1), at(k), at(k - 1), at(k - 2), t);
                    *y += (x - *y) * self.slow;
                }
            }
            if crush_to > 0.0 || self.crushed > 0.0 {
                toward(&mut self.crushed, crush_to);
                for (y, c) in y.iter_mut().zip(&mut self.crush) {
                    let x = c.tick(*y);
                    *y += (x - *y) * self.crushed;
                }
            }
            if dive_to > 0.0 || self.dived > 0.0 {
                toward(&mut self.dived, dive_to);
                for ((y, d), dc) in y.iter_mut().zip(&mut self.dive).zip(&mut self.dive_dc) {
                    // A driven ladder makes an offset of its own.
                    let x = dc.tick(d.tick(*y));
                    *y += (x - *y) * self.dived;
                }
            }
            (l[i], r[i]) = (y[0], y[1]);
        }
    }
}
