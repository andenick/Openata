//! Six ways to bend a wave. Every one runs per channel inside the oversampler; the picture runs the
//! same code on a test tone.

use ct_dsp::shape::{Adaa1, Shaper};

pub const NAMES: &[&str] = &["Smooth", "Tube", "Iron", "Diode", "Fuzz", "Fold"];
pub const SMOOTH: usize = 0;
pub const TUBE: usize = 1;
pub const IRON: usize = 2;
pub const DIODE: usize = 3;
pub const FUZZ: usize = 4;
pub const FOLD: usize = 5;

/// Memoryless curves with slope 1 at rest and known antiderivatives.
#[derive(Clone, Copy, PartialEq)]
enum Curve {
    /// `x / sqrt(1 + x^2)`.
    Round,
    /// Hard on top (a grid that starts to conduct), long and soft below (a valve running out of
    /// current). The kink in curvature at rest gives an octave that grows with level.
    Triode,
    /// `asinh(2x) / 2`: the voltage across a diode pair. Bends early, never goes flat.
    Asinh,
    /// Two rails that are not the same distance away.
    Rails,
    Sine,
}
const TOP: f64 = 1.3;
const LOW_RAIL: f64 = -0.62;

impl Shaper for Curve {
    #[inline]
    fn f(&self, x: f64) -> f64 {
        match self {
            Self::Round => x / (1.0 + x * x).sqrt(),
            Self::Triode if x >= 0.0 => (TOP * x).tanh() / TOP,
            Self::Triode => x / (1.0 - x),
            Self::Asinh => 0.5 * (2.0 * x).asinh(),
            Self::Rails => x.clamp(LOW_RAIL, 1.0),
            Self::Sine => x.sin(),
        }
    }
    #[inline]
    fn ad(&self, x: f64) -> f64 {
        match self {
            Self::Round => (1.0 + x * x).sqrt(),
            Self::Triode if x >= 0.0 => {
                let a = TOP * x;
                (a + (-2.0 * a).exp().ln_1p() - std::f64::consts::LN_2) / (TOP * TOP)
            }
            Self::Triode => -x - (-x).ln_1p(),
            Self::Asinh => {
                let u = 2.0 * x;
                0.25 * (u * u.asinh() - (1.0 + u * u).sqrt())
            }
            Self::Rails if x > 1.0 => x - 0.5,
            Self::Rails if x < LOW_RAIL => LOW_RAIL * (x - 0.5 * LOW_RAIL),
            Self::Rails => 0.5 * x * x,
            Self::Sine => -x.cos(),
        }
    }
    /// Only the rails have corners.
    #[inline]
    fn near(&self) -> f64 {
        if *self == Self::Rails { 1e-4 } else { 0.01 }
    }
}

/// The gain in front of the curve. Folding gets busy much sooner than clipping does, so its knob is
/// geared down.
pub fn gain(kind: usize, drive_db: f32) -> f32 {
    let db = if kind == FOLD { drive_db * 0.62 } else { drive_db };
    10f32.powf(db / 20.0)
}

#[derive(Clone)]
pub struct Core {
    kind: usize,
    a: Adaa1<Curve>,
    b: Adaa1<Curve>,
    env: f32,
    up: f32,
    down: f32,
    lp: [f32; 2],
    k_lp: [f32; 2],
    flux: f32,
    k_flux: f32,
    /// Treble loss between the two fuzz stages.
    k_soft: f32,
    k_leak: f32,
    /// Output at rest for the bias in `.0`, taken off so that silence stays silent.
    rest: (f32, f32),
}

/// The diode stage hears the bass 12 dB quieter than the middle, and gives it back afterwards.
const SHELF: f32 = 0.75;

