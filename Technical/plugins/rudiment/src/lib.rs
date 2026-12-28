//! Rudiment: a synthesised drum kit of eight voices for sixteen pads.

mod bronze;
mod drum;
mod picture;
pub mod recipe;

use ct_core::*;
use ct_dsp::filter::TiltEq;
use ct_dsp::osc::{Osc, Wave};
use ct_dsp::reverb::{Decay, Diffuser, EarlyReflections, Fdn8, Room};
use ct_dsp::shape::{Adaa1, OversamplePhase, Oversampler, Tanh};
use ct_dsp::util::{DcBlock, PanLaw, Rng};
use ct_ui::Plugin;
use drum::Slot;
use recipe::*;

const fn level(id: &'static str, name: &'static str) -> P {
    P::db(id, name, -36.0, 12.0, 0.0).desc("Level of this drum against the others.")
}
const fn tuning(id: &'static str, name: &'static str) -> P {
    P::lin(id, name, -24.0, 24.0, 0.0).unit(Unit::Semi).desc("Pitch of this drum, on top of Tune. Drag its handle in the picture up or down.")
}
const fn length(id: &'static str, name: &'static str) -> P {
    P::skew(id, name, 0.2, 4.0, 1.0, 1.0).unit(Unit::Percent).desc("How long this drum rings, on top of Length. Drag its handle in the picture left or right.")
}

