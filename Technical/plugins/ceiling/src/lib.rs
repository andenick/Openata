//! Ceiling: a true-peak limiter that shows how far you are from a loudness target.

mod picture;
mod stage;

use ct_core::{Ctx, Family, Kind, MeterSpec, P, PluginDef, Preset, Processor, Unit, params};
use ct_dsp::delay::DelayLine;
use ct_dsp::dynamics::{Detector, EnvelopeFollower, GainComputer, GainSmoother, Release};
use ct_dsp::meter::{LoudnessMeter, TruePeak};
use ct_dsp::shape::{Adaa1, OversamplePhase, Oversampler, Shaper};
use ct_dsp::util::{Ramp, db_to_lin, lin_to_db};
use ct_ui::Plugin;
use stage::Stage;

params! {
    DRIVE = P::db("drive", "Drive", 0.0, 24.0, 6.0).desc("Pushes the sound up against the ceiling. This is the loudness control: raise it until the loudness pointer meets the target or the limiting becomes audible.");
    CEILING = P::db("ceiling", "Ceiling", -12.0, 0.0, -1.0).desc("The highest true peak that may leave. -1 dB is right for streaming, -0.3 dB for files that will not be converted, -2 dB for very loud masters.");
    RELEASE = P::skew("release", "Release", 5.0, 1000.0, 100.0, 80.0).unit(Unit::Ms).desc("How fast the level comes back after a peak. Short is loud and can distort bass, long is clean and can pump.");
    SMOOTH = P::pct("smooth", "Smooth", 0.4).desc("Hands part of the work to a slow stage that rides the overall level, leaving only the short peaks to the fast one. Low is punchy and direct, high is even and relaxed.");
    CLIP = P::pct("clip", "Clip share", 0.1).desc("How much of each peak is shaved off instead of turned down. More keeps drums loud and forward, too much sounds hard. At 0 % nothing is ever clipped.");
    LINK = P::pct("link", "Link", 0.8).desc("At 100 % both sides always move together and the image stands still. Lower values let a loud hit on one side leave the other alone, for a wider, busier sound.");
    TARGET = P::lin("target", "Target", -24.0, -5.0, -14.0).unit(Unit::None).desc("Loudness you are aiming for, in LUFS. A guide only: it does not change the sound. -14 suits streaming, -9 is typical for club music, -23 is broadcast.");
    MATCH = P::toggle("match", "Match level", false).desc("Turns the output down by as much as Drive turns it up, to compare with the original at equal loudness. Switch off before you export.");
    LISTEN = P::choice("listen", "Listen", &["Output", "Taken off"], 0).group("Check").desc("Taken off plays only what limiting removes. Steady music in there means it is working too hard. Set back to Output before you export.");
    KEEP = P::toggle("keep", "Keep reading", false).desc("Keeps one loudness and true-peak reading running through stops and control moves. Use it to measure a whole song in several passes; switch off and press play to start over.").group("Check");
}

/// Look-ahead of the main stage and of the true-peak stage that follows it.
const MAIN_MS: f32 = 5.0;
const LAST_MS: f32 = 1.5;
/// The last stage aims this far under Ceiling, for peaks its own gain changes create between samples.
const MARGIN_DB: f32 = 0.05;
/// Seconds shown by the picture.
pub(crate) const SPAN_S: f32 = 4.0;
/// Lowest level drawn, in dB under the ceiling.
pub(crate) const UNDER: f32 = 24.0;
/// Published when there is no loudness reading yet.
pub(crate) const NO_READING: f32 = -99.0;

/// Peaks over 1 keep only part of their height in dB: `|x|^(1 - share)`. Stored as the difference
/// from the input, which is zero for everything under the ceiling.
#[derive(Clone, Copy)]
struct Shave {
    share: f64,
}
impl Shaper for Shave {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        let a = x.abs();
        if a <= 1.0 || self.share <= 0.0 { 0.0 } else { (a.powf(1.0 - self.share) - a) * x.signum() }
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        let a = x.abs();
        if a <= 1.0 || self.share <= 0.0 {
            return 0.0;
        }
        let p = 2.0 - self.share;
        (a.powf(p) - 1.0) / p - 0.5 * (a * a - 1.0)
    }
}

