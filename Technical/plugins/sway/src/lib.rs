//! Sway: chorus, string ensemble, width and through-zero flanger from moving delay lines.

mod bucket;
mod picture;

use bucket::{Bucket, Filters};
use ct_core::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::OnePole;
use ct_dsp::util::{Noise, time_coef};
use ct_ui::Plugin;
use std::f64::consts::TAU;

/// Note lengths with a free setting in front.
const BEATS: &[&str] = &[
    "Free", "1/64", "1/32T", "1/32", "1/16T", "1/32D", "1/16", "1/8T", "1/16D", "1/8", "1/4T", "1/8D", "1/4", "1/2T", "1/4D", "1/2", "1/1T", "1/2D", "1 bar",
    "2 bars", "4 bars", "8 bars",
];
const CHORUS: usize = 0;
const ENSEMBLE: usize = 1;
const SPACE: usize = 2;
const FLANGER: usize = 3;

params! {
    VOICE = P::choice("voice", "Voice", &["Chorus", "Ensemble", "Space", "Flanger"], 0).desc("Chorus: one moving copy per side. Ensemble: three copies chasing each other, lush and orchestral. Space: widens with hardly any wobble. Flanger: a copy that passes right through the original.");
    RATE = P::hz("rate", "Rate", 0.02, 10.0, 0.55).desc("Swings per second. Under 0.3 Hz drifts, 0.5 to 1 Hz is a classic chorus, above 4 Hz it becomes vibrato. The pitch wobble stays musical as you speed up.");
    DEPTH = P::pct("depth", "Depth", 0.6).desc("How far the copies move. More means more wobble in pitch. In Flanger, above 50 % the sweep passes through zero.");
    DELAY = P::skew("delay", "Delay", 0.6, 20.0, 5.0, 3.5).unit(Unit::Ms).desc("How late the copies are on average. 2 to 5 ms is tight, 10 ms and up separates into doubling. In Flanger it is the far end of the sweep, up to 5 ms.");
    FEEDBACK = P::lin("feedback", "Feedback", -0.92, 0.92, 0.0).unit(Unit::Percent).desc("Sends the copies round again for a ringing, metallic colour. Negative values sound hollow. The wet level is held back as this rises.");
    TONE = P::hz("tone", "Tone", 1500.0, 12000.0, 7500.0).desc("Brightness of the copies. The low end is dark and grainy, as in old delay chips run slowly. In Flanger it darkens the feedback only.");
    WIDTH = P::pct("width", "Width", 1.0).desc("How differently left and right move. At 0 % both sides get the same copies, which is safest in mono.");
    MIX = P::pct("mix", "Mix", 0.5).desc("Balance between original and copies. 50 % gives the strongest chorus or flange, 100 % leaves only the copies, which is a vibrato.");
    BEAT = P::choice("beat", "Beat", BEATS, 0).group("Time").desc("Locks one swing to a note length, so loops repeat exactly. Free uses Rate.");
    KEEP = P::hz("keep_below", "Keep below", 20.0, 500.0, 90.0).group("Body").desc("Leaves everything under this frequency out of the effect, so the bass stays firm and centred. 20 Hz is off.");
    GRIT = P::pct("grit", "Grit", 0.15).group("Body").desc("Overloads the delay chips a little, for thicker and rougher copies. No effect in Flanger.");
    HISS = P::pct("hiss", "Hiss", 0.0).group("Body").desc("The noise of old delay chips. Moves with the sweep. No effect in Flanger.");
    FLIP = P::toggle("flip", "Flip copies", false).group("Body").desc("Inverts the copies. In Flanger the sound vanishes as the sweep passes zero instead of swelling.");
    LEVEL = P::db("level", "Level", -18.0, 12.0, 0.0).group("Output").desc("Output level, applied after the mix of original and copies.");
}

/// How long the flanger holds back the original, so that the copy can get ahead of it.
const AHEAD_MS: f32 = 5.0;
fn ahead(sr: f32) -> usize {
    (AHEAD_MS * 0.001 * sr).round() as usize
}