params! {
    TUNE = P::lin("tune", "Tune", -12.0, 12.0, 0.0).unit(Unit::Semi).desc("Moves the whole kit up or down in pitch.");
    LENGTH = P::skew("length", "Length", 0.25, 3.0, 1.0, 1.0).unit(Unit::Percent).desc("How long all drums ring. Short is tight and dry, long is loose and heavy.");
    MATERIAL = P::pct("material", "Material", 0.3).desc("What the drums are made of: from pure round tones, through skin with its overtones, to struck metal.");
    SNAP = P::pct("snap", "Snap", 0.5).desc("The sharp first moment of every hit: beater, stick and crack. Hard hits have more of it.");
    TONE = P::bipolar("tone", "Tone", 0.0).desc("Tilts the kit from dark to bright without changing its loudness much.");
    DRIVE = P::db("drive", "Drive", 0.0, 30.0, 6.0).desc("Pushes the whole kit, room included, into a soft clipper. Glues at first, then crunches. Level stays about the same.");
    ROOM = P::pct("room", "Room", 0.16).desc("A small wooden room around the kit. Drive after it brings the room up between hits.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -5.0).desc("Output level of the whole kit.");
    KICK_TUNE = tuning("kick_tune", "Kick tune");
    KICK_LENGTH = length("kick_length", "Kick length");
    RIM_TUNE = tuning("rim_tune", "Rim tune");
    RIM_LENGTH = length("rim_length", "Rim length");
    SNARE_TUNE = tuning("snare_tune", "Snare tune");
    SNARE_LENGTH = length("snare_length", "Snare length");
    CLAP_TUNE = tuning("clap_tune", "Clap tune");
    CLAP_LENGTH = length("clap_length", "Clap length");
    TOM_TUNE = tuning("tom_tune", "Tom tune");
    TOM_LENGTH = length("tom_length", "Tom length");
    CLOSED_TUNE = tuning("closed_tune", "Closed tune");
    CLOSED_LENGTH = length("closed_length", "Closed length");
    OPEN_TUNE = tuning("open_tune", "Open tune");
    OPEN_LENGTH = length("open_length", "Open length");
    CYMBAL_TUNE = tuning("cymbal_tune", "Cymbal tune");
    CYMBAL_LENGTH = length("cymbal_length", "Cymbal length");
    PUNCH = P::pct("punch", "Punch", 0.5).group("Kick").desc("How far the kick's pitch falls at the start. More knocks harder, none is a pure boom.");
    KICK_LEVEL = level("kick_level", "Kick level").group("Kick");
    WIRES = P::pct("wires", "Wires", 0.55).group("Snare").desc("Amount and length of the rattling wires. At zero the snare is a small tom.");
    SNARE_LEVEL = level("snare_level", "Snare level").group("Snare");
    WOOD = P::pct("wood", "Wood", 0.3).group("Rim").desc("From a thin metallic crack to a round wooden knock.");
    RIM_LEVEL = level("rim_level", "Rim level").group("Rim");
    HANDS = P::pct("hands", "Hands", 0.4).group("Clap").desc("How far apart the clapping hands are in time. Tight is one snap, wide is a loose crowd.");
    CLAP_LEVEL = level("clap_level", "Clap level").group("Clap");
    DROP = P::pct("drop", "Drop", 0.4).group("Toms").desc("How far the toms' pitch falls after the hit.");
    TOM_LEVEL = level("tom_level", "Tom level").group("Toms");
    HAT_METAL = P::pct("metal", "Metal", 0.6).group("Hats").desc("Hats from soft noise to clanging metal, cymbals from breathy to full bronze.");
    CLOSED_LEVEL = level("closed_level", "Closed level").group("Hats");
    OPEN_LEVEL = level("open_level", "Open level").group("Hats");
    PING = P::pct("ping", "Ping", 0.4).group("Cymbals").desc("The stick on the cymbal: how much clear tone stands out of the wash. Strongest on the ride.");
    CYMBAL_LEVEL = level("cymbal_level", "Cymbal level").group("Cymbals");
    HUMAN = P::pct("human", "Human", 0.3).group("Kit").desc("Small differences from hit to hit in pitch, length, colour and level, as a drummer's sticks would make.");
    VELOCITY = P::pct("velocity", "Velocity", 0.75).group("Kit").desc("How much softer hits lower the level. Tone and attack always follow how hard you play.");
    WIDTH = P::pct("width", "Width", 0.6).group("Kit").desc("Spreads rim, toms, hats and cymbals across the stereo field. Kick and snare stay in the middle.");
    CHOKE = P::choice("choke", "Choke", &["Off", "Hats", "Hats, cymbals"], 1).group("Kit").desc("Which drums cut each other off. Hats: closed and pedal hat stop the open one. Cymbals: a new one stops the last.");
    PRESS_TO = P::choice("press_to", "Press to", &["Roll", "Pitch", "Damp"], 0).group("Touch").desc("What pushing harder on a held pad does. Roll repeats that drum in time with the song, louder the harder you press.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts. Negative values turn Pitch down instead of up.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Place", "Length", "Pitch"], 0).group("Touch").desc("What the finger's position does, on controllers that send it (MPE). Place moves from the middle of the drum to its edge, and opens the closed hat.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
    ROLL = P::choice("roll", "Roll speed", &["1/8", "1/8 triplet", "1/16", "1/16 triplet", "1/32"], 2).group("Touch").desc("How fast a pressed pad repeats when Press to is Roll.");
}

/// kick, rim, snare, clap, three toms, closed, open, two cymbals.
const SLOTS: usize = 11;
const HOME: [(usize, usize); 8] = [(0, 1), (1, 1), (2, 1), (3, 1), (4, 3), (7, 1), (8, 1), (9, 2)];
/// Ratios of the hat's square waves (see `recipe`).
const CLUSTER: [f32; 6] = [1.0, 1.304, 1.466, 1.787, 1.932, 2.536];
/// Gains of the room's first reflections and of its tail.
const EARLY: f32 = 0.8;
const LATE: f32 = 0.45;
const PAN: [f32; 8] = [0.0, -0.45, 0.0, 0.2, 0.0, 0.5, 0.5, -0.6];

struct Rudiment {
    sr: f32,
    slots: [Slot; SLOTS],
    touch: Touch,
    pedal: bool,
    rng: Rng,
    cluster: [Osc; 6],
    /// Tuning the cluster has now, in semitones.
    semis: f32,
    early: EarlyReflections,
    smear: Diffuser,
    late: Fdn8,
    /// Samples of silence sent to the room; it sleeps after its tail.
    quiet: u32,
    /// Samples since the clipper and its filters had anything to do.
    idle: u32,
    /// Every kick starts with a push the same way, and the clipper bends that into an offset.
    rest: [DcBlock; 2],
    tilt: [TiltEq; 2],
    os: [Oversampler; 2],
    clip: [Adaa1<Tanh>; 2],
}

impl Rudiment {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            slots: std::array::from_fn(|i| Slot::new(i as u64)),
            touch: Touch::default(),
            pedal: false,
            rng: Rng::new(0x7275_6469),
            cluster: std::array::from_fn(|_| Osc::new(Wave::Square)),
            semis: 0.0,
            early: EarlyReflections::new(),
            smear: Diffuser::new(),
            late: Fdn8::new(),
            quiet: u32::MAX,
            idle: 0,
            rest: [DcBlock::new(), DcBlock::new()],
            tilt: [TiltEq::new(), TiltEq::new()],
            os: [Oversampler::new(), Oversampler::new()],
            clip: [Adaa1::new(Tanh), Adaa1::new(Tanh)],
        }
    }
    fn strike(&mut self, c: &Ctx, key: u8, vel: f32) -> usize {
        let p = pad(key);
        let (first, count) = HOME[p.drum];
        let count = if p.drum == CYMBAL && c.choice(CHOKE) == 2 { 1 } else { count };
        let home = first..first + count;
        // The same pad, else a silent slot, else the one struck longest ago.
        let i = home
            .clone()
            .find(|&i| self.slots[i].key == key && (self.slots[i].on || self.slots[i].held))
            .or_else(|| home.clone().find(|&i| !self.slots[i].on && !self.slots[i].held))
            .or_else(|| home.clone().max_by_key(|&i| self.slots[i].age))
            .unwrap_or(first);
        if c.choice(CHOKE) > 0 {
            if p.drum == CLOSED {
                self.slots[HOME[OPEN].0].choke();
            } else if p.drum == OPEN {
                self.slots[HOME[CLOSED].0].choke();
            }
        }
        let h = c.get(HUMAN);
        let luck = [(); 4].map(|_| self.rng.bipolar() * h);
        self.slots[i].strike(key, p, vel, luck);
        i
    }
}

