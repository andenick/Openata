//! Reel: a tape machine. Record equaliser, magnetic hysteresis, playback head, transport, hiss.

mod deck;
mod motion;

use ct_core::*;
use ct_dsp::{
    delay::DelayLine,
    meter::k_weighting,
    filter::{Biquad, BiquadCoeffs, OnePole},
    shape::{Hysteresis, OversamplePhase, Oversampler},
    util::{DcBlock, Noise},
};
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, pos2, vec2};
use deck::*;
use motion::{Dropout, Motion, reach};
use std::sync::OnceLock;

params! {
    DRIVE = P::db("drive", "Drive", -12.0, 24.0, 4.0).desc("Level printed to tape. Low is clean, around 6 dB thickens and rounds peaks, above 12 squashes and growls. Playback level is adjusted to match.");
    SPEED = P::choice("speed", "Speed", SPEEDS, 1).desc("30 ips is open and firm. 15 ips is the classic rock and soul weight. 7.5 and below lose treble, hiss more and saturate cymbals and esses first.");
    BIAS = P::bipolar("bias", "Bias", 0.0).desc("Left is under-biased: brighter, rougher, quiet detail turns gritty. Right is over-biased: smooth, darker, forgiving on harsh sources.");
    WOW = P::skew("wow", "Wow", 0.0, 80.0, 14.0, 3.0).unit(Unit::Cents).desc("Slow pitch drift, as the largest deviation in cents. 3 is a healthy machine, 10 is nostalgic, 30 and up is seasick.");
    FLUTTER = P::skew("flutter", "Flutter", 0.0, 60.0, 12.0, 2.0).unit(Unit::Cents).desc("Fast pitch shiver, as the largest deviation in cents. A little blurs and thickens held notes; a lot warbles like a worn cassette.");
    HISS = P::db("hiss", "Hiss", -90.0, -30.0, -80.0).desc("Tape noise level at 15 ips on Studio tape. Slower speeds and older formulas add to it. Fully left is silent.");
    OUTPUT = P::db("output", "Output", -24.0, 24.0, 0.0).desc("Final level. Drive is already compensated, so this is for fitting the mix.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blend with the untouched sound. With some Wow or Flutter, half way gives tape flanging.");
    TAPE = P::choice("tape", "Tape", TAPES, 0).group("Deck").desc("Studio is balanced. Vintage saturates earlier with more hiss. Modern is cleaner and takes more level. Cassette is hot, noisy and soft.");
    BUMP = P::lin("bump", "Head bump", 0.0, 2.0, 1.0).unit(Unit::Percent).group("Deck").desc("The low-end lift of a playback head: 3 dB at 100 %. It sits near 100 Hz at 30 ips, 60 Hz at 15 and lower when slower.");
    AGE = P::pct("age", "Age", 0.0).group("Deck").desc("Wear. Treble fades as the tape lifts off the head, noise clings to the notes, and the level starts to drop out for moments.");
    AZIMUTH = P::lin("azimuth", "Azimuth", 0.0, 0.3, 0.008).unit(Unit::Ms).group("Deck").desc("Tilt of the playback head, as the delay between left and right. A touch widens; more hollows out the treble in mono.");
    WOW_RATE = P::log("wow_rate", "Wow rate", 0.3, 4.0, 0.7).unit(Unit::Hz).group("Motion").desc("How often the slow drift swings. 0.55 Hz is a warped record, 2 Hz a slipping reel.");
    FLUTTER_RATE = P::log("flutter_rate", "Flutter rate", 5.0, 30.0, 9.0).unit(Unit::Hz).group("Motion").desc("Speed of the shiver. Under 8 Hz reads as warble, above 15 Hz as roughness.");
}

const OS: usize = 4;
/// Room for ordinary wow and flutter inside the reported latency.
const CENTRE_S: f32 = 0.001;
/// Loop width of Studio tape at neutral bias.
const WIDTH: f32 = 0.45;

