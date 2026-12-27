//! Orchard: a character delay with a drawn tap pattern, diffusion, reverse and ducking.

pub mod colour;
mod echo;
mod picture;

use colour::{KINDS, Pass};
use ct_core::*;
use ct_dsp::util::{db_to_lin, lin_to_db, mix_equal_power, smoothstep};
use ct_ui::Plugin;
use echo::{Echo, Heads, MAX_S, Settings, TAPS};

const NOTES: &[&str] = &["1/32", "1/16T", "1/16", "1/8T", "1/16D", "1/8", "1/4T", "1/8D", "1/4", "1/4D", "1/2"];
const BEATS: [f64; 11] = [0.125, 1.0 / 6.0, 0.25, 1.0 / 3.0, 0.375, 0.5, 2.0 / 3.0, 0.75, 1.0, 1.5, 2.0];

const fn tap(id: &'static str, name: &'static str, v: f32) -> P {
    P::pct(id, name, v).desc("Level of this echo in the pattern. Drag the trees in the picture to paint a rhythm; at zero the step is silent.")
}

params! {
    TIME = P::choice("time", "Time", NOTES, 5).desc("Length of one step of the pattern in the song's tempo. With one step this is the delay time. Free time overrides it.");
    FEEDBACK = P::lin("feedback", "Feedback", 0.0, 1.1, 0.45).unit(Unit::Percent).desc("How much of the pattern comes round again. 30 to 50 % is three to five repeats. Over 100 % it builds into a drone that saturates but never runs away.");
    CHARACTER = P::choice("character", "Character", &["Clean", "Tape", "Analog", "Digital", "Radio"], 1).desc("What each repeat goes through. Clean stays intact, Tape softens and drifts, Analog gets dark and thick, Digital is grainy, Radio is a small speaker.");
    TONE = P::bipolar("tone", "Tone", -0.2).desc("Left makes every repeat darker than the last, right makes it thinner. In the middle only the character colours the sound.");
    DIFFUSE = P::pct("diffuse", "Diffuse", 0.15).desc("Smears the echoes. A little rounds off the attacks, a lot turns later repeats into a wash.");
    WOBBLE = P::pct("wobble", "Wobble", 0.2).desc("Slow and fast speed drift, like a worn tape machine. Over 60 % it is audibly out of tune.");
    DUCK = P::lin("duck", "Duck", 0.0, 24.0, 6.0).unit(Unit::Db).desc("How far the echoes step back while you play. They come up in the gaps, so feedback can be high without mud.");
    MIX = P::pct("mix", "Mix", 0.35).desc("Balance of dry and echoes. Use 100 % on a return track.");
    FREE = P::toggle("free", "Free time", false).group("Timing").desc("Uses the time in milliseconds instead of the note length, and ignores the song's tempo.");
    FREE_MS = P::skew("free_time", "Time in ms", 30.0, 1500.0, 260.0, 180.0).unit(Unit::Ms).group("Timing").desc("Length of one step while Free time is on. 30 to 60 ms doubles, 80 to 140 is a slapback.");
    SLIDE = P::toggle("slide", "Tape slide", false).group("Timing").desc("When on, changing the time bends the pitch of the echoes like a tape machine changing speed. When off, the change is clean.");
    REVERSE = P::toggle("reverse", "Reverse", false).group("Timing").desc("Plays each step backwards, so notes swell up to where the echo would have been.");
    STEPS = P::int("steps", "Steps", 1, 8, 3).group("Pattern").desc("Length of the pattern in steps. The whole pattern repeats with Feedback. 1 is an ordinary delay, 3 at 1/16 gives dotted eighths.");
    SPREAD = P::pct("ping_pong", "Ping-pong", 0.6).group("Pattern").desc("Sends the steps to alternate sides, first one left. At zero the echoes keep the place of the source.");
    DRIVE = P::db("drive", "Drive", 0.0, 24.0, 0.0).group("Repeats").desc("Pushes the repeats into the character's saturation. Loud echoes thicken and even out; quiet ones pass unchanged.");
    LOWCUT = P::hz("low_cut", "Low cut", 20.0, 1000.0, 130.0).group("Repeats").desc("Takes lows out of the repeats, a little more each time round. Keeps bass out of the build-up.");
    RETURN = P::skew("duck_return", "Duck return", 40.0, 2000.0, 300.0, 250.0).unit(Unit::Ms).group("Repeats").desc("How long the echoes take to come back up after you stop playing.");
    TAP1 = tap("tap_1", "Tap 1", 0.45);
    TAP2 = tap("tap_2", "Tap 2", 0.0);
    TAP3 = tap("tap_3", "Tap 3", 1.0);
    TAP4 = tap("tap_4", "Tap 4", 0.5);
    TAP5 = tap("tap_5", "Tap 5", 0.7);
    TAP6 = tap("tap_6", "Tap 6", 0.0);
    TAP7 = tap("tap_7", "Tap 7", 0.6);
    TAP8 = tap("tap_8", "Tap 8", 0.9);
}

