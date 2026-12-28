//! Drawbar: a tonewheel organ with percussion, key click, valve amp and rotating speaker.

mod amp;
mod hands;
mod picture;
mod rotor;
mod wheels;

use amp::{Amp, Scanner, VIBRATO};
use ct_core::*;
use ct_dsp::delay::DelayLine;
use ct_ui::Plugin;
use hands::Hands;
use rotor::{Rotors, Setup};
use wheels::{Generator, KEYS, Sound};

const fn bar(id: &'static str, name: &'static str, default: f32) -> P {
    P::lin(id, name, 0.0, 8.0, default).group("Drawbars").desc("One of nine drawbars. Pull it out (up to 8) for more of this pipe length; each step is 3 dB. 8 foot is the played note, shorter is higher.")
}

params! {
    ROTOR = P::choice("rotor", "Rotor", &["Brake", "Slow", "Fast"], 1).desc("Speed of the rotating speaker. The light horn gets there in a second, the heavy drum in five, so switch it while a chord rings. The mod wheel also speeds it up.");
    BRILLIANCE = P::bipolar("brilliance", "Brilliance", 0.0).desc("Moves all drawbars together: right pulls out the high ones and pushes in the low ones, left does the opposite. One knob from flutes to full organ.");
    PERC = P::pct("percussion", "Percussion", 0.55).desc("A short ping on notes played after all keys were up. Play detached to hear it on every note, legato to hear it once.");
    CLICK = P::pct("click", "Key click", 0.35).desc("The spark of nine contacts closing under each key. Gives fast playing its bite.");
    VIBRATO_ = P::choice("vibrato", "Vibrato", VIBRATO, 6).desc("Vibrato bends the pitch, Chorus mixes that with the straight sound. Chorus 3 is the classic thick shimmer.");
    DRIVE = P::db("drive", "Drive", 0.0, 36.0, 11.0).desc("Pushes the valve amp. Below 6 dB is clean, 12 growls on chords, 24 screams. Loudness stays about the same.");
    DISTANCE = P::log("mic_distance", "Mic distance", 0.35, 3.0, 0.7).desc("Metres from the microphones to the speaker. Close is choppy and dramatic, far is smooth.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -8.0).desc("Output level. At -8 dB two full hands stay clear of the ceiling.");
    PERC_TONE = P::choice("perc_tone", "Ping pitch", &["Second", "Third"], 1).group("Keys").desc("Harmonic of the percussion. Second is an octave up and round, third adds a twelfth and is the jazz ping.");
    PERC_MS = P::ms("perc_decay", "Ping length", 60.0, 3000.0, 420.0).group("Keys").desc("How long the percussion rings.");
    LEAK = P::pct("leakage", "Leakage", 0.3).group("Keys").desc("Neighbouring wheels that bleed into the note. Adds age and a slight dirt to single notes.");
    VELOCITY = P::pct("velocity", "Velocity", 0.35).group("Keys").desc("How much a hard touch is louder and closes the contacts faster than a soft one. 0 is a real organ, where touch does nothing.");
    RELEASE = P::skew("release", "Release", 3.0, 4000.0, 200.0, 12.0).unit(Unit::Ms).group("Keys").desc("Fade after the key is let go. A real organ stops at once; longer turns it into a pad.");
    PRESS_TO = P::choice("press_to", "Press to", &["Open bars", "Rotor", "Swell", "Growl"], 0).group("Touch").desc("What pushing into a held pad does. Open bars pulls out the high drawbars of that note only. Rotor speeds the speaker up. Swell is a volume pedal under each finger. Growl drives the amp.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. Negative turns it around. In Swell it is also the part of the level that waits for the finger: 75 % leaves a quarter for keyboards without pressure, 100 % nothing.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Open bars", "Rotor", "Growl"], 1).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.6).group("Touch").desc("How strongly the finger's position acts.");
    RAMP = P::log("ramp", "Ramp", 0.1, 5.0, 1.0).group("Speaker").desc("How long speed changes take. 1 is as measured on a real cabinet, lower is snappier.");
    SPREAD = P::lin("spread", "Mic spread", 0.0, 180.0, 115.0).unit(Unit::Degrees).group("Speaker").desc("Angle between the two microphones. 0 is mono.");
    BALANCE = P::bipolar("balance", "Horn or drum", 0.0).group("Speaker").desc("Left leans to the drum, warm and slow. Right leans to the horn, bright and swirling.");
    TOP = P::hz("horn_top", "Horn top", 2500.0, 14000.0, 7500.0).group("Speaker").desc("Upper limit of the speaker. Lower is darker and rounder.");
    CABINET = P::pct("cabinet", "Cabinet", 1.0).group("Speaker").desc("Blend from the bare amp to the rotating speaker. At 0 % the organ is dry and mono, for use with another speaker effect.");
    BAR1 = bar("bar_16", "16 foot", 8.0);
    BAR2 = bar("bar_5_1_3", "5 1/3 foot", 7.0);
    BAR3 = bar("bar_8", "8 foot", 8.0);
    BAR4 = bar("bar_4", "4 foot", 3.0);
    BAR5 = bar("bar_2_2_3", "2 2/3 foot", 1.0);
    BAR6 = bar("bar_2", "2 foot", 0.0);
    BAR7 = bar("bar_1_3_5", "1 3/5 foot", 0.0);
    BAR8 = bar("bar_1_1_3", "1 1/3 foot", 0.0);
    BAR9 = bar("bar_1", "1 foot", 2.0);
}