impl Core {
    pub fn new(sr: f32) -> Self {
        let mut c = Self {
            kind: SMOOTH,
            a: Adaa1::new(Curve::Round),
            b: Adaa1::new(Curve::Round),
            env: 0.0,
            up: 0.0,
            down: 0.0,
            lp: [0.0; 2],
            k_lp: [0.0; 2],
            flux: 0.0,
            k_flux: 0.0,
            k_soft: 1.0,
            k_leak: 0.0,
            rest: (f32::NAN, 0.0),
        };
        c.prepare(sr);
        c
    }
    pub fn prepare(&mut self, sr: f32) {
        let k = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz / sr).exp();
        self.up = 1.0 - (-1.0 / (0.004 * sr)).exp();
        self.down = 1.0 - (-1.0 / (0.11 * sr)).exp();
        self.k_lp = [k(720.0), k(720.0 * (1.0 - SHELF))];
        self.k_soft = k(7000.0);
        self.k_flux = std::f32::consts::TAU * 80.0 / sr;
        self.k_leak = std::f32::consts::TAU * 18.0 / sr;
        self.reset(self.kind, 0.0);
    }
    pub fn reset(&mut self, kind: usize, bias: f32) {
        self.kind = kind;
        let (a, b) = match kind {
            TUBE => (Curve::Triode, Curve::Round),
            DIODE => (Curve::Asinh, Curve::Round),
            FUZZ => (Curve::Round, Curve::Rails),
            FOLD => (Curve::Sine, Curve::Round),
            _ => (Curve::Round, Curve::Round),
        };
        self.a.set_shape(a);
        self.b.set_shape(b);
        self.a.reset();
        self.b.reset();
        self.env = 0.0;
        self.lp = [0.0; 2];
        self.flux = 0.0;
        self.rest = (f32::NAN, 0.0);
        // Two silent samples load the curves' memory with the bias.
        if kind == DIODE {
            self.lp[1] = (Curve::Asinh.f(0.8 * bias as f64) / 1.6) as f32;
        }
        if kind == FUZZ {
            self.lp[0] = Curve::Round.f(0.8 * bias as f64) as f32;
            self.lp[1] = self.lp[0];
        }
        self.tick(0.0, bias);
        self.tick(0.0, bias);
    }
    fn at_rest(&self, bias: f32) -> f32 {
        let b = bias as f64;
        (match self.kind {
            TUBE => Curve::Triode.f(0.9 * b),
            IRON => 2.0 * Curve::Round.f(0.25 * b),
            DIODE => Curve::Asinh.f(0.8 * b) / 1.6 / (1.0 - SHELF as f64),
            FUZZ => Curve::Rails.f(0.3 * b),
            FOLD => Curve::Sine.f(1.2 * b),
            _ => Curve::Round.f(0.8 * b),
        }) as f32
    }
    #[inline]
    fn follow(&mut self, x: f32) {
        let v = x.max(0.0).min(4.0);
        self.env += (v - self.env) * if v > self.env { self.up } else { self.down };
    }
    /// `x` already carries the drive. `bias` is 0..=1.
    #[inline]
    pub fn tick(&mut self, x: f32, bias: f32) -> f32 {
        if bias != self.rest.0 {
            self.rest = (bias, self.at_rest(bias));
        }
        self.bend(x, bias) - self.rest.1
    }
    #[inline]
    fn bend(&mut self, x: f32, bias: f32) -> f32 {
        match self.kind {
            // Loud passages push the grid negative and the stage takes a tenth of a second to
            // recover, so the octave blooms after an attack.
            TUBE => {
                self.follow(x);
                self.a.tick(x + 0.9 * bias - 0.22 * self.env)
            }
            // A transformer core fills up with the integral of the wave. Lows fill it first; while
            // it is full, little of anything gets across.
            IRON => {
                self.flux += self.k_flux * x - self.k_leak * self.flux;
                self.flux = self.flux.clamp(-60.0, 60.0);
                let f = self.flux + 1.1 * bias;
                let open = 1.0 / (1.0 + f * f);
                let across = x * (0.22 + 0.78 * open * open.sqrt());
                self.a.tick(0.5 * across + 0.25 * bias) * 2.0
            }
            DIODE => {
                self.lp[0] += (x - self.lp[0]) * self.k_lp[0];
                let y = self.a.tick(1.6 * (x - SHELF * self.lp[0]) + 0.8 * bias) / 1.6;
                self.lp[1] += (y - self.lp[1]) * self.k_lp[1];
                y + SHELF / (1.0 - SHELF) * self.lp[1]
            }
            // Two hot stages. The bias sags under load, so notes splutter as they die.
            FUZZ => {
                self.follow(x);
                let y = self.a.tick(4.0 * x + 0.8 * bias - 0.35 * self.env);
                self.lp[0] += (y - self.lp[0]) * self.k_lp[1] * 0.25;
                self.lp[1] += (y - self.lp[1]) * self.k_soft;
                self.b.tick(2.0 * (self.lp[1] - self.lp[0]) + 0.3 * bias)
            }
            FOLD => self.a.tick(x * 1.4 + 1.2 * bias),
            _ => self.a.tick(x + 0.8 * bias),
        }
    }
}

/// One cycle of a 110 Hz tone through a character: what the transfer picture and the harmonic bars
/// are made of.
pub struct Probe {
    /// `(input, output)`, input in -amp..=amp before drive.
    pub orbit: Vec<(f32, f32)>,
    /// Amplitudes of harmonics 1 to 12.
    pub harmonics: [f32; 12],
}
pub fn probe(kind: usize, drive_db: f32, bias: f32, amp: f32) -> Probe {
    // 384 samples per cycle and a rate that makes it 110 Hz.
    const N: usize = 384;
    let mut c = Core::new(110.0 * N as f32);
    c.reset(kind, bias);
    let g = gain(kind, drive_db);
    let s = |i: usize| (i as f32 / N as f32 * std::f32::consts::TAU).sin() * amp;
    for i in 0..N * 9 {
        c.tick(s(i % N) * g, bias);
    }
    let orbit: Vec<(f32, f32)> = (0..N).map(|i| (s(i), c.tick(s(i) * g, bias))).collect();
    let harmonics = std::array::from_fn(|h| {
        let (mut re, mut im) = (0.0f32, 0.0f32);
        for (i, p) in orbit.iter().enumerate() {
            let (sn, cs) = ((h + 1) as f32 * i as f32 / N as f32 * std::f32::consts::TAU).sin_cos();
            re += p.1 * cs;
            im += p.1 * sn;
        }
        2.0 / N as f32 * (re * re + im * im).sqrt()
    });
    Probe { orbit, harmonics }
}
