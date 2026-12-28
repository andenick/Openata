//! Rosin: bowed strings. A bow grips and lets go of a string, and a wooden box answers.

mod picture;
mod string;
mod voice;

use ct_core::*;
use ct_dsp::guard::ChunkGuard;
use ct_dsp::reverb::Plate;
use ct_dsp::synth::{StartKind, VoiceAllocator, VoiceEvent, VoiceMode};
use ct_dsp::util::DcBlock;
use ct_ui::Plugin;
use voice::{Common, PLAYERS, Voice};

params! {
    SPEED = P::pct("speed", "Bow speed", 0.45).desc("How fast the bow travels, before velocity and pressure add to it. Mostly loudness.");
    FORCE = P::pct("force", "Bow force", 0.4).desc("How hard the bow leans on the string. Light is airy and round, heavy is bright, dense and gritty. It never chokes the note.");
    POSITION = P::pct("position", "Position", 0.5).desc("Where the bow touches. 0 is right at the bridge, glassy and thin, without a ground; 50 is ordinary; 100 is over the fingerboard, soft and hollow.");
    VIBRATO = P::lin("vibrato", "Vibrato", 0.0, 80.0, 20.0).unit(Unit::Cents).desc("How far the finger rolls once a note has settled. The wood turns it into a shimmer of the whole tone.");
    BODY = P::pct("body", "Body", 0.8).desc("The wooden box. 0 is the bare string, as an electric violin gives it.");
    PEOPLE = P::int("players", "Players", 1, PLAYERS as i32, 2).desc("People on each note. One is a soloist; three or four with Looseness up is a section.");
    BITE = P::pct("bite", "Bite", 0.35).desc("How a stroke begins. 0 floats in, 50 speaks clearly, 100 digs in with a crunch.");
    ROOM = P::pct("room", "Room", 0.28).desc("A wooden hall around the players.");
    STRING = P::pct("string", "String", 0.45).group("Tone").desc("What the string is made of. 0 is gut or a mute on the bridge, warm and dark; 100 is bright steel.");
    ROSIN = P::pct("rosin", "Rosin", 0.3).group("Tone").desc("Dust in the bow's grip: noise that hisses each time the string slips. 0 is clean, 30 a real bow, 100 more sand than tone.");
    SIZE = P::lin("size", "Size", -12.0, 12.0, 0.0).unit(Unit::Semi).group("Tone").desc("Size of the wooden box, which already follows the key from violin down to bass. Up is bigger and darker. New notes use it.");
    TREMOLO = P::pct("tremolo", "Tremolo", 0.0).group("Tone").desc("The bow goes back and forth about twelve times a second instead of once per note.");
    PRESS_TO = P::choice("press_to", "Press to", &["Lean", "Vibrato", "Tremolo", "Swell"], 0).group("Touch").desc("What pushing harder does. Lean: faster, heavier and closer to the bridge, so louder and brighter. Swell: the finger is the bow, quiet until you press.");
    PRESS = P::bipolar("press", "Press depth", 0.7).group("Touch").desc("How strongly pressure acts. Negative values make Lean pull the bow back. Swell is silent without pressure at 100 and 14 dB down at 80.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Position", "Vibrato", "Tremolo", "Bow force"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE).");
    SLIDE = P::bipolar("slide", "Slide depth", -0.5).group("Touch").desc("How strongly the finger's position acts. Below zero, Position moves towards the bridge.");
    DYNAMICS = P::pct("dynamics", "Dynamics", 0.6).group("Touch").desc("How much velocity sets the speed and weight of a stroke.");
    PLAY = P::choice("play", "Play", &["Chords", "Solo"], 0).group("Player").desc("Chords plays up to eight notes. Solo plays one line, and overlapping notes slide on one bow.");
    GLIDE = P::skew("glide", "Glide", 0.0, 600.0, 80.0, 45.0).unit(Unit::Ms).group("Player").desc("Time to slide between overlapping notes in Solo.");
    ATTACK = P::ms("attack", "Attack", 2.0, 1500.0, 22.0).group("Player").desc("Time for the bow to reach its speed.");
    RELEASE = P::ms("release", "Release", 20.0, 3000.0, 260.0).group("Player").desc("Time for the bow to leave and the string to ring out.");
    VIB_RATE = P::lin("vibrato_rate", "Vibrato rate", 3.0, 8.0, 5.4).unit(Unit::Hz).group("Player").desc("Rolls per second. 5 to 6 is usual.");
    VIB_DELAY = P::skew("vibrato_after", "Vibrato after", 0.0, 2000.0, 400.0, 220.0).unit(Unit::Ms).group("Player").desc("How long a note stays straight before vibrato grows in.");
    LOOSE = P::pct("looseness", "Looseness", 0.45).group("Player").desc("Human error: fingers landing flat, an unsteady arm, and players who differ. 0 is a machine.");
    SPREAD = P::pct("spread", "Spread", 0.7).group("Output").desc("How far apart the players sit.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Output").desc("Output level. One note at full velocity peaks near -13 dBFS at 0 dB.");
}

