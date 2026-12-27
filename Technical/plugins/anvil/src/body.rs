//! What vibrates: 32 modes that glide from a string over a bar, a skin and a plate to a bell.

use std::sync::LazyLock;

pub const MODES: usize = 32;
pub const NAMES: [&str; 5] = ["String", "Bar", "Skin", "Plate", "Bell"];

/// Natural logarithm of each mode's frequency relative to the played note. Mode 0 is always the
/// played note, so every shape stays in tune.
static TABLE: LazyLock<[[f32; MODES]; 5]> = LazyLock::new(|| {
    let string = |i: usize| {
        let k = (i + 1) as f64;
        k * ((1.0 + 0.00006 * k * k) / 1.00006f64).sqrt()
    };
    // Free bar, undercut like a marimba so that the second mode sits two octaves up, then the
    // Euler-Bernoulli series (roots of cos x cosh x = 1).
    let bar = |i: usize| match i {
        0 => 1.0,
        1 => 4.0,
        2 => 9.2,
        _ => ((i as f64 + 1.5) * std::f64::consts::PI / 4.730_04).powi(2) * 1.05,
    };
    // Zeros of the Bessel functions J_m, relative to 2.4048 (ideal membrane).
    const SKIN: [f64; MODES] = [
        1.0, 1.593, 2.136, 2.295, 2.653, 2.917, 3.155, 3.500, 3.598, 3.647, 4.059, 4.132, 4.230, 4.601, 4.610, 4.832, 4.903, 5.084, 5.131, 5.412,
        5.540, 5.553, 5.651, 5.977, 6.019, 6.153, 6.163, 6.208, 6.482, 6.528, 6.669, 6.746,
    ];
    // Simply supported plate with sides 1 : 1.3, f ~ m^2 + (n / 1.3)^2.
    let mut plate: Vec<f64> = (1..9).flat_map(|m| (1..9).map(move |n| (m * m) as f64 + (n * n) as f64 / 1.69)).collect();
    plate.sort_by(f64::total_cmp);
    // Church bell with a minor third. The hum note lies an octave below the strike note.
    const BELL: [f64; 14] = [1.0, 2.0, 1.2, 1.5, 0.5, 2.51, 2.66, 3.01, 3.35, 4.17, 5.43, 6.8, 8.21, 9.7];
    let bell = |i: usize| BELL.get(i).copied().unwrap_or(9.7 + 1.45 * (i as f64 - 13.0));
    let ln = |f: &dyn Fn(usize) -> f64| std::array::from_fn(|i| f(i).ln() as f32);
    [ln(&string), ln(&bar), ln(&|i| SKIN[i]), ln(&|i| plate[i] / plate[0]), ln(&bell)]
});

/// `shape` runs 0..=1 through the five bodies; `stretch` spreads (positive) or squeezes the modes.
pub fn log_ratios(shape: f32, stretch: f32) -> [f32; MODES] {
    let t = &*TABLE;
    let x = shape.clamp(0.0, 1.0) * 4.0;
    let (k, u) = ((x as usize).min(3), (x - x.floor().min(3.0)).clamp(0.0, 1.0));
    // Dwell a little on the pure bodies, where most sounds live.
    let u = u * u * (3.0 - 2.0 * u);
    std::array::from_fn(|i| (t[k][i] + u * (t[k + 1][i] - t[k][i])) * (1.0 + 0.25 * stretch))
}

/// How strongly a strike at `position` (0 edge, 0.5 middle) reaches mode `i`.
pub fn weight(i: usize, position: f32) -> f32 {
    (std::f32::consts::PI * (i + 1) as f32 * (0.02 + 0.96 * position)).sin()
}

/// Seconds for mode with log-ratio `ln` to fall 60 dB. Bright bodies lose their highs slowly.
pub fn decay(t60: f32, ln: f32, bright: f32) -> f32 {
    t60 * (-ln.max(0.0) * (1.7 - 1.45 * bright)).exp()
}

