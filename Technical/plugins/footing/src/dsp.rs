//! Alignment, low-end shaping and the measurement that says whether it helped.

use crate::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::{OnePole, Svf, SvfMode};
use ct_dsp::meter::Correlation;
use ct_dsp::util::{Ramp, db_to_lin, lin_to_db, time_coef};

/// Rate of the pictures and of the alignment search, in Hz (nearly: whole-sample decimation).
const SLOW: f32 = 4000.0;
/// Points in a published waveform; `Viz` curves hold 256.
pub const SHOT: usize = 256;
/// Points shown before the hit.
pub const LEAD: usize = 24;
/// Delay candidates: 0 to 20 ms at the slow rate.
const LAGS: usize = 81;
const KEEP: usize = 512;
/// Coefficients and gains that follow an envelope are refreshed this often.
const STEP: usize = 8;

/// Fourth-order lowpass whose last stage also yields the quadrature of its output, and from that
/// the instantaneous phase and level of the lowest partial.
///
/// The band-pass output of a state-variable filter is the scaled derivative of its lowpass output,
/// so the two are 90 degrees apart at every frequency; only their levels differ, which two slow
/// level followers even out.
struct Tracker {
    first: Svf,
    second: Svf,
    k: f64,
    ii: f64,
    qq: f64,
    level: f32,
}
struct Tracked {
    /// Level, and cosine and sine of the phase.
    r: f32,
    c: f32,
    s: f32,
}
impl Tracker {
    fn new() -> Self {
        Self { first: Svf::new(), second: Svf::new(), k: 0.0, ii: 0.0, qq: 0.0, level: 0.0 }
    }
    fn prepare(&mut self, sr: f32) {
        self.first.prepare(sr);
        self.second.prepare(sr);
        self.k = time_coef(25.0, sr);
        self.reset();
    }
    fn reset(&mut self) {
        self.first.reset();
        self.second.reset();
        (self.ii, self.qq, self.level) = (0.0, 0.0, 0.0);
    }
    fn set(&mut self, hz: f32) {
        self.first.set(SvfMode::Lowpass, hz, 0.707, 0.0);
        self.second.set(SvfMode::Lowpass, hz, 0.707, 0.0);
    }
    #[inline]
    fn tick(&mut self, x: f32) -> Tracked {
        let y = self.first.tick(x);
        let o = self.second.tick_multi(y);
        let (i, q) = (o.lp as f64, o.bp as f64);
        self.ii += (i * i - self.ii) * self.k;
        self.qq += (q * q - self.qq) * self.k;
        let q = q * (self.ii / self.qq.max(1e-18)).sqrt().min(20.0);
        let r = (i * i + q * q).sqrt();
        let (c, s) = if r > 1e-9 { (i / r, q / r) } else { (1.0, 0.0) };
        Tracked { r: r as f32, c: c as f32, s: s as f32 }
    }
}

/// Follows a level and says how much further it should have fallen since its last peak.
struct Fall {
    peak: f32,
    valley: f32,
    gain: f32,
}
impl Fall {
    const NEW: Self = Self { peak: -80.0, valley: -80.0, gain: 0.0 };
    /// `e` in dB; returns the gain change in dB (0 or less), smoothed. `leak` lets the peak sink
    /// to a level that holds, so that a long note is never held down.
    fn tick(&mut self, e: f32, amount: f32, [down, up, leak]: [f32; 3]) -> f32 {
        let e = e.max(-80.0);
        // Rising by 4 dB after a dip is a new note, however quiet: measure from there.
        if e > self.peak || e > self.valley + 4.0 {
            (self.peak, self.valley) = (e, e);
        }
        self.valley = self.valley.min(e);
        self.peak += (e - self.peak) * leak;
        let want = -(2.0 * amount * (self.peak - e - 1.5).max(0.0)).min(30.0);
        self.gain += (want - self.gain) * if want < self.gain { down } else { up };
        if amount == 0.0 && self.gain > -1e-4 {
            self.gain = 0.0;
        }
        self.gain
    }
}

