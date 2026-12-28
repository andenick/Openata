//! Zither: plucked courses over strings that ring along, with a finger pressing behind the bridge.

mod guard;
mod picture;
mod poly;
mod string;
mod voice;

use ct_core::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::reverb::Plate;
use ct_dsp::util::{DcBlock, midi_to_hz};
use ct_ui::Plugin;
use guard::Guard;
use poly::{Do, Poly};
use string::{HALO, Loop, NAMES, halo_key};
use voice::{Common, Play, Voice};

params! {
    PICK = P::lin("pick", "Pick", 0.0, 1.0, 0.5).unit(Unit::Percent).desc("What plucks the string, from a soft fingertip to a hard plectrum. Playing harder adds to it.");
    PLACE = P::lin("place", "Pluck place", 0.0, 0.5, 0.14).unit(Unit::Percent).desc("Where the string is plucked: near the bridge (0 %) is nasal and thin, the middle (50 %) hollow and harp-like.");
    DECAY = P::ms("decay", "Decay", 100.0, 30_000.0, 5500.0).desc("Ring time of C2 (key 48) while the key is held, to 60 dB down. Higher strings ring shorter, lower ones longer.");
    TONE = P::lin("tone", "Tone", 0.0, 1.0, 0.62).unit(Unit::Percent).desc("Material of the strings. Low is gut and silk, whose highs die at once; high is steel, whose highs last.");
    SYMPATHY = P::lin("sympathy", "Sympathy", 0.0, 1.0, 0.45).unit(Unit::Percent).desc("Level of the fourteen strings that nobody plucks. They answer when a played note, or one of its overtones, matches their scale.");
    BUZZ = P::lin("buzz", "Buzz", 0.0, 1.0, 0.0).unit(Unit::Percent).desc("Lets the string slap against a flat, curved bridge, for the bright, nasal drone of a sitar or tanpura.");
    BOX = P::lin("box", "Box", 0.0, 1.0, 0.4).unit(Unit::Percent).desc("The wooden body under the strings: warmth and size.");
    ROOM = P::lin("room", "Room", 0.0, 1.0, 0.2).unit(Unit::Percent).desc("Amount of the room around the instrument.");
    COURSE = P::lin("course", "Course detune", 0.0, 30.0, 2.5).unit(Unit::Cents).group("Strings").desc("Every note has two strings. This is how far apart they are tuned: a little is alive, a lot is a honky dulcimer.");
    TWANG = P::lin("twang", "Twang", 0.0, 1.0, 0.12).unit(Unit::Semi).group("Strings").desc("How far a hard pluck starts above its note, because it stretches the string. It falls into tune within a tenth of a second.");
    RELEASE = P::ms("release", "Release", 30.0, 30_000.0, 1400.0).group("Strings").desc("Ring after the key is let go, to 60 dB down. Long lets chords pile up as on an open instrument.");
    TUNE = P::lin("tune", "Tune", -24.0, 24.0, 0.0).unit(Unit::Semi).group("Strings").desc("Moves the played strings up or down. The sympathetic ones stay in their scale.");
    ROOT = P::choice("root", "Root", &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"], 0).group("Sympathetic strings").desc("First note of the scale the sympathetic strings are tuned to. Set it to the key of the song.");
    SCALE = P::choice("scale", "Scale", &NAMES, 0).group("Sympathetic strings").desc("Scale of the sympathetic strings. Notes outside it sound drier, which makes the scale audible.");
    HALO_S = P::log("halo", "Ring", 0.3, 30.0, 6.0).unit(Unit::Sec).group("Sympathetic strings").desc("How long the sympathetic strings ring, to 60 dB down.");
    LOW = P::choice("low", "Lowest", &["C1", "C2", "C3"], 1).group("Sympathetic strings").desc("Octave in which the sympathetic strings begin.");
    WIDTH = P::lin("width", "Width", 0.0, 1.0, 0.8).unit(Unit::Percent).group("Output").desc("Spreads the sympathetic strings from left to right. The played ones stay near the middle.");
    VELOCITY = P::lin("velocity", "Velocity", 0.0, 1.0, 0.8).unit(Unit::Percent).group("Output").desc("How much playing softer lowers the level and softens the pick.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Output").desc("Output level. Turn it down for thick chords.");
    PRESS_TO = P::choice("press_to", "Press to", &["Bend", "Tremolo", "Shimmer", "Mute", "Swell"], 0).group("Touch").desc("What pushing harder on a held pad does. Bend presses the string behind its bridge and raises the note. Tremolo picks again and again. Shimmer feeds the sympathetic strings. Swell bows the string instead of plucking it, softly until you press.");
    PRESS = P::lin("press", "Press depth", -1.0, 1.0, 0.5).unit(Unit::Percent).group("Touch").desc("How strongly pressure acts. Bend reaches four semitones at 100 %, so 50 % is a whole tone. Negative bends down. With Swell a note without pressure is silent at 100 % and 14 dB down at 80 %.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Buzz", "Strum", "Mute", "Place"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE). Strum runs across the sympathetic strings like a hand over a harp. Place moves the next pluck, and thins or hollows a string that rings already.");
    SLIDE = P::lin("slide", "Slide depth", -1.0, 1.0, 0.4).unit(Unit::Percent).group("Touch").desc("How strongly the finger's position acts.");
}

const VOICES: usize = 8;
const SEED: u64 = 0x217;
/// Resonances of the box: Hz, Q, level.
const CAVITY: [(f32, f32, f32); 6] = [(104.0, 5.0, 0.8), (212.0, 7.0, 0.75), (318.0, 6.0, 0.55), (505.0, 7.0, 0.5), (870.0, 6.0, 0.42), (1540.0, 5.0, 0.4)];

struct Halo {
    string: Loop,
    /// How much of the bridge's motion enters.
    take: f32,
    pan: (f32, f32),
    loud: f32,
    /// Force of the finger that strums it, and samples since.
    strum: f32,
    age: f32,
}

struct Zither {
    sr: f32,
    poly: Poly<VOICES>,
    voices: Vec<Voice>,
    halo: Vec<Halo>,
    /// For each voice: strings the strumming finger has passed, and samples since the note began.
    strum: [(i32, f32); VOICES],
    body: [Svf; 6],
    room: Plate,
    dc: [DcBlock; 2],
    guard: Guard,
    still: f32,
    shown: usize,
    since_drawn: usize,
}

impl Zither {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            poly: Poly::new(),
            voices: (0..VOICES).map(|v| Voice::new(SEED + v as u64)).collect(),
            halo: (0..HALO).map(|_| Halo { string: Loop::new(), take: 0.0, pan: (1.0, 1.0), loud: 0.0, strum: 0.0, age: 0.0 }).collect(),
            strum: [(0, 0.0); VOICES],
            body: std::array::from_fn(|_| Svf::new()),
            room: Plate::new(),
            dc: std::array::from_fn(|_| DcBlock::new()),
            guard: Guard::new(),
            still: 1e9,
            shown: 0,
            since_drawn: 0,
        }
    }
    fn tune_halo(&mut self, c: &Ctx, jump: bool) {
        let t60 = c.get(HALO_S);
        for (i, h) in self.halo.iter_mut().enumerate() {
            let hz = midi_to_hz(halo_key(c.choice(SCALE), c.choice(ROOT), 24 + 12 * c.choice(LOW) as i32 + 12, i));
            let own = t60 * (hz / 130.81).powf(-0.25);
            h.string.tune(self.sr, hz, own, 0.22 + 0.6 * c.get(TONE), jump);
            // Scaled by its own loss, so that short and long strings answer a steady tone alike.
            h.take = 9.0 * (1.0 - (-6.908 / (hz * own)).exp());
            let pan = c.get(WIDTH) * (i as f32 / (HALO - 1) as f32 * 2.0 - 1.0);
            h.pan = ((1.0 - pan).sqrt(), (1.0 + pan).sqrt());
        }
    }
}

