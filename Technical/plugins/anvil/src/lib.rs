//! Anvil: strike, scrape or bow an object that glides from a string to a bell.

mod body;
mod picture;
mod poly;
mod string;
mod voice;

use body::{MODES, NAMES, log_ratios, weight};
use ct_core::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::guard::ChunkGuard;
use ct_dsp::reverb::Plate;
use ct_dsp::util::DcBlock;
use ct_ui::Plugin;
use poly::{Do, Poly};
use voice::{Common, Play, Voice};

params! {
    SHAPE = P::lin("shape", "Shape", 0.0, 1.0, 0.25).unit(Unit::Percent).desc("What you are hitting, without steps between: string at 0 %, wooden bar at 25 %, drum skin at 50 %, metal plate at 75 %, bell at 100 %. The played note stays in tune throughout.");
    HARDNESS = P::lin("hardness", "Hardness", 0.0, 1.0, 0.5).unit(Unit::Percent).desc("From a soft felt mallet to a steel hammer. Hard mallets touch briefly and bring out the high partials. Playing harder adds to it.");
    BRIGHT = P::lin("bright", "Brightness", 0.0, 1.0, 0.45).unit(Unit::Percent).desc("How long the high partials last compared with the low ones. Low is wood and damped skin, high is glass and steel.");
    DECAY = P::ms("decay", "Decay", 50.0, 30_000.0, 2600.0).desc("Time for the lowest partial of C2 (key 48) to fall by 60 dB while the key is held. Higher keys ring shorter, lower keys longer.");
    POSITION = P::lin("position", "Position", 0.0, 0.5, 0.18).unit(Unit::Percent).desc("Where it is struck, from the edge (0 %) to the middle (50 %). The edge is thin and bright, the middle hollow and round.");
    SCRAPE = P::lin("scrape", "Scrape", 0.0, 1.0, 0.0).unit(Unit::Percent).desc("Rubs the object with noise for as long as the key is held. Breath, sand and wind through a pipe.");
    BOW = P::lin("bow", "Bow", 0.0, 1.0, 0.0).unit(Unit::Percent).desc("Draws a bow across it for as long as the key is held, for singing, endless notes. From about half of String on, the bow is on the string. Pressure adds to this when Press to is Bow.");
    STRING = P::lin("string", "String", 0.0, 1.0, 0.18).unit(Unit::Percent).desc("Stretches a string over the object, tuned to the note. The string is heard and shakes the body. High gives piano, dulcimer and harp-like tones.");
    STRIKE = P::db("strike", "Strike", -40.0, 6.0, 0.0).group("Exciter").desc("Level of the mallet blow. At the minimum only Scrape and Bow remain.");
    GRIT = P::lin("grit", "Grit", 0.0, 1.0, 0.15).unit(Unit::Percent).group("Exciter").desc("Roughens the blow with noise, as if the mallet were a stick, a brush or a chain.");
    RISE = P::ms("rise", "Rise", 2.0, 4000.0, 60.0).group("Exciter").desc("How long Scrape and Bow take to come in after the key goes down.");
    STRETCH = P::lin("stretch", "Stretch", -1.0, 1.0, 0.0).unit(Unit::Percent).group("Object").desc("Moves the upper partials apart or together while the note stays put. Small amounts turn wood into glass, large ones are clangorous.");
    RELEASE = P::ms("release", "Release", 30.0, 30_000.0, 900.0).group("Object").desc("Ring after the key is let go, to 60 dB down. Never longer than Decay. Hold the sustain pedal to let everything ring.");
    WIDTH = P::lin("width", "Width", 0.0, 1.0, 0.6).unit(Unit::Percent).group("Object").desc("Spreads the partials between left and right. The lowest stays in the middle.");
    TUNE = P::lin("tune", "Tune", -24.0, 24.0, 0.0).unit(Unit::Semi).group("Object").desc("Moves the whole keyboard up or down.");
    BOX = P::lin("box", "Box", 0.0, 1.0, 0.35).unit(Unit::Percent).group("Body").desc("A resonating box under the object. Adds warmth and a sense of size.");
    BOX_HZ = P::hz("box_tone", "Box tone", 50.0, 500.0, 135.0).group("Body").desc("Lowest resonance of the box. Low is a cello, high is a cigar box.");
    ROOM = P::lin("room", "Room", 0.0, 1.0, 0.22).unit(Unit::Percent).group("Body").desc("Amount of the room around it.");
    ROOM_S = P::skew("room_time", "Room time", 0.2, 12.0, 2.0, 1.8).unit(Unit::Sec).group("Body").desc("How long the room rings.");
    VELOCITY = P::lin("velocity", "Velocity", 0.0, 1.0, 0.75).unit(Unit::Percent).group("Output").desc("How much playing softer lowers the level and softens the mallet. At 0 % every hit is full.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Output").desc("Output level. Turn it down for thick chords.");
    PRESS_TO = P::choice("press_to", "Press to", &["Bow", "Brighten", "Bend", "Damp", "Swell"], 0).group("Touch").desc("What pushing harder on a held pad does. Bow keeps the struck note singing. Swell mutes the strike and bows softly until you press.");
    PRESS = P::lin("press", "Press depth", -1.0, 1.0, 0.6).unit(Unit::Percent).group("Touch").desc("How strongly pressure acts. Bend reaches an octave at 100 %. Negative values turn Bend and Brighten around. With Swell a note without pressure is silent at 100 % and 14 dB down at 80 %.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Position", "Shape", "Brightness", "Decay"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::lin("slide", "Slide depth", -1.0, 1.0, 0.4).unit(Unit::Percent).group("Touch").desc("How strongly the finger's position acts.");
}

const VOICES: usize = 8;
const CAVITY: [(f32, f32, f32); 6] = [(1.0, 5.0, 0.9), (1.93, 7.0, 0.7), (2.71, 6.0, 0.6), (4.1, 8.0, 0.5), (5.9, 7.0, 0.42), (8.7, 6.0, 0.35)];

struct Anvil {
    sr: f32,
    poly: Poly<VOICES>,
    voices: Vec<Voice>,
    body: [Svf; 6],
    /// A bow and a rubbing hand push to one side.
    dc: [DcBlock; 2],
    room: Plate,
    guard: ChunkGuard,
    /// Samples since the room last had something to do.
    still: f32,
    shown: usize,
    since_drawn: usize,
}

impl Anvil {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            poly: Poly::new(),
            voices: (0..VOICES).map(|v| Voice::new(0xA417 + v as u64)).collect(),
            body: std::array::from_fn(|_| Svf::new()),
            dc: std::array::from_fn(|_| DcBlock::new()),
            room: Plate::new(),
            guard: ChunkGuard::new(),
            still: 0.0,
            shown: 0,
            since_drawn: 0,
        }
    }
}

