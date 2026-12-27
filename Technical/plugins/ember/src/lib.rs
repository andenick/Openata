//! Ember: a saturator with six characters whose loudness follows the input, so what you hear when
//! you turn Drive is colour.

mod core;

use ct_core::*;
use ct_dsp::{
    delay::DelayLine,
    filter::{Biquad, Svf, SvfMode, TiltEq},
    meter::k_weighting,
    shape::{OversamplePhase, Oversampler},
    util::{DcBlock, Noise},
};
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, pos2, vec2};
use core::{Core, FOLD, NAMES};
use std::sync::OnceLock;

params! {
    DRIVE = P::db("drive", "Drive", 0.0, 36.0, 12.0).desc("How hard the sound is pushed into the curve. 0 dB leaves a trace of colour, 12 is clearly warm, above 24 is distortion. Loudness stays put.");
    CHARACTER = P::choice("character", "Character", NAMES, 1).desc("Smooth is gentle and even. Tube blooms an octave above. Iron thickens lows and spares highs. Diode bites in the middle. Fuzz splutters. Fold rings like metal.");
    BIAS = P::pct("bias", "Bias", 0.2).desc("Pushes the wave off centre so the two halves bend differently. Adds even harmonics: rounder and fuller, then lopsided and gritty.");
    FOCUS = P::bipolar("focus", "Focus", 0.0).desc("Which end distorts first. Left feeds the lows harder for thickness, right feeds the highs for fizz and air. The overall balance is restored afterwards.");
    TONE = P::bipolar("tone", "Tone", 0.0).desc("Tilts the coloured sound darker to the left or brighter to the right, around 900 Hz.");
    DYNAMICS = P::bipolar("dynamics", "Dynamics", 0.0).desc("Saturation flattens peaks. Turn right to give the original punch back while keeping the colour, left to flatten further into a dense wall.");
    OUTPUT = P::db("output", "Output", -24.0, 24.0, 0.0).desc("Final level. The level match already handles Drive, so use this only to fit the mix.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blend of untouched and coloured sound. Both are time aligned, so there is no comb filtering.");
    CLEAN_LOW = P::hz("clean_below", "Clean below", 20.0, 1000.0, 20.0).group("Reach").desc("Leaves everything under this frequency undistorted. 100 to 200 Hz keeps a bass solid while its upper harmonics growl. 20 Hz is off.");
    CLEAN_HIGH = P::hz("clean_above", "Clean above", 1000.0, 20000.0, 20000.0).group("Reach").desc("Leaves everything over this frequency undistorted, which keeps cymbals and breath smooth. 20 kHz is off.");
    MATCH = P::choice("match", "Level match", &["Follow", "Fixed"], 0).group("Level").desc("Follow measures loudness before and after and holds them equal, over about a second. Fixed uses one gain worked out for a typical track, so long fades and quiet passages keep their exact shape.");
}

/// Oversampling factor. With first-order antiderivative curves inside.
const OS: usize = 8;
const CURVE_PIVOT: f32 = 900.0;

