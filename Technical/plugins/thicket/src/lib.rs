//! Thicket: notes made by chaotic systems that are kept in step with the key.

pub mod chaos;
mod pool;
mod view;

use chaos::{C_TOP, Chaos, edge_to_c, even, stride, tick_three};
use ct_core::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::reverb::Plate;
use ct_dsp::synth::{Adsr, StartKind, VoiceEvent};
use ct_dsp::util::{DcBlock, Rng, midi_to_hz, sin_turns};
use ct_ui::Plugin;
use pool::{Pool, VOICES};

/// Pitch of the second system against the first.
const RATIOS: [f32; 6] = [0.5, 4.0 / 3.0, 1.5, 2.0, 3.0, 4.0];

params! {
    EDGE = P::pct("edge", "Edge", 0.3).desc("The heart of the sound. Low is a steady purr. At 37 % every second turn begins to differ and the note growls an octave down; from 62 % on hardly two turns are the same. The pitch holds throughout.");
    BITE = P::pct("bite", "Bite", 0.4).desc("Folds each turn over itself and adds the spike the system makes once per turn. More is sharper, at about the same loudness. Turns that reach farther fold more, so chaos is heard as colour.");
    BRANCH = P::pct("branch", "Branch", 0.25).desc("Level of a second chaotic system that plays the interval chosen below.");
    WIND = P::pct("wind", "Wind", 0.25).desc("Slow gusts that push Edge up and down, differently for every note.");
    CUTOFF = P::log("cutoff", "Cutoff", 80.0, 18_000.0, 3200.0).unit(Unit::Hz).desc("Low-pass filter over the whole note. It follows the keys half way.");
    FLARE = P::bipolar("flare", "Flare", 0.3).desc("Pushes Edge over at the start of a note and lets it calm down. Negative values start calm and grow wild.");
    LEASH = P::pct("leash", "Leash", 0.85).desc("How firmly the chaos is held to the key. Down to about 20 % the pitch is safe. Below that a wild note begins to crack and stray like a voice.");
    RELEASE = P::skew("release", "Release", 10.0, 8000.0, 700.0, 700.0).unit(Unit::Ms).desc("How long a note takes to die away after you let go.");
    INTERVAL = P::choice("interval", "Interval", &["Octave down", "Fourth", "Fifth", "Octave", "Twelfth", "Two octaves"], 3).group("Growth").desc("What Branch plays against the key.");
    GRAFT = P::pct("graft", "Graft", 0.12).group("Growth").desc("Lets Branch shake the main system. The two turn at different speeds, so the note gets a rhythm inside each cycle.");
    HERD = P::pct("herd", "Herd", 0.2).group("Growth").desc("Pulls the left and right systems together. At zero they part as soon as Edge is chaotic, which sounds wide; at the top they move as one.");
    WIND_HZ = P::skew("wind_rate", "Wind rate", 0.03, 12.0, 1.0, 0.4).unit(Unit::Hz).group("Growth").desc("How often a gust comes.");
    CALM = P::pct("calm", "Calm highs", 0.45).group("Growth").desc("Takes Edge back on high keys, where chaos turns into hiss.");
    ATTACK = P::skew("attack", "Attack", 1.0, 4000.0, 120.0, 5.0).unit(Unit::Ms).group("Envelope").desc("How long a note takes to reach full level.");
    DECAY = P::skew("decay", "Decay", 20.0, 8000.0, 900.0, 1400.0).unit(Unit::Ms).group("Envelope").desc("How long a held note takes to settle to its sustain level.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.7).group("Envelope").desc("Level of a held note after the decay. Zero makes plucks.");
    FLARE_MS = P::skew("flare_time", "Flare time", 10.0, 6000.0, 400.0, 500.0).unit(Unit::Ms).group("Envelope").desc("How long Flare takes to wear off. The filter opens and closes with it.");
    PRESS_TO = P::choice("press_to", "Press to", &["Edge", "Bite", "Cutoff", "Vibrato", "Swell"], 0).group("Touch").desc("What pushing harder on a held pad does. Edge tips that one note over into chaos and sharpens it a little. Swell makes its level follow your finger.");
    PRESS = P::bipolar("press", "Press depth", 0.65).group("Touch").desc("How strongly pressure acts. Negative values turn it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Bite", "Cutoff", "Branch", "Edge"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.5).group("Touch").desc("How strongly the finger's position acts.");
    VEL = P::pct("velocity", "Velocity", 0.6).group("Touch").desc("How much playing harder makes notes louder, wilder and brighter.");
    VMODE = P::choice("voices", "Voices", &["Poly", "Mono", "Legato"], 0).group("Voice").desc("Poly plays eight notes. Mono plays one and restarts it. Legato slides between overlapping notes without a new attack.");
    GLIDE = P::skew("glide", "Glide", 0.0, 2000.0, 150.0, 0.0).unit(Unit::Ms).group("Voice").desc("Time to slide from the last note to the next.");
    SPACE = P::pct("space", "Space", 0.22).group("Voice").desc("A built-in plate reverb. Turn it off if you use one of your own.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Voice").desc("Output level, to match this sound to the rest of the song.");
    ROOT = P::pct("root", "Root", 0.2).group("Tone").desc("Mixes in a pure sine at the played note. It gives the ear a firm pitch under the wildest storm.");
    RESONANCE = P::pct("resonance", "Resonance", 0.15).group("Tone").desc("Emphasis at the filter's cutoff.");
}

/// Slots: three per voice (edge, level, reach of the last turn), then these.
pub const PER_VOICE: usize = 3;
pub const SOUNDING: usize = 24;
pub const NEWEST: usize = 25;
pub const EDGE_NOW: usize = 26;
/// Histories: x and y of the newest note, in shares of `c`, 64 points per turn.
pub const TRACE_X: usize = 0;
pub const TRACE_Y: usize = 1;

/// The knobs of one note that glide from chunk to chunk.
#[derive(Clone, Copy, Default)]
struct Knobs {
    c: f32,
    bite: f32,
    branch: f32,
    level: f32,
}
struct Voice {
    /// Left, right, and the branch between them.
    sys: [Chaos; 3],
    phase: [f64; 2],
    amp: Adsr,
    filter: [[Svf; 2]; 2],
    dc: [DcBlock; 2],
    now: Knobs,
    hz: f32,
    cut: f32,
    gust: [f32; 2],
    flare: f32,
    vel: f32,
    vib: f32,
    drawn: i32,
    fresh: bool,
}

/// Folding moves a note's own fundamental into its harmonics; near a Bite of 60 % none is left, and
/// a low filter then left next to nothing. y is the same motion as x a quarter of a turn later, so
/// it carries the fundamental without ever cancelling it.
#[inline]
fn body(bite: f32) -> f32 {
    let t = ((bite - 0.2) / 0.45).clamp(0.0, 1.0);
    0.55 * t * t * (3.0 - 2.0 * t)
}
/// Sine of an angle below 60 radians. Rounds by adding and taking away a large number, because
/// `f32::round` is a function call on plain x86-64.
#[inline]
fn wave(x: f32) -> f32 {
    const BIG: f32 = 12_582_912.0;
    let turns = x * std::f32::consts::FRAC_1_PI * 0.5;
    sin_near(turns - ((turns + BIG) - BIG))
}
/// Sine of -0.5..=0.5 turns: folded to a quarter wave, then an odd polynomial of 11th order.
#[inline]
fn sin_near(t: f32) -> f32 {
    let t = if t > 0.25 { 0.5 - t } else if t < -0.25 { -0.5 - t } else { t };
    let x = t * std::f32::consts::TAU;
    let q = x * x;
    x * (1.0 + q * (-1.0 / 6.0 + q * (1.0 / 120.0 + q * (-1.0 / 5040.0 + q * (1.0 / 362_880.0 - q * (1.0 / 39_916_800.0))))))
}

struct Thicket {
    sr: f32,
    pool: Pool,
    voices: [Voice; VOICES],
    newest: usize,
    ratio: f32,
    plate: Plate,
    idle: f32,
    rng: Rng,
}

const PLATE_S: f32 = 2.6;

impl Thicket {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            pool: Pool::new(),
            voices: std::array::from_fn(|_| Voice {
                sys: [Chaos::start(2.0, 0.0); 3],
                phase: [0.0; 2],
                amp: Adsr::new(),
                filter: std::array::from_fn(|_| [Svf::new(), Svf::new()]),
                dc: [DcBlock::new(), DcBlock::new()],
                now: Knobs::default(),
                hz: 220.0,
                cut: 3000.0,
                gust: [0.0; 2],
                flare: 0.0,
                vel: 0.0,
                vib: 0.0,
                drawn: 0,
                fresh: true,
            }),
            newest: 0,
            ratio: 1.5,
            plate: Plate::new(),
            idle: f32::MAX,
            rng: Rng::new(0x7468_6963),
        }
    }
}

