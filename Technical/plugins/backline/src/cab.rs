//! Loudspeaker boxes and the microphone in front of them: resonance, cone break-up, roll-off, and
//! the short echoes inside and around the box that give a cabinet its grain.

use ct_dsp::{
    delay::DelayLine,
    filter::{Biquad, BiquadCoeffs},
};

pub const NAMES: &[&str] = &["1x12 open", "2x12 open", "4x12 closed", "8x10 bass", "Pocket", "None"];
pub const NONE: usize = 5;

struct Box_ {
    /// Low-frequency limit: `(Hz, Q)`.
    low: (f32, f32),
    /// `(Hz, Q, dB)`.
    peaks: [(f32, f32, f32); 4],
    /// Upper limit, 24 dB per octave.
    top: f32,
    /// `(ms, gain)`: edge, back wall, neighbouring cones.
    echoes: [(f32, f32); 4],
}
static BOXES: [Box_; 5] = [
    Box_ { low: (92.0, 1.0), peaks: [(135.0, 1.1, 2.5), (430.0, 0.9, -3.5), (1500.0, 1.2, 1.5), (2700.0, 1.3, 5.5)], top: 5000.0, echoes: [(0.21, -0.16), (0.47, 0.12), (0.83, -0.10), (1.9, -0.12)] },
    Box_ { low: (78.0, 1.0), peaks: [(112.0, 1.2, 3.0), (520.0, 0.8, -4.0), (1700.0, 1.4, 2.0), (3100.0, 1.4, 6.5)], top: 5600.0, echoes: [(0.26, 0.17), (0.58, -0.13), (1.02, 0.09), (2.3, -0.10)] },
    Box_ { low: (70.0, 1.15), peaks: [(112.0, 1.5, 5.0), (380.0, 0.9, -5.0), (1550.0, 1.3, 2.0), (3300.0, 1.7, 6.0)], top: 4900.0, echoes: [(0.24, 0.22), (0.41, -0.15), (0.95, 0.15), (1.45, 0.09)] },
    Box_ { low: (48.0, 0.9), peaks: [(82.0, 1.2, 3.0), (550.0, 0.8, -2.5), (1250.0, 1.0, 1.5), (2100.0, 1.4, 4.0)], top: 4100.0, echoes: [(0.32, 0.18), (0.64, 0.12), (1.1, -0.10), (1.8, 0.07)] },
    Box_ { low: (230.0, 1.3), peaks: [(430.0, 1.8, 4.0), (900.0, 1.6, -3.0), (1400.0, 2.0, 5.0), (3700.0, 2.4, 7.0)], top: 6500.0, echoes: [(0.11, -0.25), (0.19, 0.18), (0.36, -0.13), (0.7, 0.08)] },
];

/// All filters for a box and a microphone position. `mic` 0 is the centre of the cone, 1 its edge.
fn filters(sr: f32, kind: usize, mic: f32) -> [BiquadCoeffs; 8] {
    if kind == NONE {
        return [BiquadCoeffs::IDENTITY; 8];
    }
    let b = &BOXES[kind];
    // Off centre, the cone beams less: highs go first, the peak of the break-up falls and sinks.
    let top = b.top * (1.12 - 0.42 * mic);
    let peak = |k: usize| {
        let (hz, q, db) = b.peaks[k];
        let (hz, db) = if k == 3 { (hz * (1.06 - 0.2 * mic), db + 1.5 - 4.5 * mic) } else { (hz, db) };
        BiquadCoeffs::matched_peak(sr, hz, q, db)
    };
    [
        BiquadCoeffs::highpass(sr, b.low.0, b.low.1),
        peak(0),
        peak(1),
        peak(2),
        peak(3),
        BiquadCoeffs::matched_lowpass(sr, top, 1.1),
        BiquadCoeffs::matched_lowpass(sr, top * 1.25, 0.62),
        BiquadCoeffs::low_shelf(sr, 260.0, 0.7, 2.0 * mic),
    ]
}
fn echo_gain(mic: f32) -> f32 {
    0.75 + 0.5 * mic
}
/// Linear gain of the whole box at a frequency.
fn raw_at(f: &[BiquadCoeffs; 8], sr: f32, kind: usize, mic: f32, hz: f32) -> f32 {
    with_echo(f.iter().map(|c| c.magnitude_at(hz, sr)).product(), kind, mic, hz)
}
fn with_echo(mut g: f32, kind: usize, mic: f32, hz: f32) -> f32 {
    if kind != NONE {
        let (mut re, mut im) = (1.0f32, 0.0f32);
        for (ms, a) in BOXES[kind].echoes {
            let (s, c) = (std::f32::consts::TAU * hz * ms * 0.001).sin_cos();
            re += a * echo_gain(mic) * c;
            im -= a * echo_gain(mic) * s;
        }
        g *= re.hypot(im);
    }
    g
}
/// Gain that makes every box equally loud on a guitar-like spectrum.
fn level(f: &[BiquadCoeffs; 8], sr: f32, kind: usize, mic: f32, fixed: &mut [f32; 36], rebuild: bool) -> f32 {
    if kind == NONE {
        return 1.0;
    }
    let (mut sum, mut all) = (0.0f32, 0.0f32);
    for (k, prefix) in fixed.iter_mut().enumerate() {
        let hz = 70.0 * 100f32.powf(k as f32 / 35.0);
        let w = 1.0 / (1.0 + (hz / 1800.0).powi(2));
        // Highpass and the first three peaks depend only on sample rate and cabinet.
        // prepare() invalidates key, so the first set after any rate change rebuilds.
        if rebuild {
            *prefix = f[..4].iter().map(|c| c.magnitude_at(hz, sr)).product();
        }
        // Preserve the original left-to-right f32 product.
        let g = f[4..].iter().fold(*prefix, |gain, c| gain * c.magnitude_at(hz, sr));
        sum += w * with_echo(g, kind, mic, hz).powi(2);
        all += w;
    }
    (all / sum).sqrt()
}
pub fn response_at(kind: usize, mic: f32, sr: f32) -> impl Fn(f32) -> f32 {
    let f = filters(sr, kind, mic);
    let g = level(&f, sr, kind, mic, &mut [0.0; 36], true);
    move |hz| raw_at(&f, sr, kind, mic, hz) * g
}

