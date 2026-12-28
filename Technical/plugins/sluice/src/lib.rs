//! Sluice: two filters with one cutoff, a morph between them, and movement from an envelope and an LFO.

pub mod filters;
mod hero;

use ct_core::*;
use ct_dsp::{
    delay::DelayLine,
    dynamics::{Detector, EnvelopeFollower},
    shape::{Adaa1, Oversampler, OversamplePhase, Tanh},
};
use ct_ui::Plugin;
use filters::{Cell, TYPES};

pub const SHAPES: &[&str] = &["Sine", "Triangle", "Ramp up", "Ramp down", "Square", "Steps", "Wander"];

params! {
    CUTOFF = P::hz("cutoff", "Cutoff", 30.0, 18_000.0, 700.0).desc("Where both filters work. The envelope and LFO move away from here.");
    RESO = P::pct("resonance", "Resonance", 0.4).desc("Emphasis at the cutoff. Past 95 % low, band and high-pass whistle on their own, in tune with the cutoff.");
    MORPH = P::pct("morph", "Morph", 0.3).desc("0 % is filter A, 100 % is filter B, between them you hear both at once.");
    DRIVE = P::db("drive", "Drive", 0.0, 36.0, 6.0).desc("Saturation before the filters. Adds harmonics for them to carve; the level stays about the same.");
    ENV = P::bipolar("envelope", "Envelope", 0.35).desc("How far the input's loudness opens the filter: 100 % is five octaves up, minus closes it.");
    RATE = P::hz("lfo_rate", "LFO rate", 0.02, 20.0, 0.5).desc("Speed of the LFO. With LFO sync on it snaps to the nearest note length.");
    DEPTH = P::pct("lfo_depth", "LFO depth", 0.15).desc("How far the LFO sweeps the cutoff: 100 % is three octaves each way.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Filtered against untouched sound. The two stay in time.");
    TYPE_A = P::choice("type_a", "Filter A", TYPES, 0).group("Filters").desc("Heard at Morph 0 %. Comb is a tuned resonator, Vowel speaks as the cutoff moves.");
    TYPE_B = P::choice("type_b", "Filter B", TYPES, 2).group("Filters").desc("Heard at Morph 100 %.");
    OFFSET = P::lin("offset", "B offset", -36.0, 36.0, 0.0).unit(Unit::Semi).group("Filters").desc("Tunes filter B above or below the cutoff. 12 to 24 semitones gives two separate peaks at Morph 50 %.");
    KEEP = P::pct("keep_bass", "Keep bass", 0.5).group("Filters").desc("How much of the low end stays when resonance rises. 0 % thins out like old ladders do.");
    ATTACK = P::ms("env_attack", "Attack", 0.5, 300.0, 4.0).group("Envelope").desc("How fast the filter opens when a sound starts.");
    RELEASE = P::ms("env_release", "Release", 10.0, 2000.0, 160.0).group("Envelope").desc("How fast it falls back. About 150 ms quacks, 600 ms swells.");
    FULL = P::db("env_full", "Full at", -40.0, 0.0, -9.0).group("Envelope").desc("Input level that opens the envelope completely. Lower it for quiet tracks; 30 dB under it the envelope is closed.");
    ENV_MORPH = P::bipolar("env_morph", "To morph", 0.0).group("Envelope").desc("How far loudness also moves Morph, so hard notes change the filter's shape.");
    KEY = P::choice("env_key", "Follows", &["Input", "Sidechain"], 0).group("Envelope").desc("What the envelope listens to. Route drums to the sidechain to make a pad speak in their rhythm.");
    SHAPE = P::choice("lfo_shape", "Shape", SHAPES, 0).group("LFO").desc("Steps jumps to a new random value each cycle, Wander glides between them. Both repeat with the song.");
    SYNC = P::toggle("lfo_sync", "LFO sync", true).group("LFO").desc("Locks the LFO to the song: the rate snaps to the nearest note length.");
    LFO_MORPH = P::bipolar("lfo_morph", "Depth on morph", 0.0).group("LFO").desc("How far the LFO also moves Morph, so the sound circles between the two filters.");
    STEREO = P::lin("lfo_stereo", "Stereo", 0.0, 180.0, 0.0).unit(Unit::Degrees).group("LFO").desc("Shifts the LFO between left and right. 90 degrees rolls, 180 opposes the two sides.");
    OUTPUT = P::db("output", "Output", -24.0, 12.0, 0.0).group("Output").desc("Level of the filtered sound, before Mix.");
}

pub const ENV_OCT: f32 = 5.0;
pub const LFO_OCT: f32 = 3.0;
const OVER: usize = 2;

