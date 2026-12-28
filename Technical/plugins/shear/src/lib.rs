//! Shear: a clipper that takes off peaks and leaves everything under them alone.

mod clip;
mod picture;

use clip::{Clipper, Curve};
use ct_core::{Ctx, Family, Kind, MeterSpec, P, PluginDef, Preset, Processor, Unit, params};
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::OnePole;
use ct_dsp::meter::{LoudnessMeter, TruePeak};
use ct_dsp::shape::OversamplePhase;
use ct_dsp::util::{Ramp, db_to_lin, lerp, lin_to_db, time_coef};
use ct_ui::Plugin;

params! {
    DRIVE = P::db("drive", "Drive", 0.0, 24.0, 6.0).desc("Pushes the sound up into the ceiling. Peaks are shaved, everything else gets louder. 2 to 6 dB is inaudible on most drums and mixes; past 10 dB you hear it.");
    CEILING = P::db("ceiling", "Ceiling", -24.0, 0.0, -1.0).desc("Where peaks are cut off.");
    KNEE = P::skew("knee", "Knee", 0.0, 12.0, 3.0, 1.5).unit(Unit::Db).desc("How far under the ceiling the curve starts to bend. 0 dB is a hard edge: cleanest below, sharpest above. Higher is rounder and warmer, and touches more of the sound.");
    GUARD = P::pct("low_guard", "Low guard", 0.35).desc("Turns loud lows down smoothly instead of clipping them, so a deep bass does not buzz or chop up the sounds on top of it. Raise it on 808s and full mixes.");
    QUALITY = P::choice("quality", "Quality", &["Live", "High", "Best"], 1).desc("How well false tones (aliasing) are kept out. Live has almost no latency, High suits mixing, Best is for the last pass on a master.");
    LISTEN = P::choice("listen", "Listen", &["Output", "Shaved off"], 0).desc("Shaved off plays only what is being removed. If you can recognise the song in it, you are cutting too deep. Set back to Output before you export.");
    OUTPUT = P::db("output", "Output", -24.0, 12.0, 0.0).desc("Level after the clipper. Anything above 0 dB here raises the ceiling by the same amount.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blends in the original, untouched and undriven.");
    MATCH = P::toggle("match", "Match level", false).group("Compare and hold").desc("Turns the output down by as much as Drive turns it up, so that you judge the sound and not the loudness.");
    STRICT = P::toggle("strict", "Strict ceiling", false).group("Compare and hold").desc("Guarantees that no sample passes the ceiling. Costs some cleanliness, because the last overshoots are cut without protection from false tones.");
    GUARD_X = P::hz("guard_below", "Guard below", 60.0, 400.0, 140.0).group("Compare and hold").desc("Low guard looks after everything under this frequency.");
}

/// Measured with a 5 kHz sine and the hardest knee: strongest false tone below 20 kHz, in dB against
/// the sine, for `INTO` dB into the ceiling. The test `alias_floor_is_as_published` checks it.
pub const INTO: [f32; 5] = [3.0, 6.0, 12.0, 18.0, 24.0];
pub const ALIAS_DB: [[f32; 5]; 3] = [
    [-83.0, -83.0, -80.0, -80.0, -70.0],
    [-112.0, -106.0, -104.0, -86.0, -83.0],
    [-122.0, -122.0, -122.0, -122.0, -103.0],
];

/// Interpolates the published table.
pub fn alias_db(quality: usize, into_db: f32) -> f32 {
    let row = &ALIAS_DB[quality.min(2)];
    let k = INTO[1..4].iter().filter(|d| into_db > **d).count();
    let t = ((into_db - INTO[k]) / (INTO[k + 1] - INTO[k])).clamp(0.0, 1.0);
    lerp(row[k], row[k + 1], t)
}

/// Lows are held this far (linear) under the ceiling when Low guard is fully up.
const GUARD_AT: f32 = 0.6;

struct Channel {
    clip: [Clipper; 3],
    low: [OnePole; 2],
    dry: DelayLine,
    driven: DelayLine,
    guarded: DelayLine,
    tp: TruePeak,
}

struct Shear {
    sr: f32,
    ch: [Channel; 2],
    curve: Curve,
    /// Quality in use, the one being left, and how far the change has got (negative: warming up).
    quality: usize,
    from: usize,
    fade: f32,
    /// Peak hold on the lows, and how far they are turned down in dB.
    hold: [f32; 2],
    held: u32,
    guard: f32,
    crest: f32,
    crest_hold: usize,
    lift: Ramp,
    loud: [LoudnessMeter; 2],
    shaved: f32,
    /// Seconds before the shaved meter starts to fall.
    wait: f32,
    peak: f32,
    watch: Watch,
}
const UNSET: usize = 9;

