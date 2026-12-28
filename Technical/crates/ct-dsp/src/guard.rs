//! Ceilings without delay, for instruments that many hard notes can drive past full scale.

use crate::util::fast_tanh;

const KNEE: f32 = 0.6;

/// Up to 0.6 of full scale nothing is touched; above that the level bends towards 0.94, half a decibel
/// under full scale. The gain follows the peaks and not the wave, so a held chord is turned down and not
/// bent out of shape. A sudden peak is met by a step in the gain, which sounds a little harder than
/// [`ChunkGuard`].
pub struct Guard {
    /// Loudest recent sample of either side.
    peak: f32,
    /// Samples to keep it before letting go: longer than half a period of the lowest notes.
    wait: u32,
    hold: u32,
    fall: f32,
}
impl Guard {
    /// Lets everything through until the first peak.
    pub fn new() -> Self {
        Self { peak: 0.0, wait: 0, hold: 0, fall: 1.0 }
    }
    /// Call before the first `tick`.
    pub fn prepare(&mut self, sr: f32) {
        self.hold = (0.015 * sr) as u32;
        self.fall = (-1.0 / (0.2 * sr)).exp();
        self.reset();
    }
    /// Forget the peaks.
    pub fn reset(&mut self) {
        (self.peak, self.wait) = (0.0, 0);
    }
    /// One sample of both sides.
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
        let room = 0.94 - KNEE;
        let g = (KNEE + room * fast_tanh((self.peak - KNEE) / room)) / self.peak;
        (l * g, r * g)
    }
}

const TOP: f32 = 0.88;

/// Below 0.6 of full scale (-4.4 dBFS) nothing is touched. Above, the level is ridden down so that the
/// loudest swing nears -1.1 dBFS, and comes back over a sixth of a second. It looks at a whole chunk and
/// is down by the time the peak is there. Only the first swing of a sudden blow can still get past, and
/// that is rounded off.
pub struct ChunkGuard {
    gain: f32,
    /// The loudest swing lately, and samples since.
    top: f32,
    age: f32,
}
impl ChunkGuard {
    /// Lets everything through until the first peak. A new one takes the place of a reset.
    pub const fn new() -> Self {
        Self { gain: 1.0, top: 0.0, age: 0.0 }
    }
    /// One chunk of both sides, best 32 samples.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], sr: f32) {
        let n = l.len();
        let (mut peak, mut at) = (0.0f32, 0);
        for (i, (a, b)) in l.iter().zip(r.iter()).enumerate() {
            let x = a.abs().max(b.abs());
            if x > peak {
                (peak, at) = (x, i);
            }
        }
        self.age += n as f32;
        // Wait two swings of a low note before letting go, or the gain would follow the wave itself.
        if self.age > 0.03 * sr {
            self.top *= (-(n as f32) / (0.15 * sr)).exp();
        }
        if peak >= self.top {
            (self.top, self.age) = (peak, 0.0);
        }
        let room = TOP - KNEE;
        let want = if self.top <= KNEE { 1.0 } else { (KNEE + room * (1.0 - (-(self.top - KNEE) / room).exp())) / self.top };
        if want == 1.0 && self.gain == 1.0 {
            return;
        }
        // Down by the time the peak is there, up over the whole chunk.
        let ramp = if want < self.gain { at.clamp(8, n.max(8)) } else { n };
        let step = (want - self.gain) / ramp as f32;
        for (i, (a, b)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
            if i < ramp {
                self.gain += step;
            }
            (*a, *b) = (round(*a * self.gain), round(*b * self.gain));
        }
        if ramp <= n {
            self.gain = want;
        }
    }
}

/// Straight up to -1.1 dBFS, then bends towards 0.
#[inline]
fn round(x: f32) -> f32 {
    let a = x.abs();
    if a <= TOP { x } else { (TOP + (1.0 - TOP) * fast_tanh((a - TOP) / (1.0 - TOP))).copysign(x) }
}
