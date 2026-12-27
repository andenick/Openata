use crate::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::osc::{Osc, Wave};
use ct_dsp::pitch::Yin;
use ct_dsp::util::{OnePoleSmoother, Rng, mix_equal_power, semitones_to_ratio, smoothstep, time_coef};

pub const MOST: usize = 40;
/// Centres of the lowest and highest band.
pub const LO: f32 = 70.0;
pub const HI: f32 = 13_000.0;
/// Band gains are worked out once in this many samples and ramped in between.
const STEP: usize = 8;
const FLOOR: f32 = -120.0;
/// A weak part of the carrier is lifted by this much at most, so its hiss stays hiss.
const LIFT: f32 = 36.0;

pub fn centre(band: f32, bands: usize) -> f32 {
    LO * (HI / LO).powf(band / (bands - 1) as f32)
}

/// One band: two band-passes in a row, so 12 dB per octave on either side far away and much
/// steeper near by. Neighbours are added with opposite signs, which makes the sum flat.
struct Band {
    a: Svf,
    b: Svf,
    q: f32,
}
impl Band {
    fn new() -> Self {
        Self { a: Svf::new(), b: Svf::new(), q: 1.0 }
    }
    fn set(&mut self, k: usize, bands: usize) {
        let hz = centre(k as f32, bands);
        let half = (HI / LO).powf(0.5 / (bands - 1) as f32);
        self.q = OVERLAP / (half - 1.0 / half);
        self.a.set(SvfMode::Bandpass, hz, self.q, 0.0);
        self.b.set(SvfMode::Bandpass, hz, self.q, 0.0);
    }
    fn reset(&mut self) {
        self.a.reset();
        self.b.reset();
    }
    /// The band, and its momentary squared amplitude: from the band and its copy a quarter period
    /// later. That has far less ripple than a rectifier, so fast settings do not buzz.
    #[inline]
    fn tick(&mut self, x: f32) -> (f32, f32) {
        let o = self.b.tick_multi(self.a.tick(x));
        let late = 0.5 * (o.lp - o.hp) / self.q;
        (o.bp, o.bp * o.bp + late * late)
    }
}
/// Width of a band against the distance to the next: chosen for the flattest sum.
const OVERLAP: f32 = 0.6;

/// Levels of one signal in every band.
struct Follower {
    now: [f32; MOST],
    level: [f32; MOST],
}
impl Follower {
    fn new() -> Self {
        Self { now: [0.0; MOST], level: [0.0; MOST] }
    }
    /// Takes the mean over the last STEP samples into the envelope.
    fn settle(&mut self, n: usize, attack: &[f32; MOST], release: &[f32; MOST]) {
        for k in 0..n {
            let x = (self.now[k] / STEP as f32).sqrt();
            self.now[k] = 0.0;
            let c = if x > self.level[k] { attack[k] } else { release[k] };
            self.level[k] += c * (x - self.level[k]);
            if self.level[k] < 1e-9 {
                self.level[k] = 0.0;
            }
        }
    }
}

struct Synth {
    osc: [[Osc; 2]; 4],
    on: [OnePoleSmoother; 4],
    yin: Yin,
    heard: f32,
    glide: f32,
}

pub struct Graft {
    sr: f32,
    n: usize,
    voice: Follower,
    tune: Follower,
    /// Filters for the voice, and for left and right of the tune.
    bank: Vec<[Band; 3]>,
    gain: [f32; MOST],
    slope: [f32; MOST],
    synth: Synth,
    rng: Rng,
    sharp: f32,
    count: usize,
    held: [f32; MOST],
    frozen: bool,
    /// The sidechain has carried sound at some point.
    fed: bool,
    /// Slow mean powers of voice, tune and raw result, and the gain that follows from them.
    energy: [f32; 3],
    /// Mean power of every voice band, of its envelope, and the correction between them: a fast
    /// attack with a slower release reads high, and more so where a band flutters.
    truth: [f32; MOST],
    read: [f32; MOST],
    fix: [f32; MOST],
    awake: f32,
    trim: f32,
    level: f32,
    sources: [OnePoleSmoother; 4],
    first: bool,
    /// Formant shift in bands, Morph and Contrast, eased so that loading a preset does not click.
    ease: [f32; 3],
}

fn db(x: f32) -> f32 {
    (20.0 * x.max(1e-6).log10()).max(FLOOR)
}

