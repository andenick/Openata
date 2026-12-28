//! Brings two channels from two or four times the host's rate down to it.
//!
//! The filters are those of [`Oversampler`](super::Oversampler) in its low-latency setting, but only
//! their way down: a synth has nothing to send up, and the way up costs as much. Both channels go
//! through together.

type Pair = [f64; 2];

/// A chain of allpass sections. Each remembers its last output, which is the next one's last input.
#[derive(Clone, Copy)]
struct Chain<const N: usize> {
    c: [f64; N],
    first: Pair,
    last: [Pair; N],
}
impl<const N: usize> Chain<N> {
    const fn new(c: [f64; N]) -> Self {
        Self { c, first: [0.0; 2], last: [[0.0; 2]; N] }
    }
    #[inline]
    fn tick(&mut self, x: Pair) -> Pair {
        let (mut v, mut before) = (x, self.first);
        self.first = x;
        for (c, last) in self.c.iter().zip(&mut self.last) {
            let y = [c * (v[0] - last[0]) + before[0], c * (v[1] - last[1]) + before[1]];
            before = *last;
            *last = y;
            v = y;
        }
        v
    }
    /// At low frequencies, in samples of this chain.
    fn delay(&self) -> f64 {
        self.c.iter().map(|c| (1.0 - c) / (1.0 + c)).sum()
    }
}

/// Halfband low-pass made of two chains, keeping every other sample.
#[derive(Clone, Copy)]
struct Half<const A: usize, const B: usize> {
    a: Chain<A>,
    b: Chain<B>,
}
impl<const A: usize, const B: usize> Half<A, B> {
    #[inline]
    fn tick(&mut self, x: Pair, y: Pair) -> Pair {
        let (v, w) = (self.a.tick(y), self.b.tick(x));
        [0.5 * (v[0] + w[0]), 0.5 * (v[1] + w[1])]
    }
    /// In samples after the halving.
    fn delay(&self) -> f64 {
        0.5 * (self.a.delay() + 0.5 + self.b.delay())
    }
}

