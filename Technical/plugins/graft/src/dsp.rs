use crate::*;
use ct_dsp::dynamics::{Detector, EnvelopeFollower};
use ct_dsp::osc::{Osc, Wave};
use ct_dsp::pitch::Yin;
use ct_dsp::util::{OnePoleSmoother, Rng, fast_db_to_lin, fast_power_db, mix_equal_power, semitones_to_ratio, smoothstep, time_coef};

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

/// One number for every band. All loops over bands run on whole groups of LANES, so that the
/// compiler can work out several bands at once; what lies past the last band stays at zero.
type Row = [f32; MOST];
const LANES: usize = 8;

/// The filters of all bands for the voice mid, carrier left and right and optional voice side.
/// A band is two band-passes in a row, so 12 dB per
/// octave on either side far away and much steeper near by. Neighbours are added with opposite
/// signs, which makes the sum flat. State-variable filters as in `ct_dsp::filter::Svf`.
struct Bank {
    k: Row,
    a1: Row,
    a2: Row,
    a3: Row,
    state: [[Row; 4]; 4],
}
impl Bank {
    fn new() -> Self {
        const Z: Row = [0.0; MOST];
        Self { k: Z, a1: Z, a2: Z, a3: Z, state: [[Z; 4]; 4] }
    }
    fn set(&mut self, bands: usize, sr: f32) {
        let half = (HI / LO).powf(0.5 / (bands - 1) as f32);
        let k = ((half - 1.0 / half) / OVERLAP) as f64;
        for i in 0..MOST {
            let hz = centre(i as f32, bands).min(0.49 * sr);
            let g = (std::f64::consts::PI * (hz / sr) as f64).tan();
            let a1 = 1.0 / (1.0 + g * (g + k));
            let on = if i < bands { 1.0 } else { 0.0 };
            [self.k[i], self.a1[i], self.a2[i], self.a3[i]] = [k, a1, g * a1, g * g * a1].map(|v| on * v as f32);
            if i >= bands {
                self.state.iter_mut().flatten().for_each(|v| v[i] = 0.0);
            }
        }
    }
    fn reset(&mut self) {
        self.state = [[[0.0; MOST]; 4]; 4];
    }
    /// Every band of signal `which`, and its momentary squared amplitude: from the band and its copy
    /// a quarter period later. That has far less ripple than a rectifier, so fast settings do not
    /// buzz.
    #[inline(always)]
    fn tick(&mut self, which: usize, lanes: usize, x: f32) -> (Row, Row) {
        let (mut out, mut power) = ([0.0; MOST], [0.0; MOST]);
        let (k, a1, a2, a3) = (&self.k[..lanes], &self.a1[..lanes], &self.a2[..lanes], &self.a3[..lanes]);
        let [s1, s2, s3, s4] = &mut self.state[which];
        let (s1, s2, s3, s4) = (&mut s1[..lanes], &mut s2[..lanes], &mut s3[..lanes], &mut s4[..lanes]);
        let (o, p) = (&mut out[..lanes], &mut power[..lanes]);
        for i in 0..lanes {
            let v3 = x - s2[i];
            let v1 = a1[i] * s1[i] + a2[i] * v3;
            let v2 = s2[i] + a2[i] * s1[i] + a3[i] * v3;
            s1[i] = 2.0 * v1 - s1[i];
            s2[i] = 2.0 * v2 - s2[i];
            let y = k[i] * v1;
            let v3 = y - s4[i];
            let v1 = a1[i] * s3[i] + a2[i] * v3;
            let v2 = s4[i] + a2[i] * s3[i] + a3[i] * v3;
            s3[i] = 2.0 * v1 - s3[i];
            s4[i] = 2.0 * v2 - s4[i];
            let band = k[i] * v1;
            let late = 0.5 * k[i] * (2.0 * v2 + band - y);
            o[i] = band;
            p[i] = band * band + late * late;
        }
        (out, power)
    }
}