/// Gain that keeps decaying noise at -26 dBFS RMS equally loud, over drive in 3 dB steps from
/// -12 - 4 dB up and loop width in fifths. In dB.
struct Makeup([[f32; 6]; 17]);
const LOWEST: f32 = -18.0;
fn makeup() -> &'static Makeup {
    static T: OnceLock<Makeup> = OnceLock::new();
    T.get_or_init(|| {
        let mut n = Noise::new(5);
        n.prepare(48_000.0);
        let mut x: Vec<f32> = (0..4000).map(|i| (n.pink() + n.brown()) * (-((i % 2000) as f32) / 700.0).exp()).collect();
        let r = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        x.iter_mut().for_each(|v| *v *= 0.05 / r);
        // K-weighted, so that it is loudness which stays put.
        let loud = |f: &mut dyn FnMut(f32) -> f32| -> f32 {
            let mut k = k_weighting(48_000.0).map(|c| {
                let mut b = Biquad::new();
                b.set(c);
                b
            });
            x.iter()
                .map(|&v| {
                    let y = k[0].tick(f(v));
                    k[1].tick(y).powi(2)
                })
                .sum()
        };
        let dry = loud(&mut |v| v);
        Makeup(std::array::from_fn(|d| {
            std::array::from_fn(|w| {
                let mut h = Hysteresis::new();
                h.set(0.0, w as f32 * 0.2);
                let g = 10f32.powf((LOWEST + 3.0 * d as f32) / 20.0);
                let wet = loud(&mut |v| h.tick(v * g));
                10.0 * (dry / wet).log10()
            })
        }))
    })
}
impl Makeup {
    fn gain(&self, drive: f32, width: f32) -> f32 {
        let (d, w) = (((drive - LOWEST) / 3.0).clamp(0.0, 15.999), (width * 5.0).clamp(0.0, 4.999));
        let (i, j) = (d as usize, w as usize);
        let (s, t) = (d - i as f32, w - j as f32);
        let g = &self.0;
        let db = (g[i][j] * (1.0 - t) + g[i][j + 1] * t) * (1.0 - s) + (g[i + 1][j] * (1.0 - t) + g[i + 1][j + 1] * t) * s;
        10f32.powf(db / 20.0)
    }
}

/// Playback coefficients for the low end: bump, the dip above it, and the roll-off below.
fn low_end(sr: f32, f: f32, amount: f32) -> [BiquadCoeffs; 3] {
    [
        BiquadCoeffs::peak(sr, f, 1.1, 3.2 * amount),
        BiquadCoeffs::peak(sr, f * 2.3, 1.2, -1.1 * amount),
        BiquadCoeffs::highpass(sr, f * 0.32, 0.62),
    ]
}
/// Bias trims the treble that reaches the tape: under-biasing leaves more of it.
fn bias_db(bias: f32) -> f32 {
    if bias < 0.0 { -3.5 * bias } else { -6.0 * bias }
}

struct Channel {
    dry: DelayLine,
    record: Biquad,
    trim: Biquad,
    os: Oversampler,
    tape: Hysteresis,
    play: Biquad,
    low: [Biquad; 3],
    line: DelayLine,
    dc: DcBlock,
    hiss: Noise,
    rise: OnePole,
    rough: Noise,
    rough_lp: OnePole,
    env: f32,
    drop: Dropout,
}

struct Reel {
    sr: f32,
    ch: [Channel; 2],
    fir: LossFir,
    motion: Motion,
    centre: f32,
    drive: [f32; 2],
    /// Emphasis dB, bump pitch in octaves, bump amount, bias treble dB, loop width: gliding.
    gear: [f32; 5],
    hiss: f32,
    dip: [f32; 2],
    slip: f32,
    /// Picture: samples since the last history point, and peaks since then.
    count: usize,
    peaks: [f32; 2],
    first: bool,
}

