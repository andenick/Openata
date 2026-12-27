//! Breadth: stereo width per range, with what a mono speaker would lose always in view.

mod picture;

use ct_core::{Ctx, Family, Kind, MeterSpec, P, PluginDef, Preset, Processor, params};
use ct_dsp::filter::{Crossover, OnePole, Svf, SvfMode};
use ct_dsp::reverb::Diffuser;
use ct_dsp::util::Ramp;
use ct_ui::Plugin;

params! {
    WIDTH = P::lin("width", "Width", 0.0, 2.0, 1.0).unit(ct_core::Unit::Percent).desc("Overall width. 0 % is mono, 100 % is as it came, 200 % doubles the difference between left and right. The mono sum never changes, only what is lost on top of it.");
    LOW = P::lin("low", "Low", 0.0, 2.0, 1.0).unit(ct_core::Unit::Percent).desc("Width of the low range, multiplied with Width. 0 to 30 % keeps bass and kick centred, which is safer for clubs and vinyl.");
    MID = P::lin("mid", "Mid", 0.0, 2.0, 1.0).unit(ct_core::Unit::Percent).desc("Width of the middle range, multiplied with Width. Widening here is the most audible and costs the most in mono.");
    HIGH = P::lin("high", "High", 0.0, 2.0, 1.0).unit(ct_core::Unit::Percent).desc("Width of the high range, multiplied with Width. 120 to 160 % opens up cymbals and air with little risk.");
    LOW_X = P::hz("low_below", "Low below", 50.0, 800.0, 180.0).desc("Where Low takes over from Mid. The change is gradual, about two octaves wide.");
    HIGH_X = P::hz("high_above", "High above", 1000.0, 12000.0, 4000.0).desc("Where High takes over from Mid. The change is gradual, about two octaves wide.");
    SPREAD = P::pct("spread", "Spread", 0.0).desc("Makes stereo out of what is in the centre by smearing a copy over 12 ms and adding it to one side while taking it from the other. For mono synths, pads and rooms. It cancels completely in mono.");
    OUT = P::db("output", "Output", -24.0, 12.0, 0.0).desc("Level after everything, for matching loudness when comparing: wider always sounds louder.");
    LISTEN = P::choice("listen", "Listen", &["Stereo", "Mono", "Sides"], 0).group("Mono safety").desc("Mono plays both speakers the sum, to hear what a phone or club gets. Sides plays only what mono loses. Set back to Stereo before you export.");
    GUARD = P::toggle("guard", "Guard", false).group("Mono safety").desc("Narrows a range by itself whenever mono would lose more than Most lost. Sound that exists only as a difference between the sides is then nearly silenced.");
    MOST = P::skew("most_lost", "Most lost", 0.3, 12.0, 3.0, 3.0).unit(ct_core::Unit::Db).group("Mono safety").desc("What Guard allows each range to lose in mono. 3 dB is a normal wide mix, 1 dB is very safe.");
}

/// Analysis bands of the picture: centres from 40 Hz, this many octaves apart.
pub(crate) const BANDS: usize = 12;
/// Bands analysed at a quarter of the sample rate: those centred under 1.2 kHz.
const SLOW_BANDS: usize = 7;
pub(crate) const FIRST_HZ: f32 = 40.0;
pub(crate) const STEP_OCT: f32 = 0.8;
/// The corners of the splitting filters sit this far inside, so half the change is at the knob value.
pub(crate) const INSET: f32 = 1.305;
/// Averaging time of the loss readings and of Guard.
const READ_MS: f32 = 300.0;
const GUARD_MS: f32 = 120.0;
const MAX_LOSS: f32 = 40.0;

/// dB a mono sum loses against stereo, from centre and side power.
fn loss_db(mid: f64, side: f64) -> f32 {
    (10.0 * (1.0 + side / mid.max(1e-14)).log10() as f32).clamp(0.0, MAX_LOSS)
}

