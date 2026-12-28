//! Tine: an electric piano from the hammer to the speaker. Tine or reed, and a pickup you can move.

mod picture;
mod poly;
mod voice;

use ct_core::*;
use ct_dsp::delay::ModDelay;
use ct_dsp::filter::{Biquad, BiquadCoeffs, TiltEq};
use ct_dsp::reverb::Plate;
use ct_dsp::shape::{Adaa1, Oversampler, OversamplePhase, Tanh};
use ct_dsp::util::{DcBlock, sin_turns};
use ct_ui::Plugin;
use poly::{Do, Poly};
use voice::{Common, Play, Voice};

params! {
    TYPE = P::choice("type", "Type", &["Tine", "Reed"], 0).desc("Tine is a struck steel rod in front of a magnet: bell-like, round, growls when played hard. Reed is a steel tongue beside a charged plate: nasal, shorter, barks early.");
    HARDNESS = P::lin("hardness", "Hardness", 0.0, 1.0, 0.45).unit(Unit::Percent).desc("Hammer tip, from soft felt to worn hard rubber. Harder tips bring out the bell and a clearer attack. Playing harder adds to it.");
    DISTANCE = P::skew("distance", "Pickup distance", 0.3, 6.0, 1.8, 1.4).desc("Gap between pickup and tine in millimetres. Close is loud in harmonics and growls, far is pure and mellow. Level stays roughly the same.");
    OFFSET = P::lin("offset", "Pickup offset", -3.0, 3.0, 0.75).desc("Height of the pickup against the resting tine, in millimetres. At 0 the tine passes the centre twice per swing and sounds an octave up and hollow; away from it the fundamental grows.");
    DECAY = P::ms("decay", "Decay", 300.0, 30_000.0, 9000.0).desc("Ring time of C2 (key 48) while the key is held, to 60 dB down. Higher keys ring shorter, lower ones longer, and reeds about half as long.");
    BELL = P::lin("bell", "Bell", 0.0, 2.0, 0.8).unit(Unit::Percent).desc("Level of the high chime at the start of each note. At 0 % the attack is soft and plain.");
    DRIVE = P::db("drive", "Drive", 0.0, 30.0, 6.0).desc("Pushes the preamp. Low settings round off hard chords, high ones growl. Level stays about the same.");
    TREMOLO = P::lin("tremolo", "Tremolo", 0.0, 1.0, 0.25).unit(Unit::Percent).desc("Depth of the slow pulse, moving from side to side or in level depending on Stereo.");
    RATE = P::log("rate", "Rate", 0.3, 12.0, 4.6).unit(Unit::Hz).group("Tremolo").desc("Speed of the tremolo.");
    STEREO = P::lin("stereo", "Stereo", 0.0, 1.0, 1.0).unit(Unit::Percent).group("Tremolo").desc("At 100 % the sound swings between left and right, at 0 % both sides pulse together.");
    RELEASE = P::ms("release", "Release", 30.0, 6000.0, 190.0).group("Action").desc("How fast the felt damper stops the note after the key is let go, to 60 dB down.");
    ACTION = P::lin("action", "Key noise", 0.0, 1.0, 0.25).unit(Unit::Percent).group("Action").desc("Thump of the hammer and the damper.");
    VELOCITY = P::lin("velocity", "Velocity", 0.0, 1.0, 0.85).unit(Unit::Percent).group("Action").desc("How much touch changes level and tone. Lower it for an even part, keep it high to play from whisper to growl.");
    WEAR = P::lin("wear", "Wear", 0.0, 1.0, 0.35).unit(Unit::Percent).group("Action").desc("How unevenly the keys are set up. At 0 % all are alike; higher, each key keeps its own small faults in pickup position, bell, ring time and level. The pitch stays exact. Counts from the next note.");
    TUNE = P::lin("tune", "Tune", -24.0, 24.0, 0.0).unit(Unit::Semi).group("Action").desc("Moves the whole keyboard up or down.");
    TONE = P::lin("tone", "Tone", -1.0, 1.0, 0.0).unit(Unit::Percent).group("Speaker").desc("Tilts the balance: left is warm, right is bright.");
    SPEAKER = P::lin("speaker", "Speaker", 0.0, 1.0, 0.4).unit(Unit::Percent).group("Speaker").desc("From the direct output to a miked cabinet with two 12-inch speakers: less sizzle, more middle.");
    CHORUS = P::lin("chorus", "Chorus", 0.0, 1.0, 0.0).unit(Unit::Percent).group("Speaker").desc("Slow stereo chorus after the speaker, for wide ballad sounds.");
    ROOM = P::lin("room", "Room", 0.0, 1.0, 0.15).unit(Unit::Percent).group("Speaker").desc("Amount of a medium room around the speaker.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Speaker").desc("Output level. Turn it down for thick chords.");
    PRESS_TO = P::choice("press_to", "Press to", &["Growl", "Hold", "Tremolo", "Mute", "Swell"], 0).group("Touch").desc("What pushing harder on a held pad does. Growl moves the pickup closer and keeps the note going. Hold drives the tine for endless notes. Swell takes the hammer away, as far as Press depth says, and lets pressure bring the note in.");
    PRESS = P::lin("press", "Press depth", -1.0, 1.0, 0.6).unit(Unit::Percent).group("Touch").desc("How strongly pressure acts. A negative Growl moves the pickup away and mellows the note. In Swell the part of the strike that is left: about a fifth at 80 %, next to nothing at 100 %.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Offset", "Bell", "Tremolo"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::lin("slide", "Slide depth", -1.0, 1.0, 0.4).unit(Unit::Percent).group("Touch").desc("How strongly the finger's position acts.");
}

const VOICES: usize = 16;

struct Tine {
    sr: f32,
    poly: Poly<VOICES>,
    voices: Vec<Voice>,
    /// Tremolo phase in turns, shared by all keys as on the originals.
    phase: f32,
    /// Side gains of each voice at the end of the last chunk.
    side: [(f32, f32); VOICES],
    amp: [Oversampler; 2],
    clip: [Adaa1<Tanh>; 2],
    dc: [DcBlock; 2],
    tilt: [TiltEq; 2],
    cab: [[Biquad; 4]; 2],
    chorus: [ModDelay; 2],
    room: Plate,
    still: f32,
    shown: usize,
}

impl Tine {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            poly: Poly::new(),
            voices: (0..VOICES).map(|v| Voice::new(0x717E + v as u64)).collect(),
            phase: 0.0,
            side: [(1.0, 1.0); VOICES],
            amp: std::array::from_fn(|_| Oversampler::new()),
            clip: std::array::from_fn(|_| Adaa1::new(Tanh)),
            dc: std::array::from_fn(|_| DcBlock::new()),
            tilt: std::array::from_fn(|_| TiltEq::new()),
            cab: std::array::from_fn(|_| std::array::from_fn(|_| Biquad::new())),
            chorus: [ModDelay::new(1), ModDelay::new(2)],
            room: Plate::new(),
            still: 1e9,
            shown: 0,
        }
    }
}