impl Reel {
    fn new() -> Self {
        let ch = |k: u64| Channel {
            dry: DelayLine::new(),
            record: Biquad::new(),
            trim: Biquad::new(),
            os: Oversampler::new(),
            tape: Hysteresis::new(),
            play: Biquad::new(),
            low: std::array::from_fn(|_| Biquad::new()),
            line: DelayLine::new(),
            dc: DcBlock::new(),
            hiss: Noise::new(40 + k),
            rise: OnePole::new(),
            rough: Noise::new(50 + k),
            rough_lp: OnePole::new(),
            env: 0.0,
            drop: Dropout::new(60 + k),
        };
        Self {
            sr: 48_000.0,
            ch: [ch(0), ch(1)],
            fir: LossFir::new(),
            motion: Motion::new(),
            centre: 0.0,
            drive: [1.0; 2],
            gear: [0.0; 5],
            hiss: 0.0,
            dip: [1.0; 2],
            slip: 0.0,
            count: 0,
            peaks: [0.0; 2],
            first: true,
        }
    }
    fn width(c: &Ctx) -> f32 {
        (WIDTH + FORMULAS[c.choice(TAPE)].width - 0.35 * c.get(BIAS)).clamp(0.02, 0.98)
    }
}

impl Processor for Reel {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        makeup();
        self.fir.prepare(sr);
        self.motion.prepare(sr);
        for c in &mut self.ch {
            c.dry.prepare(sr, 12.0);
            // The deepest wow at the slowest rate, plus flutter and azimuth.
            c.line.prepare(sr, 1000.0 * (2.0 * reach(80.0, 0.3, 60.0, 5.0) + CENTRE_S) + 5.0);
            for f in [&mut c.record, &mut c.trim, &mut c.play].into_iter().chain(&mut c.low) {
                f.prepare(sr);
            }
            c.os.prepare(sr, OS, OversamplePhase::Linear);
            c.tape.prepare(sr * OS as f32);
            c.dc.prepare(sr);
            c.hiss.prepare(sr);
            c.rise.prepare(sr);
            c.rise.set_freq(2800.0);
            c.rough.prepare(sr);
            c.rough_lp.prepare(sr);
            c.rough_lp.set_freq(1800.0);
        }
        self.reset();
    }
    fn reset(&mut self) {
        self.fir.reset();
        self.motion.reset();
        for (k, c) in self.ch.iter_mut().enumerate() {
            c.dry.reset();
            c.line.reset();
            for f in [&mut c.record, &mut c.trim, &mut c.play].into_iter().chain(&mut c.low) {
                f.reset();
            }
            c.os.reset();
            c.tape.reset();
            c.dc.reset();
            c.rise.reset();
            c.rough_lp.reset();
            c.env = 0.0;
            c.drop = Dropout::new(60 + k as u64);
        }
        self.dip = [1.0; 2];
        self.first = true;
    }
    fn latency(&self) -> usize {
        self.ch[0].os.latency() + self.fir.latency() + (CENTRE_S * self.sr) as usize
    }
    fn tail(&self) -> f32 {
        0.3
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr, speed) = (c.n, c.sr, c.choice(SPEED));
        let formula = &FORMULAS[c.choice(TAPE)];
        let (bias, age) = (c.get(BIAS), c.get(AGE));
        let width = Self::width(c);
        let first = std::mem::take(&mut self.first);
        self.fir.set(speed, (age * 200.0).round() / 200.0, sr);
        if first {
            self.fir.reset();
        }
        self.fir.glide(n, sr);
        // Choices glide like everything else: the machine changes gear, the sound does not jump.
        let want = [EMPHASIS_DB[speed], BUMP_HZ[speed].log2(), c.get(BUMP), bias_db(bias), width];
        if first || self.gear.iter().zip(&want).any(|(a, b)| (a - b).abs() > 1e-6) {
            let k = if first { 1.0 } else { 1.0 - (-(n as f32) / (0.02 * sr)).exp() };
            for (a, b) in self.gear.iter_mut().zip(want) {
                *a += (b - *a) * k;
                if (*a - b).abs() < 2e-4 {
                    *a = b;
                }
            }
            let [e, hz, bump, trim, width] = self.gear;
            let low = low_end(sr, hz.exp2(), bump);
            for ch in &mut self.ch {
                ch.record.set(BiquadCoeffs::high_shelf(sr, EMPHASIS_HZ, 0.6, e));
                ch.play.set(BiquadCoeffs::high_shelf(sr, EMPHASIS_HZ, 0.6, -e));
                ch.trim.set(BiquadCoeffs::high_shelf(sr, 7000.0, 0.6, trim));
                ch.low.iter_mut().zip(low).for_each(|(f, k)| f.set(k));
                ch.tape.set(0.0, width);
            }
        }
        let width = self.gear[4];
        let hot = c.get(DRIVE) + formula.hot;
        let target = [10f32.powf(hot / 20.0), makeup().gain(hot, width)];
        if first {
            self.drive = target;
        }
        // Choice changes glide too.
        let k = 1.0 - (-(n as f32) / (0.015 * sr)).exp();
        let old = self.drive;
        for (d, t) in self.drive.iter_mut().zip(target) {
            *d += (t - *d) * k;
        }
        let mut gin = Ramp::new(old[0], self.drive[0], n);
        let mut gout = Ramp::new(old[1], self.drive[1], n);

        let floor = c.get(HISS);
        let hiss = if floor <= -89.5 { 0.0 } else { 10f32.powf((floor + formula.hiss + HISS_DB[speed]) / 20.0) };
        let mut hiss_r = Ramp::new(if first { hiss } else { self.hiss }, hiss, n);
        self.hiss = hiss;

        let (wow, wow_hz, fl, fl_hz) = (c.get(WOW), c.get(WOW_RATE), c.get(FLUTTER), c.get(FLUTTER_RATE));
        // Small motion fits inside the reported latency; larger motion has to run later than that.
        let need = (reach(wow, wow_hz, fl, fl_hz) * sr + 2.0).max((CENTRE_S * sr).floor());
        if first {
            self.centre = need;
            self.slip = c.get(AZIMUTH) * 0.001 * sr;
        }
        let k_centre = 1.0 - (-1.0 / (0.25 * sr)).exp();
        let (mut wow_r, mut fl_r, mut slip_r) = (c.ramp(WOW), c.ramp(FLUTTER), c.ramp(AZIMUTH));
        let dips: [(f32, f32); 2] = std::array::from_fn(|k| {
            let db = self.ch[k].drop.tick(age, sr / n as f32);
            (self.dip[k], 10f32.powf(db / 20.0))
        });
        let mut dip = dips.map(|(a, b)| Ramp::new(a, b, n));
        self.dip = dips.map(|d| d.1);
        let rough = 0.1 * age * age + 0.0015;
        let lat = self.latency();
        let (mut mix, mut out) = (c.ramp(MIX), c.ramp_db(OUTPUT));
        let k_env = 1.0 - (-1.0 / (0.006 * sr)).exp();
        for i in 0..n {
            let (gi, go, gh) = (gin.tick(), gout.tick(), hiss_r.tick());
            self.centre += (need - self.centre) * k_centre;
            let offset = self.motion.tick(wow_r.tick(), wow_hz, fl_r.tick(), fl_hz);
            let slip = slip_r.tick() * 0.001 * sr;
            let (m, o) = (mix.tick(), out.tick());
            self.fir.push();
            for (k, x) in [&mut *l, &mut *r].into_iter().enumerate() {
                let ch = &mut self.ch[k];
                let dry = x[i];
                ch.dry.push(dry);
                let v = ch.trim.tick(ch.record.tick(dry)) * gi;
                let tape = &mut ch.tape;
                let mut y = ch.os.tick(v, |v| tape.tick(v)) * go;
                // Wear roughens the magnetisation, so this noise comes and goes with the notes.
                ch.env += (y.abs() - ch.env) * k_env;
                let rasp = ch.rough_lp.tick_lp(ch.rough.white());
                y += rasp * ch.env * rough * 5.0;
                y *= dip[k].tick();
                y = ch.play.tick(ch.dc.tick(y));
                for f in &mut ch.low {
                    y = f.tick(y);
                }
                // Hiss rises with frequency before the head loses the top again.
                let w = ch.hiss.white();
                let (lo, hi) = ch.rise.tick_both(w);
                y += (0.55 * lo + 1.35 * hi) * gh * 1.62;
                ch.line.push(self.fir.tick(k, y));
                let at = self.centre + offset + if k == 1 { slip } else { 0.0 };
                let wet = ch.line.read_cubic(at);
                let d = ch.dry.read(lat);
                x[i] = (d + m * (wet - d)) * o;
                self.peaks[0] = self.peaks[0].max(d.abs());
                self.peaks[1] = self.peaks[1].max(x[i].abs());
            }
        }
        c.viz.set(0, self.motion.cents);
        c.viz.set(1, 20.0 * self.dip[0].min(self.dip[1]).max(1e-6).log10());
        c.viz.set(2, 1000.0 * (self.centre / sr - CENTRE_S).max(0.0));
        self.count += n;
        // 512 points make two seconds.
        if self.count as f32 >= sr / 256.0 {
            self.count = 0;
            c.viz.push(0, self.motion.cents);
            c.viz.push(1, self.peaks[0]);
            c.viz.push(2, self.peaks[1]);
            self.peaks = [0.0; 2];
        }
    }
}

