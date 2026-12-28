//! Tether: scanned synthesis. A slow string moves by itself; the keys read its shape as a wave.

mod picture;
mod poly;
mod string;
mod voice;

use ct_core::*;
use ct_dsp::guard::ChunkGuard;
use ct_dsp::reverb::Plate;
use ct_dsp::util::sin_turns;
use ct_ui::Plugin;
use poly::{Do, Poly};
use string::{Law, Material, PATHS, REST, STEPS, WAVES};
use voice::{Common, Kit, Play, Voice};

params! {
    MOTION = P::log("motion", "Motion", 0.03, 30.0, 0.45).unit(Unit::Hz).desc("How fast the string swings. Below 1 Hz the tone unfolds slowly, at 5 Hz it flutters, above 15 Hz it turns rough and metallic.");
    HAMMER = P::lin("hammer", "Hammer", 0.0, 1.0, 0.5).unit(Unit::Percent).desc("Shape of the blow that starts each note, from a broad palm (soft, few overtones) to a needle (bright, buzzing). Playing harder narrows it.");
    TENSION = P::lin("tension", "Tension", 0.0, 1.0, 0.35).unit(Unit::Percent).desc("At 0 % every place on the string swings in step and the tone breathes. Higher, waves run along it and the overtones move each at their own speed.");
    STIFF = P::lin("stiffness", "Stiffness", 0.0, 1.0, 0.1).unit(Unit::Percent).desc("Makes the small ripples faster than the large ones, for shimmer and glassy, restless highs.");
    SETTLE = P::log("settle", "Settle", 0.1, 60.0, 5.0).unit(Unit::Sec).desc("Time for the largest wave to calm down by 60 dB after a blow. Short gives a pluck that ends in the rest shape, long keeps moving.");
    WIND = P::lin("wind", "Wind", 0.0, 1.0, 0.18).unit(Unit::Percent).desc("Random gusts that keep the string alive, so that held notes never stand still. No two notes are the same.");
    PATH = P::lin("path", "Scan path", 0.0, 1.0, 0.15).unit(Unit::Percent).desc("How far the scanner strays from walking straight along the string. More folds the shape over itself and adds overtones.");
    CUTOFF = P::hz("cutoff", "Filter", 60.0, 18_000.0, 3200.0).desc("Low-pass filter after the scanner. Opens with velocity.");
    REST_KIND = P::choice("rest", "Rest shape", &REST, 3).group("String").desc("The shape the string returns to, and so the tone a long note ends in. Flat ends in silence.");
    REST_LEVEL = P::lin("rest_level", "Rest level", 0.0, 1.0, 0.4).unit(Unit::Percent).group("String").desc("Height of the rest shape. Low lets the blow and the wind decide the tone, high keeps it steady.");
    PLACE = P::lin("place", "Place", 0.0, 1.0, 0.3).unit(Unit::Percent).group("String").desc("Where the hammer and a pushing finger meet the string.");
    PATH_KIND = P::choice("path_kind", "Path", &PATHS, 0).group("String").desc("How the scanner strays: Swing hurries and lingers, Wrinkle trembles, Mirror goes there and back, Stutter stops at three places.");
    RESONANCE = P::lin("resonance", "Resonance", 0.0, 1.0, 0.15).unit(Unit::Percent).group("Filter").desc("Emphasis at the filter's edge.");
    FOLLOW = P::lin("follow", "Key follow", 0.0, 1.0, 0.5).unit(Unit::Percent).group("Filter").desc("How much higher keys open the filter. At 100 % every key has the same tone.");
    ATTACK = P::ms("attack", "Attack", 1.0, 5000.0, 4.0).group("Level").desc("Time for the note to come in.");
    DECAY = P::ms("decay", "Decay", 10.0, 20_000.0, 2500.0).group("Level").desc("Time for the note to fall to Sustain.");
    SUSTAIN = P::lin("sustain", "Sustain", 0.0, 1.0, 0.6).unit(Unit::Percent).group("Level").desc("Level a held note stays at.");
    RELEASE = P::ms("release", "Release", 5.0, 10_000.0, 500.0).group("Level").desc("Time for the note to fade after the key is let go.");
    SPREAD = P::lin("spread", "Spread", 0.0, 50.0, 9.0).unit(Unit::Cents).group("Output").desc("Two scanners read the string, one per side. This detunes them against each other, for width and slow beating.");
    ROOM = P::lin("room", "Room", 0.0, 1.0, 0.25).unit(Unit::Percent).group("Output").desc("Amount of a large, soft room.");
    VELOCITY = P::lin("velocity", "Velocity", 0.0, 1.0, 0.7).unit(Unit::Percent).group("Output").desc("How much touch changes level, hammer and filter.");
    TUNE = P::lin("tune", "Tune", -24.0, 24.0, 0.0).unit(Unit::Semi).group("Output").desc("Moves the whole keyboard up or down.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Output").desc("Output level. Turn it down for thick chords.");
    PRESS_TO = P::choice("press_to", "Press to", &["Push", "Storm", "Brighten", "Vibrato", "Swell"], 0).group("Touch").desc("What pressing harder on a held pad does. Push lifts the string at Place, and it swings back when you let go. Storm throws the whole string about, rougher, faster and louder the harder you press. Swell keeps the note quiet until you press.");
    PRESS = P::lin("press", "Press depth", -1.0, 1.0, 0.6).unit(Unit::Percent).group("Touch").desc("How strongly pressure acts. A negative Push presses down instead of lifting. Swell is almost silent without pressure at 100 % and 14 dB down at 80 %.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Place", "Scan path", "Filter"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE). Place is where the next stroke, or a finger that pushes, meets the string.");
    SLIDE = P::lin("slide", "Slide depth", -1.0, 1.0, 0.4).unit(Unit::Percent).group("Touch").desc("How strongly the finger's position acts.");
}

