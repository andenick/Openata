//! Reed: air in a tube. Reeds, a flute's jet and brass lips on one bore, played by breath.

mod bore;
mod picture;
mod voice;

use ct_core::*;
use ct_dsp::guard::Guard;
use ct_dsp::reverb::Plate;
use ct_dsp::synth::{StartKind, VoiceAllocator, VoiceEvent, VoiceMode};
use ct_ui::Plugin;
use bore::{Clock, Tube, run};
use voice::{Common, PLAYERS, Voice};

pub const NAMES: [&str; 4] = ["Clarinet", "Saxophone", "Flute", "Brass"];

params! {
    KIND = P::choice("instrument", "Instrument", &NAMES, 1).desc("What sets the air in motion. Clarinet: a reed on a straight tube, hollow and dark. Saxophone: a reed on a cone, full and vocal. Flute: a jet across an edge. Brass: buzzing lips and a flared bell. New notes use it.");
    BREATH = P::pct("breath", "Breath", 0.42).desc("How hard the player blows before velocity and pressure add to it. More is louder, brighter and rougher.");
    LIP = P::pct("lip", "Lip", 0.4).desc("Embouchure. Loose is round and open, tight is thin, nasal and bright. On the flute it turns the tone from hollow to edgy.");
    BELL = P::pct("bell", "Bell", 0.5).desc("How much treble leaves the tube. Low is a covered, far-away tone, high is a bright horn close by.");
    GROWL = P::pct("growl", "Growl", 0.0).desc("The player hums into the instrument while blowing. A little is grit, a lot is a snarl.");
    VIBRATO = P::lin("vibrato", "Vibrato", 0.0, 80.0, 18.0).unit(Unit::Cents).desc("How far the note swings once it has settled. Deeper when blown harder. On the flute it is mostly a pulse in the breath.");
    AIR = P::pct("air", "Air", 0.22).desc("Breath noise around the tone. High is a subtone: more air than note.");
    ROOM = P::pct("room", "Room", 0.22).desc("A warm hall around the player.");
    BLARE = P::pct("blare", "Blare", 0.35).group("Tone").desc("How far loud notes lean over into a brassy edge. This is what happens to sound travelling down a long narrow tube at full volume.");
    MUTE = P::pct("mute", "Mute", 0.0).group("Tone").desc("A cup over the bell. Halfway closed it is a wah; move it with Slide to talk. It changes the colour, not the loudness.");
    TONGUE = P::pct("tongue", "Tongue", 0.45).group("Tone").desc("How hard the tongue starts each note: a puff of air and a push. 0 breathes the note in.");
    PEOPLE = P::int("players", "Players", 1, PLAYERS as i32, 1).group("Tone").desc("People on each note. Three with Looseness up is a horn section.");
    PRESS_TO = P::choice("press_to", "Press to", &["Blow", "Growl", "Vibrato", "Swell"], 0).group("Touch").desc("What pushing harder does. Blow: louder, brighter, rougher. Growl: the player sings into the tube. Swell: the finger is the breath, from almost nothing to full.");
    PRESS = P::bipolar("press", "Press depth", 0.65).group("Touch").desc("How strongly pressure acts. With Swell it sets how low a note starts: 80 % still speaks without pressure, 100 % hardly. Negative values turn Blow and Swell around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Lip", "Mute", "Air", "Vibrato"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", 0.5).group("Touch").desc("How strongly the finger's position acts.");
    DYNAMICS = P::pct("dynamics", "Dynamics", 0.6).group("Touch").desc("How much velocity sets the breath of a note.");
    PLAY = P::choice("play", "Play", &["Solo", "Chords"], 0).group("Player").desc("Solo plays one line, and overlapping notes slur on one breath. Chords plays up to eight notes.");
    GLIDE = P::skew("glide", "Glide", 0.0, 500.0, 60.0, 22.0).unit(Unit::Ms).group("Player").desc("Time to slide between overlapping notes in Solo. 20 is a slur, 200 a trombone.");
    ATTACK = P::ms("attack", "Attack", 2.0, 1200.0, 14.0).group("Player").desc("Time for the breath to build.");
    RELEASE = P::ms("release", "Release", 15.0, 2000.0, 90.0).group("Player").desc("Time for the breath to run out after the key is let go.");
    VIB_RATE = P::lin("vibrato_rate", "Vibrato rate", 3.0, 8.0, 5.2).unit(Unit::Hz).group("Player").desc("Swings per second. 5 is usual.");
    VIB_DELAY = P::skew("vibrato_after", "Vibrato after", 0.0, 2000.0, 400.0, 350.0).unit(Unit::Ms).group("Player").desc("How long a note stays straight before vibrato grows in.");
    LOOSE = P::pct("looseness", "Looseness", 0.4).group("Player").desc("Human error: bending up into notes, unsteady breath and players who differ. 0 is a machine.");
    SPREAD = P::pct("spread", "Spread", 0.5).group("Output").desc("How far apart the players stand.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Output").desc("Output level. One note at full velocity peaks near -12 dBFS at 0 dB. Chords louder than that are held below 0 dBFS; turn this down if they sound squeezed.");
}

pub const VOICES: usize = 8;

struct Reed {
    sr: f32,
    alloc: VoiceAllocator<VOICES>,
    voices: Vec<Voice>,
    touch: Touch,
    held: [bool; 128],
    plate: Plate,
    /// Samples for which the room keeps ringing after the last voice.
    ring: f32,
    wet: f32,
    newest: usize,
    guard: Guard,
    clock: Clock,
    spare: [Tube; 2],
}

impl Reed {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            alloc: VoiceAllocator::new(),
            voices: (0..VOICES).map(|i| Voice::new(i as u64 + 1)).collect(),
            touch: Touch::default(),
            held: [false; 128],
            plate: Plate::new(),
            ring: 0.0,
            wet: 0.0,
            newest: 0,
            guard: Guard::new(),
            clock: Clock::default(),
            spare: [Tube::new(7), Tube::new(8)],
        }
    }
    /// Runs the pipes of all sounding voices, four of one kind at a time.
    fn blow(&mut self, k: &Common, sounding: &[bool; VOICES], n: usize) {
        let from = self.clock;
        for kind in bore::Kind::ALL {
            let mut pipes = self.voices.iter_mut().zip(sounding).filter(|(_, on)| **on).flat_map(|(v, _)| v.players(k)).map(|p| &mut p.tube).filter(|t| t.kind() == kind);
            while let Some(first) = pipes.next() {
                let Some(second) = pipes.next() else {
                    self.clock = run(&mut [first], from, k.sr, n);
                    break;
                };
                // Spare pipes nobody hears fill up the last group.
                let mut spare = self.spare.iter_mut();
                let (Some(third), Some(fourth)) = (pipes.next().or_else(|| spare.next()), pipes.next().or_else(|| spare.next())) else { break };
                self.clock = run(&mut [first, second, third, fourth], from, k.sr, n);
            }
        }
    }
    fn apply(&mut self, e: VoiceEvent, c: &Ctx) {
        match e {
            VoiceEvent::Start { voice, note, velocity, kind } => {
                self.newest = voice;
                match kind {
                    StartKind::Legato => self.voices[voice].slur(note, velocity, &self.touch),
                    _ => self.voices[voice].start(note, velocity, c, &self.touch),
                }
            }
            VoiceEvent::Release { voice } => self.voices[voice].release(),
        }
    }
}

