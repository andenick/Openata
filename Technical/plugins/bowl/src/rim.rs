//! One bowl: six ways for the rim to bend, each as a pair that no real bowl keeps quite in tune,
//! struck by a mallet or rubbed through friction.

use ct_dsp::util::{Rng, sin_turns};
use std::f32::consts::TAU;

pub const MODES: usize = 6;
const LANES: usize = 2 * MODES;
pub const BOWLS: &[&str] = &["Bronze bowl", "Crystal bowl", "Wine glass", "Tin cup", "Bell", "Glass plate"];

/// Frequencies against the lowest mode, how much weaker each mode sounds, and how much faster than
/// the lowest it dies per octave above it. Then what a mallet that rubs brings out: how much of the
/// higher modes, how much of its own sticking and slipping, and how high its scraping lies.
pub struct Body {
    pub ratio: [f32; MODES],
    pub fall: f32,
    pub loss: f32,
    pub sing: f32,
    pub reed: f32,
    pub dust: f32,
}
pub const BODIES: [Body; 6] = [
    Body { ratio: [1.0, 2.76, 5.14, 8.05, 11.43, 15.2], fall: 0.62, loss: 0.75, sing: 1.0, reed: 1.0, dust: 0.7 },
    Body { ratio: [1.0, 2.64, 4.86, 7.6, 10.8, 14.4], fall: 0.36, loss: 1.05, sing: 0.25, reed: 0.35, dust: 0.45 },
    Body { ratio: [1.0, 2.32, 4.25, 6.63, 9.38, 12.6], fall: 0.45, loss: 0.9, sing: 0.6, reed: 0.7, dust: 1.7 },
    Body { ratio: [1.0, 2.83, 5.42, 8.77, 12.86, 17.7], fall: 0.8, loss: 0.55, sing: 2.2, reed: 1.8, dust: 1.5 },
    Body { ratio: [1.0, 2.0, 2.4, 3.0, 4.0, 5.33], fall: 0.72, loss: 0.7, sing: 1.2, reed: 0.8, dust: 0.8 },
    Body { ratio: [1.0, 1.73, 2.33, 3.91, 4.11, 6.3], fall: 0.66, loss: 0.85, sing: 1.6, reed: 1.4, dust: 1.2 },
];
/// How far apart each pair is, against the lowest one.
const APART: [f32; MODES] = [1.0, 1.37, 0.81, 1.9, 1.23, 2.4];
/// Slip at which friction is strongest, against the speed of the mallet.
const GRIP: f32 = 0.22;
/// Where the mallet strikes, in turns. Both halves of the lowest pair get the same share there.
const STRUCK: f32 = 0.0625;

/// What a chunk needs to know, already in physical terms.
pub struct Hand {
    pub hz: f32,
    pub body: usize,
    /// Distance of the lowest pair in Hz.
    pub beat: f32,
    /// Seconds to fall by 60 dB, lowest mode.
    pub ring: f32,
    /// 0 is felt, 1 is wood.
    pub hard: f32,
    pub overtones: f32,
    /// Speed of the mallet along the rim, 0..=1, which is also how far the rim will swing.
    pub speed: f32,
    /// How fast the rim forgets swings that are not under the mallet, per second.
    pub gather: f32,
    /// 0 when the mallet is off the rim, 1 when it is on.
    pub contact: f32,
    /// How firmly the mallet lies on the rim, 0..=1.
    pub lean: f32,
    /// Seconds until the rim sings.
    pub build: f32,
    pub turn: f32,
    pub scrape: f32,
    pub edge: f32,
    pub swirl: f32,
    pub width: f32,
    pub gain: f32,
    pub fade: [f32; 2],
}

/// Sum of the products, four at a time, which the processor does at once.
#[inline]
fn dot(a: &[f32; LANES], b: &[f32; LANES]) -> f32 {
    let mut s = [0.0f32; 4];
    for (a, b) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
        for i in 0..4 {
            s[i] += a[i] * b[i];
        }
    }
    s[0] + s[1] + s[2] + s[3]
}