/// Everything that decides where a copy is.
#[derive(Clone, Copy)]
struct Motion {
    voice: usize,
    centre: f64,
    depth: f64,
    width: f64,
    hz: f64,
}
/// Triangle with rounded tips, -1..1. A pure triangle would jump in pitch at each turn.
fn sweep(p: f64) -> f64 {
    (0.97 * (TAU * p).sin()).asin() / 0.97f64.asin()
}
impl Motion {
    fn lines(&self) -> usize {
        if self.voice == ENSEMBLE { 3 } else { 2 }
    }
    /// Lateness of a copy against the original, in ms, `p` swings into the motion.
    fn at(&self, line: usize, p: f64) -> f64 {
        let k = line as f64;
        // Pitch wobble is slope, so faster sweeps are made shallower.
        let calm = |hz: f64, knee: f64| self.depth / (1.0 + hz / knee);
        match self.voice {
            // A quarter turn apart, not opposite: opposite copies stand still in mono and leave a
            // fixed notch there.
            CHORUS => self.centre * (1.0 + 0.9 * calm(self.hz, 1.5) * sweep(p + 0.25 * self.width * k)),
            ENSEMBLE => {
                let slow = 0.45 * calm(self.hz, 1.5) * (TAU * (p + k / 3.0)).sin();
                let fast = 0.16 * calm(9.0 * self.hz, 2.5) * (TAU * (9.0 * p + k / 3.0)).sin();
                // Unequal rest positions, so that the three never leave one fixed notch between them.
                self.centre * ([0.7, 1.0, 1.4][line] + slow + fast)
            }
            SPACE => self.centre * (1.0 + 0.3 * calm(self.hz, 1.5) * sweep(p + 0.5 * k)),
            _ => {
                let s = 1.0 - self.depth * (1.0 - sweep(p + 0.25 - 0.25 * self.width * k));
                // Slower around zero, where a small change in time moves the notches a lot.
                self.centre.min(AHEAD_MS as f64) * s.signum() * s.abs().powf(1.5)
            }
        }
    }
}
/// x / sqrt(1 + x^2), scaled to leave small signals alone.
fn soften(x: f32, amount: f32) -> f32 {
    let x = x * amount;
    x / (1.0 + x * x).sqrt() / amount
}

struct Sway {
    sr: f32,
    filters: Filters,
    chips: [Bucket; 3],
    back: [f32; 3],
    noise: [Noise; 3],
    /// Original held back for the flanger: body and bass.
    dry: [DelayLine; 2],
    lows: [DelayLine; 2],
    loops: [DelayLine; 2],
    damp: [OnePole; 2],
    bass: [OnePole; 2],
    voice: usize,
    /// Dips to zero while the voice is exchanged.
    door: f32,
    /// Fades the feed in after an exchange, so that the emptied lines do not start with a step.
    feed: f32,
    centre: f64,
    clock: f64,
    fresh: bool,
    before: [f64; 3],
    detune: [f32; 2],
    turn: i64,
    column: i64,
    acc: [f32; 2],
    /// Running power: mono in, stereo in, mono out, stereo out.
    power: [f32; 4],
}
impl Sway {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            filters: Filters::new(),
            chips: std::array::from_fn(|_| Bucket::new()),
            back: [0.0; 3],
            noise: std::array::from_fn(|k| Noise::new(0x7377 + k as u64)),
            dry: std::array::from_fn(|_| DelayLine::new()),
            lows: std::array::from_fn(|_| DelayLine::new()),
            loops: std::array::from_fn(|_| DelayLine::new()),
            damp: std::array::from_fn(|_| OnePole::new()),
            bass: std::array::from_fn(|_| OnePole::new()),
            voice: 0,
            door: 1.0,
            feed: 1.0,
            centre: 0.0,
            clock: 0.0,
            fresh: true,
            before: [0.0; 3],
            detune: [0.0; 2],
            turn: 0,
            column: 0,
            acc: [0.0; 2],
            power: [0.0; 4],
        }
    }
    fn empty(&mut self) {
        self.chips.iter_mut().for_each(Bucket::reset);
        self.loops.iter_mut().for_each(DelayLine::reset);
        self.damp.iter_mut().for_each(OnePole::reset);
        self.back = [0.0; 3];
    }
}
/// Picture columns per swing.
const COLUMNS: f64 = 128.0;