impl Processor for Thicket {
    fn prepare(&mut self, sr: f32) {
        *self = Self::new();
        self.sr = sr;
        self.pool.prepare(sr);
        for v in &mut self.voices {
            v.amp.prepare(sr);
            v.filter.iter_mut().flatten().for_each(|f| f.prepare(sr));
            v.dc.iter_mut().for_each(|d| d.prepare(sr));
        }
        self.plate.prepare(sr);
        self.plate.set(PLATE_S, 18.0, 7000.0, 4000.0, 0.5);
    }
    fn reset(&mut self) {
        self.pool.prepare(self.sr);
        self.voices.iter_mut().for_each(|v| v.amp.reset());
        self.plate.reset();
        self.idle = f32::MAX;
        self.rng = Rng::new(0x7468_6963);
    }
    fn tail(&self) -> f32 {
        10.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, self.sr);
        let secs = n as f32 / sr;
        self.pool.set_mode(c.choice(VMODE), c.get(GLIDE));
        let (voices, newest, rng) = (&mut self.voices, &mut self.newest, &mut self.rng);
        self.pool.begin(c.notes, n, sr, |e| match e {
            VoiceEvent::Start { voice, velocity, kind, .. } => {
                let v = &mut voices[voice];
                *newest = voice;
                if kind == StartKind::Legato {
                    return;
                }
                if kind == StartKind::Fresh {
                    v.amp.reset();
                    v.filter.iter_mut().flatten().for_each(|f| f.reset());
                    v.dc.iter_mut().for_each(|d| d.reset());
                    (v.fresh, v.phase, v.vib) = (true, [0.0; 2], 0.0);
                    v.gust = [rng.uniform(), rng.uniform()];
                }
                (v.vel, v.flare) = (velocity, 1.0);
                v.amp.trigger();
            }
            VoiceEvent::Release { voice } => voices[voice].amp.release(),
        });

