//! Which note each oscillator plays. The network is one instrument: held keys share its nodes.

use ct_core::Note;

/// Semitones for the nodes that are left over once every held key has one.
pub const VOICINGS: &[&str] = &["Unison", "Octaves", "Fifths", "Harmonics", "Minor", "Open ninth"];
pub const SPREAD: [[f32; 6]; 6] = [
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [0.0, -12.0, 12.0, 0.0, -12.0, 0.0],
    [0.0, -12.0, 7.02, 12.0, 0.0, 19.02],
    [0.0, 12.0, 19.02, -12.0, 24.0, 27.86],
    [0.0, 7.02, -12.0, 15.16, 12.0, 0.0],
    [0.0, 7.02, 14.04, -12.0, 0.0, 19.02],
];

pub struct Keys {
    /// Oldest first.
    list: [(u8, f32); 16],
    len: usize,
    /// Keys under a finger, which may be fewer than those sounding when Hold is on.
    down: [bool; 128],
    fingers: usize,
    pedal: bool,
    /// Seconds since the last key was let go.
    since: f32,
    /// The set of notes changed and nodes should be dealt again.
    pub deal: bool,
    /// A key was struck in this chunk, with this velocity.
    pub struck: Option<f32>,
    /// Nobody holds anything, by finger, pedal or Hold.
    pub open: bool,
}
impl Keys {
    pub fn new() -> Self {
        Self { list: [(60, 0.0); 16], len: 0, down: [false; 128], fingers: 0, pedal: false, since: 0.0, deal: false, struck: None, open: true }
    }
    pub fn notes(&self) -> &[(u8, f32)] {
        &self.list[..self.len]
    }
    pub fn note(&mut self, n: &Note) {
        match *n {
            Note::On { key, vel, .. } => {
                let k = (key & 127) as usize;
                // A new chord after everything was let go replaces the old one.
                if self.fingers == 0 {
                    self.len = 0;
                }
                if !self.down[k] {
                    self.fingers += 1;
                }
                self.down[k] = true;
                self.remove(key);
                if self.len == self.list.len() {
                    self.list.copy_within(1.., 0);
                    self.len -= 1;
                }
                self.list[self.len] = (key, vel);
                self.len += 1;
                (self.deal, self.open, self.struck) = (true, false, Some(vel));
            }
            Note::Off { key, .. } => {
                let k = (key & 127) as usize;
                if self.down[k] {
                    self.down[k] = false;
                    self.fingers -= 1;
                    self.since = 0.0;
                }
            }
            Note::Cc { cc: 64, v, .. } => self.pedal = v >= 0.5,
            Note::AllOff => {
                self.down = [false; 128];
                self.fingers = 0;
                self.pedal = false;
                self.open = true;
            }
            _ => {}
        }
    }
    fn remove(&mut self, key: u8) {
        if let Some(i) = self.notes().iter().position(|n| n.0 == key) {
            self.list.copy_within(i + 1..self.len, i);
            self.len -= 1;
        }
    }
    pub fn advance(&mut self, dt: f32, hold: bool) {
        self.since += dt;
        if hold || self.pedal {
            return;
        }
        if self.fingers == 0 {
            // The chord stays as it was while it fades.
            self.open = true;
        } else if self.since > 0.08 {
            // Fingers rarely lift together, so nodes move to the remaining keys only after a while.
            let mut i = 0;
            while i < self.len {
                let key = self.list[i].0;
                if self.down[(key & 127) as usize] {
                    i += 1;
                } else {
                    self.remove(key);
                    self.deal = true;
                }
            }
        }
    }
    /// Key, velocity and extra semitones for node `i` of `n`.
    pub fn node(&self, i: usize, n: usize, voicing: usize) -> (u8, f32, f32) {
        let used = self.len.clamp(1, n.max(1));
        let first = self.len.saturating_sub(used);
        let (key, vel) = self.list[first + i % used];
        (key, vel, SPREAD[voicing % 6][(i / used) % 6])
    }
}