impl Processor for Reed {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.plate.prepare(sr);
        self.guard.prepare(sr);
        self.reset();
    }
    fn reset(&mut self) {
        self.alloc.prepare(self.sr);
        for i in 1..=self.voices.len() as u64 {
            let mut v = self.voices.remove(0).renewed(i);
            v.prepare(self.sr);
            self.voices.push(v);
        }
        self.touch.reset();
        self.plate.reset();
        self.guard.reset();
        (self.held, self.ring, self.newest) = ([false; 128], 0.0, 0);
        self.clock = Clock::default();
    }
    fn tail(&self) -> f32 {
        5.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let solo = c.choice(PLAY) == 0;
        if c.changed(PLAY) {
            self.alloc.set_mode(if solo { VoiceMode::Legato } else { VoiceMode::Poly });
        }
        self.alloc.set_glide_ms(if solo { c.get(GLIDE) } else { 0.0 });
        if c.any_changed(&[ATTACK, RELEASE]) {
            self.voices.iter_mut().for_each(|v| v.set_times(c.get(ATTACK), c.get(RELEASE)));
        }
        for n in c.notes {
            self.touch.note(n);
            match *n {
                Note::On { key, vel, .. } => {
                    self.held[(key & 127) as usize] = true;
                    self.alloc.note_on(key, vel);
                }
                Note::Off { key, .. } => {
                    self.held[(key & 127) as usize] = false;
                    self.alloc.note_off(key);
                }
                Note::Cc { cc: 64, v, .. } => self.alloc.set_pedal(v >= 0.5),
                Note::AllOff => {
                    self.held = [false; 128];
                    self.alloc.all_notes_off();
                }
                _ => {}
            }
        }
        // Notes that take over a sounding voice, or strike the same key again: the old note fades out in this chunk,
        // the new one starts with the next.
        let mut late = [None; 2 * VOICES];
        let mut count = 0;
        let mut struck = false;
        loop {
            while let Some(e) = self.alloc.next_event() {
                let (VoiceEvent::Start { voice, .. } | VoiceEvent::Release { voice }) = e;
                let again = matches!(e, VoiceEvent::Start { kind: StartKind::Retrigger, .. }) && self.voices[voice].active();
                let waits = late.iter().flatten().any(|e| matches!(e, VoiceEvent::Start { voice: v, .. } if *v == voice));
                if count < late.len() && (struck || again || waits) {
                    late[count] = Some(e);
                    count += 1;
                } else {
                    self.apply(e, c);
                }
            }
            if struck {
                break;
            }
            // Whatever comes now is a voice whose fade ended.
            (0..c.n).for_each(|_| self.alloc.tick());
            struck = true;
        }
        let k = Common { dt: c.n as f32 / self.sr, sr: self.sr, players: c.int(PEOPLE).clamp(1, PLAYERS as i32) as usize, wheel: self.touch.wheel };
        let mut active = 0;
        let mut sounding = [false; VOICES];
        let ends: [bool; VOICES] = std::array::from_fn(|i| late.iter().flatten().any(|e| matches!(e, VoiceEvent::Start { voice, kind, .. } if *voice == i && *kind != StartKind::Legato)));
        for i in 0..VOICES {
            sounding[i] = self.voices[i].active();
            if !sounding[i] {
                continue;
            }
            let v = &mut self.voices[i];
            let held = self.held[(v.key & 127) as usize];
            let gain = if ends[i] { 0.0 } else { self.alloc.gain(i) };
            // The allocator already has the pitch of the new note.
            let pitch = if ends[i] { v.pitch } else { self.alloc.pitch(i) };
            v.plan(c, &k, &self.touch, held, pitch, gain);
            active += 1;
        }
        self.blow(&k, &sounding, c.n);
        for i in (0..VOICES).filter(|i| sounding[*i]) {
            let v = &mut self.voices[i];
            v.add(c, &k, l, r);
            // The allocator cannot know of a key struck again, whose new note waits in `late`.
            if !v.active() && !ends[i] {
                self.alloc.voice_finished(i);
            }
        }
        for e in late.into_iter().flatten() {
            self.apply(e, c);
        }

        // --- Room and level. ---
        let room = c.get(ROOM);
        if active > 0 {
            self.ring = 4.0 * self.sr;
        }
        if room > 0.0 && self.ring > 0.0 {
            self.plate.set(0.9 + 1.5 * room, 12.0, 8000.0, 4200.0, 0.4);
            let (mut wet, step) = (self.wet, (0.9 * room * room.sqrt() - self.wet) / c.n as f32);
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                wet += step;
                let (a, b) = self.plate.tick(*l, *r);
                *l += a * wet;
                *r += b * wet;
            }
            self.wet = wet;
            self.ring -= c.n as f32;
        }
        let mut level = c.ramp_db(LEVEL);
        for (l, r) in l.iter_mut().zip(r) {
            let g = level.tick();
            (*l, *r) = self.guard.tick(*l * g, *r * g);
        }

        // --- What the picture and agents see: the voice that spoke last. ---
        let v = &self.voices[self.newest];
        c.viz.set(0, if v.active() { v.hz } else { 0.0 });
        c.viz.set(1, active as f32);
        c.viz.set(2, if v.active() { v.breath } else { 0.0 });
        c.viz.set(3, v.kind() as f32);
        if v.active() {
            v.show(c.viz);
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "reed",
        name: "Reed",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Reeds, flute and brass that breathe with your finger",
        guide: "Use Reed for wind solos, horn sections, breathy flutes and brass stabs. Instrument picks how the air is set in motion. Breath is the resting effort; velocity and pressure add to it, and more effort is brighter and rougher, not only louder. It is meant to be played by pressure: Press to Blow leans into a note, Growl makes it snarl, Swell makes the finger the breath. Slide moves the lip, or the Mute for a talking wah. Solo slurs overlapping notes: play legato for phrases and lift for tonguing. For a section set Play to Chords, Players to 3 and Looseness near 60 %. Good ranges: clarinet C2 to C5, saxophone C2 to C5, flute C4 to C7, brass C2 to C5.",
        params: PARAMS,
        presets: &[
            Preset { name: "Late sax", desc: "Smoky tenor with air in it; lean on the pad and it cries", values: &[("breath", 0.36), ("lip", 0.3), ("air", 0.42), ("growl", 0.04), ("vibrato", 24.0), ("room", 0.35), ("tongue", 0.3), ("bell", 0.45)] },
            Preset { name: "Horn section", desc: "Three brass players on every note, for stabs and swells", values: &[("instrument", 3.0), ("play", 1.0), ("players", 3.0), ("breath", 0.6), ("bell", 0.65), ("blare", 0.6), ("looseness", 0.6), ("spread", 0.9), ("attack", 10.0), ("tongue", 0.6), ("vibrato", 8.0), ("air", 0.05), ("level", -4.5)] },
            Preset { name: "Breath controller", desc: "Clarinet from almost nothing: the finger does all the blowing", values: &[("instrument", 0.0), ("press_to", 3.0), ("press", 0.8), ("tongue", 0.0), ("attack", 30.0), ("release", 200.0), ("room", 0.35), ("lip", 0.35)] },
            Preset { name: "Mountain flute", desc: "Airy flute with a puff on each note and slow wide vibrato", values: &[("instrument", 2.0), ("breath", 0.5), ("air", 0.55), ("tongue", 0.8), ("vibrato", 34.0), ("vibrato_rate", 4.4), ("room", 0.55), ("glide", 45.0), ("looseness", 0.6), ("level", -1.0)] },
            Preset { name: "Talking plunger", desc: "Growling brass behind a cup; slide opens and closes it", values: &[("instrument", 3.0), ("mute", 0.75), ("slide_to", 1.0), ("slide", -0.75), ("press_to", 1.0), ("press", 0.8), ("breath", 0.7), ("blare", 0.5), ("vibrato", 30.0), ("room", 0.12), ("level", -2.0)] },
            Preset { name: "Trombone slides", desc: "Low brass that glides between overlapping notes", values: &[("instrument", 3.0), ("glide", 150.0), ("breath", 0.5), ("bell", 0.4), ("blare", 0.45), ("lip", 0.3), ("vibrato", 26.0), ("attack", 25.0), ("room", 0.35)] },
            Preset { name: "Wooden organ", desc: "Machine-straight hollow chords, like a small portative", values: &[("instrument", 0.0), ("play", 1.0), ("looseness", 0.0), ("vibrato", 0.0), ("tongue", 0.7), ("breath", 0.4), ("lip", 0.55), ("air", 0.3), ("dynamics", 0.2), ("release", 60.0), ("room", 0.4), ("level", 1.5)] },
            Preset { name: "Baritone snarl", desc: "Hard low reed with growl; made for riffs below C3", values: &[("breath", 0.8), ("lip", 0.65), ("bell", 0.8), ("growl", 0.45), ("tongue", 0.8), ("attack", 4.0), ("release", 50.0), ("vibrato", 6.0), ("blare", 0.7), ("room", 0.08), ("air", 0.1)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch", unit: "Hz", desc: "Pitch of the newest note, 0 when silent." },
            MeterSpec { slot: 1, id: "voices", unit: "", desc: "Notes sounding now." },
            MeterSpec { slot: 2, id: "breath", unit: "", desc: "How hard the newest note is blown, 0 to 1." },
        ],
        sidechain: false,
        new: || Box::new(Reed::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
