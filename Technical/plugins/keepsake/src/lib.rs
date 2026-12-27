//! Keepsake: six kinds of imperfection on one screen, one knob each.

mod noise;
mod space;
mod wobble;

use ct_core::*;
use ct_dsp::{
    delay::DelayLine,
    filter::{Biquad, OnePole, Svf, SvfMode, TiltEq},
    meter::k_weighting,
    shape::{Adaa1, Bitcrush, OversamplePhase, Oversampler, Shaper},
    util::{DcBlock, Noise, Rng, smoothstep},
};
use ct_ui::{Align2, Hero, Plugin, Pos2, pos2, vec2};
use noise::Dirt;
use space::Space;
use std::sync::OnceLock;
use wobble::{LIMIT_S, Wobble, depth, reach};

params! {
    NOISE = P::pct("noise", "Noise", 0.25).desc("Level of the background dirt: crackle, hiss, hum, rain or static. Off at the left, a whisper at a quarter, in the foreground at the right.");
    WOBBLE = P::pct("wobble", "Wobble", 0.3).desc("How far the pitch drifts. The first third is a gentle nostalgia, the middle is plainly out of tune, the end is melting.");
    DRIVE = P::pct("drive", "Drive", 0.3).desc("Overload in a cheap preamp: warmth first, then fuzz. Loudness is held, so this changes texture.");
    BITS = P::pct("bits", "Bits", 0.2).desc("Fewer bits and a lower sample rate together: from late sampler to toy keyboard. Expect ringing overtones toward the right.");
    SPACE = P::pct("space", "Space", 0.2).desc("Amount of a small, imperfect room around everything, noise included.");
    AGE = P::pct("age", "Age", 0.3).desc("Wear. Lows and highs fade, the image narrows, the level flickers and drops out.");
    TONE = P::bipolar("tone", "Tone", 0.0).desc("Darker to the left, brighter to the right.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blend with the untouched sound. With Wobble up, the middle gives a slow chorus.");
    NOISE_KIND = P::choice("noise_kind", "Noise type", noise::KINDS, 0).group("Noise").desc("Vinyl crackles and rumbles once per turn. Tape hisses. Hum buzzes at 50 Hz. Rain patters. Radio drifts between stations.");
    FOLLOW = P::bipolar("follow", "Follow", -1.0).group("Noise").desc("Left: the noise sounds only while you play and stops with you. Centre: it runs all the time. Right: it steps back under the music and fills the gaps.");
    WOBBLE_KIND = P::choice("wobble_kind", "Wobble type", wobble::KINDS, 0).group("Wobble").desc("Warp swings evenly like a bent record. Drift wanders at random. Flutter shivers fast. Slip jumps to a new pitch and slides home.");
    WOBBLE_RATE = P::log("wobble_rate", "Rate", 0.2, 6.0, 0.8).unit(Unit::Hz).group("Wobble").desc("How often the pitch moves. 0.55 Hz is one turn of a record.");
    SPREAD = P::pct("spread", "Spread", 0.25).group("Wobble").desc("Lets left and right wobble apart. Wider and more seasick; 0 % stays solid in mono.");
    DRIVE_KIND = P::choice("drive_kind", "Drive type", &["Warm", "Crunch", "Torn"], 0).group("Drive and bits").desc("Warm rounds peaks. Crunch is a hot cassette input. Torn is a small speaker with a split cone.");
    BITS_STYLE = P::bipolar("bits_style", "Bits or rate", 0.0).group("Drive and bits").desc("Left lowers only the bit depth, which adds grain. Right lowers only the sample rate, which adds metallic mirror tones. Centre does both.");
    SMOOTH = P::toggle("smooth", "Smooth", true).group("Drive and bits").desc("Filters the converter's staircase like a good sampler does. Off leaves the harsh digital edge in.");
    SPACE_KIND = P::choice("space_kind", "Space type", space::KINDS, 0).group("Space").desc("Room is small and boxy. Hall is soft and blurred. Spring splashes and boings, as in an old combo.");
    SECONDS = P::log("seconds", "Length", 0.2, 6.0, 1.0).unit(Unit::Sec).group("Space").desc("How long the room rings.");
    DROPOUTS = P::pct("dropouts", "Drop-outs", 0.4).group("Output").desc("How much of Age is sudden loss of level. 0 % keeps only the fading tone.");
    LEVEL = P::db("level", "Level", -24.0, 24.0, 0.0).group("Output").desc("Final level of everything.");
}