/// Loudness gain each character needs for ordinary material (decaying noise at -22 dBFS RMS), by drive
/// in 3 dB steps and bias in quarters. The result is in dB.
struct Makeup([[[f32; 5]; 13]; 6]);
fn makeup() -> &'static Makeup {
    static T: OnceLock<Makeup> = OnceLock::new();
    T.get_or_init(|| {
        let sr = 48_000.0;
        let mut n = Noise::new(5);
        n.prepare(sr);
        // Notes that decay, with the weight in the lows that music has.
        let mut x: Vec<f32> = (0..6000).map(|i| (n.pink() + n.brown()) * (-((i % 2000) as f32) / 700.0).exp()).collect();
        let r = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        x.iter_mut().for_each(|v| *v *= 0.08 / r);
        let loud = |f: &mut dyn FnMut(f32) -> f32| {
            let mut k = Weight::new(sr);
            let mut dc = DcBlock::new();
            x.iter().map(|&v| k.tick(dc.tick(f(v))).powi(2)).skip(800).sum::<f32>()
        };
        let dry = loud(&mut |v| v);
        Makeup(std::array::from_fn(|kind| {
            std::array::from_fn(|d| {
                std::array::from_fn(|b| {
                    let mut c = Core::new(sr);
                    c.reset(kind, b as f32 * 0.25);
                    let g = core::gain(kind, d as f32 * 3.0);
                    10.0 * (dry / loud(&mut |v| c.tick(v * g, b as f32 * 0.25))).log10()
                })
            })
        }))
    })
}
impl Makeup {
    fn db(&self, kind: usize, drive: f32, bias: f32) -> f32 {
        let (d, b) = ((drive / 3.0).clamp(0.0, 11.999), (bias * 4.0).clamp(0.0, 3.999));
        let (i, j) = (d as usize, b as usize);
        let (s, t) = (d - i as f32, b - j as f32);
        let g = &self.0[kind];
        (g[i][j] * (1.0 - t) + g[i][j + 1] * t) * (1.0 - s) + (g[i + 1][j] * (1.0 - t) + g[i + 1][j + 1] * t) * s
    }
}

/// K-weighting, so "equally loud" means what a loudness meter means.
struct Weight([Biquad; 2]);
impl Weight {
    fn new(sr: f32) -> Self {
        Self(k_weighting(sr).map(|c| {
            let mut b = Biquad::new();
            b.prepare(sr);
            b.set(c);
            b
        }))
    }
    fn reset(&mut self) {
        self.0.iter_mut().for_each(Biquad::reset);
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let y = self.0[0].tick(x);
        self.0[1].tick(y)
    }
}

struct Channel {
    low: Svf,
    high: Svf,
    pre: TiltEq,
    /// `[now, fading out]`.
    lanes: [Lane; 2],
    dry: DelayLine,
    band: DelayLine,
    k_dry: Weight,
}
struct Lane {
    os: Oversampler,
    core: Core,
    post: TiltEq,
    tone: TiltEq,
    dc: DcBlock,
    k: Weight,
}

struct Ember {
    sr: f32,
    ch: [Channel; 2],
    kind: [usize; 2],
    /// 1 while only the current character sounds; counts up from 0 after a change.
    fade: f32,
    drive: [f32; 2],
    /// Loudness energy of the dry band and of each lane.
    loud_dry: f32,
    loud: [f32; 2],
    trim: [f32; 2],
    /// Unweighted energies: slow dry, slow wet, fast dry, fast wet (two smoothing stages each).
    slow: [f32; 2],
    fast: [[f32; 2]; 2],
    /// Dry squared, wet squared and their product, for the share of new sound.
    corr: [f32; 3],
    peak: f32,
    meter: [f32; 2],
}

impl Ember {
    fn new() -> Self {
        let lane = || Lane { os: Oversampler::new(), core: Core::new(384_000.0), post: TiltEq::new(), tone: TiltEq::new(), dc: DcBlock::new(), k: Weight::new(48_000.0) };
        let ch = || Channel { low: Svf::new(), high: Svf::new(), pre: TiltEq::new(), lanes: [lane(), lane()], dry: DelayLine::new(), band: DelayLine::new(), k_dry: Weight::new(48_000.0) };
        Self {
            sr: 48_000.0,
            ch: [ch(), ch()],
            kind: [usize::MAX, 0],
            fade: 1.0,
            drive: [0.0; 2],
            loud_dry: 0.0,
            loud: [0.0; 2],
            trim: [1.0; 2],
            slow: [0.0; 2],
            fast: [[0.0; 2]; 2],
            corr: [0.0; 3],
            peak: 0.0,
            meter: [0.0; 2],
        }
    }
}

const FLOOR: f32 = 1e-7;

