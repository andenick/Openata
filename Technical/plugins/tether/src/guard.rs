//! Keeps many hard notes together below full scale, without distorting them.
//!
//! Below -4.4 dBFS nothing is touched. Above, the level is ridden down so that the loudest swing
//! nears -1.1 dBFS, and comes back over a sixth of a second. Only the first swing of a sudden blow
//! can still get past, and that is rounded off. No delay is added.

const KNEE: f32 = 0.6;
const TOP: f32 = 0.88;

pub struct Guard {
    gain: f32,
    /// The loudest swing lately, and samples since.
    top: f32,
    age: f32,
}
impl Guard {
    pub const fn new() -> Self {
        Self { gain: 1.0, top: 0.0, age: 0.0 }
    }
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
    if a <= TOP { x } else { (TOP + (1.0 - TOP) * ct_dsp::util::fast_tanh((a - TOP) / (1.0 - TOP))).copysign(x) }
}