pub struct Footing {
    sr: f32,
    rotate: [OnePole; 2],
    rotated: Ramp,
    /// 0 upright, 1 upside down; turned through a half cosine.
    polarity: Ramp,
    lines: [DelayLine; 2],
    /// In samples; -1 before the first chunk, which sets it without a glide.
    delay: f32,
    side: [f32; 2],
    low: Tracker,
    fall: Fall,
    fall_k: [f32; 3],
    shelf: [Svf; 2],
    sub: Tracker,
    sub_hp: Svf,
    sub_lp: Svf,
    root: (f32, f32),
    sub_level: f32,
    harm_hp: Svf,
    phase: usize,

    listen: [Ramp; 3],
    listen_lp: [[Svf; 2]; 2],
    corr_lp: [[Svf; 2]; 2],
    corr: Correlation,
    /// Lowpasses for: this track before anything, after everything, before delay and flip, kick.
    watch: [[Svf; 2]; 4],
    every: usize,
    count: usize,
    ring: Vec<[f32; 4]>,
    at: usize,
    /// Kick or own envelope, fast and slow, for finding the hit to draw.
    env: [f32; 2],
    armed: usize,
    wait: usize,
    cross: [f64; LAGS],
    /// Powers over 3 s: track before delay, kick. Over 1.5 s: track after, kick, sum after.
    power: [f64; 5],
    shots: f32,
}

impl Footing {
    pub fn new() -> Self {
        let pair = || std::array::from_fn(|_| Svf::new());
        Self {
            sr: 48_000.0,
            rotate: std::array::from_fn(|_| OnePole::new()),
            rotated: Ramp::new(0.0),
            polarity: Ramp::new(0.0),
            lines: std::array::from_fn(|_| DelayLine::new()),
            delay: -1.0,
            side: [0.0; 2],
            low: Tracker::new(),
            fall: Fall::NEW,
            fall_k: [0.0; 3],
            shelf: pair(),
            sub: Tracker::new(),
            sub_hp: Svf::new(),
            sub_lp: Svf::new(),
            root: (1.0, 0.0),
            sub_level: 0.0,
            harm_hp: Svf::new(),
            phase: 0,
            listen: std::array::from_fn(|k| Ramp::new((k == 0) as u8 as f32)),
            listen_lp: std::array::from_fn(|_| pair()),
            corr_lp: std::array::from_fn(|_| pair()),
            corr: Correlation::new(),
            watch: std::array::from_fn(|_| pair()),
            every: 12,
            count: 0,
            ring: vec![[0.0; 4]; KEEP],
            at: 0,
            env: [0.0; 2],
            armed: 0,
            wait: 0,
            cross: [0.0; LAGS],
            power: [0.0; 5],
            shots: 0.0,
        }
    }

    fn set_low(&mut self, hz: f32) {
        self.low.set(hz);
        for f in self.listen_lp.iter_mut().chain(&mut self.corr_lp).chain(&mut self.watch).flatten() {
            f.set(SvfMode::Lowpass, hz, 0.707, 0.0);
        }
    }