mod slot {
    pub const DUCK: usize = 0;
    pub const WET: usize = 1;
    pub const LOOP: usize = 2;
    pub const TAIL: usize = 3;
    /// Milliseconds between two entries of the input history.
    pub const GRAIN: usize = 4;
}

/// Seconds per step.
fn step_s(p: &dyn Fn(usize) -> f32, bpm: f64) -> f32 {
    if p(FREE) >= 0.5 { p(FREE_MS) * 0.001 } else { (BEATS[(p(TIME) as usize).min(10)] * 60.0 / bpm.max(20.0)) as f32 }
}
/// Patterns longer than the memory lose their last steps.
fn steps_used(p: &dyn Fn(usize) -> f32, step: f32) -> usize {
    (p(STEPS) as usize).clamp(1, TAPS).min((MAX_S / step) as usize).max(1)
}
fn pass_of(p: &dyn Fn(usize) -> f32) -> Pass {
    Pass { kind: KINDS[(p(CHARACTER) as usize).min(4)], tone: p(TONE), low_cut: p(LOWCUT), drive_db: p(DRIVE) }
}
/// How many steps the picture shows: whole patterns, nine to sixteen steps.
fn steps_shown(steps: usize) -> usize {
    9usize.div_ceil(steps).max(2) * steps
}

struct Orchard {
    sr: f32,
    echo: Echo,
    dry_env: f32,
    wet_env: f32,
    sum: [f32; 2],
    duck_db: f32,
    duck: f32,
    peak: f32,
    since: f32,
}

impl Orchard {
    fn new() -> Self {
        Self { sr: 48_000.0, echo: Echo::new(), dry_env: 0.0, wet_env: 0.0, sum: [0.0; 2], duck_db: 0.0, duck: 1.0, peak: 0.0, since: 0.0 }
    }
    /// Gain at the end of this chunk, from the levels of the last one. Full effect until the source is
    /// 3 dB under the echoes, none once it is 15 dB under, so no threshold is needed.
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
}

