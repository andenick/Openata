//! Keys, scales and intervals. Notes are MIDI numbers, C4 = 60.

pub const KEYS: &[&str] = &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
pub const SCALES: &[&str] = &["Major", "Minor", "Harm. minor", "Dorian", "Phrygian", "Lydian", "Mixolydian", "Parallel"];
const TABLE: [[i32; 7]; 8] = [
    [0, 2, 4, 5, 7, 9, 11],
    [0, 2, 3, 5, 7, 8, 10],
    [0, 2, 3, 5, 7, 8, 11],
    [0, 2, 3, 5, 7, 9, 10],
    [0, 1, 3, 5, 7, 8, 10],
    [0, 2, 4, 6, 7, 9, 11],
    [0, 2, 4, 5, 7, 9, 10],
    [0, 2, 4, 5, 7, 9, 11],
];
/// The last scale ignores the key: every voice keeps its distance in semitones.
pub const PARALLEL: usize = 7;

pub const INTERVALS: &[&str] = &["Off", "Octave down", "7th down", "6th down", "5th down", "4th down", "3rd down", "2nd down", "Unison", "2nd up", "3rd up", "4th up", "5th up", "6th up", "7th up", "Octave up", "10th up"];
/// Scale steps for an interval choice, None when off.
pub fn steps(choice: usize) -> Option<i32> {
    match choice {
        0 => None,
        16 => Some(9),
        k => Some(k as i32 - 8),
    }
}
pub fn choice(steps: i32) -> usize {
    match steps {
        9.. => 16,
        8 => 15,
        s => (s.max(-7) + 8) as usize,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Harmony {
    pub key: i32,
    pub scale: usize,
}
impl Harmony {
    /// Pitch of a scale step; step 0 is the key note in the lowest octave.
    pub fn note(self, step: i32) -> i32 {
        self.key + 12 * step.div_euclid(7) + TABLE[self.scale.min(7)][step.rem_euclid(7) as usize]
    }
    /// The scale step nearest to a pitch.
    pub fn nearest(self, pitch: f32) -> i32 {
        let guess = ((pitch - self.key as f32) * 7.0 / 12.0).floor() as i32;
        (guess - 1..=guess + 2).min_by(|a, b| (self.note(*a) as f32 - pitch).abs().total_cmp(&(self.note(*b) as f32 - pitch).abs())).unwrap_or(guess)
    }
    /// The note being sung: a scale step, or a plain semitone when voices run in parallel.
    /// `last` holds on until the pitch is clearly nearer to another one.
    pub fn lead(self, pitch: f32, last: i32) -> i32 {
        const HOLD: f32 = 0.15;
        if self.scale == PARALLEL {
            return if (pitch - last as f32).abs() < 0.5 + HOLD { last } else { pitch.round() as i32 };
        }
        let new = self.nearest(pitch);
        let far = |s: i32| (self.note(s) as f32 - pitch).abs();
        if (new - last).abs() == 1 && far(last) < far(new) + 2.0 * HOLD { last } else { new }
    }
    /// The lead note and the note `steps` away from it.
    pub fn pair(self, lead: i32, steps: i32) -> (i32, i32) {
        if self.scale == PARALLEL {
            let up = 12 * steps.div_euclid(7) + TABLE[0][steps.rem_euclid(7) as usize];
            // Downwards, count from the top so that a third down is a major third too.
            let down = -(12 * (-steps).div_euclid(7) + TABLE[0][(-steps).rem_euclid(7) as usize]);
            return (lead, lead + if steps < 0 { down } else { up });
        }
        (self.note(lead), self.note(lead + steps))
    }
}
pub fn name(note: i32) -> String {
    format!("{}{}", KEYS[note.rem_euclid(12) as usize], note.div_euclid(12) - 1)
}
