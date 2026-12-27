//! Loudness detector, pause and breath detection, and a fader with a speed limit.

use crate::*;
use ct_core::viz::HIST;
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::{Biquad, Svf, SvfMode};
use ct_dsp::meter::k_weighting;
use ct_dsp::util::{OnePoleSmoother, db_to_lin, flush, lerp, smoothstep, time_coef};

/// Seconds shown in the picture's history.
pub const SECONDS: f32 = 5.0;
pub const SILENT: f32 = -120.0;
/// A word is over when the level falls this far below the phrase.
const PAUSE_DB: f32 = 14.0;
/// After this long, a low level is no longer a pause but a quiet part.
const PAUSE_S: f32 = 0.9;
/// Where Breaths at 100 % puts a breath.
const BREATH_DB: f32 = -12.0;
/// The backing level at which Follow mix leaves the target alone.
pub const REFERENCE: f32 = -20.0;

fn power_db(p: f64) -> f32 {
    (10.0 * (p + 1e-12).log10() - 0.691) as f32
}

/// K-weighted power of a stereo signal, not yet averaged.
struct Ear([[Biquad; 2]; 2]);
impl Ear {
    fn new() -> Self {
        Self(std::array::from_fn(|_| [Biquad::new(), Biquad::new()]))
    }
    fn prepare(&mut self, sr: f32) {
        for ch in &mut self.0 {
            for (f, c) in ch.iter_mut().zip(k_weighting(sr)) {
                f.prepare(sr);
                f.set(c);
            }
        }
    }
    fn reset(&mut self) {
        self.0.iter_mut().flatten().for_each(|f| f.reset());
    }
    #[inline]
    fn tick(&mut self, l: f32, r: f32) -> f64 {
        [l, r].into_iter().zip(&mut self.0).map(|(x, [a, b])| (b.tick(a.tick(x)) as f64).powi(2)).sum()
    }
}

/// Reads one delay, or glides from the old one to the new one when it changes.
struct Glide {
    from: usize,
    to: usize,
    t: f32,
}

pub struct Ride {
    sr: f32,
    first: bool,
    shown: bool,
    ear: Ear,
    backing: Ear,
    line: [DelayLine; 2],
    look: Glide,
    bright: Svf,
    // Powers: quick (40 ms), phrase (slow to fall), highs and everything for the breath test.
    quick: f64,
    phrase: f64,
    highs: f64,
    all: f64,
    mix: f64,
    loud: f32,
    pause: f32,
    fader: f32,
    breath: f32,
    smooth: [OnePoleSmoother; 2],
    target: OnePoleSmoother,
    average: f64,
    heard: f64,
    count: f32,
}

impl Ride {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            first: true,
            shown: false,
            ear: Ear::new(),
            backing: Ear::new(),
            line: [DelayLine::new(), DelayLine::new()],
            look: Glide { from: 0, to: 0, t: 1.0 },
            bright: Svf::new(),
            quick: 0.0,
            phrase: 0.0,
            highs: 0.0,
            all: 0.0,
            mix: 0.0,
            loud: SILENT,
            pause: 0.0,
            fader: 0.0,
            breath: 0.0,
            smooth: [OnePoleSmoother::new(0.0), OnePoleSmoother::new(0.0)],
            target: OnePoleSmoother::new(-20.0),
            average: 0.0,
            heard: 0.0,
            count: 0.0,
        }
    }
    fn look_samples(ms: f32, sr: f32) -> usize {
        (ms * 0.001 * sr).round() as usize
    }
}