pub struct Cab {
    sr: f32,
    kind: usize,
    key: (usize, f32),
    f: [[Biquad; 8]; 2],
    line: [DelayLine; 2],
    gain: f32,
    to: f32,
    echo: f32,
    fixed: [f32; 36],
}
impl Cab {
    pub fn new() -> Self {
        let f = || std::array::from_fn(|_| Biquad::new());
        Self { sr: 48_000.0, kind: 0, key: (9, 0.0), f: [f(), f()], line: [DelayLine::new(), DelayLine::new()], gain: 1.0, to: 1.0, echo: 1.0, fixed: [0.0; 36] }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.f.iter_mut().flatten().for_each(|f| f.prepare(sr));
        self.line.iter_mut().for_each(|l| l.prepare(sr, 4.0));
        self.key = (9, 0.0);
    }
    pub fn reset(&mut self) {
        self.f.iter_mut().flatten().for_each(Biquad::reset);
        self.line.iter_mut().for_each(DelayLine::reset);
        self.gain = self.to;
    }
    pub fn set(&mut self, kind: usize, mic: f32) {
        if self.key == (kind, mic) {
            return;
        }
        let snap = self.key.0 != kind;
        self.key = (kind, mic);
        self.kind = kind;
        let c = filters(self.sr, kind, mic);
        for ch in &mut self.f {
            ch.iter_mut().zip(c).for_each(|(f, c)| f.set(c));
        }
        self.to = level(&c, self.sr, kind, mic, &mut self.fixed, snap);
        self.echo = echo_gain(mic);
        if snap {
            self.gain = self.to;
        }
    }
    /// Puts the second channel in the state of the first.
    pub fn copy_side(&mut self) {
        let [a, b] = &mut self.f;
        b.clone_from(a);
        let [a, b] = &mut self.line;
        (0..=a.max_delay()).rev().for_each(|d| b.push(a.read(d)));
    }
    #[inline]
    pub fn tick(&mut self, ch: usize, x: f32) -> f32 {
        if ch == 0 {
            self.gain += (self.to - self.gain) * 0.002;
        }
        if self.kind == NONE {
            return x * self.gain;
        }
        let y = self.f[ch].iter_mut().fold(x, |v, f| f.tick(v));
        let l = &mut self.line[ch];
        l.push(y);
        let mut out = y;
        for (ms, a) in BOXES[self.kind].echoes {
            out += a * self.echo * l.read_cubic(ms * 0.001 * self.sr);
        }
        out * self.gain
    }
}

#[test]
fn cabinet_level_matches_uncached_sweep() {
    let mut cab = Cab::new();
    for sr in [44_100.0, 48_000.0, 96_000.0, 192_000.0, 44_100.0] {
        // End and start each rate at the same key to catch stale cached gains.
        cab.prepare(sr);
        for kind in [0, 1, 2, NONE, 2, 3, 4, 0] {
            for step in (0..=16).chain((0..=16).rev()) {
                let mic = step as f32 / 16.0;
                cab.set(kind, mic);
                let coeffs = filters(sr, kind, mic);
                // Original level calculation, evaluating all eight filters at every point.
                let (mut sum, mut all) = (0.0f32, 0.0f32);
                for k in 0..36 {
                    let hz = 70.0 * 100f32.powf(k as f32 / 35.0);
                    let w = 1.0 / (1.0 + (hz / 1800.0).powi(2));
                    sum += w * raw_at(&coeffs, sr, kind, mic, hz).powi(2);
                    all += w;
                }
                let expected = (all / sum).sqrt();
                assert_eq!(cab.to, expected, "sr={sr} kind={kind} mic={mic}");
                if step == 8 {
                    cab.reset();
                    assert_eq!(cab.gain, expected);
                }
                let response = response_at(kind, mic, sr);
                for hz in [82.0, 135.0, 430.0, 1500.0, 3300.0, 6500.0] {
                    assert_eq!(response(hz), raw_at(&coeffs, sr, kind, mic, hz) * expected);
                }
                for ch in 0..2 {
                    let y = cab.tick(ch, 0.25);
                    assert!(y.is_finite());
                    if kind == NONE {
                        assert_eq!(y, 0.25);
                    }
                }
            }
        }
    }
}
