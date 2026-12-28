//! Places: a convolution reverb whose impulse responses are rendered, not recorded, so any two can
//! meet halfway.

pub mod conv;
mod picture;
pub mod place;

use conv::Convolver;
use ct_core::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::{Svf, SvfMode, TiltEq};
use ct_dsp::util::{db_to_lin, lin_to_db, mix_equal_power, smoothstep, time_coef};
use ct_ui::Plugin;
use place::{Builder, LONGEST_S, Spec, settle};

const NAMES: &[&str] = &[
    "Wooden room", "Tiled room", "Concert hall", "Cathedral", "Steel plate", "Thin foil", "Spring tank", "Glass bells", "Rain", "Bloom",
];

params! {
    IR_A = P::choice("place_a", "Place A", NAMES, 2).desc("The space at the left end of Morph. Rooms and halls are natural, plate, foil and spring are classic devices, the last three exist nowhere.");
    IR_B = P::choice("place_b", "Place B", NAMES, 4).desc("The space at the right end of Morph.");
    MORPH = P::pct("morph", "Morph", 0.0).desc("Moves from place A to place B. In between, decay, tone and arrival meet halfway, so you hear one new space and not two at once.");
    SIZE = P::log("size", "Size", 0.25, 4.0, 1.0).unit(Unit::Percent).desc("Scales the space without changing how long it rings; 100 % is natural. Reflections spread out, springs get longer, bells get lower.");
    DECAY = P::log("decay", "Decay", 0.2, 5.0, 1.0).unit(Unit::Percent).desc("Shortens or stretches the ringing; 100 % is natural for the place. The time in seconds is shown in the picture.");
    PRE = P::skew("pre_delay", "Pre-delay", 0.0, 250.0, 40.0, 0.0).unit(Unit::Ms).desc("Gap before the place answers. 20 to 60 ms keeps words and attacks clear of it.");
    TONE = P::bipolar("tone", "Tone", 0.0).desc("Tilts the reverb. Left is warm and distant, right is bright and close.");
    MIX = P::pct("mix", "Mix", 0.28).desc("Balance of dry and reverb. Use 100 % on a return track.");
    BUILD = P::skew("build", "Build-up", 0.0, 2000.0, 250.0, 0.0).unit(Unit::Ms).group("Shape").desc("Lets the reverb swell instead of starting at once. Short values soften the attack, long ones make a wave after each note.");
    CUT = P::skew("cut_off", "Cut-off", 50.0, 8000.0, 700.0, 8000.0).unit(Unit::Ms).group("Shape").desc("Stops the reverb after this time. 150 to 400 ms on a big hall gives the gated drum sound. Fully up it never cuts.");
    BASS = P::skew("bass", "Bass length", 0.25, 2.5, 1.0, 1.0).unit(Unit::Percent).group("Shape").desc("How long lows ring compared to natural. Below 100 % clears up a muddy mix, above feels like stone.");
    TREBLE = P::skew("treble", "Treble length", 0.25, 2.5, 1.0, 1.0).unit(Unit::Percent).group("Shape").desc("How long highs ring compared to natural. Below 100 % is carpets and curtains, above is glass.");
    REVERSE = P::toggle("reverse", "Reverse", false).group("Shape").desc("Turns the response round: the reverb grows and stops dead. Set its length with Cut-off or Decay.");
    LOWCUT = P::hz("low_cut", "Low cut", 20.0, 1000.0, 90.0).group("Output").desc("Takes lows out of the reverb only. 200 Hz and up keeps kick and bass clear.");
    WIDTH = P::pct("width", "Width", 1.0).group("Output").desc("Stereo width of the reverb. 0 % is mono, 100 % surrounds you.");
    DUCK = P::lin("duck", "Duck", 0.0, 24.0, 0.0).unit(Unit::Db).group("Output").desc("How far the reverb steps back while you play. It rises again in the gaps.");
}

/// Time axis of the published curve: column `k` of 256 sits at `8 s * (k / 255)^3`.
pub fn column_s(k: f32) -> f32 {
    LONGEST_S * (k / (viz::CURVE - 1) as f32).powi(3)
}
/// Seconds of input level in the history, newest last.
pub const PUSH_S: f32 = 0.008;

