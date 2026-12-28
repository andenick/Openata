//! Keys into registers, registers through their fixed filters, then ensemble, phaser and room.

use crate::bucket::{Bucket, Filters};
use crate::tones::{Bow, CORNERS, Generators, KEYS, Key, Phases, warm_up};
use crate::*;
use ct_dsp::filter::{Biquad, BiquadCoeffs as B};
use ct_dsp::guard::Guard;
use ct_dsp::reverb::Plate;
use ct_dsp::util::{Rng, fast_tanh, sin_turns};

/// Middle of the three delays and reach of the two sweeps, in ms.
pub const CENTRE: f32 = 5.2;
pub const SLOW: f32 = 1.55;
pub const FAST: f32 = 0.16;

/// Position of line `k` in ms, at the given phases of the two sweeps.
pub fn delay_ms(k: usize, slow: f32, fast: f32, depth: f32, flutter: f32) -> f32 {
    let third = k as f32 / 3.0;
    CENTRE + depth * (SLOW * sin_turns(slow + third) + FAST * 2.0 * flutter * sin_turns(fast + third))
}
/// The Ensemble knob: how much of the sound goes through the lines, and how far they swing.
pub fn ensemble(x: f32) -> (f32, f32) {
    ((x * 2.5).min(1.0), 0.35 + 0.85 * x * x + 0.3 * x)
}

/// First-order allpasses in a row, swept together.
#[derive(Default)]
struct Phaser {
    z: [[f32; 6]; 2],
    back: [f32; 2],
    phase: f32,
}
impl Phaser {
    fn process(&mut self, amount: [f32; 2], rate: f32, sr: f32, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let at = |p: f32| {
            let hz = 260.0 * (2.1 + 2.1 * sin_turns(p)).exp2();
            let t = (std::f32::consts::PI * hz.min(0.4 * sr) / sr).tan();
            t / (1.0 + t)
        };
        let end = (self.phase + rate * n as f32 / sr).fract();
        for (ch, x) in [l, r].into_iter().enumerate() {
            // The sides sweep a quarter turn apart.
            let shift = ch as f32 * 0.25;
            let (mut g, to) = (at(self.phase + shift), at(end + shift));
            let dg = (to - g) / n as f32;
            let (mut a, da) = (amount[0], (amount[1] - amount[0]) / n as f32);
            for v in x.iter_mut() {
                (g, a) = (g + dg, a + da);
                let mut y = *v + fast_tanh(self.back[ch]) * 0.55 * a;
                for z in &mut self.z[ch] {
                    let v = (y - *z) * g;
                    let low = v + *z;
                    *z = low + v;
                    y = 2.0 * low - y;
                }
                self.back[ch] = y;
                *v += (y * 0.9 - *v * 0.15) * a * 0.75;
            }
        }
        self.phase = end;
    }
}

pub struct Hearth {
    sr: f32,
    gen_: Generators,
    phases: Phases,
    keys: Vec<Key>,
    touch: Touch,
    pedal: bool,
    clock: u64,
    /// Three filters for each string register, two for brass.
    body: [[Biquad; 4]; 4],
    tuned: bool,
    filters: Filters,
    lines: [Bucket; 3],
    sweep: [f64; 2],
    delay: [f32; 3],
    wet: f32,
    hum: f32,
    rng: Rng,
    phaser: Phaser,
    phased: f32,
    plate: Plate,
    space: bool,
    dc: [Biquad; 2],
    guard: Guard,
    /// Samples since anything was heard, below -120 dBFS.
    quiet: usize,
}

