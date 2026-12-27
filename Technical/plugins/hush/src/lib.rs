//! Hush: a de-esser that listens to balance, not level.

mod picture;

use ct_core::{Ctx, Family, Kind, MeterSpec, P, PluginDef, Preset, Processor, Unit, params};
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::util::{Ramp, db_to_lin};
use ct_ui::Plugin;

params! {
    AMOUNT = P::db("amount", "Amount", 0.0, 24.0, 8.0).desc("The most an ess is turned down. 4 to 8 dB sounds natural on a voice; above 12 dB a singer starts to lisp.");
    THRESH = P::db("threshold", "Threshold", -36.0, 0.0, -11.0).desc("How much of the sound must be ess before anything happens, compared with the whole sound. It does not depend on level, so whispers and shouts are treated alike. Lower catches more.");
    FREQ = P::hz("frequency", "Frequency", 1500.0, 16000.0, 7000.0).desc("Centre of the harsh sound. Esses sit at 5 to 7 kHz for low voices, 7 to 10 kHz for high ones; harsh guitars and cymbals at 2 to 4 kHz.");
    WIDTH = P::skew("width", "Width", 0.4, 4.0, 1.5, 1.6).unit(Unit::None).desc("How wide a range is heard and turned down, in octaves. 1 to 2 octaves covers most esses; narrow it for a whistle.");
    SPEED = P::skew("release", "Release", 5.0, 400.0, 50.0, 35.0).unit(Unit::Ms).desc("How long the high range stays down after an ess. Short keeps the next vowel bright, long is smoother on breathy voices and cymbals.");
    MODE = P::choice("mode", "Turn down", &["Band", "Above", "All"], 0).desc("Band dips only the range around Frequency. Above lowers everything from there up, for a softer top. All lowers the whole sound during an ess, which never changes its tone.");
    LISTEN = P::choice("listen", "Listen", &["Output", "Detector", "Taken off"], 0).desc("Detector plays the range being watched: tune Frequency until the esses are loudest. Taken off should contain esses and no words. Set back to Output before you export.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blends the treated sound with the original, both in time with each other.");
    AHEAD = P::toggle("look_ahead", "Look ahead", true).group("Detector").desc("Turns down 3 ms before the ess, so its sharp start is caught too. Switch off for live monitoring: the delay then drops to zero.");
    LINK = P::pct("link", "Link", 1.0).group("Detector").desc("At 100 % both sides are turned down together and the image stays put. At 0 % each side is judged alone, for two voices panned apart.");
    FLOOR = P::db("floor", "Ignore below", -90.0, -20.0, -60.0).group("Detector").desc("Sound quieter than this is left alone, so breaths, hiss and room noise between phrases are not treated as esses.");
}

const AHEAD_MS: f32 = 3.0;
/// Reduction reaches Amount this far over the threshold.
pub(crate) const KNEE_DB: f32 = 6.0;
/// Seconds of history in the picture.
pub(crate) const SPAN_S: f32 = 4.0;
/// Lowest detector reading, in dB of the whole.
pub(crate) const LOWEST: f32 = -36.0;

/// Reduction in dB for a detector reading `over` dB above the threshold.
pub(crate) fn reduction(over: f32, amount: f32) -> f32 {
    let t = (over / KNEE_DB).clamp(0.0, 1.0);
    amount * t * t * (3.0 - 2.0 * t)
}
/// Q of a band with these many octaves between its half-power points.
pub(crate) fn band_q(octaves: f32) -> f32 {
    let r = 2f32.powf(octaves);
    r.sqrt() / (r - 1.0)
}
/// Corner of the shelf: the lower edge of the band.
pub(crate) fn corner(freq: f32, octaves: f32) -> f32 {
    freq * 2f32.powf(-0.5 * octaves)
}

