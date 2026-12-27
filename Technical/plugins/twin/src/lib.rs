//! Twin: up to eight slightly late, slightly detuned copies around the original.

mod picture;

use ct_core::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::OnePole;
use ct_dsp::pitch::{Drift, GrainShifter};
use ct_dsp::util::time_coef;
use ct_ui::Plugin;
use std::f32::consts::FRAC_PI_4;

params! {
    DETUNE = P::skew("detune", "Detune", 0.0, 50.0, 12.0, 9.0).unit(Unit::Cents).desc("How far the copies are out of tune, some above and some below. 5 to 12 cents thickens, 20 shimmers, 40 sounds like a crowd.");
    DELAY = P::skew("delay", "Delay", 10.0, 60.0, 22.0, 16.0).unit(Unit::Ms).desc("How late the first copy is; later ones follow at up to twice that. 10 to 20 ms melts into one sound, over 35 ms is heard as a second take.");
    VOICES = P::int("voices", "Voices", 1, 8, 2).desc("Number of copies. 2 is a clean double, 4 a rich one, 8 a small choir. They fade in and out as you turn. A single copy sits in the middle.");
    DRIFT = P::pct("drift", "Drift", 0.25).desc("Lets each copy wander in pitch by itself, like a player who never repeats a take exactly. 0 % is perfectly steady.");
    WIDTH = P::pct("width", "Width", 1.0).desc("Spreads the copies from the middle to hard left and right. The original stays where it is.");
    TONE = P::hz("tone", "Tone", 1200.0, 18000.0, 9000.0).desc("Top end of the copies. Darker copies sit behind the original and blur its consonants and attacks less.");
    OUTPUT = P::db("output", "Output", -18.0, 12.0, 0.0).desc("Output level, applied after the mix of original and copies.");
    MIX = P::pct("mix", "Mix", 0.4).desc("Up to 50 % brings the copies in beside the original, above that takes the original away. Loudness stays about the same.");
    LEAN = P::choice("lean", "Tuning", &["Both ways", "Only down", "Only up"], 0).group("Copies").desc("Which side of the note the copies lie on. Only down sounds heavier and lazier, Only up brighter and tenser.");
    KEEP = P::hz("keep_below", "Keep below", 20.0, 500.0, 110.0).group("Copies").desc("Leaves everything under this frequency out of the copies, so the bass stays solid and centred. 20 Hz lets all of it through.");
    PROOF = P::toggle("mono_proof", "Mono proof", false).group("Copies").desc("Places the copies so that they cancel when left and right are summed. In mono exactly the original is left, with no hollow colour.");
}

const COPIES: usize = 8;
/// Lateness against Delay, share of Detune (with direction) and share of Width for every copy.
/// Even ones are on the left. Uneven steps keep their combs from lining up.
const LATE: [f32; COPIES] = [1.0, 1.11, 1.31, 1.43, 1.6, 1.73, 1.87, 2.0];
const TUNE: [f32; COPIES] = [1.0, -0.93, -0.55, 0.5, 0.78, -0.84, -0.3, 0.26];
const PLACE: [f32; COPIES] = [1.0, 1.0, 0.65, 0.65, 0.85, 0.85, 0.4, 0.4];
/// Cents of wander (standard deviation) with Drift at 100 %.
const WANDER: f32 = 9.0;
/// Window of the pitch shifters. Half of it is their average delay, the least that Delay can be.
const WINDOW_MS: f32 = 20.0;

fn cents_of(k: usize, detune: f32, lean: usize) -> f32 {
    match lean {
        0 => detune * TUNE[k],
        1 => -detune * TUNE[k].abs(),
        _ => detune * TUNE[k].abs(),
    }
}
/// -1 is left, 1 right.
fn place_of(k: usize, voices: usize, width: f32) -> f32 {
    if voices == 1 { 0.0 } else { (if k % 2 == 0 { -1.0 } else { 1.0 }) * PLACE[k] * width }
}