/// Two channels from `factor` times the host's rate down to it.
///
/// Elliptic designs after R. Valenzuela and A. Constantinides (IEE Proc. G, 1983): the first stops
/// from 0.5465 of the host's rate at 90 dB, the second only has to protect what the first keeps.
#[derive(Clone, Copy)]
pub struct Down {
    factor: usize,
    fine: Half<5, 4>,
    coarse: Half<2, 2>,
    /// Last sample of the bus at twice the rate.
    late: Pair,
}
impl Down {
    /// `factor` 1, 2 or 4.
    pub fn new(factor: usize) -> Self {
        Self {
            factor,
            late: [0.0; 2],
            fine: Half {
                a: Chain::new([0.030051018909320482, 0.23387657814281787, 0.508038348331701, 0.749214858809046, 0.950068699323503]),
                b: Chain::new([0.11359936280478435, 0.37090918302285475, 0.6352259927366584, 0.8521321046982198]),
            },
            coarse: Half { a: Chain::new([0.04494128238611239, 0.4053376861137375]), b: Chain::new([0.178824723259975, 0.7535321475706392]) },
        }
    }
    /// Silence in all filters.
    pub fn reset(&mut self) {
        *self = Self::new(self.factor);
    }
    /// Delay at low frequencies from the first of `factor` samples, in samples at the host's rate.
    pub fn latency(&self) -> usize {
        let late = match self.factor {
            1 => 0.0,
            2 => self.fine.delay(),
            _ => self.fine.delay() + 0.5 * self.coarse.delay(),
        };
        (late - 1.0 + 1.0 / self.factor as f64).round() as usize
    }
    /// Empty `bus`, which holds `factor` samples for each of `l` and `r`.
    pub fn run<const M: usize>(&mut self, bus: &mut [[f32; M]; 2], l: &mut [f32], r: &mut [f32]) {
        let f = self.factor;
        let n = l.len() * f;
        let [a, b] = bus;
        let (a, b) = (&mut a[..n], &mut b[..n]);
        for ((x, y), (l, r)) in a.chunks_exact(f).zip(b.chunks_exact(f)).zip(l.iter_mut().zip(r)) {
            let at = |k: usize| [x[k] as f64, y[k] as f64];
            let out = match f {
                1 => at(0),
                2 => self.fine.tick(at(0), at(1)),
                _ => {
                    let (p, q) = (self.coarse.tick(at(0), at(1)), self.coarse.tick(at(2), at(3)));
                    self.fine.tick(p, q)
                }
            };
            (*l, *r) = (out[0] as f32, out[1] as f32);
        }
        a.fill(0.0);
        b.fill(0.0);
    }
    /// How many samples of `half` in [`Self::run_two`] its signal has to run ahead of the other.
    pub fn lead(&self) -> f64 {
        self.coarse.delay() - 1.0
    }
    /// For factor 4: empty `bus` and also `half`, which holds only two samples for each of `l`: enough
    /// for a voice without much treble, and half the work. Without `bus` only `half` is read.
    pub fn run_two<const M: usize>(&mut self, bus: Option<&mut [[f32; M]; 2]>, half: &mut [[f32; M]; 2], l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let mut mid = [[0.0f64; 2]; 64];
        if let Some(bus) = bus {
            for (k, m) in mid[..2 * n].iter_mut().enumerate() {
                let at = |j: usize| [bus[0][j] as f64, bus[1][j] as f64];
                *m = self.coarse.tick(at(2 * k), at(2 * k + 1));
            }
            bus.iter_mut().for_each(|b| b[..4 * n].fill(0.0));
        }
        for (i, (l, r)) in l.iter_mut().zip(r).enumerate() {
            let at = |j: usize| [half[0][j] as f64, half[1][j] as f64];
            let (a, b, late) = (mid[2 * i], mid[2 * i + 1], self.late);
            let now = at(2 * i);
            self.late = at(2 * i + 1);
            let out = self.fine.tick([a[0] + late[0], a[1] + late[1]], [b[0] + now[0], b[1] + now[1]]);
            (*l, *r) = (out[0] as f32, out[1] as f32);
        }
        half.iter_mut().for_each(|b| b[..2 * n].fill(0.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{OversamplePhase, Oversampler};
    use crate::util::Rng;

    /// The same samples as the shared filter, and a delay that is as long as it says.
    #[test]
    fn goes_down_like_the_shared_filter() {
        for f in [2, 4] {
            let mut rng = Rng::new(5);
            let mut o = [Oversampler::new(), Oversampler::new()];
            o.iter_mut().for_each(|o| o.prepare(48_000.0, f, OversamplePhase::LowLatency));
            let (mut d, mut worst) = (Down::new(f), 0.0f32);
            for _ in 0..200 {
                let mut bus = [[0.0f32; 128]; 2];
                bus.iter_mut().flat_map(|b| &mut b[..32 * f]).for_each(|v| *v = rng.bipolar());
                let want: Vec<[f32; 2]> = (0..32)
                    .map(|i| {
                        [0, 1].map(|ch| {
                            let mut k = i * f;
                            o[ch].tick(0.0, |_| {
                                k += 1;
                                bus[ch][k - 1]
                            })
                        })
                    })
                    .collect();
                let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
                d.run(&mut bus, &mut l, &mut r);
                for (i, w) in want.iter().enumerate() {
                    worst = worst.max((l[i] - w[0]).abs()).max((r[i] - w[1]).abs());
                }
            }
            // A slow ramp comes out late by the delay.
            let mut d = Down::new(f);
            let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
            for k in 0..20 {
                let mut bus = [[0.0f32; 128]; 2];
                (0..32 * f).for_each(|i| bus[0][i] = (k * 32) as f32 + i as f32 / f as f32);
                d.run(&mut bus, &mut l, &mut r);
            }
            let late = 639.0 - l[31];
            println!("factor {f}: {worst:.1e} from the shared filter, {late:.2} samples late, {} reported", d.latency());
            assert!(worst < 1e-5 && (late - d.latency() as f32).abs() < 0.6);
        }
    }
    /// A sine on either bus comes out the same.
    #[test]
    fn both_buses_line_up() {
        let mut d = [Down::new(4), Down::new(4)];
        let lead = d[0].lead();
        let wave = |t: f64| (std::f64::consts::TAU * 0.02 * t).sin() as f32;
        let mut worst = 0.0f32;
        for c in 0..40 {
            let (mut full, mut half) = ([[0.0f32; 128]; 2], [[0.0f32; 128]; 2]);
            (0..128).for_each(|i| full[0][i] = wave(c as f64 * 32.0 + (i + 1) as f64 / 4.0));
            (0..64).for_each(|i| half[0][i] = wave(c as f64 * 32.0 + (i as f64 + 1.0 - lead) / 2.0));
            let mut out = [[0.0f32; 32]; 2];
            let mut other = [0.0f32; 32];
            let [a, b] = &mut out;
            d[0].run_two(Some(&mut full), &mut [[0.0; 128]; 2], a, &mut other);
            d[1].run_two(None, &mut half, b, &mut other);
            if c > 20 {
                worst = a.iter().zip(b).fold(worst, |w, (a, b)| w.max((a - *b).abs()));
            }
        }
        println!("a sine of 960 Hz differs by {worst:.1e} between the buses");
        assert!(worst < 1e-3);
    }
}
