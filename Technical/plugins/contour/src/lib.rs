//! Contour: an equaliser of up to eight bands, any of which can react to level.

mod hero;
pub mod params;
pub mod shape;

use ct_core::*;
use ct_dsp::{
    filter::{Svf, SvfMode},
    meter::k_weighting,
};
use ct_ui::Plugin;
use params::*;
use shape::{Kind, Section, design};

/// Movement in dB for a band whose level is `over` dB above its threshold: starts softly, and closes
/// in on the full range instead of hitting it.
pub fn movement(over_db: f32, range_db: f32) -> f32 {
    let knee = if over_db <= -3.0 { 0.0 } else if over_db < 3.0 { (over_db + 3.0).powi(2) / 12.0 } else { over_db };
    // Three quarters of what is above the threshold, as a 4:1 compressor would.
    let r = range_db.abs();
    if r < 1e-3 { 0.0 } else { range_db.signum() * r * (1.0 - (-0.75 * knee / r).exp()) }
}

/// Furthest any band goes, in dB, however Amount and dynamics add up.
pub const MOST: f32 = 24.0;

#[derive(Clone, Copy, PartialEq)]
struct Role {
    kind: Kind,
    place: usize,
}

struct Band {
    role: Role,
    /// Fades the band out and in again when its type or place changes.
    blend: f32,
    now: [Section; 2],
    /// Settings `goal` was designed for.
    seen: [f32; 3],
    goal: [Section; 2],
    state: [[[f64; 2]; 2]; 2],
    /// What this band hears, for its detector and for Listen.
    ear: [Svf; 2],
    ear_set: [f32; 2],
    power: f32,
    moved: f32,
}
impl Band {
    fn new() -> Self {
        Self {
            role: Role { kind: Kind::Off, place: 0 },
            blend: 0.0,
            now: [Section::THROUGH; 2],
            seen: [f32::NAN; 3],
            goal: [Section::THROUGH; 2],
            state: Default::default(),
            ear: [Svf::new(), Svf::new()],
            ear_set: [f32::NAN; 2],
            power: 0.0,
            moved: 0.0,
        }
    }
    fn reset(&mut self, sr: f32) {
        *self = Self::new();
        self.ear.iter_mut().for_each(|e| e.prepare(sr));
    }
}

/// Runs one channel through one section while its shape glides from `a` to `b`.
fn run(x: &mut [f32], a: &Section, b: &Section, s: &mut [f64; 2]) {
    let gliding = a != b;
    let step = 1.0 / x.len() as f64;
    let mut c = *b;
    let coef = |c: &Section| {
        let a1 = 1.0 / (1.0 + c.g * (c.g + c.k));
        (a1, c.g * a1, c.g * c.g * a1)
    };
    let (mut a1, mut a2, mut a3) = coef(&c);
    for (i, x) in x.iter_mut().enumerate() {
        if gliding {
            c = a.lerp(b, (i + 1) as f64 * step);
            (a1, a2, a3) = coef(&c);
        }
        let v = *x as f64;
        let v3 = v - s[1];
        let v1 = a1 * s[0] + a2 * v3;
        let v2 = s[1] + a2 * s[0] + a3 * v3;
        s[0] = 2.0 * v1 - s[0];
        s[1] = 2.0 * v2 - s[1];
        *x = (c.m[0] * v + c.m[1] * v1 + c.m[2] * v2) as f32;
    }
}

/// Split a stereo pair into what a band works on. `None` means that half is left alone.
fn split(place: usize, l: f32, r: f32) -> (f32, f32) {
    match place {
        1 | 2 => (0.5 * (l + r), 0.5 * (l - r)),
        _ => (l, r),
    }
}
fn join(place: usize, a: f32, b: f32) -> (f32, f32) {
    match place {
        1 | 2 => (a + b, a - b),
        _ => (a, b),
    }
}
/// Which of the two split signals the band changes.
fn touches(place: usize) -> [bool; 2] {
    [place != 2 && place != 4, place != 1 && place != 3]
}