/// What follows from the number of bands and the two times, worked out only when they change.
struct Times {
    set: (usize, f32, f32),
    mid: Row,
    attack: Row,
    release: Row,
    quick: Row,
    steady: Row,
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
    bank: Bank,
    times: Times,
    gain: [f32; MOST],
    slope: [f32; MOST],
    synth: Synth,
    rng: Rng,
    sharp: f32,
    count: usize,
    held: [f32; MOST],
    frozen: bool,
    /// Samples with a usable spectrum. Freeze can be armed before the first sound arrives.
    warm: usize,
    stereo: bool,
    peak: EnvelopeFollower,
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
    (2.0 * fast_power_db(x.max(1e-6))).max(FLOOR)
}

impl Graft {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            n: 0,
            voice: Follower::new(),
            tune: Follower::new(),
            bank: Bank::new(),
            times: Times { set: (0, 0.0, 0.0), mid: [0.0; MOST], attack: [0.0; MOST], release: [0.0; MOST], quick: [0.0; MOST], steady: [0.0; MOST] },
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
            warm: 0,
            stereo: false,
            peak: EnvelopeFollower::new(Detector::Peak),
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
        self.bank.set(n, self.sr);
        self.times.set = (0, 0.0, 0.0);
        for k in n..MOST {
            (self.gain[k], self.slope[k]) = (0.0, 0.0);
        }
    }
}

