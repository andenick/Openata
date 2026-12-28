//! Eight small engines behind the same four knobs. A voice holds the parts of all of them and
//! uses the ones of the engine it was started with. Everything here runs at twice the host rate.

use ct_dsp::filter::{FormantBank, Svf, SvfMode};
use ct_dsp::osc::{Osc, Wave};
use ct_dsp::physical::KarplusString;
use ct_dsp::synth::Adsr;
use ct_dsp::util::{Rng, sin_turns};

pub struct Info {
    pub name: &'static str,
    /// What Shape and Motion do in this engine.
    pub shape: &'static str,
    pub motion: &'static str,
    gain: f32,
}
const fn e(name: &'static str, shape: &'static str, motion: &'static str, gain: f32) -> Info {
    Info { name, shape, motion, gain }
}
pub static ENGINES: [Info; 8] = [
    e("Squelch", "bite", "how far each note opens", 0.62),
    e("Swarm", "detune", "filter sways with the song", 0.74),
    e("Twang", "where it is plucked", "vibrato", 1.5),
    e("Chip", "pulse width", "width wobbles", 0.36),
    e("Bell", "metal", "shimmer", 0.6),
    e("Voice", "vowel", "vowels change with the song", 2.9),
    e("Fold", "folds", "folds open on every note", 0.7),
    e("Kit", "punch", "noise", 0.8),
];
/// Position of Kit in the list: its drawings mean drums.
pub const KIT: usize = 7;
pub const NAMES: &[&str] = &["Squelch", "Swarm", "Twang", "Chip", "Bell", "Voice", "Fold", "Kit"];

/// What the knobs, the finger and the step say, once per chunk.
#[derive(Clone, Copy, Default)]
pub struct Dials {
    pub tone: f32,
    pub shape: f32,
    pub motion: f32,
    pub tail: f32,
    /// -1..=1, a slow wave locked to the song.
    pub sway: f32,
}

/// One drum: tone pitch, sweep in semitones and ms, decay in ms, level; noise centre, Q, decay
/// in ms, level; number of claps.
struct Drum(f32, f32, f32, f32, f32, f32, f32, f32, f32, u8);
/// By note name, from C up.
const DRUMS: [Drum; 12] = [
    Drum(50.0, 38.0, 45.0, 330.0, 1.0, 3000.0, 0.7, 4.0, 0.25, 1),
    Drum(480.0, 5.0, 8.0, 45.0, 0.7, 2500.0, 2.0, 25.0, 0.5, 1),
    Drum(185.0, 9.0, 18.0, 110.0, 0.7, 3200.0, 0.6, 170.0, 0.75, 1),
    Drum(230.0, 12.0, 14.0, 80.0, 0.6, 5200.0, 0.7, 110.0, 0.7, 1),
    Drum(0.0, 0.0, 1.0, 1.0, 0.0, 1500.0, 1.4, 150.0, 1.5, 3),
    Drum(0.0, 0.0, 1.0, 1.0, 0.0, 9000.0, 0.9, 45.0, 0.6, 1),
    Drum(0.0, 0.0, 1.0, 1.0, 0.0, 6500.0, 1.6, 90.0, 0.7, 2),
    Drum(0.0, 0.0, 1.0, 1.0, 0.0, 8500.0, 0.8, 380.0, 0.55, 1),
    Drum(620.0, 0.0, 1.0, 210.0, 0.45, 2600.0, 5.0, 60.0, 0.2, 1),
    Drum(92.0, 14.0, 60.0, 300.0, 0.95, 800.0, 0.8, 20.0, 0.2, 1),
    Drum(150.0, 14.0, 50.0, 230.0, 0.9, 1200.0, 0.8, 20.0, 0.2, 1),
    Drum(320.0, 34.0, 130.0, 260.0, 0.7, 4000.0, 1.0, 10.0, 0.1, 1),
];