fn hero(h: &mut Hero) {
    let r = h.rect;
    let (speed, wow, fl) = (h.p(SPEED) as usize, h.p(WOW), h.p(FLUTTER));
    // Left: two seconds of tape. It rides up when the pitch is sharp and down when it is flat, and
    // carries the signal printed on it.
    let tape = Rect::from_min_max(r.min, pos2(r.left() + r.width() * 0.62, r.bottom()));
    let mid = tape.center().y;
    let range = ((wow + fl) * 1.25).max(8.0);
    let travel = tape.height() * 0.5 - 58.0;
    let step = [2.0, 5.0, 10.0, 20.0, 50.0, 100.0].into_iter().find(|s| range / s < 1.6).unwrap_or(100.0);
    let y_of = |cents: f32| mid - (cents / range).clamp(-1.15, 1.15) * travel;
    for k in [-1.0, 1.0] {
        let y = y_of(k * step);
        h.segment(pos2(tape.left() + 44.0, y), pos2(tape.right(), y), 1.0, 0.22);
        h.note(pos2(tape.left(), y), Align2::LEFT_CENTER, format!("{:+.0} ct", k * step));
    }
    h.segment(pos2(tape.left() + 44.0, mid), pos2(tape.right(), mid), 1.0, 0.22);
    h.note(pos2(tape.left(), mid), Align2::LEFT_CENTER, "In tune");
    let area = Rect::from_min_max(pos2(tape.left() + 54.0, tape.top()), tape.max);
    let ran = h.sh.viz.history(0).total() >= 8;
    let mut cents = h.history(area, 0, 0.0, 1.0);
    let n = cents.len();
    let mut raw = vec![0.0f32; n];
    let (mut input, mut output) = (vec![0.0f32; n], vec![0.0f32; n]);
    h.sh.viz.history(0).latest(&mut raw);
    h.sh.viz.history(1).latest(&mut input);
    h.sh.viz.history(2).latest(&mut output);
    if !ran {
        // Nothing has played yet: show what these settings will do.
        let (a, b) = (h.p(WOW_RATE), h.p(FLUTTER_RATE));
        for (k, c) in raw.iter_mut().enumerate() {
            let t = k as f32 / 256.0;
            *c = wow * (std::f32::consts::TAU * a * t).sin() * 0.85 + fl * 0.6 * (std::f32::consts::TAU * b * t).sin();
        }
    }
    for (p, c) in cents.iter_mut().zip(&raw) {
        p.y = y_of(*c);
    }
    const HALF: f32 = 38.0;
    let shift = |d: &dyn Fn(usize) -> f32| -> Vec<Pos2> { cents.iter().enumerate().map(|(k, p)| *p + vec2(0.0, d(k))).collect() };
    let band = |h: &mut Hero, half: &dyn Fn(usize) -> f32, colour| {
        // A strip between two curves, as quads.
        let mut m = ct_ui::egui::Mesh::default();
        for (k, p) in cents.iter().enumerate() {
            m.colored_vertex(*p - vec2(0.0, half(k)), colour);
            m.colored_vertex(*p + vec2(0.0, half(k)), colour);
            if k > 0 {
                let b = 2 * k as u32;
                m.add_triangle(b - 2, b - 1, b);
                m.add_triangle(b - 1, b, b + 1);
            }
        }
        h.ui.painter().add(ct_ui::egui::Shape::mesh(m));
    };
    let hi = h.th.field_hi;
    band(h, &|_| HALF, hi);
    let top = input.iter().chain(&output).fold(0.05f32, |a, v| a.max(*v));
    let size = |v: f32| (v / top) * (HALF - 6.0);
    let ink = h.th.ink;
    band(h, &|k| size(output[k]).max(0.75), ink);
    h.line_a(shift(&|k| -size(input[k]) - 1.0), 1.0, 0.55);
    h.line_a(shift(&|k| size(input[k]) + 1.0), 1.0, 0.55);
    h.line(shift(&|_| -HALF), 1.5);
    h.line(shift(&|_| HALF), 1.5);
    h.note(pos2(area.left(), r.bottom() + 2.0), Align2::LEFT_BOTTOM, "2 s ago");
    h.note(pos2(area.right(), r.bottom() + 2.0), Align2::RIGHT_BOTTOM, "now");

    // Right: what the machine does to the spectrum.
    let whole = h.rect;
    let panel = Rect::from_min_max(pos2(tape.right() + 40.0, r.top()), r.max);
    h.title(panel.min, Align2::LEFT_TOP, format!("Response at {}", SPEEDS[speed]));
    h.rect = Rect::from_min_max(pos2(panel.left(), r.top() + 26.0), pos2(panel.right() - 24.0, r.bottom()));
    let (lo_db, hi_db) = (-30.0, 9.0);
    let low = low_end(48_000.0, BUMP_HZ[speed], h.p(BUMP));
    let shelf = BiquadCoeffs::high_shelf(48_000.0, 7000.0, 0.6, bias_db(h.p(BIAS)));
    let age = h.p(AGE);
    for db in [0.0, -12.0, -24.0] {
        let y = h.y_db(db, lo_db, hi_db);
        h.segment(pos2(h.rect.left(), y), pos2(h.rect.right(), y), 1.0, if db == 0.0 { 0.4 } else { 0.16 });
        h.note(pos2(panel.right(), y), Align2::RIGHT_CENTER, format!("{db:.0}"));
    }
    for (hz, name) in [(50.0, "50"), (500.0, "500"), (5000.0, "5k")] {
        let x = h.x_freq(hz);
        h.segment(pos2(x, h.rect.top()), pos2(x, h.rect.bottom() - 16.0), 1.0, 0.16);
        h.note(pos2(x, r.bottom() + 2.0), Align2::CENTER_BOTTOM, name);
    }
    let curve = h.response(lo_db, hi_db, |hz| {
        let g = low.iter().map(|c| c.magnitude_at(hz, 48_000.0)).product::<f32>() * shelf.magnitude_at(hz, 48_000.0) * loss(hz, speed, age);
        20.0 * g.max(1e-4).log10()
    });
    let floor = h.rect.bottom() - 16.0;
    let curve: Vec<Pos2> = curve.into_iter().take_while(|p| p.y < floor).collect();
    h.line(curve, 3.0);
    h.rect = whole;
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "reel",
        name: "Reel",
        kind: Kind::Effect,
        family: Family::Colour,
        tagline: "Tape machine: saturation, bump, hiss, wow and flutter",
        guide: "Use Reel to round off peaks, soften highs and add slight movement, or to make a part sound like an old cassette. Choose Speed first, since it decides treble, bass bump and hiss: 15 ips for drums and mixes, 7.5 for warmth on single tracks, 3.75 and slower as an effect. Then raise Drive: 0 to 6 dB for buses, 8 to 16 for drums. Level is compensated. Keep Wow under 5 cents and Flutter under 4 on anything that must stay in tune; Wow above 10 cents is an effect. Turn Hiss fully left if silence matters. Large Wow makes the sound arrive a little late: the lag_ms meter says how much.",
        params: PARAMS,
        presets: &[
            Preset { name: "Drum bus print", desc: "Firm lows and rounded hits for drums", values: &[("drive", 11.0), ("wow", 1.0), ("flutter", 1.0), ("bump", 1.3), ("hiss", -90.0)] },
            Preset { name: "Master polish", desc: "Whole mix through a fast, clean machine", values: &[("speed", 0.0), ("tape", 2.0), ("drive", 3.0), ("wow", 0.5), ("flutter", 0.5), ("hiss", -90.0), ("bump", 0.6)] },
            Preset { name: "Soul seven-and-a-half", desc: "Warm, thick keys, bass or vocals with gentle movement", values: &[("speed", 2.0), ("tape", 1.0), ("drive", 7.0), ("wow", 5.0), ("flutter", 3.0), ("hiss", -76.0)] },
            Preset { name: "Portable cassette", desc: "Small worn recorder: dull, hissy, warbling", values: &[("speed", 4.0), ("tape", 3.0), ("drive", 9.0), ("wow", 13.0), ("flutter", 9.0), ("hiss", -68.0), ("age", 0.25), ("bump", 0.4)] },
            Preset { name: "Lost in the attic", desc: "Badly aged tape with drop-outs and drifting pitch", values: &[("speed", 3.0), ("tape", 1.0), ("drive", 8.0), ("bias", 0.2), ("wow", 26.0), ("flutter", 12.0), ("wow_rate", 0.5), ("hiss", -62.0), ("age", 0.75), ("azimuth", 0.06)] },
            Preset { name: "Crushed to tape", desc: "Overloaded machine for parallel drums and bass", values: &[("drive", 23.0), ("tape", 1.0), ("bias", -0.4), ("wow", 1.0), ("flutter", 2.0), ("hiss", -90.0)] },
            Preset { name: "Tame the esses", desc: "Slow, over-biased tape that softens harsh vocals and cymbals", values: &[("speed", 2.0), ("bias", 0.55), ("drive", 6.0), ("wow", 1.0), ("flutter", 1.0), ("hiss", -90.0)] },
            Preset { name: "Two machines", desc: "Half dry, half drifting: slow tape flanging on guitars and synths", values: &[("speed", 0.0), ("mix", 0.5), ("wow", 5.0), ("wow_rate", 0.3), ("flutter", 1.0), ("hiss", -90.0), ("bump", 0.0), ("drive", 0.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "pitch_error", unit: "ct", desc: "Speed error at this moment in cents. Positive is sharp." },
            MeterSpec { slot: 1, id: "dropout", unit: "dB", desc: "Level lost to worn tape right now. 0 is none." },
            MeterSpec { slot: 2, id: "lag_ms", unit: "ms", desc: "How far the average playback runs behind the reported latency. 0 for small Wow." },
        ],
        sidechain: false,
        new: || Box::new(Reel::new()),
    },
    hero,
    hero_params: &[],
};
