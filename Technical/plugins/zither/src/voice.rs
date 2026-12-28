//! One played course: two strings, the pick, the finger behind the bridge and the buzzing bridge.

use crate::string::Loop;
use ct_dsp::delay::DelayLine;
use ct_dsp::util::{Rng, midi_to_hz, sin_turns};

/// Place of the pick or bow as a share of the string's length.
fn spot(c: &Common, p: &Play) -> f32 {
    0.02 + 0.96 * (c.place + p.place).clamp(0.0, 0.5)
}
/// Samples after the pick has left until the last of it has passed the dispersion.
const RUNOUT: f32 = 400.0;
/// Steps of the dispersion and how strong each is under the hardest pick.
const SPREAD: usize = 6;
const STIFF: f32 = 0.7;

pub struct Common {
    pub sr: f32,
    pub pick: f32,
    pub place: f32,
    pub t60: f32,
    pub tone: f32,
    pub buzz: f32,
    pub course: f32,
    pub twang: f32,
    pub release: f32,
    pub velocity: f32,
    pub tune: f32,
}
#[derive(Clone, Copy, Default)]
pub struct Play {
    pub bend: f32,
    pub tremolo: f32,
    pub shimmer: f32,
    pub mute: f32,
    pub buzz: f32,
    pub place: f32,
    pub bow: f32,
    /// The slide moves the place, also on a string that rings.
    pub listen: bool,
    /// Level of a bowed note that nobody presses, or a negative number without the bow.
    pub rest: f32,
}

