//! Tracer: one drawn line moves volume, filter, pan and drive, locked to the beat or started by hits.

mod curve;
mod picture;

use ct_core::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::{LinkwitzRiley4, Svf, SvfMode};
use ct_dsp::shape::{Adaa1, Algebraic, OversamplePhase, Oversampler, shape};
use ct_dsp::util::{self, smoothstep};
use ct_ui::Plugin;
use curve::{Curve, Join, MAX, SHAPES, factory, swing, window};

const fn point(id: &'static str, name: &'static str, height: f32) -> P {
    P::lin(id, name, 0.0, 1.0, height).unit(Unit::Percent).smooth(0.0).desc(
        "Height of one point of the drawn line, evenly spaced through the loop. Used while Shape is Drawn. Points past the Points setting are ignored.",
    )
}

params! {
    SHAPE = P::choice("shape", "Shape", SHAPES, 8).desc("The line. Pick a ready-made one, or draw in the picture: drawing copies the line into your own points and switches this to Drawn.");
    LENGTH = P::sync("length", "Length", sync::D_1_BAR).desc("How long one pass of the line takes. Locked to the song position, so loops repeat exactly.");
    VOLUME = P::bipolar("volume", "Volume", 0.8).desc("How much the line moves loudness. At 100 % the bottom of the line is silence. Negative values turn the line upside down.");
    FILTER = P::bipolar("filter", "Filter", 0.35).desc("How far the line closes the filter. A high line is open, a low line is closed. Negative values turn the line upside down.");
    PAN = P::bipolar("pan", "Pan", 0.0).desc("Moves the sound across the stereo field. A high line is right, a low line is left, the middle is centre.");
    DRIVE = P::bipolar("drive", "Drive", 0.0).desc("Lets the line push the sound into a saturator. A high line is dirtier. Loudness stays about the same.");
    SMOOTH = P::pct("smooth", "Smooth", 0.08).desc("Rounds the corners of the line. Low is tight and percussive, high turns any shape into a soft swell.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Balance between the untouched and the moving sound. Lower it to keep some of the original underneath.");
    RUN = P::choice("run", "Run", &["Beat", "Free", "Input hits", "Side hits"], 0).group("Time").desc("What moves the line: the song position, a free clock, or every hit heard in the input or the sidechain. Hits still use Length.");
    RATE = P::hz("free_rate", "Free rate", 0.02, 20.0, 0.5).group("Time").desc("Passes per second when Run is Free. Slow values make drifting textures, fast ones a tremble.");
    ONCE = P::toggle("once", "Once per hit", true).group("Time").desc("With hits: play the line once and hold its last point until the next hit. Off keeps looping from each hit.");
    SENSE = P::pct("sensitivity", "Sensitivity", 0.6).group("Time").desc("How small a hit still starts the line in the two hits modes. Raise it if hits are missed, lower it if it stutters.");
    OFFSET = P::lin("offset", "Offset", -0.5, 0.5, 0.0).unit(Unit::Percent).group("Time").desc("Slides the whole line earlier or later within the loop, for off-beat feels.");
    SPREAD = P::lin("spread", "Spread", 0.0, 0.5, 0.0).unit(Unit::Percent).group("Time").desc("Lets the right side read the line ahead of the left, so the movement travels across the stereo field.");
    POINTS = P::choice("points", "Points", &["8", "12", "16", "24", "32"], 4).group("Line").desc("How many points the line has. 16 over one bar is a step per sixteenth, 12 and 24 give triplets.");
    JOIN = P::choice("join", "Join", &["Steps", "Lines", "Round"], 1).group("Line").desc("How points connect. Steps holds each one. Lines joins them but keeps jumps over half the height as clean edges. Round makes everything a curve.");
    SWING = P::lin("swing", "Swing", 0.5, 0.75, 0.5).unit(Unit::Percent).group("Line").desc("Delays every second point for a shuffled feel. 50 % is straight, 67 % is a triplet shuffle.");
    TYPE = P::choice("filter_type", "Type", &["Low-pass", "High-pass", "Band-pass"], 0).group("Filter").desc("Low-pass darkens as the line falls, high-pass thins out as it falls, band-pass sweeps a narrow window.");
    CLOSED = P::hz("closed_at", "Closed at", 40.0, 8000.0, 150.0).group("Filter").desc("Where the filter ends up at the bottom of the line with Filter at 100 %. Try 150 Hz for low-pass, 3 kHz for high-pass.");
    RESO = P::pct("resonance", "Resonance", 0.15).group("Filter").desc("Emphasis at the filter frequency. High values whistle and make the sweep obvious.");
    KEEP = P::hz("keep_below", "Keep below", 20.0, 500.0, 20.0).group("Blend").desc("Leaves everything under this frequency alone, so bass stays steady while the top moves. 20 Hz is off.");
    LEVEL = P::db("level", "Level", -18.0, 18.0, 0.0).group("Blend").desc("Loudness of the moving sound before Mix. Raise it to make up for a line that spends time low.");
    P1 = point("p01", "Point 1", 1.00);
    P2 = point("p02", "Point 2", 0.82);
    P3 = point("p03", "Point 3", 0.64);
    P4 = point("p04", "Point 4", 0.50);
    P5 = point("p05", "Point 5", 0.38);
    P6 = point("p06", "Point 6", 0.28);
    P7 = point("p07", "Point 7", 0.20);
    P8 = point("p08", "Point 8", 0.14);
    P9 = point("p09", "Point 9", 0.75);
    P10 = point("p10", "Point 10", 0.60);
    P11 = point("p11", "Point 11", 0.46);
    P12 = point("p12", "Point 12", 0.34);
    P13 = point("p13", "Point 13", 0.90);
    P14 = point("p14", "Point 14", 0.72);
    P15 = point("p15", "Point 15", 0.55);
    P16 = point("p16", "Point 16", 0.40);
    P17 = point("p17", "Point 17", 1.00);
    P18 = point("p18", "Point 18", 0.80);
    P19 = point("p19", "Point 19", 0.62);
    P20 = point("p20", "Point 20", 0.46);
    P21 = point("p21", "Point 21", 0.32);
    P22 = point("p22", "Point 22", 0.20);
    P23 = point("p23", "Point 23", 0.12);
    P24 = point("p24", "Point 24", 0.06);
    P25 = point("p25", "Point 25", 0.30);
    P26 = point("p26", "Point 26", 0.40);
    P27 = point("p27", "Point 27", 0.50);
    P28 = point("p28", "Point 28", 0.60);
    P29 = point("p29", "Point 29", 0.70);
    P30 = point("p30", "Point 30", 0.80);
    P31 = point("p31", "Point 31", 0.90);
    P32 = point("p32", "Point 32", 1.00);
}

