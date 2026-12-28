//! Lantern: a reverb whose tail climbs in pitch, with swells that hide the attack.

mod climb;
mod picture;
mod tank;

use climb::Climb;
use ct_core::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::dynamics::TransientDetector;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::reverb::Decay;
use ct_dsp::spectral::SpectrumAnalyzer;
use ct_dsp::util::{db_to_lin, fast_tanh, lin_to_db, mix_equal_power, smoothstep};
use ct_ui::Plugin;
use tank::Tank;

const SEMIS: [f32; 7] = [-12.0, -5.0, 5.0, 7.0, 12.0, 19.0, 24.0];

params! {
    DECAY = P::skew("decay", "Decay", 0.5, 30.0, 5.0, 5.0).unit(Unit::Sec).desc("How long each note glows, to 60 dB down. 3 seconds is a halo, 10 and more an ambient bed. Loudness stays about the same.");
    INTERVAL = P::choice("interval", "Interval", &["Octave down", "Fourth down", "Fourth up", "Fifth up", "Octave up", "Octave + fifth", "Two octaves"], 4).desc("How far the tail moves each time it is raised. Octave up is the classic shimmer. Fifths and fourths turn single notes into chords.");
    AMOUNT = P::pct("amount", "Amount", 0.5).desc("Balance from plain reverb to raised reverb. A third is a sheen, two thirds and up is a choir above the note.");
    SWELL = P::skew("swell", "Swell", 0.0, 4000.0, 600.0, 90.0).unit(Unit::Ms).desc("Fades each new note into the reverb over this time, so the tail blooms without a pluck in front. Fast playing shortens it so notes still get through. The dry sound is not changed.");
    DAMP = P::pct("damping", "Damping", 0.45).desc("Softens the highs, more with every climb. Low is icy, high is warm and stops the shimmer from getting shrill.");
    MOTION = P::pct("motion", "Motion", 0.4).desc("Slow drift in the tail. Hides metallic ringing and adds a gentle chorus when high.");
    DUCK = P::lin("duck", "Duck", 0.0, 24.0, 4.0).unit(Unit::Db).desc("How far the tail steps back while you play. It rises again in the gaps.");
    MIX = P::pct("mix", "Mix", 0.38).desc("Balance of dry and reverb. Use 100 % on a return track, or for pads made only of tail.");
    CLIMB = P::pct("climb", "Climb", 0.6).group("Climb").desc("How much of the raised sound is raised again. At zero it goes up once, at 100 % it keeps going until it leaves hearing.");
    SECOND = P::choice("second", "Second", &["Off", "Octave down", "Fourth down", "Fourth up", "Fifth up", "Octave up", "Octave + fifth", "Two octaves"], 0).group("Climb").desc("A second interval next to the first. Octave with a fifth gives an organ-like stack.");
    BLEND = P::pct("blend", "Blend", 0.4).group("Climb").desc("Share of the second interval when it is on. 0 % is only the first, 100 % only the second.");
    DETUNE = P::lin("detune", "Detune", 0.0, 30.0, 7.0).unit(Unit::Cents).group("Climb").desc("Pulls the raised sound apart, flat on the left and sharp on the right. Up to 10 cents widens, more turns sour.");
    SIZE = P::pct("size", "Size", 0.7).group("Space").desc("Size of the space. Small sounds closer and more coloured, large smoother and slower.");
    LOWCUT = P::hz("low_cut", "Low cut", 20.0, 1000.0, 180.0).group("Space").desc("Takes lows out of the reverb only, so the bed stays off the bass.");
    RETURN = P::skew("duck_return", "Duck return", 40.0, 3000.0, 400.0, 450.0).unit(Unit::Ms).group("Space").desc("How long the tail takes to rise again after you stop playing.");
    HOLD = P::toggle("hold", "Hold", false).group("Space").desc("Keeps the current tail sounding for ever and lets nothing new in. Play over it.");
}

/// The sonogram: eight octaves in steps of a minor third, newest column first.
pub const ROWS: usize = 32;
pub const COLUMNS: usize = viz::HIST / (ROWS / viz::HISTS);
pub const COLUMN_S: f32 = 0.055;
pub const FLOOR_HZ: f32 = 27.5;

mod slot {
    pub const DUCK: usize = 0;
    pub const WET: usize = 1;
    pub const SWELL: usize = 2;
    pub const ROOT: usize = 3;
    pub const LIFT: usize = 4;
}

fn second_semis(choice: usize) -> Option<f32> {
    choice.checked_sub(1).map(|k| SEMIS[k.min(6)])
}
/// Highest frequency that is raised again.
fn top_hz(damping: f32) -> f32 {
    15_000.0 * 0.075f32.powf(damping)
}