mod slot {
    pub const DUCK: usize = 0;
    pub const WET: usize = 1;
    pub const LENGTH: usize = 2;
    pub const WORK: usize = 3;
}

/// The response the knobs ask for.
fn spec(get: impl Fn(usize) -> f32) -> Spec {
    let cut = get(CUT) * 0.001;
    Spec {
        a: get(IR_A).round() as usize,
        b: get(IR_B).round() as usize,
        morph: get(MORPH).clamp(0.0, 1.0),
        size: get(SIZE),
        decay: get(DECAY),
        build: get(BUILD) * 0.001,
        cut: if cut > 0.99 * LONGEST_S { 2.0 * LONGEST_S } else { cut },
        bass: get(BASS),
        treble: get(TREBLE),
        reverse: get(REVERSE) > 0.5,
    }
}

fn factory_spec() -> Spec {
    spec(|i| {
        let p = &PARAMS[i];
        p.to_plain(p.to_norm(p.default))
    })
}

struct Places {
    sr: f32,
    conv: Convolver,
    builder: Builder,
    /// The response that is loaded or being rendered.
    spec: Option<Spec>,
    // An inactive Rooms stage sees no audio during the host's warm-up.
    // Keep the factory response in the spare convolution bank until first use.
    prepared: Option<Spec>,
    #[cfg(test)]
    initial_builds: usize,
    outline: [f32; viz::CURVE],
    building: bool,
    pre: [DelayLine; 2],
    pre_now: f32,
    pre_next: f32,
    pre_fade: f32,
    tilt: [TiltEq; 2],
    tone: f32,
    low: [Svf; 2],
    dry_env: f32,
    wet_env: f32,
    sum: [f32; 2],
    duck_db: f32,
    duck: f32,
    level: f32,
    count: usize,
    column: usize,
    peak: f32,
}

impl Places {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            conv: Convolver::new(),
            builder: Builder::new(),
            spec: None,
            prepared: None,
            #[cfg(test)]
            initial_builds: 0,
            outline: [0.; viz::CURVE],
            building: false,
            pre: [DelayLine::new(), DelayLine::new()],
            pre_now: 0.0,
            pre_next: 0.0,
            pre_fade: 1.0,
            tilt: [TiltEq::new(), TiltEq::new()],
            tone: f32::NAN,
            low: [Svf::new(), Svf::new()],
            dry_env: 0.0,
            wet_env: 0.0,
            sum: [0.0; 2],
            duck_db: 0.0,
            duck: 1.0,
            level: 0.0,
            count: 0,
            column: 0,
            peak: 0.0,
        }
    }
    /// Full effect until the source is 3 dB under the reverb, none once it is 15 dB under.
    fn duck_goal(&mut self, depth: f32, n: usize) -> f32 {
        let k = |ms: f32| 1.0 - (-(n as f32) / (ms * 0.001 * self.sr)).exp();
        let [dry, wet] = self.sum.map(|v| v / 32.0);
        self.sum = [0.0; 2];
        self.dry_env += (dry - self.dry_env) * k(if dry > self.dry_env { 3.0 } else { 35.0 });
        self.wet_env += (wet - self.wet_env) * k(60.0);
        let (d, w) = (0.5 * lin_to_db(self.dry_env.max(1e-12)), 0.5 * lin_to_db(self.wet_env.max(1e-12)));
        let active = smoothstep(((d - w + 15.0) / 12.0).clamp(0.0, 1.0)) * smoothstep(((d + 72.0) / 18.0).clamp(0.0, 1.0));
        let goal = -depth * active;
        self.duck_db += (goal - self.duck_db) * k(if goal < self.duck_db { 9.0 } else { 150.0 });
        db_to_lin(self.duck_db)
    }
    fn initial_response(&mut self, want: Spec) {
        #[cfg(test)]
        {
            self.initial_builds += 1;
        }
        self.column = 0;
        self.peak = 0.;
        self.builder.start(settle(want, self.sr), &self.conv);
        while !self.builder.done() {
            self.build(4096, None);
        }
        self.prepared = Some(want);
    }

    fn select_initial(&mut self, want: Spec, viz: &viz::Viz) {
        // On loading a different initial preset retain its exact response
        // from sample zero. Never substitute a nearby factory setting.
        if self.prepared != Some(want) {
            self.initial_response(want);
        }
        self.conv.switch(true);
        self.spec = self.prepared.take();
        for (i, &y) in self.outline.iter().enumerate() {
            viz.set_curve(0, i, y);
        }
    }

    /// Renders some of the response and publishes its outline.
    fn build(&mut self, frames: usize, v: Option<&viz::Viz>) {
        let outline = &mut self.outline;
        let mut publish = |i: usize, value: f32| {
            outline[i] = value;
            if let Some(v) = v {
                v.set_curve(0, i, value);
            }
        };
        let (column, peak) = (&mut self.column, &mut self.peak);
        self.builder.run(frames, &mut self.conv, |t, p| {
            *peak = peak.max(p);
            while *column < viz::CURVE && column_s(*column as f32) <= t {
                publish(*column, ((lin_to_db(peak.max(1e-6)) + 72.0) / 90.0).clamp(0.0, 1.0));
                *column += 1;
                *peak = p;
            }
        });
        if self.builder.done() {
            for k in self.column..viz::CURVE {
                publish(k, 0.0);
            }
            self.column = 0;
            self.peak = 0.0;
        }
    }
}