impl Processor for Ember {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        makeup();
        for c in &mut self.ch {
            c.low.prepare(sr);
            c.high.prepare(sr);
            c.pre.prepare(sr);
            c.dry.prepare(sr, 10.0);
            c.band.prepare(sr, 10.0);
            c.k_dry = Weight::new(sr);
            for l in &mut c.lanes {
                l.os.prepare(sr, OS, OversamplePhase::Linear);
                l.core.prepare(sr * OS as f32);
                l.post.prepare(sr);
                l.tone.prepare(sr);
                l.dc.prepare(sr);
                l.k = Weight::new(sr);
            }
        }
        self.reset();
    }
    fn reset(&mut self) {
        for c in &mut self.ch {
            c.low.reset();
            c.high.reset();
            c.pre.reset();
            c.dry.reset();
            c.band.reset();
            c.k_dry.reset();
            for l in &mut c.lanes {
                l.os.reset();
                l.core.reset(0, 0.0);
                l.post.reset();
                l.tone.reset();
                l.dc.reset();
                l.k.reset();
            }
        }
        self.kind = [usize::MAX, 0];
        self.fade = 1.0;
        self.loud_dry = 0.0;
        self.loud = [0.0; 2];
        self.slow = [0.0; 2];
        self.fast = [[0.0; 2]; 2];
        self.corr = [0.0; 3];
        self.peak = 0.0;
        self.meter = [0.0; 2];
    }
    fn latency(&self) -> usize {
        self.ch[0].lanes[0].os.latency()
    }
    fn tail(&self) -> f32 {
        0.2
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let n = c.n;
        let (drive, bias) = (c.get(DRIVE), c.get(BIAS));
        let kind = c.choice(CHARACTER);
        let first = self.kind[0] == usize::MAX;
        let mut fresh = first;
        // One change at a time: a new choice waits until the last crossfade is over.
        if first || (kind != self.kind[0] && self.fade >= 1.0) {
            if !first {
                self.ch.iter_mut().for_each(|c| c.lanes.swap(0, 1));
                self.kind[1] = self.kind[0];
                self.loud[1] = self.loud[0];
                self.trim[1] = self.trim[0];
                self.drive[1] = self.drive[0];
                self.fade = 0.0;
            }
            self.kind[0] = kind;
            for ch in &mut self.ch {
                let l = &mut ch.lanes[0];
                l.os.reset();
                l.core.reset(kind, bias);
                l.post.reset();
                l.tone.reset();
                l.dc.reset();
                l.k.reset();
            }
            // Expect what the table says until there is something to measure.
            let g = 10f32.powf(makeup().db(kind, drive, bias) / 10.0);
            self.loud[0] = self.loud_dry / g;
            self.trim[0] = g.sqrt();
            self.drive[0] = core::gain(kind, drive);
            fresh = true;
        }
        if fresh || c.any_changed(&[FOCUS, TONE, CLEAN_LOW, CLEAN_HIGH]) {
            // 24 dB between the ends at full turn.
            let (f, t) = (c.get(FOCUS) * 12.0, c.get(TONE) * 6.0);
            for ch in &mut self.ch {
                ch.low.set(SvfMode::Highpass, c.get(CLEAN_LOW), 0.707, 0.0);
                ch.high.set(SvfMode::Lowpass, c.get(CLEAN_HIGH).min(0.45 * c.sr), 0.707, 0.0);
                ch.pre.set(CURVE_PIVOT, f);
                for l in &mut ch.lanes {
                    l.post.set(CURVE_PIVOT, -f);
                    l.tone.set(CURVE_PIVOT, t);
                }
            }
        }
        let (use_low, use_high) = (c.get(CLEAN_LOW) > 20.5, c.get(CLEAN_HIGH) < 19_500.0);
        let lanes = if self.fade < 1.0 { 2 } else { 1 };
        let lat = self.latency();

        let mut dry = [[0.0f32; engine::CHUNK]; 2];
        let mut band = [[0.0f32; engine::CHUNK]; 2];
        let mut wet = [[[0.0f32; engine::CHUNK]; 2]; 2];
        let mut plain = [[0.0f32; engine::CHUNK]; 2];
        let drives: [(f32, f32); 2] = std::array::from_fn(|k| (self.drive[k], core::gain(self.kind[k].min(FOLD), drive)));
        let mut energy_dry = 0.0;
        let mut energy = [0.0f32; 2];
        for (ci, x) in [&*l, &*r].into_iter().enumerate() {
            let ch = &mut self.ch[ci];
            let mut bias_r = c.ramp(BIAS);
            let mut g = drives.map(|(a, b)| Ramp::new(a, b, n));
            for i in 0..n {
                let x = x[i];
                let mut b = x;
                if use_low {
                    b = ch.low.tick(b);
                }
                if use_high {
                    b = ch.high.tick(b);
                }
                ch.dry.push(x);
                ch.band.push(b);
                dry[ci][i] = ch.dry.read(lat);
                band[ci][i] = ch.band.read(lat);
                energy_dry += ch.k_dry.tick(band[ci][i]).powi(2);
                let driven = ch.pre.tick(b);
                self.peak = self.peak.max(driven.abs());
                let bias = bias_r.tick();
                for k in 0..lanes {
                    let ln = &mut ch.lanes[k];
                    let v = driven * g[k].tick();
                    let core = &mut ln.core;
                    let y = ln.os.tick(v, |v| core.tick(v, bias));
                    let y = ln.post.tick(ln.dc.tick(y));
                    if k == 0 {
                        plain[ci][i] = y;
                    }
                    let y = ln.tone.tick(y);
                    wet[k][ci][i] = y;
                }
            }
        }
        for (d, t) in self.drive.iter_mut().zip(drives) {
            *d = t.1;
        }
        self.peak *= (-(n as f32) / (0.7 * c.sr)).exp();

        // Give back or take away the dynamics the curve removed: compare the fast envelope before
        // and after, relative to their slow averages.
        let amount = c.get(DYNAMICS);
        let coef = |ms: f32| 1.0 - (-1000.0 / (ms * c.sr)).exp();
        let (k_fast, k_slow) = (coef(8.0), coef(900.0));
        for i in 0..n {
            let e = [&band, &plain].map(|b| b[0][i] * b[0][i] + b[1][i] * b[1][i]);
            for (k, e) in e.into_iter().enumerate() {
                self.slow[k] += (e - self.slow[k]) * k_slow;
                let f = &mut self.fast[k];
                f[0] += (e - f[0]) * k_fast;
                f[1] += (f[0] - f[1]) * k_fast;
            }
            if amount.abs() > 1e-3 {
                let held = (self.fast[0][1] + FLOOR) / (self.fast[1][1] + FLOOR);
                let usual = (self.slow[0] + FLOOR) / (self.slow[1] + FLOOR);
                let g = (held / usual).clamp(0.03, 30.0).powf(0.5 * amount);
                for lane in &mut wet[..lanes] {
                    lane[0][i] *= g;
                    lane[1][i] *= g;
                }
            }
        }
        // Loudness match.
        for (k, e) in energy.iter_mut().enumerate().take(lanes) {
            for (ci, ch) in self.ch.iter_mut().enumerate() {
                for &y in &wet[k][ci][..n] {
                    *e += ch.lanes[k].k.tick(y).powi(2);
                }
            }
        }
        let k = 1.0 - (-(n as f32) / (1.0 * c.sr)).exp();
        self.loud_dry += (energy_dry / n as f32 - self.loud_dry) * k;
        let mut trims = [(1.0, 1.0); 2];
        for j in 0..lanes {
            self.loud[j] += (energy[j] / n as f32 - self.loud[j]) * k;
            let table = 10f32.powf(makeup().db(self.kind[j], drive, bias) / 10.0);
            let g = if c.choice(MATCH) == 0 { (self.loud_dry + FLOOR) / (self.loud[j] + FLOOR / table) } else { table };
            let target = g.sqrt().clamp(0.01, 16.0);
            // A quick glide hides changes of mode and of Drive.
            let now = if first { target } else { self.trim[j] + (target - self.trim[j]) * (1.0 - (-(n as f32) / (0.03 * c.sr)).exp()) };
            trims[j] = (self.trim[j], now);
            self.trim[j] = now;
        }
        let mut t = trims.map(|(a, b)| Ramp::new(a, b, n));
        let step = 1.0 / (0.03 * c.sr);
        let (mut mix, mut out) = (c.ramp(MIX), c.ramp_db(OUTPUT));
        let mut heard = 0.0;
        for i in 0..n {
            let g = [t[0].tick(), t[1].tick()];
            if self.fade < 1.0 {
                self.fade = (self.fade + step).min(1.0);
            }
            // Smooth start and end; the two characters are strongly correlated, so the weights add to 1.
            let f = self.fade * self.fade * (3.0 - 2.0 * self.fade);
            let (m, o) = (mix.tick(), out.tick());
            for (ci, x) in [&mut *l, &mut *r].into_iter().enumerate() {
                let mut y = wet[0][ci][i] * g[0] * f;
                if lanes == 2 {
                    y += wet[1][ci][i] * g[1] * (1.0 - f);
                }
                heard += y * y;
                // Only the difference is mixed in, so the clean part and Mix 0 are exact.
                x[i] = (dry[ci][i] + m * (y - band[ci][i])) * o;
                let (a, b) = (band[ci][i], plain[ci][i]);
                for (z, v) in self.corr.iter_mut().zip([a * a, b * b, a * b]) {
                    *z += (v - *z) * k_slow;
                }
            }
        }
        // What the picture and the agent read.
        let [aa, bb, ab] = self.corr;
        let new = if aa * bb > 1e-14 { (1.0 - ab * ab / (aa * bb)).clamp(1e-6, 1.0) } else { 1e-6 };
        let km = 1.0 - (-(n as f32) / (0.4 * c.sr)).exp();
        self.meter[0] += (energy_dry / n as f32 - self.meter[0]) * km;
        self.meter[1] += (energy[0] / n as f32 * self.trim[0] * self.trim[0] - self.meter[1]) * km;
        let lufs = |e: f32| -0.691 + 10.0 * (e + 1e-12).log10();
        c.viz.set(0, 20.0 * (self.peak + 1e-6).log10());
        c.viz.set(1, 20.0 * self.trim[0].log10());
        c.viz.set(2, 10.0 * new.log10());
        c.viz.set(3, lufs(self.meter[0]));
        c.viz.set(4, lufs(self.meter[1]));
        c.viz.set(5, if heard > 1e-9 { 1.0 } else { 0.0 });
    }
}