struct Lantern {
    sr: f32,
    send: [DelayLine; 2],
    onset: TransientDetector,
    /// Seconds since the last attack; the send opens along it.
    since: f32,
    /// Length of the current swell in seconds: shorter than the knob when notes come faster.
    rise_s: f32,
    open: f32,
    first: Tank<32>,
    second: Tank<16>,
    climb: [Climb; 2],
    last: [f32; 2],
    low: [Svf; 2],
    dry_env: f32,
    wet_env: f32,
    sum: [f32; 2],
    duck_db: f32,
    duck: f32,
    spectrum: SpectrumAnalyzer,
    source: SpectrumAnalyzer,
    /// Seconds since the picture's last column, and whether its source has been looked at since.
    column: f32,
    looked: bool,
}

impl Lantern {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            send: [DelayLine::new(), DelayLine::new()],
            onset: TransientDetector::new(),
            since: 1e3,
            rise_s: 0.004,
            open: 1.0,
            first: Tank::new(1.0),
            second: Tank::new(1.17),
            climb: [Climb::new(0), Climb::new(1)],
            last: [0.0; 2],
            low: [Svf::new(), Svf::new()],
            dry_env: 0.0,
            wet_env: 0.0,
            sum: [0.0; 2],
            duck_db: 0.0,
            duck: 1.0,
            spectrum: SpectrumAnalyzer::new(),
            source: SpectrumAnalyzer::new(),
            column: 0.0,
            looked: true,
        }
    }
    /// Full effect until the source is 3 dB under the tail, none once it is 15 dB under.
    fn duck_goal(&mut self, depth: f32, return_ms: f32, n: usize) -> f32 {
        let k = |ms: f32| 1.0 - (-(n as f32) / (ms * 0.001 * self.sr)).exp();
        let [dry, wet] = self.sum.map(|v| v / 32.0);
        self.sum = [0.0; 2];
        self.dry_env += (dry - self.dry_env) * k(if dry > self.dry_env { 3.0 } else { 35.0 });
        self.wet_env += (wet - self.wet_env) * k(60.0);
        let (d, w) = (0.5 * lin_to_db(self.dry_env.max(1e-12)), 0.5 * lin_to_db(self.wet_env.max(1e-12)));
        let active = smoothstep(((d - w + 15.0) / 12.0).clamp(0.0, 1.0)) * smoothstep(((d + 72.0) / 18.0).clamp(0.0, 1.0));
        let goal = -depth * active;
        self.duck_db += (goal - self.duck_db) * k(if goal < self.duck_db { 9.0 } else { return_ms / 2.3 });
        db_to_lin(self.duck_db)
    }
    fn publish(&mut self, c: &Ctx) {
        self.column += c.n as f32 / self.sr;
        // One transform at a time: the source is looked at half a column after the tail.
        if self.column > 0.5 * COLUMN_S && !self.looked {
            self.looked = true;
            self.find_root(c);
        }
        if self.column < COLUMN_S {
            return;
        }
        self.column -= COLUMN_S;
        self.looked = false;
        self.spectrum.update(200.0);
        let edge = |k: f32| FLOOR_HZ * 2f32.powf(k / 4.0);
        for k in 0..ROWS {
            let db = self.spectrum.level_between(edge(k as f32), edge(k as f32 + 1.0)) + 3.0 * (edge(k as f32) / 440.0).log2();
            c.viz.push(k / (ROWS / viz::HISTS), ((db + 60.0) / 28.0).clamp(0.0, 1.0));
        }
    }
    /// The loudest partial of the source above Low cut is where the ladder in the picture starts.
    fn find_root(&mut self, c: &Ctx) {
        self.source.update(200.0);
        let l = &self.source.levels_db()[..];
        // At very low sample rates 1500 Hz is past the last bin.
        let bin = |hz: f32| ((hz / self.source.bin_hz(1)) as usize).min(l.len() - 1);
        let (from, to) = (bin(c.get(LOWCUT).max(60.0)), bin(1500.0));
        let best = (from..to).max_by(|&a, &b| l[a].total_cmp(&l[b])).unwrap_or(from);
        if l[best] > -60.0 {
            c.viz.set(slot::ROOT, self.source.bin_hz(best));
        }
    }
}