impl Processor for Places {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.conv.prepare(sr, LONGEST_S);
        self.builder.prepare(sr);
        // Match the knob round trip and floating-point flags of the audio path.
        let _fast = ct_core::engine::FlushDenormals::new();
        self.initial_response(factory_spec());
        self.spec = None;
        self.building = false;
        self.pre.iter_mut().for_each(|d| d.prepare(sr, 260.0));
        self.tilt.iter_mut().for_each(|t| t.prepare(sr));
        self.tone = f32::NAN;
        self.low.iter_mut().for_each(|f| f.prepare(sr));
        self.reset();
    }
    fn reset(&mut self) {
        self.conv.reset();
        self.pre.iter_mut().for_each(DelayLine::reset);
        self.pre_fade = 1.0;
        self.tilt.iter_mut().for_each(TiltEq::reset);
        self.low.iter_mut().for_each(Svf::reset);
        (self.dry_env, self.wet_env, self.sum, self.duck_db, self.duck, self.level) = (0.0, 0.0, [0.0; 2], 0.0, 1.0, 0.0);
    }
    fn set_start(&mut self, samples: usize) -> bool {
        self.conv.start = samples;
        true
    }
    fn tail(&self) -> f32 {
        LONGEST_S
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        // Keep the loaded response in line with the knobs.
        let want = spec(|i| c.get(i));
        match self.spec {
            None => {
                self.select_initial(want, c.viz);
                self.pre_now = c.get(PRE) * 0.001 * self.sr;
            }
            Some(_) if self.building => {
                self.build(20 * c.n, Some(c.viz));
                if self.builder.done() {
                    self.conv.switch(false);
                    self.building = false;
                }
            }
            Some(s) if !s.same(&want) && self.conv.ready() => {
                self.builder.start(settle(want, self.sr), &self.conv);
                self.spec = Some(want);
                self.building = true;
            }
            _ => {}
        }
        let pre = c.get(PRE) * 0.001 * self.sr;
        if self.pre_fade >= 1.0 && (pre - self.pre_now).abs() > 0.5 {
            (self.pre_next, self.pre_fade) = (pre, 0.0);
        }
        let fade = 1.0 / (0.02 * self.sr);
        if c.changed(LOWCUT) {
            self.low.iter_mut().for_each(|f| f.set(SvfMode::Highpass, c.get(LOWCUT), 0.707, 0.0));
        }
        let fixed_mix = (!c.changed(MIX)).then(|| mix_equal_power(c.get(MIX)));
        let goal = self.duck_goal(c.get(DUCK), c.n);
        let glide = (goal - self.duck) / c.n as f32;
        let (mut mix, mut width, mut tone) = (c.ramp(MIX), c.ramp(WIDTH), c.ramp(TONE));
        let slow = time_coef(6.0, self.sr) as f32;
        for (l, r) in l.iter_mut().zip(r) {
            self.pre[0].push(*l);
            self.pre[1].push(*r);
            let mut x = [0, 1].map(|k| self.pre[k].read(self.pre_now as usize));
            if self.pre_fade < 1.0 {
                self.pre_fade += fade;
                let w = smoothstep(self.pre_fade.min(1.0));
                for (k, x) in x.iter_mut().enumerate() {
                    *x += w * (self.pre[k].read(self.pre_next as usize) - *x);
                }
                if self.pre_fade >= 1.0 {
                    self.pre_now = self.pre_next;
                }
            }
            // A source on one side still reaches the far wall.
            let y = self.conv.tick([0.8 * x[0] + 0.3 * x[1], 0.8 * x[1] + 0.3 * x[0]]);
            let (m, s) = (0.5 * (y[0] + y[1]), 0.5 * (y[0] - y[1]) * width.tick());
            let w = [m + s, m - s];
            // The tilt has to glide sample by sample, but only while the knob moves.
            let t = tone.tick();
            if t != self.tone {
                self.tone = t;
                self.tilt.iter_mut().for_each(|f| f.set(900.0, 9.0 * t));
            }
            let w = [0, 1].map(|k| self.low[k].tick(self.tilt[k].tick(w[k])));
            self.duck += glide;
            let p = 0.5 * (*l * *l + *r * *r);
            self.sum[0] += p;
            self.sum[1] += 0.5 * (w[0] * w[0] + w[1] * w[1]);
            self.level += (p - self.level) * slow;
            self.count += 1;
            if self.count as f32 >= PUSH_S * self.sr {
                self.count = 0;
                c.viz.push(0, ((0.5 * lin_to_db(self.level.max(1e-9)) + 54.0) / 48.0).clamp(0.0, 1.0));
            }
            let (dry, wet) = fixed_mix.unwrap_or_else(|| mix_equal_power(mix.tick()));
            *l = *l * dry + w[0] * wet * self.duck;
            *r = *r * dry + w[1] * wet * self.duck;
        }
        c.viz.set(slot::DUCK, self.duck_db.min(0.0));
        c.viz.set(slot::WET, 0.5 * lin_to_db(self.wet_env.max(1e-9)));
        c.viz.set(slot::LENGTH, rt60(&want));
        c.viz.set(slot::WORK, self.building as u8 as f32);
    }
}

