//! Spiral: a phaser whose notches swing, or climb and fall without end.

mod chain;
mod picture;

use chain::{Endless, Swing};
use ct_core::*;
use ct_dsp::filter::OnePole;
use ct_dsp::util::time_coef;
use ct_ui::Plugin;

/// Note lengths with a free setting in front.
const BEATS: &[&str] = &[
    "Free", "1/64", "1/32T", "1/32", "1/16T", "1/32D", "1/16", "1/8T", "1/16D", "1/8", "1/4T", "1/8D", "1/4", "1/2T", "1/4D", "1/2", "1/1T", "1/2D", "1 bar",
    "2 bars", "4 bars", "8 bars",
];
const STAGE_NAMES: &[&str] = &["2", "4", "6", "8", "10", "12", "16", "20", "24"];
const STAGE_COUNT: [usize; 9] = [2, 4, 6, 8, 10, 12, 16, 20, 24];

params! {
    MOTION = P::choice("motion", "Motion", &["Rise", "Fall", "Swing"], 0).desc("Rise and Fall: the notches climb or sink for ever, each fading out as the next comes in. Swing: they go up and down together, the classic phaser.");
    RATE = P::hz("rate", "Rate", 0.01, 8.0, 0.18).desc("Speed. One turn is a full swing, or the time a notch takes to reach the place of the next one. Under 0.1 Hz creeps, 0.5 Hz swirls, 4 Hz bubbles.");
    DEPTH = P::pct("depth", "Depth", 0.6).desc("How much of the spectrum the notches travel through, from two octaves to ten when climbing and from none to six when swinging.");
    STAGES = P::choice("stages", "Stages", STAGE_NAMES, 3).desc("Allpass stages. Every two make one notch: 4 is warm and open, 8 is vocal, 16 and more turns into a dense, glassy comb.");
    CENTRE = P::hz("centre", "Centre", 80.0, 8000.0, 900.0).desc("Middle of the travelled range. Low suits bass and pads, high suits hats and strings.");
    FEEDBACK = P::lin("feedback", "Feedback", -0.95, 0.95, 0.35).unit(Unit::Percent).desc("Positive values sharpen the ridges between notches until they whistle. Negative values narrow the notches instead, for a gentler sound.");
    SPREAD = P::pct("spread", "Spread", 0.5).desc("How far right runs behind left. 0 % is mono, 100 % puts the notches of one side on the ridges of the other.");
    MIX = P::pct("mix", "Mix", 0.5).desc("50 % gives the deepest notches. Above that they fill in again, until at 100 % only the shifting phase is left, a soft vibrato.");
    BEAT = P::choice("beat", "Beat", BEATS, 0).group("Time").desc("Locks one turn to a note length, so loops repeat exactly. Free uses Rate.");
    LEAN = P::lin("lean", "Lean", 0.1, 0.9, 0.5).unit(Unit::Percent).group("Time").desc("Share of each swing spent rising. 65 % has the lazy climb and quick fall of old pedals. Only for Swing.");
    ENV = P::bipolar("env", "Env", 0.0).group("Follow").desc("Loud playing pushes the notches up, or down with negative values, by as much as three octaves.");
    SPEED = P::ms("env_speed", "Env speed", 20.0, 1000.0, 180.0).group("Follow").desc("How long the notches take to come back after a loud note. The way out is always quick.");
    KEEP = P::hz("keep_below", "Keep below", 20.0, 500.0, 60.0).group("Output").desc("Leaves everything under this frequency out of the effect, so kick and bass keep their weight. 20 Hz is off.");
    LEVEL = P::db("level", "Level", -18.0, 12.0, 0.0).group("Output").desc("Output level, applied after the mix of original and effect.");
}

