//! What the player's fingers do after the key went down. Works the same for Push pads (polyphonic
//! or MPE), MPE keyboards, ordinary channel aftertouch and hosts with per-note expression.

use crate::Note;

/// Keeps the latest bend, pressure and slide for every key. Feed it every note event.
pub struct Touch {
    key_bend: [f32; 128],
    key_press: [f32; 128],
    key_slide: [f32; 128],
    /// Channel each key was played on.
    chan: [u8; 128],
    ch_bend: [f32; 16],
    ch_press: [f32; 16],
    ch_slide: [f32; 16],
    pub wheel: f32,
}
impl Default for Touch {
    fn default() -> Self {
        Self {
            key_bend: [0.0; 128],
            key_press: [0.0; 128],
            key_slide: [0.0; 128],
            chan: [0; 128],
            ch_bend: [0.0; 16],
            ch_press: [0.0; 16],
            ch_slide: [0.0; 16],
            wheel: 0.0,
        }
    }
}
impl Touch {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn note(&mut self, n: &Note) {
        let k = |key: u8| (key & 127) as usize;
        let c = |ch: u8| (ch & 15) as usize;
        match *n {
            Note::On { key, ch, .. } => {
                // A fresh note starts from a neutral finger; per-note values follow its note-on.
                self.key_bend[k(key)] = 0.0;
                self.key_press[k(key)] = 0.0;
                self.key_slide[k(key)] = 0.0;
                self.chan[k(key)] = ch & 15;
            }
            Note::Bend { semis, key: Some(i), .. } => self.key_bend[k(i)] = semis,
            Note::Bend { semis, ch, key: None } => self.ch_bend[c(ch)] = semis,
            Note::Pressure { v, key: Some(i), .. } => self.key_press[k(i)] = v,
            Note::Pressure { v, ch, key: None } => self.ch_press[c(ch)] = v,
            Note::Timbre { v, key: Some(i), .. } => self.key_slide[k(i)] = v,
            Note::Timbre { v, ch, key: None } => self.ch_slide[c(ch)] = v,
            Note::Cc { cc: 1, v, .. } => self.wheel = v,
            Note::AllOff => {
                self.key_press = [0.0; 128];
                self.ch_press = [0.0; 16];
            }
            Note::Off { .. } | Note::Cc { .. } | Note::SoundOff => {}
        }
    }
    fn both(&self, ch: &[f32; 16], key: u8) -> (f32, f32) {
        let c = self.chan[(key & 127) as usize] as usize;
        // Channel 0 is the MPE master and speaks for all.
        (if c > 0 { ch[c] } else { 0.0 }, ch[0])
    }
    /// Semitones, per note and channel together.
    pub fn bend(&self, key: u8) -> f32 {
        let (own, all) = self.both(&self.ch_bend, key);
        self.key_bend[(key & 127) as usize] + own + all
    }
    /// 0..=1.
    pub fn pressure(&self, key: u8) -> f32 {
        let (own, all) = self.both(&self.ch_press, key);
        self.key_press[(key & 127) as usize].max(own).max(all)
    }
    /// 0..=1, 0 until the player's controller sends any.
    pub fn slide(&self, key: u8) -> f32 {
        let (own, all) = self.both(&self.ch_slide, key);
        self.key_slide[(key & 127) as usize].max(own).max(all)
    }
}

/// One voice's view of [`Touch`], without steps. Keep one per voice.
#[derive(Clone, Copy, Default, Debug)]
pub struct Finger {
    pub bend: f32,
    pub pressure: f32,
    pub slide: f32,
}
impl Finger {
    /// Call when a voice starts, so that it does not inherit the last note's finger.
    pub fn start(&mut self, t: &Touch, key: u8) {
        // Bend jumps to where the finger is; pressure grows from nothing.
        *self = Self { bend: t.bend(key), pressure: 0.0, slide: t.slide(key) };
    }
    /// Call once per chunk of `n` samples. Bend settles in 3 ms, pressure and slide in 8 ms, which
    /// hides MIDI's 128 steps without feeling late. Keep calling with the same key while released:
    /// pass `held = false` to freeze pressure, so that a release does not dull the sound.
    pub fn follow(&mut self, t: &Touch, key: u8, held: bool, n: usize, sr: f32) {
        let k = |ms: f32| 1.0 - (-(n as f32) * 1000.0 / (ms * sr)).exp();
        self.bend += (t.bend(key) - self.bend) * k(3.0);
        if held {
            self.pressure += (t.pressure(key) - self.pressure) * k(8.0);
            self.slide += (t.slide(key) - self.slide) * k(8.0);
        }
    }
}
