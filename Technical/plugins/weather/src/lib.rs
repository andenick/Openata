//! Weather: wind and rain that can be played in tune.

use ct_core::*;
use ct_dsp::reverb::{Decay, Diffuser, Fdn8};
use ct_dsp::util::{DcBlock, Rng, midi_to_hz, semitones_to_ratio};
use ct_ui::Plugin;

mod picture;
mod rain;
mod voices;
mod wind;
use rain::{Fall, Rain, SURFACES};
use voices::{State, Voices};
use wind::{Air, Gust, Wind};

params! {
    WIND = P::pct("wind", "Wind", 0.62).desc("Level of the wind: noise that blows through the note you play. Pull it down to hear rain alone.");
    RAIN = P::pct("rain", "Rain", 0.6).desc("Level of the drops: single hits at random moments, each tuned to your note.");
    DENSITY = P::skew("density", "Drops", 0.3, 150.0, 12.0, 7.0).unit(Unit::Hz).desc("Drops per second for each held note. 2 is a dripping tap, 10 a shower, 100 a downpour.");
    FOCUS = P::pct("focus", "Focus", 0.55).desc("How clearly the wind sings. Low is a rush of air with a hint of pitch, high is a clear whistle that can carry a melody.");
    RING = P::skew("ring", "Ring", 20.0, 9_000.0, 700.0, 900.0).unit(Unit::Ms).desc("How long a drop rings after it lands. Short is dry and pattering, long turns rain into chimes.");
    COLOUR = P::pct("colour", "Colour", 0.42).desc("From dark and distant to bright and close. Adds overtones to the wind and hardness to the drops.");
    GUSTS = P::pct("gusts", "Gusts", 0.55).desc("How much the wind rises and falls by itself, taking brightness and rain with it. Zero is steady.");
    SPACE = P::pct("space", "Space", 0.4).desc("Amount of the built-in reverb. Zero is dry and close.");

    SURFACE = P::choice("surface", "Falls on", SURFACES, 0).group("Rain").desc("What the drops hit. Water plops upwards, Glass and Tin chime, Wood knocks, Leaves patter, Embers crackle like a fire.");
    NOTES = P::choice("drop_notes", "Drop notes", &["Same note", "Octaves", "Fifths", "Major five", "Minor five", "Harmonics", "Anywhere"], 2).group("Rain").desc("Which pitches the drops may take around the note you hold. Five means a pentatonic scale on that note. Anywhere is untuned.");
    OCTAVE = P::int("drop_octave", "Drop octave", -1, 3, 1).group("Rain").desc("Octaves between your note and its lowest drops. Real rain is high; low drops sound like a cave.");
    SPLASH = P::pct("splash", "Splash", 0.5).group("Rain").desc("Extra drops at the moment you strike a key, so that notes have a front. The first one always lands on the note itself.");

    RATE = P::skew("gust_speed", "Gust speed", 0.05, 4.0, 0.5, 0.35).unit(Unit::Hz).group("Air").desc("Gusts per second. Below 0.2 it is a slow swell, above 1 it flutters.");
    WIDTH = P::pct("width", "Width", 0.9).group("Air").desc("How far wind and drops spread left and right.");

    ATTACK = P::skew("attack", "Attack", 3.0, 6_000.0, 400.0, 90.0).unit(Unit::Ms).group("Note").desc("How long the wind takes to rise. Softer notes take a little longer.");
    RELEASE = P::skew("release", "Release", 20.0, 12_000.0, 1_200.0, 1_400.0).unit(Unit::Ms).group("Note").desc("How long wind and rain take to die down after you let go. Drops that have landed ring on.");
    VEL = P::pct("velocity", "Velocity", 0.6).group("Note").desc("How much playing softer makes notes quieter, darker and slower.");

    DECAY = P::skew("space_decay", "Space decay", 0.4, 20.0, 4.0, 5.0).unit(Unit::Sec).group("Output").desc("How long the reverb rings, to 60 dB down.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -6.0).group("Output").desc("Output level. A chord of four at full velocity stays below full scale at the default.");

    PRESS_TO = P::choice("press_to", "Press to", &["Storm", "Swell", "Downpour", "Focus"], 0).group("Touch").desc("What pushing harder on a held pad does. Storm raises wind, brightness and rain together. Swell makes notes start quiet and lets pressure bring them in. Downpour only adds drops.");
    PRESS = P::bipolar("press", "Press depth", 0.6).group("Touch").desc("How strongly pressure acts. Negative values turn it around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Colour", "Focus", "Ring", "Wind to rain"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
}

const VOICES: usize = 8;
/// Loudness of wind and of the biggest drop with their knobs at full.
const WIND_FULL: f32 = 0.45;
const RAIN_FULL: f32 = 1.4;
/// The most that all winds together may reach (RMS, before Level).
const AIR: f32 = 0.5;
/// Gain that lets a total of `power` through unchanged while it is well below `room`, and never
/// beyond it. Storms of several notes then share the sky instead of adding up.
pub(crate) fn fit(power: f32, room: f32) -> f32 {
    let x = power / (room * room);
    (1.0 + x * x).sqrt().sqrt().recip()
}
const SEED: u64 = 0x7765_6174;
/// Slots from here on hold pitch, level, focus and brightness of each voice, for the picture.
const PUBLISHED: usize = 8;
const SETS: [&[i8]; 6] = [&[0], &[0, 12, 24, 12], &[0, 7, 12, 19, 24], &[0, 7, 4, 12, 9, 2, 16, 14, 19], &[0, 7, 3, 12, 10, 5, 15, 17, 19], &[0, 12, 19, 24, 28, 31]];

struct Voice {
    finger: Finger,
    env: f32,
    round: f32,
    vel: f32,
    /// Seconds until the next drop.
    until: f32,
    /// Extra drops per second after a strike.
    burst: f32,
    gust: Gust,
    wind: Wind,
    hz: f32,
    bend: f32,
    serial: u32,
    /// Level, focus and brightness of the wind now, for the picture.
    air: [f32; 3],
}

/// Voices at rest. Each has weather of its own.
fn still() -> [Voice; VOICES] {
    std::array::from_fn(|i| Voice {
        finger: Finger::default(),
        env: 0.0,
        round: 0.0,
        vel: 0.0,
        until: 0.0,
        burst: 0.0,
        gust: Gust::new(i as u64 * 7 + 3),
        wind: Wind::new(i as u64 + 100),
        hz: 0.0,
        bend: 1.0,
        serial: 0,
        air: [0.0; 3],
    })
}

struct Weather {
    sr: f32,
    voices: Voices<VOICES>,
    voice: [Voice; VOICES],
    rain: Rain,
    touch: Touch,
    rng: Rng,
    smear: [Diffuser; 2],
    room: Fdn8,
    dc: [DcBlock; 2],
    serial: u32,
    last: usize,
    fell: f32,
    frames: u32,
    /// Power of all winds in the last chunk.
    blown: f32,
}

impl Weather {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            voices: Voices::new(),
            voice: still(),
            rain: Rain::new(),
            touch: Touch::default(),
            rng: Rng::new(SEED),
            smear: [Diffuser::new(), Diffuser::new()],
            room: Fdn8::new(),
            dc: [DcBlock::new(), DcBlock::new()],
            serial: 0,
            last: 0,
            fell: 0.0,
            frames: 0,
            blown: 0.0,
        }
    }
}

