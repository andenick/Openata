//! Backline: valve amplifier, speaker cabinet and microphone.

mod amp;
mod cab;

use amp::{Amp, Knobs};
use cab::Cab;
use ct_core::*;
use ct_dsp::{
    delay::DelayLine,
    dynamics::Gate,
    filter::{Biquad, Svf, SvfMode},
    meter::k_weighting,
    reverb::{Decay, EarlyReflections, Fdn8, Room},
    shape::{OversamplePhase, Oversampler},
    util::{DcBlock, Rng},
};
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, pos2};
use std::sync::OnceLock;

const fn dial(id: &'static str, name: &'static str, v: f32) -> P {
    P::lin(id, name, 0.0, 10.0, v)
}

params! {
    AMP = P::choice("amp", "Amp", amp::NAMES, 1).desc("Clean is bright and open. Crunch breaks up as you dig in. Lead sustains with tight lows. Bass is round and full, with growl when pushed.");
    GAIN = dial("gain", "Gain", 5.0).desc("How hard the preamp valves are driven, 0 to 10. Loudness is evened out, so listen for grit and sustain. Playing softer cleans it up.");
    BASS = dial("bass", "Bass", 5.0).desc("Low end of the tone network. High-gain sounds usually want less than you think.");
    MIDDLE = dial("middle", "Middle", 5.5).desc("The body of a guitar. Lower scoops it out for a hollow rhythm sound; higher cuts through a band.");
    TREBLE = dial("treble", "Treble", 5.5).desc("Edge and pick attack. The three tone knobs lean on each other, as in the passive circuit.");
    CABINET = P::choice("cabinet", "Cabinet", cab::NAMES, 1).desc("The speaker box. Open backs are airy, the closed 4x12 is thick and tight, 8x10 suits bass, Pocket is a tiny battery amp. None leaves the raw amp for your own impulse response.");
    OUTPUT = P::db("output", "Output", -24.0, 24.0, 0.0).desc("Final level. The amp already evens out loudness, so this is for fitting the track.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blend with the direct sound, time aligned. Useful for bass and for dirt under drums.");
    GATE = P::db("gate", "Gate", -90.0, -30.0, -90.0).group("Input").desc("Silences hum and hiss between notes below this input level. Fully left is off.");
    TIGHT = P::hz("tight", "Tight", 20.0, 500.0, 60.0).group("Input").desc("Removes lows before the preamp. 100 to 200 Hz keeps palm mutes and low tunings from turning to mud.");
    MASTER = dial("master", "Master", 5.0).group("Power amp").desc("Drive into the power stage. Low keeps the character of the preamp, high adds push, compression and thickness.");
    PRESENCE = dial("presence", "Presence", 4.0).group("Power amp").desc("Sparkle and bite from the power stage, around 3 to 6 kHz.");
    SAG = P::pct("sag", "Sag", 0.35).group("Power amp").desc("How far the supply gives way under a hard hit. More feels spongy and lets notes swell back; less is tight and fast.");
    MIC = P::pct("mic", "Mic position", 0.35).group("Microphone").desc("From the centre of the cone, bright and direct, to its edge, darker and softer.");
    ROOM = P::pct("room", "Room", 0.1).group("Microphone").desc("Adds the sound of the box in a small room, in stereo.");
}

const OS: usize = 4;

fn knobs(p: &dyn Fn(usize) -> f32) -> Knobs {
    Knobs { gain: p(GAIN) / 10.0, bass: p(BASS) / 10.0, mid: p(MIDDLE) / 10.0, treble: p(TREBLE) / 10.0, master: p(MASTER) / 10.0, presence: p(PRESENCE) / 10.0, sag: p(SAG) }
}

