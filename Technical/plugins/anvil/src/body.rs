//! What vibrates: 32 modes that glide from a string over a bar, a skin and a plate to a bell.

use ct_core::CHUNK;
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
    let mut plate: [f64; 64] = std::array::from_fn(|i| {
        let (m,n) = (1 + i/8, 1 + i%8);
        (m*m) as f64 + (n*n) as f64 / 1.69
    });
    plate.sort_unstable_by(f64::total_cmp);
    // Church bell with a minor third. The hum note lies an octave below the strike note.
    const BELL: [f64; 14] = [1.0, 2.0, 1.2, 1.5, 0.5, 2.51, 2.66, 3.01, 3.35, 4.17, 5.43, 6.8, 8.21, 9.7];
    let bell = |i: usize| BELL.get(i).copied().unwrap_or(9.7 + 1.45 * (i as f64 - 13.0));
    let ln = |f: &dyn Fn(usize) -> f64| std::array::from_fn(|i| f(i).ln() as f32);
    [ln(&string), ln(&bar), ln(&|i| SKIN[i]), ln(&|i| plate[i] / plate[0]), ln(&bell)]
});

/// Build the modal table before processing the first strike.
pub fn prepare() {
    LazyLock::force(&TABLE);
}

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

/// Four modes side by side, as a processor likes them.
#[derive(Clone, Copy)]
struct Four {
    re: [f32; 4],
    im: [f32; 4],
    c: [f32; 4],
    s: [f32; 4],
    /// Force to velocity, at the contact point.
    into: [f32; 4],
    l: [f32; 4],
    r: [f32; 4],
}

impl Four {
    /// Velocity (`re`) is what radiates, and unlike displacement it has no offset under a bow.
    #[inline(always)]
    fn step(&mut self, force: f32) {
        let (mut re, mut im) = ([0.0f32; 4], [0.0f32; 4]);
        for k in 0..4 {
            let x = self.re[k] + self.into[k] * force;
            re[k] = x * self.c[k] - self.im[k] * self.s[k];
            im[k] = x * self.s[k] + self.im[k] * self.c[k];
        }
        (self.re, self.im) = (re, im);
    }
}
/// Fours of modes a bow feels.
const LOW: usize = 4;

/// What the modes add up to for each ear, still in four parts.
pub struct Ears {
    l: [[f32; 4]; CHUNK],
    r: [[f32; 4]; CHUNK],
}
impl Ears {
    pub const fn new() -> Self {
        Self { l: [[0.0; 4]; CHUNK], r: [[0.0; 4]; CHUNK] }
    }
    #[inline]
    pub fn at(&self, i: usize) -> (f32, f32) {
        let (l, r) = (&self.l[i % CHUNK], &self.r[i % CHUNK]);
        (l[0] + l[1] + l[2] + l[3], r[0] + r[1] + r[2] + r[3])
    }
}

#[inline(always)]
fn dot(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}
/// a += b c
#[inline(always)]
fn add(a: &mut [f32; 4], b: &[f32; 4], c: &[f32; 4]) {
    for k in 0..4 {
        a[k] += b[k] * c[k];
    }
}