struct Contour {
    sr: f32,
    bands: Vec<Band>,
    /// Loudness correction: 32 frequencies with their share of K-weighted pink noise.
    weights: Vec<(f32, f64)>,
    trim_db: f32,
    trim: f32,
    listen: usize,
    listen_mix: f32,
}

impl Contour {
    fn new() -> Self {
        let mut c = Self {
            sr: 48_000.0,
            bands: (0..BANDS).map(|_| Band::new()).collect(),
            weights: Vec::with_capacity(32),
            trim_db: 0.0,
            trim: 1.0,
            listen: 0,
            listen_mix: 0.0,
        };
        c.prepare(48_000.0);
        c
    }
    /// Level change of the still curve on K-weighted pink noise, with the sign turned round.
    fn correction(&self) -> f32 {
        let (mut with, mut without) = (0.0, 0.0);
        for (hz, w) in &self.weights {
            let mut p = 1.0;
            for b in &self.bands {
                for s in b.goal.iter().filter(|s| !s.is_through()) {
                    let q = s.power(*hz as f64, self.sr as f64);
                    // A band on half of the image changes half of the power.
                    p *= if b.role.place == 0 { q } else { 0.5 + 0.5 * q };
                }
            }
            with += w * p;
            without += w;
        }
        (-10.0 * (with / without).max(1e-6).log10()) as f32
    }
}
impl Processor for Contour {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.weights.clear();
        let k = k_weighting(sr);
        for i in 0..32 {
            let hz = 20.0 * 1000f32.powf(i as f32 / 31.0);
            self.weights.push((hz, k.iter().map(|c| (c.magnitude_at(hz, sr) as f64).powi(2)).product()));
        }
        self.reset();
    }
    fn reset(&mut self) {
        let sr = self.sr;
        self.bands.iter_mut().for_each(|b| b.reset(sr));
        self.trim_db = 0.0;
        self.trim = 1.0;
        self.listen = 0;
        self.listen_mix = 0.0;
    }
    fn tail(&self) -> f32 {
        0.3
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (sr, n) = (self.sr, c.n);
        let dt = n as f32 / sr;
        let glide = |ms: f32| 1.0 - (-dt * 1000.0 / ms).exp();
        let (ka, kr) = (glide(c.get(ATTACK)), glide(c.get(RELEASE)));
        let scale = c.get(SCALE);
        let keyed = c.choice(KEY) == 1;

        // Listen: fade out, change band, fade in.
        let want = c.choice(LISTEN);
        if self.listen_mix <= 0.0 {
            self.listen = want;
        }
        let to = if want == self.listen && want > 0 { 1.0 } else { 0.0 };
        let from = self.listen_mix;
        self.listen_mix += (to - from).clamp(-dt / 0.008, dt / 0.008);
        let mut heard = [[0.0f32; engine::CHUNK]; 2];

        // Detectors read the untouched input, so no band can set off another.
        let mut most = 0.0f32;
        for (i, (b, id)) in self.bands.iter_mut().zip(&IDS).enumerate() {
            let role = Role { kind: Kind::from_choice(c.choice(id.kind)), place: c.choice(id.place) };
            let (f, q) = (c.get(id.f), c.get(id.q));
            let range = if role.kind.has_gain() { c.get(id.dyn_) * scale } else { 0.0 };
            let listening = self.listen == i + 1 && (from > 0.0 || self.listen_mix > 0.0);
            let mut level = -90.0;
            if (range.abs() > 1e-3 && role.kind != Kind::Off) || listening {
                if b.ear_set != [f, q] || c.changed(id.kind) {
                    b.ear_set = [f, q];
                    let (mode, q) = match role.kind {
                        Kind::LowShelf => (SvfMode::Lowpass, 0.707),
                        Kind::HighShelf | Kind::Tilt => (SvfMode::Highpass, 0.707),
                        // Listen to a cut to hear what it takes away.
                        Kind::LowCut12 | Kind::LowCut24 => (SvfMode::Lowpass, 0.707),
                        Kind::HighCut12 | Kind::HighCut24 => (SvfMode::Highpass, 0.707),
                        _ => (SvfMode::Bandpass, q.clamp(0.4, 10.0)),
                    };
                    b.ear.iter_mut().for_each(|e| e.set(mode, f, q, 0.0));
                }
                let side = touches(role.place);
                let share = if side == [true; 2] { 0.5 } else { 1.0 };
                // One cycle of averaging is the least that gives a steady reading.
                let k = 1.0 - (-f.max(20.0) / sr).exp();
                for s in 0..n {
                    let (x, y) = match (keyed, c.sidechain) {
                        (false, _) => (l[s], r[s]),
                        (true, Some((a, z))) => (a[s], z[s]),
                        (true, None) => (0.0, 0.0),
                    };
                    let (x, y) = split(role.place, x, y);
                    let e = [if side[0] { b.ear[0].tick(x) } else { 0.0 }, if side[1] { b.ear[1].tick(y) } else { 0.0 }];
                    // A sine reads its peak level.
                    b.power += (2.0 * share * (e[0] * e[0] + e[1] * e[1]) - b.power) * k;
                    if listening {
                        (heard[0][s], heard[1][s]) = join(role.place, e[0], e[1]);
                    }
                }
                b.power = b.power.max(1e-12);
                level = 10.0 * b.power.log10();
            } else {
                b.power = 0.0;
            }
            let aim = movement(level - c.get(id.thresh), range);
            b.moved += (aim - b.moved) * if aim.abs() > b.moved.abs() { ka } else { kr };
            if b.moved.abs() < 1e-4 {
                b.moved = 0.0;
            }
            if b.moved.abs() > most.abs() {
                most = b.moved;
            }
            c.viz.set(i, b.moved);
            c.viz.set(10 + i, level.max(-90.0));
        }

        let mut curve_moved = false;
        for (b, id) in self.bands.iter_mut().zip(&IDS) {
            let role = Role { kind: Kind::from_choice(c.choice(id.kind)), place: c.choice(id.place) };
            if role != b.role && b.blend <= 0.0 {
                b.role = role;
                b.seen = [f32::NAN; 3];
                b.state = Default::default();
            }
            let (f, q) = (c.get(id.f), c.get(id.q));
            let gain = match b.role.kind {
                k if k.has_gain() => (c.get(id.g) * scale).clamp(-MOST, MOST),
                k if k.is_cut() => c.get(id.g),
                _ => 0.0,
            };
            let fresh = b.seen[0].is_nan();
            if b.seen != [f, q, gain] {
                b.seen = [f, q, gain];
                b.goal = design(b.role.kind, f, q, gain, sr);
                curve_moved = true;
            }
            let goal = if b.moved == 0.0 { b.goal } else { design(b.role.kind, f, q, (gain + b.moved).clamp(-MOST, MOST), sr) };
            if fresh {
                b.now = goal;
            }
            let open = b.role == role && role.kind != Kind::Off;
            let start = b.blend;
            b.blend = (start + if open { dt / 0.005 } else { -dt / 0.005 }).clamp(0.0, 1.0);
            // Entering from nothing: a flat band may appear at once, because it changes nothing.
            let silent = b.now.iter().chain(&goal).all(Section::is_through);
            if silent || (start == 0.0 && b.blend == 0.0) {
                b.state = Default::default();
                b.now = goal;
                continue;
            }
            let place = b.role.place;
            let mut wet = [[0.0f32; engine::CHUNK]; 2];
            for s in 0..n {
                (wet[0][s], wet[1][s]) = split(place, l[s], r[s]);
            }
            for ch in 0..2 {
                if touches(place)[ch] {
                    for k in 0..2 {
                        if !(b.now[k].is_through() && goal[k].is_through()) {
                            run(&mut wet[ch][..n], &b.now[k], &goal[k], &mut b.state[k][ch]);
                        }
                    }
                }
            }
            b.now = goal;
            let mut w = Ramp::new(start, b.blend, n);
            for s in 0..n {
                let (x, y) = join(place, wet[0][s], wet[1][s]);
                let w = w.tick();
                l[s] += w * (x - l[s]);
                r[s] += w * (y - r[s]);
            }
        }

        if c.on(MATCH) {
            if curve_moved || c.changed(MATCH) {
                self.trim_db = self.correction();
            }
        } else {
            self.trim_db = 0.0;
        }
        let trim = 10f32.powf(self.trim_db / 20.0);
        let next = if (trim - self.trim).abs() < 1e-5 { trim } else { self.trim + (trim - self.trim) * glide(20.0) };
        let (mut trims, mut out, mut mix) = (Ramp::new(self.trim, next, n), c.ramp_db(OUTPUT), Ramp::new(from, self.listen_mix, n));
        self.trim = next;
        for s in 0..n {
            let (g, m) = (trims.tick() * out.tick(), mix.tick());
            l[s] = g * (l[s] + m * (heard[0][s] - l[s]));
            r[s] = g * (r[s] + m * (heard[1][s] - r[s]));
        }
        c.viz.set(8, most);
        c.viz.set(9, self.trim_db);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "contour",
        name: "Contour",
        kind: Kind_::Effect,
        family: Family::Tone,
        tagline: "Equaliser with a draggable curve that can react to level",
        guide: "Use Contour to shape tone. It starts flat: four bands (Low, Low mid, High mid, High) are ready, four more are off until their type is set. Cut problems before boosting, and keep most moves within 4 dB. To find a problem, set Listen to a band, sweep its frequency, then set Listen back to Off. A band's dyn value makes it move only when that range is loud: for harsh vocals try High mid dyn -5 dB at 3 kHz with its threshold about 6 dB under the loudest reading of level_3; for masking, set Reacts to = Sidechain and give the busy band a dyn of -4 dB. The movement meters show whether the threshold is right: 1 to 4 dB on loud moments is usual, constant movement means the threshold is too low. Turn on Match level when comparing with bypass. Amount scales everything at the end.",
        params: PARAMS,
        presets: PRESETS,
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 8, id: "movement", unit: "dB", desc: "Largest dynamic gain change of any band right now." },
            MeterSpec { slot: 9, id: "match_gain", unit: "dB", desc: "Gain that Match level is applying; 0 when it is off." },
            MeterSpec { slot: 0, id: "movement_1", unit: "dB", desc: "Dynamic gain change of the Low band." },
            MeterSpec { slot: 1, id: "movement_2", unit: "dB", desc: "Dynamic gain change of the Low mid band." },
            MeterSpec { slot: 2, id: "movement_3", unit: "dB", desc: "Dynamic gain change of the High mid band." },
            MeterSpec { slot: 3, id: "movement_4", unit: "dB", desc: "Dynamic gain change of the High band." },
            MeterSpec { slot: 10, id: "level_1", unit: "dB", desc: "Level the Low band hears, -90 unless its dyn is set. Compare with its threshold." },
            MeterSpec { slot: 11, id: "level_2", unit: "dB", desc: "Level the Low mid band hears, -90 unless its dyn is set." },
            MeterSpec { slot: 12, id: "level_3", unit: "dB", desc: "Level the High mid band hears, -90 unless its dyn is set." },
            MeterSpec { slot: 13, id: "level_4", unit: "dB", desc: "Level the High band hears, -90 unless its dyn is set." },
        ],
        sidechain: true,
        new: || Box::new(Contour::new()),
    },
    hero: hero::hero,
    hero_params: &[IN_PICTURE],
};
use ct_core::Kind as Kind_;