    /// One step of measuring at about 4 kHz.
    fn slow(&mut self, c: &Ctx, p: [f32; 4]) {
        self.at = (self.at + 1) % KEEP;
        self.ring[self.at] = p;
        let [before, after, pre, kick] = p;
        let rate = self.sr / self.every as f32;
        // Matching the delay: what this track would contribute at each lag.
        let k = (1.0 / (3.0 * rate)) as f64;
        for (d, x) in self.cross.iter_mut().enumerate() {
            let own = self.ring[(self.at + KEEP - d) % KEEP][2];
            *x += ((own * kick) as f64 - *x) * k;
        }
        let quick = (1.0 / (1.5 * rate)) as f64;
        for ((p, x), k) in self.power.iter_mut().zip([pre, kick, after, kick, after + kick]).zip([k, k, quick, quick, quick]) {
            *p += ((x * x) as f64 - *p) * k;
        }

        // Draw from the hit on: the kick's if there is one, else this track's own.
        let has_kick = self.power[1] > 1e-7;
        let v = if has_kick { kick.abs() } else { before.abs() };
        self.env[0] = v.max(self.env[0] * (1.0 - 1.0 / (0.02 * rate)));
        self.env[1] += (self.env[0] - self.env[1]) / (0.12 * rate);
        self.wait += 1;
        if self.armed == 0 && self.wait > (0.15 * rate) as usize {
            let hit = self.env[0] > 1.6 * self.env[1] && self.env[0] > 2e-3;
            // A steady tone has no hits; show it twice a second all the same.
            if hit || (self.wait > (0.8 * rate) as usize && v > 1e-3) {
                self.armed = SHOT - LEAD;
            }
        }
        if self.armed > 0 {
            self.armed -= 1;
            if self.armed == 0 {
                self.wait = 0;
                for i in 0..SHOT {
                    let p = self.ring[(self.at + KEEP + 1 + i - SHOT) % KEEP];
                    c.viz.set_curve(0, i, p[1]);
                    c.viz.set_curve(1, i, if has_kick { p[3] } else { 0.0 });
                    c.viz.set_curve(2, i, p[0]);
                }
                self.shots = (self.shots + 1.0) % 1e6;
                c.viz.set(slot::SHOTS, self.shots);
            }
        }
    }

    fn publish(&self, c: &Ctx) {
        let v = c.viz;
        let [own, kick, after, kick_now, sum] = self.power;
        let db = |r: f64| (10.0 * r.max(1e-12).log10()) as f32;
        let has = kick > 1e-7 && own > 1e-7;
        v.set(slot::FIT, if has { db(sum / (after + kick_now).max(1e-12)) } else { 0.0 });
        v.set(slot::KICK, if kick > 1e-7 { db(kick) } else { -120.0 });
        v.set(slot::TIGHTEN, -self.fall.gain);
        v.set(slot::SUB, if self.sub_level > 1e-5 { lin_to_db(self.sub_level) } else { -120.0 });
        v.set(slot::LOW_CORRELATION, self.corr.value());
        if !has {
            for s in [slot::BEST_DELAY, slot::BEST_FLIP, slot::BEST_FIT, slot::CONFIDENCE] {
                v.set(s, 0.0);
            }
            return;
        }
        // Of near-equal peaks take the shortest delay without a flip.
        let step = self.every as f32 / self.sr * 1000.0;
        let score = |d: usize| self.cross[d].abs() * (1.0 - 0.012 * d as f64 * step as f64 - if self.cross[d] < 0.0 { 0.05 } else { 0.0 });
        let best = (0..LAGS).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap_or(0);
        let mut at = best as f32;
        let mut top = self.cross[best].abs();
        if best > 0 && best + 1 < LAGS {
            let [a, b, c] = [best - 1, best, best + 1].map(|d| self.cross[d].abs());
            let bend = a - 2.0 * b + c;
            if bend < 0.0 {
                let t = 0.5 * (a - c) / bend;
                at += t.clamp(-0.5, 0.5) as f32;
                top -= 0.25 * (a - c) * t;
            }
        }
        v.set(slot::BEST_DELAY, (at * step).min(20.0));
        v.set(slot::BEST_FLIP, (self.cross[best] < 0.0) as u8 as f32);
        v.set(slot::BEST_FIT, db((own + kick + 2.0 * top) / (own + kick)));
        v.set(slot::CONFIDENCE, (top / (own * kick).sqrt()).min(1.0) as f32);
    }
}

fn two(f: &mut [Svf; 2], x: f32) -> f32 {
    let y = f[0].tick(x);
    f[1].tick(y)
}