#[derive(Clone, Copy)]
pub struct Bank {
    fours: [Four; MODES / 4],
    /// Fours in use.
    count: usize,
    /// What the bow feels of modes 1 to 15.
    felt: f32,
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
        let z = [0.0; 4];
        Self { fours: [Four { re: z, im: z, c: z, s: z, into: z, l: z, r: z }; MODES / 4], count: 0, felt: 0.0 }
    }
    pub fn clear(&mut self) {
        self.fours.iter_mut().for_each(|f| (f.re, f.im) = ([0.0; 4], [0.0; 4]));
        self.felt = 0.0;
    }
    pub fn tune(&mut self, t: &Tuning) {
        let (w, limit) = (std::f32::consts::TAU * t.hz / t.sr, (0.44 * t.sr).min(19_000.0));
        let mut count = 0;
        let mut sum = 0.0;
        for i in 0..MODES {
            let (f, k) = (&mut self.fours[i / 4], i % 4);
            let ratio = t.ln[i].exp();
            if t.hz * ratio > limit {
                (f.re[k], f.im[k], f.c[k], f.s[k], f.into[k]) = (0.0, 0.0, 0.0, 0.0, 0.0);
                continue;
            }
            count = i + 1;
            let r = (-6.907_755 / (decay(t.t60, t.ln[i], t.bright) * t.sr)).exp();
            let (s, c) = (w as f64 * ratio as f64).sin_cos();
            (f.c[k], f.s[k]) = ((r as f64 * c) as f32, (r as f64 * s) as f32);
            let a = weight(i, t.position) * (t.ln[i].max(-0.7) * (0.4 * t.bright - 0.65)).exp();
            f.into[k] = a;
            sum += a * a;
            // Neighbouring modes lean to opposite sides; the lowest stays in the middle.
            let pan = if i == 0 { 0.0 } else { t.width * [0.7, -0.7, 0.35, -0.95, 0.95, -0.35][i % 6] };
            (f.l[k], f.r[k]) = ((0.5 * (1.0 - pan)).sqrt() * 1.414, (0.5 * (1.0 + pan)).sqrt() * 1.414);
        }
        self.count = count.div_ceil(4);
        // Moving the strike or the shape should change colour, not level.
        let g = 1.0 / (0.35 + sum).sqrt();
        self.fours.iter_mut().flat_map(|f| &mut f.into).for_each(|a| *a *= g);
    }
    /// Velocity the bow feels. It listens mostly to the lowest mode: when it follows all of them, a
    /// dense body such as a bell pulls the note up to 14 cents off.
    #[inline]
    pub fn velocity(&self) -> f32 {
        self.fours[0].re[0] + 0.2 * self.felt
    }
    pub fn first(&self) -> f32 {
        self.fours[0].into[0]
    }
    /// Strength with which a unit force moves the contact point.
    pub fn mobility(&self) -> f32 {
        self.fours[..self.count.min(4)].iter().flat_map(|f| f.into).map(|g| g * g).sum()
    }
    /// One sample of the sixteen lowest modes, for a bow that has to feel at once what it does.
    /// Sample `at` of the chunk goes to `out`.
    #[inline]
    pub fn tick(&mut self, force: f32, at: usize, out: &mut Ears) {
        let (l, r) = (&mut out.l[at % CHUNK], &mut out.r[at % CHUNK]);
        let mut felt = 0.0;
        for f in &mut self.fours[..LOW] {
            f.step(force);
            add(l, &f.re, &f.l);
            add(r, &f.re, &f.r);
            felt += dot(&f.re, &f.into);
        }
        self.felt = felt - self.fours[0].re[0] * self.fours[0].into[0];
    }
    /// The rest of a chunk whose forces are known: the high modes, and the low ones too unless
    /// [`tick`](Self::tick) did them already.
    pub fn run(&mut self, low_done: bool, force: &[f32], out: &mut Ears) {
        let from = if low_done { LOW } else { 0 };
        for f in &mut self.fours[from..self.count.clamp(from, MODES / 4)] {
            let mut own = *f;
            for ((force, l), r) in force.iter().zip(&mut out.l).zip(&mut out.r) {
                own.step(*force);
                add(l, &own.re, &own.l);
                add(r, &own.re, &own.r);
            }
            (f.re, f.im) = (own.re, own.im);
        }
        if !low_done {
            self.felt = self.fours[..LOW].iter().map(|f| dot(&f.re, &f.into)).sum::<f32>() - self.fours[0].re[0] * self.fours[0].into[0];
        }
    }
    pub fn amplitude(&self, i: usize) -> f32 {
        self.fours[i / 4].re[i % 4].hypot(self.fours[i / 4].im[i % 4])
    }
}
