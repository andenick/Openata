//! The sequencer. Steps are read off the song's beat, never counted, so a pattern is always where
//! the song is, loops exactly and survives jumps. The first key down sounds at once; from then on
//! the grid takes over.

pub const STEPS: usize = 16;
const KEYS: usize = 6;

/// Semitones of each scale within an octave.
pub const SCALES: [(&str, &[i32]); 6] = [
    ("Every note", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
    ("Major", &[0, 2, 4, 5, 7, 9, 11]),
    ("Minor", &[0, 2, 3, 5, 7, 8, 10]),
    ("Major five", &[0, 2, 4, 7, 9]),
    ("Minor five", &[0, 3, 5, 7, 10]),
    ("Dorian", &[0, 2, 3, 5, 7, 9, 10]),
];
/// Nearest step of the scale, counted from the played key. Ties go down.
pub fn snap(semis: i32, scale: usize) -> i32 {
    let s = SCALES[scale.min(SCALES.len() - 1)].1;
    (0..12).flat_map(|d| [semis - d, semis + d]).find(|x| s.contains(&x.rem_euclid(12))).unwrap_or(semis)
}

/// The pattern as set by the knobs.
#[derive(Clone, Copy)]
pub struct Pattern {
    pub pitch: [i32; STEPS],
    pub gate: [f32; STEPS],
    pub accent: [f32; STEPS],
    pub length: usize,
    /// Length of a step in quarter notes.
    pub beats: f64,
    /// How late every second step is, as a share of half a step.
    pub swing: f64,
    pub repeats: u32,
}
impl Pattern {
    fn start(&self, k: i64) -> f64 {
        (k as f64 + if k & 1 == 1 { 0.5 * self.swing } else { 0.0 }) * self.beats
    }
    fn at(&self, beat: f64) -> i64 {
        let k = (beat / self.beats + 1e-9).floor() as i64;
        if beat + 1e-9 < self.start(k) { k - 1 } else { k }
    }
    pub fn index(&self, k: i64) -> usize {
        k.rem_euclid(self.length.max(1) as i64) as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Out {
    On { note: u8, from: u8, vel: f32 },
    Off { note: u8 },
}

pub struct Seq {
    /// Key and velocity.
    held: [(u8, f32); KEYS],
    count: usize,
    /// How many of them have a finger on them.
    down: usize,
    /// Step and repeat that last sounded.
    now: (i64, u32),
    fresh: bool,
    last_beat: f64,
    ringing: [u8; KEYS],
    rings: usize,
    off_at: f64,
}
impl Seq {
    pub fn new() -> Self {
        Self { held: [(0, 0.0); KEYS], count: 0, down: 0, now: (i64::MIN, 0), fresh: false, last_beat: 0.0, ringing: [0; KEYS], rings: 0, off_at: 0.0 }
    }
    pub fn is_running(&self) -> bool {
        self.count > 0
    }
    pub fn step(&self) -> i64 {
        self.now.0
    }
    pub fn on(&mut self, key: u8, vel: f32) {
        if self.down == 0 {
            // A new hand replaces what was latched.
            self.fresh |= self.count == 0;
            self.count = 0;
        }
        if let Some(i) = self.held[..self.count].iter().position(|h| h.0 == key) {
            self.held.copy_within(i + 1..self.count, i);
            self.count -= 1;
            self.down = self.down.saturating_sub(1);
        }
        if self.count == KEYS {
            self.held.copy_within(1.., 0);
            self.count -= 1;
            self.down -= 1;
        }
        self.held[self.count] = (key, vel);
        self.count += 1;
        self.down += 1;
    }
    pub fn off(&mut self, key: u8, latch: bool) {
        let Some(i) = self.held[..self.count].iter().position(|h| h.0 == key) else { return };
        self.down = self.down.saturating_sub(1);
        if !latch {
            self.held.copy_within(i + 1..self.count, i);
            self.count -= 1;
        }
    }
    /// The latch was let go: drop everything without a finger on it.
    pub fn unlatch(&mut self) {
        if self.down == 0 {
            self.count = 0;
        }
    }
    pub fn stop(&mut self) {
        (self.count, self.down) = (0, 0);
    }
    fn silence(&mut self, mut out: impl FnMut(Out)) {
        for &note in &self.ringing[..self.rings] {
            out(Out::Off { note });
        }
        self.rings = 0;
    }
    /// Call for every sample with its beat.
    #[inline]
    pub fn tick(&mut self, beat: f64, p: &Pattern, mut out: impl FnMut(Out)) {
        if self.count == 0 {
            if self.rings > 0 && (beat >= self.off_at || beat < self.last_beat) {
                self.silence(&mut out);
            }
            self.last_beat = beat;
            return;
        }
        let jumped = beat < self.last_beat || beat > self.last_beat + 0.05;
        self.last_beat = beat;
        let k = p.at(beat);
        let part = p.beats / p.repeats as f64;
        let into = beat - p.start(k);
        let sub = ((into / part) as u32).min(p.repeats - 1);
        if self.rings > 0 && (beat >= self.off_at || jumped) {
            self.silence(&mut out);
        }
        if (k, sub) == self.now && !self.fresh {
            return;
        }
        let i = p.index(k);
        // Landed in the middle of a step: wait for the next one, unless a finger just came down.
        let late = into - sub as f64 * part > 0.1 * part;
        let press = std::mem::take(&mut self.fresh);
        self.now = (k, sub);
        if (late && !press) || (p.gate[i] < 0.02 && !press) {
            return;
        }
        self.silence(&mut out);
        let gate = if p.gate[i] < 0.02 { 0.5 } else { p.gate[i] };
        let from = p.start(k) + sub as f64 * part;
        self.off_at = from + part * gate.min(1.0) as f64;
        if press && self.off_at < beat + 0.35 * part {
            self.off_at = beat + 0.35 * part;
        }
        for &(key, vel) in &self.held[..self.count] {
            let note = (key as i32 + p.pitch[i]).clamp(0, 127) as u8;
            let vel = (vel * (0.45 + 0.65 * p.accent[i]) * if sub > 0 { 0.8 } else { 1.0 }).clamp(0.05, 1.0);
            self.ringing[self.rings] = note;
            self.rings += 1;
            out(Out::On { note, from: key, vel });
        }
    }
}