/// Drive in dB at the top of the line with Drive at 100 %.
const DRIVE_DB: f32 = 30.0;
/// Level assumed before anything has been heard, for matching the saturator's loudness.
const REFERENCE: f32 = 0.2;

/// What the line does at height `h`, before any audio is involved. The picture prints the same
/// numbers the sound uses.
fn turned(h: f32, amount: f32) -> f32 {
    if amount >= 0.0 { h } else { 1.0 - h }
}
fn volume_gain(h: f32, amount: f32) -> f32 {
    1.0 - amount.abs() * (1.0 - turned(h, amount))
}
fn drive_db(h: f32, amount: f32) -> f32 {
    DRIVE_DB * amount.abs() * turned(h, amount)
}
fn cutoff(h: f32, amount: f32, kind: usize, closed: f32) -> f32 {
    let open = [20_000.0f32, 20.0, 10_000.0][kind];
    let shut = amount.abs() * (1.0 - turned(h, amount));
    open * (closed / open).powf(shut)
}

/// Finds the start of hits. A quick envelope is compared with a lazy one that rises slowly but
/// falls at once, so the detector is ready again as soon as a sound decays, however loud it was.
#[derive(Default)]
struct Onsets {
    quick: f32,
    lazy: f32,
    wait: u32,
    armed: bool,
}
impl Onsets {
    /// `ratio` and `floor` are linear.
    fn tick(&mut self, x: f32, ratio: f32, floor: f32, sr: f32) -> bool {
        self.quick = x.max(self.quick * (1.0 - 1.0 / (0.06 * sr)));
        self.lazy = (self.lazy + (self.quick - self.lazy) / (0.015 * sr)).min(self.quick);
        self.wait = self.wait.saturating_sub(1);
        let up = self.quick > ratio * self.lazy;
        let hit = up && self.armed && self.wait == 0 && self.quick > floor;
        if hit {
            self.armed = false;
            self.wait = (0.04 * sr) as u32;
        } else if self.quick < ratio.sqrt() * self.lazy || self.quick < 1e-5 {
            self.armed = true;
        }
        hit
    }
}