impl Hearth {
    pub fn new() -> Self {
        warm_up();
        Self {
            sr: 48_000.0,
            gen_: Generators::new(),
            phases: Phases::new(),
            keys: (0..KEYS).map(Key::new).collect(),
            touch: Touch::default(),
            pedal: false,
            clock: 0,
            body: std::array::from_fn(|_| std::array::from_fn(|_| Biquad::new())),
            tuned: false,
            filters: Filters::new(),
            lines: std::array::from_fn(|_| Bucket::new()),
            sweep: [0.0, 0.0],
            delay: [CENTRE; 3],
            wet: 1.0,
            hum: 0.0,
            rng: Rng::new(0xbbd),
            phaser: Phaser::default(),
            phased: 0.0,
            plate: Plate::new(),
            space: false,
            dc: [Biquad::new(), Biquad::new()],
            guard: Guard::new(),
            quiet: 0,
        }
    }
    fn press(&mut self, key: u8, vel: f32) {
        self.clock += 1;
        let k = &self.keys;
        let slot = k
            .iter()
            .position(|k| !k.is_silent() && k.target() == key)
            .or_else(|| k.iter().position(Key::is_silent))
            .or_else(|| (0..KEYS).filter(|i| !k[*i].held).min_by(|a, b| k[*a].level.total_cmp(&k[*b].level)))
            .or_else(|| (0..KEYS).min_by_key(|i| k[*i].born))
            .unwrap_or(0);
        self.keys[slot].press(key, vel, self.clock, &self.touch);
    }
    /// The instrument's cabinet: each register has a voice of its own, as if built from
    /// different wood.
    fn tune(&mut self, tone: f32, body: f32) {
        let sr = self.sr;
        let low = |hz: f32| B::lowpass(sr, (hz * tone.exp2()).clamp(200.0, 0.42 * sr), 0.7);
        let set = [
            [B::highpass(sr, 45.0, 0.7), B::peak(sr, 270.0, 1.1, 5.0 * body), B::peak(sr, 1100.0, 1.4, -4.0 * body), low(CORNERS[0])],
            [B::highpass(sr, 110.0, 0.7), B::peak(sr, 520.0, 1.0, -4.0 * body), B::peak(sr, 1500.0, 1.2, 6.0 * body), low(CORNERS[1])],
            [B::highpass(sr, 300.0, 0.7), B::peak(sr, 900.0, 1.0, -5.0 * body), B::peak(sr, 3100.0, 1.3, 6.0 * body), low(CORNERS[2])],
            [B::highpass(sr, 90.0, 0.7), B::peak(sr, 1300.0, 1.1, 5.0 * body), B::peak(sr, 420.0, 1.2, 2.0 * body), low(8000.0)],
        ];
        for (row, set) in self.body.iter_mut().zip(set) {
            for (f, c) in row.iter_mut().zip(set) {
                f.set(c);
            }
        }
    }
}

impl Processor for Hearth {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.keys.iter_mut().for_each(|k| k.prepare(sr));
        self.body.iter_mut().flatten().for_each(|b| b.prepare(sr));
        self.filters.prepare(sr);
        self.lines.iter_mut().for_each(Bucket::prepare);
        self.plate.prepare(sr);
        self.plate.set(2.6, 18.0, 8000.0, 4200.0, 0.6);
        self.guard.prepare(sr);
        for d in &mut self.dc {
            d.prepare(sr);
            d.set(B::highpass(sr, 18.0, 0.7));
        }
        self.reset();
    }
    fn reset(&mut self) {
        self.keys.iter_mut().for_each(Key::reset);
        self.touch.reset();
        self.body.iter_mut().flatten().for_each(Biquad::reset);
        self.lines.iter_mut().for_each(Bucket::reset);
        self.phaser = Phaser::default();
        self.plate.reset();
        self.guard.reset();
        self.quiet = 0;
        self.dc.iter_mut().for_each(Biquad::reset);
        (self.pedal, self.tuned, self.space, self.hum, self.sweep) = (false, false, false, 0.0, [0.0; 2]);
    }
    fn latency(&self) -> usize {
        0
    }
    fn tail(&self) -> f32 {
        8.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (sr, n) = (self.sr, c.n);
        for note in c.notes {
            self.touch.note(note);
            match *note {
                Note::On { key, vel, .. } => self.press(key & 127, vel),
                Note::Off { key, .. } => {
                    let pedal = self.pedal;
                    for k in self.keys.iter_mut().filter(|k| k.held && k.target() == key) {
                        (k.held, k.kept) = (false, pedal);
                    }
                }
                Note::Cc { cc: 64, v, .. } => {
                    self.pedal = v >= 0.5;
                    if !self.pedal {
                        self.keys.iter_mut().for_each(|k| k.kept = false);
                    }
                }
                Note::AllOff => self.keys.iter_mut().for_each(|k| (k.held, k.kept) = (false, false)),
                _ => {}
            }
        }
        let fresh = !self.tuned;
        self.tuned = true;
        let tone = (c.get(TONE) - 0.5) * 4.4;
        if fresh || c.any_changed(&[TONE, BODY]) {
            self.tune(tone, c.get(BODY));
        }
        let age = c.get(AGE);
        if fresh || c.changed(AGE) {
            self.filters.set_tone(8200.0 * (-1.0 * age).exp2());
        }

        let spread = |place: usize, depth: usize| -> [f32; 5] {
            let mut to = [0.0; 5];
            to[c.choice(place).min(4)] = c.get(depth);
            to
        };
        let slide = spread(SLIDE_TO, SLIDE);
        // The slide list has no swell.
        let slide = [slide[0], slide[1], 0.0, slide[2], slide[3]];
        let bow = Bow {
            mix: [c.get(LOW), c.get(MIDDLE), c.get(HIGH), c.get(BRASS)].map(|v| v * v * 1.25),
            attack: c.get(ATTACK),
            release: c.get(RELEASE),
            dynamics: c.get(DYNAMICS),
            tone,
            open: tone.exp2(),
            press: spread(PRESS_TO, PRESS),
            slide,
            wheel: self.touch.wheel,
        };
        self.gen_.set(age, n, sr);
        self.phases.fill(&mut self.gen_, &self.keys, n);
        let mut bus = [[0.0f32; 32]; 4];
        let mut open = 0.0f32;
        let mut played = fresh;
        for k in self.keys.iter_mut().filter(|k| !k.is_silent()) {
            k.render(&self.phases, &bow, &self.touch, sr, &mut bus, n);
            open = open.max(k.level);
            played = true;
        }
        let rates = [c.get(SLOW_RATE), c.get(FAST_RATE)];
        for (p, hz) in self.sweep.iter_mut().zip(rates) {
            *p = (*p + (hz * n as f32 / sr) as f64).fract();
        }
        // The ensemble and the room cost more than the keys. Half a second after the last sound they rest.
        if played {
            self.quiet = 0;
        }
        if self.quiet < (0.5 * sr) as usize {
            self.cabinet(c, &bus, open, fresh, l, r);
            let loud = l.iter().chain(r.iter()).any(|v| v.abs() > 1e-6);
            self.quiet = if loud { 0 } else { self.quiet + n };
        } else {
            l.fill(0.0);
            r.fill(0.0);
        }

        c.viz.set(0, self.sweep[0] as f32);
        c.viz.set(1, self.sweep[1] as f32);
        c.viz.set(2, open);
        for k in 0..12 {
            c.viz.set(4 + k, self.gen_.cents[k]);
        }
        let mut count = 0;
        for (i, k) in self.keys.iter().enumerate() {
            let on = k.level > 1e-3;
            count += on as usize;
            if i < 16 {
                c.viz.set(16 + 3 * i, if on { k.key as f32 + k.finger.bend } else { -1.0 });
                c.viz.set(17 + 3 * i, k.level);
                c.viz.set(18 + 3 * i, k.finger.pressure);
            }
        }
        c.viz.set(3, count as f32);
    }
}