fn play(c: &Ctx, f: &Finger) -> Play {
    let (press, slide) = (f.pressure * c.get(PRESS), f.slide * c.get(SLIDE));
    let push = |k: usize| if c.choice(PRESS_TO) == k { press } else { 0.0 };
    let move_ = |k: usize| if c.choice(SLIDE_TO) == k { slide } else { 0.0 };
    // Resting weight on a pad must not detune the note, so the bend starts gently.
    let bend = push(0) * f.pressure.sqrt();
    Play {
        bend: f.bend + 4.0 * bend,
        tremolo: 1.4 * push(1).abs(),
        shimmer: 5.0 * push(2),
        mute: push(3).abs() + move_(2).abs(),
        bow: push(4).abs(),
        buzz: 1.6 * move_(0),
        place: 0.5 * move_(3),
        listen: c.choice(SLIDE_TO) == 3,
        // At 80 % a note without pressure is about 14 dB down; at 100 % it waits in silence.
        rest: if c.choice(PRESS_TO) == 4 { 1.0 - c.get(PRESS).abs() } else { -1.0 },
    }
}

impl Processor for Zither {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.poly.prepare(sr);
        self.voices.iter_mut().for_each(|v| v.prepare(sr));
        self.halo.iter_mut().for_each(|h| h.string.prepare(sr, 25.0));
        for (b, (hz, q, _)) in self.body.iter_mut().zip(CAVITY) {
            b.prepare(sr);
            b.set(SvfMode::Bandpass, hz, q, 0.0);
        }
        self.dc.iter_mut().for_each(|d| d.prepare_with_cutoff(sr, 18.0));
        self.room.prepare(sr);
        self.room.set(1.9, 10.0, 9000.0, 4800.0, 0.35);
        self.reset();
    }
    fn reset(&mut self) {
        self.poly.reset();
        for (k, v) in self.voices.iter_mut().enumerate() {
            v.reseed(SEED + k as u64);
            v.clear();
        }
        for h in &mut self.halo {
            h.string.clear();
            (h.loud, h.strum, h.age) = (0.0, 0.0, 0.0);
        }
        self.strum = [(0, 0.0); VOICES];
        self.body.iter_mut().for_each(|b| b.reset());
        self.room.reset();
        self.dc.iter_mut().for_each(|d| d.reset());
        self.guard = Guard::new();
        self.still = 1e9;
        self.since_drawn = 0;
    }
    fn tail(&self) -> f32 {
        15.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let common = Common {
            sr: self.sr,
            pick: c.get(PICK),
            place: c.get(PLACE),
            t60: c.get(DECAY) * 0.001,
            tone: 0.15 + 0.8 * c.get(TONE),
            buzz: c.get(BUZZ),
            course: c.get(COURSE),
            twang: c.get(TWANG),
            release: c.get(RELEASE) * 0.001,
            velocity: c.get(VELOCITY),
            tune: c.get(TUNE),
        };
        if c.any_changed(&[ROOT, SCALE, HALO_S, LOW, WIDTH, TONE]) {
            // A string that rings while it is retuned slides to its new note over this chunk.
            let silent = self.halo.iter().all(|h| h.loud < 1e-5);
            self.tune_halo(c, silent);
        }
        let n = c.n;
        let (mut dry, mut bridge) = ([0.0f32; CHUNK], [0.0f32; CHUNK]);
        let (voices, shown, strum, sr) = (&mut self.voices, &mut self.shown, &mut self.strum, self.sr);
        let halo = &mut self.halo;
        let ctx = &*c;
        let strumming = c.choice(SLIDE_TO) == 1;
        self.poly.run(ctx, |v, finger, what| {
            let (p, voice) = (play(ctx, finger), &mut voices[v]);
            let passed = finger.slide * ctx.get(SLIDE) * HALO as f32;
            match what {
                Do::Start { key, vel, fresh } => {
                    voice.start(&common, &p, key, vel, fresh);
                    strum[v] = (passed as i32, 0.0);
                    *shown = v;
                }
                Do::Release => voice.release(),
                Do::Cut => voice.cut(),
                Do::Render { from, to, gain } => {
                    let (seen, age) = &mut strum[v];
                    *age += (to - from) as f32 / sr;
                    // The first moments of a touch tell where the finger is, not where it goes. A
                    // string sounds when the finger is clearly past it, so that a tremble does not.
                    if *age < 0.06 {
                        *seen = passed.round() as i32;
                    } else if strumming && (passed - *seen as f32).abs() > 0.75 {
                        *seen += if passed > *seen as f32 { 1 } else { -1 };
                        let h = &mut halo[seen.unsigned_abs() as usize % HALO];
                        (h.strum, h.age) = (0.45 + 0.55 * finger.pressure, 0.0);
                    }
                    return voice.render(&common, &p, &mut dry[from..to], &mut bridge[from..to], gain);
                }
            }
            true
        });

        // The strings nobody plucks.
        let amount = c.get(SYMPATHY);
        let mut peak = dry[..n].iter().fold(0.0f32, |a, x| a.max(x.abs()));
        for h in halo.iter_mut() {
            if peak < 1e-5 && h.loud < 1e-5 && h.strum == 0.0 {
                continue;
            }
            let mut loud = 0.0f32;
            // A fingertip leaves the string after a moment; the echo from the near end follows.
            let (contact, near) = (0.0005 * sr, 0.17 * h.string.period());
            let (force, mut age) = (h.strum * 0.9 * (h.string.period() / contact).sqrt(), h.age);
            let bump = |t: f32| if t > 0.0 && t < contact { ct_dsp::util::sin_turns(0.5 * t / contact) } else { 0.0 };
            // A string that already swings widely takes less, so a bowed note does not end in halo alone.
            let (take, pan) = (h.take / (1.0 + (h.loud / 1.6).powi(4)), h.pan);
            h.string.run(n, |i, back| {
                let mut x = bridge[i] * take * amount;
                if force > 0.0 {
                    x += force * (bump(age) - bump(age - near));
                    age += 1.0;
                }
                let y = back + x;
                loud = loud.max(y.abs());
                let y = 0.35 * y;
                l[i] += y * pan.0;
                r[i] += y * pan.1;
                x
            });
            (h.age, h.strum) = (age, if age > contact + near { 0.0 } else { h.strum });
            h.loud = loud.max(h.loud * (1.0 - 25.0 * n as f32 / sr).max(0.0));
            peak = peak.max(loud);
        }

        self.still = if peak > 1e-5 { 0.0 } else { self.still + n as f32 };
        if self.still < 4.0 * sr {
            let (mut boxed, mut room, mut level) = (c.ramp(BOX), c.ramp(ROOM), c.ramp_db(LEVEL));
            for i in 0..n {
                let m = dry[i] + 0.35 * (l[i] + r[i]);
                let (mut left, mut right) = (0.0, 0.0);
                for (k, f) in self.body.iter_mut().enumerate() {
                    let y = f.tick(m) * CAVITY[k].2;
                    left += y * if k % 2 == 0 { 1.0 } else { 0.55 };
                    right += y * if k % 2 == 0 { 0.55 } else { 1.0 };
                }
                let amount = 1.5 * boxed.tick();
                // A string that is retuned while it swings is left with a constant pull to one side.
                let a = 0.08 * self.dc[0].tick((dry[i] + l[i]) * (1.0 - 0.25 * amount) + left * amount);
                let b = 0.08 * self.dc[1].tick((dry[i] + r[i]) * (1.0 - 0.25 * amount) + right * amount);
                let (wl, wr) = self.room.tick(a, b);
                let (wet, g) = (room.tick(), level.tick());
                l[i] = (a * (1.0 - 0.3 * wet) + wl * wet * 1.1) * g;
                r[i] = (b * (1.0 - 0.3 * wet) + wr * wet * 1.1) * g;
            }
            self.guard.run(&mut l[..n], &mut r[..n], sr);
        }

        self.since_drawn += n;
        if self.since_drawn as f32 > 0.008 * sr {
            self.since_drawn = 0;
            for (i, h) in self.halo.iter().enumerate() {
                c.viz.set_curve(0, i, h.loud);
            }
            for (i, v) in self.voices.iter().enumerate() {
                c.viz.set_curve(1, i, v.loud);
                c.viz.set_curve(2, i, v.hz);
                c.viz.set_curve(3, i, v.bent);
            }
            let v = &self.voices[self.shown];
            c.viz.set(0, v.hz);
            c.viz.set(1, v.bent);
            let ring = self.halo.iter().map(|h| h.loud * h.loud).sum::<f32>().sqrt();
            c.viz.set(2, 20.0 * ring.max(1e-6).log10());
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "zither",
        name: "Zither",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Plucked strings over a scale of strings that ring along",
        guide: "Use Zither for koto, dulcimer, harp, sitar and guitar-like parts, and for plucked chords with a halo. First set Root and Scale to the key of the song: fourteen sympathetic strings then answer the notes that fit, and Sympathy sets how much. Pick and Pluck place shape the attack, Tone and Decay the strings (low and short is silk, high and long is steel). Buzz adds the sitar bridge. On a pad, pressing raises the pitch as a hand behind the bridge does; at 50 % depth a full press is a whole tone. Watch for: long Release with fast chords gets dense; if light pressure bends notes you want straight, lower Press depth.",
        params: PARAMS,
        presets: &[
            Preset { name: "Silk koto", desc: "Rounded, short-lived plucks over a pentatonic halo; press to bend", values: &[("pick", 0.42), ("place", 0.11), ("decay", 3600.0), ("tone", 0.42), ("sympathy", 0.4), ("scale", 6.0), ("root", 2.0), ("course", 0.0), ("twang", 0.25), ("box", 0.5), ("press", 0.6)] },
            Preset { name: "Steel dulcimer", desc: "Bright double courses that ring into each other", values: &[("pick", 0.72), ("place", 0.13), ("decay", 9000.0), ("release", 6000.0), ("tone", 0.85), ("course", 6.0), ("sympathy", 0.5), ("room", 0.3), ("level", -2.0)] },
            Preset { name: "Morning drone", desc: "Sitar-like buzz with long sympathetic strings in Phrygian", values: &[("pick", 0.7), ("place", 0.08), ("decay", 9000.0), ("release", 4000.0), ("tone", 0.75), ("buzz", 0.7), ("sympathy", 0.75), ("scale", 7.0), ("halo", 14.0), ("low", 1.0), ("twang", 0.3), ("press", 0.8), ("level", -4.0)] },
            Preset { name: "Open harp", desc: "Soft fingers in the middle of long strings, wide and calm", values: &[("pick", 0.22), ("place", 0.36), ("decay", 8000.0), ("release", 7000.0), ("tone", 0.58), ("course", 0.0), ("twang", 0.0), ("sympathy", 0.35), ("room", 0.45), ("box", 0.55)] },
            Preset { name: "Dry lute", desc: "Close, quick plucks without halo, for riffs", values: &[("pick", 0.6), ("place", 0.17), ("decay", 1500.0), ("release", 160.0), ("tone", 0.45), ("sympathy", 0.0), ("room", 0.06), ("box", 0.65), ("course", 1.0)] },
            Preset { name: "Played by pressure", desc: "No pluck but a soft bow: press, and the string and its halo swell", values: &[("press_to", 4.0), ("press", 0.8), ("decay", 6000.0), ("release", 2500.0), ("tone", 0.55), ("sympathy", 0.7), ("halo", 12.0), ("room", 0.45)] },
            Preset { name: "Mandolin storm", desc: "Press for fast tremolo picking, louder and quicker with weight", values: &[("press_to", 1.0), ("press", 0.8), ("pick", 0.78), ("place", 0.1), ("decay", 1800.0), ("release", 300.0), ("tone", 0.7), ("course", 7.0), ("sympathy", 0.2), ("tune", 12.0)] },
            Preset { name: "Halo only", desc: "The note itself is short; what rings is the scale behind it", values: &[("pick", 0.55), ("decay", 350.0), ("release", 200.0), ("sympathy", 1.0), ("halo", 20.0), ("scale", 4.0), ("tone", 0.7), ("room", 0.5), ("press_to", 2.0), ("press", 1.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch", unit: "Hz", desc: "Pitch of the latest note, including bends." },
            MeterSpec { slot: 1, id: "bend", unit: "st", desc: "How far the latest note is bent by pressure and by the controller, in semitones." },
            MeterSpec { slot: 2, id: "halo", unit: "dB", desc: "Level of all sympathetic strings together, before the output stage. -120 is silence." },
        ],
        sidechain: false,
        new: || Box::new(Zither::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
