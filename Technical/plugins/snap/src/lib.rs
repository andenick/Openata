//! Snap: splits a sound into its hit and its body, and sets the level of each.

mod picture;
mod split;

use ct_core::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::{Crossover, OnePole};
use ct_dsp::shape::{Adaa1, OversamplePhase, Oversampler, Shaper};
use ct_dsp::util::{db_to_lin, lerp, lin_to_db};
use ct_ui::Plugin;
use split::{Detector, Parts, Times};

params! {
    ATTACK = P::db("attack", "Attack", -18.0, 18.0, 6.0).desc("Level of the hit itself. Up for more knock and definition, down to push a sound back or soften picking. Works the same on quiet and loud notes.");
    SUSTAIN = P::db("sustain", "Sustain", -18.0, 18.0, -3.0).desc("Level the sound moves to as it fades. Up brings out ring and room, down makes it tight and dry.");
    LENGTH = P::skew("length", "Hit length", 2.0, 120.0, 20.0, 18.0).unit(Unit::Ms).desc("How long the hit lasts before it counts as body. Short lifts only the click, long lifts the whole punch.");
    TONE = P::bipolar("tone", "Hit tone", 0.0).desc("Which part of the hit Attack works on. Left is the thump, right is the snap, centre is all of it evenly.");
    SPLIT = P::pct("split", "Band split", 0.6).desc("At 0 % the loudest drum moves the whole signal. At 100 % lows, mids and highs are shaped on their own, so a kick does not drag the hats along. Use low values on single drums and high values on loops.");
    CLIP = P::db("clip", "Clip", -18.0, 0.0, 0.0).desc("Rounds off peaks above this level, after the shaping. Pull it down to trade raised hits for loudness. At 0 dB it only catches overs.");
    OUTPUT = P::db("output", "Output", -24.0, 12.0, 0.0).desc("Final level, after the clip. Use it to compare fairly with the original.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blends the shaped sound with the original.");
    LISTEN = P::choice("listen", "Listen", &["All", "Hit", "Body"], 0).group("Detect").desc("Hear only what counts as the hit, or only the rest, to set Hit length and Threshold. The two add up to the original. Set back to All before you export.");
    THRESH = P::db("threshold", "Threshold", 0.5, 12.0, 1.5).group("Detect").desc("How big a jump in level counts as a hit. Raise it so that ghost notes and strumming noise are left alone.");
    TAIL = P::ms("tail", "Tail time", 60.0, 2000.0, 400.0).group("Detect").desc("How long Sustain keeps comparing with the last hit. Short acts just after the hit, long reaches into the room.");
    AHEAD = P::toggle("look_ahead", "Look ahead", true).group("Detect").desc("Moves 2 ms before the hit, so that the very first edge is raised or softened in full. Turn it off when playing live: latency drops from 2.1 to 0.1 ms.");
    LOW_X = P::hz("low_below", "Low below", 60.0, 600.0, 180.0).group("Bands").desc("Where the low band ends. Used by Band split and Hit tone.");
    HIGH_X = P::hz("high_above", "High above", 1000.0, 10000.0, 3000.0).group("Bands").desc("Where the high band starts. Used by Band split and Hit tone.");
}

const AHEAD_MS: f32 = 2.0;
/// The clip starts bending this far (linear) under its ceiling.
const KNEE: f64 = 0.12;

/// What a soft clip at 1 takes away, as a signed amount to add. Quadratic knee, exact zero below it.
struct Excess;
impl Shaper for Excess {
    fn f(&self, x: f64) -> f64 {
        let over = x.abs() - (1.0 - KNEE);
        if over <= 0.0 {
            0.0
        } else if over < 2.0 * KNEE {
            -over * over / (4.0 * KNEE) * x.signum()
        } else {
            (KNEE - over) * x.signum()
        }
    }
    fn ad(&self, x: f64) -> f64 {
        let over = x.abs() - (1.0 - KNEE);
        if over <= 0.0 {
            0.0
        } else if over < 2.0 * KNEE {
            -over.powi(3) / (12.0 * KNEE)
        } else {
            -2.0 / 3.0 * KNEE * KNEE - 0.5 * ((over - KNEE).powi(2) - KNEE * KNEE)
        }
    }
}