/// Keeps a close-up of the last clipped moment for the picture.
#[derive(Default)]
struct Watch {
    /// Last [`POINTS`] steps of left and right: driven and clipped, relative to the ceiling.
    ring: Vec<[[f32; 2]; 2]>,
    pos: usize,
    phase: usize,
    /// Which channel set it off, steps left to record, and steps to rest before the next one.
    side: usize,
    left: usize,
    rest: usize,
    shots: u32,
}
pub(crate) const POINTS: usize = 512;
/// Length of the close-up.
pub(crate) const SPAN_MS: f32 = 24.0;
const REST_MS: f32 = 450.0;

impl Watch {
    fn clear(&mut self) {
        self.ring.fill([[0.0; 2]; 2]);
        (self.pos, self.phase, self.left, self.rest, self.shots) = (0, 0, 0, 0, 0);
    }
    #[inline]
    fn tick(&mut self, now: [[f32; 2]; 2], step: usize, viz: &ct_core::viz::Viz) {
        let cell = &mut self.ring[self.pos];
        for (old, new) in cell.iter_mut().zip(now) {
            if new[0].abs() >= old[0].abs() {
                *old = new;
            }
        }
        if self.left == 0 && self.rest == 0 {
            let over = now.map(|s| s[0].abs() - s[1].abs());
            if over[0].max(over[1]) > 0.02 && now[0][0].abs().max(now[1][0].abs()) > 1.0 {
                self.side = (over[1] > over[0]) as usize;
                self.left = POINTS * 3 / 4;
            }
        }
        self.phase += 1;
        if self.phase < step {
            return;
        }
        self.phase = 0;
        self.pos = (self.pos + 1) % POINTS;
        self.rest = self.rest.saturating_sub(1);
        if self.left > 0 {
            self.left -= 1;
            if self.left == 0 {
                self.rest = (REST_MS / SPAN_MS * POINTS as f32) as usize;
                self.shots += 1;
                for k in 0..POINTS {
                    let v = self.ring[(self.pos + k) % POINTS][self.side];
                    viz.set_curve(k / 256, k % 256, v[0]);
                    viz.set_curve(2 + k / 256, k % 256, v[1]);
                }
                viz.set(4, self.shots as f32);
            }
        }
        self.ring[self.pos] = [[0.0; 2]; 2];
    }
}

impl Shear {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            ch: std::array::from_fn(|_| Channel {
                clip: std::array::from_fn(|_| Clipper::new()),
                low: std::array::from_fn(|_| OnePole::new()),
                dry: DelayLine::new(),
                driven: DelayLine::new(),
                guarded: DelayLine::new(),
                tp: TruePeak::new(),
            }),
            curve: Curve::new(1.5),
            quality: UNSET,
            from: UNSET,
            fade: 1.0,
            hold: [0.0; 2],
            held: 0,
            guard: 0.0,
            crest: 1.0,
            crest_hold: 0,
            lift: Ramp::new(1.0),
            loud: std::array::from_fn(|_| LoudnessMeter::new()),
            shaved: 0.0,
            wait: 0.0,
            peak: 0.0,
            watch: Watch::default(),
        }
    }
}