/// Horn and drum in turns per minute, slow and fast.
const SPEEDS: [[f32; 2]; 3] = [[0.0, 0.0], [48.0, 40.0], [405.0, 342.0]];

struct Drawbar {
    hands: Hands<KEYS>,
    wheels: Generator,
    scanner: Scanner,
    amp: Amp,
    rotors: Rotors,
    dry: DelayLine,
    first: bool,
    /// Samples since the last sound went into the amp.
    quiet: f32,
}

impl Processor for Drawbar {
    fn prepare(&mut self, sr: f32) {
        self.hands.prepare(sr);
        self.wheels.prepare(sr);
        self.scanner.prepare(sr);
        self.amp.prepare(sr);
        self.rotors.prepare(sr);
        self.dry.prepare(sr, 6.0);
        self.reset();
    }
    fn reset(&mut self) {
        self.hands.reset();
        // The wheels own no memory, so starting afresh allocates nothing.
        let sr = self.wheels.sample_rate();
        self.wheels.prepare(sr);
        self.scanner.reset();
        self.amp.reset();
        self.rotors.reset();
        self.dry.reset();
        self.first = true;
        self.quiet = 1e9;
    }
    fn tail(&self) -> f32 {
        4.5
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let first = std::mem::take(&mut self.first);
        let sound = Sound {
            bars: std::array::from_fn(|i| c.get(BAR1 + i)),
            tilt: c.get(BRILLIANCE),
            percussion: c.get(PERC),
            perc_bar: 3 + c.choice(PERC_TONE),
            perc_ms: c.get(PERC_MS),
            click: c.get(CLICK),
            leak: c.get(LEAK),
            velocity: c.get(VELOCITY),
            release: c.get(RELEASE),
            press_to: c.choice(PRESS_TO),
            press: c.get(PRESS),
            slide_to: c.choice(SLIDE_TO),
            slide: c.get(SLIDE),
        };
        self.wheels.begin(sound, c.n);
        self.hands.run(c, 0, 0.0, &mut self.wheels);
        self.wheels.finish(l);

        // What the hardest finger does to the parts all notes share.
        let (press, slide) = (self.wheels.press * sound.press, self.wheels.slide * sound.slide);
        let hurry = if sound.press_to == 1 { press * 2.0 } else { 0.0 } + if sound.slide_to == 1 { slide * 1.7 } else { 0.0 } + self.hands.touch.wheel;
        let growl = if sound.press_to == 3 { press * 24.0 } else { 0.0 } + if sound.slide_to == 2 { slide * 24.0 } else { 0.0 };

        // With nothing left in the amp and the box, only the rotors turn on.
        let rest = l.iter().all(|v| v.abs() < 1e-6);
        self.quiet = if rest { self.quiet + c.n as f32 } else { 0.0 };
        let asleep = self.quiet > 0.5 * c.sr;

        if first || c.any_changed(&[DISTANCE, SPREAD, BALANCE]) {
            let s = Setup { distance: c.get(DISTANCE), spread: c.get(SPREAD).to_radians(), doppler: 1.0, tremolo: 1.0, reflect: 0.5, balance: c.get(BALANCE) };
            self.rotors.set(s, first);
        }
        if first || c.changed(TOP) {
            self.rotors.set_tone(800.0, c.get(TOP));
        }
        let (at, fast) = (SPEEDS[c.choice(ROTOR).min(2)], SPEEDS[2]);
        // Turned around, pressure slows a fast rotor down.
        let to = if hurry >= 0.0 { fast } else { SPEEDS[1] };
        let h = hurry.abs().min(1.0);
        let want = [at[0] + (to[0] - at[0]) * h, at[1] + (to[1] - at[1]) * h];
        self.rotors.turn(want, [357.0, 302.0], c.get(RAMP), c.n, first);

        if asleep {
            self.rotors.idle(c.n);
            l.fill(0.0);
            r.fill(0.0);
        } else {
            l.iter_mut().for_each(|v| *v *= 0.115);
            self.scanner.process(l, c.choice(VIBRATO_));
            self.amp.process(l, (c.get(DRIVE) + growl).clamp(0.0, 36.0));
            let mut heard = [[0.0; CHUNK]; 2];
            if c.get(CABINET) > 1e-4 || c.changed(CABINET) {
                self.rotors.process(l, &mut heard);
            } else {
                self.rotors.idle(c.n);
            }
            let (mut level, mut mix) = (c.ramp_db(LEVEL), c.ramp(CABINET));
            let lat = self.rotors.latency();
            for (i, (l, r)) in l.iter_mut().zip(r).enumerate() {
                let (g, m) = (1.1 * level.tick(), mix.tick());
                self.dry.push(*l);
                let d = self.dry.read(lat) * (1.0 - m);
                (*l, *r) = ((d + m * heard[0][i]) * g, (d + m * heard[1][i]) * g);
            }
        }

        for k in 0..2 {
            c.viz.set(k, self.rotors.rpm(k));
            c.viz.set(2 + k, self.rotors.angle(k));
        }
        let v = self.hands.newest;
        let on = self.hands.is_active(v);
        c.viz.set(4, self.hands.sounding() as f32);
        c.viz.set(5, self.wheels.percussion_level());
        let open = if on { self.hands.hand[v].press * sound.press * (sound.press_to == 0) as u8 as f32 + self.hands.hand[v].slide * sound.slide * (sound.slide_to == 0) as u8 as f32 } else { 0.0 };
        c.viz.set(6, open);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "drawbar",
        name: "Drawbar",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Tonewheel organ with rotating speaker",
        guide: "Use Drawbar for jazz, gospel, soul, rock and reggae organ, and for warm pads. Choose the tone with the nine drawbars in the picture (888000000 is the jazz classic, 888888888 is everything, 800000888 whistles) or sweep all of them with Brilliance. Percussion speaks only on notes played after all keys are up. The main performance gesture is Rotor: Slow for verses, Fast for held chords, and the mod wheel or a finger can speed it up. Drive around 11 dB growls on chords; 24 screams. Velocity is low by default because organs ignore touch; pressure opens the high drawbars of one note. For pads set Release to 600 ms or more and Key click to 0. The horn_speed meter shows whether the rotor has arrived.",
        params: PARAMS,
        presets: &[
            Preset { name: "Smoky club", desc: "Jazz trio organ with a short third-harmonic ping", values: &[("bar_4", 0.0), ("bar_2_2_3", 0.0), ("bar_1", 0.0), ("bar_5_1_3", 8.0), ("percussion", 0.75), ("perc_decay", 300.0), ("drive", 8.0), ("click", 0.45)] },
            Preset { name: "Sunday shout", desc: "Full gospel organ with a fast rotor, for endings", values: &[("rotor", 2.0), ("bar_5_1_3", 8.0), ("bar_4", 8.0), ("bar_2_2_3", 7.0), ("bar_2", 7.0), ("bar_1_3_5", 6.0), ("bar_1_1_3", 6.0), ("bar_1", 8.0), ("percussion", 0.0), ("drive", 14.0), ("level", -11.0), ("slide", -0.6)] },
            Preset { name: "Broken valve", desc: "Overdriven rock organ; press harder for more growl", values: &[("rotor", 2.0), ("bar_5_1_3", 8.0), ("bar_4", 5.0), ("bar_2_2_3", 3.0), ("bar_1", 0.0), ("drive", 22.0), ("press_to", 3.0), ("press", 0.6), ("vibrato", 0.0), ("mic_distance", 0.5), ("percussion", 0.3), ("leakage", 0.6), ("slide", -0.6)] },
            Preset { name: "Slow whistle", desc: "Outer drawbars only, hollow and airy, for ballads", values: &[("bar_5_1_3", 0.0), ("bar_8", 5.0), ("bar_4", 0.0), ("bar_2_2_3", 0.0), ("bar_1_1_3", 5.0), ("bar_1", 7.0), ("percussion", 0.0), ("drive", 5.0), ("click", 0.15), ("mic_distance", 1.2)] },
            Preset { name: "Offbeat bubble", desc: "Short, dark and dry for reggae skanks", values: &[("rotor", 0.0), ("brilliance", -0.2), ("bar_16", 5.0), ("bar_4", 4.0), ("percussion", 0.8), ("perc_tone", 0.0), ("perc_decay", 160.0), ("vibrato", 0.0), ("horn_top", 4000.0), ("spread", 60.0), ("click", 0.5)] },
            Preset { name: "Finger on the rotor", desc: "Lean on a held chord and the speaker spins up; let go and it settles", values: &[("press_to", 1.0), ("press", 1.0), ("bar_4", 6.0), ("bar_2_2_3", 4.0), ("bar_1", 5.0), ("drive", 12.0), ("percussion", 0.2)] },
            Preset { name: "Chapel pad", desc: "Soft flutes that swell in under the finger and fade slowly", values: &[("press_to", 2.0), ("press", 0.75), ("level", -5.0), ("release", 1600.0), ("bar_16", 6.0), ("bar_5_1_3", 0.0), ("bar_8", 8.0), ("bar_4", 6.0), ("bar_2_2_3", 0.0), ("bar_2", 4.0), ("bar_1", 3.0), ("click", 0.0), ("percussion", 0.0), ("drive", 2.0), ("leakage", 0.1), ("mic_distance", 1.8), ("velocity", 0.2)] },
            Preset { name: "House stab", desc: "Bright, percussive and clicky, for short chords on the beat", values: &[("rotor", 0.0), ("bar_16", 8.0), ("bar_5_1_3", 0.0), ("bar_8", 7.0), ("bar_4", 7.0), ("bar_2_2_3", 5.0), ("bar_1", 0.0), ("percussion", 1.0), ("perc_decay", 220.0), ("click", 0.7), ("vibrato", 0.0), ("cabinet", 0.3), ("drive", 15.0), ("horn_top", 11000.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "horn_speed", unit: "rpm", desc: "Speed of the horn right now." },
            MeterSpec { slot: 1, id: "drum_speed", unit: "rpm", desc: "Speed of the drum right now. It lags behind the horn after a change." },
            MeterSpec { slot: 4, id: "keys", unit: "", desc: "Keys sounding, 24 at most." },
            MeterSpec { slot: 5, id: "percussion", unit: "", desc: "Percussion ringing right now, 0 to 1." },
        ],
        sidechain: false,
        new: || Box::new(Drawbar { hands: Hands::new(), wheels: Generator::new(), scanner: Scanner::new(), amp: Amp::new(), rotors: Rotors::new(), dry: DelayLine::new(), first: true, quiet: 1e9 }),
    },
    hero: picture::hero,
    hero_params: &[BAR1..BAR9 + 1],
};