pub struct Voice {
    rate: f32,
    pub engine: usize,
    note: f32,
    pub vel: f32,
    osc: [Osc; 3],
    phase: [f32; 2],
    string: KarplusString,
    low: [Svf; 2],
    mouth: FormantBank,
    pub amp: Adsr,
    /// Falls from 1 after each start.
    dip: f32,
    dip_by: f32,
    /// Second, slower fall, and the drum's own clocks.
    ring: f32,
    ring_by: f32,
    hiss: f32,
    hiss_by: f32,
    claps: u8,
    clap_in: u32,
    rng: Rng,
    vib: f32,
    /// What the wave leans to one side.
    mean: f32,
    /// Semitones a pattern's key tunes the drums.
    tune: f32,
    /// What this voice added to the bus last, and what is left of a sound that was cut off.
    last: [f32; 2],
    stump: [f32; 2],
    /// Smoothed copies of what would step.
    cut: f32,
    body: f32,
    fresh: bool,
}

#[inline]
fn fall(ms: f32, rate: f32) -> f32 {
    (-6.9 * 1000.0 / (ms.max(0.5) * rate)).exp()
}
/// Exponential from `lo` at 0 to `hi` at 1.
#[inline]
fn between(lo: f32, hi: f32, t: f32) -> f32 {
    lo * (hi / lo).powf(t)
}