struct Copy {
    shift: GrainShifter,
    drift: Drift,
    cents: f32,
    late: f32,
    level: f32,
    pan: f32,
    /// Fades the input in when a sleeping copy wakes, so that old and new sound do not meet at an edge.
    feed: f32,
}
struct Twin {
    sr: f32,
    copies: [Copy; COPIES],
    lines: [DelayLine; 2],
    bass: [OnePole; 2],
    tone: [[OnePole; 2]; 2],
    /// Slides between ordinary (0) and mono-proof (1) placement.
    proof: f32,
    fresh: bool,
    power: [f32; 4],
    shown: [f32; 2],
    count: usize,
}
impl Twin {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            copies: std::array::from_fn(|k| Copy { shift: GrainShifter::new(), drift: Drift::new(0x7769 + 31 * k as u64), cents: 0.0, late: 0.0, level: 0.0, pan: 0.0, feed: 1.0 }),
            lines: std::array::from_fn(|_| DelayLine::new()),
            bass: std::array::from_fn(|_| OnePole::new()),
            tone: std::array::from_fn(|_| std::array::from_fn(|_| OnePole::new())),
            proof: 0.0,
            fresh: true,
            power: [0.0; 4],
            shown: [0.0; 2],
            count: 0,
        }
    }
}
/// Samples between updates of pitch and wander.
const STEP: usize = 16;

