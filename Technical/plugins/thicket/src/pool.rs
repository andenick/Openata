//! Keys to voices, once per chunk: allocation, glide, steal fades and the player's fingers.

use ct_core::{Finger, Note, Touch};
use ct_dsp::synth::{StartKind, VoiceAllocator, VoiceEvent, VoiceMode};

pub const VOICES: usize = 8;

pub struct Pool {
    pub va: VoiceAllocator<VOICES>,
    pub touch: Touch,
    pub finger: [Finger; VOICES],
    key: [u8; VOICES],
    /// Keys that are really down (the pedal does not count): their fingers still speak.
    keys: [bool; 128],
    /// MIDI pitch at the end of this chunk, glide and bend included.
    pub pitch: [f32; VOICES],
    /// Steal fade at the start and end of this chunk.
    pub fade: [(f32, f32); VOICES],
    /// All sound off was received: end quickly.
    pub choke: bool,
}

impl Pool {
    pub fn new() -> Self {
        Self {
            va: VoiceAllocator::new(),
            touch: Touch::default(),
            finger: [Finger::default(); VOICES],
            key: [60; VOICES],
            keys: [false; 128],
            pitch: [60.0; VOICES],
            fade: [(1.0, 1.0); VOICES],
            choke: false,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        *self = Self::new();
        self.va.prepare(sr);
    }
    pub fn set_mode(&mut self, mode: usize, glide_ms: f32) {
        self.va.set_mode([VoiceMode::Poly, VoiceMode::Mono, VoiceMode::Legato][mode.min(2)]);
        self.va.set_glide_ms(if glide_ms < 1.0 { 0.0 } else { glide_ms });
    }
    /// Take the notes of this chunk and tell `act` which voices start and stop.
    pub fn begin(&mut self, notes: &[Note], n: usize, sr: f32, mut act: impl FnMut(VoiceEvent)) {
        self.drain(&mut act);
        for note in notes {
            self.touch.note(note);
            match *note {
                Note::On { key, vel, .. } => {
                    self.choke = false;
                    self.keys[key as usize & 127] = true;
                    self.va.note_on(key, vel);
                }
                Note::Off { key, .. } => {
                    self.va.note_off(key);
                    self.keys[key as usize & 127] = false;
                }
                Note::Cc { cc: 64, v, .. } => self.va.set_pedal(v >= 0.5),
                Note::AllOff => {
                    self.va.all_notes_off();
                    self.keys = [false; 128];
                    self.choke = true;
                }
                _ => {}
            }
            self.drain(&mut act);
        }
        for v in 0..VOICES {
            self.fade[v].0 = self.va.gain(v);
        }
        for _ in 0..n {
            self.va.tick();
        }
        for v in 0..VOICES {
            // A gain that grew means a stolen voice was handed over inside this chunk; the new note
            // starts with the next one, so the old one only has to finish fading.
            let g = self.va.gain(v);
            let handed = g > self.fade[v].0;
            self.fade[v].1 = if handed { 0.0 } else { g };
            if self.va.is_active(v) && !handed {
                self.finger[v].follow(&self.touch, self.key[v], self.keys[self.key[v] as usize & 127], n, sr);
                self.pitch[v] = self.va.pitch(v) + self.finger[v].bend;
            }
        }
    }
    /// The voice has become silent. A voice that was just handed over already belongs to its new note, which has yet
    /// to start: calling it free would leave that note without a voice.
    pub fn finished(&mut self, voice: usize) {
        if self.fade[voice].1 > 0.0 {
            self.va.voice_finished(voice);
        }
    }
    fn drain(&mut self, act: &mut impl FnMut(VoiceEvent)) {
        while let Some(e) = self.va.next_event() {
            if let VoiceEvent::Start { voice, note, kind, .. } = e {
                self.key[voice] = note;
                if kind != StartKind::Legato {
                    let pressure = self.finger[voice].pressure;
                    self.finger[voice].start(&self.touch, note);
                    if kind == StartKind::Retrigger {
                        // The voice still sounds, so let the old pressure glide away.
                        self.finger[voice].pressure = pressure;
                    }
                }
            }
            act(e);
        }
    }
}