/// Everything that decides where the notches are.
#[derive(Clone, Copy)]
struct Motion {
    endless: bool,
    down: bool,
    stages: usize,
    centre: f32,
    depth: f32,
    spread: f32,
    lean: f64,
    /// Octaves added by the envelope follower.
    lift: f32,
    /// Notches fade out above this.
    roof: f32,
}
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
impl Motion {
    fn read(p: impl Fn(usize) -> f32, stages: usize, lift: f32, sr: f32) -> Self {
        let kind = p(MOTION) as usize;
        Self {
            endless: kind < 2,
            down: kind == 1,
            stages,
            centre: p(CENTRE),
            depth: p(DEPTH),
            spread: p(SPREAD),
            lean: p(LEAN) as f64,
            lift,
            roof: 0.44 * sr,
        }
    }
    fn notches(&self) -> usize {
        self.stages / 2
    }
    /// Lateness of a side in turns.
    fn turn(&self, place: f64, side: f32) -> f64 {
        place - 0.5 * (self.spread * side) as f64
    }
    /// Corner frequency of all stages when swinging.
    fn swing(&self, turn: f64) -> f32 {
        let p = turn.rem_euclid(1.0);
        let t = if p < self.lean { 2.0 * p / self.lean - 1.0 } else { 1.0 - 2.0 * (p - self.lean) / (1.0 - self.lean) };
        let round = 0.4 * t + 0.6 * (std::f64::consts::FRAC_PI_2 * t).sin();
        (self.centre * (3.0 * self.depth * round as f32 + self.lift).exp2()).clamp(20.0, self.roof)
    }
    fn octaves(&self) -> f32 {
        2.0 + 8.0 * self.depth
    }
    /// Frequency and strength of one notch when climbing.
    fn climb(&self, turn: f64, k: usize) -> (f32, f32) {
        let n = self.notches() as f64;
        let turn = if self.down { -turn } else { turn };
        let q = ((k as f64 + turn) / n).rem_euclid(1.0) as f32;
        let hz = self.centre * ((q - 0.5) * self.octaves() + self.lift).exp2();
        let fade = smooth(q.min(1.0 - q) / 0.3) * smooth((self.roof / hz).log2() * 2.0);
        (hz.clamp(5.0, self.roof), fade)
    }
    /// Sharpness of a climbing notch: it fills a fixed part of the gap to its neighbours.
    fn damping(&self) -> f32 {
        let octaves = (0.45 * self.octaves() / self.notches() as f32).min(1.8);
        2.0 * (0.5 * octaves * std::f32::consts::LN_2).sinh()
    }
}

/// Notches cost loudness, most at Mix 50 %.
fn makeup(mix: f32) -> f32 {
    1.0 + 1.04 * mix * (1.0 - mix)
}

struct Spiral {
    sr: f32,
    swing: [Swing; 2],
    endless: [Endless; 2],
    bass: [OnePole; 2],
    /// What is playing now, which changes only while `door` is shut.
    kind: usize,
    stages: usize,
    door: f32,
    clock: f64,
    level: f32,
    lift: f32,
    fresh: bool,
}
impl Spiral {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            swing: std::array::from_fn(|_| Swing::default()),
            endless: std::array::from_fn(|_| Endless::default()),
            bass: std::array::from_fn(|_| OnePole::new()),
            kind: 0,
            stages: 8,
            door: 1.0,
            clock: 0.0,
            level: 0.0,
            lift: 0.0,
            fresh: true,
        }
    }
    fn empty(&mut self) {
        self.swing = std::array::from_fn(|_| Swing::default());
        self.endless = std::array::from_fn(|_| Endless::default());
    }
}
/// Samples between new corner frequencies; they glide in a straight line in between.
const STEP: usize = 16;
/// Turns after which every pattern is back where it was, whatever the number of notches.
const WRAP: f64 = 120.0;

