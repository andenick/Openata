//! Nettle: a mono bass synth. One oscillator, a diode ladder, one envelope, and the two things that
//! make a line out of notes: slides between overlapping notes, and accents that pile up.

mod diode;
mod down;
mod picture;

use ct_core::*;
use ct_dsp::osc::poly_blep;
use ct_dsp::shape::{Adaa1, Tanh};
use ct_dsp::synth::{StartKind, VoiceAllocator, VoiceEvent, VoiceMode};
use ct_dsp::util::{DcBlock, fast_tanh, sin_turns, smoothstep};
use ct_ui::Plugin;
pub use diode::{Diode, SING, gain_at};
use down::Down;

params! {
    CUTOFF = P::hz("cutoff", "Cutoff", 40.0, 8000.0, 260.0).desc("Where the filter rests between hits. Low is dark and round, high is bright. The envelope opens it from here.");
    RES = P::pct("resonance", "Resonance", 0.62).desc("Sharpens the sound at the cutoff until it squelches. Near the top the filter almost sings by itself.");
    ENV = P::lin("env", "Env amount", 0.0, 72.0, 32.0).unit(Unit::Semi).desc("How far each new note throws the filter open, in semitones above the cutoff.");
    DECAY = P::skew("decay", "Decay", 30.0, 3000.0, 400.0, 420.0).unit(Unit::Ms).desc("How long the filter takes to close again. Short is a pluck, long is a yowl. Accented notes close faster.");
    ACCENT = P::pct("accent", "Accent", 0.6).desc("What hard hits do: louder, sharper and more open. Accents in a row push the filter higher each time.");
    SLIDE_MS = P::skew("slide_time", "Slide time", 5.0, 600.0, 80.0, 70.0).unit(Unit::Ms).desc("How long the pitch takes to reach the next note when notes overlap. Overlapping notes slide and do not strike again.");
    WAVE = P::pct("wave", "Wave", 0.0).desc("From saw, which is bright and full, to square, which is hollow. Everything between is a mix of the two edges.");
    DRIVE = P::db("drive", "Drive", 0.0, 36.0, 9.0).desc("Overdrive after the filter. A little adds weight, a lot makes it scream. Level stays about the same.");
    SUB = P::pct("sub", "Sub", 0.0).group("Voice").desc("Adds a square one octave below, through the same filter.");
    TUNE = P::lin("tune", "Tune", -24.0, 24.0, 0.0).unit(Unit::Semi).group("Voice").desc("Transposes the instrument. -12 or -24 puts a mid keyboard range into the bass.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.6).group("Voice").desc("Level a held note settles to. Lower it for plucks that die away by themselves.");
    RELEASE = P::skew("release", "Release", 5.0, 1000.0, 90.0, 25.0).unit(Unit::Ms).group("Voice").desc("How long the note rings after the key is let go, to 60 dB down.");
    KEY = P::pct("key_follow", "Key follow", 0.3).group("Voice").desc("How much the filter moves up with higher notes. At 100 % every note keeps the same brightness.");
    FROM = P::pct("accent_from", "Accent from", 0.72).group("Voice").desc("Hits harder than this velocity are accents. Raise it if too many notes jump out.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -5.0).group("Voice").desc("Output level. An ordinary hit peaks a few dB below this, an accent close to it.");
    PRESS_TO = P::choice("press_to", "Press to", &["Open", "Growl", "Vibrato", "Swell"], 0).group("Touch").desc("What pushing harder on a held pad does. Open lifts the filter, Growl adds resonance and overdrive, Swell makes pressure the volume.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. Negative values close the filter or calm the sound instead. In Swell only the amount counts: 100 % is silent until you press.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Resonance", "Decay", "Wave", "Cutoff"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
}

/// Corner of the high-pass in the resonance loop. It keeps the low end full when resonance is up.
pub(crate) const LOOP_HP: f32 = 110.0;
/// Highest the accents can push the filter, in semitones.
pub(crate) const ACCENT_REACH: f32 = 22.0;
const PULSE: f64 = 0.47;
const OS: usize = 4;
/// Samples between updates of cutoff, pitch and envelopes.
const STEP: usize = 4;
/// Chunks after the last sound in which the filters behind the overdrive fall silent.
const RING: u32 = 100;
/// Most samples of one chunk at the inner rate.
const MOST: usize = 32 * OS;

/// Knob to loop gain: even steps in how sharp it sounds rather than in feedback.
pub(crate) fn loop_gain(res: f32) -> f32 {
    let r = 1.0 - res.clamp(0.0, 1.0);
    SING * 1.06 * (1.0 - r * r.sqrt())
}
fn semis(st: f32) -> f32 {
    (st / 12.0).exp2()
}

struct Nettle {
    sr: f32,
    voice: VoiceAllocator<1>,
    touch: Touch,
    finger: Finger,
    key: u8,
    down: bool,
    /// Sounding pitch and where it is going, in semitones.
    pitch: f32,
    goal: f32,
    vel: f32,
    phase: f64,
    octave: f64,
    /// Filter envelope 0..=1 and whether it is still rising.
    env: f32,
    rising: bool,
    amp: f32,
    body: f32,
    /// Accent of the note that sounds, and the charge accents leave behind.
    hit: f32,
    kick: f32,
    charge: f32,
    vib: f32,
    g: f64,
    k: f64,
    gain: f32,
    ladder: Diode,
    couple: f64,
    edges: [f64; 2],
    down_filter: Down,
    /// Chunks until the filters have rung out.
    ringing: u32,
    clip: Adaa1<Tanh>,
    dc: DcBlock,
    ghost: [f32; 2],
}

impl Nettle {
    fn new() -> Self {
        let mut voice = VoiceAllocator::new();
        voice.set_mode(VoiceMode::Legato);
        let mut ladder = Diode::default();
        ladder.reset();
        Self {
            sr: 48_000.0,
            voice,
            touch: Touch::default(),
            finger: Finger::default(),
            key: 36,
            down: false,
            pitch: 36.0,
            goal: 36.0,
            vel: 0.0,
            phase: 0.0,
            octave: 1.0,
            env: 0.0,
            rising: false,
            amp: 0.0,
            body: 1.0,
            hit: 0.0,
            kick: 0.0,
            charge: 0.0,
            vib: 0.0,
            g: 0.01,
            k: 0.0,
            gain: 0.0,
            ladder,
            couple: 0.0,
            edges: [0.0; 2],
            down_filter: Down::new(OS),
            ringing: 0,
            clip: Adaa1::new(Tanh),
            dc: DcBlock::new(),
            ghost: [0.0; 2],
        }
    }
    fn notes(&mut self, c: &Ctx) {
        for n in c.notes {
            self.touch.note(n);
            let struck = matches!(n, Note::On { .. });
            match *n {
                Note::On { key, vel, .. } => self.voice.note_on(key, vel),
                Note::Off { key, .. } => self.voice.note_off(key),
                Note::Cc { cc: 64, v, .. } => self.voice.set_pedal(v >= 0.5),
                Note::AllOff => self.voice.all_notes_off(),
                _ => {}
            }
            while let Some(e) = self.voice.next_event() {
                match e {
                    VoiceEvent::Start { note, velocity, kind, .. } => {
                        (self.key, self.goal, self.down) = (note, note as f32, true);
                        if kind == StartKind::Legato {
                            // Going back to a note that is still held is a slide, not a hit.
                            if struck {
                                self.hit = accent(velocity, c.get(FROM));
                                self.kick = self.hit;
                                self.finger.bend = self.touch.bend(note);
                            }
                            continue;
                        }
                        self.pitch = self.goal;
                        self.vel = velocity;
                        self.hit = accent(velocity, c.get(FROM));
                        self.kick = self.hit;
                        self.rising = true;
                        self.body = 1.0;
                        self.finger.start(&self.touch, note);
                    }
                    VoiceEvent::Release { .. } => self.down = false,
                }
            }
        }
    }
}

/// 0 below the threshold, 1 a little above it.
fn accent(vel: f32, from: f32) -> f32 {
    smoothstep((vel - from) / 0.14 + 0.15)
}

impl Processor for Nettle {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.voice.prepare(sr);
        self.dc.prepare_with_cutoff(sr, 12.0);
        self.reset();
    }
    fn reset(&mut self) {
        let sr = self.sr;
        let (mut dc, mut voice) = (self.dc.clone(), self.voice.clone());
        dc.reset();
        voice.reset();
        *self = Self { sr, dc, voice, ..Self::new() };
    }
    fn latency(&self) -> usize {
        self.down_filter.latency()
    }
    fn tail(&self) -> f32 {
        1.5
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        self.notes(c);
        self.finger.follow(&self.touch, self.key, self.down, c.n, self.sr);
        if !self.down && self.amp < 1e-5 {
            if self.amp > 0.0 {
                self.amp = 0.0;
                self.ladder.reset();
                self.voice.voice_finished(0);
            }
            self.env = 0.0;
            // Fade what the overdrive's filters still hold.
            if self.ringing > 0 {
                self.ringing -= 1;
                self.down_filter.run(&mut [[0.0; MOST]; 2], l, r);
                for (l, r) in l.iter_mut().zip(r) {
                    let y = self.dc.tick(*l);
                    (*l, *r) = (y, y);
                }
            } else {
                l.fill(0.0);
                r.fill(0.0);
            }
            self.charge *= (-(c.n as f32) / (0.22 * self.sr)).exp();
            self.publish(c, 0.0);
            return;
        }
        let (press, slide) = (self.finger.pressure * c.get(PRESS), self.finger.slide * c.get(SLIDE));
        let (pto, sto) = (c.choice(PRESS_TO), c.choice(SLIDE_TO));
        let to = |now: usize, k: usize, v: f32| if now == k { v } else { 0.0 };
        let (open, growl) = (to(pto, 0, press), to(pto, 1, press));
        let swell = to(pto, 3, 1.0) * c.get(PRESS).abs();
        // Half pressure already plays at half level; full pressure is a little louder than a hit.
        let loud = 1.0 - swell + swell * 1.25 * self.finger.pressure;
        let res = c.get(RES) + 0.35 * growl + 0.6 * to(sto, 0, slide) + 0.1 * open;
        let k = loop_gain(res) as f64;
        let wave = (c.get(WAVE) + to(sto, 2, slide)).clamp(0.0, 1.0) as f64;
        let soft = 0.35 + 0.65 * self.vel;
        let acc = c.get(ACCENT);
        let decay = c.get(DECAY) * 6f32.powf(to(sto, 1, slide));
        // Accents close the filter quickly, whatever the knob says.
        let decay = decay + (decay.min(180.0) - decay) * self.hit * acc.min(0.5) * 2.0;
        let dt = STEP as f32 * 1000.0 / self.sr;
        let toward = |ms: f32| 1.0 - (-dt / ms).exp();
        let (fall, settle) = (toward(decay / 6.9), toward(450.0));
        let (glide, attack) = (toward(c.get(SLIDE_MS) / 3.0), toward(0.9));
        let (release, up, down) = (toward(c.get(RELEASE).max(5.0) / 6.9), toward(28.0), toward(210.0));
        let hold = c.get(SUSTAIN) + (1.0 - c.get(SUSTAIN)) * open.abs().max(swell).min(1.0);
        let rest = 12.0 * (c.get(CUTOFF) / 440.0).log2() + 48.0 * open + 36.0 * to(sto, 3, slide) + c.get(KEY) * (self.pitch - 36.0);
        let reach = c.get(ENV) * (0.5 + 0.5 * self.vel);
        let (sub, tune) = (c.get(SUB) as f64, c.get(TUNE) + self.finger.bend);
        let wobble = to(pto, 2, press.abs()) * 0.6;
        let push = 10f32.powf((c.get(DRIVE) + 20.0 * growl).clamp(0.0, 42.0) / 20.0);
        // Match a note of ordinary level before and after the overdrive.
        let trim = 0.24 / fast_tanh(0.13 * push);
        let bias = 0.12f32;
        let skew = fast_tanh(bias);
        let sr = self.sr * OS as f32;
        let gh = (std::f64::consts::PI * (LOOP_HP / sr) as f64).tan();
        let block = 1.0 - (-std::f64::consts::TAU * 22.0 / sr as f64).exp();
        let round = 1.0 - (-std::f64::consts::TAU * (24_000.0 / sr as f64).min(0.4)).exp();
        self.ringing = RING;
        let mut bus = [[0.0f32; MOST]; 2];
        let mut pos = 0;
        while pos < c.n {
            let n = STEP.min(c.n - pos);
            self.pitch += (self.goal - self.pitch) * glide;
            if self.rising {
                self.env += (1.25 - self.env) * attack;
                if self.env >= 1.0 {
                    (self.env, self.rising) = (1.0, false);
                }
            } else {
                self.env -= self.env * fall;
            }
            self.body += (hold - self.body) * settle;
            // The accent circuit: each accent charges a capacitor that empties slower than a bar of
            // sixteenths, so a run of them climbs.
            self.kick *= 1.0 - toward(120.0);
            let aim = 1.15 * self.kick;
            self.charge += (aim - self.charge).max(0.0) * up + (aim - self.charge).min(0.0) * down + self.kick * up * 0.22;
            self.charge = self.charge.min(1.0);
            let aim = if self.down { 1.0 } else { 0.0 };
            self.amp += (aim - self.amp) * if self.down { attack } else { release };
            self.vib = (self.vib + 5.6 * n as f32 / self.sr).fract();
            let st = rest + reach * self.env + ACCENT_REACH * acc * self.charge;
            let hz = (440.0 * semis(st)).clamp(25.0, (0.42 * self.sr).min(19_000.0));
            let g = Diode::coef(hz, sr);
            let note = self.pitch + tune + wobble * sin_turns(self.vib);
            let inc = (440.0 * semis(note - 69.0) / sr).min(0.12);
            let gain = self.amp * self.body * loud * soft * (1.0 + 0.9 * acc * self.hit * (0.35 + 0.65 * self.env));
            // Resonance thins the ladder; give the lost weight back at its input.
            let feed = 0.3 * (1.0 + 0.11 * k);
            let m = (n * OS) as f64;
            let (dg, dk, da) = ((g - self.g) / m, (k - self.k) / m, (gain - self.gain) / m as f32);
            let (phase, octave, couple) = (&mut self.phase, &mut self.octave, &mut self.couple);
            let edges = &mut self.edges;
            for out in &mut bus[0][pos * OS..(pos + n) * OS] {
                *phase += inc as f64;
                if *phase >= 1.0 {
                    *phase -= 1.0;
                    *octave = -*octave;
                }
                let edge = |p: f64| 2.0 * p - 1.0 - poly_blep(p as f32, inc) as f64;
                let p2 = if *phase + PULSE >= 1.0 { *phase + PULSE - 1.0 } else { *phase + PULSE };
                let mut x = edge(*phase) - if wave > 0.0 { wave * edge(p2) } else { 0.0 };
                if sub > 0.0 {
                    // A step of 2 at every other wrap, softened like the saw's.
                    let b = poly_blep(*phase as f32, inc) as f64;
                    x += sub * *octave * if *phase < 0.5 { 1.0 + b } else { 1.0 - b };
                }
                *couple += (x - *couple) * block;
                // Real edges are not infinitely steep, and a hard one would alias in the ladder's tanh.
                edges[0] += (x - *couple - edges[0]) * round;
                edges[1] += (edges[0] - edges[1]) * round;
                (self.g, self.k, self.gain) = (self.g + dg, self.k + dk, self.gain + da);
                let v = self.ladder.tick(edges[1] * feed, self.g, self.k, gh) as f32;
                *out = (self.clip.tick(v * 2.6 * self.gain * push + bias) - skew) * trim;
            }
            pos += n;
        }
        self.down_filter.run(&mut bus, l, r);
        let mut level = c.ramp_db(LEVEL);
        for (l, r) in l.iter_mut().zip(r) {
            let y = self.dc.tick(*l) * level.tick();
            (*l, *r) = (y, y);
        }
        let hz = 440.0 * semis(rest + reach * self.env + ACCENT_REACH * acc * self.charge);
        if self.hit > 0.3 && self.kick > 0.2 && hz >= self.ghost[0] * self.ghost[1] {
            self.ghost = [hz, 1.0];
        }
        self.publish(c, hz.min(19_000.0));
    }
}

impl Nettle {
    fn publish(&mut self, c: &Ctx, hz: f32) {
        self.ghost[1] *= (-(c.n as f32) / (1.2 * self.sr)).exp();
        c.viz.set(0, hz);
        c.viz.set(1, self.k as f32);
        c.viz.set(2, self.charge);
        c.viz.set(3, self.amp * self.body);
        c.viz.set(4, 440.0 * semis(self.pitch + c.get(TUNE) + self.finger.bend - 69.0));
        c.viz.set(5, self.ghost[0]);
        c.viz.set(6, self.ghost[1]);
        c.viz.set(7, if self.amp > 0.0 { (self.goal - self.pitch).abs() } else { 0.0 });
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "nettle",
        name: "Nettle",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Mono bass that squelches, slides and stings",
        guide: "Use Nettle for acid lines, squelchy basses and any monophonic riff that should feel sequenced. The line matters more than the patch: overlap two notes and the pitch slides without a new attack; hit above the Accent from velocity and the note stings, and accents in a row climb. Set Cutoff low (150 to 400 Hz), Resonance 50 to 80 %, Env amount 24 to 40 semitones, then play Cutoff and Decay while the line runs. Play it between C1 and C3. Drive 6 to 12 dB adds weight, above 24 dB it screams. For a plain round bass turn Resonance and Env amount down and Sub up. Push harder on a held pad to open the filter.",
        params: PARAMS,
        presets: &[
            Preset { name: "Rubber line", desc: "Classic squelching saw bass; overlap notes to slide, hit hard to accent", values: &[("cutoff", 240.0), ("resonance", 0.74), ("env", 34.0), ("decay", 380.0), ("accent", 0.75), ("slide_time", 65.0), ("drive", 10.0)] },
            Preset { name: "Hollow square", desc: "Woody square bass with a soft nose, for house and dub", values: &[("level", -7.0), ("wave", 1.0), ("cutoff", 310.0), ("resonance", 0.4), ("env", 22.0), ("decay", 260.0), ("accent", 0.4), ("drive", 4.0), ("sustain", 0.75)] },
            Preset { name: "Warehouse", desc: "Overdriven, screaming acid lead for hard techno", values: &[("level", -2.5), ("cutoff", 420.0), ("resonance", 0.88), ("env", 40.0), ("decay", 620.0), ("accent", 0.9), ("drive", 28.0), ("slide_time", 90.0), ("press_to", 1.0), ("press", 0.7)] },
            Preset { name: "Round weight", desc: "Plain deep bass with an octave below; sits under a busy mix", values: &[("level", -8.5), ("cutoff", 190.0), ("resonance", 0.12), ("env", 14.0), ("decay", 300.0), ("sub", 0.7), ("wave", 0.35), ("accent", 0.25), ("drive", 6.0), ("sustain", 0.9), ("release", 60.0)] },
            Preset { name: "Dry pluck", desc: "Short, clicking pluck for fast sixteenths", values: &[("cutoff", 130.0), ("resonance", 0.5), ("env", 46.0), ("decay", 120.0), ("sustain", 0.0), ("release", 60.0), ("accent", 0.7), ("drive", 7.0)] },
            Preset { name: "Slow yowl", desc: "Long filter falls and lazy slides, for half-time lines", values: &[("cutoff", 170.0), ("resonance", 0.8), ("env", 44.0), ("decay", 1900.0), ("slide_time", 240.0), ("wave", 0.5), ("sustain", 0.9), ("release", 180.0), ("drive", 14.0)] },
            Preset { name: "Breathing pad", desc: "A whisper until you press: pressure plays the volume, slide sharpens it", values: &[("cutoff", 600.0), ("resonance", 0.55), ("env", 8.0), ("decay", 900.0), ("level", -1.0), ("press_to", 3.0), ("press", 0.8), ("slide", 0.6), ("sustain", 1.0), ("release", 260.0), ("slide_time", 160.0), ("wave", 0.6), ("sub", 0.4), ("drive", 12.0)] },
            Preset { name: "Whistle tip", desc: "Filter on the edge of singing, for bleeps and high riffs", values: &[("level", -8.0), ("cutoff", 900.0), ("resonance", 1.0), ("env", 18.0), ("decay", 500.0), ("key_follow", 1.0), ("wave", 1.0), ("drive", 3.0), ("accent", 0.5), ("slide_to", 3.0), ("slide", 0.3)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "filter", unit: "Hz", desc: "Where the filter is right now, 0 when silent. Swings between Cutoff and Cutoff plus Env amount." },
            MeterSpec { slot: 2, id: "accent_charge", unit: "", desc: "How much charge accents have built up, 0 to 1. Climbs over a run of accented notes." },
            MeterSpec { slot: 4, id: "pitch", unit: "Hz", desc: "Pitch of the sounding or last note." },
            MeterSpec { slot: 7, id: "to_go", unit: "semitones", desc: "How far a slide still has to travel; 0 when the note has arrived." },
        ],
        sidechain: false,
        new: || Box::new(Nettle::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