#[derive(Clone, Copy, PartialEq)]
struct Cheap(usize);
impl Shaper for Cheap {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        match self.0 {
            0 => x / (1.0 + x * x).sqrt(),
            1 => 0.4 * (2.5 * x).asinh(),
            _ => x.clamp(-0.4, 0.9),
        }
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        match self.0 {
            0 => (1.0 + x * x).sqrt(),
            1 => {
                let u = 2.5 * x;
                0.16 * (u * u.asinh() - (1.0 + u * u).sqrt())
            }
            _ if x > 0.9 => 0.9 * (x - 0.45),
            _ if x < -0.4 => -0.4 * (x + 0.2),
            _ => 0.5 * x * x,
        }
    }
}
const OFFSET: [f32; 3] = [0.35, 0.12, 0.1];
fn drive_gain(amount: f32) -> f32 {
    10f32.powf(amount * 32.0 / 20.0)
}

/// Loudness each drive setting adds, in dB: `[kind][amount in tenths]`.
fn makeup() -> &'static [[f32; 12]; 3] {
    static T: OnceLock<[[f32; 12]; 3]> = OnceLock::new();
    T.get_or_init(|| {
        let mut n = Noise::new(5);
        n.prepare(48_000.0);
        let mut x: Vec<f32> = (0..5000).map(|i| (n.pink() + n.brown()) * (-((i % 2500) as f32) / 800.0).exp()).collect();
        let r = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        x.iter_mut().for_each(|v| *v *= 0.07 / r);
        let loud = |f: &mut dyn FnMut(f32) -> f32| -> f32 {
            let mut k = k_weighting(48_000.0).map(|c| {
                let mut b = Biquad::new();
                b.set(c);
                b
            });
            x.iter()
                .map(|&v| {
                    let y = k[0].tick(f(v));
                    k[1].tick(y).powi(2)
                })
                .sum()
        };
        let dry = loud(&mut |v| v);
        std::array::from_fn(|kind| {
            std::array::from_fn(|a| {
                let g = drive_gain(a as f32 / 10.0);
                let mut s = Adaa1::new(Cheap(kind));
                10.0 * (loud(&mut |v| s.tick(v * g + OFFSET[kind])) / dry).log10()
            })
        })
    })
}

/// Word length and sample rate for a knob position.
fn converter(amount: f32, style: f32) -> (f32, f32) {
    let (b, r) = (amount * (1.0 - style.max(0.0)), amount * (1.0 + style.min(0.0)));
    (13.0 - 10.0 * b.powf(0.75), 44_100.0 * 0.055f32.powf(r))
}
fn band(age: f32) -> (f32, f32) {
    (20.0 * 14f32.powf(age), 20_000.0 * 0.15f32.powf(age))
}
/// How present an effect is: fades in over the first few percent, so 0 is really off.
fn on(amount: f32) -> f32 {
    smoothstep((amount / 0.06).min(1.0))
}
/// Converters in cheap samplers squeeze the word logarithmically; this is their curve.
const MU: f32 = 30.0;

struct Channel {
    dry: DelayLine,
    os: Oversampler,
    curve: Adaa1<Cheap>,
    dc: DcBlock,
    cone: [Svf; 2],
    crush: Bitcrush,
    steps: Svf,
    line: DelayLine,
    age: [Svf; 3],
    tilt: TiltEq,
}

struct Keepsake {
    sr: f32,
    ch: [Channel; 2],
    dirt: Dirt,
    dirt_kind: usize,
    dirt_gate: f32,
    dirt_key: f32,
    wobble: Wobble,
    centre: f32,
    space: Space,
    kind: usize,
    kind_fade: f32,
    drive: [f32; 2],
    smooth: f32,
    drop: [Drop; 2],
    flicker: OnePole,
    flick_rng: Rng,
    dip: [f32; 2],
    narrow: f32,
    count: usize,
    peaks: [f32; 3],
    first: bool,
}