static PRESETS: &[Preset] = &[
    Preset { name: "Vocal in a dense mix", desc: "Rumble out, mud eased, presence up, and harsh loud notes held back", values: &[("low_type", 4.0), ("low_freq", 90.0), ("lowmid_freq", 280.0), ("lowmid_gain", -3.0), ("highmid_freq", 3200.0), ("highmid_gain", 2.5), ("highmid_dyn", -6.0), ("highmid_thresh", -34.0), ("highmid_q", 1.2), ("high_freq", 9500.0), ("high_gain", 3.0)] },
    Preset { name: "Mix bus polish", desc: "A gentle smile for a whole mix: a little weight, a little air", values: &[("low_freq", 70.0), ("low_gain", 1.5), ("lowmid_freq", 320.0), ("lowmid_gain", -1.0), ("lowmid_q", 0.6), ("high_freq", 10_500.0), ("high_gain", 2.0), ("match", 1.0)] },
    Preset { name: "Kick and bass room", desc: "Sidechain a kick: the bass gives way at 60 Hz only while the kick sounds", values: &[("low_type", 1.0), ("low_freq", 60.0), ("low_q", 1.1), ("low_dyn", -9.0), ("low_thresh", -32.0), ("key", 1.0), ("attack", 2.0), ("release", 90.0)] },
    Preset { name: "Vocal pocket", desc: "Sidechain a vocal into this on guitars or synths: 1 to 4 kHz steps aside", values: &[("highmid_freq", 2200.0), ("highmid_q", 0.6), ("highmid_dyn", -6.0), ("highmid_thresh", -40.0), ("lowmid_freq", 500.0), ("lowmid_q", 0.8), ("lowmid_dyn", -2.5), ("lowmid_thresh", -38.0), ("key", 1.0), ("attack", 15.0), ("release", 250.0)] },
    Preset { name: "Boomy guitar tamed", desc: "Low notes that jump out are pulled back, quiet ones keep their body", values: &[("low_type", 4.0), ("low_freq", 70.0), ("lowmid_freq", 170.0), ("lowmid_q", 1.6), ("lowmid_dyn", -8.0), ("lowmid_thresh", -30.0), ("highmid_gain", 1.5), ("highmid_freq", 4500.0), ("release", 220.0)] },
    Preset { name: "Drums, more crack", desc: "Hits get brighter as they get louder; cymbal wash stays put", values: &[("low_freq", 80.0), ("low_gain", 2.0), ("lowmid_freq", 420.0), ("lowmid_gain", -4.0), ("lowmid_q", 1.2), ("highmid_freq", 3800.0), ("highmid_dyn", 6.0), ("highmid_thresh", -38.0), ("highmid_q", 0.7), ("attack", 1.0), ("release", 70.0)] },
    Preset { name: "Telephone", desc: "Narrow, nasal band for a verse or an intro", values: &[("low_type", 5.0), ("low_freq", 480.0), ("low_q", 1.2), ("high_type", 7.0), ("high_freq", 2900.0), ("high_q", 1.2), ("highmid_freq", 1400.0), ("highmid_gain", 7.0), ("highmid_q", 1.4), ("match", 1.0)] },
    Preset { name: "Dark tape tilt", desc: "The whole balance leans warm around 900 Hz", values: &[("lowmid_type", 9.0), ("lowmid_freq", 900.0), ("lowmid_gain", -6.0), ("high_type", 6.0), ("high_freq", 15_000.0), ("low_type", 4.0), ("low_freq", 28.0)] },
    Preset { name: "Clear centre", desc: "Mud leaves the middle and air opens at the sides, for full mixes and pads", values: &[("lowmid_freq", 300.0), ("lowmid_gain", -2.5), ("lowmid_place", 1.0), ("high_freq", 7500.0), ("high_gain", 3.5), ("high_place", 2.0), ("low_type", 5.0), ("low_freq", 110.0), ("low_place", 2.0)] },
];
