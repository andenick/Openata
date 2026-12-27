//! Five kinds of dirt, all synthesised, each normalised to about -20 dBFS RMS.

use ct_dsp::{
    filter::{OnePole, Svf, SvfMode},
    util::{Noise, Rng, sin_turns},
};

pub const KINDS: &[&str] = &["Vinyl", "Tape", "Hum", "Rain", "Radio"];

/// One side of the stereo field.
struct Side {
    noise: Noise,
    rng: Rng,
    tick: [Svf; 2],
    low: OnePole,
    high: OnePole,
}
pub struct Dirt {
    sr: f32,
    side: [Side; 2],
    turn: f32,
    hum: f32,
    fade: [f32; 2],
    fade_to: [f32; 2],
    count: f32,
    whistle: f32,
    whistle_hz: f32,
}

impl Dirt {
    pub fn new() -> Self {
        let side = |k: u64| Side { noise: Noise::new(70 + k), rng: Rng::new(80 + k), tick: [Svf::new(), Svf::new()], low: OnePole::new(), high: OnePole::new() };
        Self { sr: 48_000.0, side: [side(0), side(1)], turn: 0.0, hum: 0.0, fade: [0.5; 2], fade_to: [0.5; 2], count: 0.0, whistle: 0.0, whistle_hz: 1500.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for s in &mut self.side {
            s.noise.prepare(sr);
            s.low.prepare(sr);
            s.high.prepare(sr);
            s.tick.iter_mut().for_each(|t| t.prepare(sr));
        }
        self.reset(0);
    }
    pub fn reset(&mut self, kind: usize) {
        let (lo, hi) = [(4000.0, 60.0), (9000.0, 900.0), (1000.0, 20.0), (1800.0, 250.0), (2600.0, 420.0)][kind];
        for s in &mut self.side {
            s.low.reset();
            s.high.reset();
            s.low.set_freq(lo);
            s.high.set_freq(hi);
            for t in &mut s.tick {
                t.reset();
                t.set(SvfMode::Bandpass, 3000.0, 1.2, 0.0);
            }
        }
    }
    /// One stereo sample.
    #[inline]
    pub fn tick(&mut self, kind: usize) -> (f32, f32) {
        let sr = self.sr;
        // A record turns every 1.8 seconds, and its noise comes round with it.
        self.turn = (self.turn + 1.0 / (1.8 * sr)).fract();
        let common = match kind {
            2 => {
                self.hum = (self.hum + 50.0 / sr).fract();
                let p = self.hum;
                // Mains with a rectifier's buzz on top.
                let s = sin_turns(p) * 0.55 + sin_turns(2.0 * p) * 0.5 + sin_turns(3.0 * p) * 0.22 + sin_turns(6.0 * p) * 0.16;
                s * 0.17 + (2.0 * (2.0 * p).fract() - 1.0).powi(9) * 0.09
            }
            4 => {
                // The station fades on its own every second or so.
                self.count -= 1.0;
                if self.count <= 0.0 {
                    let r = &mut self.side[0].rng;
                    self.count = r.range(0.3, 1.6) * sr;
                    let v = r.uniform();
                    self.fade_to = [0.35 + 0.9 * v, 0.35 + 0.9 * (0.7 * v + 0.3 * r.uniform())];
                    self.whistle_hz = r.range(700.0, 2600.0);
                }
                let k = 3.0 / sr;
                self.fade[0] += (self.fade_to[0] - self.fade[0]) * k;
                self.fade[1] += (self.fade_to[1] - self.fade[1]) * k;
                self.whistle = (self.whistle + self.whistle_hz * (0.8 + 0.4 * self.fade[0]) / sr).fract();
                0.012 * sin_turns(self.whistle)
            }
            _ => 0.0,
        };
        let turn = self.turn;
        let fade = self.fade;
        let mut out = [0.0; 2];
        for (k, (s, o)) in self.side.iter_mut().zip(&mut out).enumerate() {
            *o = common
                + match kind {
                    0 => {
                        // Ticks: many small, few large, a cluster where the scratch is.
                        let scratch = if (turn - 0.3).abs() < 0.03 { 5.0 } else { 1.0 };
                        for (t, (rate, gain, lo, hi)) in s.tick.iter_mut().zip([(26.0, 5.5, 2200.0, 6500.0), (2.2, 9.0, 700.0, 2200.0)]) {
                            if s.rng.uniform() < rate * scratch / sr {
                                t.set_freq(s.rng.range(lo, hi));
                                let a = s.rng.uniform();
                                *o += t.tick(gain * (0.15 + a * a * a) * s.rng.bipolar().signum() * sr / 48_000.0);
                            } else {
                                *o += t.tick(0.0);
                            }
                        }
                        let bed = s.high.tick_hp(s.low.tick_lp(s.noise.pink()));
                        *o + bed * 0.4 * (1.0 + 0.5 * sin_turns(turn)) + s.noise.brown() * 0.05
                    }
                    1 => {
                        let w = s.noise.white();
                        let v = s.low.tick_lp(w);
                        (0.4 * v + 0.6 * s.high.tick_hp(v)) * 0.17
                    }
                    2 => s.noise.pink() * 0.012,
                    3 => {
                        for (t, (rate, gain, lo, hi)) in s.tick.iter_mut().zip([(210.0, 4.0, 1500.0, 5200.0), (16.0, 8.0, 500.0, 1500.0)]) {
                            let hit = if s.rng.uniform() < rate / sr {
                                t.set_freq(s.rng.range(lo, hi));
                                let a = s.rng.uniform();
                                gain * a * a * s.rng.bipolar() * sr / 48_000.0
                            } else {
                                0.0
                            };
                            *o += t.tick(hit);
                        }
                        *o + s.high.tick_hp(s.low.tick_lp(s.noise.pink())) * 0.65
                    }
                    _ => {
                        let v = s.high.tick_hp(s.low.tick_lp(s.noise.white()));
                        v * v.abs().sqrt() * 1.0 * fade[k]
                    }
                };
        }
        (out[0], out[1])
    }
}
