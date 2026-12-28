//! Vowel: a singing throat. Pulses from the vocal folds travel through a tube shaped by tongue and lips.

mod guard;
mod picture;
pub mod tract;
mod voice;

use ct_core::*;
use ct_dsp::reverb::Plate;
use ct_dsp::synth::{StartKind, VoiceAllocator, VoiceEvent, VoiceMode};
use ct_ui::Plugin;
use guard::Guard;
use voice::{Common, SINGERS, Voice};

params! {
    FRONT = P::pct("tongue", "Tongue", 0.22).desc("Where the tongue bunches up, from the back of the throat to the front teeth. With the mouth closed this goes from oo to ee, with the mouth open from ah to the a in cat.");
    OPEN = P::pct("mouth", "Mouth", 0.55).desc("How far the jaw drops. Closed is darker and softer (oo, ee), open is brighter and louder (ah). High notes open it further on their own, as singers do.");
    TENSION = P::pct("tension", "Tension", 0.42).desc("How firmly the vocal folds close. Low is a soft, flute-like voice, high is a pressed, buzzing one.");
    BREATH = P::pct("breath", "Breath", 0.25).desc("Air that leaks through the folds. A little sounds human, a lot is a whisper.");
    SIZE = P::lin("size", "Throat", 11.0, 21.0, 15.5).desc("Length of the throat in centimetres at middle C. 12 is a child, 14 to 15 a woman, 17 a man, 20 a giant. Low keys get longer throats and high keys shorter ones, so one patch covers bass to soprano.");
    VIBRATO = P::lin("vibrato", "Vibrato", 0.0, 120.0, 28.0).unit(Unit::Cents).desc("How far the pitch swings once a note has settled. 20 to 40 is a trained singer, 0 is a choirboy.");
    SECTION = P::int("singers", "Singers", 1, SINGERS as i32, 2).desc("How many people sing each note. One is a soloist, four a choir. Each has a slightly different throat, tuning and timing.");
    ROOM = P::pct("room", "Room", 0.28).desc("A bright hall around the singers.");
    RING = P::pct("ring", "Ring", 0.4).group("Voice").desc("Narrows the larynx just above the folds, which gathers energy near 3 kHz. This is what lets an opera singer be heard over an orchestra.");
    NASAL = P::pct("nose", "Nose", 0.0).group("Voice").desc("Opens the way to the nose. Up to a half is French; past two thirds the lips close and it becomes a hum.");
    CONSONANT = P::choice("consonant", "Begins with", &["Vowel only", "M", "N", "L", "W", "Y", "D", "B", "H", "S", "Varied"], 0).group("Voice").desc("What the mouth does before the vowel on each new note. Varied picks one at random, for nonsense syllables. H and S come before the pitch; the others sound at once.");
    CONS_MS = P::ms("consonant_time", "Consonant time", 30.0, 400.0, 110.0).group("Voice").desc("How long the consonant takes to open into the vowel.");
    PRESS_TO = P::choice("press_to", "Press to", &["Sing out", "Vibrato", "Breath", "Swell"], 0).group("Touch").desc("What pushing harder does. Sing out opens the mouth, firms the voice and gets louder. Swell makes the whole note follow the finger.");
    PRESS = P::bipolar("press", "Press depth", 0.7).group("Touch").desc("How strongly pressure acts. With Swell, 80 % starts a note 13 dB down and 100 % 30 dB down. Negative values turn the direction around.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Tongue", "Throat", "Nose", "Vibrato"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE). Tongue talks: ah to eh, oo to ee.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.6).group("Touch").desc("How strongly the finger's position acts.");
    DYNAMICS = P::pct("dynamics", "Dynamics", 0.6).group("Touch").desc("How much playing softer darkens and quietens the voice.");
    PLAY = P::choice("play", "Play", &["Chords", "Solo"], 0).group("Player").desc("Chords sings up to eight notes. Solo sings one line, and overlapping notes slide into each other on one breath.");
    GLIDE = P::skew("glide", "Glide", 0.0, 600.0, 120.0, 70.0).unit(Unit::Ms).group("Player").desc("Time to slide between overlapping notes in Solo.");
    ATTACK = P::ms("attack", "Attack", 3.0, 1500.0, 35.0).group("Player").desc("Time for a note to come in.");
    RELEASE = P::ms("release", "Release", 20.0, 3000.0, 220.0).group("Player").desc("Time for a note to fade after the key is let go.");
    VIB_RATE = P::lin("vibrato_rate", "Vibrato rate", 3.0, 8.0, 5.5).unit(Unit::Hz).group("Player").desc("Swings per second. 5 to 6 is usual.");
    VIB_DELAY = P::skew("vibrato_after", "Vibrato after", 0.0, 2000.0, 400.0, 300.0).unit(Unit::Ms).group("Player").desc("How long a note stays straight before vibrato grows in.");
    LOOSE = P::pct("looseness", "Looseness", 0.4).group("Player").desc("Human error: sliding up into notes, drifting pitch, and singers who differ from each other. 0 is a machine.");
    SPREAD = P::pct("spread", "Spread", 0.7).group("Output").desc("How far apart the singers stand.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Output").desc("Output level. One note at full velocity peaks near -12 dBFS at 0 dB. Chords louder than that are held below 0 dBFS; turn this down if they sound squeezed.");
}