impl Graft {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            n: 0,
            voice: Follower::new(),
            tune: Follower::new(),
            bank: (0..MOST).map(|_| std::array::from_fn(|_| Band::new())).collect(),
            gain: [0.0; MOST],
            slope: [0.0; MOST],
            synth: Synth {
                osc: std::array::from_fn(|_| std::array::from_fn(|_| Osc::new(Wave::Saw))),
                on: std::array::from_fn(|_| OnePoleSmoother::new(0.0)),
                yin: Yin::new(),
                heard: 45.0,
                glide: 45.0,
            },
            rng: Rng::new(0x6772_6166),
            sharp: 0.0,
            count: 0,
            held: [FLOOR; MOST],
            frozen: false,
            fed: false,
            energy: [1e-9; 3],
            truth: [0.0; MOST],
            read: [0.0; MOST],
            fix: [1.0; MOST],
            awake: 0.0,
            trim: 0.6,
            level: 0.6,
            sources: std::array::from_fn(|_| OnePoleSmoother::new(0.0)),
            first: true,
            ease: [0.0; 3],
        }
    }
    fn arrange(&mut self, n: usize) {
        self.n = n;
        (self.truth, self.read, self.fix) = ([0.0; MOST], [0.0; MOST], [1.0; MOST]);
        for k in 0..n {
            self.bank[k].iter_mut().for_each(|b| b.set(k, n));
        }
        for k in n..MOST {
            (self.gain[k], self.slope[k]) = (0.0, 0.0);
        }
    }
}