pub const VOICES: usize = 8;

struct Rosin {
    sr: f32,
    alloc: VoiceAllocator<VOICES>,
    voices: Vec<Voice>,
    touch: Touch,
    held: [bool; 128],
    plate: Plate,
    /// The start of a stroke pushes the string to one side for a moment, which no box radiates.
    still: [DcBlock; 2],
    guard: ChunkGuard,
    /// Samples for which the room keeps ringing after the last voice.
    ring: f32,
    wet: f32,
    newest: usize,
    /// Seconds until the picture gets the next curve.
    shown: f32,
}

impl Rosin {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            alloc: VoiceAllocator::new(),
            voices: (0..VOICES).map(|i| Voice::new(i as u64 + 1)).collect(),
            touch: Touch::default(),
            held: [false; 128],
            plate: Plate::new(),
            still: [DcBlock::new(), DcBlock::new()],
            guard: ChunkGuard::new(),
            shown: 0.0,
            ring: 0.0,
            wet: 0.0,
            newest: 0,
        }
    }
    fn apply(&mut self, e: VoiceEvent, c: &Ctx) {
        match e {
            VoiceEvent::Start { voice, note, velocity, kind } => {
                self.newest = voice;
                match kind {
                    StartKind::Legato => self.voices[voice].slur(note, velocity, &self.touch),
                    _ => self.voices[voice].start(note, velocity, c, &self.touch, self.sr),
                }
            }
            VoiceEvent::Release { voice } => self.voices[voice].release(),
        }
    }
}