/// Splits the side signal gently: the parts are what a three-pole cut takes away, so three equal
/// gains give back the input exactly.
struct Split {
    cut_low: [OnePole; 3],
    cut_high: [OnePole; 3],
}
impl Split {
    fn new() -> Self {
        Self { cut_low: std::array::from_fn(|_| OnePole::new()), cut_high: std::array::from_fn(|_| OnePole::new()) }
    }
    /// Input shaped by gains for low, mid and high.
    #[inline]
    fn tick(&mut self, x: f32, g: [f32; 3]) -> f32 {
        let without_low = self.cut_low.iter_mut().fold(x, |x, f| f.tick_both(x).1);
        let without_high = self.cut_high.iter_mut().fold(x, |x, f| f.tick_both(x).0);
        x * g[1] + (g[0] - g[1]) * (x - without_low) + (g[2] - g[1]) * (x - without_high)
    }
}

/// Averages of centre power, side power before and side power after.
type Powers = [f64; 3];

struct Breadth {
    sr: f32,
    split: Split,
    smear: Diffuser,
    /// Keeps Spread out of the bass, where a smeared copy would only pan it.
    smear_cut: Svf,
    /// Exact three-way split of centre, side before and side after, for the readings.
    meter: [Crossover; 3],
    power: [Powers; 3],
    fast: [[f64; 2]; 3],
    total: Powers,
    hold_gain: [f32; 3],
    guard: Ramp,
    listen: [Ramp; 3],
    bank: [[Svf; 3]; BANDS],
    bank_power: [Powers; BANDS],
    /// Running average of four samples for the lower bands.
    sum: [f32; 3],
    step: usize,
    first: bool,
    count: usize,
}

impl Breadth {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            split: Split::new(),
            smear: Diffuser::new(),
            smear_cut: Svf::new(),
            meter: std::array::from_fn(|_| Crossover::new()),
            power: [[0.0; 3]; 3],
            fast: [[0.0; 2]; 3],
            total: [0.0; 3],
            hold_gain: [1.0; 3],
            guard: Ramp::new(0.0),
            listen: std::array::from_fn(|_| Ramp::new(0.0)),
            bank: std::array::from_fn(|_| std::array::from_fn(|_| Svf::new())),
            bank_power: [[0.0; 3]; BANDS],
            sum: [0.0; 3],
            step: 0,
            first: true,
            count: 0,
        }
    }
}