/// Loudness of each amp in dB relative to its input: `[amp][gain in eighths][master in quarters]`.
struct Loud([[[f32; 5]; 9]; 4]);
fn loud() -> &'static Loud {
    static T: OnceLock<Loud> = OnceLock::new();
    T.get_or_init(|| {
        // Plucked fifths with a decay, about as loud as a guitar track.
        let sr = 48_000.0;
        let mut rng = Rng::new(3);
        let x: Vec<f32> = (0..6000)
            .map(|i| {
                let (t, e) = (i as f32 / sr, (-((i % 3000) as f32) / 1500.0).exp());
                let s: f32 = [110.0, 164.8, 220.0, 331.0, 442.0, 664.0].iter().map(|f| (std::f32::consts::TAU * f * t).sin() * (110.0 / f).sqrt()).sum();
                e * (0.09 * s + 0.01 * rng.bipolar())
            })
            .collect();
        let energy = |f: &mut dyn FnMut(f32) -> f32| -> f32 {
            let mut k = k_weighting(sr).map(|c| {
                let mut b = Biquad::new();
                b.set(c);
                b
            });
            let mut top = Svf::new();
            top.prepare(sr);
            // The speaker removes what lies above 5 kHz, so it should not count.
            top.set(SvfMode::Lowpass, 5000.0, 0.7, 0.0);
            x.iter()
                .map(|&v| {
                    let y = k[0].tick(top.tick(f(v)));
                    k[1].tick(y).powi(2)
                })
                .sum()
        };
        let dry = energy(&mut |v| v);
        Loud(std::array::from_fn(|kind| {
            std::array::from_fn(|g| {
                std::array::from_fn(|m| {
                    let mut a = Amp::new();
                    a.prepare(sr);
                    a.set(kind, &Knobs { gain: g as f32 / 8.0, bass: 0.5, mid: 0.55, treble: 0.55, master: m as f32 / 4.0, presence: 0.4, sag: 0.35 }, true);
                    10.0 * (energy(&mut |v| a.tick(v).1) / dry).log10()
                })
            })
        }))
    })
}
impl Loud {
    fn gain(&self, kind: usize, gain: f32, master: f32) -> f32 {
        let (g, m) = ((gain * 8.0).clamp(0.0, 7.999), (master * 4.0).clamp(0.0, 3.999));
        let (i, j) = (g as usize, m as usize);
        let (s, t) = (g - i as f32, m - j as f32);
        let v = &self.0[kind];
        let db = (v[i][j] * (1.0 - t) + v[i][j + 1] * t) * (1.0 - s) + (v[i + 1][j] * (1.0 - t) + v[i + 1][j + 1] * t) * s;
        10f32.powf(-db / 20.0)
    }
}

struct Channel {
    dry: DelayLine,
    tight: Svf,
    os: Oversampler,
    amp: Amp,
    dc: DcBlock,
}

/// Records matching stretches of the signal at four points, for the picture.
struct Tap {
    /// Position in input samples since the trigger, or negative while waiting.
    at: f32,
    armed: bool,
    wait: f32,
}

struct Backline {
    sr: f32,
    ch: [Channel; 2],
    gate: Gate,
    cabs: [Cab; 2],
    cab_fade: f32,
    cab_kind: usize,
    kind: usize,
    /// Silence between two amps.
    swap: f32,
    trim: f32,
    early: EarlyReflections,
    late: Fdn8,
    room_cut: [Svf; 2],
    tap: Tap,
    hot: f32,
    sag: f32,
    first: bool,
}

/// Length of the stretch shown in the picture.
const VIEW_S: f32 = 0.02;

impl Backline {
    fn new() -> Self {
        let ch = || Channel { dry: DelayLine::new(), tight: Svf::new(), os: Oversampler::new(), amp: Amp::new(), dc: DcBlock::new() };
        Self {
            sr: 48_000.0,
            ch: [ch(), ch()],
            gate: Gate::new(),
            cabs: [Cab::new(), Cab::new()],
            cab_fade: 1.0,
            cab_kind: 0,
            kind: 0,
            swap: 1.0,
            trim: 1.0,
            early: EarlyReflections::new(),
            late: Fdn8::new(),
            room_cut: [Svf::new(), Svf::new()],
            tap: Tap { at: -1.0, armed: false, wait: 0.0 },
            hot: 0.0,
            sag: 1.0,
            first: true,
        }
    }
}