impl Processor for Rosin {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.plate.prepare(sr);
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
        self.still.iter_mut().for_each(|d| d.prepare_with_cutoff(self.sr, 18.0));
        self.guard = ChunkGuard::new();
        (self.held, self.ring, self.newest) = ([false; 128], 0.0, 0);
    }
    fn tail(&self) -> f32 {
        5.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let solo = c.on(PLAY);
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
        for i in 0..VOICES {
            if !self.voices[i].active() {
                continue;
            }
            let ends = late.iter().flatten().any(|e| matches!(e, VoiceEvent::Start { voice, kind, .. } if *voice == i && *kind != StartKind::Legato));
            let v = &mut self.voices[i];
            let held = self.held[(v.key & 127) as usize];
            let gain = if ends { 0.0 } else { self.alloc.gain(i) };
            // The allocator already has the pitch of the new note.
            let pitch = if ends { v.pitch } else { self.alloc.pitch(i) };
            v.render(c, &k, &self.touch, held, pitch, gain, l, r);
            active += 1;
            // The allocator cannot know of a key struck again, whose new note waits in `late`.
            if !v.active() && !ends {
                self.alloc.voice_finished(i);
            }
        }
        for e in late.into_iter().flatten() {
            self.apply(e, c);
        }

        // --- Room and level. ---
        for (d, x) in self.still.iter_mut().zip([&mut *l, &mut *r]) {
            x.iter_mut().for_each(|x| *x = d.tick(*x));
        }
        let room = c.get(ROOM);
        if active > 0 {
            self.ring = 4.0 * self.sr;
        }
        if room > 0.0 && self.ring > 0.0 {
            self.plate.set(1.0 + 1.7 * room, 16.0, 7500.0, 4500.0, 0.4);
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
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            let g = level.tick();
            *l *= g;
            *r *= g;
        }
        self.guard.run(l, r, self.sr);

        // --- What the picture and agents see: the voice that spoke last. ---
        let v = &self.voices[self.newest];
        c.viz.set(0, if v.active() { v.hz } else { 0.0 });
        c.viz.set(1, active as f32);
        c.viz.set(2, if v.active() { v.speed } else { 0.0 });
        c.viz.set(3, v.place);
        c.viz.set(4, v.force);
        self.shown -= k.dt;
        if v.active() && self.shown <= 0.0 {
            self.shown = 0.012;
            v.show(c.viz);
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "rosin",
        name: "Rosin",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Bowed strings that answer how you lean on them",
        guide: "Use Rosin for solo violin, viola, cello and bass lines, small sections, tremolo and glassy effects. The box follows the key, so low notes are a cello and high ones a violin. Bow speed is mostly loudness, Bow force is weight and grain, Position goes from glassy at the bridge to hollow over the fingerboard. It is meant to be played by pressure: Lean adds speed and weight and moves towards the bridge, Swell makes the finger the bow. Slide moves the bow along the string. Use Solo and overlapping notes for lines with slides, Chords for pads. Bite sets the start of a stroke. Players 1 is a soloist, 3 to 4 a section. Good range C1 to C7.",
        params: PARAMS,
        presets: &[
            Preset { name: "Chamber pair", desc: "Two warm players on every note; the finger leans the bow in", values: &[("room", 0.38), ("vibrato", 22.0), ("spread", 0.8)] },
            Preset { name: "Lonely cello", desc: "One soloist; overlap notes to slide, push for the big tone", values: &[("players", 1.0), ("play", 1.0), ("glide", 60.0), ("speed", 0.5), ("force", 0.45), ("vibrato", 30.0), ("room", 0.42), ("bite", 0.3), ("rosin", 0.35)] },
            Preset { name: "Finger is the bow", desc: "Quiet until you press; your weight brings the section up to full", values: &[("press_to", 3.0), ("press", 0.8), ("players", 3.0), ("bite", 0.0), ("attack", 60.0), ("release", 600.0), ("room", 0.45)] },
            Preset { name: "Glass", desc: "Four players at the very bridge, light and icy", values: &[("position", 0.03), ("force", 0.1), ("players", 4.0), ("string", 0.8), ("vibrato", 0.0), ("attack", 250.0), ("release", 900.0), ("room", 0.6), ("bite", 0.0), ("press_to", 2.0), ("level", -1.0)] },
            Preset { name: "Short and hard", desc: "Biting strokes for ostinatos; velocity does the work", values: &[("bite", 0.9), ("attack", 3.0), ("release", 90.0), ("players", 4.0), ("speed", 0.6), ("force", 0.6), ("vibrato", 0.0), ("looseness", 0.3), ("dynamics", 0.9), ("room", 0.22), ("level", -7.5)] },
            Preset { name: "Shiver", desc: "Tremolo section; pushing makes it urgent", values: &[("tremolo", 0.9), ("players", 4.0), ("speed", 0.4), ("position", 0.35), ("attack", 60.0), ("release", 300.0), ("room", 0.4), ("looseness", 0.7), ("spread", 1.0), ("level", 3.5)] },
            Preset { name: "Muted choir", desc: "Dark, hushed section over the fingerboard, for slow chords", values: &[("string", 0.05), ("position", 0.8), ("players", 4.0), ("force", 0.25), ("bite", 0.05), ("attack", 180.0), ("release", 900.0), ("room", 0.55), ("looseness", 0.65), ("spread", 1.0)] },
            Preset { name: "Wire", desc: "Bare steel string without a box; a drone that growls", values: &[("body", 0.0), ("players", 1.0), ("string", 1.0), ("force", 0.9), ("rosin", 0.7), ("vibrato", 0.0), ("looseness", 0.1), ("room", 0.2), ("play", 1.0), ("glide", 120.0), ("level", -2.5)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch", unit: "Hz", desc: "Pitch of the newest note, 0 when silent." },
            MeterSpec { slot: 1, id: "voices", unit: "", desc: "Notes sounding now." },
            MeterSpec { slot: 2, id: "bow_speed", unit: "", desc: "How fast the bow of the newest note moves, 0 to 1." },
        ],
        sidechain: false,
        new: || Box::new(Rosin::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