/// Note length nearest to a rate, as an index into `sync::BEATS`.
pub fn nearest_division(hz: f32, bpm: f64) -> usize {
    division_in(hz, bpm, 4.)
}
fn division_in(hz: f32, bpm: f64, bar: f64) -> usize {
    let beats = (bpm / 60.0 / hz.max(1e-3) as f64).ln();
    let off = |i: usize| (sync::in_meter(i, bar).ln() - beats).abs();
    (0..sync::BEATS.len()).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(sync::D_1_BAR)
}

/// A repeatable random value for each cycle, so that a loop sounds the same every time round.
fn dice(cycle: f64) -> f32 {
    let mut x = (cycle as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 40) as f32 / (1u64 << 23) as f32 - 1.0
}
/// LFO value, -1 to 1, at a position counted in cycles.
pub fn lfo(shape: usize, turns: f64) -> f32 {
    let cycle = turns.floor();
    let p = (turns - cycle) as f32;
    match shape {
        0 => (std::f32::consts::TAU * p).sin(),
        1 => 1.0 - 4.0 * ((p + 0.75).fract() - 0.5).abs(),
        2 => 2.0 * p - 1.0,
        3 => 1.0 - 2.0 * p,
        4 => if p < 0.5 { 1.0 } else { -1.0 },
        5 => dice(cycle),
        _ => {
            let t = p * p * (3.0 - 2.0 * p);
            dice(cycle) + (dice(cycle + 1.0) - dice(cycle)) * t
        }
    }
}

struct Channel {
    over: Oversampler,
    drive: Adaa1<Tanh>,
    unit: [Cell; 2],
    awake: [bool; 2],
    dry: DelayLine,
    lfo: f32,
}

struct Sluice {
    sr: f32,
    ch: Vec<Channel>,
    env: EnvelopeFollower,
    /// Fades one filter out while its type changes.
    fade: [f32; 2],
    sign: [f32; 2],
    turns: f64,
    latency: usize,
    tick: u32,
}

impl Sluice {
    fn new() -> Self {
        let mut s =
            Self { sr: 48_000.0, ch: vec![], env: EnvelopeFollower::new(Detector::Peak), fade: [1.0; 2], sign: [1.0; 2], turns: 0.0, latency: 0, tick: 0 };
        s.prepare(48_000.0);
        s
    }
}