struct Side {
    clean: DelayLine,
    low: DelayLine,
    split: LinkwitzRiley4,
    up: Oversampler,
    clip: Adaa1<Algebraic>,
    filt: [Svf; 2],
    /// The line's recent past, so that filter, volume and pan meet the delayed audio in time.
    past: [f32; 128],
    /// Height right now, and a fading correction that hides jumps when the line is changed.
    height: f32,
    patch: f32,
}

struct Tracer {
    sr: f32,
    side: [Side; 2],
    curve: Curve,
    latency: usize,
    w: usize,
    /// Position of the free clock and of the line since the last hit, in loops.
    clock: f64,
    since: f64,
    next_beat: f64,
    playing: bool,
    fresh: bool,
    driving: bool,
    filtering: bool,
    detect: Onsets,
    /// Mean square of the input, quick to rise and slow to fall. Drive is matched to it.
    power: f32,
    hits: u32,
    bin: usize,
    env: [f32; 2],
    acc: [f32; 2],
}

impl Tracer {
    fn new() -> Self {
        let side = || Side {
            clean: DelayLine::new(),
            low: DelayLine::new(),
            split: LinkwitzRiley4::new(),
            up: Oversampler::new(),
            clip: Adaa1::new(Algebraic),
            filt: [Svf::new(), Svf::new()],
            past: [0.0; 128],
            height: 0.0,
            patch: 0.0,
        };
        Self {
            sr: 48_000.0,
            side: [side(), side()],
            curve: Curve::new(&[1.0], Join::Lines, true),
            latency: 0,
            w: 0,
            clock: 0.0,
            since: 1e9,
            next_beat: 0.0,
            playing: false,
            fresh: true,
            driving: false,
            filtering: false,
            detect: Onsets { armed: true, ..Default::default() },
            power: REFERENCE * REFERENCE,
            hits: 0,
            bin: 0,
            env: [0.0; 2],
            acc: [0.0; 2],
        }
    }
}

const POINT_COUNTS: [usize; 5] = [8, 12, 16, 24, 32];

/// Points in use, from the drawn heights or a factory shape. `get` reads a parameter.
fn points(get: impl Fn(usize) -> f32) -> ([f32; MAX], usize) {
    let (n, shape) = (POINT_COUNTS[(get(POINTS) as usize).min(4)], get(SHAPE) as usize);
    (std::array::from_fn(|k| if shape == 0 { get(P1 + k) } else { factory(shape, k.min(n - 1), n) }), n)
}

