//! The whole course on two plugins that are sound and on their twins with known faults. Every test
//! named here must pass on the first and fail on the second. The shared engine is measured too,
//! against what its source says.

use ct_core::*;
use ct_evaluate::report::{Card, Verdict};
use ct_evaluate::{engine, evaluate};
use ct_ui::Plugin;

const LEVEL: usize = 0;
const TONE: usize = 1;
const RELEASE: usize = 2;
const ATTACK: usize = 3;
const TOP: f32 = 12_000.0;

// ---------------------------------------------------------------------------------------------
// An instrument: up to eight harmonics per voice, kept under 9 kHz.

#[derive(Clone, Default)]
struct Voice {
    key: u8,
    vel: f32,
    held: bool,
    ph: f64,
    env: f32,
    age: u64,
    finger: Finger,
    /// Samples until a badly timed note begins.
    late: usize,
    /// Strength of the harmonics at the end of the last chunk.
    g: [f32; 8],
}
struct Organ<const BAD: bool> {
    sr: f32,
    touch: Touch,
    voices: Vec<Voice>,
    clock: u64,
    pos: usize,
}
impl<const BAD: bool> Organ<BAD> {
    fn new() -> Box<dyn Processor> {
        Box::new(Self { sr: 48_000.0, touch: Touch::default(), voices: vec![], clock: 0, pos: 0 })
    }
}
impl<const BAD: bool> Processor for Organ<BAD> {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.reset();
    }
    fn reset(&mut self) {
        self.touch = Touch::default();
        self.voices = vec![Voice::default(); 48];
        (self.clock, self.pos) = (0, 0);
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        for n in c.notes {
            self.touch.note(n);
            match *n {
                Note::On { key, vel, .. } => {
                    self.clock += 1;
                    let i = (0..self.voices.len()).find(|i| self.voices[*i].key == key && self.voices[*i].env > 0.0).or_else(|| (0..self.voices.len()).min_by_key(|i| (self.voices[*i].held, self.voices[*i].age))).unwrap();
                    let v = &mut self.voices[i];
                    if v.env <= 1e-5 {
                        v.ph = 0.0;
                    }
                    (v.key, v.vel, v.held, v.age) = (key, vel, true, self.clock);
                    // The fault: the note waits for the next multiple of 64 samples.
                    v.late = if BAD { (64 - self.pos % 64) % 64 } else { 0 };
                    v.finger.start(&self.touch, key);
                }
                Note::Off { key, .. } => self.voices.iter_mut().filter(|v| v.key == key).for_each(|v| v.held = false),
                Note::AllOff => self.voices.iter_mut().for_each(|v| (v.held, v.env) = (false, 0.0)),
                _ => {}
            }
        }
        let press_all = self.voices.iter().map(|v| v.finger.pressure).fold(0.0, f32::max);
        let rise = 1.0 - (-1.0 / (c.get(ATTACK) * 0.001 * self.sr)).exp();
        let fall = (-6.91 / (c.get(RELEASE) * 0.001 * self.sr)).exp();
        let tone = c.get(TONE);
        for v in self.voices.iter_mut() {
            v.finger.follow(&self.touch, v.key, v.held, c.n, c.sr);
            if !v.held && v.env < 1e-6 {
                v.env = 0.0;
                continue;
            }
            // The fault: pressing one key opens all of them.
            let press = if BAD { press_all } else { v.finger.pressure };
            // The fault: 12 half tones become 11.9.
            let bend = self.touch.bend(v.key) * if BAD { 0.992 } else { 1.0 };
            let f = 440.0 * ((v.key as f32 - 69.0 + bend) / 12.0).exp2();
            // The fault: velocity does nothing and the knob runs backwards.
            let vel = if BAD { 0.8 } else { v.vel };
            let slope = if BAD { 3.0 - 1.7 * (1.0 - tone) - 0.9 * press } else { 3.0 - 1.6 * tone - 0.6 * vel - 0.9 * press };
            // The highest harmonics fade out near the top, so that every key can be played.
            let g: [f32; 8] = std::array::from_fn(|h| {
                let k = (h + 1) as f32;
                if BAD { k.powf(-slope) } else { k.powf(-slope) * ((TOP - k * f) / 3000.0).clamp(0.0, 1.0) }
            });
            let e: f32 = g.iter().map(|x| x * x).sum::<f32>().sqrt();
            // Straight lines to the new strengths, except in the bad one.
            let to = g.map(|x| x / e);
            let step: [f32; 8] = if BAD || v.env == 0.0 {
                v.g = to;
                [0.0; 8]
            } else {
                std::array::from_fn(|h| (to[h] - v.g[h]) / c.n as f32)
            };
            for i in 0..c.n {
                if v.late > 0 {
                    v.late -= 1;
                    continue;
                }
                if v.held {
                    v.env += (1.0 - v.env) * rise;
                } else if BAD {
                    // The fault: cut off at once.
                    v.env = 0.0;
                } else {
                    v.env *= fall;
                }
                v.ph += f as f64 / self.sr as f64;
                let mut x = 0.0;
                for h in 0..8 {
                    v.g[h] += step[h];
                    x += v.g[h] * ((v.ph * (h + 1) as f64).fract() as f32 * std::f32::consts::TAU).sin();
                }
                let y = 0.36 * (0.15 + 0.85 * vel) * v.env * x;
                l[i] += y;
                r[i] += y;
            }
        }
        self.pos += c.n;
        let mut g = c.ramp_db(LEVEL);
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let k = g.tick();
            (*a, *b) = (*a * k, *b * k);
        }
    }
    fn tail(&self) -> f32 {
        2.0
    }
}