pub struct Voice {
    strings: [Loop; 2],
    /// What pick and bow did, and how the string moved, for the wave that returns from the bridge.
    comb: DelayLine,
    nut: DelayLine,
    rng: Rng,
    key: f32,
    pub hz: f32,
    /// Semitones the string is bent right now, for the picture.
    pub bent: f32,
    vel: f32,
    left: f32,
    contact: f32,
    force: f32,
    soft: [f32; 2],
    /// Where the string was plucked last, and what the finger hears of it since it moved on.
    plucked: f32,
    ear: DelayLine,
    heard: (f32, f32),
    /// The pluck on its way along a stiff string, and how stiff it is.
    spread: [f32; SPREAD],
    stiff: f32,
    twang: f32,
    held: bool,
    cut: bool,
    trill: f32,
    bow: f32,
    buzz: f32,
    size: f32,
    rattle: [f32; 2],
    send: f32,
    pub loud: f32,
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        Self {
            strings: [Loop::new(), Loop::new()],
            comb: DelayLine::new(),
            nut: DelayLine::new(),
            rng: Rng::new(seed),
            key: 60.0,
            hz: 261.6,
            bent: 0.0,
            vel: 0.0,
            left: 0.0,
            contact: 1.0,
            force: 0.0,
            soft: [0.0; 2],
            plucked: 0.0,
            ear: DelayLine::new(),
            heard: (0.0, 1.0),
            spread: [0.0; SPREAD],
            stiff: 0.0,
            twang: 0.0,
            held: false,
            cut: false,
            trill: 0.0,
            bow: 0.0,
            buzz: 0.0,
            size: 0.0,
            rattle: [0.0; 2],
            send: 1.0,
            loud: 0.0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.strings.iter_mut().for_each(|s| s.prepare(sr, 14.0));
        self.comb.prepare(sr, 40.0);
        self.nut.prepare(sr, 40.0);
        self.ear.prepare(sr, 40.0);
    }
    pub fn clear(&mut self) {
        self.strings.iter_mut().for_each(|s| s.clear());
        self.comb.reset();
        self.nut.reset();
        self.ear.reset();
        self.heard.0 = 0.0;
        (self.soft, self.rattle, self.spread) = ([0.0; 2], [0.0; 2], [0.0; SPREAD]);
        (self.left, self.bow, self.size, self.loud, self.twang, self.trill) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        (self.held, self.cut) = (false, false);
    }
    pub fn reseed(&mut self, seed: u64) {
        self.rng = Rng::new(seed);
    }
    pub fn start(&mut self, c: &Common, p: &Play, key: u8, vel: f32, fresh: bool) {
        if fresh {
            self.clear();
            self.buzz = c.buzz + p.buzz;
            self.send = 1.0;
        }
        self.key = key as f32;
        (self.held, self.cut) = (true, false);
        self.vel = 1.0 - c.velocity * (1.0 - vel);
        self.twang = c.twang * self.vel * self.vel;
        self.tune(c, p, fresh);
        self.pluck(c, p, vel, if p.rest >= 0.0 { 0.05 } else { 1.0 });
        self.loud = 1.0;
    }
    fn pluck(&mut self, c: &Common, p: &Play, vel: f32, strength: f32) {
        self.plucked = spot(c, p);
        let v = 1.0 - c.velocity * (1.0 - vel);
        let hard = (c.pick + 0.6 * c.velocity * (vel - 0.7)).clamp(0.0, 1.0);
        let period = c.sr / self.hz;
        let ms = 1.8 * (-2.9 * hard).exp();
        // The highs of a hard pluck run ahead along a stiff string and the lows follow, which makes a
        // short chirp of what would be one tall spike, just as bright.
        self.stiff = STIFF * hard;
        self.contact = (ms * 0.001 * c.sr).min(0.4 * period).max(2.0);
        self.left = self.contact;
        self.force = v * v.sqrt() * strength * 0.62 * (period / self.contact).sqrt() * (self.hz / 262.0).powf(0.25);
        // The flesh of a fingertip rounds the corner that a plectrum leaves sharp.
        self.soft[1] = 1.0 - (-std::f32::consts::TAU * (900.0 * 14f32.powf(hard)).min(0.4 * c.sr) / c.sr).exp();
    }
    pub fn release(&mut self) {
        self.held = false;
    }
    pub fn cut(&mut self) {
        (self.held, self.cut, self.left) = (false, true, 0.0);
    }
    fn tune(&mut self, c: &Common, p: &Play, jump: bool) {
        self.bent = p.bend;
        self.hz = midi_to_hz(self.key + c.tune + p.bend + self.twang).clamp(16.0, 0.14 * c.sr);
        let mut t60 = c.t60 * (self.hz / 130.81).powf(-0.35) * (-5.0 * p.mute).exp();
        if !self.held {
            t60 = t60.min(c.release);
        }
        if self.cut {
            t60 = 0.02;
        }
        let apart = 2f32.powf(c.course / 2400.0);
        // On a buzzing bridge the highs are made anew at every swing.
        let tone = (c.tone + 0.3 * self.buzz * (1.0 - c.tone)) * (1.0 - 0.6 * p.mute);
        self.strings[0].tune(c.sr, self.hz / apart, t60 * 1.05, tone, jump);
        self.strings[1].tune(c.sr, self.hz * apart, t60 * 0.92, tone * 0.93, jump);
    }
    /// A string that rings cannot be plucked elsewhere, but it can be heard elsewhere. The finger that
    /// slides away from where the note was plucked takes the ear along: a wave and its echo from the
    /// near end cancel where a string has its nodes. Without movement nothing is changed.
    fn listen(&mut self, c: &Common, p: &Play, y: &mut [f32], follow: f32) {
        let at = spot(c, p);
        // A bow moves for real.
        let away = if p.rest >= 0.0 { 0.0 } else { ((at - self.plucked).abs() / 0.15).min(1.0) };
        let (goal, step) = (at * c.sr / self.hz, follow / y.len() as f32);
        let (mut mix, mut delay) = if self.heard.0 < 1e-4 { (0.0, goal) } else { self.heard };
        let (dm, dd) = ((0.9 * away - mix) * step, (goal - delay) * step);
        // As loud as before for a string with the usual overtones.
        let level = |m: f32| 1.0 / (1.0 + m * m - 1.4 * m * (std::f32::consts::TAU * at).cos()).sqrt();
        let (mut g, end) = (level(mix), level(mix + dm * y.len() as f32));
        let dg = (end - g) / y.len() as f32;
        for y in y {
            self.ear.push(*y);
            (mix, delay, g) = (mix + dm, delay + dd, g + dg);
            if mix > 1e-4 {
                *y = (*y - mix * self.ear.read_cubic(delay)) * g;
            }
        }
        self.heard = (mix, delay);
    }
    /// Adds the course to `out` and its share for the sympathetic strings to `halo`.
    pub fn render(&mut self, c: &Common, p: &Play, out: &mut [f32], halo: &mut [f32], gain: (f32, f32)) -> bool {
        let n = out.len();
        let sr = c.sr;
        if self.held && p.tremolo > 0.03 {
            // Repeated picking, faster and stronger with pressure.
            self.trill += (5.0 + 11.0 * p.tremolo) * n as f32 / sr;
            if self.trill >= 1.0 {
                self.trill -= 1.0;
                let v = (0.2 + 0.85 * p.tremolo).min(1.0) * self.rng.range(0.85, 1.0);
                self.pluck(c, p, v, 0.6);
            }
        } else {
            self.trill = 0.85;
        }
        // Velocity has its say only while nobody presses.
        let bow = if self.held { p.bow + p.rest.max(0.0) * self.vel } else { 0.0 };
        if self.loud < 1e-5 && self.left <= -RUNOUT && bow <= 0.0 && self.bow < 1e-4 {
            return self.held;
        }
        self.twang *= (-(n as f32) / (0.045 * sr)).exp();
        if self.twang < 0.002 {
            self.twang = 0.0;
        }
        self.tune(c, p, false);
        let place = (sr / self.hz * spot(c, p)).max(1.0);
        let follow = (n as f32 / (0.008 * sr)).min(1.0);
        let (mut buzz, mut send) = (self.buzz, self.send);
        let dbuzz = ((c.buzz + p.buzz).clamp(0.0, 1.2) - buzz) * follow / n as f32;
        let dsend = ((1.0 + p.shimmer).max(0.0) - send) * follow / n as f32;
        let fall = (-1.0 / (0.12 * sr)).exp();
        let edge = 1.0 - (-std::f32::consts::TAU * 800.0 / sr).exp();
        self.bow += (bow - self.bow) * follow;
        let speed = 0.55 * self.bow;
        // Low strings take fewer turns per second, so the bow grips them harder to speak as quickly;
        // and any string harder until it swings.
        let grip = (0.4 * (262.0 / self.hz).sqrt()).clamp(0.3, 0.8) * (1.0 + 2.0 * (1.0 - self.size / (1.5 * speed + 1e-6)).max(0.0));
        let (mut feed, mut pair) = ([0.0f32; 32], [0.0f32; 32]);
        let (left, contact, force, soft, rng, comb, nut) = (&mut self.left, self.contact, self.force, &mut self.soft, &mut self.rng, &mut self.comb, &mut self.nut);
        let (spread, stiff) = (&mut self.spread, self.stiff);
        self.strings[0].run(n, |i, back| {
            let mut x = 0.0;
            if *left > -RUNOUT {
                if *left > 0.0 {
                    let w = sin_turns(0.5 * *left / contact);
                    x = force * w * w * (1.0 + 0.5 * rng.bipolar());
                }
                *left -= 1.0;
                soft[0] += (x - soft[0]) * soft[1];
                x = soft[0];
                for s in spread.iter_mut() {
                    // Allpass: y = -k x + s, s = x + k y.
                    let y = *s - stiff * x;
                    *s = x + stiff * y;
                    x = y;
                }
            }
            if speed > 1e-4 {
                // Pressure as an endless bow: it grips while the string is slower than itself and
                // slips beyond. The string moves by its two waves, one on its way back from the end.
                let v = back - nut.read_linear(place);
                let s = speed * (1.0 + 0.06 * rng.bipolar());
                let slip = (s - v) / (0.45 * s + 0.02);
                x += (s - v) / (1.0 + slip * slip) * grip;
            }
            comb.push(x);
            let x = x - comb.read_linear(place);
            nut.push(back + x);
            feed[i] = x;
            pair[i] = back + x;
            x
        });
        self.strings[1].run(n, |i, back| {
            let x = feed[i] * 0.8;
            pair[i] += (back + x) * 0.7;
            x
        });
        if p.listen {
            self.listen(c, p, &mut pair[..n], follow);
        }
        let (mut g, dg) = (gain.0, (gain.1 - gain.0) / n as f32);
        let mut loud = 0.0f32;
        for i in 0..n {
            let y = pair[i];
            loud = loud.max(y.abs());
            self.size = y.abs().max(self.size * fall);
            buzz += dbuzz;
            send += dsend;
            g += dg;
            // The string slaps against a curved bridge on one side of its swing. Measured against
            // its present size, so that the buzz lasts as long as the note.
            let mut rattle = 0.0;
            if buzz > 0.0 {
                let over = (y / (self.size + 1e-6) - 0.5).max(0.0) * 2.0;
                let hit = over * over * self.size;
                self.rattle[0] += (hit - self.rattle[0]) * edge;
                self.rattle[1] += (hit - self.rattle[0] - self.rattle[1]) * edge;
                rattle = (hit - self.rattle[0] - self.rattle[1]) * buzz * 3.0;
            }
            let y = (y + rattle) / (1.0 + 0.5 * buzz) * g;
            out[i] += y;
            halo[i] += y * send;
        }
        (self.buzz, self.send) = (buzz, send);
        self.loud = loud.max(self.loud * (1.0 - 25.0 * n as f32 / sr).max(0.0));
        true
    }
}