impl Processor for Sluice {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.env.prepare(sr);
        self.ch = (0..2)
            .map(|_| {
                let mut over = Oversampler::new();
                over.prepare(sr, OVER, OversamplePhase::Linear);
                self.latency = over.latency();
                let unit = Cell::new(sr * OVER as f32);
                Channel { over, drive: Adaa1::new(Tanh), unit: [unit.clone(), unit], awake: [false; 2], dry: DelayLine::with_capacity(self.latency + 4), lfo: 0.0 }
            })
            .collect();
        self.reset();
    }
    fn reset(&mut self) {
        for c in &mut self.ch {
            c.over.reset();
            c.drive.reset();
            c.unit.iter_mut().for_each(Cell::reset);
            c.dry.reset();
            c.lfo = 0.0;
        }
        self.env.reset();
        self.fade = [0.0; 2];
        self.sign = [f32::NAN; 2];
        self.turns = 0.0;
        self.tick = 0;
    }
    fn latency(&self) -> usize {
        self.latency
    }
    fn tail(&self) -> f32 {
        2.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let sr = self.sr;
        self.env.set_times(c.get(ATTACK), c.get(RELEASE));
        let (mut cut, mut res, mut morph, mut drive) = (c.ramp(CUTOFF), c.ramp(RESO), c.ramp(MORPH), c.ramp_db(DRIVE));
        let (mut env_amt, mut depth, mut mix, mut out) = (c.ramp(ENV), c.ramp(DEPTH), c.ramp(MIX), c.ramp_db(OUTPUT));
        let (mut em, mut lm) = (c.ramp(ENV_MORPH), c.ramp(LFO_MORPH));
        let offset = (c.get(OFFSET) / 12.0).exp2();
        let (keep, full, keyed) = (c.get(KEEP), c.get(FULL), c.choice(KEY) == 1);

        let shape = c.choice(SHAPE);
        let stereo = c.get(STEREO) as f64 / 360.0;
        let step = if c.on(SYNC) {
            let bar = c.transport.beats_per_bar;
            let beats = sync::in_meter(division_in(c.get(RATE), c.transport.bpm, bar), bar);
            self.turns = c.transport.beat / beats;
            c.transport.bpm / 60.0 / sr as f64 / beats
        } else {
            c.get(RATE) as f64 / sr as f64
        };
        // Takes the edge off squares, steps and jumps in the song: 2 ms.
        let soft = 1.0 - (-1.0 / (0.002 * sr)).exp();

        let want = [c.choice(TYPE_A), c.choice(TYPE_B)];
        for (k, want) in want.into_iter().enumerate() {
            if self.ch[0].unit[k].kind != want && self.fade[k] <= 0.0 {
                self.ch.iter_mut().for_each(|c| c.unit[k].set_kind(want));
            }
        }
        let fade_step = 1.0 / (0.004 * sr);
        let sign = filters::polarity(want[0], want[1]);
        if self.sign[0].is_nan() {
            self.sign = sign;
        }

        let (mut now, mut now_morph, mut now_env) = (0.0, 0.0, 0.0);
        for i in 0..c.n {
            let key = match (keyed, c.sidechain) {
                (false, _) => l[i].abs().max(r[i].abs()),
                (true, Some((a, b))) => a[i].abs().max(b[i].abs()),
                (true, None) => 0.0,
            };
            let level = 20.0 * self.env.tick(key).max(1e-6).log10();
            let env = ((level - full) / 30.0 + 1.0).clamp(0.0, 1.0);
            let (cut, res, morph, g) = (cut.tick(), res.tick(), morph.tick(), drive.tick());
            let (env_amt, depth, em, lm) = (env_amt.tick() * ENV_OCT, depth.tick() * LFO_OCT, em.tick(), lm.tick());
            // Holds noise-like material at -18 dBFS RMS to its level, whatever the drive.
            let level = (1.0 / (g * g) + 0.0156).sqrt() / 1.0078;
            for k in 0..2 {
                let open = self.ch[0].unit[k].kind == want[k];
                self.fade[k] = (self.fade[k] + if open { fade_step } else { -fade_step }).clamp(0.0, 1.0);
                self.sign[k] += (sign[k] - self.sign[k]).clamp(-fade_step, fade_step);
            }
            let (m, o) = (mix.tick(), out.tick());
            for (side, ch) in self.ch.iter_mut().enumerate() {
                let x = if side == 0 { &mut l[i] } else { &mut r[i] };
                ch.lfo += (lfo(shape, self.turns + stereo * side as f64) - ch.lfo) * soft;
                let hz = (cut * (env * env_amt + ch.lfo * depth).exp2()).clamp(20.0, 20_000.0);
                let t = (morph + env * em + ch.lfo * lm).clamp(0.0, 1.0);
                let [a, b] = &mut ch.unit;
                let w = [(1.0 - t) * self.fade[0], t * self.fade[1]];
                if w[0] > 0.0 {
                    a.set(hz, res, keep);
                }
                if w[1] > 0.0 {
                    b.set((hz * offset).clamp(20.0, 20_000.0), res, keep);
                }
                // A filter nobody hears rests, and wakes from silence as its share rises from zero.
                for ((u, w), awake) in ch.unit.iter_mut().zip(w).zip(&mut ch.awake) {
                    if w == 0.0 && *awake {
                        u.reset();
                    }
                    *awake = w > 0.0;
                }
                let [a, b] = &mut ch.unit;
                let (drive, sign) = (&mut ch.drive, self.sign);
                let wet = ch.over.tick(*x, |v| {
                    let v = drive.tick(g * v) * level;
                    let a = if w[0] > 0.0 { w[0] * sign[0] * a.tick(v) } else { 0.0 };
                    a + if w[1] > 0.0 { w[1] * sign[1] * b.tick(v) } else { 0.0 }
                });
                ch.dry.push(*x);
                let dry = ch.dry.read(self.latency);
                *x = dry + m * (wet * o - dry);
                if side == 0 {
                    (now, now_morph) = (hz, t);
                }
            }
            now_env = env;
            self.turns += step;
        }
        c.viz.set(0, now);
        c.viz.set(1, now_morph);
        c.viz.set(2, now_env);
        c.viz.set(3, self.ch[0].lfo);
        self.tick += c.n as u32;
        // About a second and a half of history for the trail.
        if self.tick as f32 > sr / 340.0 {
            self.tick = 0;
            c.viz.push(0, now);
            c.viz.push(1, now_morph);
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "sluice",
        name: "Sluice",
        kind: Kind::Effect,
        family: Family::Tone,
        tagline: "Two filters that morph, moved by envelope, LFO and drive",
        guide: "Use Sluice for auto-wah, sweeps, rhythmic filtering and warm darkening. Pick Filter A and Filter B, then set Cutoff and Resonance (30 to 60 % is musical). Give it one source of movement first: Envelope around +30 to +60 % follows playing, LFO depth 10 to 40 % moves by itself in time with the song. The env meter should swing between about 0.2 and 1 on loud notes; if it stays at 1 raise Full at, if it stays near 0 lower it. Morph is for performance: low-pass to high-pass thins a build, Env to morph makes hard notes change shape. Drive is level-matched, so set it by tone. For a still filter put Envelope and LFO depth at 0. Resonance above 95 % rings by itself.",
        params: PARAMS,
        presets: &[
            Preset { name: "Funk quack", desc: "Auto-wah on guitar, clavinet or bass: every note opens a band-pass", values: &[("cutoff", 320.0), ("resonance", 0.62), ("type_a", 2.0), ("type_b", 0.0), ("morph", 0.2), ("envelope", 0.55), ("env_attack", 3.0), ("env_release", 130.0), ("lfo_depth", 0.0), ("drive", 9.0)] },
            Preset { name: "Slow tide", desc: "Pads and chords open and close over four bars", values: &[("morph", 0.0), ("cutoff", 900.0), ("resonance", 0.3), ("envelope", 0.0), ("lfo_rate", 0.125), ("lfo_depth", 0.45), ("lfo_stereo", 60.0), ("drive", 3.0)] },
            Preset { name: "Build and thin", desc: "Performance filter: turn Morph from full to thin before a drop", values: &[("cutoff", 1200.0), ("resonance", 0.35), ("type_a", 0.0), ("type_b", 4.0), ("envelope", 0.0), ("lfo_depth", 0.0), ("morph", 0.0), ("drive", 0.0)] },
            Preset { name: "Talking bass", desc: "Vowels that change with every eighth note", values: &[("cutoff", 900.0), ("resonance", 0.55), ("type_a", 7.0), ("type_b", 0.0), ("morph", 0.25), ("envelope", 0.0), ("lfo_rate", 4.0), ("lfo_shape", 5.0), ("lfo_depth", 0.4), ("drive", 18.0), ("output", 4.0)] },
            Preset { name: "Acid drive", desc: "Hard-driven squelching low-pass for bass lines and drums", values: &[("morph", 0.0), ("cutoff", 260.0), ("resonance", 0.82), ("envelope", 0.6), ("env_attack", 1.0), ("env_release", 180.0), ("lfo_depth", 0.0), ("drive", 24.0), ("keep_bass", 0.7), ("output", -2.0)] },
            Preset { name: "Orbit", desc: "Circles between low-pass and comb, wide in stereo; for synths and texture", values: &[("cutoff", 500.0), ("resonance", 0.6), ("type_a", 0.0), ("type_b", 6.0), ("offset", 7.0), ("morph", 0.5), ("envelope", 0.0), ("lfo_rate", 0.25), ("lfo_shape", 1.0), ("lfo_depth", 0.3), ("lfo_morph", 0.5), ("lfo_stereo", 90.0)] },
            Preset { name: "Drum gate colour", desc: "Hits pull the high-pass away, so loud drums have body and the gaps are thin", values: &[("morph", 0.0), ("cutoff", 900.0), ("resonance", 0.25), ("type_a", 3.0), ("type_b", 1.0), ("envelope", -0.7), ("env_attack", 1.0), ("env_release", 90.0), ("lfo_depth", 0.0), ("drive", 12.0)] },
            Preset { name: "Two peaks", desc: "Low-pass and band-pass an octave and a half apart, rolling in stereo", values: &[("cutoff", 420.0), ("resonance", 0.7), ("offset", 19.0), ("morph", 0.5), ("lfo_rate", 0.5), ("lfo_depth", 0.2), ("lfo_stereo", 180.0), ("envelope", 0.2)] },
            Preset { name: "Just warmer", desc: "Still, gentle low-pass with a little saturation for bright tracks", values: &[("morph", 0.0), ("cutoff", 7500.0), ("resonance", 0.05), ("type_a", 1.0), ("envelope", 0.0), ("lfo_depth", 0.0), ("drive", 8.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "cutoff_now", unit: "Hz", desc: "Cutoff of the left channel after envelope and LFO." },
            MeterSpec { slot: 1, id: "morph_now", unit: "", desc: "Morph after modulation, 0 is filter A and 1 is filter B." },
            MeterSpec { slot: 2, id: "env", unit: "", desc: "Envelope, 0 closed to 1 fully open. Adjust Full at if it sits at either end." },
            MeterSpec { slot: 3, id: "lfo", unit: "", desc: "LFO value, -1 to 1." },
        ],
        sidechain: true,
        new: || Box::new(Sluice::new()),
    },
    hero: hero::hero,
    hero_params: &[],
};