impl Processor for Weather {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.smear[0].prepare(sr, &[5.3, 8.9, 14.1]);
        self.smear[1].prepare(sr, &[6.1, 9.7, 12.7]);
        self.room.prepare(sr, 85.0);
        self.room.set_modulation(0.25);
        self.dc.iter_mut().for_each(|d| d.prepare(sr));
        self.reset();
    }
    fn reset(&mut self) {
        (self.voices, self.voice, self.rain) = (Voices::new(), still(), Rain::new());
        self.touch.reset();
        self.rng = Rng::new(SEED);
        (self.serial, self.last, self.fell, self.frames, self.blown) = (0, 0, 0.0, 0, 0.0);
        self.smear.iter_mut().for_each(Diffuser::reset);
        self.room.reset();
        self.dc.iter_mut().for_each(DcBlock::reset);
    }
    fn tail(&self) -> f32 {
        20.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, self.sr);
        for e in c.notes {
            self.touch.note(e);
            self.voices.note(e);
        }
        self.voices.advance(n, sr);
        let dt = n as f32 / sr;
        if c.changed(DECAY) {
            let s = c.get(DECAY);
            self.room.set_decay(Decay { low_s: s * 0.9, mid_s: s, high_s: s * 0.45, low_hz: 220.0, high_hz: 5_000.0 });
        }
        let to = |i: usize, k: usize, v: f32| if c.choice(i) == k { v } else { 0.0 };
        let (press_depth, slide_depth, vel_depth) = (c.get(PRESS), c.get(SLIDE), c.get(VEL));
        let swell = c.choice(PRESS_TO) == 1;
        let (surface, notes) = (c.choice(SURFACE), c.choice(NOTES));
        let calm = fit(std::mem::take(&mut self.blown), AIR);
        for i in 0..VOICES {
            let started = self.voices.slot[i].started();
            let s = self.voices.slot[i];
            if s.state == State::Free {
                continue;
            }
            let v = &mut self.voice[i];
            if let Some(fresh) = started {
                self.last = i;
                self.serial += 1;
                v.serial = self.serial;
                v.finger.start(&self.touch, s.key);
                if fresh {
                    (v.env, v.round, v.vel) = (0.0, 0.0, s.vel);
                    v.wind.reset();
                }
                v.burst = c.get(SPLASH) * (0.3 + 0.7 * s.vel) * 70.0;
            }
            v.finger.follow(&self.touch, s.key, s.down(), n, sr);
            v.vel += (s.vel - v.vel) * (1.0 - (-dt / 0.02).exp());
            let press = v.finger.pressure * press_depth;
            let slide = v.finger.slide * slide_depth;
            let soft = vel_depth * (1.0 - v.vel);
            let seconds = if s.down() { c.get(ATTACK) * 0.001 * (1.0 + 2.0 * soft) } else { c.get(RELEASE) * 0.001 };
            // Aiming past the top gives a rise that arrives.
            let (goal, k) = if s.down() { (1.05, 2.4 / seconds) } else { (0.0, 6.9 / seconds) };
            v.env = (v.env + (goal - v.env) * (1.0 - (-dt * k).exp())).min(1.0);
            v.round += (v.env - v.round) * (1.0 - (-dt * if s.down() { 5.0 } else { 40.0 } / seconds).exp());

            let storm = to(PRESS_TO, 0, press);
            v.gust.tick(dt, c.get(RATE) * (1.5 * storm).exp2());
            // Strength of the moment: 1 is ordinary wind.
            let gust = c.get(GUSTS) * (2.0 * v.gust.now - 0.9);
            let focus = (c.get(FOCUS) + to(SLIDE_TO, 1, slide) + to(PRESS_TO, 3, press)).clamp(0.0, 1.0);
            let bright = (c.get(COLOUR) + to(SLIDE_TO, 0, slide) + 0.35 * gust + 0.45 * storm - 0.7 * soft).clamp(0.0, 1.0);
            let tilt = to(SLIDE_TO, 3, slide);
            let loud = if swell { if press_depth >= 0.0 { 1.0 - 0.97 * press_depth + press } else { 1.0 + press } } else { 1.0 };
            let touch = loud.max(0.0) * (1.0 - 0.75 * soft).powi(2);

            v.bend = semitones_to_ratio(v.finger.bend);
            // Air does not hold its pitch as well as a whistle does.
            let lean = 1.0 + 0.10 * gust * (1.0 - focus).powi(2);
            v.hz = midi_to_hz(s.key as f32) * v.bend * lean;
            let blow = c.get(WIND) * (1.0 - tilt.max(0.0)) * (1.0 + 0.45 * storm);
            let level = WIND_FULL * blow * blow * (1.3 * gust).exp() * touch * v.round * s.to;
            self.blown += level * level;
            let level = level * calm;
            let spread = c.get(WIDTH);
            v.air = [level, focus, bright];
            v.wind.render(&Air { hz: v.hz, focus, bright, level, spread }, sr, l, r);

            // Rain.
            v.burst *= (-dt / 0.09).exp();
            let ring = c.get(RING) * 0.001 * (3.0 * to(SLIDE_TO, 2, slide)).exp2();
            // Rain thins out more slowly than the wind drops.
            let fade = v.round.sqrt();
            let pour = 3.2 * storm.max(0.0) + 1.5 * storm.min(0.0) + 4.0 * to(PRESS_TO, 2, press);
            let steady = c.get(DENSITY) * pour.exp2() * (1.1 * gust).exp2() * fade;
            let density = steady + v.burst;
            v.until -= dt * density;
            let wet = c.get(RAIN) * (1.0 + tilt.min(0.0));
            // Dense rain is a texture and each drop steps back a little.
            let crowd = 1.0 + 0.12 * steady * ring * rain::longest(surface);
            let amp = RAIN_FULL * wet * wet * touch * s.to * (1.0 + 0.4 * storm) / crowd.powf(0.35);
            let first = started.is_some();
            if first || (v.until <= 0.0 && density > 0.01) {
                let q = &mut self.rng;
                v.until = -(1.0 - q.uniform()).max(1e-6).ln();
                let up = if first {
                    0.0
                } else if notes < SETS.len() {
                    let set = SETS[notes];
                    // The first pitches of a set are its most stable ones and come most often.
                    set[((q.uniform().powf(1.4) * set.len() as f32) as usize).min(set.len() - 1)] as f32
                } else {
                    q.uniform() * 40.0 - 6.0
                };
                let mut hz = midi_to_hz(s.key as f32 + 12.0 * c.get(OCTAVE) + up);
                while hz > 7_000.0 {
                    hz *= 0.5;
                }
                // Many small drops and a few big ones.
                let size = if first { 0.5 + 0.5 * c.get(SPLASH) } else { 0.12 + 0.88 * q.uniform().powi(3) };
                let pan = if first { 0.3 * q.bipolar() } else { q.bipolar() } * spread;
                let force = amp * size * if first { (0.35 + 0.65 * c.get(SPLASH)) * s.vel.max(0.1).sqrt() } else { fade.max(v.burst / 70.0).min(1.0) };
                if force > 1e-4 {
                    self.fell += 1.0;
                    self.rain.fall(&Fall { surface, hz, force, ring, bright: bright * (0.5 + 0.5 * size), pan, voice: i, serial: v.serial }, sr);
                }
            }
            if s.state == State::Released && v.round < 3e-4 {
                self.voices.slot[i].state = State::Free;
            }
        }
        let voice = &self.voice;
        self.rain.render(sr, |v, serial| Some(&voice[v as usize]).filter(|v| v.serial == serial).map(|v| v.bend), l, r);

        let (mut space, mut level) = (c.ramp(SPACE), c.ramp_db(LEVEL));
        let [s0, s1] = &mut self.smear;
        for (l, r) in l.iter_mut().zip(r) {
            let (s, g) = (space.tick(), level.tick());
            // Every drop begins by moving the same way, so a downpour would push to one side.
            (*l, *r) = (self.dc[0].tick(*l), self.dc[1].tick(*r));
            let (wl, wr) = self.room.tick(s0.tick(*l) * s, s1.tick(*r) * s);
            let dry = 1.0 - 0.35 * s;
            *l = g * (*l * dry + 0.6 * wl);
            *r = g * (*r * dry + 0.6 * wr);
        }
        self.publish(c, dt);
    }
}