        let to = |i: usize, k: usize, v: f32| if c.choice(i) == k { v } else { 0.0 };
        let ease = |ms: f32| 1.0 - (-1000.0 * secs / ms).exp();
        let (settle, wane) = (ease(7.0), (-4.0 * 1000.0 * secs / c.get(FLARE_MS)).exp());
        let release = if self.pool.choke { 12.0 } else { c.get(RELEASE) };
        // A new interval is reached by a quick slide.
        self.ratio += (RATIOS[c.choice(INTERVAL).min(5)] - self.ratio) * ease(12.0);
        let (ratio, graft, herd) = (self.ratio, c.get(GRAFT), c.get(HERD));
        let hold = 1.25 * c.get(LEASH).powi(2);
        // Off the leash, big turns hurry and small ones drag, like a voice that cracks.
        let loose = 0.16 * (1.0 - c.get(LEASH)).powi(2);
        let (root, reso) = (c.get(ROOT), 0.6 + 5.0 * c.get(RESONANCE).powi(2));
        let step = 1.0 / n as f32;
        let mut sounding = 0;

        for (i, v) in self.voices.iter_mut().enumerate() {
            let slot = i * PER_VOICE;
            if !self.pool.va.is_active(i) {
                c.viz.set(slot + 1, 0.0);
                continue;
            }
            sounding += 1;
            let f = self.pool.finger[i];
            let (press, slide) = (f.pressure * c.get(PRESS), f.slide * c.get(SLIDE));
            let shake = 0.6 * to(PRESS_TO, 3, press.abs()) + 0.35 * self.pool.touch.wheel;
            v.vib = (v.vib + 5.3 * secs).fract();
            let pitch = self.pool.pitch[i] + shake * sin_turns(v.vib);
            let hz = midi_to_hz(pitch).min(0.22 * sr);

            // How wild this note is now.
            v.flare *= wane;
            for (k, g) in v.gust.iter_mut().enumerate() {
                *g = (*g + c.get(WIND_HZ) * [1.0, 0.382][k] * secs).fract();
            }
            let gust = 0.5 * (sin_turns(v.gust[0]) + sin_turns(v.gust[1]));
            let hard = c.get(VEL) * (v.vel - 0.8);
            let high = c.get(CALM) * ((pitch - 60.0) / 36.0).max(0.0);
            let edge = c.get(EDGE) + 0.5 * c.get(FLARE) * v.flare + 0.3 * c.get(WIND) * gust + 0.35 * hard + to(PRESS_TO, 0, press) + to(SLIDE_TO, 3, slide) - 0.6 * high;
            let edge = edge.clamp(0.0, 1.0);

            let mut swell = 1.0;
            if c.choice(PRESS_TO) == 4 {
                let d = c.get(PRESS).abs();
                let p = if c.get(PRESS) < 0.0 { 1.0 - f.pressure } else { f.pressure };
                // Never quite silent, so that an unpressed note can be found.
                swell = 1.0 - d + d * (0.05 + p.powf(1.4) * 1.25);
            }
            let want = Knobs {
                c: edge_to_c(edge),
                bite: (c.get(BITE) + 0.45 * hard + 0.3 * to(PRESS_TO, 0, press) + to(PRESS_TO, 1, press) + to(SLIDE_TO, 0, slide)).clamp(0.0, 1.0),
                branch: (c.get(BRANCH) + to(SLIDE_TO, 2, slide)).clamp(0.0, 1.0),
                level: (1.0 + 1.25 * hard).max(0.05) * swell,
            };
            let first = std::mem::replace(&mut v.fresh, false);
            if first {
                (v.now, v.hz) = (want, hz);
                // The two sides start a little apart, so that chaos can part them.
                v.sys = [Chaos::start(want.c, -0.5), Chaos::start(want.c, 0.5), Chaos::start(want.c.min(4.0), 0.0)];
                v.cut = 0.0;
            }
            let from = v.now;
            v.now.c += (want.c - from.c) * settle;
            v.now.bite += (want.bite - from.bite) * settle;
            v.now.branch += (want.branch - from.branch) * settle;
            v.now.level = want.level;

            // Filter: half the key, Flare, velocity and touch.
            let open = 0.5 * (pitch - 60.0) / 12.0 + 2.2 * c.get(FLARE) * v.flare + 2.6 * hard + 4.0 * (to(PRESS_TO, 2, press) + to(SLIDE_TO, 1, slide)) + 1.2 * to(PRESS_TO, 0, press.max(0.0));
            let cut = (c.get(CUTOFF) * open.exp2()).clamp(40.0, 0.45 * sr);
            v.cut = if first { cut } else { v.cut + (cut - v.cut) * settle };
            for f in &mut v.filter {
                f[0].set(SvfMode::Lowpass, v.cut, 0.6, 0.0);
                f[1].set(SvfMode::Lowpass, v.cut, reso, 0.0);
            }
            v.amp.set(c.get(ATTACK), c.get(DECAY), c.get(SUSTAIN), release);

            let (fade0, fade1) = self.pool.fade[i];
            let inc = [hz as f64 / sr as f64, (hz * ratio).min(0.22 * sr) as f64 / sr as f64];
            // The branch stays short of its own wildest range, so that the interval can be heard.
            let calm = |c: f32| 1.4 + (c - 1.4) * 0.6;
            let h = [stride(hz, sr, v.now.c), stride((hz * ratio).min(0.22 * sr), sr, calm(v.now.c))];
            // Graft can lift c by a third.
            let hot = v.now.c.max(from.c) * (1.0 + 0.35 * graft);
            let branching = graft > 1e-4 || v.now.branch.max(from.branch) > 1e-4;
            let sub = Chaos::substeps(hz, sr, hot).max(if branching { Chaos::substeps((hz * ratio).min(0.22 * sr), sr, calm(hot)) } else { 1 });
            let turn = |p: f64| [sin_turns(p as f32 + 0.25), sin_turns(p as f32)];
            let mut arm = [turn(v.phase[0]), turn(v.phase[1])];
            let spin = [turn(inc[0]), turn(inc[1])];
            let evens = |c: f32| (even(c), 1.0 / c);
            let ((e0, i0), (e1, i1)) = (evens(from.c), evens(v.now.c));
            let (b0, b1) = (even(calm(from.c)), even(calm(v.now.c)));
            let pull = 0.45 * herd * herd;
            // Folds that would reach past the top of the band are held back.
            let fold_top = ((0.33 * sr / hz - 3.0) / 2.6).max(0.5);
            let drawing = i == self.newest;
            for j in 0..n {
                let t = (j + 1) as f32 * step;
                let mix = |a: f32, b: f32| a + (b - a) * t;
                let (cc, bite, branch) = (mix(from.c, v.now.c), mix(from.bite, v.now.bite), mix(from.branch, v.now.branch));
                let bough = v.sys[2].x * mix(b0, b1);
                let shaken = (cc * (1.0 + 0.35 * graft * bough)).clamp(1.2, C_TOP + 0.4);
                let apart = pull * (v.sys[1].x - v.sys[0].x);
                tick_three(&mut v.sys, arm, hold, loose, h, sub, [shaken, calm(cc)], apart, branching);
                for (a, d) in arm.iter_mut().zip(&spin) {
                    *a = [a[0] * d[0] - a[1] * d[1], a[0] * d[1] + a[1] * d[0]];
                }
                let (ev, inv) = (mix(e0, e1), mix(i0, i1));
                let g = v.amp.tick() * mix(from.level, v.now.level) * mix(fade0, fade1) * 0.12;
                let room = 1.0 / (1.0 + 0.6 * branch);
                let (share, body) = ((1.0 - 0.45 * bite) * room * 1.25, body(bite) * room * ev);
                let depth = (0.8 + 5.2 * bite * bite).min(fold_top);
                let low = root * 1.5 * arm[0][0];
                for (k, out) in [&mut *l, &mut *r].into_iter().enumerate() {
                    let s = &v.sys[k];
                    // Spikes are rounded off a little: the tallest are five times the usual one.
                    let spike = s.z * inv;
                    let spike = spike / (1.0 + 0.35 * spike);
                    // Folding turns the unequal turns into unequal colours: a turn that reaches
                    // farther is also brighter.
                    let y = wave(s.x * ev * depth + 0.5 * bite * spike) * share;
                    let y = y + body * s.y + bite * 1.1 * spike + branch * 0.8 * bough;
                    let y = v.dc[k].tick(y);
                    let y = v.filter[k][0].tick(y);
                    out[j] += (v.filter[k][1].tick(y) + low) * g;
                }
                if drawing {
                    let at = ((v.phase[0] + inc[0] * (j + 1) as f64) * 64.0) as i32;
                    if at != v.drawn {
                        v.drawn = at;
                        c.viz.push(TRACE_X, v.sys[0].x * inv);
                        c.viz.push(TRACE_Y, v.sys[0].y * inv);
                    }
                }
            }
            for (p, inc) in v.phase.iter_mut().zip(inc) {
                *p = (*p + inc * n as f64).fract();
            }
            v.hz = hz;
            c.viz.set(slot, edge);
            c.viz.set(slot + 1, v.amp.level() * want.level);
            c.viz.set(slot + 2, v.sys[0].peak / v.now.c);
            if !v.amp.is_active() {
                self.pool.finished(i);
            }
            if drawing {
                c.viz.set(EDGE_NOW, edge);
            }
        }
        c.viz.set(SOUNDING, sounding as f32);
        c.viz.set(NEWEST, self.newest as f32);

