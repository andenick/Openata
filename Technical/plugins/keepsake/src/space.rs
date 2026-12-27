//! Three small, imperfect rooms.

use ct_dsp::{
    delay::DelayLine,
    filter::{OnePole, Svf, SvfMode},
    reverb::{Decay, Diffuser, Fdn8, Plate},
};

pub const KINDS: &[&str] = &["Room", "Hall", "Spring"];

/// A coil: a dispersive allpass chain in a feedback loop, so every return arrives as a longer
/// downward chirp than the last.
struct Spring {
    line: DelayLine,
    /// `(state in, state out)` of first-order allpasses stretched to every `STRETCH`th sample.
    chain: Vec<[f32; 2 * 8]>,
    stretch: usize,
    pos: usize,
    lp: Svf,
    hp: OnePole,
    delay: usize,
    gain: f32,
}
const STAGES: usize = 48;
const BEND: f32 = 0.62;
impl Spring {
    fn new() -> Self {
        Self { line: DelayLine::new(), chain: vec![[0.0; 16]; STAGES], stretch: 1, pos: 0, lp: Svf::new(), hp: OnePole::new(), delay: 1, gain: 0.0 }
    }
    fn prepare(&mut self, sr: f32, ms: f32) {
        self.line.prepare(sr, 100.0);
        self.stretch = ((sr / 24_000.0).round() as usize).clamp(1, 8);
        self.delay = (ms * 0.001 * sr) as usize;
        self.lp.prepare(sr);
        self.lp.set(SvfMode::Lowpass, 4300.0, 0.8, 0.0);
        self.hp.prepare(sr);
        self.hp.set_freq(180.0);
        self.reset();
    }
    fn reset(&mut self) {
        self.line.reset();
        self.chain.iter_mut().for_each(|c| c.fill(0.0));
        self.lp.reset();
        self.hp.reset();
        self.pos = 0;
    }
    fn set(&mut self, seconds: f32, sr: f32) {
        // The chain adds about its own length at low frequencies.
        let trip = (self.delay as f32 + (STAGES * self.stretch) as f32 * (1.0 - BEND) / (1.0 + BEND)) / sr;
        self.gain = -(10f32.powf(-3.0 * trip / seconds)).min(0.93);
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let mut v = self.lp.tick(self.hp.tick_hp(x)) + self.gain * self.line.read(self.delay - 1);
        let p = self.pos;
        for s in &mut self.chain {
            let y = BEND * (v - s[8 + p]) + s[p];
            s[p] = v;
            s[8 + p] = ct_dsp::util::flush32(y);
            v = y;
        }
        self.pos = if p + 1 >= self.stretch { 0 } else { p + 1 };
        self.line.push(v);
        v
    }
}

pub struct Space {
    room: Fdn8,
    diffuse: [Diffuser; 2],
    hall: Plate,
    spring: [Spring; 2],
    kind: usize,
    /// Longer rooms hold more energy; this evens them out.
    even: f32,
    /// Falls to 0, the kind changes, rises to 1.
    gate: f32,
}
impl Space {
    pub fn new() -> Self {
        Self { room: Fdn8::new(), diffuse: [Diffuser::new(), Diffuser::new()], hall: Plate::new(), spring: [Spring::new(), Spring::new()], kind: 0, even: 1.0, gate: 1.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.room.prepare(sr, 45.0);
        self.room.set_size(0.8);
        self.room.set_modulation(0.15);
        self.diffuse[0].prepare(sr, &[3.1, 5.3, 7.9]);
        self.diffuse[1].prepare(sr, &[3.7, 4.9, 8.6]);
        self.diffuse.iter_mut().for_each(|d| d.set_amount(0.6));
        self.hall.prepare(sr);
        self.spring[0].prepare(sr, 33.0);
        self.spring[1].prepare(sr, 41.0);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.room.reset();
        self.diffuse.iter_mut().for_each(Diffuser::reset);
        self.hall.reset();
        self.spring.iter_mut().for_each(Spring::reset);
        self.gate = 1.0;
    }
    pub fn set(&mut self, seconds: f32, sr: f32) {
        self.even = seconds.max(0.25).powf(-0.4);
        self.room.set_decay(Decay { low_s: seconds * 0.9, mid_s: seconds, high_s: seconds * 0.45, low_hz: 220.0, high_hz: 3200.0 });
        self.hall.set(seconds * 1.6, 18.0, 6500.0, 3800.0, 0.6);
        self.spring.iter_mut().for_each(|s| s.set(seconds * 1.3, sr));
    }
    /// Wet only. `want` is the chosen kind.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32, want: usize, step: f32) -> (f32, f32) {
        if want != self.kind {
            self.gate -= step;
            if self.gate <= 0.0 {
                self.reset();
                self.gate = 0.0;
                self.kind = want;
            }
        } else if self.gate < 1.0 {
            self.gate = (self.gate + step).min(1.0);
        }
        let (a, b) = match self.kind {
            0 => {
                let (dl, dr) = (self.diffuse[0].tick(l), self.diffuse[1].tick(r));
                let (a, b) = self.room.tick(dl, dr);
                (a * 1.2 + dl * 0.35, b * 1.2 + dr * 0.35)
            }
            1 => {
                let (a, b) = self.hall.tick(l, r);
                (a * 1.5, b * 1.5)
            }
            _ => {
                let m = 0.5 * (l + r);
                let (a, b) = (self.spring[0].tick(m), self.spring[1].tick(m));
                ((0.8 * a + 0.35 * b) * 1.3, (0.35 * a + 0.8 * b) * 1.3)
            }
        };
        let g = self.gate * self.even;
        (a * g, b * g)
    }
}