impl Processor for Breadth {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.split.cut_low.iter_mut().chain(&mut self.split.cut_high).for_each(|f| f.prepare(sr));
        self.smear.prepare(sr, &[1.3, 2.3, 3.7, 5.3]);
        self.smear.set_amount(0.55);
        self.smear_cut.prepare(sr);
        self.smear_cut.set(SvfMode::Highpass, 180.0, 0.7, 0.0);
        self.meter.iter_mut().for_each(|m| m.prepare(sr, &[180.0, 4000.0]));
        for (k, row) in self.bank.iter_mut().enumerate() {
            for f in row {
                f.prepare(if k < SLOW_BANDS { sr / 4.0 } else { sr });
                f.set(SvfMode::Bandpass, FIRST_HZ * 2f32.powf(k as f32 * STEP_OCT), 1.8, 0.0);
            }
        }
        self.guard.prepare(sr, 30.0);
        self.listen.iter_mut().for_each(|r| r.prepare(sr, 15.0));
        self.reset();
    }
    fn reset(&mut self) {
        self.split.cut_low.iter_mut().chain(&mut self.split.cut_high).for_each(OnePole::reset);
        self.smear.reset();
        self.smear_cut.reset();
        self.meter.iter_mut().for_each(Crossover::reset);
        self.bank.iter_mut().flatten().for_each(Svf::reset);
        self.power = [[0.0; 3]; 3];
        self.fast = [[0.0; 2]; 3];
        self.total = [0.0; 3];
        self.bank_power = [[0.0; 3]; BANDS];
        self.hold_gain = [1.0; 3];
        (self.sum, self.step) = ([0.0; 3], 0);
        (self.first, self.count) = (true, 0);
    }
    fn tail(&self) -> f32 {
        0.1
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        if self.first || c.any_changed(&[LOW_X, HIGH_X]) {
            let (a, b) = (c.get(LOW_X), c.get(HIGH_X));
            self.split.cut_low.iter_mut().for_each(|f| f.set_freq(a / INSET));
            self.split.cut_high.iter_mut().for_each(|f| f.set_freq(b * INSET));
            self.meter.iter_mut().for_each(|m| m.set_freqs(&[a, b]));
        }
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        self.guard.set_target(on(c.on(GUARD)));
        (0..3).for_each(|k| self.listen[k].set_target(on(c.choice(LISTEN) == k)));
        if self.first {
            self.guard.reset(on(c.on(GUARD)));
            (0..3).for_each(|k| self.listen[k].reset(on(c.choice(LISTEN) == k)));
            self.first = false;
        }
        let coef = |ms: f32| 1.0 - (-1000.0 / (ms as f64 * self.sr as f64)).exp();
        let (slow, quick, glide) = (coef(READ_MS), coef(GUARD_MS), coef(40.0) as f32);
        // Side power allowed per centre power.
        let allowed = 10f64.powf(c.get(MOST) as f64 / 10.0) - 1.0;
        let mut width = c.ramp(WIDTH);
        let mut part = [c.ramp(LOW), c.ramp(MID), c.ramp(HIGH)];
        let (mut spread, mut trim) = (c.ramp(SPREAD), c.ramp_db(OUT));
        for (l, r) in l.iter_mut().zip(r) {
            let (mid, side) = (0.5 * (*l + *r), 0.5 * (*l - *r));
            let w = width.tick();
            let guard = self.guard.tick();
            let mut g: [f32; 3] = std::array::from_fn(|k| w * part[k].tick());
            let smeared = self.smear_cut.tick(self.smear.tick(mid));
            let full = side + spread.tick() * smeared;
            if guard > 0.0 {
                for k in 0..3 {
                    g[k] *= 1.0 + guard * (self.hold_gain[k] - 1.0);
                }
            }
            let new = self.split.tick(full, g);

            // Readings, and what Guard should do. It works from the side as it would be without it.
            let bands = [self.meter[0].tick(mid), self.meter[1].tick(side), self.meter[2].tick(new)];
            for k in 0..3 {
                let p = [bands[0][k], bands[1][k], bands[2][k]].map(|v| v as f64 * v as f64);
                for (acc, v) in self.power[k].iter_mut().zip(p) {
                    *acc += slow * (v - *acc);
                }
                let own = self.hold_gain[k].max(1e-3) as f64;
                let undone = if guard > 0.0 { p[2] / (own * own) } else { p[2] };
                self.fast[k][0] += quick * (p[0] - self.fast[k][0]);
                self.fast[k][1] += quick * (undone - self.fast[k][1]);
                let [m, s] = self.fast[k];
                let want = if s > 1e-12 { (allowed * m / s).sqrt().min(1.0) as f32 } else { 1.0 };
                self.hold_gain[k] += glide * (want - self.hold_gain[k]);
            }
            for (acc, v) in self.total.iter_mut().zip([mid, side, new]) {
                *acc += slow * ((v as f64).powi(2) - *acc);
            }
            // The lower bands of the picture run at a quarter of the rate, on averages of four.
            let now = [mid, side, new];
            for (acc, v) in self.sum.iter_mut().zip(now) {
                *acc += 0.25 * v;
            }
            self.step = (self.step + 1) % 4;
            let from = if self.step == 0 { 0 } else { SLOW_BANDS };
            for (k, (row, power)) in self.bank.iter_mut().zip(&mut self.bank_power).enumerate().skip(from) {
                let (x, a) = if k < SLOW_BANDS { (self.sum, 4.0 * slow) } else { (now, slow) };
                for ((f, acc), x) in row.iter_mut().zip(power).zip(x) {
                    *acc += a * ((f.tick(x) as f64).powi(2) - *acc);
                }
            }
            if self.step == 0 {
                self.sum = [0.0; 3];
            }

            // Only the difference is added, with opposite signs: the sum of the sides stays as it was.
            let change = new - side;
            let stereo = [*l + change, *r - change];
            let t = trim.tick();
            let [a, b, c2]: [f32; 3] = std::array::from_fn(|k| self.listen[k].tick());
            if a == 1.0 {
                (*l, *r) = (stereo[0] * t, stereo[1] * t);
            } else {
                *l = (a * stereo[0] + b * mid + c2 * new) * t;
                *r = (a * stereo[1] + b * mid - c2 * new) * t;
            }
        }
        self.count += l.len();
        if self.count >= (0.015 * self.sr) as usize {
            self.count = 0;
            for k in 0..3 {
                c.viz.set(k, loss_db(self.power[k][0], self.power[k][2]));
                c.viz.set(5 + k, loss_db(self.power[k][0], self.power[k][1]));
            }
            c.viz.set(3, loss_db(self.total[0], self.total[2]));
            c.viz.set(4, loss_db(self.total[0], self.total[1]));
            let deepest = self.hold_gain.iter().fold(1.0f32, |m, v| m.min(*v));
            c.viz.set(8, if c.on(GUARD) { 20.0 * deepest.max(1e-3).log10() } else { 0.0 });
            c.viz.set(9, if self.total[0] + self.total[2] > 1e-9 { 1.0 } else { c.viz.get(9) });
            for (k, p) in self.bank_power.iter().enumerate() {
                // Silence keeps the last shape.
                if p[0] + p[1] + p[2] > 1e-9 {
                    c.viz.set_curve(0, k, loss_db(p[0], p[1]));
                    c.viz.set_curve(1, k, loss_db(p[0], p[2]));
                }
            }
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "breadth",
        name: "Breadth",
        kind: Kind::Effect,
        family: Family::Utility,
        tagline: "Stereo width per range that shows what mono loses",
        guide: "Use Breadth on a group or mix bus to set how wide each range is. It starts neutral. Set Low to 0 to 30 % so the bass stays centred, leave Mid near 100 %, and raise High to 120 to 160 % for openness. Read lost_total: how many dB quieter the sound gets on a mono speaker. Under 2 dB is safe, 3 dB is what two unrelated sides lose, above 5 dB something will vanish. The mono sum itself never changes, so raising width cannot break it, only leave it behind the stereo version. For a mono source Width does nothing; use Spread at 20 to 50 % instead. Compare lost_total with lost_before to see what you added. Turn Guard on to hold every range under Most lost by itself. Match loudness with Output before judging, because wider sounds louder. Set Listen back to Stereo before exporting.",
        params: PARAMS,
        presets: &[
            Preset { name: "Mix bus opener", desc: "Centred bass, untouched middle, a little more air at the sides", values: &[("low", 0.2), ("high", 1.4), ("low_below", 160.0), ("high_above", 4500.0)] },
            Preset { name: "Mono bass only", desc: "Centres everything under about 200 Hz and touches nothing else", values: &[("low", 0.0), ("low_below", 220.0)] },
            Preset { name: "Wide pad", desc: "Big and soft: smeared centre and wide top, kept usable in mono", values: &[("width", 1.3), ("low", 0.4), ("high", 1.3), ("spread", 0.45), ("low_below", 250.0), ("output", -2.0), ("guard", 1.0), ("most_lost", 5.0)] },
            Preset { name: "Stereo from mono", desc: "Gives a mono synth, guitar or sample two sides", values: &[("low", 0.0), ("spread", 0.6), ("low_below", 300.0), ("output", -1.0)] },
            Preset { name: "Drum overheads", desc: "Wider cymbals, narrower toms and kick", values: &[("low", 0.3), ("mid", 0.9), ("high", 1.5), ("low_below", 200.0), ("high_above", 3000.0)] },
            Preset { name: "Club and phone safe", desc: "Guard lets no range lose more than 1.5 dB in mono", values: &[("low", 0.0), ("low_below", 150.0), ("guard", 1.0), ("most_lost", 1.5)] },
            Preset { name: "Tuck it in", desc: "Narrows a part that takes up too much room", values: &[("width", 0.5), ("low", 0.4), ("high", 1.2)] },
            Preset { name: "Mono check", desc: "Plays the mono sum on both speakers; choose another preset to go back", values: &[("listen", 1.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "lost_low", unit: "dB", desc: "What mono loses under Low below, in the output." },
            MeterSpec { slot: 1, id: "lost_mid", unit: "dB", desc: "What mono loses between the two frequencies, in the output." },
            MeterSpec { slot: 2, id: "lost_high", unit: "dB", desc: "What mono loses over High above, in the output." },
            MeterSpec { slot: 3, id: "lost_total", unit: "dB", desc: "How much quieter the output gets when both sides are summed to mono. 0 is mono, 3 is two unrelated sides, 40 means nothing is left." },
            MeterSpec { slot: 4, id: "lost_before", unit: "dB", desc: "The same for the input, to see what Breadth added or saved." },
            MeterSpec { slot: 8, id: "guard_narrows", unit: "dB", desc: "How far Guard turns down the sides in the range it works on most, 0 or negative." },
        ],
        sidechain: false,
        new: || Box::new(Breadth::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