/// One side: what the detector hears and what the gain acts on.
struct Side {
    line: DelayLine,
    /// Two in a row for the detector, so that vowels hardly reach it.
    watch: [Svf; 2],
    /// Keeps rumble and thumps out of "the whole sound".
    rumble: Svf,
    band: Svf,
    shelf: Svf,
    /// Fast power readings: the watched band and the whole.
    part: f64,
    whole: f64,
    /// Current reduction, dB.
    down: f32,
}

struct Hush {
    sr: f32,
    side: [Side; 2],
    ahead: usize,
    /// 0 = no look-ahead, 1 = full.
    lead: Ramp,
    mode: [Ramp; 3],
    listen: [Ramp; 3],
    first: bool,
    /// Picture: samples and highest readings in the current point.
    count: usize,
    share: f32,
    dip: f32,
    /// Deepest reduction in each of the last four half seconds.
    deep: [f32; 4],
    age: usize,
}

impl Hush {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            side: std::array::from_fn(|_| Side {
                line: DelayLine::new(),
                watch: std::array::from_fn(|_| Svf::new()),
                rumble: Svf::new(),
                band: Svf::new(),
                shelf: Svf::new(),
                part: 0.0,
                whole: 0.0,
                down: 0.0,
            }),
            ahead: 144,
            lead: Ramp::new(1.0),
            mode: std::array::from_fn(|_| Ramp::new(0.0)),
            listen: std::array::from_fn(|_| Ramp::new(0.0)),
            first: true,
            count: 0,
            share: LOWEST,
            dip: 0.0,
            deep: [0.0; 4],
            age: 0,
        }
    }
    fn ahead_samples(sr: f32) -> usize {
        (AHEAD_MS * 0.001 * sr).round() as usize
    }
}