impl Processor for Backline {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        loud();
        for c in &mut self.ch {
            c.dry.prepare(sr, 5.0);
            c.tight.prepare(sr);
            c.os.prepare(sr, OS, OversamplePhase::Linear);
            c.amp.prepare(sr * OS as f32);
            c.dc.prepare(sr);
        }
        self.gate.prepare(sr);
        self.gate.set_times(0.5, 60.0, 90.0);
        self.cabs.iter_mut().for_each(|c| c.prepare(sr));
        self.early.prepare(sr);
        self.early.set_room(&Room { size_m: [4.2, 5.6, 2.7], source: [0.3, 0.2, 0.2], listener: [0.6, 0.62, 0.5], reflection: 0.72, damping_hz: 4500.0 });
        self.late.prepare(sr, 40.0);
        self.late.set_size(0.6);
        self.late.set_decay(Decay { low_s: 0.4, mid_s: 0.42, high_s: 0.22, low_hz: 250.0, high_hz: 3000.0 });
        for f in &mut self.room_cut {
            f.prepare(sr);
            f.set(SvfMode::Highpass, 130.0, 0.7, 0.0);
        }
        self.reset();
    }
    fn reset(&mut self) {
        for c in &mut self.ch {
            c.dry.reset();
            c.tight.reset();
            c.os.reset();
            c.amp.reset();
            c.dc.reset();
        }
        self.gate.reset();
        self.cabs.iter_mut().for_each(Cab::reset);
        self.early.reset();
        self.late.reset();
        self.room_cut.iter_mut().for_each(Svf::reset);
        self.tap.at = -1.0;
        self.first = true;
    }
    fn latency(&self) -> usize {
        self.ch[0].os.latency()
    }
    fn tail(&self) -> f32 {
        0.6
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, c.sr);
        let first = std::mem::take(&mut self.first);
        let want = c.choice(AMP);
        if first {
            self.kind = want;
            self.swap = 1.0;
            self.cab_kind = c.choice(CABINET);
            self.cab_fade = 1.0;
        }
        let k = knobs(&|i| c.get(i));
        if first || c.any_changed(&[GAIN, BASS, MIDDLE, TREBLE, MASTER, PRESENCE, SAG]) {
            self.ch.iter_mut().for_each(|ch| ch.amp.set(self.kind, &k, first));
        }
        if first || c.changed(TIGHT) {
            self.ch.iter_mut().for_each(|ch| ch.tight.set(SvfMode::Highpass, c.get(TIGHT), 0.707, 0.0));
        }
        let threshold = c.get(GATE);
        let gating = threshold > -89.5;
        if gating && (first || c.changed(GATE)) {
            self.gate.set_threshold(threshold, 6.0, 80.0);
        }
        // Cabinets crossfade.
        let want_cab = c.choice(CABINET);
        if want_cab != self.cab_kind && self.cab_fade >= 1.0 {
            self.cabs.swap(0, 1);
            self.cab_kind = want_cab;
            self.cab_fade = 0.0;
            self.cabs[0].set(want_cab, c.get(MIC));
            self.cabs[0].reset();
        }
        self.cabs[0].set(self.cab_kind, c.get(MIC));
        if first {
            self.cabs[0].reset();
        }
        let target = loud().gain(self.kind, k.gain, k.master);
        let to = if first { target } else { self.trim + (target - self.trim) * (1.0 - (-(n as f32) / (0.008 * sr)).exp()) };
        let mut trim = Ramp::new(if first { target } else { self.trim }, to, n);
        self.trim = to;

        let (mut room, mut mix, mut out) = (c.ramp(ROOM), c.ramp(MIX), c.ramp_db(OUTPUT));
        let lat = self.latency();
        let step = 1.0 / (0.012 * sr);
        let view = 255.0 / (VIEW_S * sr);
        for i in 0..n {
            if want != self.kind {
                self.swap -= step;
                if self.swap <= 0.0 {
                    self.kind = want;
                    self.swap = 0.0;
                    self.ch.iter_mut().for_each(|ch| {
                        ch.amp.set(want, &k, true);
                        ch.amp.reset();
                    });
                    self.trim = loud().gain(want, k.gain, k.master);
                    trim = Ramp::new(self.trim, self.trim, 1);
                }
            } else {
                self.swap = (self.swap + step).min(1.0);
            }
            if self.cab_fade < 1.0 {
                self.cab_fade = (self.cab_fade + step).min(1.0);
            }
            let x = [l[i], r[i]];
            let g = if gating { self.gate.tick(x[0].abs().max(x[1].abs())) } else { 1.0 };
            let t = trim.tick() * self.swap;
            let mut y = [0.0f32; 2];
            let (mut a, mut b) = (0.0, 0.0);
            for (k, y) in y.iter_mut().enumerate() {
                let ch = &mut self.ch[k];
                ch.dry.push(x[k]);
                let v = ch.tight.tick(x[k] * g);
                let amp = &mut ch.amp;
                let p = ch.os.tick(v, |v| {
                    let (pre, power) = amp.tick(v);
                    if k == 0 {
                        (a, b) = (pre, power);
                    }
                    power
                });
                let v = ch.dc.tick(p) * t;
                *y = self.cabs[0].tick(k, v);
                if self.cab_fade < 1.0 {
                    let old = self.cabs[1].tick(k, v);
                    *y = old + (*y - old) * self.cab_fade;
                }
            }
            // The four taps of the picture, kept in step with each other.
            let tap = &mut self.tap;
            tap.wait += 1.0;
            if tap.at < 0.0 {
                if x[0] < -0.001 {
                    tap.armed = true;
                }
                if (tap.armed && x[0] > 0.0) && tap.wait > 0.03 * sr {
                    (tap.at, tap.armed, tap.wait) = (0.0, false, 0.0);
                }
            }
            if tap.at >= 0.0 {
                let (now, late) = ((tap.at * view) as usize, ((tap.at - lat as f32) * view).max(0.0) as usize);
                // The valves run inside the oversampler, half its latency after the input.
                let mid = ((tap.at - 0.5 * lat as f32) * view).max(0.0) as usize;
                for (curve, at, v) in [(0, now, x[0]), (1, mid, a), (2, mid, b), (3, late, y[0])] {
                    if at < 256 {
                        c.viz.set_curve(curve, at, v);
                    }
                }
                tap.at += 1.0;
                if late >= 256 {
                    tap.at = -1.0;
                }
            }
            let amount = room.tick();
            let m = 0.5 * (y[0] + y[1]);
            let e = self.early.tick(m);
            let f = self.late.tick(0.5 * (e.0 + m), 0.5 * (e.1 + m));
            let wet = [self.room_cut[0].tick(e.0 + 0.7 * f.0), self.room_cut[1].tick(e.1 + 0.7 * f.1)];
            let (m, o) = (mix.tick(), out.tick());
            for (k, x) in [&mut *l, &mut *r].into_iter().enumerate() {
                let v = y[k] * (1.0 - 0.4 * amount) + wet[k] * amount * 0.9;
                let d = self.ch[k].dry.read(lat);
                x[i] = (d + m * (v - d)) * o;
            }
        }
        let amp = &mut self.ch[0].amp;
        self.hot = (self.hot * (-(n as f32) / (0.25 * sr)).exp()).max(std::mem::take(&mut amp.hot));
        self.sag += (amp.drop - self.sag) * (1.0 - (-(n as f32) / (0.03 * sr)).exp());
        c.viz.set(0, 20.0 * self.hot.max(1e-3).log10());
        c.viz.set(1, 20.0 * self.sag.max(1e-3).log10());
        c.viz.set(2, if gating { self.gate.gain_db() } else { 0.0 });
    }
}