impl Processor for Footing {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.rotate.iter_mut().for_each(|f| f.prepare(sr));
        self.lines.iter_mut().for_each(|d| d.prepare(sr, 25.0));
        self.low.prepare(sr);
        self.sub.prepare(sr);
        for f in [&mut self.sub_hp, &mut self.sub_lp, &mut self.harm_hp].into_iter().chain(&mut self.shelf) {
            f.prepare(sr);
        }
        for f in self.listen_lp.iter_mut().chain(&mut self.corr_lp).chain(&mut self.watch).flatten() {
            f.prepare(sr);
        }
        self.sub_hp.set(SvfMode::Highpass, 32.0, 0.707, 0.0);
        self.harm_hp.set(SvfMode::Highpass, 80.0, 0.707, 0.0);
        self.corr.prepare(sr, 300.0);
        for m in self.listen.iter_mut().chain([&mut self.rotated, &mut self.polarity]) {
            m.prepare(sr, 10.0);
        }
        self.polarity.prepare(sr, 25.0);
        let k = |ms: f32| 1.0 - (-(STEP as f32) / (ms * 1e-3 * sr)).exp();
        self.fall_k = [k(12.0), k(1.5), k(800.0)];
        self.every = (sr / SLOW).round().max(1.0) as usize;
        self.reset();
    }
    fn reset(&mut self) {
        self.rotate.iter_mut().for_each(OnePole::reset);
        self.lines.iter_mut().for_each(DelayLine::reset);
        self.low.reset();
        self.sub.reset();
        for f in [&mut self.sub_hp, &mut self.sub_lp, &mut self.harm_hp].into_iter().chain(&mut self.shelf) {
            f.reset();
        }
        for f in self.listen_lp.iter_mut().chain(&mut self.corr_lp).chain(&mut self.watch).flatten() {
            f.reset();
        }
        self.corr.reset();
        self.fall = Fall::NEW;
        self.delay = -1.0;
        (self.side, self.root, self.sub_level) = ([0.0; 2], (1.0, 0.0), 0.0);
        (self.phase, self.count, self.at, self.armed, self.wait) = (0, 0, 0, 0, 0);
        self.env = [0.0; 2];
        self.ring.fill([0.0; 4]);
        self.cross = [0.0; LAGS];
        self.power = [0.0; 5];
        self.rotated.reset(0.0);
        self.polarity.reset(0.0);
        for (k, m) in self.listen.iter_mut().enumerate() {
            m.reset((k == 0) as u8 as f32);
        }
    }
    fn tail(&self) -> f32 {
        0.3
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        if c.changed(CROSS) {
            self.set_low(c.get(CROSS));
        }
        if c.changed(SUB_BELOW) {
            self.sub.set(2.0 * c.get(SUB_BELOW));
            self.sub_lp.set(SvfMode::Lowpass, 1.6 * c.get(SUB_BELOW), 0.707, 0.0);
        }
        let turn = c.get(PHASE);
        if c.any_changed(&[PHASE, PHASE_AT]) && turn > 0.0 {
            // First-order allpass: phase at f is -2 atan(f / fc).
            let hz = c.get(PHASE_AT) / (0.5 * turn.min(179.0)).to_radians().tan();
            self.rotate.iter_mut().for_each(|f| f.set_freq(hz.min(0.45 * c.sr)));
        }
        self.rotated.set_target((turn > 0.25) as u8 as f32);
        self.polarity.set_target(c.on(FLIP) as u8 as f32);
        for (k, m) in self.listen.iter_mut().enumerate() {
            m.set_target((k == c.choice(LISTEN)) as u8 as f32);
        }
        // Whole samples, so that a resting delay does not dull the highs.
        let rest = (c.get(DELAY) * 1e-3 * c.sr).round();
        let glide = 25.0 / c.sr;
        if self.delay < 0.0 {
            self.delay = rest;
        }
        let hz = c.get(MONO);
        let mono_k = if hz <= 20.5 { 0.0 } else { 1.0 - (-std::f32::consts::TAU * hz / c.sr).exp() };
        let (mut sub, mut harm, mut out) = (c.ramp(SUB), c.ramp(HARMONICS), c.ramp_db(OUTPUT));
        let tight = c.get(TIGHTEN);
        let cross = c.get(CROSS);
        let plain = self.listen[0].value() == 1.0 && !self.listen[0].is_moving();

        for i in 0..c.n {
            let kick = c.sidechain.map_or((0.0, 0.0), |(a, b)| if a[i].is_finite() && b[i].is_finite() { (a[i], b[i]) } else { (0.0, 0.0) });
            let input = [l[i], r[i]];
            let w = self.rotated.tick();
            let pol = match self.polarity.tick() {
                0.0 => 1.0,
                p => (std::f32::consts::PI * p).cos(),
            };
            self.delay += (rest - self.delay) * glide;
            if (self.delay - rest).abs() < 0.002 {
                self.delay = rest;
            }
            let mut x = [0.0; 2];
            let mut pre = 0.0;
            for ch in 0..2 {
                let mut y = input[ch];
                let t = self.rotate[ch].tick_ap(y);
                y += (t - y) * w;
                pre += 0.5 * y;
                self.lines[ch].push(y * pol);
                x[ch] = self.lines[ch].read_cubic(self.delay);
            }
            // Mono lows: the sides lose what two one-pole lowpasses find.
            let (mid, mut side) = (0.5 * (x[0] + x[1]), 0.5 * (x[0] - x[1]));
            if mono_k > 0.0 {
                for z in &mut self.side {
                    *z += (side - *z) * mono_k;
                    side -= *z;
                }
                x = [mid + side, mid - side];
            } else {
                self.side = [0.0; 2];
            }

            // What the low end is doing: its level and the phase of its lowest partial.
            let t = self.low.tick(mid);
            self.low.level += (t.r - self.low.level) * 480.0 / c.sr;
            if self.phase == 0 {
                let g = self.fall.tick(lin_to_db(self.low.level), tight, self.fall_k);
                if g != 0.0 {
                    self.shelf.iter_mut().for_each(|f| f.set(SvfMode::LowShelf, cross, 0.6, g));
                }
            }
            self.phase = (self.phase + 1) % STEP;
            let shelved = [self.shelf[0].tick(x[0]), self.shelf[1].tick(x[1])];
            if self.fall.gain != 0.0 {
                x = shelved;
            }
            let duck = db_to_lin(self.fall.gain);

            let (sub, harm) = (sub.tick(), harm.tick());
            // One octave down: half the phase, taking whichever of the two roots continues the last.
            let y = self.sub_hp.tick(mid);
            let s = self.sub.tick(y);
            if s.r > 1e-6 {
                let (a, b) = ((0.5 * (1.0 + s.c)).max(0.0).sqrt(), (0.5 * (1.0 - s.c)).max(0.0).sqrt() * s.s.signum());
                let same = a * self.root.0 + b * self.root.1 >= 0.0;
                self.root = if same { (a, b) } else { (-a, -b) };
            }
            let tone = self.sub_lp.tick(s.r * self.root.0) * duck * sub;
            self.sub_level = tone.abs().max(self.sub_level * (1.0 - 8.0 / c.sr));
            // Harmonics by angle, not by waveshaping: their balance does not depend on level.
            let q = t.c;
            let h = 0.55 * (2.0 * q * q - 1.0) + 0.5 * (4.0 * q * q * q - 3.0 * q) + 0.3 * (8.0 * q * q * (q * q - 1.0) + 1.0);
            let bright = self.harm_hp.tick(t.r * h) * duck * harm;
            let g = out.tick();
            let mut y = x.map(|v| (v + tone + bright) * g);

            // Measuring.
            let k = 0.5 * (kick.0 + kick.1);
            let seen = [0.5 * (input[0] + input[1]), 0.5 * (y[0] + y[1]), pre, k];
            let seen: [f32; 4] = std::array::from_fn(|j| two(&mut self.watch[j], seen[j]));
            let lows: [f32; 2] = std::array::from_fn(|ch| two(&mut self.corr_lp[ch], y[ch]));
            self.corr.tick(lows[0], lows[1]);
            self.count += 1;
            if self.count >= self.every {
                self.count = 0;
                self.slow(c, seen);
            }

            if !plain {
                let [a, b, d] = std::array::from_fn(|j| self.listen[j].tick());
                let both = [kick.0, kick.1];
                for ch in 0..2 {
                    let low = two(&mut self.listen_lp[ch], y[ch] * (b + d) + both[ch] * d);
                    y[ch] = y[ch] * a + low;
                }
            }
            (l[i], r[i]) = (y[0], y[1]);
        }
        self.publish(c);
    }
}