/// Mean of Squelch's wave over one cycle: the area under its window times 1 - cos(k p). Left in, it
/// would be an offset that every note switches on and off.
fn squelch_mean(whistle: f32, bite: f32) -> f32 {
    let (k, b) = (std::f32::consts::TAU * whistle, 0.6 * bite);
    let (sin, cos) = k.sin_cos();
    0.5 - b / 6.0 - ((1.0 + b) * (1.0 - cos) + 2.0 * b * (cos - sin / k)) / (k * k)
}
/// Fold is pushed off its middle by this many turns, for even harmonics.
const FOLD_OFF: f32 = 0.04;
/// Mean of Fold's wave. Its input is odd, so the two halves leave only a cosine.
fn fold_mean(fold: f32) -> f32 {
    static INPUT: std::sync::LazyLock<[f32; 32]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|j| {
            let t = (j as f32 + 0.5) / 32.0;
            sin_turns(t) + 0.35 * sin_turns(0.5 * t)
        })
    });
    sin_turns(FOLD_OFF) * INPUT.iter().map(|s| sin_turns(0.25 * fold * s + 0.25)).sum::<f32>() / 32.0
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        // Its table is worked out here and not on the audio thread.
        fold_mean(0.0);
        Self {
            rate: 96_000.0,
            engine: 0,
            note: 60.0,
            vel: 0.0,
            osc: std::array::from_fn(|_| Osc::new(Wave::Saw)),
            phase: [0.0; 2],
            string: KarplusString::new(seed),
            low: [Svf::new(), Svf::new()],
            mouth: FormantBank::new(),
            amp: Adsr::new(),
            dip: 0.0,
            dip_by: 0.0,
            ring: 0.0,
            ring_by: 0.0,
            hiss: 0.0,
            hiss_by: 0.0,
            claps: 0,
            clap_in: 0,
            rng: Rng::new(seed ^ 0x5a7c),
            vib: 0.0,
            mean: 0.0,
            tune: 0.0,
            last: [0.0; 2],
            stump: [0.0; 2],
            cut: 0.0,
            body: 0.0,
            fresh: true,
        }
    }
    pub fn prepare(&mut self, rate: f32) {
        self.rate = rate;
        self.osc.iter_mut().for_each(|o| o.prepare(rate));
        self.string.prepare(rate, 25.0);
        self.low.iter_mut().for_each(|f| f.prepare(rate));
        self.mouth.prepare(rate);
        self.amp.prepare(rate);
    }
    pub fn reset(&mut self) {
        self.osc.iter_mut().for_each(Osc::reset);
        self.string.reset();
        self.low.iter_mut().for_each(Svf::reset);
        self.mouth.reset();
        self.amp.reset();
        self.vel = 0.0;
        (self.last, self.stump) = ([0.0; 2], [0.0; 2]);
    }
    pub fn is_silent(&self) -> bool {
        !self.amp.is_active()
    }
    fn drum(&self) -> &'static Drum {
        &DRUMS[(self.note as i32).rem_euclid(12) as usize]
    }
    pub fn start(&mut self, engine: usize, note: u8, vel: f32, d: &Dials, fresh: bool, tune: f32) {
        self.tune = tune;
        let fresh = fresh || engine != self.engine;
        if fresh {
            // Another engine takes over a sounding voice: let the old wave run out, or it clicks.
            let cut = if self.is_silent() { [0.0; 2] } else { self.last };
            self.reset();
            self.stump = cut;
            self.phase = [0.0; 2];
            for (k, o) in self.osc.iter_mut().enumerate() {
                o.set_wave(match (engine, k) {
                    (3, 0) => Wave::Square,
                    (3, _) => Wave::Triangle,
                    _ => Wave::Saw,
                });
                o.set_phase([0.0, 0.37, 0.71][k]);
            }
            self.vib = 0.0;
        }
        self.fresh = fresh;
        (self.engine, self.note, self.vel) = (engine, note as f32, vel);
        let r = self.rate;
        (self.dip, self.dip_by) = (1.0, fall(between(70.0, 1600.0, d.tail), r));
        match engine {
            2 => {
                self.string.set_freq(ct_dsp::util::midi_to_hz(self.note));
                self.string.pluck(0.3 + 0.7 * vel, 0.04 + 0.42 * d.shape, (0.15 + 0.85 * d.tone) * (0.4 + 0.6 * vel));
            }
            4 => (self.ring, self.ring_by) = (1.0, fall(between(250.0, 7000.0, d.tail), r)),
            7 => {
                let k = self.drum();
                let long = between(0.35, 2.8, d.tail);
                if self.ring < 0.02 {
                    self.phase = [0.0; 2];
                }
                (self.ring, self.ring_by) = (1.0, fall(k.3 * long, r));
                (self.hiss, self.hiss_by) = (1.0, fall(k.7 * long, r));
                (self.dip, self.dip_by) = (1.0, fall(k.2.max(1.0) * 1.6, r));
                (self.claps, self.clap_in) = (k.9 - 1, (0.011 * r) as u32);
                let hz = k.5 * between(0.5, 1.7, d.tone);
                let mode = if k.5 > 6000.0 { SvfMode::Highpass } else { SvfMode::Bandpass };
                self.low[0].set(mode, hz.min(0.2 * r), k.6, 0.0);
            }
            _ => {}
        }
        self.amp.trigger();
    }
    pub fn release(&mut self) {
        // Drums and bells ring as long as they like.
        if self.engine != 7 {
            self.amp.release();
        }
    }
    /// Sets the envelope for the engine. Cheap enough for every chunk.
    fn shape_level(&mut self, d: &Dials) {
        let decay = between(120.0, 4500.0, d.tail);
        let release = between(35.0, 1900.0, d.tail);
        match self.engine {
            2 | 4 => self.amp.set(0.2, 100.0, 1.0, release * 1.4),
            7 => self.amp.set(0.2, 9000.0, 0.0, 60.0),
            5 => self.amp.set(12.0, decay, 0.8, release),
            _ => self.amp.set(1.2, decay, 0.42, release),
        }
    }
    /// Adds `n` samples to the bus. `semis` is bend and vibrato on top of the note, `gain` glides
    /// from the first value to the second.
    pub fn render(&mut self, d: &Dials, semis: f32, gain: [f32; 2], l: &mut [f32], r: &mut [f32]) {
        if self.fresh {
            // The oscillators answer 16 samples late; let that pass before the note starts.
            let hz = ct_dsp::util::midi_to_hz(self.note);
            for o in &mut self.osc {
                o.set_freq(hz);
                (0..Osc::LATENCY).for_each(|_| {
                    o.tick();
                });
            }
        }
        self.shape_level(d);
        let (n, rate) = (l.len(), self.rate);
        let hard = self.vel;
        let vib = if matches!(self.engine, 2 | 5) { (if self.engine == 2 { 0.35 } else { 0.18 }) * d.motion * sin_turns(self.vib) } else { 0.0 };
        self.vib = (self.vib + 5.2 * n as f32 / rate).fract();
        let hz = ct_dsp::util::midi_to_hz(self.note + semis + vib).min(0.22 * rate);
        let inc = hz / rate;
        let info = &ENGINES[self.engine];
        let (g0, dg) = (gain[0] * info.gain, (gain[1] - gain[0]) * info.gain / n as f32);
        let level = 0.35 + 0.65 * hard;
        // Octaves the accent, the finger and Tone open the engine's filter.
        let bright = d.tone * 6.2 + 1.6 * hard;
        let glide = |x: &mut f32, to: f32, fresh: bool| {
            let from = if fresh { to } else { *x };
            *x = to;
            (from, (to - from) / n as f32)
        };
        let fresh = std::mem::take(&mut self.fresh);
        let before = [l[n - 1], r[n - 1]];
        let mut g = g0;
        match self.engine {
            // A cosine restarted every cycle under a falling window (resonant phase distortion): a
            // sweep that whistles, without a filter. It starts and ends at zero, so nothing jumps.
            0 => {
                self.low[0].set(SvfMode::Lowpass, 15_000.0, 0.6, 0.0);
                self.osc[0].set_freq(hz);
                let open = 0.6 + d.tone * 9.0;
                let (mut form, dform) = glide(&mut self.cut, open, fresh);
                let (mut bite, dbite) = glide(&mut self.body, d.shape, fresh);
                let sweep = 13.0 * d.motion * (0.3 + 0.7 * hard);
                let top = (0.21 / inc).max(1.0);
                let whistle = |form: f32, dip: f32| (1.0 + form + sweep * dip * dip).min(top);
                let mean = squelch_mean(whistle(open, self.dip * self.dip_by.powi(n as i32)), d.shape);
                let (mut mean, dmean) = glide(&mut self.mean, mean, fresh);
                for i in 0..n {
                    self.phase[0] += inc;
                    self.phase[0] -= (self.phase[0] >= 1.0) as u32 as f32;
                    self.dip *= self.dip_by;
                    form += dform;
                    bite += dbite;
                    g += dg;
                    let p = self.phase[0];
                    mean += dmean;
                    let window = (1.0 - p) * (1.0 - 0.6 * bite * p);
                    let x = window * (1.0 + sin_turns(p * whistle(form, self.dip) - 0.25)) - mean;
                    let x = 1.1 * x - 0.3 * sin_turns(p) + (0.1 + 0.55 * bite) * self.osc[0].tick();
                    let y = self.low[0].tick(x);
                    let a = self.amp.tick() * g * level;
                    l[i] += y * a;
                    r[i] += y * a;
                }
            }
            1 => {
                let ct = 0.02 + 0.42 * d.shape * d.shape;
                for (o, x) in self.osc.iter_mut().zip([0.0, -1.0, 1.0]) {
                    o.set_freq(hz * ct_dsp::util::semitones_to_ratio(ct * x));
                }
                let (mut cut, dcut) = glide(&mut self.cut, 7.1 + bright + 2.0 * d.motion * d.sway, fresh);
                for i in 0..n {
                    cut += dcut;
                    g += dg;
                    self.dip *= self.dip_by;
                    if i % 4 == 0 {
                        let f = (cut + 1.6 * self.dip).min(14.1).exp2();
                        self.low.iter_mut().for_each(|s| s.set(SvfMode::Lowpass, f, 1.1, 0.0));
                    }
                    let [a, b, c] = [self.osc[0].tick(), self.osc[1].tick(), self.osc[2].tick()];
                    let (x, y) = (self.low[0].tick(0.7 * a + b), self.low[1].tick(0.7 * a + c));
                    let e = self.amp.tick() * g * level * 0.6;
                    l[i] += x * e;
                    r[i] += y * e;
                }
            }
            2 => {
                self.string.set_freq(hz);
                self.string.set_decay(between(0.25, 9.0, d.tail), 0.25 + 0.75 * d.tone);
                for i in 0..n {
                    g += dg;
                    let y = self.string.tick(0.0);
                    let e = self.amp.tick() * g;
                    l[i] += y * e;
                    r[i] += y * e;
                }
            }
            3 => {
                let wobble = 0.3 * d.motion * sin_turns(self.vib * 0.5 + self.phase[1]);
                let pw = (0.5 - 0.42 * d.shape + wobble).clamp(0.05, 0.95);
                self.osc[0].set_pulse_width(pw);
                self.osc[0].set_freq(hz);
                self.osc[1].set_freq(hz * 0.5);
                if self.vib < 5.2 * n as f32 / rate {
                    self.phase[1] = (self.phase[1] + 0.5).fract();
                }
                let (mut cut, dcut) = glide(&mut self.cut, 8.6 + bright, fresh);
                for i in 0..n {
                    cut += dcut;
                    g += dg;
                    self.dip *= self.dip_by;
                    if i % 4 == 0 {
                        self.low[0].set(SvfMode::Lowpass, (cut + self.dip).min(14.1).exp2(), 0.8, 0.0);
                    }
                    let y = self.low[0].tick(self.osc[0].tick() + 0.5 * self.osc[1].tick());
                    let e = self.amp.tick() * g * level;
                    l[i] += y * e;
                    r[i] += y * e;
                }
            }
            4 => {
                const RATIOS: [f32; 7] = [1.0, 2.0, 3.0, 3.5, 5.19, 7.0, 11.0];
                let ratio = RATIOS[(d.shape * 6.99) as usize];
                // Higher notes get less modulation, as their sidebands would pass 20 kHz.
                let room = (0.2 / (inc * (ratio + 1.0))).min(1.0);
                let (mut index, di) = glide(&mut self.cut, (0.08 + 0.75 * d.tone * d.tone) * (0.35 + 0.65 * hard) * room, fresh);
                let shimmer = d.motion * sin_turns(self.vib * 0.5);
                let (pl, pr) = (1.0 + 0.5 * shimmer, 1.0 - 0.5 * shimmer);
                for i in 0..n {
                    g += dg;
                    index += di;
                    self.ring *= self.ring_by;
                    self.dip *= self.dip_by;
                    self.phase[0] = (self.phase[0] + inc).fract();
                    self.phase[1] = (self.phase[1] + inc * ratio * (1.0 + 0.002 * d.motion)).fract();
                    let m = sin_turns(self.phase[1]) * index * (0.25 + 0.75 * self.dip);
                    let y = sin_turns(self.phase[0] + m) + 0.18 * hard * self.dip * m;
                    let e = self.amp.tick() * g * level * self.ring;
                    l[i] += y * e * pl;
                    r[i] += y * e * pr;
                }
            }
            5 => {
                self.osc[0].set_freq(hz * 0.998);
                self.osc[1].set_freq(hz * 1.002);
                let vowel = (d.shape * 9.0 + 4.0 * d.motion * d.sway).clamp(0.0, 9.0);
                let (from, _) = glide(&mut self.cut, vowel, fresh);
                self.mouth.set(from + (vowel - from) * 0.5, 0.95 + 0.25 * d.tone, 0.9);
                let breath = 0.05 + 0.1 * d.tone;
                let soft = 1.0 - (-std::f32::consts::TAU * between(500.0, 9000.0, (d.tone * 0.8 + 0.2 * hard).min(1.0)) / rate).exp();
                for i in 0..n {
                    g += dg;
                    let x = 0.5 * (self.osc[0].tick() + self.osc[1].tick()) + breath * self.rng.bipolar();
                    self.body += (x - self.body) * soft;
                    let y = self.mouth.tick(self.body) + 0.07 * self.body;
                    let e = self.amp.tick() * g * level;
                    l[i] += y * e;
                    r[i] += y * e;
                }
            }
            6 => {
                // Folding multiplies harmonics, so high notes fold less.
                let most = (0.1 / inc).clamp(0.3, 9.0);
                let (mut fold, dfold) = glide(&mut self.cut, 0.25 + 3.2 * d.shape * (0.5 + 0.5 * hard), fresh);
                let sweep = 4.5 * d.motion * hard;
                let soft = 1.0 - (-std::f32::consts::TAU * between(400.0, 16_000.0, (d.tone + 0.2 * hard).min(1.0)) / rate).exp();
                let dip = self.dip * self.dip_by.powi(n as i32);
                let (mut mean, dmean) = glide(&mut self.mean, fold_mean((self.cut + sweep * dip * dip).min(most)), fresh);
                for i in 0..n {
                    g += dg;
                    fold += dfold;
                    self.dip *= self.dip_by;
                    self.phase[0] = (self.phase[0] + inc).fract();
                    self.phase[1] = (self.phase[1] + 0.5 * inc).fract();
                    let s = sin_turns(self.phase[0]) + 0.35 * sin_turns(self.phase[1]);
                    let x = sin_turns(0.25 * s * (fold + sweep * self.dip * self.dip).min(most) + FOLD_OFF);
                    mean += dmean;
                    self.body += (x - mean - self.body) * soft;
                    let e = self.amp.tick() * g * level;
                    l[i] += self.body * e;
                    r[i] += self.body * e;
                }
            }
            _ => {
                let k = self.drum();
                let octave = ((self.note / 12.0).floor() - 4.0).clamp(-1.0, 1.0) * 5.0;
                let base = k.0 * ct_dsp::util::semitones_to_ratio(semis + octave + self.tune) / rate;
                let punch = k.1 * (0.25 + 1.3 * d.shape) * (0.6 + 0.4 * hard);
                let noise = k.8 * (0.35 + 1.0 * d.motion) * (0.5 + 0.5 * hard);
                let bell = k.0 > 600.0;
                for i in 0..n {
                    g += dg;
                    self.ring *= self.ring_by;
                    self.hiss *= self.hiss_by;
                    self.dip *= self.dip_by;
                    if self.claps > 0 {
                        self.clap_in -= 1;
                        if self.clap_in == 0 {
                            self.claps -= 1;
                            self.clap_in = (0.011 * rate) as u32;
                            self.hiss = 1.0;
                        }
                    }
                    let mut x = 0.0;
                    if self.ring > 1e-4 && k.4 > 0.0 {
                        let f = base * (punch * self.dip * (1.0 / 12.0)).exp2();
                        self.phase[0] = (self.phase[0] + f).fract();
                        x = sin_turns(self.phase[0]);
                        if bell {
                            self.phase[1] = (self.phase[1] + f * 1.483).fract();
                            x = 0.6 * (x + sin_turns(self.phase[1])) + 0.3 * x * sin_turns(self.phase[1]);
                        } else {
                            // A little push makes the drum audible on small speakers.
                            x = x * (1.0 + 0.5 * d.tone) - 0.35 * d.tone * x * x * x;
                        }
                        x *= self.ring * k.4;
                    }
                    let y = self.low[0].tick(self.rng.bipolar()) * self.hiss * noise * if self.claps > 0 { 0.8 } else { 1.0 };
                    let e = self.amp.tick() * g * level;
                    l[i] += (x + y) * e;
                    r[i] += (x + y) * e;
                }
                if self.ring < 1e-4 && self.hiss < 1e-4 {
                    self.amp.reset();
                }
            }
        }
        if self.engine == 4 && self.ring < 1e-5 {
            self.amp.reset();
        }
        self.last = [l[n - 1] - before[0], r[n - 1] - before[1]];
        if self.stump != [0.0; 2] {
            let by = fall(8.0, rate);
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                self.stump = self.stump.map(|s| s * by);
                *l += self.stump[0];
                *r += self.stump[1];
            }
            if self.stump.iter().all(|s| s.abs() < 1e-6) {
                self.stump = [0.0; 2];
            }
        }
    }
}
