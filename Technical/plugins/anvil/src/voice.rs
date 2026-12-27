//! One struck, scraped or bowed object: an exciter, a tuned string and the bank of modes.

use crate::body::{Bank, MODES, Tuning, log_ratios};
use ct_dsp::delay::DelayLine;
use ct_dsp::physical::KarplusString;
use ct_dsp::util::{Rng, midi_to_hz, sin_turns};

/// Settings every voice shares, read once per chunk.
pub struct Common {
    pub sr: f32,
    pub shape: f32,
    pub stretch: f32,
    pub hardness: f32,
    pub bright: f32,
    pub t60: f32,
    pub release: f32,
    pub position: f32,
    pub scrape: f32,
    pub bow: f32,
    pub string: f32,
    pub strike: f32,
    pub grit: f32,
    pub rise: f32,
    pub width: f32,
    pub velocity: f32,
    pub tune: f32,
    /// A knob that changes the tuning table moved in this chunk.
    pub moved: bool,
}
/// What this voice's finger adds.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Play {
    pub bend: f32,
    pub bow: f32,
    pub scrape: f32,
    pub damp: f32,
    pub glare: f32,
    pub position: f32,
    pub shape: f32,
    pub bright: f32,
    pub decay: f32,
    /// Notes start silent and only pressure brings them in.
    pub swell: bool,
}