/// Oversampled [`Shave`] whose output lines up with a whole-sample delay.
struct Clip {
    os: Oversampler,
    shape: Adaa1<Shave>,
    last: f32,
    pad: [f32; 3],
    pos: usize,
}
impl Clip {
    fn new() -> Self {
        Self { os: Oversampler::new(), shape: Adaa1::new(Shave { share: 0.0 }), last: 0.0, pad: [0.0; 3], pos: 0 }
    }
    fn reset(&mut self) {
        self.os.reset();
        self.shape.reset();
        (self.last, self.pad, self.pos) = (0.0, [0.0; 3], 0);
    }
    fn latency(&self) -> usize {
        self.os.latency() + 1
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let (shape, last, pad, pos) = (&mut self.shape, &mut self.last, &mut self.pad, &mut self.pos);
        self.os.tick(x, |v| {
            // The shaper is half a step late and averaging adds the other half; three more steps
            // make a whole sample at the host rate.
            let y = shape.tick(v);
            let even = 0.5 * (y + *last);
            *last = y;
            let out = std::mem::replace(&mut pad[*pos], even);
            *pos = (*pos + 1) % 3;
            out
        })
    }
}

struct Ceiling {
    sr: f32,
    clip: [Clip; 2],
    /// Main signal while the clipper works out its difference.
    wait: [DelayLine; 2],
    /// Driven signal, in step with the output.
    before: [DelayLine; 2],
    env: EnvelopeFollower,
    slow: GainSmoother,
    main: Stage,
    last: Stage,
    lift: Ramp,
    loud: LoudnessMeter,
    tp: [TruePeak; 2],
    first: bool,
    /// Samples since a control that changes loudness was last touched; the reading restarts then.
    touched: Option<u32>,
    was_playing: bool,
    /// Picture: samples in the current point, its peaks and lowest gain.
    count: usize,
    start: usize,
    tops: [f32; 2],
    dip: f32,
    /// Deepest gain in each of the last four half seconds, and points in the current one.
    deep: [f32; 4],
    age: usize,
    worst: f32,
}

impl Ceiling {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            clip: std::array::from_fn(|_| Clip::new()),
            wait: std::array::from_fn(|_| DelayLine::new()),
            before: std::array::from_fn(|_| DelayLine::new()),
            env: EnvelopeFollower::new(Detector::Peak),
            slow: GainSmoother::new(),
            main: Stage::new(32, 5.0),
            last: Stage::new(96, 7.0),
            lift: Ramp::new(1.0),
            loud: LoudnessMeter::new(),
            tp: std::array::from_fn(|_| TruePeak::new()),
            first: true,
            touched: None,
            was_playing: false,
            count: 0,
            start: 0,
            tops: [0.0; 2],
            dip: 0.0,
            deep: [0.0; 4],
            age: 0,
            worst: 0.0,
        }
    }
    fn restart_reading(&mut self) {
        self.loud.reset();
        self.worst = 0.0;
    }
    /// Samples for one point of the picture.
    fn per_point(&self) -> usize {
        ((SPAN_S * self.sr / ct_core::viz::HIST as f32) as usize).max(1)
    }
}

