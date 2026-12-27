//! Whirl: rotating speaker with a horn, a drum, a valve amp and two microphones.

mod rotor;

use ct_core::*;
use ct_dsp::{
    delay::DelayLine,
    filter::Biquad,
    meter::k_weighting,
    shape::{Adaa1, OversamplePhase, Oversampler, Shaper},
    util::{DcBlock, Rng},
};
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, egui, pos2, vec2};
use rotor::{Rotors, Setup};
use std::{
    f32::consts::{PI, TAU},
    sync::OnceLock,
};

const SPEEDS: &[&str] = &["Brake", "Slow", "Fast"];

params! {
    SPEED = P::choice("speed", "Speed", SPEEDS, 1).desc("Brake, slow or fast. The heavy drum and the light horn take their own time to get there, so switch it while a chord rings.");
    DRIVE = P::db("drive", "Drive", 0.0, 30.0, 8.0).desc("Pushes the valve amp in the cabinet. Below 6 dB is clean, 12 growls on chords, above 20 screams. Loudness stays put.");
    BALANCE = P::bipolar("balance", "Balance", 0.0).desc("Left leans to the drum, warm and slow. Right leans to the horn, bright and swirling.");
    DISTANCE = P::log("distance", "Distance", 0.35, 3.0, 0.8).desc("Metres from the microphones to the cabinet. Close is choppy and dramatic, far is smooth.");
    SPREAD = P::lin("spread", "Spread", 0.0, 180.0, 110.0).unit(Unit::Degrees).desc("Angle between the two microphones. 0 is mono; wider makes the sound pass from side to side.");
    RAMP = P::log("ramp", "Ramp", 0.1, 5.0, 1.0).desc("How long speed changes take. 1 is as measured on a real cabinet: a second for the horn, five for the drum. Lower is snappier.");
    OUTPUT = P::db("output", "Output", -24.0, 24.0, 0.0).desc("Final level. Drive and beaming are already evened out in loudness.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blend with the direct sound, time aligned. A real cabinet is 100 %; lower gives chorus and phasing.");
    HORN_SLOW = P::lin("horn_slow", "Horn slow", 10.0, 120.0, 48.0).group("Rotors").desc("Horn speed on Slow, in turns per minute.");
    HORN_FAST = P::lin("horn_fast", "Horn fast", 120.0, 600.0, 405.0).group("Rotors").desc("Horn speed on Fast, in turns per minute. 400 is 6.7 turns a second.");
    DRUM_SLOW = P::lin("drum_slow", "Drum slow", 10.0, 120.0, 40.0).group("Rotors").desc("Drum speed on Slow, in turns per minute.");
    DRUM_FAST = P::lin("drum_fast", "Drum fast", 120.0, 600.0, 342.0).group("Rotors").desc("Drum speed on Fast, in turns per minute. A little slower than the horn, so the two drift.");
    DOPPLER = P::pct("doppler", "Doppler", 1.0).group("Movement").desc("Pitch bend from the moving sources. 100 % is what the size of the rotors gives.");
    TREMOLO = P::pct("tremolo", "Tremolo", 1.0).group("Movement").desc("Change of level and brightness as the rotors turn away. 100 % is a real cabinet.");
    CROSSOVER = P::hz("crossover", "Crossover", 300.0, 2000.0, 800.0).group("Cabinet").desc("Drum plays below this, horn above.");
    BOX = P::pct("box", "Reflections", 0.5).group("Cabinet").desc("Echoes from the box and the wall behind it. They blur the movement and make it denser.");
    TONE = P::hz("tone", "Horn top", 2500.0, 16000.0, 8000.0).group("Cabinet").desc("Upper limit of the horn. Real ones stop near 7 kHz; higher suits guitars, pads and voices.");
}

const OS: usize = 4;

/// Class AB valve amp: a lower ceiling on top than at the bottom, which gives even harmonics.
#[derive(Clone, Copy)]
struct Valves;
const BIAS: f32 = 0.12;
impl Valves {
    fn k(x: f64) -> f64 {
        if x > 0.0 { 1.7 } else { 0.8 }
    }
}
impl Shaper for Valves {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        x / (1.0 + Self::k(x) * x * x).sqrt()
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        let k = Self::k(x);
        ((1.0 + k * x * x).sqrt() - 1.0) / k
    }
}