        self.idle = if sounding > 0 { 0.0 } else { self.idle + secs };
        let (mut level, mut space) = (c.ramp_db(LEVEL), c.ramp(SPACE));
        let ringing = self.idle < 2.0 * PLATE_S;
        for (l, r) in l.iter_mut().zip(r) {
            let (g, wet) = (level.tick(), space.tick());
            let (a, b) = if ringing { self.plate.tick(*l, *r) } else { (0.0, 0.0) };
            *l = (*l + a * wet * 0.9) * g;
            *r = (*r + b * wet * 0.9) * g;
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "thicket",
        name: "Thicket",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Playable chaos that stays in tune",
        guide: "Use Thicket for sounds that feel alive: purring keys, growling basses, torn leads, uneasy pads. Every note is a small chaotic system kept in step with the key, so it can rage without losing its pitch. Set Edge just below 37 % and let pressure push single notes over it: that is the instrument. Bite adds sharpness, Branch a second system at an interval, Wind slow life. Take Leash below 20 % only when you want the pitch to stray. For bass use Mono, Root up and Cutoff low; put it before distortion, not after.",
        params: PARAMS,
        presets: &[
            Preset { name: "Purring keys", desc: "Calm, round keys that growl when you lean on them", values: &[("edge", 0.22), ("bite", 0.25), ("branch", 0.12), ("interval", 3.0), ("wind", 0.12), ("cutoff", 2400.0), ("flare", 0.35), ("sustain", 0.45), ("decay", 1800.0), ("release", 500.0), ("velocity", 0.8), ("space", 0.2)] },
            Preset { name: "Bramble bass", desc: "Mono bass on the brink; press for a torn, barking growl", values: &[("edge", 0.36), ("bite", 0.6), ("branch", 0.0), ("graft", 0.0), ("wind", 0.1), ("cutoff", 1100.0), ("flare", 0.45), ("flare_time", 260.0), ("root", 0.55), ("herd", 0.6), ("resonance", 0.3), ("release", 120.0), ("voices", 2.0), ("glide", 50.0), ("space", 0.03)] },
            Preset { name: "Storm front", desc: "Wide, raging chords that never repeat but hold their pitch", values: &[("edge", 0.85), ("bite", 0.45), ("branch", 0.3), ("interval", 0.0), ("wind", 0.5), ("cutoff", 4200.0), ("flare", 0.0), ("attack", 300.0), ("sustain", 0.95), ("release", 1800.0), ("herd", 0.0), ("root", 0.35), ("space", 0.4)] },
            Preset { name: "Breathing hedge", desc: "Pad that drifts over the edge and back on its own", values: &[("edge", 0.4), ("bite", 0.15), ("branch", 0.4), ("wind", 0.9), ("wind_rate", 0.2), ("cutoff", 1600.0), ("flare", 0.0), ("attack", 700.0), ("sustain", 0.95), ("release", 2600.0), ("herd", 0.05), ("space", 0.5)] },
            Preset { name: "Reed in the wind", desc: "A faint reed that you blow by leaning in", values: &[("edge", 0.3), ("bite", 0.7), ("branch", 0.0), ("graft", 0.15), ("interval", 4.0), ("wind", 0.4), ("wind_rate", 1.2), ("cutoff", 2600.0), ("flare", 0.0), ("attack", 25.0), ("sustain", 1.0), ("release", 250.0), ("press_to", 4.0), ("press", 0.8), ("slide_to", 3.0), ("slide", 0.6), ("space", 0.35), ("level", -1.0)] },
            Preset { name: "Thorn plucks", desc: "Short notes that start wild and end pure", values: &[("edge", 0.12), ("bite", 0.55), ("branch", 0.2), ("interval", 5.0), ("flare", 0.9), ("flare_time", 300.0), ("cutoff", 2200.0), ("attack", 1.0), ("decay", 700.0), ("sustain", 0.0), ("release", 500.0), ("velocity", 0.9), ("space", 0.3)] },
            Preset { name: "Two trees", desc: "Main system and fifth shake each other into a rhythm", values: &[("edge", 0.42), ("bite", 0.35), ("branch", 0.7), ("graft", 0.85), ("interval", 2.0), ("wind", 0.3), ("cutoff", 3000.0), ("flare", 0.1), ("sustain", 0.9), ("release", 900.0), ("space", 0.3)] },
            Preset { name: "Off the leash", desc: "Lead whose pitch strays when pressed, for effects and solos", values: &[("edge", 0.5), ("bite", 0.6), ("leash", 0.12), ("branch", 0.1), ("wind", 0.3), ("cutoff", 5200.0), ("sustain", 0.95), ("voices", 1.0), ("glide", 70.0), ("press", 1.0), ("release", 300.0), ("root", 0.0), ("space", 0.35), ("level", -1.5)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: SOUNDING, id: "voices", unit: "", desc: "Notes sounding now, 0 to 8." },
            MeterSpec { slot: EDGE_NOW, id: "edge_now", unit: "", desc: "Edge of the newest note with velocity, wind and touch: below 0.37 steady, 0.37 to 0.62 growling, above that chaotic." },
        ],
        sidechain: false,
        new: || Box::new(Thicket::new()),
    },
    hero: view::hero,
    hero_params: &[],
};