impl Processor for Graft {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.peak.prepare(sr);
        self.peak.set_times(0.0, 80.0);
        self.synth.osc.iter_mut().flatten().for_each(|o| o.prepare(sr));
        self.synth.on.iter_mut().for_each(|s| s.prepare(sr, 20.0));
        self.synth.yin.prepare(sr, 70.0, 900.0);
        self.sources.iter_mut().for_each(|s| s.prepare(sr, 30.0));
        self.n = 0;
        self.reset();
    }
    fn reset(&mut self) {
        self.peak.reset();
        self.warm = 0;
        self.stereo = false;
        (self.voice, self.tune) = (Follower::new(), Follower::new());
        self.bank.reset();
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
        let t = &mut self.times;
        if t.set != (n, c.get(ATTACK), c.get(RELEASE)) {
            t.set = (n, c.get(ATTACK), c.get(RELEASE));
            t.mid = std::array::from_fn(|k| centre(k as f32, n));
            // No faster than the band itself can follow.
            let row = |least: f32, periods: f32| std::array::from_fn(|k| time_coef(least.max(periods * 1000.0 / t.mid[k]), sr / STEP as f32) as f32);
            (t.attack, t.release) = (row(t.set.1, 0.25), row(t.set.2, 0.5));
            (t.quick, t.steady) = (row(1.5, 0.25), row(12.0, 0.7));
        }
        let shift = c.get(FORMANT) / 12.0 * (n - 1) as f32 / (HI / LO).log2();
        let noise = c.get(NOISE);
        let aim = [shift, c.get(MORPH), c.get(CONTRAST)];
        if self.first {
            self.ease = aim;
        }
        let easing = time_coef(15.0, sr / STEP as f32) as f32;
        let freeze = c.on(FREEZE);
        if !freeze {
            self.frozen = false;
        }
        let settle = (c.get(ATTACK).max(20.0) * 0.001 * sr) as usize;
        if self.stereo != (source == 4) {
            self.stereo = source == 4;
            self.bank.state[3] = [[0.0; MOST]; 4];
        }
        let mut mix = c.ramp(MIX);
        let slow = 1.0 / (0.8 * sr);
        let lanes = n.next_multiple_of(LANES);

        for i in 0..c.n {
            let input = [l[i], r[i]];
            let (sl, sr_) = side.map_or((0.0, 0.0), |s| (s.0[i], s.1[i]));
            // With nothing plugged in, a swapped plugin listens to itself instead of going silent.
            let pair = if swap && side.is_some() { [sl, sr_] } else { input };
            let voice = 0.5 * (pair[0] + pair[1]);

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
                    _ => pair,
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

            let (_, mut heard) = self.bank.tick(0, lanes, voice);
            let mut voice_power = voice * voice;
            if self.stereo {
                // A wide source can cancel in the mid. Follow the sum of mid and side powers,
                // while leaving the separate carrier channels in their original positions.
                let side = 0.5 * (pair[0] - pair[1]);
                let (_, side_power) = self.bank.tick(3, lanes, side);
                for k in 0..lanes {
                    heard[k] += side_power[k];
                }
                voice_power += side * side;
            }
            let ((mut left, a), (mut right, b)) = (self.bank.tick(1, lanes, tune[0]), self.bank.tick(2, lanes, tune[1]));
            for k in 0..MOST {
                self.gain[k] += self.slope[k];
                self.voice.now[k] += heard[k];
                self.tune.now[k] += 0.5 * (a[k] + b[k]);
                left[k] *= self.gain[k];
                right[k] *= self.gain[k];
            }
            // Every other band counts with the opposite sign.
            let sum = |y: &Row| y[..lanes].as_chunks::<2>().0.iter().map(|[a, b]| a - b).sum::<f32>();
            let wet = [sum(&left), sum(&right)];
            // Keep the result as loud as what it is made of. Pauses do not count, so tails can ring.
            if !self.frozen && voice_power > 0.0 {
                let e = &mut self.energy;
                let now = [voice_power, 0.5 * (tune[0] * tune[0] + tune[1] * tune[1]), 0.5 * (wet[0] * wet[0] + wet[1] * wet[1])];
                self.awake += ((now[0] > 1e-7) as u8 as f32 - self.awake) * 0.0005;
                for (e, x) in e.iter_mut().zip(now) {
                    *e += slow * self.awake * (x - *e);
                }
            }
            self.level += (self.trim - self.level) * 0.0005;
            let (gd, gw) = mix_equal_power(mix.tick());
            l[i] = gd * input[0] + gw * self.level * wet[0];
            r[i] = gd * input[1] + gw * self.level * wet[1];
            // Protect the sum as well as the wet path. One gain preserves the stereo image.
            let top = self.peak.tick(l[i].abs().max(r[i].abs()));
            if top > 0.98 && gw > 0.0 {
                let gain = 0.98 / top;
                l[i] *= gain;
                r[i] *= gain;
            }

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
            self.voice.settle(n, &self.times.attack, &self.times.release);
            if !self.frozen {
                let c = STEP as f32 * slow * self.awake;
                for k in 0..n {
                    self.truth[k] += c * (voice_now[k] - self.truth[k]);
                    self.read[k] += c * (self.voice.level[k].powi(2) - self.read[k]);
                    self.fix[k] = ((self.truth[k] + 1e-9) / (self.read[k] + 1e-9)).sqrt().clamp(0.2, 1.5);
                }
            }
            self.tune.settle(n, &self.times.quick, &self.times.steady);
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
                if self.times.mid[k] > 3500.0 {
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
            if !self.frozen {
                self.sharp += (sharp - self.sharp) * 0.06;
                self.warm = if shape[..n].iter().any(|v| *v > -90.0) { (self.warm + STEP).min(settle) } else { 0 };
                if freeze && self.warm >= settle {
                    self.held = shape;
                    self.frozen = true;
                }
            }
            if self.frozen {
                shape = self.held;
            }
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
                let to = if own <= FLOOR + 1.0 && morph > 1e-4 { 0.0 } else { fast_db_to_lin(lift) };
                self.slope[k] = (to - self.gain[k]) / STEP as f32;
                c.viz.set_curve(0, k, if self.frozen { self.held[k] } else { db(self.voice.level[k] * self.fix[k]) });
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