fn drive_at(db: f32) -> f32 {
    10f32.powf((db - 4.0) / 20.0)
}
/// Gain that keeps loudness, for drives 0, 3, .. 30 dB.
fn makeup(db: f32) -> f32 {
    static T: OnceLock<[f32; 11]> = OnceLock::new();
    let t = T.get_or_init(|| {
        let mut rng = Rng::new(5);
        let x: Vec<f32> = (0..9600)
            .map(|i| {
                let (t, e) = (i as f32 / 48_000.0, (-((i % 4800) as f32) / 3000.0).exp());
                let s: f32 = [130.8, 196.0, 261.6, 392.0, 523.3, 784.0, 1046.5].iter().map(|f| (TAU * f * t).sin()).sum();
                e * (0.07 * s + 0.02 * rng.bipolar())
            })
            .collect();
        let energy = |f: &dyn Fn(f32) -> f32| -> f32 {
            let mut k = k_weighting(48_000.0).map(|c| {
                let mut b = Biquad::new();
                b.set(c);
                b
            });
            x.iter()
                .map(|&v| {
                    let y = k[0].tick(f(v));
                    k[1].tick(y).powi(2)
                })
                .sum()
        };
        let dry = energy(&|v| v);
        let rest = Valves.f(BIAS as f64) as f32;
        std::array::from_fn(|i| {
            let g = drive_at(3.0 * i as f32);
            10.0 * (dry / energy(&|v| Valves.f((v * g + BIAS) as f64) as f32 - rest)).log10()
        })
    });
    let p = (db / 3.0).clamp(0.0, 9.999);
    let i = p as usize;
    10f32.powf((t[i] + (t[i + 1] - t[i]) * (p - i as f32)) / 20.0)
}

struct Whirl {
    sr: f32,
    dry: [DelayLine; 2],
    os: Oversampler,
    curve: Adaa1<Valves>,
    dc: DcBlock,
    rotors: Rotors,
    push: f32,
    peak: f32,
    first: bool,
}

/// Seconds of movement in the picture.
const VIEW_S: f32 = 4.0;

fn setup(p: &dyn Fn(usize) -> f32) -> Setup {
    Setup { distance: p(DISTANCE), spread: p(SPREAD).to_radians(), doppler: p(DOPPLER), tremolo: p(TREMOLO), reflect: p(BOX), balance: p(BALANCE) }
}
/// Speeds in rpm that the switch asks for: horn, drum.
fn target(p: &dyn Fn(usize) -> f32) -> [f32; 2] {
    match p(SPEED) as usize {
        0 => [0.0; 2],
        1 => [p(HORN_SLOW), p(DRUM_SLOW)],
        _ => [p(HORN_FAST), p(DRUM_FAST)],
    }
}