/// The four taps for a plucked test note, so the picture is right before anything has played.
fn sample(h: &Hero) -> [Vec<f32>; 4] {
    let sr = 96_000.0;
    let kind = h.p(AMP) as usize;
    let k = knobs(&|i| h.p(i));
    let mut a = Amp::new();
    a.prepare(sr);
    a.set(kind, &k, true);
    let mut cab = Cab::new();
    cab.prepare(sr);
    cab.set(h.p(CABINET) as usize, h.p(MIC));
    let mut out: [Vec<f32>; 4] = std::array::from_fn(|_| Vec::with_capacity(256));
    let every = VIEW_S * sr / 256.0;
    let skip = 0.1 * sr;
    let mut next = 0.0;
    for i in 0..(skip + VIEW_S * sr) as usize {
        let t = i as f32 / sr;
        let x = [1.0, 2.0, 3.0, 5.0].iter().map(|n| (std::f32::consts::TAU * 110.0 * n * t).sin() / (n * n)).sum::<f32>() * 0.16;
        let (p, q) = a.tick(x);
        let y = cab.tick(0, q);
        if i as f32 >= skip + next && out[0].len() < 256 {
            next += every;
            out.iter_mut().zip([x, p, q, y]).for_each(|(o, v)| o.push(v));
        }
    }
    out
}