struct Drop {
    rng: Rng,
    left: f32,
    length: f32,
    depth: f32,
}
impl Drop {
    fn new(seed: u64) -> Self {
        Self { rng: Rng::new(seed), left: 0.0, length: 1.0, depth: 0.0 }
    }
    /// Gain change in dB; `rate` calls a second.
    fn tick(&mut self, amount: f32, rate: f32) -> f32 {
        if self.left <= 0.0 {
            let (a, b, c) = (self.rng.uniform(), self.rng.uniform(), self.rng.uniform());
            if a < 4.0 * amount / rate {
                self.length = (0.03 + 0.2 * b * b) * rate;
                self.left = self.length;
                self.depth = amount.sqrt() * (4.0 + 22.0 * c * c);
            }
            return 0.0;
        }
        self.left -= 1.0;
        let t = (1.0 - self.left / self.length).clamp(0.0, 1.0);
        // Falls fast, comes back slowly.
        let s = t.powf(0.6);
        -self.depth * (0.5 - 0.5 * (std::f32::consts::TAU * s).cos())
    }
}

const CENTRE_S: f32 = 0.001;
const OS: usize = 4;

impl Keepsake {
    fn new() -> Self {
        let ch = || Channel {
            dry: DelayLine::new(),
            os: Oversampler::new(),
            curve: Adaa1::new(Cheap(0)),
            dc: DcBlock::new(),
            cone: [Svf::new(), Svf::new()],
            crush: Bitcrush::new(),
            steps: Svf::new(),
            line: DelayLine::new(),
            age: [Svf::new(), Svf::new(), Svf::new()],
            tilt: TiltEq::new(),
        };
        Self {
            sr: 48_000.0,
            ch: [ch(), ch()],
            dirt: Dirt::new(),
            dirt_kind: 0,
            dirt_gate: 1.0,
            dirt_key: 0.0,
            wobble: Wobble::new(),
            centre: 0.0,
            space: Space::new(),
            kind: 0,
            kind_fade: 1.0,
            drive: [1.0; 2],
            smooth: 1.0,
            drop: [Drop::new(31), Drop::new(32)],
            flicker: OnePole::new(),
            flick_rng: Rng::new(33),
            dip: [1.0; 2],
            narrow: 0.0,
            count: 0,
            peaks: [0.0; 3],
            first: true,
        }
    }
}