pub const VOICES: usize = 8;

struct Vowel {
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
    turn: usize,
    guard: Guard,
}

impl Vowel {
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
            turn: 0,
            guard: Guard::new(),
        }
    }
    fn apply(&mut self, e: VoiceEvent, c: &Ctx) {
        match e {
            VoiceEvent::Start { voice, note, velocity, kind } => {
                self.newest = voice;
                match kind {
                    StartKind::Legato => self.voices[voice].slur(note, &self.touch),
                    _ => self.voices[voice].start(note, velocity, kind == StartKind::Fresh, c, &self.touch),
                }
            }
            VoiceEvent::Release { voice } => self.voices[voice].release(),
        }
    }
}

impl Processor for Vowel {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.plate.prepare(sr);
        self.guard.prepare(sr);
        self.reset();
    }
    fn reset(&mut self) {
        self.alloc.prepare(self.sr);
        for (i, v) in self.voices.iter_mut().enumerate() {
            *v = Voice::new(i as u64 + 1);
            v.prepare(self.sr);
        }
        self.touch.reset();
        self.plate.reset();
        self.guard.reset();
        (self.held, self.ring, self.newest, self.turn) = ([false; 128], 0.0, 0, 0);
    }
    fn tail(&self) -> f32 {
        6.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        if c.changed(PLAY) {
            self.alloc.set_mode(if c.on(PLAY) { VoiceMode::Legato } else { VoiceMode::Poly });
        }
        self.alloc.set_glide_ms(if c.on(PLAY) { c.get(GLIDE) } else { 0.0 });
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
        while let Some(e) = self.alloc.next_event() {
            self.apply(e, c);
        }
        for _ in 0..c.n {
            self.alloc.tick();
        }
        // Notes that took over a sounding voice: fade it out in this chunk, start in the next.
        let mut late = [None; VOICES];
        let mut count = 0;
        while let Some(e) = self.alloc.next_event() {
            if count < VOICES {
                late[count] = Some(e);
                count += 1;
            }
        }
        let k = Common { dt: c.n as f32 / self.sr, sr: self.sr, singers: c.int(SECTION).clamp(1, SINGERS as i32) as usize, wheel: self.touch.wheel, turn: self.turn };
        self.turn = self.turn.wrapping_add(1);
        let mut active = 0;
        for i in 0..VOICES {
            if !self.voices[i].active() {
                continue;
            }
            let ends = late.iter().flatten().any(|e| matches!(e, VoiceEvent::Start { voice, .. } if *voice == i));
            let v = &mut self.voices[i];
            let held = self.held[(v.key & 127) as usize];
            let gain = if ends { 0.0 } else { self.alloc.gain(i) };
            // The allocator already has the pitch of the new note.
            let pitch = if ends { v.pitch } else { self.alloc.pitch(i) };
            v.render(c, &k, &self.touch, held, pitch, gain, l, r);
            active += 1;
            // Handed over means taken, even if the old note died away at this very moment.
            if !v.active() && !ends {
                self.alloc.voice_finished(i);
            }
        }
        for e in late.into_iter().flatten() {
            self.apply(e, c);
        }

        // --- Room and level. ---
        let room = c.get(ROOM);
        if active > 0 {
            self.ring = 5.0 * self.sr;
        }
        if room > 0.0 && self.ring > 0.0 {
            self.plate.set(1.1 + 1.7 * room, 14.0, 9000.0, 5200.0, 0.4);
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
        let s = &v.shown;
        c.viz.set(0, if active > 0 { s.hz } else { 0.0 });
        c.viz.set(1, active as f32);
        c.viz.set(2, if v.active() { v.level() } else { 0.0 });
        c.viz.set(3, s.length);
        c.viz.set(4, s.nose);
        let f = tract::targets(v.mouth.0, v.mouth.1);
        c.viz.set(5, f[0] * tract::L0 / s.length);
        c.viz.set(6, f[1] * tract::L0 / s.length);
        for (i, a) in s.area.iter().enumerate() {
            c.viz.set_curve(0, i, *a);
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "vowel",
        name: "Vowel",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Singing voices with a throat you can shape",
        guide: "Use Vowel for choirs, solo voices, hums and talking leads. Tongue and Mouth choose the vowel: oo is 0/0, ee 100/0, ah 10/100, oh 0/50. Tension makes the voice soft or pressed, Breath adds air. Set Throat for the kind of person (14 cm woman, 17 cm man) and Singers for a soloist (1) or a section (3 to 4). It is played by pressure: Sing out opens the mouth and firms the voice as you push, Swell makes the finger the volume. Slide moves the tongue, so a pad can talk. For lines set Play to Solo with overlapping notes. Begins with adds consonants; M and L are gentle, D is firm, Varied makes nonsense syllables. Up to eight notes of four singers.",
        params: PARAMS,
        presets: &[
            Preset { name: "Evening choir", desc: "Warm section of four on ah and oh, for slow chords", values: &[("singers", 4.0), ("tongue", 0.12), ("mouth", 0.6), ("tension", 0.35), ("breath", 0.3), ("attack", 90.0), ("release", 500.0), ("vibrato", 22.0), ("looseness", 0.55), ("room", 0.45), ("spread", 0.9)] },
            Preset { name: "Soprano line", desc: "Trained solo voice with ring; overlap notes to slide", values: &[("singers", 1.0), ("tongue", 0.2), ("mouth", 0.75), ("size", 14.0), ("tension", 0.55), ("breath", 0.12), ("ring", 0.75), ("vibrato", 45.0), ("play", 1.0), ("glide", 90.0), ("room", 0.4)] },
            Preset { name: "Hum", desc: "Closed lips; press and the mouth opens into a full voice", values: &[("singers", 3.0), ("tongue", 0.1), ("mouth", 0.0), ("nose", 1.0), ("tension", 0.4), ("breath", 0.1), ("attack", 60.0), ("release", 500.0), ("press", 1.0)] },
            Preset { name: "Finger swell", desc: "Soft until you press; the finger is the breath", values: &[("press_to", 3.0), ("press", 0.8), ("singers", 3.0), ("tongue", 0.05), ("mouth", 0.7), ("attack", 20.0), ("release", 700.0), ("room", 0.5), ("vibrato", 30.0)] },
            Preset { name: "Nonsense syllables", desc: "Da na ya la: a different consonant on every note", values: &[("consonant", 10.0), ("singers", 2.0), ("tongue", 0.35), ("mouth", 0.8), ("tension", 0.55), ("breath", 0.15), ("attack", 8.0), ("release", 120.0), ("consonant_time", 90.0), ("room", 0.15), ("level", -2.0)] },
            Preset { name: "Robot monk", desc: "Machine-straight bass drone; slide for overtone vowels", values: &[("singers", 1.0), ("size", 20.0), ("tension", 0.85), ("breath", 0.0), ("vibrato", 0.0), ("looseness", 0.0), ("tongue", 0.0), ("mouth", 0.2), ("ring", 0.9), ("slide", 1.0), ("room", 0.35)] },
            Preset { name: "Whisper", desc: "Almost only air, shaped by the vowel; pads and transitions", values: &[("breath", 1.0), ("tension", 0.1), ("singers", 4.0), ("tongue", 0.6), ("mouth", 0.5), ("attack", 200.0), ("release", 900.0), ("room", 0.55)] },
            Preset { name: "Talking lead", desc: "Pressed solo voice that says wah when you push", values: &[("singers", 1.0), ("play", 1.0), ("glide", 50.0), ("tongue", 0.0), ("mouth", 0.05), ("tension", 0.75), ("breath", 0.0), ("press", 1.0), ("slide", 1.0), ("consonant", 4.0), ("consonant_time", 140.0), ("room", 0.12), ("vibrato", 15.0), ("level", 6.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch", unit: "Hz", desc: "Pitch of the newest note, 0 when silent." },
            MeterSpec { slot: 1, id: "voices", unit: "", desc: "Notes sounding now." },
            MeterSpec { slot: 5, id: "first_resonance", unit: "Hz", desc: "First resonance of the throat. Low is oo or ee, high is ah." },
            MeterSpec { slot: 6, id: "second_resonance", unit: "Hz", desc: "Second resonance. Low is oo or ah, high is ee." },
        ],
        sidechain: false,
        new: || Box::new(Vowel::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