impl Processor for Whirl {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        makeup(0.0);
        self.dry.iter_mut().for_each(|d| d.prepare(sr, 6.0));
        self.os.prepare(sr, OS, OversamplePhase::Linear);
        self.dc.prepare(sr);
        self.rotors.prepare(sr);
        self.reset();
    }
    fn reset(&mut self) {
        self.dry.iter_mut().for_each(DelayLine::reset);
        self.os.reset();
        self.curve.reset();
        self.curve.tick(BIAS);
        self.dc.reset();
        self.rotors.reset();
        (self.push, self.peak, self.first) = (0.0, 0.0, true);
    }
    fn latency(&self) -> usize {
        self.os.latency() + self.rotors.latency()
    }
    fn tail(&self) -> f32 {
        0.05
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, c.sr);
        let first = std::mem::take(&mut self.first);
        if first || c.any_changed(&[DISTANCE, SPREAD, DOPPLER, TREMOLO, BOX, BALANCE]) {
            self.rotors.set(setup(&|i| c.get(i)), first);
        }
        if first || c.any_changed(&[CROSSOVER, TONE]) {
            self.rotors.set_tone(c.get(CROSSOVER), c.get(TONE));
        }
        let span = [c.get(HORN_FAST) - c.get(HORN_SLOW), c.get(DRUM_FAST) - c.get(DRUM_SLOW)];
        self.rotors.turn(target(&|i| c.get(i)), span, c.get(RAMP), n, first);
        let (mut drive, mut mix, mut out) = (c.ramp(DRIVE), c.ramp(MIX), c.ramp_db(OUTPUT));
        let lat = self.latency();
        let rest = Valves.f(BIAS as f64) as f32;
        let (a, b) = (drive.tick(), (1..n).fold(0.0, |_, _| drive.tick()));
        let b = if n > 1 { b } else { a };
        let mut gain = Ramp::new(drive_at(a), drive_at(b), n);
        let mut trim = Ramp::new(makeup(a), makeup(b), n);
        for i in 0..n {
            self.dry[0].push(l[i]);
            self.dry[1].push(r[i]);
            // The cabinet has one input.
            let (g, t) = (gain.tick(), trim.tick());
            let curve = &mut self.curve;
            let x = self.os.tick(0.5 * (l[i] + r[i]) * g, |v| curve.tick(v + BIAS) - rest);
            let x = self.dc.tick(x) * t;
            self.peak = self.peak.max(x.abs() / t);
            let (wl, wr) = self.rotors.tick(x);
            let (m, o) = (mix.tick(), out.tick());
            for (k, (y, w)) in [(&mut *l, wl), (&mut *r, wr)].into_iter().enumerate() {
                let d = self.dry[k].read(lat);
                y[i] = (d + m * (w - d)) * o;
            }
            self.push += 512.0 / (VIEW_S * sr);
            if self.push >= 1.0 {
                self.push -= 1.0;
                c.viz.push(0, self.rotors.heard[0]);
                c.viz.push(1, self.rotors.heard[1]);
            }
        }
        self.peak *= (-(n as f32) / (0.3 * sr)).exp();
        for k in 0..2 {
            c.viz.set(k, self.rotors.rpm(k));
            c.viz.set(2 + k, self.rotors.angle(k));
        }
        c.viz.set(4, self.rotors.cents);
        // Share of the way to the lower ceiling.
        c.viz.set(5, (self.peak / (1.0 / 1.7f32.sqrt())).min(1.0));
    }
}

/// A closed shape around `c`, `radius` as a function of the angle.
fn blob(h: &Hero, c: Pos2, colour: egui::Color32, radius: impl Fn(f32) -> f32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(c, colour);
    let n = 96;
    for i in 0..=n {
        let a = i as f32 / n as f32 * TAU;
        m.colored_vertex(c + vec2(a.sin(), a.cos()) * radius(a), colour);
        if i > 0 {
            m.add_triangle(0, i, i + 1);
        }
    }
    h.ui.painter().add(m);
}