impl Processor for Keepsake {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        makeup();
        for c in &mut self.ch {
            c.dry.prepare(sr, 12.0);
            c.os.prepare(sr, OS, OversamplePhase::Linear);
            c.dc.prepare(sr);
            c.cone.iter_mut().chain(&mut c.age).for_each(|f| f.prepare(sr));
            c.cone[0].set(SvfMode::Highpass, 190.0, 0.9, 0.0);
            c.cone[1].set(SvfMode::Lowpass, 3600.0, 1.6, 0.0);
            c.crush.prepare(sr);
            c.steps.prepare(sr);
            c.line.prepare(sr, 2000.0 * LIMIT_S + 5.0);
            c.tilt.prepare(sr);
        }
        self.dirt.prepare(sr);
        self.wobble.prepare(sr);
        self.space.prepare(sr);
        self.flicker.prepare(sr / 32.0);
        self.flicker.set_freq(1.2);
        self.reset();
    }
    fn reset(&mut self) {
        for c in &mut self.ch {
            c.dry.reset();
            c.os.reset();
            c.curve.reset();
            c.dc.reset();
            c.cone.iter_mut().chain(&mut c.age).for_each(Svf::reset);
            c.crush.reset();
            c.steps.reset();
            c.line.reset();
            c.tilt.reset();
        }
        self.dirt.reset(self.dirt_kind);
        self.dirt_key = 0.0;
        self.wobble.reset();
        self.space.reset();
        self.flicker.reset();
        self.dip = [1.0; 2];
        self.first = true;
    }
    fn latency(&self) -> usize {
        self.ch[0].os.latency() + (CENTRE_S * self.sr) as usize
    }
    fn tail(&self) -> f32 {
        6.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, c.sr);
        let first = std::mem::take(&mut self.first);
        let glide = |ms: f32| if first { 1.0 } else { 1.0 - (-(n as f32) * 1000.0 / (ms * sr)).exp() };
        let step = 1.0 / (0.015 * sr);

        // Kinds change through a short fade, one at a time.
        let want = c.choice(DRIVE_KIND);
        if first {
            self.kind = want;
            self.kind_fade = 1.0;
            self.dirt_kind = c.choice(NOISE_KIND);
            self.dirt.reset(self.dirt_kind);
            self.dirt_gate = 1.0;
        }
        let drive = c.get(DRIVE);
        let t = (drive * 10.0).clamp(0.0, 9.999);
        let row = &makeup()[self.kind];
        let db = row[t as usize] + (row[t as usize + 1] - row[t as usize]) * t.fract();
        let target = [drive_gain(drive), 10f32.powf(-db / 20.0)];
        let old = self.drive;
        let k = glide(12.0);
        for (d, t) in self.drive.iter_mut().zip(target) {
            *d += (t - *d) * k;
        }
        let from = if first { self.drive } else { old };
        let mut push = Ramp::new(from[0], self.drive[0], n);
        let mut give = Ramp::new(from[1], self.drive[1], n);

        let (bits, rate) = converter(c.get(BITS), c.get(BITS_STYLE));
        let smooth = c.on(SMOOTH) as u8 as f32;
        self.smooth += (smooth - self.smooth) * glide(12.0);
        let age = c.get(AGE);
        let (hp, lp) = band(age);
        if first || c.any_changed(&[BITS, BITS_STYLE, AGE, TONE]) {
            for ch in &mut self.ch {
                ch.crush.set(bits, rate, false);
                ch.steps.set(SvfMode::Lowpass, (rate * 0.42).min(0.45 * sr), 0.6, 0.0);
                ch.age[0].set(SvfMode::Highpass, hp, 0.7, 0.0);
                ch.age[1].set(SvfMode::Lowpass, lp.min(0.45 * sr), 0.7 + 0.5 * age, 0.0);
                ch.age[2].set(SvfMode::Peak, 1100.0, 0.7, 5.0 * age);
                ch.tilt.set(800.0, 9.0 * c.get(TONE));
            }
        }
        if first || c.changed(SECONDS) {
            self.space.set(c.get(SECONDS), sr);
        }

        // Pitch.
        let (kind, hz) = (c.choice(WOBBLE_KIND), c.get(WOBBLE_RATE));
        let mut cents = depth(c.get(WOBBLE));
        let (leak, mut need) = reach(kind, cents, hz);
        if need > LIMIT_S * 0.95 {
            // The slowest, deepest slides would need more tape than there is.
            cents *= LIMIT_S * 0.95 / need;
            need = LIMIT_S * 0.95;
        }
        let need = (need * sr + 2.0).max((CENTRE_S * sr).floor());
        if first {
            self.centre = need;
        }
        let k_centre = 1.0 - (-1.0 / (0.25 * sr)).exp();
        let mut spread = c.ramp(SPREAD);

        // Wear.
        let flick = self.flicker.tick_lp(self.flick_rng.bipolar() * 9.0).clamp(-1.5, 1.0) * 1.6 * age;
        let drops = age * age * c.get(DROPOUTS) * 1.6;
        let dips: [(f32, f32); 2] = std::array::from_fn(|k| {
            let db = self.drop[k].tick(drops, sr / n as f32) + flick;
            (self.dip[k], 10f32.powf(db / 20.0))
        });
        self.dip = dips.map(|d| d.1);
        let mut dip = dips.map(|(a, b)| Ramp::new(a, b, n));
        let lift = 10f32.powf(4.0 * age * age / 20.0);
        let narrow = 0.75 * age;
        let mut narrow_r = Ramp::new(if first { narrow } else { self.narrow }, narrow, n);
        self.narrow = narrow;

        let mut noise = c.ramp(NOISE);
        let follow = c.get(FOLLOW);
        let (k_up, k_down) = (1.0 - (-1.0 / (0.004 * sr)).exp(), 1.0 - (-1.0 / (0.35 * sr)).exp());
        let want_dirt = c.choice(NOISE_KIND);
        let want_space = c.choice(SPACE_KIND);
        let (mut space, mut mix, mut out) = (c.ramp(SPACE), c.ramp(MIX), c.ramp_db(LEVEL));
        let (mut drive_r, mut bits_r, mut age_r) = (c.ramp(DRIVE), c.ramp(BITS), c.ramp(AGE));
        let (lat, os_lat) = (self.latency(), self.ch[0].os.latency());
        let mu = (1.0 + MU).ln();
        // The curves are off centre; without their resting value they are silent at rest.
        let rests: [f32; 3] = std::array::from_fn(|k| Cheap(k).f(OFFSET[k] as f64) as f32);
        let mut heard = 0.0f32;
        for i in 0..n {
            let x = [l[i], r[i]];
            if want != self.kind {
                self.kind_fade -= step;
                if self.kind_fade <= 0.0 {
                    self.kind = want;
                    self.kind_fade = 0.0;
                    self.ch.iter_mut().for_each(|c| {
                        c.curve.set_shape(Cheap(want));
                    });
                }
            } else {
                if first && i == 0 {
                    self.ch.iter_mut().for_each(|c| {
                        c.curve.set_shape(Cheap(want));
                        c.curve.tick(OFFSET[want]);
                    });
                }
                self.kind_fade = (self.kind_fade + step).min(1.0);
            }
            let kind_now = self.kind;
            let (pre, post) = (push.tick(), give.tick());
            let d_on = on(drive_r.tick()) * self.kind_fade;
            let b_on = on(bits_r.tick());
            let a_on = on(age_r.tick());
            let bias = OFFSET[kind_now];
            let rest = rests[kind_now];
            self.centre += (need - self.centre) * k_centre;
            let off = self.wobble.tick(kind, cents, hz, leak, spread.tick());
            let mut y = [0.0f32; 2];
            for (k, y) in y.iter_mut().enumerate() {
                let ch = &mut self.ch[k];
                ch.dry.push(x[k]);
                let curve = &mut ch.curve;
                let mut v = ch.dc.tick(ch.os.tick(x[k] * pre, |v| curve.tick(v + bias) - rest)) * post;
                if kind_now == 2 {
                    v = ch.cone[0].tick(v);
                    v = ch.cone[1].tick(v) * 1.25;
                }
                let plain = ch.dry.read(os_lat);
                v = plain + (v - plain) * d_on;
                // Squeeze, count, hold, unsqueeze.
                let s = (1.0 + MU * v.abs().min(4.0)).ln() / mu;
                let q = ch.crush.tick(s.copysign(v));
                let mut held = ((q.abs() * mu).exp() - 1.0).copysign(q) / MU;
                let soft = ch.steps.tick(held);
                held += (soft - held) * self.smooth;
                v += (held - v) * b_on;
                ch.line.push(v);
                *y = ch.line.read_cubic(self.centre + off[k]);
            }
            // The player's motor turns whether or not there is sound; the noise can be told to wait.
            if want_dirt != self.dirt_kind {
                self.dirt_gate -= step;
                if self.dirt_gate <= 0.0 {
                    self.dirt_kind = want_dirt;
                    self.dirt.reset(want_dirt);
                    self.dirt_gate = 0.0;
                }
            } else {
                self.dirt_gate = (self.dirt_gate + step).min(1.0);
            }
            let key = x[0].abs().max(x[1].abs());
            self.dirt_key += (key - self.dirt_key) * if key > self.dirt_key { k_up } else { k_down };
            let playing = smoothstep(((self.dirt_key - 0.0006) / 0.004).clamp(0.0, 1.0));
            let duck = 1.0 / (1.0 + (self.dirt_key * 14.0).powi(2));
            let g = if follow < 0.0 { 1.0 + (playing - 1.0) * -follow } else { 1.0 + (duck - 1.0) * follow };
            let a = noise.tick();
            let amp = on(a) * noise_gain(a) * g * self.dirt_gate;
            let d = self.dirt.tick(self.dirt_kind);
            let d = [d.0 * amp, d.1 * amp];
            // Noise lives on the medium, so it wears with it.
            let mid_pull = narrow_r.tick();
            let mut z = [y[0] + d[0], y[1] + d[1]];
            let m = 0.5 * (z[0] + z[1]);
            for (k, z) in z.iter_mut().enumerate() {
                *z += (m - *z) * mid_pull;
                let ch = &mut self.ch[k];
                let aged = ch.age.iter_mut().fold(*z, |v, f| f.tick(v));
                // Half of what the lost lows weighed comes back as level.
                *z += (aged * lift - *z) * a_on;
                *z *= dip[k].tick();
            }
            let s = space.tick();
            let (wl, wr) = self.space.tick(z[0], z[1], want_space, step);
            let send = 0.48 * s * s + 0.13 * s;
            let (dry_gain, o, m) = (1.0 - 0.45 * s * s, out.tick(), mix.tick());
            let wet = [wl * send, wr * send];
            for (k, x) in [&mut *l, &mut *r].into_iter().enumerate() {
                let ch = &mut self.ch[k];
                let y = ch.tilt.tick(z[k] * dry_gain + wet[k]);
                let d = ch.dry.read(lat);
                x[i] = (d + m * (y - d)) * o;
                heard = heard.max(x[i].abs());
            }
            self.peaks[0] = self.peaks[0].max(heard);
            self.peaks[1] = self.peaks[1].max(d[0].abs().max(d[1].abs()));
            self.peaks[2] = self.peaks[2].max(wet[0].abs().max(wet[1].abs()));
        }
        let dbfs = |v: f32| 20.0 * v.max(1e-5).log10();
        c.viz.set(0, self.wobble.cents[0]);
        c.viz.set(1, 20.0 * self.dip[0].min(self.dip[1]).max(1e-5).log10());
        c.viz.set(3, 1000.0 * (self.centre / sr - CENTRE_S).max(0.0));
        self.count += n;
        if self.count as f32 >= sr / 256.0 {
            self.count = 0;
            c.viz.push(0, self.peaks[0]);
            c.viz.push(1, self.wobble.cents[0]);
            c.viz.push(2, self.peaks[1]);
            c.viz.push(3, self.peaks[2]);
            c.viz.set(2, (c.viz.get(2) - 0.15).max(dbfs(self.peaks[1])));
            self.peaks = [0.0; 3];
        }
    }
}