/// RT60 of the middle of the blend (250 Hz to 6 kHz), in seconds.
pub fn rt60(s: &Spec) -> f32 {
    let s = Spec { cut: 1e3, reverse: false, build: 0.0, ..*s };
    // Late enough for every onset, early enough to be above the floor.
    let mid = |t: f32| s.level(None, 1, t).max(s.level(None, 2, t));
    let at = [2.6, 1.2, 0.5, 0.25].into_iter().find(|t| mid(t + 0.05) > -60.0).unwrap_or(0.15);
    3.0 / (mid(at) - mid(at + 0.05)).max(0.2)
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "places",
        name: "Places",
        kind: Kind::Effect,
        family: Family::Space,
        tagline: "Convolution reverb that morphs between two spaces",
        guide: "Choose Place A and leave Morph at 0 % for a plain reverb: Wooden room or Tiled room for drums and closeness, Concert hall or Steel plate for vocals and mixes, Spring tank for guitar, Glass bells, Rain and Bloom for effects. Set length with Decay and distance with Size and Pre-delay. For a space nobody has heard, set a second place and turn Morph to 30 to 70 %, or automate it over a section. Cut-off at 200 to 400 ms on a large place gives gated drums. As an insert start at Mix 20 to 30 %; use 100 % on a return. There is no added latency.",
        params: PARAMS,
        presets: &[
            Preset { name: "Vocal hall", desc: "Clear concert hall behind a lead voice", values: &[("place_a", 2.0), ("pre_delay", 28.0), ("low_cut", 180.0), ("mix", 0.24), ("duck", 4.0)] },
            Preset { name: "Drums in a wooden room", desc: "Short, dry closeness that glues a kit", values: &[("place_a", 0.0), ("size", 1.15), ("decay", 0.85), ("mix", 0.3), ("low_cut", 60.0)] },
            Preset { name: "Gated plate snare", desc: "Big plate cut off after a quarter second", values: &[("place_a", 4.0), ("place_b", 0.0), ("cut_off", 260.0), ("decay", 2.0), ("mix", 0.45), ("low_cut", 150.0), ("tone", 0.15)] },
            Preset { name: "Surf spring", desc: "Drip and boing for guitar and dub stabs", values: &[("place_a", 6.0), ("mix", 0.35), ("low_cut", 120.0), ("size", 0.9)] },
            Preset { name: "Hall of steel", desc: "Halfway between hall and plate, for synths and strings", values: &[("place_a", 2.0), ("place_b", 4.0), ("morph", 0.5), ("decay", 1.3), ("mix", 0.32)] },
            Preset { name: "Tuned glass", desc: "Any percussion becomes a struck glass instrument", values: &[("place_a", 7.0), ("place_b", 5.0), ("morph", 0.2), ("mix", 0.32), ("low_cut", 200.0)] },
            Preset { name: "Rain in a cathedral", desc: "Scattered echoes inside a huge, soft space", values: &[("place_a", 8.0), ("place_b", 3.0), ("morph", 0.45), ("mix", 0.45), ("low_cut", 200.0), ("size", 1.3)] },
            Preset { name: "Inhale", desc: "Reversed swell that stops just after each hit", values: &[("place_a", 4.0), ("reverse", 1.0), ("cut_off", 700.0), ("decay", 0.6), ("mix", 0.5), ("low_cut", 150.0)] },
            Preset { name: "Slow bloom pad", desc: "Notes rise a second later and melt into a cathedral", values: &[("place_a", 9.0), ("place_b", 3.0), ("morph", 0.4), ("mix", 0.6), ("tone", -0.2), ("low_cut", 150.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: slot::DUCK, id: "duck", unit: "dB", desc: "How far the reverb is pulled down right now. 0 means it is fully up." },
            MeterSpec { slot: slot::WET, id: "reverb_level", unit: "dB", desc: "RMS level of the reverb before Duck and Mix." },
            MeterSpec { slot: slot::LENGTH, id: "decay_time", unit: "s", desc: "Time the middle of the blended reverb takes to fall by 60 dB." },
        ],
        sidechain: false,
        new: || Box::new(Places::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};

#[cfg(test)]
mod warmup_tests {
    use super::*;

    #[test]
    fn prepared_response_survives_reset_and_matches_a_cold_render() {
        let _fast = ct_core::engine::FlushDenormals::new();
        let (mut ready, mut cold) = (Places::new(), Places::new());
        let (a, b) = (viz::Viz::new(), viz::Viz::new());
        for sr in [44_100., 48_000., 96_000.] {
            ready.prepare(sr);
            cold.prepare(sr);
            ready.reset();
            let want = factory_spec();
            assert_eq!(ready.prepared, Some(want));
            assert!(ready.builder.done());
            cold.prepared = None;
            let (a_count, b_count) = (ready.initial_builds, cold.initial_builds);
            ready.select_initial(want, &a);
            cold.select_initial(want, &b);
            assert_eq!(ready.initial_builds, a_count);
            assert_eq!(cold.initial_builds, b_count + 1);
            assert!(ready.prepared.is_none());
            for i in 0..viz::CURVE {
                assert_eq!(a.curve(0, i), b.curve(0, i));
            }
            let mut peak = 0f32;
            for t in 0..32768 {
                let x = if t == 0 { [1., -0.2] } else { [0.; 2] };
                let y = ready.conv.tick(x);
                assert_eq!(y, cold.conv.tick(x));
                peak = peak.max(y[0].abs());
            }
            assert!(peak > 0.);
        }
    }

    #[test]
    fn a_different_first_room_never_uses_the_factory_response() {
        let mut rooms = Places::new();
        rooms.prepare(48_000.);
        let want = Spec { a: 0, ..factory_spec() };
        assert_ne!(rooms.prepared, Some(want));
        rooms.select_initial(want, &viz::Viz::new());
        assert_eq!(rooms.initial_builds, 2);
        assert_eq!(rooms.spec, Some(want));
    }
}