#[derive(Clone, Copy)]
pub struct Bank {
    re: [f32; MODES],
    im: [f32; MODES],
    c: [f32; MODES],
    s: [f32; MODES],
    /// Force to velocity, at the contact point.
    into: [f32; MODES],
    l: [f32; MODES],
    r: [f32; MODES],
    count: usize,
}

pub struct Tuning<'a> {
    pub hz: f32,
    pub sr: f32,
    pub ln: &'a [f32; MODES],
    pub t60: f32,
    pub bright: f32,
    pub position: f32,
    pub width: f32,
}

impl Bank {
    pub const fn new() -> Self {
        let z = [0.0; MODES];
        Self { re: z, im: z, c: z, s: z, into: z, l: z, r: z, count: 0 }
    }
    pub fn clear(&mut self) {
        (self.re, self.im) = ([0.0; MODES], [0.0; MODES]);
    }
    pub fn tune(&mut self, t: &Tuning) {
        let (w, limit) = (std::f32::consts::TAU * t.hz / t.sr, (0.44 * t.sr).min(19_000.0));
        let mut count = 0;
        let mut sum = 0.0;
        for i in 0..MODES {
            let ratio = t.ln[i].exp();
            if t.hz * ratio > limit {
                (self.re[i], self.im[i], self.c[i], self.s[i], self.into[i]) = (0.0, 0.0, 0.0, 0.0, 0.0);
                continue;
            }
            count = i + 1;
            let r = (-6.907_755 / (decay(t.t60, t.ln[i], t.bright) * t.sr)).exp();
            let (s, c) = (w as f64 * ratio as f64).sin_cos();
            (self.c[i], self.s[i]) = ((r as f64 * c) as f32, (r as f64 * s) as f32);
            let a = weight(i, t.position) * (t.ln[i].max(-0.7) * (0.4 * t.bright - 0.65)).exp();
            self.into[i] = a;
            sum += a * a;
            // Neighbouring modes lean to opposite sides; the lowest stays in the middle.
            let pan = if i == 0 { 0.0 } else { t.width * [0.7, -0.7, 0.35, -0.95, 0.95, -0.35][i % 6] };
            (self.l[i], self.r[i]) = ((0.5 * (1.0 - pan)).sqrt() * 1.414, (0.5 * (1.0 + pan)).sqrt() * 1.414);
        }
        self.count = count.next_multiple_of(4).min(MODES);
        // Moving the strike or the shape should change colour, not level.
        let g = 1.0 / (0.35 + sum).sqrt();
        self.into.iter_mut().for_each(|a| *a *= g);
    }
    /// Velocity the bow feels. It listens mostly to the lowest mode: when it follows all of them, a
    /// dense body such as a bell pulls the note up to 14 cents off.
    #[inline]
    pub fn velocity(&self) -> f32 {
        let mut v = 0.0;
        for i in 1..self.count.min(16) {
            v += self.re[i] * self.into[i];
        }
        self.re[0] + 0.2 * v
    }
    pub fn first(&self) -> f32 {
        self.into[0]
    }
    /// Strength with which a unit force moves the contact point.
    pub fn mobility(&self) -> f32 {
        self.into[..self.count.min(16)].iter().map(|g| g * g).sum()
    }
    #[inline]
    pub fn tick(&mut self, force: f32) -> (f32, f32) {
        let (mut l, mut r) = ([0.0f32; 4], [0.0f32; 4]);
        let mut i = 0;
        while i + 4 <= self.count {
            for k in 0..4 {
                let m = i + k;
                let re = self.re[m] + self.into[m] * force;
                let im = re * self.s[m] + self.im[m] * self.c[m];
                let re = re * self.c[m] - self.im[m] * self.s[m];
                (self.re[m], self.im[m]) = (re, im);
                // Velocity is what radiates, and unlike displacement it has no offset under a bow.
                l[k] += re * self.l[m];
                r[k] += re * self.r[m];
            }
            i += 4;
        }
        (l[0] + l[1] + l[2] + l[3], r[0] + r[1] + r[2] + r[3])
    }
    pub fn amplitude(&self, i: usize) -> f32 {
        self.re[i].hypot(self.im[i])
    }
}
