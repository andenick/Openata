//! From a hand in the air to a note: a ramp that can turn into stairs.

/// Names and steps in semitones above the root. A voice without frets can sing the ones between
/// the keys too.
pub const SCALES: [(&str, &[f32]); 12] = [
    ("Chromatic", &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0]),
    ("Major", &[0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 11.0]),
    ("Minor", &[0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 10.0]),
    ("Dorian", &[0.0, 2.0, 3.0, 5.0, 7.0, 9.0, 10.0]),
    ("Mixolydian", &[0.0, 2.0, 4.0, 5.0, 7.0, 9.0, 10.0]),
    ("Harm minor", &[0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 11.0]),
    ("Penta major", &[0.0, 2.0, 4.0, 7.0, 9.0]),
    ("Penta minor", &[0.0, 3.0, 5.0, 7.0, 10.0]),
    ("Blues", &[0.0, 3.0, 5.0, 6.0, 7.0, 10.0]),
    ("Hijaz", &[0.0, 1.0, 4.0, 5.0, 7.0, 8.0, 10.0]),
    ("Rast", &[0.0, 2.0, 3.5, 5.0, 7.0, 9.0, 10.5]),
    ("Five equal", &[0.0, 2.4, 4.8, 7.2, 9.6]),
];

#[derive(Clone, Copy)]
pub struct Scale {
    pub steps: &'static [f32],
    pub root: f32,
}

impl Scale {
    pub fn new(root: usize, scale: usize) -> Self {
        Self { steps: SCALES[scale.min(SCALES.len() - 1)].1, root: root as f32 }
    }
    /// Pitch of step `k`, counted from the root below MIDI note 0.
    pub fn pitch(&self, k: i32) -> f32 {
        let n = self.steps.len() as i32;
        self.root + 12.0 * k.div_euclid(n) as f32 + self.steps[k.rem_euclid(n) as usize]
    }
    /// The step at or below `p`.
    pub fn below(&self, p: f32) -> i32 {
        let octave = ((p - self.root) / 12.0).floor();
        let rest = p - self.root - 12.0 * octave;
        let k = self.steps.iter().rposition(|s| *s <= rest + 1e-4).unwrap_or(0);
        octave as i32 * self.steps.len() as i32 + k as i32
    }
    /// `p` moved by `by` steps of the scale. Between two notes the distance glides along, so a
    /// second voice slides in parallel and still lands in the scale.
    pub fn along(&self, p: f32, by: i32) -> f32 {
        let k = self.below(p);
        let (a, b) = (self.pitch(k), self.pitch(k + 1));
        let t = ((p - a) / (b - a)).clamp(0.0, 1.0);
        let (x, y) = (self.pitch(k + by), self.pitch(k + by + 1));
        x + (y - x) * t
    }
    /// Pulls `p` towards the scale. `snap` 0 leaves it alone, 1 gives steps. `also` is a note that
    /// counts as part of the scale (the key held down), `last` is what came out before: with
    /// strong Snap it decides near the middle between two notes, so that a trembling hand does not
    /// flicker.
    pub fn snap(&self, p: f32, snap: f32, also: Option<f32>, last: Option<f32>) -> f32 {
        if snap <= 0.0 {
            return p;
        }
        let k = self.below(p);
        let (mut a, mut b) = (self.pitch(k), self.pitch(k + 1));
        if let Some(x) = also {
            if x <= p + 1e-4 && x > a {
                a = x;
            } else if x > p && x < b {
                b = x;
            }
        }
        let t = ((p - a) / (b - a)).clamp(0.0, 1.0);
        // Leaving a note takes a little more than half the way.
        let lean = match last {
            Some(x) => 0.10 * ((snap - 0.8) / 0.2).max(0.0) * if x - a < b - x { 1.0 } else { -1.0 },
            None => 0.0,
        };
        let mid = 0.5 + lean;
        let t = if t < mid { 0.5 * t / mid } else { 0.5 + 0.5 * (t - mid) / (1.0 - mid) };
        let t = if snap >= 0.995 {
            if t < 0.5 { 0.0 } else { 1.0 }
        } else {
            // Steeper and steeper in the middle, flatter and flatter at the notes.
            let power = 1.0 / (1.0 - snap);
            if t < 0.5 { 0.5 * (2.0 * t).powf(power) } else { 1.0 - 0.5 * (2.0 - 2.0 * t).powf(power) }
        };
        a + (b - a) * t
    }
}