const fn organ_params(bad: bool) -> [ParamSpec; 5] {
    [
        P::db("level", "Level", -24.0, 6.0, 0.0).smooth(if bad { 0.0 } else { 12.0 }).desc("Loudness."),
        P::pct("tone", "Tone", 0.5).desc("From dark to bright."),
        P::skew("release", "Release", 30.0, 4000.0, 400.0, 150.0).unit(Unit::Ms).desc("Time to die away."),
        P::skew("attack", "Attack", 6.0, 800.0, 80.0, 6.0).unit(Unit::Ms).desc("Time to arrive."),
        // Unused in the bad one; in the good one there is no such knob, only a second one that works.
        if bad { P::pct("glow", "Decay", 0.5).desc("Does nothing.") } else { P::lin("fine", "Trim", -12.0, 0.0, 0.0).unit(Unit::Db).desc("Quieter.") },
    ]
}
static GOOD_ORGAN: [ParamSpec; 4] = { let p = organ_params(false); let [a, b, c, d, _] = p; [a, b, c, d] };
static BAD_ORGAN: [ParamSpec; 5] = organ_params(true);

const fn organ(name: &'static str, slug: &'static str, params: &'static [ParamSpec], presets: &'static [Preset], new: fn() -> Box<dyn Processor>) -> Plugin {
    Plugin {
        def: PluginDef { slug, name, kind: Kind::Instrument, family: Family::Synth, tagline: "", guide: "", params, presets, bank: "", meters: &[], sidechain: false, new },
        hero: |_| {},
        hero_params: &[],
    }
}
const fn preset(name: &'static str, values: &'static [(&'static str, f32)]) -> Preset {
    Preset { name, desc: "For the test.", values }
}
static GOOD: Plugin = organ("Good organ", "good-organ", &GOOD_ORGAN, &[preset("Dark", &[("tone", 0.0)]), preset("Bright", &[("tone", 1.0)]), preset("Slow", &[("attack", 400.0), ("release", 2000.0)])], Organ::<false>::new);
static BAD: Plugin = organ(
    "Bad organ",
    "bad-organ",
    &BAD_ORGAN,
    &[preset("One", &[("tone", 0.4)]), preset("The same", &[("tone", 0.401)]), preset("Loud", &[("tone", 0.4), ("level", 6.0)]), preset("Quiet", &[("tone", 0.4), ("level", -20.0)])],
    Organ::<true>::new,
);

// ---------------------------------------------------------------------------------------------
// An effect: a delay of ten samples, a high shelf made of a one-pole, and a level.

struct Shelf<const BAD: bool> {
    sr: f32,
    line: [[f32; 10]; 2],
    dark: [f32; 2],
    at: usize,
    noise: ct_test::Rng,
    chunk: usize,
}
impl<const BAD: bool> Shelf<BAD> {
    fn new() -> Box<dyn Processor> {
        Box::new(Self { sr: 48_000.0, line: [[0.0; 10]; 2], dark: [0.0; 2], at: 0, noise: ct_test::Rng(1), chunk: 0 })
    }
}
impl<const BAD: bool> Processor for Shelf<BAD> {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.reset();
    }
    fn reset(&mut self) {
        (self.line, self.dark, self.at, self.chunk) = ([[0.0; 10]; 2], [0.0; 2], 0, 0);
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        // The fault: a corner that moves with the sample rate.
        let a = if BAD { 0.18 } else { 1.0 - (-std::f32::consts::TAU * 1500.0 / self.sr).exp() };
        let (mut g, mut t) = (c.ramp_db(0), c.ramp(1));
        // The fault: a tremolo counted in chunks, so it depends on the size of the blocks.
        self.chunk += 1;
        let wob = if BAD && self.chunk % 60 < 30 { 0.8 } else { 1.0 };
        for i in 0..c.n {
            let (g, t) = (g.tick(), t.tick());
            for (ch, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                std::mem::swap(x, &mut self.line[ch][self.at]);
                self.dark[ch] += (*x - self.dark[ch]) * a;
                let mut y = self.dark[ch] + (*x - self.dark[ch]) * (0.15 + 1.7 * t);
                if BAD {
                    // The faults: hard clipping without oversampling, an offset and hiss.
                    y = (y * 1.8).clamp(-0.5, 0.5) + 0.004 + 0.001 * self.noise.bipolar();
                }
                *x = y * g * wob;
            }
            self.at = (self.at + 1) % 10;
        }
    }
    fn latency(&self) -> usize {
        // The fault: says nothing of its delay.
        if BAD { 0 } else { 10 }
    }
    fn tail(&self) -> f32 {
        0.1
    }
}
static SHELF: [ParamSpec; 2] = [P::db("output", "Output", -24.0, 12.0, 0.0).desc("Loudness."), P::pct("bright", "Brightness", 0.8).desc("More highs.")];
static BAD_SHELF: [ParamSpec; 2] = [P::db("output", "Output", -24.0, 12.0, 6.0).smooth(0.0).desc("Loudness."), P::pct("bright", "Brightness", 0.5).smooth(0.0).desc("More highs.")];
const fn shelf(slug: &'static str, params: &'static [ParamSpec], presets: &'static [Preset], new: fn() -> Box<dyn Processor>) -> Plugin {
    Plugin {
        def: PluginDef { slug, name: "Shelf", kind: Kind::Effect, family: Family::Tone, tagline: "", guide: "", params, presets, bank: "", meters: &[], sidechain: false, new },
        hero: |_| {},
        hero_params: &[],
    }
}
static EVEN: &[Preset] = &[preset("Dull", &[("bright", 0.1)]), preset("Open", &[("bright", 0.6)]), preset("Glass", &[("bright", 1.0)])];
static GOOD_FX: Plugin = shelf("good-shelf", &SHELF, EVEN, Shelf::<false>::new);
static BAD_FX: Plugin = shelf("bad-shelf", &BAD_SHELF, EVEN, Shelf::<true>::new);

// ---------------------------------------------------------------------------------------------

fn verdict(c: &Card, id: &str) -> Option<Verdict> {
    c.rows.iter().find(|r| r.id == id).map(|r| r.verdict)
}
fn compare(good: &Card, bad: &Card, ids: &[&str]) {
    println!("{}\n{}", good.text(), bad.text());
    let mut wrong = vec![];
    for id in ids {
        if verdict(good, id) != Some(Verdict::Pass) {
            wrong.push(format!("{id} should pass on {}: {:?}", good.slug, verdict(good, id)));
        }
        if verdict(bad, id) != Some(Verdict::Fail) {
            wrong.push(format!("{id} should fail on {}: {:?}", bad.slug, verdict(bad, id)));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn an_instrument_with_known_faults() {
    let (good, bad) = (evaluate(&GOOD, 2, false, "test"), evaluate(&BAD, 2, false, "test"));
    // Q1 false tones, Q3 and M3 clicks from knob and steps, Q4 cut off, C1 a time in per cent, C2
    // and C2m loudness, C4d dead knob, C6 backwards, U1 twins, U3v deaf to touch, M4 late, M6
    // bend, M6n leaking pressure.
    compare(&good, &bad, &["Q1", "Q3", "Q4", "C1", "C4d", "C6", "U1", "U3v", "M3", "M4", "M6", "M6n"]);
    // C2: two of four presets lie far from the middle.
    assert_eq!(verdict(&bad, "C2"), Some(Verdict::Fail));
}
#[test]
fn an_effect_with_known_faults() {
    let (good, bad) = (evaluate(&GOOD_FX, 2, false, "test"), evaluate(&BAD_FX, 2, false, "test"));
    compare(&good, &bad, &["Q1", "Q2", "Q3", "Q6", "Q7", "Q8b", "Q9o", "C5e", "M3"]);
    let off = bad.rows.iter().find(|r| r.id == "Q7").and_then(|r| r.value);
    assert_eq!(off, Some(10.0), "ten samples were kept quiet");
}

#[test]
fn the_shared_engine() {
    let rows = engine::run();
    let v = |id: &str| rows.iter().find(|r| r.id == id).and_then(|r| r.value).unwrap_or(f32::NAN);
    for r in &rows {
        println!("{:<4} {:>10.4} {} (want {})  {}", r.id, r.value.unwrap_or(f32::NAN), r.unit, r.target, r.note);
    }
    // 12 ms time constant: 90 % after 12 ln 10 = 27.6 ms. Pressure 8 ms: half after 5.5 ms.
    assert!((v("M5t") - 27.6).abs() < 1.5, "{}", v("M5t"));
    assert!((v("M6p") - 5.5).abs() < 1.5, "{}", v("M6p"));
    // Movers are worked out once per chunk of 32 samples and arrive by the end of it.
    assert!(v("M1d") <= 32.0 / 48.0 + 0.02, "{}", v("M1d"));
    assert_eq!(v("M4"), 0.0);
}