impl Processor for Orchard {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.echo.prepare(sr);
        self.reset();
    }
    fn reset(&mut self) {
        self.echo.reset();
        (self.dry_env, self.wet_env, self.sum, self.duck_db, self.duck, self.peak, self.since) = (0.0, 0.0, [0.0; 2], 0.0, 1.0, 0.0, 0.0);
    }
    fn tail(&self) -> f32 {
        20.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let get = |i: usize| c.get(i);
        let step = step_s(&get, c.transport.bpm);
        let steps = steps_used(&get, step);
        let pass = pass_of(&get);
        self.echo.chain.set(pass);
        let synced = c.transport.playing && !c.on(FREE);
        let phase = synced.then(|| (c.transport.beat / BEATS[c.choice(TIME).min(10)]).rem_euclid(1.0) as f32);
        let settings = Settings {
            heads: Heads { step: step * self.sr, steps, reverse: c.on(REVERSE) },
            taps: std::array::from_fn(|k| c.get(TAP1 + k).powf(1.5)),
            feedback: c.get(FEEDBACK),
            spread: c.get(SPREAD),
            diffuse: c.get(DIFFUSE),
            wobble: c.get(WOBBLE).hypot(pass.kind.wobble()).min(1.0),
            slide: c.on(SLIDE),
        };
        self.echo.set(settings, c.n, phase);
        let goal = self.duck_goal(c.get(DUCK), c.get(RETURN), c.n);
        let glide = (goal - self.duck) / c.n as f32;
        let mut mix = c.ramp(MIX);
        for (l, r) in l.iter_mut().zip(r) {
            let w = self.echo.tick(*l, *r);
            self.duck += glide;
            self.sum[0] += 0.5 * (*l * *l + *r * *r);
            self.sum[1] += 0.5 * (w[0] * w[0] + w[1] * w[1]);
            self.peak = self.peak.max(l.abs()).max(r.abs());
            let (dry, wet) = mix_equal_power(mix.tick());
            *l = *l * dry + w[0] * wet * self.duck;
            *r = *r * dry + w[1] * wet * self.duck;
        }
        // The input, at a pace that fits the picture.
        let grain = step * steps_shown(steps) as f32 / 400.0;
        self.since += c.n as f32 / self.sr;
        while self.since >= grain {
            self.since -= grain;
            c.viz.push(0, self.peak);
            self.peak = 0.0;
        }
        let around = step * steps as f32;
        let fb = c.get(FEEDBACK);
        c.viz.set(slot::DUCK, self.duck_db.min(0.0));
        c.viz.set(slot::WET, 0.5 * lin_to_db(self.wet_env.max(1e-9)));
        c.viz.set(slot::LOOP, around * 1000.0);
        c.viz.set(slot::TAIL, if fb >= 0.999 { 999.0 } else { around * (1.0 + 60.0 / (-lin_to_db(fb.max(1e-3))).max(0.06)) }.min(999.0));
        c.viz.set(slot::GRAIN, grain * 1000.0);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "orchard",
        name: "Orchard",
        kind: Kind::Effect,
        family: Family::Space,
        tagline: "Character delay with a drawn rhythm of echoes",
        guide: "Use Orchard for anything from one slapback to rhythmic dub echoes. Pick Time and Steps first: the pattern is Steps long, tap_1 to tap_8 set how loud each step is, and Feedback repeats the whole pattern. For an ordinary delay set Steps to 1 and tap_1 to 100 %. Then choose Character and Tone; repeats get further from the source each time round. Duck 6 to 12 dB keeps echoes behind a vocal or lead. As an insert start at Mix 30 %; on a return track use 100 %. Feedback above 100 % sustains for ever, so automate it back down. decay_time tells you how long the echoes last.",
        params: PARAMS,
        presets: &[
            Preset { name: "Dotted lead", desc: "Dotted-eighth ping-pong that ducks under a lead or vocal", values: &[("time", 7.0), ("steps", 1.0), ("tap_1", 1.0), ("feedback", 0.42), ("duck", 9.0), ("ping_pong", 1.0), ("tone", -0.15)] },
            Preset { name: "Slapback", desc: "One short tape echo for vocals, guitar and snare", values: &[("free", 1.0), ("free_time", 115.0), ("steps", 1.0), ("tap_1", 1.0), ("feedback", 0.08), ("duck", 0.0), ("ping_pong", 0.0), ("drive", 6.0), ("diffuse", 0.0)] },
            Preset { name: "Dub chamber", desc: "Dark, driven echoes that pile up; ride Feedback by hand", values: &[("time", 7.0), ("steps", 1.0), ("tap_1", 1.0), ("feedback", 0.8), ("character", 2.0), ("tone", -0.3), ("drive", 10.0), ("low_cut", 260.0), ("wobble", 0.35), ("diffuse", 0.3), ("ping_pong", 0.35), ("duck", 3.0)] },
            Preset { name: "Gallop", desc: "Sixteenth-note pattern that turns single hits into a rhythm", values: &[("time", 2.0), ("steps", 8.0), ("tap_1", 0.0), ("tap_2", 0.6), ("tap_3", 1.0), ("tap_4", 0.0), ("tap_5", 0.5), ("tap_6", 0.8), ("tap_7", 0.0), ("tap_8", 0.7), ("feedback", 0.35), ("character", 0.0), ("diffuse", 0.0), ("ping_pong", 0.9)] },
            Preset { name: "Wash", desc: "Echoes that melt into a cloud behind pads and guitars", values: &[("time", 8.0), ("steps", 2.0), ("tap_1", 0.7), ("tap_2", 1.0), ("feedback", 0.7), ("diffuse", 0.9), ("tone", -0.3), ("wobble", 0.45), ("mix", 0.4), ("low_cut", 220.0)] },
            Preset { name: "Backwards swell", desc: "Reversed notes that rise into each beat", values: &[("time", 8.0), ("steps", 1.0), ("tap_1", 1.0), ("reverse", 1.0), ("feedback", 0.4), ("diffuse", 0.4), ("character", 0.0), ("mix", 0.5), ("duck", 4.0)] },
            Preset { name: "Pocket radio", desc: "Thin, crunchy repeats that sit well apart from the source", values: &[("time", 5.0), ("steps", 3.0), ("character", 4.0), ("drive", 8.0), ("tone", 0.1), ("feedback", 0.5), ("mix", 0.4)] },
            Preset { name: "Early sampler", desc: "Grainy eighties digital echo, clear and rhythmic", values: &[("time", 5.0), ("steps", 4.0), ("tap_1", 0.6), ("tap_2", 0.0), ("tap_3", 1.0), ("tap_4", 0.55), ("character", 3.0), ("wobble", 0.0), ("tone", 0.0), ("diffuse", 0.0), ("feedback", 0.5)] },
            Preset { name: "Doubler", desc: "Two short, drifting copies that widen a mono part", values: &[("free", 1.0), ("free_time", 31.0), ("steps", 2.0), ("tap_1", 1.0), ("tap_2", 1.0), ("feedback", 0.0), ("ping_pong", 1.0), ("wobble", 0.3), ("character", 0.0), ("duck", 0.0), ("low_cut", 180.0), ("tone", 0.0), ("diffuse", 0.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: slot::DUCK, id: "duck", unit: "dB", desc: "How far the echoes are pulled down right now. 0 means they are fully up." },
            MeterSpec { slot: slot::WET, id: "echo_level", unit: "dB", desc: "RMS level of the echoes before Duck and Mix." },
            MeterSpec { slot: slot::LOOP, id: "loop_time", unit: "ms", desc: "Time for the whole pattern to come round once." },
            MeterSpec { slot: slot::TAIL, id: "decay_time", unit: "s", desc: "Time until the echoes have fallen by 60 dB, before Tone and Character. 999 means they never do." },
        ],
        sidechain: false,
        new: || Box::new(Orchard::new()),
    },
    hero: picture::hero,
    hero_params: &[TAP1..TAP8 + 1],
};
