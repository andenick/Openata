//! A ceiling for hard hands. Up to 0.6 of full scale nothing is touched; above that the level bends towards
//! 0.94, half a decibel under full scale. The gain follows the peaks and not the wave, so a held chord is turned
//! down and not bent out of shape. No delay. The same file serves Partials, Vowel, Reed and Hearth.

use ct_dsp::util::fast_tanh;

const KNEE: f32 = 0.6;
pub const TOP: f32 = 0.94;

pub struct Guard {
    /// Loudest recent sample of either side.
    peak: f32,
    /// Samples to keep it before letting go: longer than half a period of the lowest notes.
    wait: u32,
    hold: u32,
    fall: f32,
}
impl Guard {
    pub fn new() -> Self {
        Self { peak: 0.0, wait: 0, hold: 0, fall: 1.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.hold = (0.015 * sr) as u32;
        self.fall = (-1.0 / (0.2 * sr)).exp();
        self.reset();
    }
    pub fn reset(&mut self) {
        (self.peak, self.wait) = (0.0, 0);
    }
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        let now = l.abs().max(r.abs());
        if now >= self.peak {
            (self.peak, self.wait) = (now, self.hold);
        } else if self.wait > 0 {
            self.wait -= 1;
        } else {
            self.peak *= self.fall;
        }
        if self.peak <= KNEE {
            return (l, r);
        }
        let room = TOP - KNEE;
        let g = (KNEE + room * fast_tanh((self.peak - KNEE) / room)) / self.peak;
        (l * g, r * g)
    }
}