impl Processor for Sway {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.filters.prepare(sr);
        self.chips.iter_mut().for_each(Bucket::prepare);
        self.dry.iter_mut().chain(&mut self.lows).for_each(|d| d.prepare(sr, 2.5 * AHEAD_MS));
        self.loops.iter_mut().for_each(|d| d.prepare(sr, 2.5 * AHEAD_MS));
        self.damp.iter_mut().chain(&mut self.bass).for_each(|f| f.prepare(sr));
        self.reset();
    }
    fn reset(&mut self) {
        self.empty();
        self.dry.iter_mut().chain(&mut self.lows).for_each(DelayLine::reset);
        self.feed = 1.0;
        self.noise = std::array::from_fn(|k| Noise::new(0x7377 + k as u64));
        self.noise.iter_mut().for_each(|n| n.prepare(self.sr));
        self.bass.iter_mut().for_each(OnePole::reset);
        (self.clock, self.fresh, self.door) = (0.0, true, 1.0);
        (self.power, self.detune) = ([0.0; 4], [0.0; 2]);
    }
    fn latency_for(&self, params: &dyn Fn(usize) -> f32) -> usize {
        if params(VOICE) as usize == FLANGER { ahead(self.sr) } else { 0 }
    }
    fn tail(&self) -> f32 {
        0.5
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let beat = c.choice(BEAT);
        let beats = sync::in_meter(beat.max(1) - 1, c.transport.beats_per_bar);
        let hz = if beat > 0 { c.transport.bpm / 60.0 / beats } else { c.get(RATE) as f64 };
        if self.fresh {
            self.voice = c.choice(VOICE);
            self.centre = c.get(DELAY) as f64;
        }
        if self.fresh || c.changed(TONE) {
            self.filters.set_tone(c.get(TONE));
            self.damp.iter_mut().for_each(|f| f.set_freq(c.get(TONE)));
        }
        if self.fresh || c.changed(KEEP) {
            self.bass.iter_mut().for_each(|f| f.set_freq(c.get(KEEP)));
        }
        let keep = c.get(KEEP) > 20.5;
        let (mut mix, mut level, mut feedback, mut width, mut depth) = (c.ramp(MIX), c.ramp_db(LEVEL), c.ramp(FEEDBACK), c.ramp(WIDTH), c.ramp(DEPTH));
        let sign = if c.on(FLIP) { -1.0 } else { 1.0 };
        let grit = 0.25 + 2.5 * c.get(GRIT) * c.get(GRIT);
        let hiss = 0.006 * c.get(HISS) * c.get(HISS);
        // Delay turns like a tape speed change rather than a jump.
        let glide = time_coef(120.0, self.sr);
        let slow = time_coef(300.0, self.sr) as f32;
        let hurry = 1.0 / (0.004 * self.sr);
        let hold = ahead(self.sr);
        let ms = self.sr as f64 * 0.001;
        let mut place = 0.0;
        for i in 0..c.n {
            if self.voice != c.choice(VOICE) {
                self.door -= hurry;
                if self.door <= 0.0 {
                    self.door = 0.0;
                    self.voice = c.choice(VOICE);
                    self.empty();
                    self.before = [f64::NAN; 3];
                    self.feed = 0.0;
                }
            } else {
                self.door = (self.door + hurry).min(1.0);
                self.feed = (self.feed + hurry).min(1.0);
            }
            place = if beat > 0 {
                c.beat_at(i) / beats
            } else {
                self.clock += hz / self.sr as f64;
                self.clock
            };
            self.centre += (c.get(DELAY) as f64 - self.centre) * glide;
            let m = Motion { voice: self.voice, centre: self.centre, depth: depth.tick() as f64, width: width.tick() as f64, hz };
            let (fb, wide) = (feedback.tick(), m.width as f32);
            let trim = (1.0 - fb * fb).sqrt() * sign;

            let x = [l[i], r[i]];
            let mut low = [0.0; 2];
            let mut body = x;
            if keep {
                for k in 0..2 {
                    low[k] = self.bass[k].tick_lp(x[k]);
                    body[k] = x[k] - low[k];
                }
            }
            let send = body.map(|v| v * self.feed);
            let mut wet = [0.0; 3];
            for k in 0..m.lines() {
                let late = m.at(k, place);
                if self.voice == FLANGER {
                    let line = &mut self.loops[k];
                    let round = (late.abs() * ms).max(0.08 * ms) as f32;
                    let again = self.damp[k].tick_lp(line.read_cubic(round - 1.0));
                    line.push(send[k] + fb * soften(again, 0.5));
                    wet[k] = line.read_cubic(hold as f32 + (late * ms) as f32);
                } else {
                    let feed = match (self.voice, k) {
                        (ENSEMBLE, 1) => 0.5 * (send[0] + send[1]),
                        (_, k) => send[k.min(1)],
                    } + fb * soften(self.back[k], 0.5);
                    let noise = &mut self.noise[k];
                    let cell = |v: f32| soften(v, grit) + if hiss > 0.0 { noise.white() * hiss } else { 0.0 };
                    let y = self.chips[k].tick(&self.filters, feed, late * 0.001, m.centre * 0.001, cell);
                    self.back[k] = y;
                    wet[k] = y;
                }
                // Pitch shift of a moving delay is the slope of its lateness.
                let slope = (late - self.before[k]) * ms;
                self.before[k] = late;
                if !self.fresh && slope.abs() < 0.5 {
                    let cents = (1731.2 * slope.abs()) as f32;
                    self.detune[0] = self.detune[0].max(cents);
                }
            }
            let sides = match self.voice {
                ENSEMBLE => {
                    // Three copies, left to right. At Width 0 all three are in the middle.
                    let all = (wet[0] + wet[1] + wet[2]) * 0.577;
                    let pan = |a: f32, b: f32| 0.577 * (1.22 * a + wet[1] - 0.22 * b);
                    [all + (pan(wet[0], wet[2]) - all) * wide, all + (pan(wet[2], wet[0]) - all) * wide]
                }
                // Each side gets its own copy and the other one inverted. The sum of both sides
                // cancels most of it, so mono falls back to the original.
                SPACE => [wet[0] - 0.7 * wide * wet[1], wet[1] - 0.7 * wide * wet[0]],
                _ => [wet[0], wet[1]],
            };
            let angle = mix.tick() * std::f32::consts::FRAC_PI_2;
            let (dry_gain, wet_gain) = (angle.cos(), angle.sin() * trim);
            let gain = level.tick();
            let mut out = [0.0; 2];
            for k in 0..2 {
                let (mut a, mut b) = (body[k], low[k]);
                self.dry[k].push(a);
                self.lows[k].push(b);
                if self.voice == FLANGER {
                    (a, b) = (self.dry[k].read(hold), self.lows[k].read(hold));
                }
                out[k] = (b + a * dry_gain + sides[k] * wet_gain) * gain * self.door;
            }
            self.fresh = false;
            (l[i], r[i]) = (out[0], out[1]);

            let mono = |v: [f32; 2]| (0.5 * (v[0] + v[1])).powi(2);
            let both = |v: [f32; 2]| 0.5 * (v[0] * v[0] + v[1] * v[1]);
            for (p, v) in self.power.iter_mut().zip([mono(x), both(x), mono(out), both(out)]) {
                *p += (v - *p) * slow;
            }
            self.acc[0] = self.acc[0].max(x[0].abs().max(x[1].abs()));
            self.acc[1] = self.acc[1].max(sides[0].abs().max(sides[1].abs()) * trim.abs());
            let column = (place * COLUMNS).floor() as i64;
            if column != self.column {
                self.column = column;
                c.viz.push(0, self.acc[0]);
                c.viz.push(1, self.acc[1]);
                self.acc = [0.0; 2];
            }
            // Widest detuning over the last full swing.
            if place.floor() as i64 != self.turn {
                self.turn = place.floor() as i64;
                self.detune = [0.0, self.detune[0]];
            }
        }
        c.viz.set(0, (place - place.floor()) as f32);
        c.viz.set(1, self.detune[0].max(self.detune[1]));
        let ratio = |a: f32, b: f32| 10.0 * ((a + 1e-9) / (b + 1e-9)).log10();
        let [mi, si, mo, so] = self.power;
        c.viz.set(2, if so < 1e-7 { 0.0 } else { (ratio(mo, so) - ratio(mi, si)).clamp(-60.0, 0.0) });
        c.viz.set(3, hz as f32);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "sway",
        name: "Sway",
        kind: Kind::Effect,
        family: Family::Motion,
        tagline: "Chorus, string ensemble, widener and zero-crossing flanger",
        guide: "Use Sway to thicken, widen or animate guitars, keys, pads and synths. Choose the Voice first: Chorus for everyday thickening, Ensemble for lush string-machine movement, Space when it should be wide but not wobble, Flanger for a jet sweep. Then set Depth, Rate and Mix. Watch two meters: detune is the widest pitch wobble in cents (5 to 12 is a natural chorus, over 25 sounds seasick) and mono_loss is what disappears when left and right are summed (better than -3 dB is safe). If mono_loss is large, lower Width or Mix. Keep below holds the bass still; raise it to 150 Hz on bass-heavy parts. For through-zero flanging use Depth above 50 %, Mix at 50 % and a slow Rate, and switch Flip on for the hollow version. Flanger adds 5 ms of latency, the other voices none.",
        params: PARAMS,
        presets: &[
            Preset { name: "String machine", desc: "Three copies chasing each other: turns a plain synth into a string ensemble", values: &[("voice", 1.0), ("rate", 0.6), ("depth", 0.75), ("delay", 5.0), ("mix", 0.7), ("tone", 7000.0)] },
            Preset { name: "Slow poly chorus", desc: "Wide, slow synth chorus in the style of early-eighties polysynths", values: &[("rate", 0.5), ("depth", 0.85), ("delay", 3.5), ("tone", 5600.0), ("grit", 0.2)] },
            Preset { name: "Clean guitar shine", desc: "Bright, shallow chorus that keeps the pick attack", values: &[("rate", 0.9), ("depth", 0.45), ("delay", 6.0), ("tone", 11000.0), ("mix", 0.4), ("grit", 0.0)] },
            Preset { name: "Wide but still", desc: "Adds width to vocals, keys and buses with almost no wobble; folds down to the original in mono", values: &[("voice", 2.0), ("rate", 0.25), ("depth", 0.5), ("delay", 4.0), ("tone", 9000.0), ("mix", 0.45), ("keep_below", 200.0)] },
            Preset { name: "Through zero", desc: "Slow tape-style flange that swells as the copy overtakes the original", values: &[("voice", 3.0), ("rate", 0.08), ("depth", 0.75), ("delay", 3.0), ("feedback", 0.0), ("width", 0.2)] },
            Preset { name: "Jet over four bars", desc: "Resonant flange locked to four bars, for drums and risers", values: &[("voice", 3.0), ("beat", 20.0), ("depth", 0.55), ("delay", 4.0), ("feedback", 0.7), ("tone", 9000.0), ("width", 0.3)] },
            Preset { name: "Vanishing point", desc: "Inverted through-zero flange: the sound hollows out and disappears for an instant", values: &[("voice", 3.0), ("rate", 0.12), ("depth", 0.7), ("delay", 2.5), ("flip", 1.0), ("width", 0.0), ("keep_below", 20.0)] },
            Preset { name: "Vibrato", desc: "Copies only: a deep, lively pitch wobble for keys and guitar", values: &[("rate", 5.0), ("depth", 0.55), ("delay", 4.0), ("width", 0.0), ("mix", 1.0), ("tone", 9000.0)] },
            Preset { name: "Bass thickener", desc: "Gentle chorus on the top of a bass; the low end stays dry and centred", values: &[("rate", 0.35), ("depth", 0.4), ("delay", 7.0), ("tone", 5000.0), ("mix", 0.4), ("keep_below", 220.0), ("grit", 0.35)] },
            Preset { name: "Worn-out box", desc: "Dark, hissy, overloaded chorus with some ring; lo-fi pads and samples", values: &[("rate", 0.7), ("depth", 0.9), ("delay", 9.0), ("feedback", 0.35), ("tone", 2600.0), ("grit", 0.8), ("hiss", 0.45), ("mix", 0.6)] },
            Preset { name: "Hollow pipes", desc: "Short copies fed back upside down: a metallic, tube-like colour for percussion", values: &[("rate", 0.15), ("depth", 0.3), ("delay", 1.2), ("feedback", -0.82), ("tone", 10000.0), ("mix", 0.6)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "position", unit: "", desc: "Place in the swing, 0 to 1." },
            MeterSpec { slot: 1, id: "detune", unit: "cents", desc: "Widest pitch wobble of any copy over the last swing. 5 to 12 is natural, over 25 is seasick." },
            MeterSpec { slot: 2, id: "mono_loss", unit: "dB", desc: "What this effect loses when left and right are summed, compared with the input. 0 is nothing, below -3 is noticeable." },
            MeterSpec { slot: 3, id: "speed", unit: "Hz", desc: "Swings per second right now." },
        ],
        sidechain: false,
        new: || Box::new(Sway::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