fn play(c: &Ctx, f: &Finger) -> (Play, f32) {
    let (press, slide) = (f.pressure * c.get(PRESS), f.slide * c.get(SLIDE));
    let push = |k: usize| if c.choice(PRESS_TO) == k { press } else { 0.0 };
    let move_ = |k: usize| if c.choice(SLIDE_TO) == k { slide } else { 0.0 };
    let p = Play {
        bend: f.bend,
        near: (-1.9 * push(0)).exp(),
        feed: (1.6 * push(0)).clamp(0.0, 1.0),
        drive_to: 0.7 * push(1).abs() + 1.1 * push(4).abs(),
        mute: push(3).abs(),
        offset: 2.0 * move_(0),
        bell: 2.0 * move_(1),
        swell: if c.choice(PRESS_TO) == 4 { c.get(PRESS).abs() } else { 0.0 },
    };
    (p, push(2).abs() + move_(2).abs())
}

impl Processor for Tine {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.poly.prepare(sr);
        for k in 0..2 {
            self.amp[k].prepare(sr, 2, OversamplePhase::LowLatency);
            // A reed that swells moves the middle of its wave; at 5 Hz that was heard as a thump.
            self.dc[k].prepare_with_cutoff(sr, 16.0);
            self.tilt[k].prepare(sr);
            self.chorus[k].prepare(sr, 40.0);
            self.chorus[k].set(9.0, 2.4, 0.55, 0.0);
            self.chorus[k].lfo().set_phase_offset(0.25 * k as f32);
            for b in &mut self.cab[k] {
                b.prepare(sr);
            }
            let top = |hz: f32| hz.min(0.45 * sr);
            self.cab[k][0].set(BiquadCoeffs::highpass(sr, 75.0, 0.8));
            self.cab[k][1].set(BiquadCoeffs::peak(sr, 2300.0, 1.1, 4.0));
            self.cab[k][2].set(BiquadCoeffs::matched_lowpass(sr, top(4700.0), 0.9));
            self.cab[k][3].set(BiquadCoeffs::peak(sr, 420.0, 0.8, -2.5));
        }
        self.room.prepare(sr);
        self.room.set(1.1, 8.0, 7000.0, 4200.0, 0.3);
        self.reset();
    }
    fn reset(&mut self) {
        self.poly.reset();
        for (k, v) in self.voices.iter_mut().enumerate() {
            *v = Voice::new(0x717E + k as u64);
        }
        self.phase = 0.0;
        self.side = [(1.0, 1.0); VOICES];
        for k in 0..2 {
            self.amp[k].reset();
            self.clip[k].reset();
            self.dc[k].reset();
            self.tilt[k].reset();
            self.chorus[k].reset();
            self.cab[k].iter_mut().for_each(|b| b.reset());
        }
        self.room.reset();
        self.still = 1e9;
    }
    fn tail(&self) -> f32 {
        4.0
    }
    fn latency(&self) -> usize {
        self.amp[0].latency()
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let common = Common {
            sr: 2.0 * self.sr,
            kind: c.choice(TYPE),
            hardness: c.get(HARDNESS),
            distance: c.get(DISTANCE),
            offset: c.get(OFFSET),
            t60: c.get(DECAY) * 0.001,
            release: c.get(RELEASE) * 0.001,
            bell: c.get(BELL),
            action: c.get(ACTION),
            velocity: c.get(VELOCITY),
            tune: c.get(TUNE),
            wear: c.get(WEAR),
            moved: c.any_changed(&[TYPE, DECAY, RELEASE, TUNE]),
        };
        self.phase = (self.phase + c.get(RATE) * c.n as f32 / self.sr).fract();
        let wave = sin_turns(self.phase);
        let (depth, stereo) = (c.get(TREMOLO), c.get(STEREO));
        // Side to side keeps the power constant; together both sides dip.
        let sides = |extra: f32| {
            let d = (depth + extra).min(1.0);
            let pulse = 1.0 - 0.5 * d * (1.0 - wave) * (1.0 - stereo);
            let pan = 0.92 * d * wave * stereo;
            ((1.0 - pan).sqrt() * pulse, (1.0 + pan).sqrt() * pulse)
        };
        // Everything up to the preamp runs at twice the rate.
        let (mut wide_l, mut wide_r) = ([0.0f32; 2 * CHUNK], [0.0f32; 2 * CHUNK]);
        let (voices, side, shown) = (&mut self.voices, &mut self.side, &mut self.shown);
        let mut next = *side;
        let (ctx, n) = (&*c, c.n as f32);
        self.poly.run(ctx, |v, finger, what| {
            let ((p, extra), voice) = (play(ctx, finger), &mut voices[v]);
            match what {
                Do::Start { key, vel, fresh } => {
                    voice.start(&common, &p, key, vel, fresh);
                    if fresh {
                        side[v] = sides(extra);
                    }
                    *shown = v;
                }
                Do::Release => voice.release(&common),
                Do::Cut => voice.cut(),
                Do::Render { from, to, gain } => {
                    let (a, b) = (side[v], sides(extra));
                    next[v] = b;
                    let mix = |a: f32, b: f32, at: usize| a + (b - a) * at as f32 / n;
                    let gl = (mix(a.0, b.0, from) * gain.0, mix(a.0, b.0, to) * gain.1);
                    let gr = (mix(a.1, b.1, from) * gain.0, mix(a.1, b.1, to) * gain.1);
                    return voice.render(&common, &p, &mut wide_l[2 * from..2 * to], &mut wide_r[2 * from..2 * to], gl, gr);
                }
            }
            true
        });
        *side = next;

        let busy = wide_l.iter().any(|x| *x != 0.0);
        self.still = if busy { 0.0 } else { self.still + n };
        // Also while asleep: a change is told only once.
        if c.changed(TONE) {
            for k in 0..2 {
                self.tilt[k].set(900.0, 7.0 * c.get(TONE));
            }
        }
        if self.still < 3.0 * self.sr {
            let (mut drive, mut level) = (c.ramp_db(DRIVE), c.ramp_db(LEVEL));
            let (mut speaker, mut chorus, mut room) = (c.ramp(SPEAKER), c.ramp(CHORUS), c.ramp(ROOM));
            let drive: [f32; CHUNK] = std::array::from_fn(|i| if i < c.n { 0.55 * drive.tick() } else { 0.0 });
            // The preamp's answer to a firm note stays where it was, whatever the drive.
            let even = |d: f32| 0.125 / (0.45 * d).tanh();
            let (from, to) = (even(drive[0]), even(drive[c.n - 1]));
            for i in 0..c.n {
                let d = drive[i];
                let g = from + (to - from) * i as f32 / n;
                let (s, ch, wet, out) = (speaker.tick(), 0.7 * chorus.tick(), room.tick(), level.tick());
                let mut y = [0.0f32; 2];
                for (k, wide) in [&wide_l, &wide_r].into_iter().enumerate() {
                    let mut at = 2 * i;
                    let clip = &mut self.clip[k];
                    let x = self.amp[k].tick(0.0, |_| {
                        let v = clip.tick(wide[at] * d);
                        at += 1;
                        v
                    });
                    let x = self.tilt[k].tick(self.dc[k].tick(x * g));
                    let boxed = self.cab[k].iter_mut().fold(x, |x, b| b.tick(x));
                    let x = x + (boxed - x) * s;
                    let copy = self.chorus[k].tick(x);
                    y[k] = x * (1.0 - 0.3 * ch) + copy * ch;
                }
                let (wl, wr) = self.room.tick(y[0], y[1]);
                l[i] = (y[0] * (1.0 - 0.25 * wet) + wl * wet) * out;
                r[i] = (y[1] * (1.0 - 0.25 * wet) + wr * wet) * out;
            }
        }
        let v = &self.voices[self.shown];
        let swing = if v.loud > 1e-5 { v.swing() } else { 0.0 };
        c.viz.set(0, swing);
        c.viz.set(1, v.hz);
        c.viz.set(2, v.full);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "tine",
        name: "Tine",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Electric piano: tine or reed, with a pickup you can move",
        guide: "Use Tine for electric piano parts from soft ballad chords to growling funk. Pick Tine (round, bell-like) or Reed (nasal, short). The tone is decided by where the pickup sits: Pickup distance sets how early hard notes growl, Pickup offset near 0 mm doubles the pitch and sounds hollow, 0.5 to 1.5 mm is the classic voicing, beyond 2 mm is thin and mellow. Then set Hardness and Bell for the attack, Drive for bite and Tremolo for movement. Touch matters: velocity goes from pure to barking, and pressing a held pad moves the pickup closer. Watch for: deep Drive with thick low chords gets muddy; lower Drive or raise Pickup distance.",
        params: PARAMS,
        presets: &[
            Preset { name: "Suitcase ballad", desc: "Soft, wide stereo tremolo; warm chords behind a singer", values: &[("hardness", 0.35), ("distance", 1.9), ("offset", 0.9), ("bell", 0.65), ("drive", 4.0), ("tremolo", 0.55), ("rate", 3.4), ("tone", -0.15), ("room", 0.25)] },
            Preset { name: "Stage bright", desc: "Hard tips and a clear bell that cut through a band", values: &[("hardness", 0.75), ("distance", 1.1), ("offset", 0.6), ("bell", 1.4), ("drive", 8.0), ("tremolo", 0.0), ("tone", 0.3), ("speaker", 0.1)] },
            Preset { name: "Reed soul", desc: "Nasal reed piano through a small amp, with slow pulse", values: &[("type", 1.0), ("hardness", 0.5), ("distance", 1.3), ("offset", 0.4), ("decay", 6000.0), ("bell", 0.5), ("drive", 12.0), ("tremolo", 0.4), ("rate", 5.6), ("stereo", 0.0), ("speaker", 0.8)] },
            Preset { name: "Dirty funk", desc: "Close pickup and hot preamp; short, barking comping", values: &[("hardness", 0.65), ("distance", 0.7), ("offset", 0.45), ("decay", 5000.0), ("drive", 19.0), ("tremolo", 0.0), ("speaker", 0.85), ("release", 90.0), ("action", 0.4)] },
            Preset { name: "Played by pressure", desc: "A soft touch of the note, then it swells as far as you press", values: &[("press_to", 4.0), ("press", 0.8), ("hardness", 0.3), ("distance", 1.2), ("offset", 0.7), ("bell", 0.3), ("release", 900.0), ("chorus", 0.5), ("room", 0.45), ("action", 0.0)] },
            Preset { name: "Music box", desc: "Tiny chimes an octave up, almost only bell", values: &[("tune", 12.0), ("hardness", 0.9), ("distance", 3.2), ("offset", 0.0), ("bell", 2.0), ("drive", 0.0), ("tremolo", 0.0), ("release", 1800.0), ("room", 0.5), ("speaker", 0.0), ("action", 0.5)] },
            Preset { name: "Chorus and glass", desc: "Polished ballad sound of the eighties: bell, chorus, no dirt", values: &[("hardness", 0.6), ("distance", 2.4), ("offset", 1.2), ("bell", 1.7), ("drive", 1.0), ("tremolo", 0.0), ("tone", 0.35), ("chorus", 0.8), ("speaker", 0.0), ("room", 0.35)] },
            Preset { name: "Broken reed bass", desc: "Overdriven low reeds for riffs and bass lines", values: &[("type", 1.0), ("tune", -12.0), ("hardness", 0.8), ("distance", 0.5), ("offset", 0.2), ("bell", 0.3), ("drive", 21.0), ("tremolo", 0.0), ("speaker", 1.0), ("tone", -0.2), ("release", 80.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "swing", unit: "mm", desc: "How far the tine of the latest note swings to each side. Compare with Pickup distance: beyond it the note growls." },
            MeterSpec { slot: 1, id: "pitch", unit: "Hz", desc: "Pitch of the latest note, including bends." },
        ],
        sidechain: false,
        new: || Box::new(Tine::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