pub struct Rim {
    /// Velocity of each mode at the rim and its quadrature. The first half are the pairs' lower
    /// halves, which bend along the zero angle, the second half lie between them.
    pub re: [f32; LANES],
    pub im: [f32; LANES],
    /// The mallet's place, in turns.
    pub angle: f32,
    /// The stroke under way: samples left, length, force of each mode.
    left: f32,
    length: f32,
    blow: [f32; LANES],
    knock: f32,
    rng: Rng,
    grind: f32,
    low: f32,
    base: f32,
    gain: f32,
    speed: f32,
    contact: f32,
    press: f32,
    /// The bowl that `shape` belongs to, and for each of its modes the logarithm of its ratio, how
    /// loud it is and how fast it dies.
    known: usize,
    shape: [[f32; MODES]; 3],
}
impl Rim {
    pub fn new(seed: u64) -> Self {
        Self {
            re: [0.0; LANES],
            im: [0.0; LANES],
            angle: STRUCK,
            left: 0.0,
            length: 1.0,
            blow: [0.0; LANES],
            knock: 0.0,
            rng: Rng::new(seed),
            grind: 0.0,
            low: 0.0,
            base: 0.0,
            gain: 0.0,
            speed: 0.0,
            contact: 0.0,
            press: 0.0,
            known: usize::MAX,
            shape: [[0.0; MODES]; 3],
        }
    }
    pub fn still(&mut self) {
        let rng = std::mem::replace(&mut self.rng, Rng::new(1));
        *self = Self { rng, ..Self::new(1) };
    }
    /// Swing of the whole rim, for deciding when it is over.
    pub fn swing(&self) -> f32 {
        self.re.iter().chain(&self.im).map(|v| v * v).sum::<f32>().sqrt()
    }
    pub fn strike(&mut self, h: &Hand, force: f32, sr: f32) {
        // Felt stays on the rim for longer than wood, and a short period leaves it less time.
        let contact = (0.0065 * (0.06f32).powf(h.hard)).min(0.55 / h.hz).max(2.0 / sr);
        self.length = (contact * sr).max(2.0);
        self.left = self.length;
        self.knock = force * (0.1 + 0.9 * h.hard);
        for k in 0..MODES {
            let ratio = BODIES[h.body].ratio[k];
            // A soft head wraps round the short waves of the higher modes.
            let soft = ratio.powf(-1.7 * (1.0 - h.hard));
            let n = (k + 2) as f32;
            for (j, turn) in [0.25, 0.0].into_iter().enumerate() {
                self.blow[k + j * MODES] = force * soft * sin_turns(n * STRUCK + turn) * 2.0 / self.length;
            }
        }
    }
    pub fn render(&mut self, h: &Hand, sr: f32, l: &mut [f32], r: &mut [f32]) {
        let body = &BODIES[h.body];
        if self.known != h.body {
            self.known = h.body;
            self.shape = [body.ratio.map(f32::ln), body.ratio.map(|r| r.powf(-body.fall)), body.ratio.map(|r| r.powf(body.loss))];
        }
        let [high, loudness, losses] = self.shape;
        let n = l.len() as f32;
        let (mut cos, mut sin, mut hold, mut wl, mut wr, mut wi, mut sung) =
            ([0.0f32; LANES], [0.0f32; LANES], [0.0f32; LANES], [0.0f32; LANES], [0.0f32; LANES], [0.0f32; LANES], [0.0f32; LANES]);
        // A turning pattern, heard with one half a quarter period late, comes out lower by its turns
        // times its lobes, like a passing car. With Swirl up it splits evenly to both sides instead.
        // This is the balance of the two, taken back below so that Turn does not detune the note.
        let (q, p) = (1.0 - h.swirl, h.swirl);
        let (down, up) = ((1.0 + q).powi(2) + p * p, (1.0 - q).powi(2) + p * p);
        let passing = h.turn * (down - up) / (down + up);
        for k in 0..MODES {
            let ratio = body.ratio[k];
            let hz = h.hz * ratio + (k + 2) as f32 * passing;
            // Modes the ear or the converter cannot follow fade out before they would fold.
            let audible = ((0.42 * sr.min(48_000.0) - hz) / 2_000.0).clamp(0.0, 1.0);
            // A mallet on the rim swallows part of the short waves.
            let loss = (6.9 * losses[k] / h.ring + if k == 0 { 0.0 } else { 5.0 * h.lean }) / sr;
            let decay = (-loss).exp();
            let loud = if k == 0 { 1.0 } else { loudness[k] * h.overtones } * audible;
            // Hard mallets chatter, and that keeps the higher modes singing; felt lets them sleep.
            // Noise of this strength holds a mode with this loss at a fixed share of the lowest.
            let share = if k == 0 { 0.0 } else { body.sing * (0.006 + 0.5 * h.hard.powf(1.2)) * (-1.5 * (1.0 - h.hard) * high[k]).exp() };
            let chatter = share.min(0.7) * (2.0 * loss * 3.0).sqrt() * audible;
            let away = 0.5 * h.beat * APART[k];
            // Neighbouring modes lean to different sides.
            let side = if k % 2 == 0 { 1.0 } else { -1.0 } * h.width * if k == 0 { 0.25 } else { 0.6 };
            for (j, sign) in [-1.0, 1.0].into_iter().enumerate() {
                let i = k + j * MODES;
                let a = TAU * (hz + sign * away).clamp(1.0, 0.45 * sr) / sr;
                (cos[i], sin[i]) = (a.cos() * decay, a.sin() * decay);
                hold[i] = ((-1.1 + 0.5 * h.hard) * high[k]).exp() * audible;
                sung[i] = chatter;
                let p = side * if j == 0 { 1.0 } else { -1.0 };
                (wl[i], wr[i]) = (loud * (1.0 - p), loud * (1.0 + p));
            }
            // The second half of a pair is heard a quarter period later. A pattern that turns with
            // the mallet then keeps its loudness; Swirl brings the turning back.
            wi[k + MODES] = 1.0 - h.swirl;
        }
        self.angle = (self.angle + h.turn * n / sr).fract();
        // Each pair splits into a pattern under the mallet and one between. Without a hand on it the
        // second would keep what the mallet leaves behind as it turns, and the two would run round
        // the rim as a wave whose loudness depends on its history.
        let (mut along, mut across) = ([0.0f32; MODES], [0.0f32; MODES]);
        for k in 0..MODES {
            let m = (k + 2) as f32;
            (along[k], across[k]) = (sin_turns(m * self.angle + 0.25), sin_turns(m * self.angle));
            hold[k] *= along[k];
            hold[k + MODES] *= across[k];
            sung[k] *= along[k];
            sung[k + MODES] *= across[k];
        }
        // The mallet bridges short waves, so chattering high tones hardly upset its grip.
        let felt: [f32; LANES] = std::array::from_fn(|i| hold[i] * if i % MODES == 0 { 1.0 } else { 0.02 });
        // What each side hears of a mode and of its quadrature.
        let (rl, rr): ([f32; LANES], [f32; LANES]) = (std::array::from_fn(|i| wl[i] * (1.0 - wi[i])), std::array::from_fn(|i| wr[i] * (1.0 - wi[i])));
        let (il, ir): ([f32; LANES], [f32; LANES]) = (std::array::from_fn(|i| wl[i] * wi[i]), std::array::from_fn(|i| wr[i] * wi[i]));
        let gather = h.gather / sr;
        let (mut keep, mut swap) = ([0.0f32; LANES], [0.0f32; LANES]);
        for k in 0..MODES {
            (keep[k], keep[k + MODES]) = (gather * across[k] * across[k], gather * along[k] * along[k]);
            swap[k] = gather * across[k] * along[k];
            swap[k + MODES] = swap[k];
        }
        // Friction strong enough to make up for the losses and to build within the time asked.
        // A mode cannot be driven up in a few periods without being pulled flat, so low bowls
        // answer more slowly, and once the rim swings only enough friction stays to keep it going.
        let swing = (0..LANES).step_by(MODES).map(|i| self.re[i] * self.re[i] + self.im[i] * self.im[i]).sum::<f32>().sqrt();
        let ease = 1.0 - 0.8 * (swing / h.speed.max(1e-3)).min(1.0).powi(2);
        let growth = ease * 6.0 / (h.build.max(30.0 / h.hz) * sr) + 6.9 / (h.ring * sr);
        let (press, dp) = (self.press, (growth / GRIP * 1.15 - self.press) / n);
        self.press += dp * n;
        let (v0, dv) = (self.speed, (h.speed - self.speed) / n);
        let (c0, dc) = (self.contact, (h.contact - self.contact) / n);
        let (g0, g1) = (self.gain * h.fade[0], h.gain * h.fade[1]);
        (self.speed, self.contact, self.gain) = (h.speed, h.contact, h.gain);
        let rubbing = c0 > 1e-4 || h.contact > 1e-4;
        let grain = 1.0 - (-TAU * (600.0 + 6_000.0 * h.hard) * body.dust / sr).exp();
        // What is heard of the sticking and slipping goes from a hum to a buzz.
        let dull = 1.0 - (-TAU * (500.0 * 24f32.powf(h.hard)).max(1.5 * h.hz) / sr).exp();
        let edge = h.edge * body.reed * (0.4 + 1.1 * h.hard);
        let thin = 1.0 - (-TAU * 0.6 * h.hz / sr).exp();
        for (t, (l, r)) in l.iter_mut().zip(r).enumerate() {
            let t = (t + 1) as f32;
            for i in 0..LANES {
                let (x, y) = (self.re[i], self.im[i]);
                self.re[i] = x * cos[i] - y * sin[i];
                self.im[i] = x * sin[i] + y * cos[i];
            }
            let mut heard = 0.0;
            if self.left > 0.0 {
                let shape = 0.5 - 0.5 * sin_turns(self.left / self.length + 0.25);
                for (x, b) in self.re.iter_mut().zip(&self.blow) {
                    *x += b * shape;
                }
                heard += 0.10 * self.knock * shape * self.rng.bipolar();
                self.left -= 1.0;
            }
            if rubbing {
                // The same for both halves of every pair, laid out as `re` and `im` are.
                for v in [&mut self.re, &mut self.im] {
                    let other: [f32; LANES] = std::array::from_fn(|i| v[(i + MODES) % LANES]);
                    for i in 0..LANES {
                        v[i] += other[i] * swap[i] - v[i] * keep[i];
                    }
                }
                let speed = (v0 + dv * t).max(1e-4);
                let rim = dot(&self.re, &felt);
                let dust = self.rng.bipolar();
                self.grind += (dust - self.grind) * grain;
                // Friction rises until the rim slips and falls again beyond that. The falling part
                // is what feeds the rim.
                let slip = (speed - rim) / (GRIP * speed);
                let mu = 2.0 * slip / (1.0 + slip * slip);
                let on = c0 + dc * t;
                let force = (press + dp * t) * speed * on * (mu + 0.25 * (0.2 + h.scrape) * self.grind);
                let dust = dust * speed * on;
                for ((x, w), s) in self.re.iter_mut().zip(&hold).zip(&sung) {
                    *x += force * w + dust * s;
                }
                // The contact itself is heard too: the jerks of sticking and slipping, and grit.
                self.low += (mu - self.low) * dull;
                self.base += (self.low - self.base) * thin;
                heard += speed * on * (edge * 0.55 * (self.low - self.base) + 0.16 * h.scrape * self.grind);
            }
            let g = g0 + (g1 - g0) * t / n;
            *l += g * (heard + dot(&self.re, &rl) + dot(&self.im, &il));
            *r += g * (heard + dot(&self.re, &rr) + dot(&self.im, &ir));
        }
    }
}