/// Attack gain in dB for the low, mid and high band: Tone takes away from the far end only, so the
/// Attack setting stays the true maximum.
fn tilt(attack_db: f32, tone: f32) -> [f32; 3] {
    [attack_db * (1.0 - tone.max(0.0)), attack_db * (1.0 - 0.5 * tone.abs()), attack_db * (1.0 + tone.min(0.0))]
}

/// Gain in dB for one band. Both settings are reached in full: Attack by a pure hit, Sustain by a
/// sound that has faded right out.
#[inline]
fn gain_db(p: Parts, attack_db: f32, sustain_db: f32) -> f32 {
    attack_db * p.hit + sustain_db * p.tail * (1.0 - p.hit)
}

struct Channel {
    line: DelayLine,
    low: OnePole,
    high: OnePole,
    /// Dry signal and shaped signal, waiting for the clipper.
    dry: DelayLine,
    wet: DelayLine,
    clip: Adaa1<Excess>,
}
impl Channel {
    fn new() -> Self {
        Self { line: DelayLine::new(), low: OnePole::new(), high: OnePole::new(), dry: DelayLine::new(), wet: DelayLine::new(), clip: Adaa1::new(Excess) }
    }
}

struct Snap {
    sr: f32,
    times: Times,
    /// Detection bands per channel; steeper than the ones the gain is applied to.
    xo: [Crossover; 2],
    /// Low, mid, high, everything.
    det: [Detector; 4],
    parts: [Parts; 3],
    ch: [Channel; 2],
    os: [Oversampler; 2],
    crest: f32,
    crest_hold: usize,
    ahead: f32,
    watch: Watch,
}

/// Records one hit at a time, input against output, for the picture.
struct Watch {
    t: f32,
    drawn: usize,
    armed: bool,
    env: [f32; 2],
    hits: u32,
    gain: [f32; 2],
}

/// Picture time axis: 256 points over 400 ms, square-root spaced so the hit gets the room.
pub(crate) const SPAN_MS: f32 = 400.0;

impl Snap {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            times: Times::default(),
            xo: std::array::from_fn(|_| Crossover::new()),
            det: Default::default(),
            parts: Default::default(),
            ch: std::array::from_fn(|_| Channel::new()),
            os: std::array::from_fn(|_| Oversampler::new()),
            crest: 1.0,
            crest_hold: 0,
            ahead: 0.0,
            watch: Watch { t: SPAN_MS, drawn: 0, armed: true, env: [0.0; 2], hits: 0, gain: [0.0; 2] },
        }
    }
    fn ahead_samples(sr: f32) -> usize {
        (AHEAD_MS * 0.001 * sr).round() as usize
    }
}