impl Processor for Graft {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for b in self.bank.iter_mut().flatten() {
            b.a.prepare(sr);
            b.b.prepare(sr);
        }
        self.synth.osc.iter_mut().flatten().for_each(|o| o.prepare(sr));
        self.synth.on.iter_mut().for_each(|s| s.prepare(sr, 20.0));
        self.synth.yin.prepare(sr, 70.0, 900.0);
        self.sources.iter_mut().for_each(|s| s.prepare(sr, 30.0));
        self.n = 0;
        self.reset();
    }
    fn reset(&mut self) {
        (self.voice, self.tune) = (Follower::new(), Follower::new());
        self.bank.iter_mut().flatten().for_each(Band::reset);
        (self.energy, self.awake, self.trim, self.level) = ([1e-9; 3], 0.0, 0.6, 0.6);
        (self.truth, self.read, self.fix) = ([0.0; MOST], [0.0; MOST], [1.0; MOST]);
        for (k, o) in self.synth.osc.iter_mut().flatten().enumerate() {
            o.reset();
            o.set_phase((k as f32 * 0.381_966).fract());
        }
        self.synth.on.iter_mut().for_each(|s| s.reset(0.0));
        self.synth.yin.reset();
        (self.synth.heard, self.synth.glide) = (45.0, 45.0);
        self.rng = Rng::new(0x6772_6166);
        (self.gain, self.slope, self.held) = ([0.0; MOST], [0.0; MOST], [FLOOR; MOST]);
        (self.sharp, self.count, self.frozen, self.fed, self.first) = (0.0, 0, false, false, true);
    }
    fn tail(&self) -> f32 {
        3.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let sr = self.sr;
        let n = c.int(BANDS).clamp(4, MOST as i32) as usize;
        if n != self.n {
            self.arrange(n);
        }
        if let Some((a, b)) = c.sidechain
            && !self.fed
        {
            self.fed = a.iter().chain(b).any(|x| x.abs() > 1e-4);
        }
        let side = c.sidechain.filter(|_| self.fed);
        let swap = c.choice(SWAP) == 1;
        // Without a sidechain the built-in synth takes its place, following the voice.
        let source = match c.choice(CARRIER) {
            0 if side.is_none() && !swap => 1,
            0 => 0,
            k => k,
        };
        let (chord, root) = (CHORD_NOTES[c.choice(CHORD)], c.get(ROOT) + 12.0 * (c.get(OCTAVE) + 1.0));
        let detune = 18.0 * c.get(DETUNE);
        let (attack, release) = {
            let step = sr / STEP as f32;
            // No faster than the band itself can follow.
            let slow = |k: usize| 250.0 / centre(k as f32, n);
            (std::array::from_fn(|k| time_coef(c.get(ATTACK).max(slow(k)), step) as f32), std::array::from_fn(|k| time_coef(c.get(RELEASE).max(2.0 * slow(k)), step) as f32))
        };
        let steady: [f32; MOST] = std::array::from_fn(|k| time_coef(12.0f32.max(700.0 / centre(k as f32, n)), sr / STEP as f32) as f32);
        let quick: [f32; MOST] = std::array::from_fn(|k| time_coef(1.5f32.max(250.0 / centre(k as f32, n)), sr / STEP as f32) as f32);
        let shift = c.get(FORMANT) / 12.0 * (n - 1) as f32 / (HI / LO).log2();
        let noise = c.get(NOISE);
        let aim = [shift, c.get(MORPH), c.get(CONTRAST)];
        if self.first {
            self.ease = aim;
        }
        let easing = time_coef(15.0, sr / STEP as f32) as f32;
        let freeze = c.on(FREEZE);
        let mut mix = c.ramp(MIX);
        let slow = 1.0 / (0.8 * sr);

        for i in 0..c.n {
            let input = [l[i], r[i]];
            let (sl, sr_) = side.map_or((0.0, 0.0), |s| (s.0[i], s.1[i]));
            let mono = 0.5 * (input[0] + input[1]);
            // With nothing plugged in, a swapped plugin listens to itself instead of going silent.
            let voice = if swap && side.is_some() { 0.5 * (sl + sr_) } else { mono };

            // The tune: sidechain (or the input when swapped), synth, noise, or the voice itself.
            let mut tune = [0.0f32; 2];
            for (k, s) in self.sources.iter_mut().enumerate() {
                let to = (k == match source { 0 => 0, 1 | 2 => 1, 3 => 2, _ => 3 }) as u8 as f32;
                if self.first {
                    s.reset(to);
                }
                let g = s.tick(to);
                if g < 1e-5 {
                    continue;
                }
                let x = match k {
                    0 if swap => input,
                    0 => [sl, sr_],
                    1 => {
                        let Synth { osc, on, glide, .. } = &mut self.synth;
                        let mut y = [0.0f32; 2];
                        for (j, (pair, on)) in osc.iter_mut().zip(on).enumerate() {
                            let g = on.tick(if j < chord.len() { 0.14 } else { 0.0 });
                            if g > 1e-5 {
                                if self.count == 0 {
                                    let note = *glide + chord.get(j).copied().unwrap_or(0) as f32;
                                    let hz = 440.0 * semitones_to_ratio(note - 69.0);
                                    pair[0].set_freq(hz * semitones_to_ratio(-0.01 * detune));
                                    pair[1].set_freq(hz * semitones_to_ratio(0.01 * detune));
                                }
                                let (a, b) = (g * pair[0].tick(), g * pair[1].tick());
                                let cross = 0.35;
                                y[0] += a + cross * b;
                                y[1] += b + cross * a;
                            }
                        }
                        y
                    }
                    2 => [0.2 * self.rng.bipolar(), 0.2 * self.rng.bipolar()],
                    _ => [voice, voice],
                };
                tune[0] += g * x[0];
                tune[1] += g * x[1];
            }
            self.first = false;
            // Hisses of the voice need hiss in the tune to be heard.
            let hiss = noise * self.sharp;
            if hiss > 1e-4 {
                let h = [0.35 * self.rng.bipolar(), 0.35 * self.rng.bipolar()];
                tune = [tune[0] + hiss * (h[0] - tune[0]), tune[1] + hiss * (h[1] - tune[1])];
            }

            if self.synth.yin.push(voice)
                && let Some(p) = self.synth.yin.estimate()
                && p.clarity > 0.82
            {
                // Whole semitones: a robot, not a second singer.
                let note = ct_dsp::util::hz_to_midi(p.hz);
                if (note - self.synth.heard).abs() > 0.65 {
                    self.synth.heard = note.round();
                }
            }

            let mut wet = [0.0f32; 2];
            for (k, [v, a, b]) in self.bank[..n].iter_mut().enumerate() {
                self.gain[k] += self.slope[k];
                let g = if k % 2 == 0 { self.gain[k] } else { -self.gain[k] };
                let ((_, pv), (ya, pa), (yb, pb)) = (v.tick(voice), a.tick(tune[0]), b.tick(tune[1]));
                self.voice.now[k] += pv;
                self.tune.now[k] += 0.5 * (pa + pb);
                wet[0] += g * ya;
                wet[1] += g * yb;
            }
            // Keep the result as loud as what it is made of. Pauses do not count, so tails can ring.
            if !freeze && voice.abs() > 0.0 {
                let e = &mut self.energy;
                let now = [voice * voice, 0.5 * (tune[0] * tune[0] + tune[1] * tune[1]), 0.5 * (wet[0] * wet[0] + wet[1] * wet[1])];
                self.awake += ((now[0] > 1e-7) as u8 as f32 - self.awake) * 0.0005;
                for (e, x) in e.iter_mut().zip(now) {
                    *e += slow * self.awake * (x - *e);
                }
            }
            self.level += (self.trim - self.level) * 0.0005;
            let (gd, gw) = mix_equal_power(mix.tick());
            l[i] = gd * input[0] + gw * self.level * wet[0];
            r[i] = gd * input[1] + gw * self.level * wet[1];

            self.count += 1;
            if self.count < STEP {
                continue;
            }
            self.count = 0;
            for (e, a) in self.ease.iter_mut().zip(aim) {
                *e += easing * (a - *e);
            }
            let [shift, morph, contrast] = self.ease;
            let voice_now: [f32; MOST] = std::array::from_fn(|k| self.voice.now[k] / STEP as f32);
            self.voice.settle(n, &attack, &release);
            if !freeze {
                let c = STEP as f32 * slow * self.awake;
                for k in 0..n {
                    self.truth[k] += c * (voice_now[k] - self.truth[k]);
                    self.read[k] += c * (self.voice.level[k].powi(2) - self.read[k]);
                    self.fix[k] = ((self.truth[k] + 1e-9) / (self.read[k] + 1e-9)).sqrt().clamp(0.2, 1.5);
                }
            }
            self.tune.settle(n, &quick, &steady);
            let [v, t, y] = self.energy;
            self.trim = if y > 1e-8 { ((v.max(1e-9) / t.max(1e-9)).powf(morph) * t.max(1e-9) / y).sqrt().clamp(0.1, 2.0) } else { self.trim };
            let to = if source == 2 { root } else { self.synth.heard };
            self.synth.glide += (to - self.synth.glide) * 0.02;

            // What the voice looks like, moved by Formant.
            let mut shape = [FLOOR; MOST];
            let (mut high, mut all) = (0.0, 1e-12);
            for k in 0..n {
                let v = self.voice.level[k];
                all += v * v;
                if centre(k as f32, n) > 3500.0 {
                    high += v * v;
                }
                let at = k as f32 - shift;
                let j = at.floor();
                let get = |j: f32| if j < 0.0 || j > (n - 1) as f32 { 0.0 } else { self.voice.level[j as usize] * self.fix[j as usize] };
                let (a, b) = (get(j), get(j + 1.0));
                // Between bands go by level, not dB, so an edge does not eat its neighbour.
                let t = at - j;
                shape[k] = db((1.0 - t) * a + t * b);
            }
            let sharp = if all > 1e-9 { smoothstep((high / all - 0.2) / 0.4) } else { 0.0 };
            self.sharp += (sharp - self.sharp) * 0.06;
            if freeze {
                if !self.frozen {
                    self.held = shape;
                }
                shape = self.held;
            }
            self.frozen = freeze;
            if contrast > 1e-4 {
                // Push every band away from the average of its surroundings, about an octave each way.
                let reach = ((n as f32 / 7.0) as usize).max(1);
                let flat = shape;
                for k in 0..n {
                    let near = &flat[k.saturating_sub(reach)..(k + reach + 1).min(n)];
                    let mean = near.iter().sum::<f32>() / near.len() as f32;
                    shape[k] = flat[k] + contrast * 1.5 * (flat[k] - mean).clamp(-24.0, 8.0);
                }
            }
            for k in 0..n {
                let own = db(self.tune.level[k]);
                // Below -95 dB there is no voice, only its last traces: close quickly.
                let want = shape[k] - 8.0 * (-95.0 - shape[k]).max(0.0);
                let lift = (morph * (want - own)).min(LIFT);
                let to = if own <= FLOOR + 1.0 && morph > 1e-4 { 0.0 } else { 10f32.powf(lift / 20.0) };
                self.slope[k] = (to - self.gain[k]) / STEP as f32;
                c.viz.set_curve(0, k, if freeze { self.held[k] } else { db(self.voice.level[k] * self.fix[k]) });
                c.viz.set_curve(1, k, own);
                c.viz.set_curve(2, k, own + lift);
            }
        }
        c.viz.set(0, self.synth.heard);
        c.viz.set(1, source as f32);
        c.viz.set(2, self.sharp);
        c.viz.set(3, self.fed as u8 as f32);
        c.viz.set(4, n as f32);
    }
}
