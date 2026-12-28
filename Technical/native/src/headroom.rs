//! Chord headroom for the instruments that exceeded full scale in the dense
//! performance test. Count expanded voices including pedal tails. A mode replay
//! can repeat a key-on without adding another sounding pitch.
use ct_core::Note;

#[derive(Default)]
pub struct Headroom {
    down: [u128; 16],
    sustained: [u128; 16],
    pedal: [bool; 16],
    target: f32,
    gain: f32,
    increment: f32,
    remaining: usize,
}

impl Headroom {
    pub fn new() -> Self {
        Self {
            gain: 1.,
            target: 1.,
            ..Self::default()
        }
    }

    fn track(&mut self, notes: &[Note], sr: f32) {
        let mut changed = false;
        for &event in notes {
            match event {
                Note::On { key, ch, .. } => {
                    let k = 1u128 << (key & 127);
                    self.down[(ch & 15) as usize] |= k;
                    self.sustained[(ch & 15) as usize] &= !k;
                }
                Note::Off { key, ch, .. } => {
                    let i = (ch & 15) as usize;
                    let k = 1u128 << (key & 127);
                    if self.pedal[i] || self.pedal[0] {
                        self.sustained[i] |= self.down[i] & k;
                    }
                    self.down[i] &= !k;
                }
                Note::Cc { cc: 64, ch, v } => {
                    self.pedal[(ch & 15) as usize] = v >= 0.5;
                    if !self.pedal[0] {
                        for (mask, &held) in self.sustained.iter_mut().zip(&self.pedal) {
                            if !held {
                                *mask = 0;
                            }
                        }
                    }
                }
                Note::AllOff | Note::SoundOff => {
                    self.down.fill(0);
                    self.sustained.fill(0);
                    self.pedal.fill(false);
                }
                _ => continue,
            }
            changed = true;
        }
        if changed {
            let n = self
                .down
                .iter()
                .zip(&self.sustained)
                .map(|(a, b)| (a | b).count_ones())
                .sum::<u32>();
            let target = (n.clamp(4, 32) as f32 / 4.).powf(-0.35);
            if target != self.target {
                self.target = target;
                self.remaining = (sr * 0.030).round().max(1.) as usize;
                self.increment = (target - self.gain) / self.remaining as f32;
            }
        }
    }

    pub fn apply(&mut self, notes: &[Note], sr: f32, left: &mut [f32], right: &mut [f32]) {
        self.track(notes, sr);
        for (a, b) in left.iter_mut().zip(right) {
            if self.remaining > 0 {
                self.remaining -= 1;
                self.gain += self.increment;
                if self.remaining == 0 {
                    self.gain = self.target;
                }
            }
            let mut gain = self.gain;
            // Stereo-linked, slope one at the knee. No delay and no independent
            // left/right clipping. This bounds sample peaks, not true peaks.
            let peak = a.abs().max(b.abs()) * gain;
            if peak > 0.90 {
                gain *= (0.90 + 0.09 * ((peak - 0.90) / 0.09).tanh()) / peak;
            }
            *a *= gain;
            *b *= gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn attack(key: u8) -> Note {
        Note::On { key, ch: 2, vel: 1. }
    }
    #[test]
    fn transparent_for_small_chords_then_ramps_and_honours_the_pedal() {
        let mut h = Headroom::new();
        let mut l = [0.75; 1440];
        let mut r = [-0.125; 1440];
        h.apply(
            &[attack(60), attack(64), attack(67), attack(71)],
            48000.,
            &mut l,
            &mut r,
        );
        assert_eq!(l, [0.75; 1440]);
        assert_eq!(r, [-0.125; 1440]);
        h.apply(
            &[attack(72), attack(73), attack(74), attack(75), attack(75)],
            48000.,
            &mut l,
            &mut r,
        );
        assert!(l.windows(2).all(|w| w[0] > w[1]));
        assert!((h.gain - 2f32.powf(-0.35)).abs() < 1e-6);
        let gain = h.gain;
        h.apply(
            &[
                Note::Cc { cc: 64, ch: 0, v: 1. },
                Note::Off {
                    key: 72,
                    ch: 2,
                    vel: 0.,
                },
            ],
            48000.,
            &mut l,
            &mut r,
        );
        assert_eq!(gain, h.gain);
        h.apply(&[Note::Cc { cc: 64, ch: 0, v: 0. }], 48000., &mut l, &mut r);
        assert!(h.gain > gain);
        h.apply(&[Note::AllOff], 48000., &mut l, &mut r);
        assert_eq!(h.gain, 1.);
    }

    #[test]
    fn stereo_knee_preserves_balance_and_bounds_sample_peaks() {
        let mut h = Headroom::new();
        let mut left = [0.9, 0.91, 1.2, -1.71, 4.];
        let mut right = left.map(|x| -0.25 * x);
        h.apply(&[], 44100., &mut left, &mut right);
        assert_eq!(left[0], 0.9);
        for (l, r) in left.into_iter().zip(right) {
            assert!(l.abs() <= 0.990001 && l.abs() >= 0.9);
            assert_eq!(r, l * (-0.25));
        }
    }
}