/// Gain on a noise that sits near -20 dBFS RMS.
fn noise_gain(amount: f32) -> f32 {
    10f32.powf((-44.0 + 46.0 * amount) / 20.0)
}

fn hero(h: &mut Hero) {
    let r = h.rect;
    let c = r.center();
    const N: usize = 512;
    const TURNS: f32 = 3.0;
    let (outer, gap) = (98.0, 21.5);
    let read = |h: &Hero, k: usize| {
        let mut v = vec![0.0f32; N];
        h.sh.viz.history(k).latest(&mut v);
        v.reverse();
        v
    };
    let mut level = read(h, 0);
    let mut cents = read(h, 1);
    let dirt = read(h, 2);
    let wet = read(h, 3);
    if h.sh.viz.history(0).total() < 8 {
        // Silent since the window opened: a sample groove that shows what the knobs would do.
        let d = depth(h.p(WOBBLE));
        for k in 0..N {
            let t = k as f32 / 256.0;
            level[k] = 0.35 * (-(t * 2.0).fract() * 3.0).exp();
            cents[k] = d * (std::f32::consts::TAU * h.p(WOBBLE_RATE) * t).sin();
        }
    }
    let (field_lo, field_hi, ink) = (h.th.field_lo, h.th.field_hi, h.th.ink);
    h.ui.painter().circle_filled(c, outer + 6.0, field_lo);
    // The last two seconds of sound, as a groove. Now is at the top, on the rim; older sound trails
    // clockwise and inwards. Pitch error pushes the groove in and out.
    let spot = |k: usize| -> (Pos2, Vec2) {
        let turn = k as f32 / N as f32 * TURNS;
        let a = turn * std::f32::consts::TAU;
        let dir = vec2(a.sin(), -a.cos());
        let rad = outer - 12.0 - gap * turn + (cents[k] / 70.0).clamp(-1.0, 1.0) * 17.0;
        (c + dir * rad, dir)
    };
    let strip = |h: &mut Hero, half: &dyn Fn(usize) -> f32, colour| {
        let mut m = ct_ui::egui::Mesh::default();
        for k in 0..N {
            let (p, d) = spot(k);
            m.colored_vertex(p - d * half(k), colour);
            m.colored_vertex(p + d * half(k), colour);
            if k > 0 {
                let b = 2 * k as u32;
                m.add_triangle(b - 2, b - 1, b);
                m.add_triangle(b - 1, b, b + 1);
            }
        }
        h.ui.painter().add(ct_ui::egui::Shape::mesh(m));
    };
    let top = level.iter().fold(0.08f32, |a, v| a.max(*v));
    // Room sound lies around the groove as a pale halo.
    strip(h, &|k| if wet[k] > 1e-4 { (2.5 + 11.0 * (wet[k] / top * 1.6).sqrt()).min(10.0) } else { 0.0 }, field_hi);
    // Coarse conversion turns the groove into steps of the width it really holds.
    let bits = h.p(BITS);
    let hold = 1 + (bits * bits * 14.0) as usize;
    strip(h, &|k| 0.7 + 7.6 * (level[k / hold * hold] / top).min(1.0).powf(0.8), ink);
    // Dirt, where and as loud as it fell.
    let mut rng = Rng::new(9);
    for (k, v) in dirt.iter().enumerate() {
        let size = ((20.0 * v.max(1e-6).log10() + 66.0) / 40.0).clamp(0.0, 1.0);
        let (a, b, keep) = (rng.range(-13.0, 13.0), rng.bipolar(), rng.uniform());
        if size > 0.02 && keep < 0.75 {
            let (p, d) = spot(k);
            let q = p + d * a + vec2(-d.y, d.x) * b * 3.0;
            if (q - c).length() < outer + 5.0 {
                h.dot(q, 0.5 + 1.5 * size, 0.85);
            }
        }
    }
    let field = h.th.field;
    h.ui.painter().circle_filled(c, 11.0, field);
    h.dot(c, 2.5, 1.0);
    h.segment(c - vec2(0.0, outer + 6.0), c - vec2(0.0, outer + 1.0), 2.0, 1.0);

    for (k, t) in ["Last 2 seconds,", "newest on top"].into_iter().enumerate() {
        h.note(pos2(c.x + 88.0, r.bottom() - 14.0 + 14.0 * k as f32), Align2::LEFT_BOTTOM, t);
    }

    // What each knob means in real units.
    let (word, rate) = converter(bits, h.p(BITS_STYLE));
    let (lo, hi) = band(h.p(AGE));
    let khz = |f: f32| if f >= 1000.0 { format!("{:.1} kHz", f / 1000.0) } else { format!("{f:.0} Hz") };
    let off = |v: f32, s: String| if v < 0.005 { "off".to_string() } else { s };
    let kind = |h: &Hero, i: usize| h.sh.specs[i].format(h.p(i));
    let cards = [
        (NOISE, off(h.p(NOISE), format!("{:.0} dB", 20.0 * noise_gain(h.p(NOISE)).log10() - 20.0)), kind(h, NOISE_KIND)),
        (WOBBLE, off(h.p(WOBBLE), format!("{:.0} ct", depth(h.p(WOBBLE)))), kind(h, WOBBLE_KIND)),
        (DRIVE, off(h.p(DRIVE), format!("{:.0} dB", 32.0 * h.p(DRIVE))), kind(h, DRIVE_KIND)),
        (BITS, off(bits, format!("{word:.0} bit")), format!("at {}", khz(rate))),
        (SPACE, off(h.p(SPACE), h.sh.specs[SECONDS].format(h.p(SECONDS))), kind(h, SPACE_KIND)),
        (AGE, off(h.p(AGE), khz(hi)), format!("down to {}", khz(lo))),
    ];
    for (k, (i, value, note)) in cards.into_iter().enumerate() {
        let left = k < 3;
        let y = r.top() + (k % 3) as f32 * (r.height() - 58.0) / 2.0;
        let (x, a) = if left { (r.left(), Align2::LEFT_TOP) } else { (r.right(), Align2::RIGHT_TOP) };
        let name = h.sh.specs[i].name;
        h.title(pos2(x, y), a, name);
        h.number(pos2(x, y + 15.0), a, 22.0, value);
        h.note(pos2(x, y + 42.0), a, note);
    }
}