impl Processor for Hush {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.ahead = Self::ahead_samples(sr);
        for s in &mut self.side {
            s.line = DelayLine::with_capacity(self.ahead + 4);
            for f in s.watch.iter_mut().chain([&mut s.rumble, &mut s.band, &mut s.shelf]) {
                f.prepare(sr);
            }
            s.rumble.set(SvfMode::Highpass, 120.0, 0.7, 0.0);
        }
        self.lead.prepare(sr, 15.0);
        self.mode.iter_mut().chain(&mut self.listen).for_each(|r| r.prepare(sr, 15.0));
        self.reset();
    }
    fn reset(&mut self) {
        for s in &mut self.side {
            s.line.reset();
            for f in s.watch.iter_mut().chain([&mut s.rumble, &mut s.band, &mut s.shelf]) {
                f.reset();
            }
            (s.part, s.whole, s.down) = (0.0, 0.0, 0.0);
        }
        self.first = true;
        (self.count, self.share, self.dip) = (0, LOWEST, 0.0);
        (self.deep, self.age) = ([0.0; 4], 0);
    }
    fn latency(&self) -> usize {
        self.ahead
    }
    fn latency_for(&self, p: &dyn Fn(usize) -> f32) -> usize {
        if p(AHEAD) >= 0.5 { Self::ahead_samples(self.sr) } else { 0 }
    }
    fn tail(&self) -> f32 {
        0.05
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        if self.first || c.any_changed(&[FREQ, WIDTH]) {
            let (f, w) = (c.get(FREQ), c.get(WIDTH));
            for s in &mut self.side {
                s.watch.iter_mut().for_each(|b| b.set(SvfMode::Bandpass, f, 0.8 * band_q(w), 0.0));
                s.band.set(SvfMode::Bandpass, f, band_q(w), 0.0);
                s.shelf.set(SvfMode::Highpass, corner(f, w), std::f32::consts::FRAC_1_SQRT_2, 0.0);
            }
        }
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        self.lead.set_target(on(c.on(AHEAD)));
        for k in 0..3 {
            self.mode[k].set_target(on(c.choice(MODE) == k));
            self.listen[k].set_target(on(c.choice(LISTEN) == k));
        }
        if self.first {
            self.lead.reset(on(c.on(AHEAD)));
            for k in 0..3 {
                self.mode[k].reset(on(c.choice(MODE) == k));
                self.listen[k].reset(on(c.choice(LISTEN) == k));
            }
            self.first = false;
        }
        let coef = |ms: f32| 1.0 - (-1000.0 / (ms * self.sr)).exp();
        let (fast, attack, release) = (coef(2.5) as f64, coef(0.7), coef(c.get(SPEED)));
        let (amount, thresh, link) = (c.get(AMOUNT), c.get(THRESH), c.get(LINK) as f64);
        let floor = c.get(FLOOR);
        let mut mix = c.ramp(MIX);
        let per_point = (SPAN_S * self.sr / ct_core::viz::HIST as f32) as usize;
        for (l, r) in l.iter_mut().zip(r) {
            let x = [*l, *r];
            let mut heard = [0.0f32; 2];
            for (k, s) in self.side.iter_mut().enumerate() {
                let [a, b] = &mut s.watch;
                heard[k] = b.tick(a.tick(x[k]));
                let whole = s.rumble.tick(x[k]) as f64;
                s.part += fast * ((heard[k] as f64).powi(2) - s.part);
                s.whole += fast * (whole * whole - s.whole);
            }
            let power = [[self.side[0].part, self.side[0].whole], [self.side[1].part, self.side[1].whole]];
            let lead = self.lead.tick();
            let mode: [f32; 3] = std::array::from_fn(|k| self.mode[k].tick());
            let listen: [f32; 3] = std::array::from_fn(|k| self.listen[k].tick());
            let m = mix.tick();
            let mut out = [0.0f32; 2];
            for (k, s) in self.side.iter_mut().enumerate() {
                let part = power[k][0] + link * power[1 - k][0];
                let whole = power[k][1] + link * power[1 - k][1];
                let mut share = LOWEST;
                let mut want = 0.0;
                if whole > 1e-12 {
                    share = (10.0 * (part / whole).max(1e-6).log10() as f32).clamp(LOWEST, 0.0);
                    // Fades out over the 6 dB below the floor.
                    let level = 10.0 * (whole / (1.0 + link)).log10() as f32 + 3.0;
                    let audible = ((level - floor) / 6.0 + 1.0).clamp(0.0, 1.0);
                    want = reduction(share - thresh, amount) * audible;
                    share = LOWEST + (share - LOWEST) * audible;
                }
                // Letting go aims a little past the goal, so that it ends instead of fading for ever.
                s.down = if want > s.down { s.down + attack * (want - s.down) } else { (s.down + release * (want - 1.0 - s.down)).max(want) };
                self.share = self.share.max(share);
                self.dip = self.dip.max(s.down);

                s.line.push(x[k]);
                let mut dry = 0.0;
                if lead > 0.0 {
                    dry += lead * s.line.read(self.ahead);
                }
                if lead < 1.0 {
                    dry += (1.0 - lead) * x[k];
                }
                // Each mode adds a filtered part of the sound times how much it should lose, so
                // zero reduction adds exactly nothing.
                let band = s.band.tick(dry);
                let top = s.shelf.tick_multi(dry);
                let mut change = 0.0;
                if s.down > 0.0 {
                    let g = db_to_lin(-s.down);
                    if mode[0] > 0.0 {
                        change += mode[0] * (g - 1.0) * band;
                    }
                    if mode[1] > 0.0 {
                        change += mode[1] * ((g - 1.0) * top.hp + (g.sqrt() - 1.0) * top.bp);
                    }
                    change += mode[2] * (g - 1.0) * dry;
                }
                let wet = dry + change * m;
                out[k] = if listen[0] == 1.0 { wet } else { listen[0] * wet + listen[1] * heard[k] - listen[2] * change * m };
            }
            [*l, *r] = out;

            self.count += 1;
            if self.count >= per_point {
                c.viz.push(0, self.share - LOWEST);
                c.viz.push(1, self.dip);
                self.age += 1;
                if self.age * per_point >= self.sr as usize / 2 {
                    self.deep.rotate_right(1);
                    (self.deep[0], self.age) = (0.0, 0);
                }
                self.deep[0] = self.deep[0].max(self.dip);
                c.viz.set(0, self.dip);
                c.viz.set(1, self.deep.iter().fold(0.0, |m, v| v.max(m)));
                c.viz.set(2, self.share);
                c.viz.set(3, 1.0);
                (self.count, self.share, self.dip) = (0, LOWEST, 0.0);
            }
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "hush",
        name: "Hush",
        kind: Kind::Effect,
        family: Family::Dynamics,
        tagline: "De-esser that works the same at any volume",
        guide: "Use Hush on a voice after its equaliser and compressor, or on cymbals and bright guitars. Set Listen to Detector and move Frequency until esses are loudest and vowels faint. Back on Output, lower Threshold until deepest_recent moves on every ess and stays at 0 on vowels. Then set Amount: 4 to 8 dB is natural, past 12 dB the singer lisps; if that happens reduce Amount rather than raising Threshold. Check with Listen on Taken off: it should contain esses and no words. The detector compares the ess range with the whole sound, so no adjustment is needed when the level changes. Use Above for a voice that is bright all over, All when any change of tone is audible, and longer Release for cymbals. Set Listen back to Output before exporting.",
        params: PARAMS,
        presets: &[
            Preset { name: "Lead vocal", desc: "Natural control of esses in a sung or rapped lead", values: &[("amount", 8.0), ("threshold", -11.0), ("frequency", 7000.0), ("width", 1.6)] },
            Preset { name: "High voice", desc: "Sits higher and a little narrower for bright voices", values: &[("amount", 8.0), ("threshold", -12.0), ("frequency", 8800.0), ("width", 1.3), ("release", 30.0)] },
            Preset { name: "Low voice and speech", desc: "Lower range for podcasts, narration and deep voices", values: &[("amount", 7.0), ("threshold", -12.0), ("frequency", 5600.0), ("width", 1.6), ("release", 45.0)] },
            Preset { name: "Backing vocals tight", desc: "Strong, so that stacked esses do not pile up behind the lead", values: &[("amount", 14.0), ("threshold", -15.0), ("frequency", 7200.0), ("width", 2.2), ("release", 60.0)] },
            Preset { name: "Hi-hat tamer", desc: "For drum loops and buses whose hats stick out", values: &[("amount", 6.0), ("threshold", -14.0), ("frequency", 9500.0), ("width", 2.5), ("release", 80.0), ("mode", 1.0)] },
            Preset { name: "Harsh guitar", desc: "Catches the biting 3 kHz range only when it takes over", values: &[("amount", 6.0), ("threshold", -7.0), ("frequency", 3000.0), ("width", 1.2), ("release", 90.0)] },
            Preset { name: "Whistle catcher", desc: "Very narrow; tune Frequency to a whistling ess or resonance", values: &[("amount", 15.0), ("threshold", -14.0), ("frequency", 7600.0), ("width", 0.4), ("release", 25.0)] },
            Preset { name: "Whole voice ducking", desc: "Turns everything down for a moment, like riding the fader by hand", values: &[("amount", 5.0), ("threshold", -11.0), ("frequency", 7000.0), ("width", 1.8), ("release", 50.0), ("mode", 2.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "turned_down", unit: "dB", desc: "How far the harsh range is turned down right now." },
            MeterSpec { slot: 1, id: "deepest_recent", unit: "dB", desc: "Deepest reduction of the last two seconds. Should move on esses and rest at 0 on vowels." },
            MeterSpec { slot: 2, id: "ess_share", unit: "dB", desc: "The watched range compared with the whole sound, -36 to 0. Compare it with Threshold." },
        ],
        sidechain: false,
        new: || Box::new(Hush::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