impl Processor for Rudiment {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.slots.iter_mut().for_each(|s| s.prepare(sr));
        for (o, r) in self.cluster.iter_mut().zip(CLUSTER) {
            o.prepare(sr);
            o.set_freq(414.0 * r);
        }
        self.semis = 0.0;
        self.early.prepare(sr);
        self.early.set_room(&Room { size_m: [5.2, 6.8, 2.9], source: [0.45, 0.35, 0.3], listener: [0.55, 0.62, 0.45], reflection: 0.72, damping_hz: 6500.0 });
        self.smear.prepare(sr, &[2.9, 4.3, 7.1]);
        self.smear.set_amount(0.6);
        self.late.prepare(sr, 45.0);
        self.late.set_size(0.8);
        self.late.set_decay(Decay { low_s: 0.5, mid_s: 0.55, high_s: 0.24, low_hz: 220.0, high_hz: 3800.0 });
        for k in 0..2 {
            self.rest[k].prepare_with_cutoff(sr, 12.0);
            self.tilt[k].prepare(sr);
            self.os[k].prepare(sr, 2, OversamplePhase::LowLatency);
        }
        self.reset();
    }
    fn reset(&mut self) {
        self.slots.iter_mut().for_each(Slot::reset);
        self.cluster.iter_mut().for_each(Osc::reset);
        self.touch.reset();
        self.pedal = false;
        self.rng = Rng::new(0x7275_6469);
        self.early.reset();
        self.smear.reset();
        self.late.reset();
        self.quiet = u32::MAX;
        for k in 0..2 {
            self.rest[k].reset();
            self.tilt[k].reset();
            self.os[k].reset();
            self.clip[k].reset();
        }
    }
    fn latency(&self) -> usize {
        self.os[0].latency()
    }
    fn tail(&self) -> f32 {
        4.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        for n in c.notes {
            self.touch.note(n);
            match *n {
                Note::On { key, vel, .. } => {
                    let i = self.strike(c, key, vel);
                    self.slots[i].hold(&self.touch);
                }
                Note::Off { key, .. } => self.slots.iter_mut().filter(|s| s.key == key).for_each(|s| s.held = false),
                Note::AllOff => self.slots.iter_mut().for_each(|s| {
                    s.held = false;
                    s.choke();
                }),
                _ => {}
            }
        }
        // Pads that are pressed repeat on the song's grid, beginning with the next step.
        let grid = [0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125][c.choice(ROLL) % 5];
        let step = (c.transport.beat / grid + 1e-6).floor() as i64;
        for i in 0..SLOTS {
            let s = &mut self.slots[i];
            s.finger.follow(&self.touch, s.key, s.held, c.n, self.sr);
            let push = s.finger.pressure * c.get(PRESS).abs();
            if c.choice(PRESS_TO) != 0 || !s.held || push < 0.03 {
                s.rolled = i64::MIN;
                continue;
            }
            let due = s.rolled != i64::MIN && s.rolled != step;
            s.rolled = step;
            if due {
                let key = s.key;
                let i = self.strike(c, key, (0.12 + 1.5 * push).min(1.0));
                self.slots[i].rolled = step;
            }
        }

        let n = c.n;
        let get = |i: usize| c.get(i);
        let (mut dry, mut hats, mut mono) = ([[0.0f32; CHUNK]; 2], [0.0f32; CHUNK], [0.0f32; CHUNK]);
        // The square waves run only while a hat sounds. They are never restarted: each
        // hit catches them at a different moment.
        if self.slots[HOME[CLOSED].0..HOME[CYMBAL].0].iter().any(|s| s.on) {
            let semis = c.get(TUNE) + c.get(CLOSED_TUNE);
            if semis != self.semis {
                self.semis = semis;
                for (o, r) in self.cluster.iter_mut().zip(CLUSTER) {
                    o.set_freq(414.0 * r * (semis / 12.0).exp2());
                }
            }
            for hats in &mut hats[..n] {
                *hats = self.cluster.iter_mut().map(|q| q.tick()).sum::<f32>() * 0.4;
            }
        }
        let room = c.get(ROOM);
        let mut send = [0.0f32; CHUNK];
        let mut any = false;
        for s in &mut self.slots {
            let d = s.pad.drum;
            if s.on || s.ghosting() {
                any = true;
                s.render(c, &get, &hats, &mut mono[..n]);
                let side = if d == TOM { s.pad.semis / 16.0 } else if s.pad.kind > 0 && d == CYMBAL { 0.55 } else { PAN[d] };
                let (gl, gr) = PanLaw::EqualPower.gains(side * c.get(WIDTH));
                let wet = if d == KICK { 0.35 } else { 1.0 };
                for i in 0..n {
                    dry[0][i] += mono[i] * gl;
                    dry[1][i] += mono[i] * gr;
                    send[i] += mono[i] * wet;
                }
            }
            c.viz.set(d, s.seen_ms(c.viz.get(d), self.sr));
            c.viz.set(8 + d, s.vel.max(if s.on { 0.0 } else { c.viz.get(8 + d) }));
        }
        self.quiet = if any && room > 0.001 { 0 } else { self.quiet.saturating_add(n as u32) };
        if (self.quiet as f32) < 1.5 * self.sr {
            for i in 0..n {
                let x = send[i] * room;
                let (el, er) = self.early.tick(x);
                let d = self.smear.tick(x);
                let (ll, lr) = self.late.tick(d, -d);
                dry[0][i] += EARLY * el + LATE * ll;
                dry[1][i] += EARLY * er + LATE * lr;
            }
        }
        let mut drive = c.ramp_db(DRIVE);
        let mut level = c.ramp_db(LEVEL);
        let tone = c.get(TONE);
        for k in 0..2 {
            if c.changed(TONE) {
                self.tilt[k].set(1100.0, 14.0 * tone);
            }
        }
        let heard = |x: &[f32]| x[..n].iter().any(|v| v.abs() > 1e-7);
        self.idle = if heard(&dry[0]) || heard(&dry[1]) { 0 } else { self.idle.saturating_add(n as u32) };
        // An eighth of a second of silence empties the filters; then the whole bus rests.
        let awake = (self.idle as f32) < 0.125 * self.sr;
        for i in (0..n).filter(|_| awake) {
            let (d, g) = (drive.tick() * 0.5, level.tick());
            // Keeps the level of an ordinary hit where it was.
            let back = 0.24 / ct_dsp::util::fast_tanh(0.24 * d);
            for (k, out) in [&mut *l, &mut *r].into_iter().enumerate() {
                let x = self.tilt[k].tick(dry[k][i]);
                let clip = &mut self.clip[k];
                out[i] = self.rest[k].tick(self.os[k].tick(x, |v| clip.tick(v * d))) * back * g;
            }
        }
        let voices = &self.slots;
        for d in 0..8 {
            let p = voices.iter().filter(|s| s.pad.drum == d).fold(0.0f32, |a, s| a.max(s.peak));
            c.viz.set(16 + d, 20.0 * p.max(1e-4).log10());
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "rudiment",
        name: "Rudiment",
        kind: Kind::Instrument,
        family: Family::Drum,
        tagline: "Eight synthesised drums for sixteen pads",
        guide: "A complete drum kit on the usual drum map: 36 kick, 37 rim, 38 snare, 39 clap, 40 tight snare, 41 43 45 47 48 50 toms from low to high, 42 closed hat, 44 pedal hat, 46 open hat, 49 crash, 51 ride, 53 bell, 56 cowbell; the closed hats stop the open one. Shape the whole kit first with Material (round, skin, metal), Length and Snap, then Drive and Room to glue it. Fix single drums with their tune and length (handles in the picture) and levels. For electronic styles use Material near 0 and Room below 10 %; for played grooves Material 40 to 50 %, Human 40 % and Room 25 %. Hold a pad and press for rolls in time. Velocity changes tone as well as level, so vary it.",
        params: PARAMS,
        presets: &[
            Preset { name: "Studio skins", desc: "Played-in kit with skins, wires and a little room, for grooves", values: &[("material", 0.5), ("snap", 0.55), ("room", 0.28), ("human", 0.45), ("drive", 5.0), ("punch", 0.38), ("kick_tune", 2.0), ("kick_length", 0.8), ("wires", 0.6), ("metal", 0.42)] },
            Preset { name: "Round machine", desc: "Pure tones and soft noise, long kick; for electro, trap and house", values: &[("material", 0.0), ("snap", 0.35), ("room", 0.04), ("human", 0.05), ("kick_length", 1.9), ("kick_tune", -1.0), ("punch", 0.35), ("wires", 0.5), ("metal", 0.75), ("drive", 3.0)] },
            Preset { name: "Tight and dry", desc: "Short, close and bright, leaves room for everything else", values: &[("length", 0.55), ("snap", 0.75), ("room", 0.03), ("tone", 0.2), ("human", 0.15), ("material", 0.25), ("drive", 8.0), ("level", -2.0)] },
            Preset { name: "Crushed room", desc: "Hard-driven kit with the room pumping up between hits", values: &[("drive", 24.0), ("room", 0.6), ("material", 0.45), ("snap", 0.6), ("tone", -0.1), ("human", 0.4), ("level", 0.0)] },
            Preset { name: "Dust and tape", desc: "Dark, slow and soft for lo-fi and half-time beats", values: &[("tone", -0.6), ("tune", -3.0), ("snap", 0.25), ("room", 0.22), ("material", 0.4), ("human", 0.6), ("drive", 12.0), ("metal", 0.3), ("length", 0.85), ("closed_level", 6.0), ("open_level", 5.0), ("cymbal_level", 3.0)] },
            Preset { name: "Struck metal", desc: "Everything rings like pipes and plates; industrial and IDM", values: &[("material", 1.0), ("metal", 1.0), ("snap", 0.65), ("length", 0.8), ("drive", 10.0), ("room", 0.3), ("wood", 0.0), ("ping", 0.9)] },
            Preset { name: "Warehouse four", desc: "Heavy long kick, wide claps and sharp hats for techno", values: &[("kick_length", 1.35), ("kick_level", 2.0), ("punch", 0.7), ("material", 0.15), ("drive", 14.0), ("hands", 0.7), ("clap_length", 1.4), ("closed_length", 0.7), ("tone", 0.1), ("room", 0.2), ("human", 0.1)] },
            Preset { name: "Talking toms", desc: "Pressure bends the pitch and the finger opens the tone, for hand playing", values: &[("press_to", 1.0), ("press", 0.6), ("slide", 0.8), ("material", 0.5), ("drop", 0.7), ("tom_length", 1.6), ("room", 0.25), ("snap", 0.4)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 16, id: "kick_peak", unit: "dB", desc: "Loudness of the kick right now, before Drive and Level." },
            MeterSpec { slot: 17, id: "rim_peak", unit: "dB", desc: "Loudness of the rim right now." },
            MeterSpec { slot: 18, id: "snare_peak", unit: "dB", desc: "Loudness of the snare right now." },
            MeterSpec { slot: 19, id: "clap_peak", unit: "dB", desc: "Loudness of the clap right now." },
            MeterSpec { slot: 20, id: "tom_peak", unit: "dB", desc: "Loudness of the loudest tom right now." },
            MeterSpec { slot: 21, id: "closed_peak", unit: "dB", desc: "Loudness of the closed or pedal hat right now." },
            MeterSpec { slot: 22, id: "open_peak", unit: "dB", desc: "Loudness of the open hat right now." },
            MeterSpec { slot: 23, id: "cymbal_peak", unit: "dB", desc: "Loudness of the crash or ride right now." },
        ],
        sidechain: false,
        new: || Box::new(Rudiment::new()),
    },
    hero: picture::hero,
    hero_params: &[KICK_TUNE..CYMBAL_LENGTH + 1],
};