impl Processor for Snap {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for xo in &mut self.xo {
            xo.prepare(sr, &[180.0, 3000.0]);
        }
        for os in &mut self.os {
            os.prepare(sr, 4, OversamplePhase::LowLatency);
        }
        for c in &mut self.ch {
            c.low.prepare(sr);
            c.high.prepare(sr);
            for d in [&mut c.line, &mut c.dry, &mut c.wet] {
                d.prepare(sr, 5.0);
            }
        }
        self.reset();
    }
    fn reset(&mut self) {
        (self.crest, self.crest_hold) = (1.0, 0);
        self.xo.iter_mut().for_each(Crossover::reset);
        self.os.iter_mut().for_each(Oversampler::reset);
        for c in &mut self.ch {
            c.low.reset();
            c.high.reset();
            c.line.reset();
            c.dry.reset();
            c.wet.reset();
            c.clip.reset();
        }
        self.det = Default::default();
        self.parts = Default::default();
        self.ahead = -1.0;
        self.watch = Watch { t: SPAN_MS, drawn: 0, armed: true, env: [0.0; 2], hits: 0, gain: [0.0; 2] };
    }
    fn latency_for(&self, p: &dyn Fn(usize) -> f32) -> usize {
        self.os[0].latency() + if p(AHEAD) >= 0.5 { Self::ahead_samples(self.sr) } else { 0 }
    }
    fn tail(&self) -> f32 {
        0.05
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        if c.any_changed(&[LENGTH, THRESH, TAIL]) {
            self.times = Times::new(self.sr, c.get(LENGTH), c.get(TAIL), c.get(THRESH));
        }
        if c.any_changed(&[LOW_X, HIGH_X]) {
            let f = [c.get(LOW_X), c.get(HIGH_X)];
            self.xo.iter_mut().for_each(|x| x.set_freqs(&f));
            for ch in &mut self.ch {
                ch.low.set_freq(f[0]);
                ch.high.set_freq(f[1]);
            }
        }
        let attack = tilt(c.get(ATTACK), c.get(TONE));
        let sustain = c.get(SUSTAIN);
        let split = c.get(SPLIT);
        let listen = c.choice(LISTEN);
        // Holds of 14 ms on the lows and 6 ms above cover half a period from 36 and 83 Hz.
        let hold = [0.014, 0.006, 0.006, 0.014].map(|s| (s * self.sr) as u32);
        // The attack edge itself must be let through, so rising hits are followed at once and only
        // falls are smoothed; look-ahead has time for a soft start.
        let look = c.on(AHEAD);
        let rise = 1.0 - (-1.0 / ((if look { 0.4 } else { 0.05 }) * 0.001 * self.sr)).exp();
        let fall = 1.0 - (-1.0 / (0.002 * self.sr)).exp();
        let n_ahead = Self::ahead_samples(self.sr);
        let target = if look { 1.0 } else { 0.0 };
        if self.ahead < 0.0 {
            self.ahead = target;
        }
        let ahead_step = 1.0 / (0.01 * self.sr);
        let (mut ceil, mut out, mut mix) = (c.ramp_db(CLIP), c.ramp_db(OUTPUT), c.ramp(MIX));
        let lat = self.os[0].latency();
        let dt = 1000.0 / self.sr;
        let env_fall = (-dt / 20.0).exp();
        let mut shown = self.watch.gain;
        let hold_samples = (0.005 * self.sr) as usize;
        let release = (-1.0 / (0.04 * self.sr)).exp();
        for (l, r) in l.iter_mut().zip(r) {
            let bands = [self.xo[0].tick(*l), self.xo[1].tick(*r)];
            let all = self.det[3].tick(l.abs().max(r.abs()), hold[3], &self.times);
            for b in 0..3 {
                let own = self.det[b].tick(bands[0][b].abs().max(bands[1][b].abs()), hold[b], &self.times);
                // The filters leak: what a kick leaves in the bands above it, 30 to 40 dB down, must not
                // be taken for a hit of theirs.
                let real = ((self.det[b].fast / self.det[3].fast - 0.012) / 0.02).clamp(0.0, 1.0);
                let hit = lerp(all.hit, own.hit * real, split);
                let tail = lerp(all.tail, own.tail * real, split);
                let p = &mut self.parts[b];
                p.hit += (hit - p.hit) * if hit > p.hit { rise } else { fall };
                p.tail += (tail - p.tail) * if tail < p.tail { rise } else { fall };
            }
            let db: [f32; 3] = std::array::from_fn(|b| gain_db(self.parts[b], attack[b], sustain));
            let g = db.map(|d| if d == 0.0 { 1.0 } else { db_to_lin(d) });
            self.ahead += (target - self.ahead).clamp(-ahead_step, ahead_step);
            let (cl, m, o) = (ceil.tick(), mix.tick(), out.tick());
            let (mut dry, mut wet) = ([0.0; 2], [0.0; 2]);
            for (k, s) in [&mut *l, &mut *r].into_iter().enumerate() {
                let ch = &mut self.ch[k];
                ch.line.push(*s);
                let x = match self.ahead {
                    0.0 => *s,
                    1.0 => ch.line.read(n_ahead),
                    a => lerp(*s, ch.line.read(n_ahead), a),
                };
                // First-order bands that add up to the input exactly.
                let low = ch.low.tick_lp(x);
                let high = x - ch.high.tick_lp(x);
                let band = [low, x - low - high, high];
                // Written as a difference from the input, so neutral settings change no bit.
                let mut y = x;
                for b in 0..3 {
                    let p = self.parts[b];
                    match listen {
                        1 => y += band[b] * (p.hit - 1.0),
                        2 => y -= band[b] * p.hit,
                        _ => y += band[b] * (g[b] - 1.0),
                    }
                }
                let clip = &mut self.ch[k].clip;
                let excess = self.os[k].tick(y / cl, |v| clip.tick(v)) * cl;
                let ch = &mut self.ch[k];
                ch.dry.push(x);
                ch.wet.push(y);
                dry[k] = ch.dry.read(lat);
                wet[k] = ch.wet.read(lat) + excess;
            }
            // The decimation filter can put sharp peaks back above the clip. Catch them with
            // stereo gain, holding across nearby crests so a steady tone does not gain new harmonics.
            let ratio = wet[0].abs().max(wet[1].abs()) / cl;
            if ratio > 1.0 && ratio >= 0.99 * self.crest {
                self.crest = ratio.max(self.crest);
                self.crest_hold = hold_samples;
            } else if self.crest_hold > 0 {
                self.crest_hold -= 1;
            } else {
                self.crest = (self.crest * release).max(1.0);
            }
            // Round into 3.5 % of headroom (0.30 dB), with unit slope at the ceiling.
            let over = self.crest - 1.0;
            let trim = (1.0 + 0.035 * over / (0.035 + over)) / self.crest;
            *l = (dry[0] + (wet[0] * trim - dry[0]) * m) * o;
            *r = (dry[1] + (wet[1] * trim - dry[1]) * m) * o;
            let seen = [dry[0].abs().max(dry[1].abs()), l.abs().max(r.abs())];
            // The picture.
            let w = &mut self.watch;
            for (e, s) in w.env.iter_mut().zip(seen) {
                *e = s.max(*e * env_fall);
            }
            if all.hit < 0.25 {
                w.armed = true;
            }
            if w.armed && w.t >= SPAN_MS && all.hit > 0.5 && self.det[3].fast > 1e-3 {
                // The delayed audio reaches this point later than the detector.
                w.t = -(lat as f32 * dt) - self.ahead * AHEAD_MS;
                w.drawn = 0;
                w.armed = false;
                w.hits += 1;
                c.viz.set(3, w.hits as f32);
                shown = [0.0; 2];
            }
            if w.t < SPAN_MS {
                w.t += dt;
                let col = ((w.t.max(0.0) / SPAN_MS).sqrt() * 255.0).min(255.0) as usize;
                for k in w.drawn..=col {
                    c.viz.set_curve(0, k, w.env[0]);
                    c.viz.set_curve(1, k, w.env[1]);
                }
                w.drawn = col;
            }
            shown = db.iter().fold(shown, |s, d| [s[0].max(*d), s[1].min(*d)]);
        }
        // Largest boost and cut, falling back over about half a second.
        let back = (-(c.n as f32) / (0.5 * self.sr)).exp();
        self.watch.gain = shown.map(|g| g * back);
        c.viz.set(0, shown[0]);
        c.viz.set(1, shown[1]);
        c.viz.set(2, self.parts.iter().fold(0.0f32, |a, p| a.max(p.hit)));
        c.viz.set(4, self.watch.t);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "snap",
        name: "Snap",
        kind: Kind::Effect,
        family: Family::Dynamics,
        tagline: "Separate levels for the hit and what rings after it",
        guide: "Use Snap to make drums punchier or softer, or to dry up or bring out room and ring, without a threshold to chase: it reacts to jumps in level, not to level. Set Attack first (+3 to +8 dB for more punch, -3 to -8 dB to push a sound back), then Sustain (-3 to -8 dB for tight, +3 to +6 dB for room). Hit length decides what Attack grabs: 5 ms is only the click, 20 ms the normal punch, 50 ms and up the whole front of a tom or kick. On full loops raise Band split so that a kick does not lift the hats; on one drum lower it to keep its tone. Raised hits raise the peak level: read the boost meter and the output peak, then pull Clip down by 2 to 6 dB to keep the punch and lose the overs. Return Listen to All before exporting.",
        params: PARAMS,
        presets: &[
            Preset { name: "Snare up front", desc: "More crack on a snare, with a little less ring behind it", values: &[("attack", 8.0), ("sustain", -4.0), ("length", 14.0), ("tone", 0.25), ("split", 0.2), ("clip", -1.0)] },
            Preset { name: "Drum bus lift", desc: "Gentle punch for a whole kit; hats and cymbals stay where they are", values: &[("attack", 3.5), ("sustain", 0.0), ("length", 22.0), ("split", 0.9)] },
            Preset { name: "Kick knock", desc: "Lifts the thump and front of a kick and shortens the boom", values: &[("attack", 7.0), ("sustain", -7.0), ("length", 38.0), ("tone", -0.35), ("split", 0.3), ("tail", 250.0)] },
            Preset { name: "Dry the room", desc: "Pulls room and ring out of recorded drums, leaving hits alone", values: &[("attack", 0.0), ("sustain", -14.0), ("tail", 700.0), ("split", 0.8)] },
            Preset { name: "Big room", desc: "Brings up the space and ring between hits, for overheads and room mics", values: &[("attack", -3.0), ("sustain", 10.0), ("tail", 900.0), ("split", 0.5), ("clip", -3.0)] },
            Preset { name: "Soften the pick", desc: "Takes the edge off acoustic guitar, bass or piano without dulling the note", values: &[("attack", -9.0), ("sustain", 0.0), ("length", 10.0), ("tone", 0.6), ("split", 1.0)] },
            Preset { name: "Loud and square", desc: "Hits raised hard into the clipper, for aggressive drums and percussion", values: &[("attack", 12.0), ("sustain", 3.0), ("length", 12.0), ("clip", -9.0), ("output", 4.0), ("split", 0.4)] },
            Preset { name: "Loop to clicks", desc: "Only the ticks of a loop remain; layer it under the original or feed a reverb", values: &[("attack", 6.0), ("length", 4.0), ("listen", 1.0), ("split", 1.0), ("threshold", 3.0)] },
            Preset { name: "Swell", desc: "Removes hits and raises what follows, so plucks and keys fade in", values: &[("attack", -18.0), ("sustain", 9.0), ("length", 90.0), ("split", 0.0), ("tail", 1200.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "boost", unit: "dB", desc: "Largest gain applied to any band lately. Falls back over half a second." },
            MeterSpec { slot: 1, id: "cut", unit: "dB", desc: "Largest cut applied to any band lately, as a negative number." },
            MeterSpec { slot: 2, id: "hit", unit: "", desc: "How much of the sound counts as a hit right now, 0 to 1. If it never rises, lower Threshold." },
            MeterSpec { slot: 3, id: "hits", unit: "", desc: "Hits drawn since the last reset (at most one every 400 ms)." },
        ],
        sidechain: false,
        new: || Box::new(Snap::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};

/// The gain a plain drum hit would get, for the picture when nothing is playing: a drum with
/// some ring run through the real detector at 8 kHz. Returns input level, output level and gain in dB.
pub(crate) fn model(attack: f32, sustain: f32, length: f32, tail: f32, thresh: f32, points: usize) -> Vec<[f32; 3]> {
    let sr = 8000.0;
    let times = Times::new(sr, length, tail, thresh);
    let (mut d, mut smooth) = (Detector::default(), Parts::default());
    let n = (SPAN_MS * 0.001 * sr) as usize;
    let g: Vec<[f32; 3]> = (0..=n)
        .map(|i| {
            let ms = i as f32 * 1000.0 / sr;
            let x = (-ms / 50.0).exp() * 0.75 + 0.25 * (-ms / 220.0).exp();
            let p = d.tick(x, 40, &times);
            smooth.hit = if i == 0 { p.hit } else { smooth.hit + (p.hit - smooth.hit) * if p.hit > smooth.hit { 0.9 } else { 0.06 } };
            smooth.tail += (p.tail - smooth.tail) * 0.06;
            let db = gain_db(smooth, attack, sustain);
            [lin_to_db(x), lin_to_db(x) + db, db]
        })
        .collect();
    (0..points).map(|k| g[(((k as f32 / (points - 1) as f32).powi(2) * n as f32) as usize).min(n)]).collect()
}