impl Processor for Spiral {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.bass.iter_mut().for_each(|f| f.prepare(sr));
        self.reset();
    }
    fn reset(&mut self) {
        self.empty();
        self.bass.iter_mut().for_each(OnePole::reset);
        (self.door, self.clock, self.level, self.lift, self.fresh) = (1.0, 0.0, 0.0, 0.0, true);
    }
    fn tail(&self) -> f32 {
        0.2
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (kind, stages) = (c.choice(MOTION), STAGE_COUNT[c.choice(STAGES)]);
        if self.fresh {
            (self.kind, self.stages) = (kind, stages);
        }
        if self.fresh || c.changed(KEEP) {
            self.bass.iter_mut().for_each(|f| f.set_freq(c.get(KEEP)));
        }
        self.fresh = false;
        let keep = c.get(KEEP) > 20.5;
        let beat = c.choice(BEAT);
        let beats = sync::in_meter(beat.max(1) - 1, c.transport.beats_per_bar);
        let hz = if beat > 0 { c.transport.bpm / 60.0 / beats } else { c.get(RATE) as f64 };
        let (mut mix, mut gain, mut feedback) = (c.ramp(MIX), c.ramp_db(LEVEL), c.ramp(FEEDBACK));
        let hurry = 1.0 / (0.005 * self.sr);
        let (up, down) = (time_coef(4.0, self.sr) as f32, time_coef(c.get(SPEED), self.sr) as f32);
        let mut motion = Motion::read(|i| c.get(i), self.stages, self.lift, self.sr);
        let mut place = 0.0;
        for i in 0..c.n {
            // The effect fades to the original while its shape is exchanged.
            if (self.kind, self.stages) != (kind, stages) {
                self.door -= hurry;
                if self.door <= 0.0 {
                    self.door = 0.0;
                    (self.kind, self.stages) = (kind, stages);
                    self.empty();
                }
            } else {
                self.door = (self.door + hurry).min(1.0);
            }
            place = if beat > 0 {
                c.beat_at(i) / beats
            } else {
                self.clock += hz / self.sr as f64;
                self.clock
            };
            let x = [l[i], r[i]];
            let loud = x[0].abs().max(x[1].abs());
            self.level += (loud - self.level) * if loud > self.level { up } else { down };
            if i % STEP == 0 {
                // -48 dB to -6 dB is the playing range.
                let push = ((20.0 * (self.level + 1e-6).log10() + 48.0) / 42.0).clamp(0.0, 1.0);
                self.lift = 3.0 * c.get(ENV) * push;
                (motion.stages, motion.lift) = (self.stages, self.lift);
                (motion.endless, motion.down) = (self.kind < 2, self.kind == 1);
                let steps = (c.n - i).min(STEP);
                for side in 0..2 {
                    let turn = motion.turn(place + hz / self.sr as f64 * (steps - 1) as f64, side as f32);
                    if motion.endless {
                        self.endless[side].aim(&motion, turn, self.sr, steps);
                    } else {
                        self.swing[side].aim(motion.swing(turn), motion.stages, self.sr, steps);
                    }
                }
            }
            let (fb, m, g) = (feedback.tick(), mix.tick() * self.door, gain.tick());
            for side in 0..2 {
                let low = if keep { self.bass[side].tick_lp(x[side]) } else { 0.0 };
                let body = x[side] - low;
                let notched = if motion.endless { self.endless[side].tick(body, fb) } else { self.swing[side].tick(body, fb) };
                let wet = 2.0 * notched - body;
                let out = (low + (body + m * (wet - body)) * makeup(m)) * g;
                if side == 0 { l[i] = out } else { r[i] = out }
            }
        }
        c.viz.set(0, (place / WRAP).rem_euclid(1.0) as f32);
        c.viz.set(1, self.lift);
        c.viz.set(2, hz as f32);
        c.viz.set(3, self.sr);
        let main = if motion.endless { motion.climb(motion.turn(place, 0.0), 0).0 } else { motion.swing(motion.turn(place, 0.0)) };
        c.viz.set(4, main);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "spiral",
        name: "Spiral",
        kind: Kind::Effect,
        family: Family::Motion,
        tagline: "Phaser that swings, or climbs and falls without end",
        guide: "Use Spiral to put slow movement into pads, guitars, keys, hats and drum loops. Choose Motion first: Rise or Fall for a sweep that never turns round (good for builds and drones), Swing for the classic up-and-down phaser. Stages sets how many notches there are (two stages each), Depth how far they travel, Centre where. For deep notches keep Mix at 50 %. Feedback from 0.3 to 0.7 makes ridges between the notches sing; negative Feedback is subtler. Set Beat to 2 or 4 bars so the sweep starts at the same place in every loop. Env lets the player open the phaser by playing harder. The notch meter gives the frequency of the first notch on the left. Keep below protects the bass. Loudness is held within a few dB over the Feedback range; use Level for the rest.",
        params: PARAMS,
        presets: &[
            Preset { name: "Endless ascent", desc: "Six notches that climb for ever: builds, drones and pads", values: &[("motion", 0.0), ("rate", 0.12), ("depth", 0.75), ("stages", 5.0), ("centre", 1000.0), ("feedback", 0.55), ("spread", 0.5)] },
            Preset { name: "Slow four", desc: "Warm four-stage swing with a lazy rise and quick fall, for guitar and electric piano", values: &[("motion", 2.0), ("rate", 0.4), ("depth", 0.55), ("stages", 1.0), ("centre", 650.0), ("feedback", 0.0), ("spread", 0.0), ("lean", 0.65)] },
            Preset { name: "Sinking feeling", desc: "Notches fall without end over eight bars; breakdowns and dark textures", values: &[("motion", 1.0), ("beat", 21.0), ("depth", 0.8), ("stages", 7.0), ("centre", 800.0), ("feedback", 0.6), ("spread", 0.6)] },
            Preset { name: "Four-bar swirl", desc: "Wide eight-stage swing locked to four bars, starts the same in every loop", values: &[("motion", 2.0), ("beat", 20.0), ("depth", 0.7), ("stages", 3.0), ("centre", 1000.0), ("feedback", 0.5), ("spread", 0.5)] },
            Preset { name: "Hat shimmer", desc: "Dense comb high up, for hats, shakers and white noise", values: &[("motion", 0.0), ("rate", 0.35), ("depth", 0.25), ("stages", 7.0), ("centre", 5000.0), ("feedback", 0.45), ("keep_below", 300.0)] },
            Preset { name: "Touch phaser", desc: "Playing harder pushes the notches up; almost still otherwise. Clav, funk guitar, bass", values: &[("motion", 2.0), ("rate", 0.06), ("depth", 0.15), ("stages", 2.0), ("centre", 350.0), ("feedback", 0.55), ("spread", 0.0), ("env", 0.8), ("env_speed", 140.0)] },
            Preset { name: "Singing ridges", desc: "High feedback draws whistling, vowel-like tones out of noise, pads and chords", values: &[("motion", 0.0), ("rate", 0.08), ("depth", 0.5), ("stages", 3.0), ("centre", 1100.0), ("feedback", 0.88), ("spread", 0.35), ("mix", 0.5)] },
            Preset { name: "Wobbling keys", desc: "Shifting phase only: a soft stereo vibrato for organ and electric piano", values: &[("motion", 2.0), ("rate", 5.5), ("depth", 0.4), ("stages", 3.0), ("centre", 700.0), ("feedback", 0.0), ("spread", 0.5), ("mix", 1.0)] },
            Preset { name: "Bubbling bass", desc: "Fast low swing on eighth notes above an untouched low end", values: &[("motion", 2.0), ("beat", 9.0), ("depth", 0.45), ("stages", 1.0), ("centre", 500.0), ("feedback", 0.6), ("spread", 0.0), ("keep_below", 130.0)] },
            Preset { name: "Just a breath", desc: "Barely noticeable movement for vocals and mix buses", values: &[("motion", 2.0), ("rate", 0.09), ("depth", 0.35), ("stages", 1.0), ("centre", 1500.0), ("feedback", -0.2), ("spread", 0.4), ("mix", 0.2)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 4, id: "notch", unit: "Hz", desc: "Frequency of the first notch on the left when climbing, or the corner all stages share when swinging." },
            MeterSpec { slot: 1, id: "lift", unit: "octaves", desc: "How far the envelope follower moves the notches right now." },
            MeterSpec { slot: 2, id: "speed", unit: "Hz", desc: "Turns per second." },
        ],
        sidechain: false,
        new: || Box::new(Spiral::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