impl Weather {
    fn publish(&mut self, c: &Ctx, dt: f32) {
        self.fell *= (-dt / 1.0).exp();
        self.frames += 1;
        if self.frames % 8 != 1 {
            return;
        }
        let v = &self.voice[self.last];
        c.viz.set(0, v.hz);
        c.viz.set(1, self.fell);
        c.viz.set(2, v.gust.now);
        for (k, (v, s)) in self.voice.iter().zip(&self.voices.slot).enumerate() {
            let on = if s.state == State::Free { 0.0 } else { 1.0 };
            for (j, x) in [v.hz, v.air[0] * on, v.air[1], v.air[2]].into_iter().enumerate() {
                c.viz.set(PUBLISHED + 4 * k + j, x);
            }
        }
        for (k, d) in self.rain.drops.iter().enumerate() {
            c.viz.set_curve(0, k, d.hz * d.bend);
            c.viz.set_curve(1, k, if d.on { d.level } else { 0.0 });
            c.viz.set_curve(2, k, d.peak);
            c.viz.set_curve(3, k, d.pan);
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "weather",
        name: "Weather",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Wind and rain you can play in tune",
        guide: "Use Weather for beds, transitions, foley and for melodies that sound like air. Hold a chord: Wind blows noise through each note and Rain lets drops fall on pitches around it. Set the balance with Wind and Rain first, then Focus: 0.2 is weather with a hint of the chord, 0.8 is a whistle that carries a tune. Falls on and Ring turn rain into chimes, knocks, leaves or a crackling fire. Drop notes decides which pitches the drops take; choose Same note if the harmony gets busy. Gusts keeps it moving, Gust speed sets how fast. Pressing a held pad raises a storm. If it masks other instruments, lower Colour and Wind.",
        params: PARAMS,
        presets: &[
            Preset { name: "Rain on a lake", desc: "Soft plops over a low breeze; hold a chord and let it move", values: &[("wind", 0.5), ("rain", 0.75), ("density", 9.0), ("focus", 0.45), ("ring", 700.0), ("colour", 0.35), ("space", 0.5), ("release", 2_500.0)] },
            Preset { name: "Whistling wind", desc: "A clear, airy lead for slow melodies; press for a storm", values: &[("wind", 0.8), ("rain", 0.0), ("focus", 0.9), ("colour", 0.2), ("gusts", 0.35), ("gust_speed", 0.8), ("attack", 160.0), ("release", 700.0), ("space", 0.45)] },
            Preset { name: "Chimes in the garden", desc: "Long glass drops on a major scale, little wind", values: &[("wind", 0.3), ("rain", 0.8), ("density", 3.5), ("surface", 1.0), ("ring", 4_500.0), ("drop_notes", 3.0), ("colour", 0.5), ("space", 0.55), ("splash", 0.25), ("level", -5.0)] },
            Preset { name: "Storm by pressure", desc: "Far away until you press; then wind and rain break loose", values: &[("wind", 0.85), ("rain", 0.75), ("density", 45.0), ("focus", 0.3), ("ring", 160.0), ("surface", 4.0), ("colour", 0.7), ("gusts", 0.8), ("gust_speed", 0.9), ("press_to", 1.0), ("press", 0.8), ("splash", 0.0), ("attack", 20.0)] },
            Preset { name: "Campfire", desc: "Crackling embers over a low rush; untuned, for scenes", values: &[("wind", 0.45), ("rain", 0.95), ("density", 22.0), ("surface", 5.0), ("drop_notes", 6.0), ("focus", 0.1), ("colour", 0.55), ("gusts", 0.7), ("gust_speed", 1.6), ("ring", 60.0), ("space", 0.12), ("splash", 0.2)] },
            Preset { name: "Tin roof", desc: "Fast metallic patter in minor, plays like a busy arpeggio", values: &[("wind", 0.25), ("rain", 0.85), ("density", 28.0), ("surface", 2.0), ("ring", 240.0), ("drop_notes", 4.0), ("drop_octave", 0.0), ("colour", 0.6), ("space", 0.25), ("splash", 0.8)] },
            Preset { name: "Marimba shower", desc: "Wooden drops with a firm first hit; playable as a mallet", values: &[("wind", 0.12), ("rain", 0.78), ("density", 5.0), ("surface", 3.0), ("ring", 1_600.0), ("drop_octave", 0.0), ("drop_notes", 1.0), ("splash", 1.0), ("colour", 0.5), ("space", 0.3), ("gusts", 0.3), ("level", -5.0)] },
            Preset { name: "Cold front", desc: "Dark, wide air that hides the chord; for beds and risers", values: &[("wind", 0.9), ("rain", 0.2), ("focus", 0.22), ("colour", 0.25), ("gusts", 0.8), ("gust_speed", 0.15), ("attack", 1_800.0), ("release", 4_000.0), ("space", 0.6), ("space_decay", 9.0), ("press", 0.9), ("splash", 0.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch", unit: "Hz", desc: "Pitch of the note played last, as the wind sings it." },
            MeterSpec { slot: 1, id: "drops", unit: "", desc: "Drops that fell in about the last second." },
            MeterSpec { slot: 2, id: "gust", unit: "", desc: "Strength of the wind on the last note right now, 0 to 1." },
        ],
        sidechain: false,
        new: || Box::new(Weather::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