impl Processor for Lantern {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.send.iter_mut().for_each(|d| d.prepare(sr, 12.0));
        self.onset.prepare(sr);
        self.onset.set_sensitivity(5.0, -55.0);
        self.first.prepare(sr);
        self.second.prepare(sr);
        self.climb.iter_mut().for_each(|c| c.prepare(sr));
        self.low.iter_mut().for_each(|f| f.prepare(sr));
        let n = ((sr / 48_000.0 * 4096.0) as usize).next_power_of_two();
        self.spectrum.prepare(sr, n);
        self.source.prepare(sr, n);
        self.reset();
    }
    fn reset(&mut self) {
        self.send.iter_mut().for_each(DelayLine::reset);
        self.onset.reset();
        (self.since, self.open, self.last) = (1e3, 1.0, [0.0; 2]);
        self.first.reset();
        self.second.reset();
        self.climb.iter_mut().for_each(Climb::reset);
        self.low.iter_mut().for_each(Svf::reset);
        (self.dry_env, self.wet_env, self.sum, self.duck_db, self.duck, self.column) = (0.0, 0.0, [0.0; 2], 0.0, 1.0, 0.0);
        self.looked = true;
        self.spectrum.reset();
        self.source.reset();
    }
    fn tail(&self) -> f32 {
        30.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (decay, damp) = (c.get(DECAY), c.get(DAMP));
        let d = Decay {
            low_s: 0.85 * decay,
            mid_s: decay,
            high_s: (decay * 0.08f32.powf(damp)).max(0.1),
            low_hz: 200.0,
            high_hz: 5000.0,
        };
        let (size, motion, hold) = (c.get(SIZE), c.get(MOTION), c.on(HOLD));
        self.first.set(size, d, motion, hold, c.n);
        self.second.set((size + 0.06).min(1.0), d, motion, hold, c.n);
        self.climb[0].set(Some(SEMIS[c.choice(INTERVAL).min(6)]), c.get(DETUNE), top_hz(damp));
        // The same interval twice would add up in step and could make the loop grow.
        let two = second_semis(c.choice(SECOND)).filter(|t| *t != SEMIS[c.choice(INTERVAL).min(6)]);
        self.climb[1].set(two, c.get(DETUNE), top_hz(damp));
        if c.changed(LOWCUT) {
            self.low.iter_mut().for_each(|f| f.set(SvfMode::Highpass, c.get(LOWCUT), 0.707, 0.0));
        }
        let fixed_mix = (!c.changed(MIX)).then(|| mix_equal_power(c.get(MIX)));
        let goal = self.duck_goal(c.get(DUCK), c.get(RETURN), c.n);
        let glide = (goal - self.duck) / c.n as f32;
        let swell = c.get(SWELL) * 0.001;
        let (mut mix, mut amount, mut again, mut blend) = (c.ramp(MIX), c.ramp(AMOUNT), c.ramp(CLIMB), c.ramp(BLEND));
        let fixed_amount = (!c.changed(AMOUNT)).then(|| mix_equal_power(c.get(AMOUNT)));
        let look = (0.009 * self.sr) as usize;
        let close = 250.0 / self.sr;
        for (l, r) in l.iter_mut().zip(r) {
            // The send runs 9 ms late, so the gate is shut by the time the attack gets there.
            self.send[0].push(*l);
            self.send[1].push(*r);
            self.since += 1.0 / self.sr;
            if self.onset.tick(0.5 * (*l + *r)).onset && swell > 0.004 {
                // Notes that follow quickly get a swell that fits between them, or nothing would pass.
                self.rise_s = swell.min(0.8 * self.since.max(0.06));
                self.since = -0.012;
            }
            let rise = if self.since < 0.0 { 0.0 } else { smoothstep((self.since / self.rise_s.min(swell).max(0.004)).min(1.0)) };
            self.open += (rise - self.open).clamp(-close, close);
            let x = [self.send[0].read(look) * self.open, self.send[1].read(look) * self.open];
            let plain = self.first.tick(x);
            let g = 0.92 * again.tick();
            let up = [plain[0] + g * self.last[0], plain[1] + g * self.last[1]];
            let a = self.climb[0].tick(up);
            let b = self.climb[1].tick(up);
            // Equal power between the two intervals, and all of the first when it is alone.
            let share = if two.is_some() { blend.tick().clamp(0.0, 1.0) } else { 0.0 };
            let (ga, gb) = ((1.0 - share).sqrt(), share.sqrt());
            let raised = [0, 1].map(|k| 1.5 * fast_tanh((ga * a[k] + gb * b[k]) / 1.5));
            self.last = self.second.tick(raised);
            let (keep, add) = fixed_amount.unwrap_or_else(|| mix_equal_power(amount.tick()));
            let w = [0, 1].map(|k| self.low[k].tick(plain[k] * keep + self.last[k] * add * 1.2));
            self.duck += glide;
            self.sum[0] += 0.5 * (*l * *l + *r * *r);
            self.sum[1] += 0.5 * (w[0] * w[0] + w[1] * w[1]);
            self.spectrum.push(0.5 * (w[0] + w[1]) * self.duck);
            self.source.push(0.5 * (*l + *r));
            let (dry, wet) = fixed_mix.unwrap_or_else(|| mix_equal_power(mix.tick()));
            *l = *l * dry + w[0] * wet * self.duck;
            *r = *r * dry + w[1] * wet * self.duck;
        }
        self.publish(c);
        c.viz.set(slot::DUCK, self.duck_db.min(0.0));
        c.viz.set(slot::WET, 0.5 * lin_to_db(self.wet_env.max(1e-9)));
        c.viz.set(slot::SWELL, self.open);
        c.viz.set(slot::LIFT, c.get(AMOUNT));
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "lantern",
        name: "Lantern",
        kind: Kind::Effect,
        family: Family::Space,
        tagline: "Shimmer reverb: tails that climb in pitch, and swells",
        guide: "Use Lantern to put a glowing bed over guitar, piano, voice or synths. Set Decay (4 to 8 s) and Amount (40 to 60 %) first, then Interval: Octave up is safe on any chord, fifths and fourths suit single notes and open chords because every climb stacks another one. Raise Swell to 200 ms or more so the attack disappears from the tail. If it gets shrill, raise Damping before lowering Amount. Climb sets whether the sound goes up once or keeps going. Keep it off busy bass parts, or raise Low cut to 300 Hz. As an insert start at Mix 35 %; use 100 % on a return.",
        params: PARAMS,
        presets: &[
            Preset { name: "Guitar halo", desc: "Classic octave shimmer behind clean guitar or piano", values: &[("decay", 5.5), ("amount", 0.5), ("swell", 120.0), ("damping", 0.5), ("mix", 0.4), ("duck", 5.0)] },
            Preset { name: "Just a sheen", desc: "Ordinary hall with a little light on top, for vocals and keys", values: &[("decay", 2.6), ("amount", 0.25), ("climb", 0.2), ("swell", 30.0), ("damping", 0.55), ("mix", 0.28), ("duck", 6.0)] },
            Preset { name: "Bowed clouds", desc: "Every note fades in like a string section; no attack left", values: &[("decay", 9.0), ("swell", 1400.0), ("amount", 0.45), ("mix", 0.8), ("duck", 0.0), ("motion", 0.55), ("size", 1.0)] },
            Preset { name: "Organ stack", desc: "Octaves and fifths pile up into an organ-like chord", values: &[("interval", 4.0), ("second", 6.0), ("blend", 0.45), ("amount", 0.65), ("climb", 0.35), ("decay", 4.5), ("detune", 4.0), ("damping", 0.55)] },
            Preset { name: "Rising fifths", desc: "Each repeat a fifth higher, for single notes and drones", values: &[("interval", 3.0), ("climb", 0.95), ("amount", 0.7), ("decay", 7.0), ("damping", 0.4), ("mix", 0.45)] },
            Preset { name: "Undertow", desc: "The tail sinks an octave at a time; dark bed for sound design", values: &[("interval", 0.0), ("climb", 0.6), ("amount", 0.6), ("decay", 8.0), ("low_cut", 40.0), ("damping", 0.7), ("mix", 0.45), ("detune", 12.0)] },
            Preset { name: "Ice", desc: "Bright two-octave glass over sparse, high material", values: &[("interval", 6.0), ("amount", 0.55), ("climb", 0.1), ("damping", 0.1), ("decay", 6.0), ("low_cut", 400.0), ("swell", 200.0), ("mix", 0.35)] },
            Preset { name: "Only the glow", desc: "Fully wet bed for a return track or a pad made from any sound", values: &[("mix", 1.0), ("decay", 9.0), ("swell", 300.0), ("duck", 0.0), ("amount", 0.55), ("second", 4.0), ("blend", 0.25), ("size", 1.0), ("motion", 0.6)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: slot::DUCK, id: "duck", unit: "dB", desc: "How far the tail is pulled down right now. 0 means it is fully up." },
            MeterSpec { slot: slot::WET, id: "reverb_level", unit: "dB", desc: "RMS level of the reverb before Duck and Mix." },
            MeterSpec { slot: slot::SWELL, id: "send_open", unit: "", desc: "Swell gate into the reverb: 0 at an attack, 1 when fully open." },
        ],
        sidechain: false,
        new: || Box::new(Lantern::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