fn hero(h: &mut Hero) {
    let r = h.rect;
    let (kind, drive, bias) = (h.p(CHARACTER) as usize, h.p(DRIVE), h.p(BIAS));
    let live = h.slot(5) > 0.5;
    // The level that is actually playing, or a typical one when nothing is.
    let level = if live { h.slot(0).clamp(-48.0, 6.0) } else { -9.0 };
    let amp = 10f32.powf(level / 20.0);
    let now = core::probe(kind, drive, bias, amp);
    let full = core::probe(kind, drive, bias, 1.0);

    // Left: what goes in against what comes out.
    let side = r.height() - 16.0;
    let sq = Rect::from_min_size(r.min, vec2(side, side));
    let lo = h.th.field_lo;
    h.block(sq, 0.0, lo);
    let c = sq.center();
    h.segment(pos2(sq.left(), c.y), pos2(sq.right(), c.y), 1.0, 0.25);
    h.segment(pos2(c.x, sq.top()), pos2(c.x, sq.bottom()), 1.0, 0.25);
    h.segment(sq.left_bottom(), sq.right_top(), 1.0, 0.25);
    let top = full.orbit.iter().fold(0.05f32, |a, p| a.max(p.1.abs()));
    let at = |p: &(f32, f32)| c + vec2(p.0.clamp(-1.0, 1.0) * side * 0.47, -p.1 / top * side * 0.43);
    let close = |o: &[(f32, f32)]| -> Vec<Pos2> { o.iter().chain(o.first()).map(&at).collect() };
    h.line_a(close(&full.orbit), 1.5, 0.45);
    h.line(close(&now.orbit), 4.0);
    h.note(pos2(sq.left(), r.bottom() + 2.0), Align2::LEFT_BOTTOM, "In");
    h.note(pos2(sq.right(), r.bottom() + 2.0), Align2::RIGHT_BOTTOM, format!("{level:.0} dB peak"));

    // Middle: the harmonics a held note gets at that level.
    let bars = Rect::from_min_max(pos2(sq.right() + 52.0, r.top()), pos2(r.right() - 136.0, sq.bottom()));
    let w = bars.width() / 12.0;
    let (floor, first) = (-72.0, now.harmonics[0].max(1e-9));
    for db in [0.0, -24.0, -48.0] {
        let y = bars.top() + db / floor * bars.height();
        h.note(pos2(bars.left() - 6.0, y + if db == 0.0 { 6.0 } else { 0.0 }), Align2::RIGHT_CENTER, if db == 0.0 { "0 dB".into() } else { format!("{db}") });
    }
    for (k, a) in now.harmonics.iter().enumerate() {
        let db = 20.0 * (a / first).max(1e-6).log10();
        let t = ((db - floor) / -floor).clamp(0.0, 1.3).min(1.0);
        let x = bars.left() + k as f32 * w;
        let cell = Rect::from_min_max(pos2(x + 4.0, bars.top()), pos2(x + w - 4.0, bars.bottom()));
        h.block(cell, 2.0, lo);
        let bar = Rect::from_min_max(pos2(cell.left(), cell.bottom() - (t * cell.height()).max(2.0)), cell.max);
        // Even harmonics are open, odd ones solid: roundness against edge at a glance.
        let ink = h.th.ink;
        h.block(bar, 2.0, ink);
        if k % 2 == 1 && bar.height() > 8.0 {
            let hi = h.th.field_hi;
            h.block(bar.shrink(2.5), 1.0, hi);
        }
        for g in [24.0, 48.0] {
            let y = cell.top() + g / 72.0 * cell.height();
            if y < bar.top() {
                h.segment(pos2(cell.left(), y), pos2(cell.right(), y), 1.0, 0.25);
            }
        }
        h.note(pos2(cell.center().x, r.bottom() + 2.0), Align2::CENTER_BOTTOM, if k == 0 { "Note".into() } else { format!("{}", k + 1) });
    }

    // Right: the two promises in numbers.
    let x = r.right();
    h.title(pos2(x, r.top()), Align2::RIGHT_TOP, "New sound");
    let new = h.slot(2);
    h.number(pos2(x, r.top() + 18.0), Align2::RIGHT_TOP, 28.0, if live { format!("{:.0} %", 100.0 * 10f32.powf(new / 20.0)) } else { "-".into() });
    h.title(pos2(x, r.top() + 72.0), Align2::RIGHT_TOP, "Loudness");
    let diff = if live { h.slot(4) - h.slot(3) } else { 0.0 };
    h.number(pos2(x, r.top() + 90.0), Align2::RIGHT_TOP, 28.0, format!("{:+.1}", if diff.abs() < 0.05 { 0.0 } else { diff }));
    let trim = h.slot(1);
    if live {
        h.note(pos2(x, r.top() + 126.0), Align2::RIGHT_TOP, format!("LU, after {trim:+.1} dB"));
        h.note(pos2(x, r.top() + 142.0), Align2::RIGHT_TOP, "of level match");
    }
    let key = pos2(x, r.bottom() - 26.0);
    for (k, name) in ["Even", "Odd"].into_iter().enumerate() {
        let t = h.note(key + vec2(0.0, 14.0 * k as f32), Align2::RIGHT_CENTER, name);
        let s = Rect::from_center_size(pos2(x - 40.0, t.center().y), vec2(9.0, 9.0));
        let (ink, hi) = (h.th.ink, h.th.field_hi);
        h.block(s, 1.0, ink);
        if k == 0 {
            h.block(s.shrink(2.0), 0.0, hi);
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "ember",
        name: "Ember",
        kind: Kind::Effect,
        family: Family::Colour,
        tagline: "Six kinds of saturation, always level matched",
        guide: "Use Ember to add harmonics: warmth on a bus, presence on a bass or vocal, or outright distortion. Pick Character first, then raise Drive until you hear it and back off a little. Loudness is held equal to the input, so what changes is only colour; compare with Mix at 0. Start at Drive 6 to 12 dB for buses, 12 to 20 for single tracks. Bias adds octave-type warmth. If the bass turns muddy set Clean below to 120 Hz; if cymbals get harsh set Clean above to 6 kHz. If the track loses punch, turn Dynamics right. The new_sound meter reads about -40 dB for a trace, -25 for warm, above -12 for distorted.",
        params: PARAMS,
        presets: &[
            Preset { name: "Bass that speaks", desc: "Bass guitar or synth bass audible on small speakers, low end untouched", values: &[("character", 3.0), ("drive", 21.0), ("bias", 0.3), ("clean_below", 130.0), ("tone", -0.2)] },
            Preset { name: "Mix bus glue", desc: "Gentle density for a whole mix; nearly invisible until bypassed", values: &[("character", 0.0), ("drive", 4.0), ("bias", 0.1), ("clean_above", 9000.0), ("dynamics", 0.3)] },
            Preset { name: "Vocal warmth", desc: "Tube bloom that brings a lead vocal forward without harshness", values: &[("character", 1.0), ("drive", 13.0), ("bias", 0.3), ("focus", -0.15), ("clean_above", 7000.0)] },
            Preset { name: "Iron low end", desc: "Thickens kick, 808 and drum bus lows, leaves cymbals alone", values: &[("character", 2.0), ("drive", 16.0), ("bias", 0.15), ("dynamics", 0.35)] },
            Preset { name: "Drums with teeth", desc: "Hard drum saturation that keeps the hits", values: &[("character", 3.0), ("drive", 24.0), ("bias", 0.1), ("dynamics", 0.6), ("mix", 0.7)] },
            Preset { name: "Air exciter", desc: "Fresh high harmonics on dull recordings, blended in", values: &[("character", 0.0), ("drive", 16.0), ("focus", 0.8), ("bias", 0.45), ("clean_below", 900.0), ("mix", 0.5)] },
            Preset { name: "Flattened wall", desc: "Everything pressed into one dense sheet, for parallel use or noise walls", values: &[("character", 1.0), ("drive", 30.0), ("dynamics", -0.8), ("tone", -0.25)] },
            Preset { name: "Dying battery", desc: "Spluttering fuzz for synth leads and guitar", values: &[("character", 4.0), ("drive", 20.0), ("bias", 0.6), ("tone", -0.35)] },
            Preset { name: "Metal bowl", desc: "Wavefolding that turns plain sines and pads into ringing tones", values: &[("character", 5.0), ("drive", 22.0), ("bias", 0.35), ("tone", -0.3)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "input_peak", unit: "dBFS", desc: "Peak level going into the curve, before Drive." },
            MeterSpec { slot: 1, id: "level_match", unit: "dB", desc: "Gain applied after the curve to keep loudness equal." },
            MeterSpec { slot: 2, id: "new_sound", unit: "dB", desc: "Energy the curve created, relative to its whole output. -40 is a trace, -25 warm, above -12 distorted." },
            MeterSpec { slot: 3, id: "loudness_in", unit: "LUFS", desc: "Momentary loudness of the part being coloured, before." },
            MeterSpec { slot: 4, id: "loudness_out", unit: "LUFS", desc: "The same after colouring and level match. Should sit within 1 of loudness_in." },
        ],
        sidechain: false,
        new: || Box::new(Ember::new()),
    },
    hero,
    hero_params: &[],
};