impl Hearth {
    /// Everything after the keys: the registers' bodies, the ensemble, phaser, room and level.
    fn cabinet(&mut self, c: &Ctx, bus: &[[f32; 32]; 4], open: f32, fresh: bool, l: &mut [f32], r: &mut [f32]) {
        let (sr, n, age) = (self.sr, c.n, c.get(AGE));
        let gains = [0.62, 0.6, 0.55, 1.05];
        let mut x = [0.0f32; 32];
        for ((row, bus), g) in self.body.iter_mut().zip(bus).zip(gains) {
            for i in 0..n {
                x[i] += g * row.iter_mut().fold(bus[i], |v, f| f.tick(v));
            }
        }

        // Three bucket-brigade lines a third of a turn apart.
        let (through, depth) = ensemble(c.get(ENSEMBLE));
        let wide = c.get(SPREAD);
        let flutter = c.get(FLUTTER);
        let goal: [f32; 3] = std::array::from_fn(|k| delay_ms(k, self.sweep[0] as f32, self.sweep[1] as f32, depth, flutter));
        if fresh {
            self.delay = goal;
            self.wet = through;
        }
        let glide: [f32; 3] = std::array::from_fn(|k| (goal[k] - self.delay[k]) / n as f32);
        let dwet = (through - self.wet) / n as f32;
        // An old machine hisses, but only while a key opens it.
        self.hum += (open - self.hum) * (1.0 - (-(n as f32) / (0.05 * sr)).exp());
        let hiss = self.hum * age * age * 0.012;
        let (side, mid) = (0.62 + 0.23 * wide, 0.62 - 0.12 * wide);
        let other = 0.62 * (1.0 - wide);
        let stages = self.filters.stages(CENTRE as f64 * 1e-3);
        for i in 0..n {
            self.wet += dwet;
            let dry = x[i];
            let mut y = [0.0f32; 3];
            for k in 0..3 {
                self.delay[k] += glide[k];
                let feed = 0.8 * dry + hiss * self.rng.bipolar();
                // Charges saturate gently, more so in an old machine.
                y[k] = 1.25 * self.lines[k].tick(&self.filters, feed, self.delay[k] as f64 * 1e-3, stages, |v| v - 0.12 * age * v * v * v / (1.0 + v * v));
            }
            let straight = dry * (1.0 - self.wet);
            l[i] = straight + self.wet * (side * y[0] + mid * y[1] + other * y[2]);
            r[i] = straight + self.wet * (side * y[2] + mid * y[1] + other * y[0]);
        }

        let phased = c.get(PHASER);
        if phased > 0.0 || self.phased > 1e-4 {
            self.phaser.process([self.phased, phased], c.get(PHASE_RATE), sr, l, r);
        }
        self.phased = phased;

        self.space |= c.get(SPACE) > 0.0;
        let mut space = c.ramp(SPACE);
        let mut level = c.ramp_db(LEVEL);
        for (l, r) in l.iter_mut().zip(r) {
            let (mut x, mut y) = (self.dc[0].tick(*l), self.dc[1].tick(*r));
            let s = space.tick();
            if self.space {
                let p = self.plate.tick(x * s, y * s);
                (x, y) = (x + 0.75 * p.0, y + 0.75 * p.1);
            }
            let g = level.tick() * 0.125;
            (*l, *r) = self.guard.tick(x * g, y * g);
        }
    }
}