pub struct Voice {
    pub bank: Bank,
    string: KarplusString,
    comb: DelayLine,
    rng: Rng,
    pub key: f32,
    pub hz: f32,
    vel: f32,
    /// Samples left of the strike, its length and height.
    left: f32,
    contact: f32,
    /// Swell leaves only a trace of the strike.
    touch: f32,
    held: bool,
    cut: bool,
    /// Envelope of scraping and bowing.
    rub: f32,
    bow: f32,
    scrape: f32,
    noise: f32,
    noise_low: f32,
    last: f32,
    shelf: [f32; 2],
    glare: f32,
    since: usize,
    tuned: Play,
    stale: bool,
    into0: f32,
    t60: f32,
    /// Peak of the last render, to know when the voice has died away.
    pub loud: f32,
    /// The same, smoothed over 10 ms.
    ringing: f32,
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        Self {
            bank: Bank::new(),
            string: KarplusString::new(seed),
            comb: DelayLine::new(),
            rng: Rng::new(seed),
            key: 60.0,
            hz: 261.6,
            vel: 0.0,
            left: 0.0,
            contact: 1.0,
            touch: 1.0,
            held: false,
            cut: false,
            rub: 0.0,
            bow: 0.0,
            scrape: 0.0,
            noise: 0.0,
            noise_low: 0.0,
            last: 0.0,
            shelf: [0.0; 2],
            glare: 0.0,
            since: 0,
            tuned: Play::default(),
            stale: true,
            into0: 1.0,
            t60: 1.0,
            loud: 0.0,
            ringing: 0.0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.string.prepare(sr, 20.0);
        self.comb.prepare(sr, 60.0);
        self.clear();
    }
    pub fn reseed(&mut self, seed: u64) {
        self.rng = Rng::new(seed);
    }
    pub fn clear(&mut self) {
        self.bank.clear();
        self.string.reset();
        self.comb.reset();
        (self.left, self.rub, self.bow, self.scrape, self.noise, self.noise_low) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        (self.last, self.shelf, self.glare, self.loud) = (0.0, [0.0; 2], 0.0, 0.0);
        (self.held, self.cut, self.ringing) = (false, false, 0.0);
    }
    pub fn start(&mut self, c: &Common, p: &Play, key: u8, vel: f32, fresh: bool) {
        if fresh {
            self.clear();
        }
        self.key = key as f32;
        self.vel = 1.0 - c.velocity * (1.0 - vel);
        (self.held, self.cut) = (true, false);
        self.tune(c, p);
        // Felt compresses under a hard blow, so force shortens the contact: loud is also bright.
        let hard = (c.hardness + 0.75 * c.velocity * (vel - 0.7)).clamp(0.0, 1.0);
        // Mallets for high notes are smaller.
        let ms = 7.0 * (-4.2 * hard).exp() * (self.hz / 130.81).powf(-0.6);
        self.contact = (ms * 0.001 * c.sr).min(0.7 * c.sr / self.hz).max(3.0);
        self.left = self.contact;
        self.touch = if p.swell { 0.05 } else { 1.0 };
    }
    pub fn release(&mut self) {
        self.held = false;
        self.stale = true;
    }
    pub fn cut(&mut self) {
        (self.held, self.cut, self.stale, self.left) = (false, true, true, 0.0);
    }
    fn tune(&mut self, c: &Common, p: &Play) {
        self.hz = midi_to_hz(self.key + c.tune + p.bend).clamp(16.0, 0.2 * c.sr);
        let mut t60 = c.t60 * 6f32.powf(p.decay) * (self.hz / 130.81).powf(-0.35);
        t60 *= (-6.0 * p.damp).exp();
        if !self.held {
            t60 = t60.min(c.release);
        }
        if self.cut {
            t60 = 0.03;
        }
        self.t60 = t60.clamp(0.02, 60.0);
        let ln = log_ratios(c.shape + p.shape, c.stretch);
        let bright = (c.bright + p.bright).clamp(0.0, 1.0);
        let position = (c.position + p.position).clamp(0.0, 0.5);
        self.bank.tune(&Tuning { hz: self.hz, sr: c.sr, ln: &ln, t60: self.t60, bright, position, width: c.width });
        self.into0 = self.bank.mobility().max(0.05);
        if c.string > 0.0 {
            self.string.set_freq(self.hz);
            self.string.set_decay(self.t60, 0.25 + 0.7 * bright);
        }
        (self.tuned, self.stale, self.since) = (*p, false, 0);
    }
    /// Adds samples to `l` and `r`. False when nothing is left to hear.
    pub fn render(&mut self, c: &Common, p: &Play, l: &mut [f32], r: &mut [f32], gain: (f32, f32)) -> bool {
        let n = l.len();
        self.since += n;
        let same = Play { bow: self.tuned.bow, scrape: self.tuned.scrape, glare: self.tuned.glare, swell: self.tuned.swell, ..*p } == self.tuned;
        if self.stale || (self.since >= 32 && (c.moved || !same)) {
            self.tune(c, p);
        }
        let sr = c.sr;
        let (hold, swell) = (self.held as u8 as f32, if p.swell { 0.0 } else { 1.0 });
        let bow_to = (c.bow * swell + p.bow).clamp(0.0, 1.3) * hold;
        let scrape_to = (c.scrape * swell + p.scrape).clamp(0.0, 1.3) * hold;
        let quiet = self.left <= 0.0 && bow_to + scrape_to < 1e-3 && self.bow + self.scrape < 1e-3;
        if quiet && self.loud < 1e-5 {
            if !self.held {
                return false;
            }
            self.loud = 0.0;
            return true;
        }
        let k = |ms: f32| 1.0 - (-1000.0 / (ms * sr)).exp();
        let rise = if self.held { k(c.rise) } else { k(25.0) };
        let follow = k(6.0);
        // Longer notes store more energy; dividing by that keeps scraping and bowing level.
        let ring = (self.t60 * sr / 13.8).max(4.0);
        let period = sr / self.hz;
        let s = c.string;
        let hard = c.hardness;
        let noise_gain = 1.6 / (ring * self.into0).sqrt() * self.vel;
        let noise_string = 0.9 * (period / ring).sqrt().min(0.7) * self.vel;
        let noise_k = 1.0 - (-std::f32::consts::TAU * (500.0 * 28f32.powf(hard)).min(0.4 * sr) / sr).exp();
        // Bodies without harmonic partials answer a bow with one tone only, so they are bowed faster.
        let bow_speed = 0.55 * (0.35 + 0.65 * self.vel) * (1.0 + 1.5 * sin_turns(0.5 * (c.shape + p.shape).clamp(0.0, 1.0)));
        // A bow that grips harder than this per radian of the note drags the pitch down.
        // It also slips off a body that already swings much faster than the bow, which keeps long
        // decays from piling up energy in modes the bow barely feels.
        let excess = (self.ringing / (4.0 * bow_speed * self.bow.max(0.02))).powi(4);
        let slips = 1.0 / (1.0 + excess);
        let grip = std::f32::consts::TAU / period * (0.2 + 0.28 * hard) * slips;
        let strike = c.strike * self.touch * self.vel * self.vel.sqrt();
        let to_string = 0.33 * (period * self.contact).sqrt();
        let comb = (period * (0.02 + 0.96 * c.position)).max(1.0);
        let couple = s * 6.0 / ring;
        let glare_k = follow;
        let shelf_k = 1.0 - (-std::f32::consts::TAU * 900.0 / sr).exp();
        let (mut g, dg) = (gain.0, (gain.1 - gain.0) / n as f32);
        let mut loud = 0.0f32;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            let mut hit = 0.0;
            if self.left > 0.0 {
                let w = sin_turns(0.5 * self.left / self.contact);
                hit = 2.0 / self.contact * w * w * strike * (1.0 + 2.5 * c.grit * self.rng.bipolar());
                self.left -= 1.0;
            }
            self.rub += (hold - self.rub) * rise;
            self.bow += (bow_to - self.bow) * follow;
            self.scrape += (scrape_to - self.scrape) * follow;
            let (mut force, mut pluck) = (hit * (1.0 - 0.6 * s), hit * to_string);
            if self.scrape > 1e-4 {
                self.noise += (self.rng.bipolar() - self.noise) * noise_k;
                self.noise_low += (self.noise - self.noise_low) * 0.01;
                let x = (self.noise - self.noise_low) * self.scrape * self.scrape * self.rub;
                force += x * noise_gain;
                pluck += x * noise_string;
            }
            if self.bow > 1e-4 {
                // Stick and slip: friction is strongest just before the bow loses its grip.
                let speed = bow_speed * self.bow * self.rub * (1.0 + 0.12 * self.rng.bipolar());
                let v = if s > 0.0 { (1.0 - s) * self.bank.velocity() + s * self.last } else { self.bank.velocity() };
                let slip = (speed - v) / (0.55 * speed + 0.02);
                let f = (speed - v) / (1.0 + slip * slip) * grip;
                force += f / self.bank.first().max(0.08);
                // One pass of the string answers a full period, so its share is larger but stays below one.
                pluck += (speed - v) / (1.0 + slip * slip) * 0.3 * self.bow.min(1.0) * slips;
            }
            let mut string = 0.0;
            if s > 0.0 {
                self.comb.push(pluck);
                string = self.string.tick(pluck - 0.8 * self.comb.read_linear(comb));
                self.last = string;
                force += string * couple;
            }
            let (ml, mr) = self.bank.tick(force);
            let modal = 1.0 - 0.55 * s;
            let (mut a, mut b) = (ml * modal + string * s, mr * modal + string * s);
            self.glare += (p.glare - self.glare) * glare_k;
            self.shelf[0] += (a - self.shelf[0]) * shelf_k;
            self.shelf[1] += (b - self.shelf[1]) * shelf_k;
            a += (a - self.shelf[0]) * self.glare;
            b += (b - self.shelf[1]) * self.glare;
            g += dg;
            loud = loud.max(a.abs());
            *l += a * g;
            *r += b * g;
        }
        self.loud = loud;
        self.ringing += (loud - self.ringing) * (n as f32 / (0.01 * sr)).min(1.0);
        true
    }
    /// Amplitude of each mode right now, for the picture.
    pub fn amplitudes(&self) -> [f32; MODES] {
        std::array::from_fn(|i| self.bank.amplitude(i))
    }
}