fn hero(h: &mut Hero) {
    let r = h.rect;
    let live = h.sh.viz.peak[0].get() > 1e-3;
    let taps: [Vec<f32>; 4] = if live { std::array::from_fn(|k| (0..256).map(|i| h.sh.viz.curve(k, i)).collect()) } else { sample(h) };

    // Above: one line from the guitar to the speaker, changing shape as it passes each stage.
    let (top, mid, amp) = (r.top(), r.top() + 58.0, 34.0);
    let w = r.width() / 4.0;
    let mut line: [Vec<Pos2>; 4] = Default::default();
    for (k, tap) in taps.iter().enumerate() {
        let pk = tap.iter().fold(1e-4f32, |a, v| a.max(v.abs()));
        let mean = tap.iter().sum::<f32>() / tap.len().max(1) as f32;
        for (i, v) in tap.iter().enumerate() {
            let t = i as f32 / 255.0;
            // Faded at the joints, so the four pieces make one line.
            let e = (t.min(1.0 - t) * 14.0).min(1.0);
            line[k].push(pos2(r.left() + (k as f32 + t) * w, mid - (v - mean) / pk * amp * e * e * (3.0 - 2.0 * e)));
        }
    }
    let hot = h.slot(0);
    let sag = h.slot(1);
    let gate = h.slot(2);
    let cabinet = h.sh.specs[CABINET].format(h.p(CABINET));
    let notes = [
        if gate < -6.0 { "gate closed".into() } else { String::new() },
        if !live {
            String::new()
        } else if hot > 0.5 {
            format!("{hot:.0} dB overdriven")
        } else {
            "clean".into()
        },
        if live { format!("{:.1} dB of sag", sag.min(0.0).abs()) } else { String::new() },
        cabinet,
    ];
    for (k, (pts, name)) in line.into_iter().zip(["In", "Preamp", "Power amp", "Speaker"]).enumerate() {
        let x = r.left() + (k as f32) * w;
        if k > 0 {
            h.segment(pos2(x, mid - 12.0), pos2(x, mid + 12.0), 1.0, 0.5);
        }
        let t = h.title(pos2(x + if k == 0 { 0.0 } else { 10.0 }, top - 4.0), Align2::LEFT_TOP, name);
        h.note(pos2(t.right() + 8.0, t.center().y), Align2::LEFT_CENTER, &notes[k]);
        h.line(pts, 1.5 + 0.75 * k as f32);
    }

    // Below: what tone knobs, presence, cabinet and microphone add up to, with the three tone knobs
    // as handles at the frequencies they work on.
    let panel = Rect::from_min_max(pos2(r.left(), r.top() + 108.0), pos2(r.right(), r.bottom()));
    let lo = h.th.field_lo;
    let floor = panel.bottom() - 16.0;
    h.rect = panel;
    let kind = h.p(AMP) as usize;
    let k = knobs(&|i| h.p(i));
    let speaker = cab::response_at(h.p(CABINET) as usize, h.p(MIC), 48_000.0);
    let presence = 10f32.powf(0.5 * k.presence);
    let tight = h.p(TIGHT);
    let total = |hz: f32| {
        let p = {
            let x = hz / 2600.0;
            ((1.0 + (presence * x).powi(2)) / (1.0 + x * x)).sqrt()
        };
        let cut = (hz / tight).powi(2) / (1.0 + (hz / tight).powi(4)).sqrt();
        20.0 * (amp::tone_at(kind, k.bass, k.mid, k.treble, hz) * speaker(hz) * p * cut).max(1e-4).log10()
    };
    let (d0, d1) = (-38.0, 19.0);
    let mut pts = h.response(d0, d1, total);
    pts.iter_mut().for_each(|p| p.y = p.y.min(floor));
    h.fill(&pts, floor, lo);
    for (hz, name) in [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k")] {
        let x = h.x_freq(hz);
        h.segment(pos2(x, floor), pos2(x, floor + 3.0), 1.0, 0.6);
        h.note(pos2(x, r.bottom() + 2.0), Align2::CENTER_BOTTOM, name);
    }
    let on_curve: Vec<Pos2> = pts.into_iter().filter(|p| p.y < floor - 0.5).collect();
    h.line(on_curve, 2.5);
    let (t0, t1) = (panel.top() + 10.0, floor - 12.0);
    for (i, hz) in [(BASS, 90.0), (MIDDLE, 480.0), (TREBLE, 2900.0)] {
        let x = h.x_freq(hz);
        let y = t1 - h.p(i) / 10.0 * (t1 - t0);
        h.segment(pos2(x, t0), pos2(x, t1), 1.5, 0.35);
        h.handle(pos2(x, y), 7.0, None, Some((i, &|y| (t1 - y) / (t1 - t0) * 10.0)));
        let name = h.sh.specs[i].name;
        h.note(pos2(x + 7.0, floor - 2.0), Align2::LEFT_BOTTOM, name);
    }
    h.rect = r;
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "backline",
        name: "Backline",
        kind: Kind::Effect,
        family: Family::Colour,
        tagline: "Valve amp, speaker cabinet and microphone",
        guide: "Use Backline on a direct guitar or bass, or to rough up keys, drums and voices. Feed it a guitar peaking around -12 dBFS. Choose Amp, set Gain for the amount of grit, then Cabinet, and only then the tone knobs, which interact as in the passive circuit. Loudness is evened out over Gain and Master. For tight high gain use Lead, Tight at 120 to 180 Hz, Bass near 3 and Gate around -60 dB. For bass use Bass with the 8x10 and blend Mix to 60 %. Choose None as Cabinet if an impulse response follows. The preamp_drive meter tells how far the valves are pushed: below 0 is clean, 6 to 15 is crunch, above 25 is saturated.",
        params: PARAMS,
        presets: &[
            Preset { name: "Edge of breakup", desc: "Dynamic crunch that cleans up when you play softly", values: &[("amp", 1.0), ("gain", 3.0), ("bass", 4.5), ("middle", 6.0), ("treble", 6.0), ("cabinet", 1.0), ("room", 0.15)] },
            Preset { name: "Glass clean", desc: "Bright, open clean for chords, funk and arpeggios", values: &[("amp", 0.0), ("gain", 3.0), ("bass", 5.0), ("middle", 5.0), ("treble", 5.0), ("cabinet", 1.0), ("mic", 0.35), ("room", 0.22), ("sag", 0.2)] },
            Preset { name: "Classic rock rhythm", desc: "Mid-forward stack for power chords", values: &[("amp", 1.0), ("gain", 6.5), ("bass", 4.0), ("middle", 7.0), ("treble", 6.0), ("cabinet", 2.0), ("master", 6.5), ("presence", 5.0)] },
            Preset { name: "Tight and modern", desc: "Fast, dark high gain for low tunings, gated", values: &[("amp", 2.0), ("gain", 6.0), ("bass", 3.5), ("middle", 4.0), ("treble", 6.0), ("cabinet", 2.0), ("tight", 160.0), ("gate", -58.0), ("sag", 0.1), ("master", 4.0), ("room", 0.0), ("presence", 5.5)] },
            Preset { name: "Singing lead", desc: "Long sustain with thick mids for solos", values: &[("amp", 2.0), ("gain", 7.5), ("bass", 5.0), ("middle", 8.0), ("treble", 4.5), ("cabinet", 2.0), ("mic", 0.5), ("room", 0.3), ("sag", 0.6)] },
            Preset { name: "Bass with a voice", desc: "Round bass amp with some growl, direct sound underneath", values: &[("amp", 3.0), ("gain", 6.0), ("bass", 6.0), ("middle", 6.0), ("treble", 5.0), ("cabinet", 3.0), ("tight", 30.0), ("mix", 0.7), ("room", 0.0)] },
            Preset { name: "Cranked little combo", desc: "One small amp at its limit, spongy and loud", values: &[("amp", 0.0), ("gain", 9.0), ("bass", 4.0), ("middle", 7.0), ("treble", 6.0), ("cabinet", 0.0), ("master", 9.5), ("sag", 0.8), ("room", 0.2)] },
            Preset { name: "Battery amp", desc: "Tiny honking speaker for vocals, drum loops and intros", values: &[("amp", 1.0), ("gain", 6.0), ("bass", 3.0), ("middle", 7.0), ("cabinet", 4.0), ("mic", 0.1), ("room", 0.0), ("master", 7.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "preamp_drive", unit: "dB", desc: "How far peaks go past the knee of the valves. Below 0 clean, 6 to 15 crunch, above 25 saturated." },
            MeterSpec { slot: 1, id: "sag", unit: "dB", desc: "Headroom the power stage has lost under load, 0 or below." },
            MeterSpec { slot: 2, id: "gate_gain", unit: "dB", desc: "What the gate is doing: 0 is open, -80 closed." },
        ],
        sidechain: false,
        new: || Box::new(Backline::new()),
    },
    hero,
    hero_params: &[],
};