impl Processor for Twin {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for c in &mut self.copies {
            c.shift.prepare(sr, WINDOW_MS);
        }
        self.lines.iter_mut().for_each(|d| d.prepare(sr, 125.0));
        self.bass.iter_mut().chain(self.tone.iter_mut().flatten()).for_each(|f| f.prepare(sr));
        self.reset();
    }
    fn reset(&mut self) {
        for (k, c) in self.copies.iter_mut().enumerate() {
            c.shift.reset();
            c.drift = Drift::new(0x7769 + 31 * k as u64);
            // Slow enough to sound like a player, not like a vibrato.
            c.drift.prepare(self.sr / STEP as f32, 0.8);
            (c.cents, c.level, c.feed) = (0.0, 0.0, 1.0);
        }
        self.lines.iter_mut().for_each(DelayLine::reset);
        self.bass.iter_mut().chain(self.tone.iter_mut().flatten()).for_each(OnePole::reset);
        (self.fresh, self.power, self.shown, self.count) = (true, [0.0; 4], [0.0; 2], 0);
    }
    fn tail(&self) -> f32 {
        0.2
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let voices = c.get(VOICES).round() as usize;
        if self.fresh || c.changed(KEEP) {
            self.bass.iter_mut().for_each(|f| f.set_freq(c.get(KEEP)));
        }
        if self.fresh || c.changed(TONE) {
            // Two equal poles are 3 dB down at 0.64 of their own corner.
            self.tone.iter_mut().flatten().for_each(|f| f.set_freq((c.get(TONE) / 0.64).min(0.45 * self.sr)));
        }
        let keep = c.get(KEEP) > 20.5;
        let (mut mix, mut output, mut detune, mut width) = (c.ramp(MIX), c.ramp_db(OUTPUT), c.ramp(DETUNE), c.ramp(WIDTH));
        let lean = c.choice(LEAN);
        let wander = WANDER * c.get(DRIFT);
        let share = 1.0 / (voices as f32).sqrt();
        let quick = time_coef(15.0, self.sr) as f32;
        let glide = time_coef(120.0, self.sr) as f32;
        let slow = time_coef(300.0, self.sr) as f32;
        let ms = self.sr * 0.001;
        let own = self.copies[0].shift.latency() as f32;
        let proof = if c.on(PROOF) { 1.0 } else { 0.0 };
        if self.fresh {
            self.proof = proof;
        }
        for i in 0..c.n {
            let (cents, wide) = (detune.tick(), width.tick());
            let x = [l[i], r[i]];
            for side in 0..2 {
                let low = if keep { self.bass[side].tick_lp(x[side]) } else { 0.0 };
                self.lines[side].push(x[side] - low);
            }
            let turn = self.count == 0;
            self.count = (self.count + 1) % STEP;
            let mut wet = [0.0f32; 2];
            for (k, copy) in self.copies.iter_mut().enumerate() {
                let goal = if k < voices { share } else { 0.0 };
                let pan = place_of(k, voices, wide);
                let late = c.get(DELAY) * LATE[k] * ms;
                if self.fresh {
                    (copy.level, copy.pan, copy.late) = (goal, pan, late);
                }
                if turn {
                    copy.cents = cents_of(k, cents, lean) + wander * copy.drift.tick();
                    copy.shift.set_ratio((copy.cents / 1200.0).exp2());
                }
                if goal == 0.0 && copy.level < 1e-5 {
                    copy.level = 0.0;
                    copy.late = late;
                    copy.pan = pan;
                    if copy.feed > 0.0 {
                        copy.shift.reset();
                        copy.feed = 0.0;
                    }
                    continue;
                }
                copy.feed += (1.0 - copy.feed) * quick;
                copy.level += (goal - copy.level) * quick;
                copy.pan += (pan - copy.pan) * quick;
                copy.late += (late - copy.late) * glide;
                // The shifter's own average delay counts towards the lateness.
                let tap = self.lines[k % 2].read_cubic((copy.late - own).max(1.0));
                let y = copy.shift.tick(tap * copy.feed) * copy.level;
                let angle = FRAC_PI_4 * (1.0 + copy.pan);
                wet[0] += y * angle.cos();
                wet[1] += y * angle.sin();
            }
            self.fresh = false;
            self.proof += (proof - self.proof) * quick;
            if (self.proof - proof).abs() < 1e-5 {
                self.proof = proof;
            }
            for side in 0..2 {
                wet[side] = self.tone[side].iter_mut().fold(wet[side], |v, f| f.tick_lp(v));
            }
            // Mono proof keeps what differs between the sides and drops what they share.
            let half = 0.707 * (wet[0] - wet[1]);
            wet = [wet[0] + (half - wet[0]) * self.proof, wet[1] + (-half - wet[1]) * self.proof];

            let m = mix.tick();
            let (a, b) = ((2.0 - 2.0 * m).min(1.0), (2.0 * m).min(1.0));
            let even = output.tick() / (a * a + b * b).sqrt();
            let out = [(a * x[0] + b * wet[0] * 1.41) * even, (a * x[1] + b * wet[1] * 1.41) * even];
            (l[i], r[i]) = (out[0], out[1]);

            let mono = |v: [f32; 2]| (0.5 * (v[0] + v[1])).powi(2);
            let both = |v: [f32; 2]| 0.5 * (v[0] * v[0] + v[1] * v[1]);
            for (p, v) in self.power.iter_mut().zip([mono(x), both(x), mono(out), both(out)]) {
                *p += (v - *p) * slow;
            }
            for (s, v) in self.shown.iter_mut().zip([both(x), 2.0 * both(wet)]) {
                *s += (v - *s) * quick;
            }
        }
        for (k, copy) in self.copies.iter().enumerate() {
            c.viz.set(k, copy.cents);
        }
        let ratio = |a: f32, b: f32| 10.0 * ((a + 1e-9) / (b + 1e-9)).log10();
        let [mi, si, mo, so] = self.power;
        c.viz.set(16, if so < 1e-7 { 0.0 } else { (ratio(mo, so) - ratio(mi, si)).clamp(-60.0, 0.0) });
        c.viz.set(17, self.shown[0].sqrt());
        c.viz.set(18, self.shown[1].sqrt());
        c.viz.set(19, self.copies[..voices].iter().fold(0.0, |a, c| a.max(c.cents.abs())));
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "twin",
        name: "Twin",
        kind: Kind::Effect,
        family: Family::Pitch,
        tagline: "Detuned, late copies that thicken and widen any sound",
        guide: "Use Twin to double vocals, guitars, leads and backing parts, or to widen a mono source. Two Voices, Detune 6 to 12 cents and Delay 12 to 20 ms give the standard wide double. For an audible second take use Delay above 35 ms with some Drift. More Voices need less Detune. The mono_loss meter says how much disappears when left and right are summed: better than -3 dB is safe. If the part must survive mono untouched, switch Mono proof on: the copies then cancel in mono and exactly the original is left, so mono_loss shows their level, not a fault. Keep below holds the bass still; raise it to 250 Hz on full mixes. Darken Tone when consonants or pick attacks smear. Chords shift cleanly up to about 20 cents.",
        params: PARAMS,
        presets: &[
            Preset { name: "Small choir", desc: "Eight wandering copies turn one voice or string line into a section", values: &[("detune", 17.0), ("delay", 24.0), ("voices", 8.0), ("drift", 0.7), ("mix", 0.55), ("tone", 7000.0), ("keep_below", 150.0)] },
            Preset { name: "Wide lead vocal", desc: "Two steady copies left and right; the voice stays in the middle and gets bigger", values: &[("detune", 9.0), ("delay", 15.0), ("voices", 2.0), ("drift", 0.15), ("mix", 0.32), ("tone", 8000.0), ("keep_below", 180.0)] },
            Preset { name: "Second take", desc: "Sounds like the part was sung or played again, loosely", values: &[("detune", 6.0), ("delay", 38.0), ("voices", 2.0), ("drift", 0.8), ("width", 0.7), ("mix", 0.4), ("tone", 7000.0)] },
            Preset { name: "Wall of guitars", desc: "Four copies on both sides for power chords and strummed parts", values: &[("detune", 11.0), ("delay", 17.0), ("voices", 4.0), ("drift", 0.45), ("mix", 0.48), ("tone", 10000.0), ("keep_below", 140.0)] },
            Preset { name: "Mono-proof synth", desc: "Very wide lead or pad that folds back to exactly the dry sound on a club system", values: &[("detune", 12.0), ("delay", 14.0), ("voices", 4.0), ("drift", 0.2), ("mix", 0.45), ("mono_proof", 1.0), ("keep_below", 200.0)] },
            Preset { name: "Tape double", desc: "One dark, unsteady copy in the middle, close behind the original", values: &[("detune", 4.0), ("delay", 28.0), ("voices", 1.0), ("drift", 0.9), ("mix", 0.42), ("tone", 3800.0), ("lean", 1.0)] },
            Preset { name: "Heavy riff", desc: "Copies only below the note: riffs and basses feel lower and slower", values: &[("detune", 14.0), ("delay", 12.0), ("voices", 4.0), ("drift", 0.2), ("lean", 1.0), ("mix", 0.45), ("tone", 5000.0), ("keep_below", 160.0)] },
            Preset { name: "Glass shimmer", desc: "Bright copies above the note for bells, plucks and clean arpeggios", values: &[("detune", 22.0), ("delay", 20.0), ("voices", 6.0), ("drift", 0.3), ("lean", 2.0), ("mix", 0.4), ("tone", 16000.0), ("keep_below", 400.0)] },
            Preset { name: "Copies only", desc: "The original is gone: two detuned takes left and right, for send tracks", values: &[("detune", 10.0), ("delay", 13.0), ("voices", 2.0), ("drift", 0.3), ("mix", 1.0), ("keep_below", 20.0), ("tone", 12000.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 16, id: "mono_loss", unit: "dB", desc: "What this effect loses when left and right are summed, compared with the input. 0 is nothing, below -3 is noticeable." },
            MeterSpec { slot: 19, id: "furthest", unit: "cents", desc: "Pitch distance of the copy that is furthest from the original right now." },
        ],
        sidechain: false,
        new: || Box::new(Twin::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