const VOICES: usize = 8;
const SEED: u64 = 0x7E78;

struct Tether {
    sr: f32,
    poly: Poly<VOICES>,
    voices: Vec<Voice>,
    kit: Kit,
    law: Law,
    vibrato: f32,
    /// Samples since the first voice's turn to move its string. The others follow evenly spread, or
    /// a chord would do all its work in one block.
    clock: usize,
    guard: ChunkGuard,
    room: Plate,
    still: f32,
    shown: usize,
    since_drawn: usize,
}

impl Tether {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            poly: Poly::new(),
            voices: (0..VOICES).map(|v| Voice::new(SEED + v as u64)).collect(),
            kit: Kit::new(),
            law: Law::new(),
            vibrato: 0.0,
            clock: 0,
            guard: ChunkGuard::new(),
            room: Plate::new(),
            still: 1e9,
            shown: 0,
            since_drawn: 0,
        }
    }
}

fn play(c: &Ctx, f: &Finger) -> Play {
    let (press, slide) = (f.pressure * c.get(PRESS), f.slide * c.get(SLIDE));
    let push = |k: usize| if c.choice(PRESS_TO) == k { press } else { 0.0 };
    let move_ = |k: usize| if c.choice(SLIDE_TO) == k { slide } else { 0.0 };
    Play {
        bend: f.bend,
        push: 1.5 * push(0) + 0.6 * push(4),
        storm: push(1).abs().min(1.0),
        bright: 4.0 * push(2) + 4.0 * move_(2),
        vibrato: 0.7 * push(3),
        place: move_(0),
        path: move_(1),
        // The depth is how much of the note waits for the finger.
        swell: (c.choice(PRESS_TO) == 4).then(|| {
            let (d, p) = (c.get(PRESS).abs().min(1.0), f.pressure);
            1.3 * (1.0 - d + d * p * (0.5 + 0.5 * p)).max(0.01)
        }),
    }
}