impl Processor for Tracer {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for s in &mut self.side {
            s.clean.prepare(sr, 5.0);
            s.low.prepare(sr, 5.0);
            s.split.prepare(sr);
            s.up.prepare(sr, 8, OversamplePhase::Linear);
            s.filt.iter_mut().for_each(|f| f.prepare(sr));
        }
        self.latency = self.side[0].up.latency().min(127);
        self.reset();
    }
    fn reset(&mut self) {
        for s in &mut self.side {
            s.clean.reset();
            s.low.reset();
            s.split.reset();
            s.up.reset();
            s.clip.reset();
            s.filt.iter_mut().for_each(Svf::reset);
            s.past = [0.0; 128];
            s.patch = 0.0;
        }
        self.detect = Onsets { armed: true, ..Default::default() };
        self.power = REFERENCE * REFERENCE;
        (self.clock, self.since, self.fresh) = (0.0, 1e9, true);
        (self.env, self.acc, self.hits) = ([0.0; 2], [0.0; 2], 0);
    }
    fn latency(&self) -> usize {
        self.latency
    }
    fn tail(&self) -> f32 {
        0.1
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let run = c.choice(RUN);
        let by_hits = run >= 2;
        let once = by_hits && c.on(ONCE);
        let mut jump = false;
        if c.any_changed(&[SHAPE, POINTS, JOIN, RUN, ONCE]) || (P1..=P32).any(|i| c.changed(i)) {
            let (p, n) = points(|i| c.get(i));
            self.curve = Curve::new(&p[..n], Join::of(c.choice(JOIN)), !once);
            jump = true;
        }
        jump |= c.any_changed(&[LENGTH, OFFSET, SPREAD, SMOOTH, SWING]);

        let beats = sync::in_meter(c.choice(LENGTH), c.transport.beats_per_bar);
        let beat_step = c.transport.bpm / 60.0 / self.sr as f64;
        jump |= run == 0 && ((c.transport.beat - self.next_beat).abs() > 1e-4 || c.transport.playing != self.playing);
        self.next_beat = c.transport.beat + c.n as f64 * beat_step;
        self.playing = c.transport.playing;
        let step = if run == 1 { c.get(RATE) as f64 / self.sr as f64 } else { beat_step / beats };
        // Never narrower than 1 ms, which is what keeps a hard gate from ticking.
        let win = window(c.get(SMOOTH)).max(0.001 * self.sr as f64 * step).min(0.5);
        let n = POINT_COUNTS[c.choice(POINTS)];
        let (offset, spread, shuffle) = (c.get(OFFSET) as f64, c.get(SPREAD) as f64, c.get(SWING) as f64);
        let (ratio, floor) = (util::db_to_lin(16.0 - 13.0 * c.get(SENSE)), util::db_to_lin(-24.0 - 30.0 * c.get(SENSE)));

        let (mut volume, mut filter, mut pan, mut drive) = (c.ramp(VOLUME), c.ramp(FILTER), c.ramp(PAN), c.ramp(DRIVE));
        let (mut mix, mut level) = (c.ramp(MIX), c.ramp_db(LEVEL));
        let (kind, closed) = (c.choice(TYPE), c.get(CLOSED));
        let keep = c.get(KEEP) > 20.5;
        if c.changed(KEEP) {
            self.side.iter_mut().for_each(|s| s.split.set_freq(c.get(KEEP)));
        }
        let moving = |i: usize| c.get(i) != 0.0 || c.changed(i);
        let (driving, filtering) = (moving(DRIVE), moving(FILTER));
        if driving && !self.driving {
            self.side.iter_mut().for_each(|s| (s.up.reset(), s.clip.reset()).0);
        }
        if filtering && !self.filtering {
            self.side.iter_mut().flat_map(|s| &mut s.filt).for_each(Svf::reset);
        }
        (self.driving, self.filtering) = (driving, filtering);
        let q = 8f32.powf(c.get(RESO));
        let stages = match kind {
            0 => [(SvfMode::Lowpass, 0.5412), (SvfMode::Lowpass, 1.0 * q)],
            1 => [(SvfMode::Highpass, 0.5412), (SvfMode::Highpass, 1.0 * q)],
            _ => [(SvfMode::Bandpass, 0.7 * q), (SvfMode::Bandpass, 0.5)],
        };
        let heal = (-1.0 / (0.0015 * self.sr)).exp();
        let env_fall = (-1.0 / (0.012 * self.sr)).exp();
        let (rise, fall) = (1.0 / (0.05 * self.sr), 1.0 / (0.4 * self.sr));
        let d = self.latency;
        let mut last = (1.0, 0.0, 0.0, 0.0);

        for i in 0..c.n {
            let x = [l[i], r[i]];
            let place = match run {
                0 => c.beat_at(i) / beats,
                1 => {
                    self.clock = (self.clock + step).fract();
                    self.clock
                }
                _ => {
                    let key = match c.sidechain {
                        Some((a, b)) if run == 3 => a[i].abs().max(b[i].abs()),
                        _ => x[0].abs().max(x[1].abs()),
                    };
                    self.since = (self.since + step).min(1e9);
                    if self.detect.tick(key, ratio, floor, self.sr) {
                        self.since = 0.0;
                        self.hits = self.hits.wrapping_add(1);
                        jump = true;
                    }
                    self.since
                }
            };
            let at = |extra: f64| {
                let p = place - offset + extra;
                if once { swing(p.min(1.0), shuffle, n) } else { swing(p - p.floor(), shuffle, n) }
            };
            let now = at(0.0);
            self.w = (self.w + 1) & 127;
            for (k, s) in self.side.iter_mut().enumerate() {
                let h = if k == 1 && spread == 0.0 { self.curve.mean(now, win) } else { self.curve.mean(if k == 0 { now } else { at(spread) }, win) };
                if jump && !self.fresh {
                    s.patch = s.height - h;
                }
                s.patch *= heal;
                s.height = (h + s.patch).clamp(0.0, 1.0);
                if self.fresh {
                    s.past = [s.height; 128];
                }
                s.past[self.w] = s.height;
            }
            (jump, self.fresh) = (false, false);

            let (va, fa, pa, da) = (volume.tick(), filter.tick(), pan.tick(), drive.tick());
            let (m, trim) = (mix.tick(), level.tick());
            let then = (self.w + 128 - d) & 127;
            let place_now = pa * (2.0 * self.side[0].past[then] - 1.0);
            let angle = (place_now + 1.0) * std::f32::consts::FRAC_PI_4;
            let pans = [std::f32::consts::SQRT_2 * angle.cos(), std::f32::consts::SQRT_2 * angle.sin()];
            let mut out = [0.0; 2];
            let mut dry_peak = 0.0f32;
            let p = 0.5 * (x[0] * x[0] + x[1] * x[1]);
            self.power += (p - self.power) * if p > self.power { rise } else { fall };
            let reference = self.power.sqrt().clamp(0.02, 1.0);
            for (k, s) in self.side.iter_mut().enumerate() {
                let (low, body) = if keep { s.split.tick(x[k]) } else { (0.0, x[k]) };
                s.low.push(low);
                s.clean.push(body);
                let (low, clean, h) = (s.low.read(d), s.clean.read(d), s.past[then]);
                let mut y = clean;
                if driving {
                    let db = drive_db(s.height, da);
                    let g = 10f32.powf(db * 0.05);
                    // The second factor takes back what clipping adds in density.
                    let undo = reference / shape(&Algebraic, reference * g) * (1.0 - 0.27 * (db / DRIVE_DB).powi(2));
                    let clip = &mut s.clip;
                    let dirty = s.up.tick(body, |v| clip.tick(v * g) * undo);
                    y += (dirty - y) * smoothstep((drive_db(h, da) / 4.0).min(1.0));
                    last.3 = db;
                }
                if filtering {
                    let hz = cutoff(h, fa, kind, closed);
                    let mut z = y;
                    for (f, (mode, q)) in s.filt.iter_mut().zip(stages) {
                        f.set(mode, hz, q, 0.0);
                        z = f.tick(z);
                    }
                    y += (z - y) * smoothstep((fa.abs() / 0.03).min(1.0));
                    if k == 0 {
                        last.1 = hz;
                    }
                }
                let g = volume_gain(h, va);
                if k == 0 {
                    last.0 = g;
                }
                let wet = y * g * pans[k] * trim + low;
                let dry = clean + low;
                dry_peak = dry_peak.max(dry.abs());
                out[k] = dry + (wet - dry) * m;
            }
            last.2 = place_now;
            (l[i], r[i]) = (out[0], out[1]);

            // Loudness of input and output by position in the loop, for the picture.
            for (k, v) in [dry_peak, out[0].abs().max(out[1].abs())].into_iter().enumerate() {
                self.env[k] = v.max(self.env[k] * env_fall);
                self.acc[k] = self.acc[k].max(self.env[k]);
            }
            let shown = if once { place.min(0.9999) } else { place - place.floor() };
            let bin = (shown * 256.0) as usize & 255;
            if bin != self.bin {
                c.viz.set_curve(0, self.bin, self.acc[0]);
                c.viz.set_curve(1, self.bin, self.acc[1]);
                self.bin = bin;
                self.acc = [0.0; 2];
            }
            c.viz.set(1, shown as f32);
        }
        c.viz.set(0, self.side[0].height);
        c.viz.set(2, 20.0 * last.0.max(1e-3).log10());
        c.viz.set(3, if filtering { last.1 } else { [20_000.0, 20.0, 10_000.0][kind] });
        c.viz.set(4, last.2);
        c.viz.set(5, last.3);
        c.viz.set(6, self.hits as f32);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "tracer",
        name: "Tracer",
        kind: Kind::Effect,
        family: Family::Motion,
        tagline: "Draw how volume, filter, pan and drive move with the beat",
        guide: "Use Tracer to give a steady sound rhythm: pumping pads, trance gates, filter swells, auto-pan, chopped loops. Pick a Shape and a Length first (1 bar for patterns, 1/4 for pumping, 4 bars for slow swells), then decide what it moves with Volume, Filter, Pan and Drive; 0 % switches a target off and negative values flip the line. Smooth softens edges: 5 to 10 % stays rhythmic, 40 % and up becomes a swell. To write your own pattern set Shape to Drawn and set points p01 to p32 (Points chooses how many count, evenly spaced over Length). For something that reacts to playing, set Run to Input hits or Side hits. If the result is too quiet, raise Level or lower Volume. The volume meter tells how far the line is turning the sound down right now. Adds about 1.6 ms of latency, which hosts compensate.",
        params: PARAMS,
        presets: &[
            Preset { name: "Hand-drawn phrase", desc: "A one-bar line drawn by hand: volume and filter answer each other over a held chord", values: &[("shape", 0.0), ("volume", 0.75), ("filter", 0.5), ("resonance", 0.3), ("smooth", 0.1)] },
            Preset { name: "Kick pump", desc: "Ducks on every beat like a kick sidechain; for pads, bass and whole buses", values: &[("shape", 1.0), ("length", 11.0), ("volume", 0.9), ("filter", 0.0), ("smooth", 0.06)] },
            Preset { name: "Trance gate", desc: "Hard sixteenth gate over one bar for long pads", values: &[("shape", 10.0), ("points", 2.0), ("join", 0.0), ("volume", 1.0), ("filter", 0.0), ("smooth", 0.05)] },
            Preset { name: "Four-bar swell", desc: "Slow filter opening and closing over four bars, volume untouched", values: &[("shape", 4.0), ("length", 19.0), ("volume", 0.0), ("filter", 0.85), ("resonance", 0.25), ("smooth", 0.3)] },
            Preset { name: "Side to side", desc: "Pans side to side in time while the level stays even; for hats, keys and guitars", values: &[("shape", 13.0), ("length", 17.0), ("join", 2.0), ("volume", 0.0), ("filter", 0.0), ("pan", 0.75), ("smooth", 0.1)] },
            Preset { name: "Wobble bass", desc: "Triplet filter wobble with growl; keeps the sub steady", values: &[("shape", 4.0), ("length", 9.0), ("volume", 0.15), ("filter", 0.75), ("drive", 0.5), ("closed_at", 180.0), ("resonance", 0.45), ("keep_below", 90.0)] },
            Preset { name: "Dirty offbeats", desc: "Pushes into distortion between the beats, so loops lean forward", values: &[("shape", 9.0), ("volume", 0.45), ("filter", 0.25), ("drive", 0.7), ("smooth", 0.1)] },
            Preset { name: "Speed-up fill", desc: "Decays that come faster and faster through the bar, for the last bar before a drop", values: &[("shape", 12.0), ("volume", 1.0), ("filter", 0.5), ("resonance", 0.35), ("smooth", 0.04)] },
            Preset { name: "Broken radio", desc: "Stepped band-pass jumps with grit; turns a plain loop into a glitch", values: &[("shape", 14.0), ("points", 2.0), ("join", 0.0), ("volume", 0.2), ("filter", 0.8), ("filter_type", 2.0), ("closed_at", 350.0), ("drive", 0.45), ("smooth", 0.04)] },
            Preset { name: "Triplet chop", desc: "Twelve steps to the bar with a shuffle, for house chords", values: &[("shape", 0.0), ("points", 1.0), ("join", 0.0), ("volume", 0.95), ("filter", 0.3), ("smooth", 0.07), ("p01", 1.0), ("p02", 0.0), ("p03", 0.7), ("p04", 0.0), ("p05", 1.0), ("p06", 0.4), ("p07", 0.0), ("p08", 0.8), ("p09", 0.0), ("p10", 1.0), ("p11", 0.0), ("p12", 0.6)] },
            Preset { name: "Plucked by hits", desc: "Each hit opens the filter and lets it fall, like an envelope filter; for drums and funk guitar", values: &[("shape", 2.0), ("length", 11.0), ("run", 2.0), ("volume", 0.3), ("filter", 0.7), ("resonance", 0.4), ("closed_at", 250.0)] },
            Preset { name: "Drifting air", desc: "Free-running and slow: a gentle high-pass breath, wide, half blended", values: &[("shape", 5.0), ("run", 1.0), ("free_rate", 0.11), ("spread", 0.25), ("join", 2.0), ("volume", 0.35), ("filter", 0.6), ("filter_type", 1.0), ("closed_at", 1800.0), ("smooth", 0.4), ("mix", 0.7)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "line", unit: "", desc: "Height of the line right now, 0 at the bottom to 1 at the top." },
            MeterSpec { slot: 1, id: "position", unit: "", desc: "Where in the loop the line is, 0 to 1." },
            MeterSpec { slot: 2, id: "volume", unit: "dB", desc: "What the line does to loudness right now. -60 is silence." },
            MeterSpec { slot: 3, id: "cutoff", unit: "Hz", desc: "Filter frequency right now." },
            MeterSpec { slot: 4, id: "pan", unit: "", desc: "Pan right now, -1 left to 1 right." },
            MeterSpec { slot: 5, id: "drive", unit: "dB", desc: "Gain into the saturator right now." },
            MeterSpec { slot: 6, id: "hits", unit: "", desc: "Hits heard since playback began, in the two hits modes. If it does not count, raise Sensitivity." },
        ],
        sidechain: true,
        new: || Box::new(Tracer::new()),
    },
    hero: picture::hero,
    hero_params: &[P1..P32 + 1],
};