fn hero(h: &mut Hero) {
    let r = h.rect;
    let live = h.sh.viz.history(0).total() >= 8;
    let want = target(&|i| h.p(i));
    let rpm = if live { [h.slot(0), h.slot(1)] } else { want };
    let turn = if live { [h.slot(2), h.slot(3)] } else { [0.6, 2.4] };
    let (ink, lo) = (h.th.ink, h.th.field_lo);

    // The cabinet from above. Down is towards the listener.
    let c = pos2(r.left() + 312.0, r.top() + 66.0);
    let to = |a: f32| vec2(a.sin(), a.cos());
    let side = 68.0;
    h.block(Rect::from_center_size(c, vec2(2.0, 2.0) * side), 8.0, lo);
    // Where the horn throws its highs.
    let trem = h.p(TREMOLO);
    let glow = h.th.field_hi;
    blob(h, c, glow, |a| 64.0 * rotor::horn_beam(a - turn[0], trem));
    // The drum: a ring with its scoop.
    let open = 0.55;
    let ring: Vec<Pos2> = (0..=64).map(|i| c + to(turn[1] + open + (TAU - 2.0 * open) * i as f32 / 64.0) * 52.0).collect();
    h.line(ring, 5.0);
    // The horn and its dummy twin.
    let d = to(turn[0]);
    let s = vec2(-d.y, d.x);
    let bell = |sign: f32| vec![c + s * 3.0, c + d * sign * 26.0 + s * 4.0, c + d * sign * 42.0 + s * 12.0, c + d * sign * 42.0 - s * 12.0, c + d * sign * 26.0 - s * 4.0, c - s * 3.0];
    h.line(bell(-1.0), 2.0);
    let mut horn = egui::Mesh::default();
    bell(1.0).into_iter().for_each(|p| horn.colored_vertex(p, ink));
    for (a, b, e) in [(0, 1, 4), (0, 4, 5), (1, 2, 3), (1, 3, 4)] {
        horn.add_triangle(a, b, e);
    }
    h.ui.painter().add(horn);
    h.dot(c, 6.0, 1.0);

    // Microphones: drag either one for angle and distance.
    let (near, far) = (82.0, 134.0);
    let (d0, d1) = (0.35f32, 3.0f32);
    let radius = near + (far - near) * (h.p(DISTANCE) / d0).ln() / (d1 / d0).ln();
    let half = h.p(SPREAD).to_radians() * 0.5;
    let track: Vec<Pos2> = (0..=40).map(|i| c + to((i as f32 / 20.0 - 1.0) * PI * 0.5) * radius).collect();
    h.line_a(track, 1.0, 0.45);
    let hand = h.ui.input(|i| i.pointer.interact_pos()).unwrap_or(c);
    let v = hand - c;
    let spread = move |_: f32| (2.0 * v.x.abs().atan2(v.y.max(0.0))).to_degrees().min(180.0);
    let distance = move |_: f32| d0 * (d1 / d0).powf(((v.length() - near) / (far - near)).clamp(0.0, 1.0));
    for (sign, name) in [(-1.0, "L"), (1.0, "R")] {
        let p = c + to(sign * half) * radius;
        if sign > 0.0 {
            h.handle(p, 7.0, Some((SPREAD, &spread)), Some((DISTANCE, &distance)));
        } else {
            h.handle(p, 7.0, Some((SPREAD, &spread)), None);
        }
        if half > 0.2 {
            h.note(p + vec2(sign * 13.0, 0.0), if sign < 0.0 { Align2::RIGHT_CENTER } else { Align2::LEFT_CENTER }, name);
        }
    }

    // How fast both turn, and what that does.
    for (k, (name, y)) in [("Horn", r.top()), ("Drum", r.top() + 74.0)].into_iter().enumerate() {
        h.title(pos2(r.left(), y), Align2::LEFT_TOP, name);
        let n = h.number(pos2(r.left(), y + 15.0), Align2::LEFT_TOP, 24.0, format!("{:.0}", rpm[k]));
        h.note(pos2(n.right() + 5.0, n.bottom() - 4.0), Align2::LEFT_BOTTOM, "rpm");
        let bend = rotor::bend(rpm[k], k, h.p(DOPPLER));
        let word = if (rpm[k] - want[k]).abs() < 4.0 {
            if want[k] < 1.0 { "stopped".into() } else { format!("bends {bend:.0} cents") }
        } else if want[k] > rpm[k] {
            "speeding up".into()
        } else {
            "slowing down".to_string()
        };
        h.note(pos2(r.left(), n.bottom() + 1.0), Align2::LEFT_TOP, word);
    }
    h.note(pos2(c.x, r.bottom() + 2.0), Align2::CENTER_BOTTOM, format!("mics at {:.2} m, {:.0} degrees apart", h.p(DISTANCE), h.p(SPREAD)));

    // The sweep of the horn past each microphone.
    let x0 = r.left() + 474.0;
    let t = h.title(pos2(x0, r.top()), Align2::LEFT_TOP, "Horn at each mic");
    h.note(pos2(r.right(), t.center().y), Align2::RIGHT_CENTER, format!("last {VIEW_S:.0} seconds"));
    for (k, name) in ["L", "R"].into_iter().enumerate() {
        let mid = r.top() + 62.0 + 84.0 * k as f32;
        let lane = Rect::from_min_max(pos2(x0 + 18.0, mid - 38.0), pos2(r.right(), mid + 38.0));
        h.block(lane, 4.0, lo);
        h.note(pos2(x0, mid), Align2::LEFT_CENTER, name);
        let n = 512;
        let mut seen = [0.0f32; 512];
        h.sh.viz.history(k).latest(&mut seen);
        let at = |i: usize| -> f32 {
            if live {
                return seen[i];
            }
            let t = (i as f32 - n as f32) / n as f32 * VIEW_S;
            rotor::horn_beam(turn[0] + rpm[0] / 60.0 * TAU * t - if k == 0 { -half } else { half }, trem) * 1.8
        };
        let mut m = egui::Mesh::default();
        for i in 0..n {
            let x = lane.left() + 3.0 + (lane.width() - 6.0) * i as f32 / (n - 1) as f32;
            let y = 1.0 + 33.0 * (at(i) * 0.4).clamp(0.0, 1.0);
            m.colored_vertex(pos2(x, mid - y), ink);
            m.colored_vertex(pos2(x, mid + y), ink);
            let v = 2 * i as u32;
            if i > 0 {
                m.add_triangle(v - 2, v - 1, v);
                m.add_triangle(v - 1, v, v + 1);
            }
        }
        h.ui.painter().add(m);
    }
    let growl = h.slot(5);
    let amp = if growl > 0.93 { "amp saturated" } else if growl > 0.6 { "amp growling" } else { "amp clean" };
    if live {
        h.note(pos2(r.right(), r.bottom() + 2.0), Align2::RIGHT_BOTTOM, amp);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "whirl",
        name: "Whirl",
        kind: Kind::Effect,
        family: Family::Motion,
        tagline: "Rotating speaker with horn, drum and amp",
        guide: "Use Whirl on organ, electric piano, guitar, pads, backing vocals or a whole synth bus. It is mono in, stereo out, like the real cabinet. The main gesture is Speed: automate it between Slow in verses and Fast on held chords and endings, and let Ramp decide how long the change takes. Drive around 12 dB makes chords growl. Close Distance with wide Spread is dramatic on headphones; 1.5 m and 60 degrees sits better in a mix. For guitars and synths raise Horn top to 12 kHz. For a subtle chorus set Mix to 50 % on Slow. The horn_speed and drum_speed meters show whether the rotors have arrived.",
        params: PARAMS,
        presets: &[
            Preset { name: "Sunday morning", desc: "Slow, warm chorale for held organ chords", values: &[("speed", 1.0), ("drive", 7.0), ("distance", 0.9)] },
            Preset { name: "Last chorus", desc: "Fast with a growl, for endings", values: &[("speed", 2.0), ("drive", 13.0), ("distance", 0.7), ("spread", 120.0)] },
            Preset { name: "Rock organ", desc: "Screaming amp, close microphones, quick ramps", values: &[("speed", 2.0), ("drive", 23.0), ("balance", 0.2), ("distance", 0.5), ("spread", 150.0), ("ramp", 0.6), ("tone", 6500.0)] },
            Preset { name: "Guitar through the cab", desc: "Bright and slow, with a tighter image", values: &[("speed", 1.0), ("drive", 10.0), ("tone", 12000.0), ("spread", 80.0), ("crossover", 600.0), ("distance", 1.2)] },
            Preset { name: "Soft electric piano", desc: "Clean, distant and gently turning", values: &[("speed", 1.0), ("drive", 2.0), ("distance", 2.0), ("spread", 90.0), ("horn_slow", 60.0), ("tone", 10000.0), ("box", 0.7)] },
            Preset { name: "Pad halo", desc: "Half wet, a slow wide chorus for pads and voices", values: &[("speed", 1.0), ("drive", 0.0), ("mix", 0.5), ("spread", 180.0), ("tremolo", 0.6), ("tone", 14000.0), ("horn_slow", 36.0), ("drum_slow", 24.0)] },
            Preset { name: "Drum only bass", desc: "Low, soft throb for bass and Rhodes left hand", values: &[("speed", 2.0), ("balance", -0.85), ("drive", 12.0), ("crossover", 1100.0), ("drum_fast", 320.0), ("distance", 0.5)] },
            Preset { name: "Runaway motor", desc: "Far too fast, for effects and transitions", values: &[("speed", 2.0), ("horn_fast", 600.0), ("drum_fast", 560.0), ("drive", 18.0), ("distance", 0.35), ("spread", 180.0), ("ramp", 3.0), ("box", 0.8)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "horn_speed", unit: "rpm", desc: "Speed of the horn right now." },
            MeterSpec { slot: 1, id: "drum_speed", unit: "rpm", desc: "Speed of the drum right now. It lags behind the horn after a change." },
            MeterSpec { slot: 5, id: "amp_load", unit: "", desc: "How close the amp gets to its ceiling: below 0.6 clean, above 0.93 saturated." },
        ],
        sidechain: false,
        new: || {
            Box::new(Whirl {
                sr: 48_000.0,
                dry: [DelayLine::new(), DelayLine::new()],
                os: Oversampler::new(),
                curve: Adaa1::new(Valves),
                dc: DcBlock::new(),
                rotors: Rotors::new(),
                push: 0.0,
                peak: 0.0,
                first: true,
            })
        },
    },
    hero,
    hero_params: &[],
};