impl Processor for Tether {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.poly.prepare(sr);
        self.voices.iter_mut().for_each(|v| v.prepare(sr));
        self.room.prepare(sr);
        self.room.set(3.2, 18.0, 8000.0, 3800.0, 0.6);
        self.reset();
    }
    fn reset(&mut self) {
        self.poly.reset();
        for (k, v) in self.voices.iter_mut().enumerate() {
            v.clear(SEED + k as u64);
        }
        self.room.reset();
        self.guard = ChunkGuard::new();
        (self.vibrato, self.clock) = (0.0, 0);
        self.still = 1e9;
        self.since_drawn = 0;
    }
    fn tail(&self) -> f32 {
        8.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        self.vibrato = (self.vibrato + 5.4 * c.n as f32 / self.sr).fract();
        if c.any_changed(&[MOTION, TENSION, STIFF, SETTLE, WIND]) {
            self.law.set(&Material { motion: c.get(MOTION), tension: c.get(TENSION), stiffness: c.get(STIFF), settle: c.get(SETTLE), wind: c.get(WIND) });
        }
        if c.any_changed(&[REST_KIND, REST_LEVEL]) {
            self.law.set_rest(c.choice(REST_KIND), c.get(REST_LEVEL));
        }
        let hop = (self.sr / STEPS).round() as usize;
        let clock = self.clock;
        self.clock = (self.clock + c.n) % hop;
        let mut now = 0;
        let detune = 0.5 * (c.get(SPREAD) / 100.) / 12.;
        let common = Common {
            sr: self.sr,
            hammer: c.get(HAMMER),
            place: c.get(PLACE),
            path: c.get(PATH),
            path_kind: c.choice(PATH_KIND),
            cutoff: c.get(CUTOFF),
            resonance: c.get(RESONANCE),
            follow: c.get(FOLLOW),
            env: [c.get(ATTACK), c.get(DECAY), c.get(SUSTAIN), c.get(RELEASE)],
            ratios: [(-detune).exp2(), detune.exp2()],
            swell_k: 1.0 - (-1000.0 / (12.0 * self.sr)).exp(),
            velocity: c.get(VELOCITY),
            tune: c.get(TUNE),
            wave: sin_turns(self.vibrato),
        };
        let (voices, shown, kit, law) = (&mut self.voices, &mut self.shown, &mut self.kit, &self.law);
        let ctx = &*c;
        self.poly.run(ctx, |v, finger, what| {
            let (p, voice) = (play(ctx, finger), &mut voices[v]);
            match what {
                Do::Start { key, vel, fresh } => {
                    let late = clock + now + hop - v * hop / VOICES;
                    voice.start(kit, law, late, &common, &p, key, vel, fresh);
                    *shown = v;
                }
                Do::Release => voice.release(),
                Do::Render { from, to, gain } => {
                    now = to;
                    return voice.render(kit, law, &common, &p, &mut l[from..to], &mut r[from..to], gain);
                }
            }
            true
        });
        let sounding = self.voices.iter().any(|v| v.awake);
        self.still = if sounding { 0.0 } else { self.still + c.n as f32 };
        if self.still < 6.0 * self.sr {
            let (mut room, mut level) = (c.ramp(ROOM), c.ramp_db(LEVEL));
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                let (a, b) = (*l * 0.19, *r * 0.19);
                let (wl, wr) = self.room.tick(a, b);
                let (wet, g) = (room.tick(), level.tick());
                *l = (a * (1.0 - 0.3 * wet) + wl * wet * 1.2) * g;
                *r = (b * (1.0 - 0.3 * wet) + wr * wet * 1.2) * g;
            }
            self.guard.run(l, r, self.sr);
        }

        self.since_drawn += c.n;
        if self.since_drawn as f32 > 0.008 * self.sr {
            self.since_drawn = 0;
            let v = &self.voices[self.shown];
            c.viz.set(0, if v.awake { 1.0 } else { 0.0 });
            c.viz.set(1, v.hz);
            if v.awake {
                let mut energy = (0.0, 1e-9);
                for (i, x) in v.slow.x.iter().enumerate() {
                    c.viz.set_curve(0, i, x.0);
                    c.viz.set_curve(0, i + WAVES, x.1);
                    let e = x.0 * x.0 + x.1 * x.1;
                    energy = (energy.0 + (i + 1) as f32 * e, energy.1 + e);
                }
                for i in 0..CURVE {
                    c.viz.set_curve(1, i, v.heard(i as f32 / CURVE as f32));
                }
                c.viz.set(2, energy.0 / energy.1);
                c.viz.set(3, (0.5 * energy.1).sqrt());
            }
        }
    }
}
const CURVE: usize = ct_core::viz::CURVE;

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "tether",
        name: "Tether",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "A slow string whose moving shape is the sound wave",
        guide: "Use Tether for pads, evolving basses and leads that never repeat. A key hits a slow, elastic string; its shape, read around and around at the pitch of the key, is the waveform. Start with Motion (0.2 to 1 Hz for pads, 3 to 8 Hz for flutter) and Hammer (narrow is bright). Tension decides whether the whole string breathes together or waves run along it. Rest shape and Rest level set the tone a long note ends in; Wind keeps it moving. Scan path adds overtones, Filter tames them. On a pad, pressing pushes the string up at Place. Watch for: Motion above 15 Hz with high Stiffness is noisy by design; with Rest shape Flat and little Wind, notes die away with Settle.",
        params: PARAMS,
        presets: &[
            Preset { name: "Slow water", desc: "Wide, warm pad that keeps shifting; for beds under everything", values: &[("motion", 0.22), ("hammer", 0.35), ("tension", 0.45), ("settle", 20.0), ("wind", 0.4), ("cutoff", 1900.0), ("attack", 450.0), ("sustain", 1.0), ("release", 1800.0), ("spread", 16.0), ("room", 0.5)] },
            Preset { name: "Rubber bass", desc: "Round bass with a wobble that settles into a saw", values: &[("motion", 3.2), ("hammer", 0.45), ("tension", 0.25), ("settle", 0.8), ("wind", 0.0), ("path", 0.0), ("cutoff", 950.0), ("resonance", 0.3), ("rest_level", 0.6), ("tune", -12.0), ("spread", 3.0), ("room", 0.0), ("release", 120.0), ("follow", 0.3)] },
            Preset { name: "Glass loom", desc: "Bright plucks full of shimmer, for arpeggios", values: &[("motion", 5.5), ("hammer", 0.82), ("tension", 0.6), ("stiffness", 0.45), ("settle", 1.4), ("wind", 0.05), ("cutoff", 9000.0), ("rest", 1.0), ("rest_level", 0.35), ("decay", 900.0), ("sustain", 0.12), ("release", 700.0), ("room", 0.4)] },
            Preset { name: "Bent reed lead", desc: "Hollow, vocal lead; press to push the string", values: &[("motion", 1.1), ("hammer", 0.6), ("rest", 4.0), ("rest_level", 0.75), ("path", 0.55), ("path_kind", 2.0), ("settle", 2.0), ("wind", 0.1), ("cutoff", 4200.0), ("sustain", 0.9), ("release", 220.0), ("press", 0.9)] },
            Preset { name: "Played by pressure", desc: "Quiet until you press, then it rises and the string bulges", values: &[("press_to", 4.0), ("press", 0.8), ("motion", 0.5), ("hammer", 0.4), ("wind", 0.25), ("sustain", 1.0), ("attack", 20.0), ("release", 900.0), ("cutoff", 2600.0), ("room", 0.45)] },
            Preset { name: "Storm wire", desc: "Rough, fast string for drones and noise beds", values: &[("motion", 17.0), ("hammer", 0.9), ("tension", 0.8), ("stiffness", 0.7), ("settle", 30.0), ("wind", 0.7), ("path", 0.4), ("path_kind", 1.0), ("cutoff", 5200.0), ("rest_level", 0.2), ("sustain", 1.0), ("press_to", 1.0), ("press", 1.0), ("level", -3.0)] },
            Preset { name: "Breathing organ", desc: "Steady, reedy chord sound with a gentle pulse", values: &[("motion", 0.8), ("hammer", 0.2), ("tension", 0.0), ("stiffness", 0.0), ("settle", 40.0), ("wind", 0.08), ("rest", 2.0), ("rest_level", 0.9), ("path", 0.35), ("sustain", 1.0), ("release", 180.0), ("cutoff", 5000.0), ("spread", 5.0)] },
            Preset { name: "Dry twig", desc: "Tiny percussive tick with a pitch, almost no tail", values: &[("motion", 9.0), ("hammer", 0.95), ("rest", 0.0), ("settle", 0.18), ("wind", 0.0), ("cutoff", 7000.0), ("decay", 160.0), ("sustain", 0.0), ("release", 90.0), ("room", 0.3), ("spread", 0.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 1, id: "pitch", unit: "Hz", desc: "Pitch of the latest note, including bends." },
            MeterSpec { slot: 2, id: "centre", unit: "", desc: "Average overtone number of the string's shape: 1 is a pure tone, above 8 is bright." },
            MeterSpec { slot: 3, id: "swing", unit: "", desc: "RMS height of the string's shape. Near 0 the note is silent." },
        ],
        sidechain: false,
        new: || Box::new(Tether::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