impl Processor for Ceiling {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for c in &mut self.clip {
            c.os.prepare(sr, 4, OversamplePhase::Linear);
        }
        self.main.prepare(sr, MAIN_MS);
        self.last.prepare(sr, LAST_MS);
        self.last.set_release_ms(25.0);
        let n = self.latency();
        for k in 0..2 {
            self.wait[k] = DelayLine::with_capacity(self.clip[0].latency() + 4);
            self.before[k] = DelayLine::with_capacity(n + 4);
            self.tp[k].prepare(sr);
        }
        self.env.prepare(sr);
        self.env.set_times(1.0, 60.0);
        self.slow.prepare(sr);
        self.slow.set(12.0, Release::Auto { ms: 120.0 });
        self.lift.prepare(sr, 20.0);
        self.loud.prepare(sr);
        self.reset();
    }
    fn reset(&mut self) {
        self.clip.iter_mut().for_each(Clip::reset);
        self.main.reset();
        self.last.reset();
        self.wait.iter_mut().chain(&mut self.before).for_each(DelayLine::reset);
        self.tp.iter_mut().for_each(TruePeak::reset);
        self.env.reset();
        self.slow.reset();
        self.restart_reading();
        (self.first, self.touched, self.was_playing) = (true, None, false);
        (self.count, self.tops, self.dip) = (self.start % self.per_point(), [0.0; 2], 0.0);
        (self.deep, self.age) = ([0.0; 4], 0);
    }
    fn latency(&self) -> usize {
        self.clip[0].latency() + self.main.latency() + self.last.latency()
    }
    fn set_start(&mut self, samples: usize) -> bool {
        self.start = samples;
        true
    }
    fn tail(&self) -> f32 {
        0.05
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let ceil_db = c.get(CEILING);
        if c.changed(CEILING) {
            self.main.set_ceiling_db(ceil_db - MARGIN_DB);
            self.last.set_ceiling_db(ceil_db - MARGIN_DB);
        }
        if c.changed(RELEASE) {
            self.main.set_release_ms(c.get(RELEASE));
        }
        if c.changed(CLIP) {
            let share = c.get(CLIP) as f64;
            self.clip.iter_mut().for_each(|k| k.shape.set_shape(Shave { share }));
        }
        let goal = if c.on(MATCH) { db_to_lin(-c.get(DRIVE)) } else { 1.0 };
        if self.first {
            self.lift.reset(goal);
        }
        self.lift.set_target(goal);
        // A loudness reading over two different settings means nothing, so it starts again.
        if !self.first && !c.on(KEEP) && c.any_changed(&[DRIVE, CEILING, RELEASE, SMOOTH, CLIP, LINK, LISTEN, MATCH]) {
            self.touched = Some(0);
        } else if let Some(t) = &mut self.touched {
            *t += c.n as u32;
            if *t > (0.1 * self.sr) as u32 {
                self.touched = None;
                self.restart_reading();
            }
        }
        if c.transport.playing && !self.was_playing && !self.first && !c.on(KEEP) {
            self.restart_reading();
        }
        self.was_playing = c.transport.playing;
        self.first = false;

        let curve = GainComputer::new(ceil_db - 1.0, f32::INFINITY, 4.0);
        let (smooth, link, delta) = (c.get(SMOOTH), c.get(LINK), c.choice(LISTEN) == 1);
        let (mut drive, mut ceil) = (c.ramp_db(DRIVE), c.ramp_db(CEILING));
        let (d_clip, d_all) = (self.clip[0].latency(), self.latency());
        let per_point = self.per_point();
        for (l, r) in l.iter_mut().zip(r) {
            let (d, ce, lift) = (drive.tick(), ceil.tick(), self.lift.tick());
            let x = [*l * d, *r * d];
            let mut y = [0.0f32; 2];
            for k in 0..2 {
                self.before[k].push(x[k]);
                self.wait[k].push(x[k]);
                y[k] = self.wait[k].read(d_clip) + self.clip[k].tick(x[k] / ce) * ce;
            }
            let level = self.env.tick(y[0].abs().max(y[1].abs()));
            let slow_db = self.slow.tick(if level > 1e-3 { curve.compress_db(lin_to_db(level)) } else { 0.0 }) * smooth;
            if slow_db < -1e-3 {
                let g = db_to_lin(slow_db);
                y = y.map(|v| v * g);
            }
            y = self.last.tick(self.main.tick(y, link), link);
            let full = [self.before[0].read(d_all), self.before[1].read(d_all)];
            [*l, *r] = std::array::from_fn(|k| if delta { full[k] - y[k] } else { y[k] } * lift);

            self.loud.tick(*l, *r);
            self.worst = self.worst.max(self.tp[0].tick(*l)).max(self.tp[1].tick(*r));
            self.tops[0] = self.tops[0].max(full[0].abs()).max(full[1].abs());
            self.tops[1] = self.tops[1].max(y[0].abs()).max(y[1].abs());
            self.dip = self.dip.min(slow_db + self.main.gain_db() + self.last.gain_db());
            self.count += 1;
            if self.count >= per_point {
                // Heights above the bottom of the picture, so that "nothing yet" is flat ground.
                for (k, top) in self.tops.iter().enumerate() {
                    c.viz.push(k, (lin_to_db(top.max(1e-5)) - ceil_db + UNDER).max(0.0));
                }
                c.viz.push(2, self.dip);
                self.age += 1;
                if self.age * per_point >= self.sr as usize / 2 {
                    self.deep.rotate_right(1);
                    (self.deep[0], self.age) = (0.0, 0);
                }
                self.deep[0] = self.deep[0].min(self.dip);
                c.viz.set(5, 1.0);
                (self.count, self.tops, self.dip) = (0, [0.0; 2], 0.0);
                let whole = self.loud.integrated().unwrap_or(NO_READING);
                c.viz.set(0, self.deep.iter().fold(0.0, |m, v| v.min(m)));
                c.viz.set(1, lin_to_db(self.worst).max(-90.0));
                c.viz.set(2, whole);
                c.viz.set(3, self.loud.momentary().max(NO_READING));
                c.viz.set(4, if whole > -70.0 { c.get(TARGET) - whole } else { 0.0 });
            }
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "ceiling",
        name: "Ceiling",
        kind: Kind::Effect,
        family: Family::Dynamics,
        tagline: "True-peak limiter with a loudness target to aim at",
        guide: "Use Ceiling as the last effect on a master or bus. Set Ceiling first (-1 dB for streaming) and Target to the loudness you want. Play the loudest part for at least five seconds and read drive_to_target: add that to Drive, let the reading restart, and repeat once, because limiting eats part of every push. Then judge the sound: turned_down should mostly stay under 4 dB; steady readings past 6 dB cost punch. If drums go soft, raise Clip share to 30 to 50 %. If bass crackles, lengthen Release or raise Smooth. If the level pumps, shorten Release. Compare with Match level on, and switch it off again before exporting. Loudness and true peak restart whenever playback starts or a control that affects them is moved, unless Keep reading is on. Target never changes the sound.",
        params: PARAMS,
        presets: &[
            Preset { name: "Streaming master", desc: "Clean limiting towards -14 LUFS with -1 dB true peak", values: &[("drive", 8.0), ("ceiling", -1.0), ("release", 120.0), ("smooth", 0.5), ("clip", 0.15)] },
            Preset { name: "Club master", desc: "Loud and firm, aiming at -8 LUFS; drums stay in front", values: &[("drive", 13.0), ("ceiling", -0.5), ("release", 45.0), ("smooth", 0.35), ("clip", 0.4), ("target", -8.0)] },
            Preset { name: "Safety net", desc: "Changes nothing until a peak gets through; for live sets and stems", values: &[("drive", 0.0), ("ceiling", -1.0), ("release", 60.0), ("smooth", 0.0), ("clip", 0.0), ("link", 1.0)] },
            Preset { name: "Drum bus smack", desc: "Mostly clipping, very fast recovery, sides move on their own", values: &[("drive", 11.0), ("ceiling", -2.0), ("release", 20.0), ("smooth", 0.0), ("clip", 0.7), ("link", 0.3), ("target", -10.0)] },
            Preset { name: "Acoustic and wide", desc: "Slow and gentle for acoustic, jazz and orchestral music", values: &[("drive", 4.0), ("ceiling", -1.0), ("release", 350.0), ("smooth", 0.8), ("clip", 0.0), ("link", 1.0), ("target", -16.0)] },
            Preset { name: "Podcast and speech", desc: "Evens out a voice and aims at -16 LUFS", values: &[("drive", 9.0), ("ceiling", -1.5), ("release", 160.0), ("smooth", 1.0), ("clip", 0.0), ("link", 1.0), ("target", -16.0)] },
            Preset { name: "Broadcast", desc: "Aims at -23 LUFS with a -1 dB ceiling, as European broadcasters ask", values: &[("drive", 0.0), ("ceiling", -1.0), ("release", 200.0), ("smooth", 0.6), ("clip", 0.0), ("link", 1.0), ("target", -23.0)] },
            Preset { name: "Flattened", desc: "Everything as loud as it goes, as an effect; for parallel use or demos", values: &[("drive", 22.0), ("ceiling", -1.0), ("release", 12.0), ("smooth", 0.2), ("clip", 0.5), ("target", -6.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "turned_down", unit: "dB", desc: "Deepest gain reduction of the last two seconds, 0 or negative. Clipping is not included." },
            MeterSpec { slot: 1, id: "true_peak", unit: "dBTP", desc: "Highest true peak of the output since the reading restarted." },
            MeterSpec { slot: 2, id: "loudness", unit: "LUFS", desc: "Integrated loudness of the output since the reading restarted. -99 means no reading yet." },
            MeterSpec { slot: 3, id: "momentary", unit: "LUFS", desc: "Loudness of the last 400 ms." },
            MeterSpec { slot: 4, id: "drive_to_target", unit: "dB", desc: "Add this to Drive to approach Target. Negative means lower Drive. Repeat after a new reading." },
        ],
        sidechain: false,
        new: || Box::new(Ceiling::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