fn play(c: &Ctx, f: &Finger) -> Play {
    let (press, slide) = (f.pressure * c.get(PRESS), f.slide * c.get(SLIDE));
    let push = |k: usize| if c.choice(PRESS_TO) == k { press } else { 0.0 };
    let move_ = |k: usize| if c.choice(SLIDE_TO) == k { slide } else { 0.0 };
    let swell = c.choice(PRESS_TO) == 4;
    Play {
        bend: f.bend + 12.0 * push(2),
        // Swell at 80 % leaves a note without pressure about 14 dB down; at 100 % it waits in silence.
        bow: 1.3 * push(0).abs() + if swell { 1.15 * (1.0 - c.get(PRESS).abs() + push(4).abs()) } else { 0.0 },
        scrape: 0.5 * push(4).abs(),
        damp: push(3).abs(),
        glare: 4.0 * push(1).max(-0.2),
        position: 0.5 * move_(0),
        shape: move_(1),
        bright: move_(2) + 0.5 * push(1),
        decay: move_(3),
        swell,
    }
}

impl Processor for Anvil {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        body::prepare();
        self.poly.prepare(sr);
        self.voices.iter_mut().for_each(|v| v.prepare(sr));
        self.body.iter_mut().for_each(|b| b.prepare(sr));
        self.dc.iter_mut().for_each(|d| d.prepare_with_cutoff(sr, 18.0));
        self.room.prepare(sr);
        self.reset();
    }
    fn reset(&mut self) {
        self.poly.reset();
        for (k, v) in self.voices.iter_mut().enumerate() {
            v.reseed(0xA417 + k as u64);
            v.clear();
        }
        self.body.iter_mut().for_each(|b| b.reset());
        self.dc.iter_mut().for_each(|d| d.reset());
        self.room.reset();
        self.guard = ChunkGuard::new();
        self.still = 1e9;
        self.since_drawn = 0;
    }
    fn tail(&self) -> f32 {
        10.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let common = Common {
            sr: self.sr,
            shape: c.get(SHAPE),
            stretch: c.get(STRETCH),
            hardness: c.get(HARDNESS),
            bright: c.get(BRIGHT),
            t60: c.get(DECAY) * 0.001,
            release: c.get(RELEASE) * 0.001,
            position: c.get(POSITION),
            scrape: c.get(SCRAPE),
            bow: c.get(BOW),
            string: c.get(STRING),
            strike: if c.get(STRIKE) <= -39.9 { 0.0 } else { 10f32.powf(c.get(STRIKE) / 20.0) },
            grit: c.get(GRIT),
            rise: c.get(RISE),
            width: c.get(WIDTH),
            velocity: c.get(VELOCITY),
            tune: c.get(TUNE),
            moved: c.any_changed(&[SHAPE, STRETCH, BRIGHT, DECAY, RELEASE, POSITION, WIDTH, TUNE, STRING]),
        };
        let (voices, shown) = (&mut self.voices, &mut self.shown);
        let ctx = &*c;
        self.poly.run(ctx, |v, finger, what| {
            let (p, voice) = (play(ctx, finger), &mut voices[v]);
            match what {
                Do::Start { key, vel, fresh } => {
                    voice.start(&common, &p, key, vel, fresh);
                    *shown = v;
                }
                Do::Release => voice.release(),
                Do::Render { from, to, gain } => return voice.render(&common, &p, &mut l[from..to], &mut r[from..to], gain),
            }
            true
        });

        if c.changed(BOX_HZ) {
            for (b, (ratio, q, _)) in self.body.iter_mut().zip(CAVITY) {
                b.set(SvfMode::Bandpass, (c.get(BOX_HZ) * ratio).min(0.45 * self.sr), q, 0.0);
            }
        }
        if c.changed(ROOM_S) {
            self.room.set(c.get(ROOM_S), 6.0, 9000.0, 5200.0, 0.4);
        }
        let (mut boxed, mut room, mut level) = (c.ramp(BOX), c.ramp(ROOM), c.ramp_db(LEVEL));
        let mut peak = 0.0f32;
        let awake = self.still < (c.get(ROOM_S) * 1.5 + 0.2) * self.sr || l.iter().any(|x| *x != 0.0);
        if awake {
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                let (mut a, mut b) = (self.dc[0].tick(*l) * 0.24, self.dc[1].tick(*r) * 0.24);
                let m = 0.5 * (a + b);
                peak = peak.max(m.abs());
                let (mut left, mut right) = (0.0, 0.0);
                for (k, f) in self.body.iter_mut().enumerate() {
                    let y = f.tick(m) * CAVITY[k].2;
                    left += y * if k % 2 == 0 { 1.0 } else { 0.6 };
                    right += y * if k % 2 == 0 { 0.6 } else { 1.0 };
                }
                let amount = boxed.tick() * 1.6;
                a = a * (1.0 - 0.2 * amount) + left * amount;
                b = b * (1.0 - 0.2 * amount) + right * amount;
                let (wl, wr) = self.room.tick(a, b);
                let wet = room.tick();
                let g = level.tick();
                *l = (a * (1.0 - 0.3 * wet) + wl * wet * 1.1) * g;
                *r = (b * (1.0 - 0.3 * wet) + wr * wet * 1.1) * g;
            }
            self.guard.run(l, r, self.sr);
            self.still = if peak > 1e-5 { 0.0 } else { self.still + c.n as f32 };
        }

        self.since_drawn += c.n;
        if self.since_drawn as f32 > 0.008 * self.sr {
            self.since_drawn = 0;
            let v = &self.voices[self.shown];
            for (i, a) in v.amplitudes().into_iter().enumerate() {
                c.viz.set_curve(0, i, a);
            }
            c.viz.set(0, v.hz);
            c.viz.set(1, 20.0 * v.loud.max(1e-6).log10());
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "anvil",
        name: "Anvil",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Strike, scrape and bow strings, bars, skins and bells",
        guide: "Use Anvil for mallets, bells, plucked and bowed strings, tuned percussion and metallic drones. Choose the object with Shape (0 % string, 25 % wooden bar, 50 % skin, 75 % plate, 100 % bell), then the mallet with Hardness, then Decay and Brightness for the material: short and dark is wood, long and bright is steel. String adds a tuned string over the body, good at 40 to 100 % for piano-like tones. Bow and Scrape sustain for as long as a key is held; with both at zero, pressure on a pad still bows the note. For pads set Strike to its minimum, Bow to 60 % and Rise to 500 ms. Watch for: Stretch far from zero sounds out of tune in chords; long Decay with eight voices gets dense, so lower Release first.",
        params: PARAMS,
        presets: &[
            Preset { name: "Rosewood", desc: "Warm marimba with a felt mallet; press to make it sing", values: &[("shape", 0.25), ("hardness", 0.34), ("bright", 0.3), ("decay", 1700.0), ("string", 0.1), ("box", 0.5)] },
            Preset { name: "Temple bell", desc: "Long bronze bell with a soft beater, for intros and drones", values: &[("shape", 1.0), ("hardness", 0.4), ("bright", 0.62), ("decay", 14000.0), ("release", 9000.0), ("string", 0.0), ("position", 0.12), ("level", -3.0), ("box", 0.15), ("room", 0.4), ("room_time", 4.0)] },
            Preset { name: "Hammered wire", desc: "Dulcimer and prepared piano: steel strings over a wooden box", values: &[("shape", 0.03), ("hardness", 0.74), ("bright", 0.72), ("decay", 5200.0), ("release", 500.0), ("string", 0.85), ("position", 0.13), ("level", -6.5), ("grit", 0.25), ("box", 0.55), ("box_tone", 170.0)] },
            Preset { name: "Glass harp", desc: "Bowed glass that swells slowly; pads and film cues", values: &[("shape", 0.31), ("strike", -40.0), ("bow", 0.55), ("rise", 420.0), ("bright", 0.8), ("decay", 7000.0), ("release", 2600.0), ("stretch", -0.15), ("string", 0.0), ("room", 0.42), ("room_time", 4.5), ("press_to", 1.0)] },
            Preset { name: "Played by pressure", desc: "A soft bow until you press the pad; pressure makes it sing", values: &[("press_to", 4.0), ("press", 0.8), ("shape", 0.06), ("string", 0.5), ("bright", 0.6), ("decay", 3500.0), ("release", 1200.0), ("room", 0.35), ("room_time", 3.0)] },
            Preset { name: "Frame drum", desc: "Tuned skin with a dry thump; pressure bends the pitch", values: &[("shape", 0.5), ("hardness", 0.45), ("bright", 0.22), ("decay", 620.0), ("position", 0.16), ("string", 0.0), ("grit", 0.45), ("box", 0.6), ("box_tone", 95.0), ("press_to", 2.0), ("press", 0.4)] },
            Preset { name: "Struck sheet", desc: "Hard metal plate for industrial hits and accents", values: &[("shape", 0.78), ("hardness", 0.92), ("bright", 0.85), ("decay", 6500.0), ("release", 2500.0), ("stretch", 0.2), ("level", -4.0), ("grit", 0.6), ("string", 0.0), ("width", 1.0), ("room", 0.35)] },
            Preset { name: "Breath in a pipe", desc: "Airy scraped tone, between flute and wind", values: &[("shape", 0.0), ("strike", -18.0), ("scrape", 0.75), ("rise", 160.0), ("hardness", 0.5), ("bright", 0.35), ("decay", 900.0), ("release", 350.0), ("string", 0.35), ("position", 0.3), ("room", 0.4), ("press_to", 1.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch", unit: "Hz", desc: "Pitch of the note struck last, including bends. 0 before the first note." },
            MeterSpec { slot: 1, id: "ring", unit: "dB", desc: "Level at which that note is still ringing, before the output stage. -120 is silence." },
        ],
        sidechain: false,
        new: || Box::new(Anvil::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