impl Processor for Ride {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.ear.prepare(sr);
        self.backing.prepare(sr);
        self.line.iter_mut().for_each(|l| l.prepare(sr, 110.0));
        self.bright.prepare(sr);
        self.bright.set(SvfMode::Highpass, 2000.0, 0.707, 0.0);
        self.smooth.iter_mut().for_each(|s| s.prepare(sr, 12.0));
        self.target.prepare(sr, 30.0);
        self.shown = false;
        self.reset();
    }
    fn reset(&mut self) {
        self.ear.reset();
        self.backing.reset();
        self.line.iter_mut().for_each(|l| l.reset());
        self.bright.reset();
        (self.quick, self.phrase, self.highs, self.all, self.mix) = (0.0, 0.0, 0.0, 0.0, 0.0);
        (self.loud, self.pause, self.fader, self.breath) = (SILENT, 0.0, 0.0, 0.0);
        self.smooth.iter_mut().for_each(|s| s.reset(0.0));
        (self.average, self.heard, self.count) = (0.0, 0.0, 0.0);
        self.first = true;
    }
    fn latency_for(&self, p: &dyn Fn(usize) -> f32) -> usize {
        Self::look_samples(p(LOOK), self.sr)
    }
    fn tail(&self) -> f32 {
        0.2
    }

    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let sr = self.sr;
        let (range, amount, gate, breaths) = (c.get(RANGE), c.get(AMOUNT), c.get(GATE), c.get(BREATHS));
        let follow = c.get(FOLLOW);
        let (up, down) = match c.choice(MOVES) {
            1 => (range, 0.0),
            2 => (0.0, range),
            _ => (range, range),
        };
        // Down is twice as fast as up: a jump in level is noticed sooner than a sag.
        let step = c.get(SPEED) / sr;
        let quick = time_coef(40.0, sr);
        let fall = time_coef(c.get(WINDOW), sr);
        let slow = time_coef(700.0, sr);
        let b_coef = [time_coef(10.0, sr) as f32, time_coef(60.0, sr) as f32];
        let loud_fall = 4.0 / sr;

        let look = Self::look_samples(c.get(LOOK), sr);
        if self.first {
            self.look = Glide { from: look, to: look, t: 1.0 };
            self.target.reset(c.get(TARGET));
            self.first = false;
        }
        if look != self.look.to && self.look.t >= 1.0 {
            self.look = Glide { from: self.look.to, to: look, t: 0.0 };
        }
        if !self.shown {
            for (h, v) in [(0, SILENT), (1, 0.0), (2, c.get(TARGET)), (3, 0.0)] {
                (0..HIST).for_each(|_| c.viz.push(h, v));
            }
            self.shown = true;
        }
        let side = c.sidechain;
        let every = sr * SECONDS / HIST as f32;
        let mut output = c.ramp_db(OUTPUT);
        let (mut level, mut goal_level) = (SILENT, c.get(TARGET));
        let mut active = false;

        for i in 0..c.n {
            let x = [l[i], r[i]];
            let e = self.ear.tick(x[0], x[1]);
            self.quick = flush(self.quick + quick * (e - self.quick));
            let mono = 0.5 * (x[0] + x[1]);
            let hi = self.bright.tick(mono);
            self.highs = flush(self.highs + quick * ((hi * hi) as f64 - self.highs));
            self.all = flush(self.all + quick * ((mono * mono) as f64 - self.all));
            if let Some((a, b)) = side {
                let e = self.backing.tick(a[i], b[i]);
                self.mix = flush(self.mix + slow * (e - self.mix));
            }

            // Between words the fader rests. Only when the quiet lasts is it a quiet part.
            level = power_db(self.quick);
            let phrase_db = power_db(self.phrase);
            // Without the weighting, which would make hiss look loud beside a voice.
            let flat = power_db(self.all);
            let above = level > gate;
            self.pause = if above && level > phrase_db - PAUSE_DB { 0.0 } else { self.pause + 1.0 / sr };
            // The fader does not climb on a breath either.
            active = above && self.breath < 0.5 && (self.pause == 0.0 || self.pause > PAUSE_S);
            if active {
                let k = if self.quick > self.phrase { quick } else { fall };
                self.phrase = flush(self.phrase + k * (self.quick - self.phrase));
                self.loud = flat.max(self.loud - loud_fall);
            }

            // Where the level should be. The backing can move it.
            let mix_db = power_db(self.mix);
            let lean = if side.is_some() && mix_db > -60.0 { (follow * (mix_db - REFERENCE)).clamp(-12.0, 12.0) } else { 0.0 };
            goal_level = self.target.tick(c.get(TARGET) + lean);
            if active {
                let want = (amount * (goal_level - power_db(self.phrase))).clamp(-down, up);
                // While a word is still swelling its level is not known yet, so do not lift it.
                let up = if self.quick > 1.1 * self.phrase { 0.0 } else { step };
                self.fader += (want - self.fader).clamp(-2.0 * step, up);
            }
            self.fader = self.fader.clamp(-down, up);

            // A breath is quiet beside the phrase and made of highs.
            let noisy = smoothstep(((self.highs / (self.all + 1e-12)) as f32 - 0.45) / 0.3);
            let quiet = smoothstep((self.loud - 5.0 - flat) / 4.0);
            let b = if above { noisy * quiet } else { 0.0 };
            self.breath += b_coef[(b < self.breath) as usize] * (b - self.breath);
            let db = lerp(self.fader, BREATH_DB.min(self.fader), breaths * self.breath);
            let db = self.smooth.iter_mut().fold(db, |x, s| s.tick(x));

            self.look.t = (self.look.t + 100.0 / sr).min(1.0);
            let g = db_to_lin(db) * output.tick();
            for ((y, line), x) in [&mut l[i], &mut r[i]].into_iter().zip(&mut self.line).zip(x) {
                line.push(x);
                let new = line.read(self.look.to);
                *y = g * if self.look.t >= 1.0 { new } else { lerp(line.read(self.look.from), new, self.look.t) };
            }

            self.count += 1.0;
            if self.count >= every {
                self.count -= every;
                c.viz.push(0, level);
                c.viz.push(1, db);
                c.viz.push(2, goal_level);
                c.viz.push(3, active as u8 as f32);
                if active && self.breath < 0.3 {
                    self.heard = (self.heard + 1.0).min(4000.0);
                    self.average += (self.quick - self.average) / self.heard;
                }
            }
        }
        let gain = self.smooth[1].value();
        c.viz.set(0, gain);
        c.viz.set(1, level);
        c.viz.set(2, power_db(self.average));
        c.viz.set(3, goal_level);
        c.viz.set(4, active as u8 as f32);
        c.viz.set(5, self.breath);
        c.viz.set(6, if follow < 0.005 { 0.0 } else if side.is_some() { 1.0 } else { 2.0 });
    }
}