use ct_ui::Vec2;

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "keepsake",
        name: "Keepsake",
        kind: Kind::Effect,
        family: Family::Colour,
        tagline: "Lo-fi on one screen: noise, wobble, drive, bits, room, age",
        guide: "Use Keepsake to make clean sounds feel found: old records, worn tapes, toy samplers. Each of the first six knobs is one imperfection and is fully off at the left. Start from the defaults on keys, guitars or a whole loop, then lower whatever distracts. Noise around 20 to 30 % sits behind the music; by default it stops when you stop. Keep Wobble under 35 % if other instruments must stay in tune. Bits above 50 % rings. Age narrows the sound to a small speaker, so use less on bass. Drive holds loudness. If the result is too much, pull Mix to 70 % instead of every knob.",
        params: PARAMS,
        presets: &[
            Preset { name: "Dusty loop", desc: "Classic lo-fi beat treatment for keys, samples and drums", values: &[("noise", 0.32), ("wobble", 0.36), ("drive", 0.4), ("bits", 0.3), ("space", 0.12), ("age", 0.42), ("tone", -0.1)] },
            Preset { name: "Just a memory", desc: "Barely there: a little movement and warmth for clean instruments", values: &[("noise", 0.12), ("wobble", 0.2), ("drive", 0.18), ("bits", 0.0), ("space", 0.12), ("age", 0.12)] },
            Preset { name: "Bedroom cassette", desc: "Hissing, drifting tape for guitars, keys and vocals", values: &[("noise", 0.35), ("noise_kind", 1.0), ("wobble", 0.42), ("wobble_kind", 1.0), ("wobble_rate", 1.4), ("drive", 0.45), ("drive_kind", 1.0), ("bits", 0.0), ("space", 0.2), ("age", 0.5)] },
            Preset { name: "Toy sampler", desc: "Crunchy low-bit drums and stabs with hard edges", values: &[("noise", 0.0), ("wobble", 0.0), ("drive", 0.35), ("bits", 0.62), ("smooth", 0.0), ("space", 0.0), ("age", 0.1)] },
            Preset { name: "Radio under the pillow", desc: "Small torn speaker and drifting static, for vocals and breakdowns", values: &[("noise", 0.45), ("noise_kind", 4.0), ("follow", 0.6), ("wobble", 0.2), ("drive", 0.55), ("drive_kind", 2.0), ("bits", 0.25), ("space", 0.1), ("age", 0.8), ("dropouts", 0.6)] },
            Preset { name: "Rain on the window", desc: "Dark pads and piano with weather behind them", values: &[("noise", 0.45), ("noise_kind", 3.0), ("follow", 0.0), ("wobble", 0.32), ("wobble_kind", 1.0), ("drive", 0.15), ("bits", 0.0), ("space", 0.5), ("space_kind", 1.0), ("seconds", 2.6), ("age", 0.3), ("tone", -0.35)] },
            Preset { name: "Melting postcard", desc: "Extreme pitch slides and spring echo for transitions and textures", values: &[("noise", 0.3), ("wobble", 0.85), ("wobble_kind", 3.0), ("wobble_rate", 1.6), ("spread", 0.7), ("drive", 0.4), ("bits", 0.35), ("bits_style", 0.7), ("space", 0.6), ("space_kind", 2.0), ("seconds", 2.4), ("age", 0.55)] },
            Preset { name: "Warehouse intercom", desc: "Buzzing, crushed and hollow, for shouts and percussion", values: &[("noise", 0.4), ("noise_kind", 2.0), ("wobble", 0.0), ("drive", 0.8), ("drive_kind", 2.0), ("bits", 0.45), ("space", 0.45), ("seconds", 0.7), ("age", 0.7), ("dropouts", 0.1)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch_error", unit: "ct", desc: "How far out of tune the sound is at this moment." },
            MeterSpec { slot: 1, id: "level_loss", unit: "dB", desc: "Level taken by flicker and drop-outs right now." },
            MeterSpec { slot: 2, id: "noise_peak", unit: "dBFS", desc: "Recent peak level of the noise. Around -50 sits behind music, above -30 competes with it." },
            MeterSpec { slot: 3, id: "lag_ms", unit: "ms", desc: "How far deep Wobble makes the sound run behind the reported latency." },
        ],
        sidechain: false,
        new: || Box::new(Keepsake::new()),
    },
    hero,
    hero_params: &[],
};