impl Processor for Shear {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for c in &mut self.ch {
            c.clip[0].prepare(sr, 2, OversamplePhase::LowLatency);
            c.clip[1].prepare(sr, 4, OversamplePhase::Linear);
            c.clip[2].prepare(sr, 8, OversamplePhase::Linear);
            // One latency for High and Best, so that switching between them never disturbs a host.
            let most = c.clip[1].latency().max(c.clip[2].latency());
            c.clip[1].pad_to(most);
            c.clip[2].pad_to(most);
            c.low.iter_mut().for_each(|f| f.prepare(sr));
            for d in [&mut c.dry, &mut c.driven, &mut c.guarded] {
                *d = DelayLine::with_capacity(256);
            }
            c.tp.prepare(sr);
        }
        self.lift.prepare(sr, 20.0);
        self.loud.iter_mut().for_each(|m| m.prepare(sr));
        self.watch.ring = vec![[[0.0; 2]; 2]; POINTS];
        self.reset();
    }
    fn reset(&mut self) {
        (self.crest, self.crest_hold) = (1.0, 0);
        for c in &mut self.ch {
            c.clip.iter_mut().for_each(Clipper::reset);
            c.low.iter_mut().for_each(OnePole::reset);
            c.dry.reset();
            c.driven.reset();
            c.guarded.reset();
            c.tp.reset();
        }
        self.loud.iter_mut().for_each(LoudnessMeter::reset);
        (self.quality, self.from, self.fade) = (UNSET, UNSET, 1.0);
        (self.hold, self.held, self.guard, self.shaved, self.peak) = ([0.0; 2], 0, 0.0, 0.0, 0.0);
        self.watch.clear();
    }
    fn latency_for(&self, p: &dyn Fn(usize) -> f32) -> usize {
        self.ch[0].clip[p(QUALITY) as usize].latency()
    }
    fn tail(&self) -> f32 {
        0.05
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        if c.changed(KNEE) {
            self.curve = Curve::new(c.get(KNEE));
        }
        if c.changed(GUARD_X) {
            self.ch.iter_mut().flat_map(|c| &mut c.low).for_each(|f| f.set_freq(c.get(GUARD_X)));
        }
        let q = c.choice(QUALITY);
        let goal = if c.on(MATCH) { db_to_lin(-c.get(DRIVE)) } else { 1.0 };
        if self.quality == UNSET {
            self.quality = q;
            self.lift.reset(goal);
        } else if q != self.quality && self.fade >= 1.0 {
            (self.from, self.quality) = (self.quality, q);
            self.ch.iter_mut().for_each(|ch| ch.clip[q].reset());
            // The new filters fill before any of them is heard.
            self.fade = -0.4;
        }
        self.lift.set_target(goal);
        let fade_step = 1.0 / (0.01 * self.sr);
        let (now, old) = (self.quality, self.from);
        let (strict, delta) = (c.on(STRICT), c.choice(LISTEN) == 1);
        let (mut drive, mut ceil, mut out, mut mix) = (c.ramp_db(DRIVE), c.ramp_db(CEILING), c.ramp_db(OUTPUT), c.ramp(MIX));
        let guard = c.get(GUARD);
        let hold_n = (0.012 * self.sr) as u32;
        let (att, rel) = (time_coef(2.0, self.sr) as f32, time_coef(90.0, self.sr) as f32);
        let step = ((SPAN_MS * 0.001 * self.sr / POINTS as f32).round() as usize).max(1);
        let (mut top, mut peak) = (1.0f32, 0.0f32);
        let hold_samples = (0.005 * self.sr) as usize;
        let release = (-1.0 / (0.04 * self.sr)).exp();
        for (l, r) in l.iter_mut().zip(r) {
            let (d, ce, o, m, lift) = (drive.tick(), ceil.tick(), out.tick(), mix.tick(), self.lift.tick());
            self.loud[0].tick(*l, *r);
            let x = [*l * d, *r * d];
            // Low guard: how far the lows alone go past their share of the ceiling.
            let low: [f32; 2] = std::array::from_fn(|k| {
                // Input minus a second-order high-pass: in phase with the bass, so turning it down works.
                let [a, b] = &mut self.ch[k].low;
                x[k] - b.tick_hp(a.tick_hp(x[k]))
            });
            self.held += 1;
            if self.held >= hold_n {
                self.held = 0;
                self.hold = [0.0, self.hold[0]];
            }
            self.hold[0] = self.hold[0].max(low[0].abs()).max(low[1].abs());
            let share = self.hold[0].max(self.hold[1]) / (GUARD_AT * ce);
            let over = if share > 1.0 { lin_to_db(share) * guard } else { 0.0 };
            self.guard += (over - self.guard) * if over > self.guard { att } else { rel };
            let duck = if self.guard > 1e-4 { 1.0 - db_to_lin(-self.guard) } else { 0.0 };
            self.fade = (self.fade + fade_step).min(1.0);
            let t = self.fade.max(0.0);
            let mut channels = [[0.0f32; 3]; 2];
            for (k, s) in [&mut *l, &mut *r].into_iter().enumerate() {
                let ch = &mut self.ch[k];
                let y = x[k] - low[k] * duck;
                ch.dry.push(*s);
                ch.driven.push(x[k]);
                ch.guarded.push(y);
                // Clipped, driven and dry signal at one quality, all in step.
                let curve = &self.curve;
                let mut run = |q: usize| {
                    let cut = ch.clip[q].tick(y / ce, curve) * ce;
                    let d = ch.clip[q].latency();
                    [ch.guarded.read(d) + cut, ch.driven.read(d), ch.dry.read(d)]
                };
                let mut v = run(now);
                if t < 1.0 {
                    let w = run(old);
                    v = std::array::from_fn(|i| lerp(w[i], v[i], t));
                }
                channels[k] = v;
            }
            // The decimation filter can put sharp peaks back above the clip. Catch them with
            // stereo gain, holding across nearby crests so a steady tone does not gain new harmonics.
            let ratio = channels[0][0].abs().max(channels[1][0].abs()) / ce;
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
            let mut seen = [[0.0f32; 2]; 2];
            for (k, s) in [&mut *l, &mut *r].into_iter().enumerate() {
                let [wet, full, dry] = channels[k];
                let wet = if strict { wet.clamp(-ce, ce) } else { wet * trim };
                seen[k] = [full / ce, wet / ce];
                top = top.max(full.abs() / wet.abs().max(0.5 * ce));
                *s = if delta { (full - wet) * lift } else { dry + (wet * lift - dry) * m } * o;
                peak = peak.max(self.ch[k].tp.tick(*s));
            }
            self.loud[1].tick(*l, *r);
            self.watch.tick(seen, step, c.viz);
        }
        let secs = c.n as f32 / self.sr;
        self.wait -= secs;
        let cut = lin_to_db(top);
        if cut >= self.shaved {
            (self.shaved, self.wait) = (cut, 1.5);
        } else if self.wait <= 0.0 {
            self.shaved = (self.shaved - 6.0 * secs).max(0.0);
        }
        self.peak = peak.max(self.peak * (-secs / 2.0).exp());
        c.viz.set(0, self.shaved);
        c.viz.set(1, lin_to_db(self.peak).max(-90.0));
        let [a, b] = [0, 1].map(|k| self.loud[k].momentary());
        c.viz.set(2, if a > -60.0 { b - a } else { 0.0 });
        c.viz.set(3, self.guard);
        c.viz.set(5, alias_db(now, self.shaved));
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "shear",
        name: "Shear",
        kind: Kind::Effect,
        family: Family::Colour,
        tagline: "Shaves peaks cleanly, so everything else can be louder",
        guide: "Use Shear to win headroom on drums, buses and mixes: short peaks are cut off, the rest is untouched and can be turned up. Set Ceiling first (-1 dB on a master, 0 dB on a track), then raise Drive until the shaved meter reads 2 to 4 dB on the loudest hits; more than about 6 dB is a sound, not a repair. Switch Match level on while you decide, because louder always seems better, then off again. Set Listen to Shaved off to check that only ticks and clicks are being removed. If bass buzzes, raise Low guard before you lower Drive. High quality is enough for mixing. The ceiling holds to within a fraction of a dB, not exactly: put a true-peak limiter such as Ceiling after it on a master, or switch Strict ceiling on.",
        params: PARAMS,
        presets: &[
            Preset { name: "Drum bus headroom", desc: "Takes 3 to 6 dB of spikes off a drum bus that peaks around -6 dBFS, without dulling it", values: &[("drive", 11.0), ("ceiling", -1.0), ("knee", 0.8), ("low_guard", 0.2)] },
            Preset { name: "Before the limiter", desc: "Master pre-clip: shaves only the tallest peaks so that a limiter has less to do", values: &[("drive", 2.5), ("ceiling", -0.5), ("knee", 0.5), ("low_guard", 0.5), ("quality", 2.0)] },
            Preset { name: "Peak repair", desc: "Same loudness as before, lower peaks; for tracking down headroom", values: &[("drive", 4.0), ("ceiling", 0.0), ("knee", 1.0), ("match", 1.0)] },
            Preset { name: "Round and warm", desc: "Wide knee that bends early, for bass, keys and guitars", values: &[("drive", 7.0), ("ceiling", -2.0), ("knee", 9.0), ("low_guard", 0.0)] },
            Preset { name: "808 without buzz", desc: "Loud low end that keeps its shape; lows are turned down, not flattened", values: &[("drive", 8.0), ("ceiling", -1.0), ("knee", 3.0), ("low_guard", 1.0), ("guard_below", 120.0)] },
            Preset { name: "Snare to the wall", desc: "Hard, loud and square, for snares and claps", values: &[("drive", 14.0), ("ceiling", -3.0), ("knee", 0.0), ("low_guard", 0.0)] },
            Preset { name: "Crushed parallel", desc: "Heavily clipped copy blended under the original for density", values: &[("drive", 20.0), ("ceiling", -8.0), ("knee", 5.0), ("low_guard", 0.6), ("mix", 0.4)] },
            Preset { name: "Finger drumming", desc: "Almost no latency, for playing live through it", values: &[("drive", 6.0), ("ceiling", -1.0), ("knee", 2.0), ("quality", 0.0), ("strict", 1.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "shaved", unit: "dB", desc: "How much the tallest recent peak was cut. Held for 1.5 seconds. 2 to 4 is usually inaudible." },
            MeterSpec { slot: 1, id: "true_peak", unit: "dBTP", desc: "Recent true peak of the output. May read slightly above Ceiling." },
            MeterSpec { slot: 2, id: "loudness_change", unit: "LU", desc: "Output against input loudness over the last 400 ms." },
            MeterSpec { slot: 3, id: "guard", unit: "dB", desc: "How far Low guard is turning the lows down right now." },
            MeterSpec { slot: 5, id: "alias_floor", unit: "dB", desc: "Strongest false tone to expect at the current Quality and cut, measured with a 5 kHz sine at the hardest knee. Lower is cleaner." },
        ],
        sidechain: false,
        new: || Box::new(Shear::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
