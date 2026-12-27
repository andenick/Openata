//! Key filter, open/closed decision with hysteresis and hold, and the gain that follows it.

use crate::*;
use ct_core::viz::HIST;
use ct_dsp::delay::DelayLine;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::util::{OnePoleSmoother, db_to_lin, lerp, smoothstep};

/// Seconds shown in the picture's history.
pub const SECONDS: f32 = 3.0;
pub const SILENT: f32 = -120.0;
/// Threshold positions up to here mean "off": the gate stays open.
pub const OFF: f32 = -79.5;
/// Two of these are looked back over, so a steady low note reads as steady.
const PEAK_MS: f32 = 6.0;

pub fn to_db(x: f32) -> f32 {
    20.0 * x.max(1e-6).log10()
}

/// Where the gain goes while closed. A gate drops to the range at once; an expander goes down by
/// `ratio - 1` dB for every dB under the threshold.
pub fn closed_gain(level: f32, threshold: f32, ratio: f32, range: f32) -> f32 {
    if ratio > 99.0 { -range } else { ((ratio - 1.0) * (level - threshold)).clamp(-range, 0.0) }
}

/// Reads one delay, or glides from the old one to the new one when it changes.
struct Glide {
    from: usize,
    to: usize,
    t: f32,
}
impl Glide {
    fn aim(&mut self, d: usize) {
        if d != self.to && self.t >= 1.0 {
            (self.from, self.to, self.t) = (self.to, d, 0.0);
        }
    }
    #[inline]
    fn read(&self, line: &DelayLine) -> f32 {
        let b = line.read(self.to);
        if self.t >= 1.0 { b } else { lerp(line.read(self.from), b, self.t) }
    }
}

struct Channel {
    /// Two second-order sections each way: 24 dB/oct Butterworth.
    low_cut: [Svf; 2],
    high_cut: [Svf; 2],
    line: DelayLine,
}
const Q: [f32; 2] = [0.541, 1.307];

pub struct Latch {
    sr: f32,
    first: bool,
    shown: bool,
    ch: [Channel; 2],
    look: Glide,
    keyed: OnePoleSmoother,
    listen: [OnePoleSmoother; 3],
    // Detector.
    peaks: [f32; 2],
    peak_count: f32,
    open: bool,
    hold: f32,
    // Gain: rising runs on a smooth amplitude curve, falling is a straight line in dB.
    gain_db: f32,
    rise: f32,
    rise_from: f32,
    // Picture and meters.
    seen: f32,
    seen_key: f32,
    count: f32,
    quiet: f32,
    loud: f32,
    share: f32,
}

impl Latch {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            first: true,
            shown: false,
            ch: std::array::from_fn(|_| Channel {
                low_cut: [Svf::new(), Svf::new()],
                high_cut: [Svf::new(), Svf::new()],
                line: DelayLine::new(),
            }),
            look: Glide { from: 0, to: 0, t: 1.0 },
            keyed: OnePoleSmoother::new(0.0),
            listen: std::array::from_fn(|_| OnePoleSmoother::new(0.0)),
            peaks: [0.0; 2],
            peak_count: 0.0,
            open: false,
            hold: 0.0,
            gain_db: 0.0,
            rise: 1.0,
            rise_from: 1.0,
            seen: 0.0,
            seen_key: 0.0,
            count: 0.0,
            quiet: -60.0,
            loud: -20.0,
            share: 0.0,
        }
    }
    fn look_samples(ms: f32, sr: f32) -> usize {
        (ms * 0.001 * sr).round() as usize
    }
}

impl Processor for Latch {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for c in &mut self.ch {
            c.low_cut.iter_mut().chain(&mut c.high_cut).for_each(|f| f.prepare(sr));
            c.line.prepare(sr, 12.0);
        }
        self.keyed.prepare(sr, 5.0);
        self.listen.iter_mut().for_each(|s| s.prepare(sr, 5.0));
        self.shown = false;
        self.reset();
    }
    fn reset(&mut self) {
        for c in &mut self.ch {
            c.low_cut.iter_mut().chain(&mut c.high_cut).for_each(|f| f.reset());
            c.line.reset();
        }
        (self.peaks, self.peak_count, self.open, self.hold) = ([0.0; 2], 0.0, false, 0.0);
        (self.seen, self.seen_key, self.count) = (0.0, 0.0, 0.0);
        self.first = true;
    }
    fn latency_for(&self, p: &dyn Fn(usize) -> f32) -> usize {
        Self::look_samples(p(LOOK), self.sr)
    }
    fn tail(&self) -> f32 {
        0.1
    }

    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let sr = self.sr;
        let (threshold, range, ratio) = (c.get(THRESHOLD), c.get(RANGE), c.get(RATIO));
        let off = threshold <= OFF;
        let (open_at, close_at) = (db_to_lin(threshold), db_to_lin(threshold - c.get(HYSTERESIS)));
        let per_ms = 1000.0 / sr;
        let rise_step = per_ms / c.get(ATTACK);
        let fall_step = range * per_ms / c.get(RELEASE);
        let hold = c.get(HOLD);

        let (lo, hi) = (c.get(KEY_LOW), c.get(KEY_HIGH));
        let (cut_lo, cut_hi) = (lo > 20.5, hi < 19_900.0);
        if self.first || c.any_changed(&[KEY_LOW, KEY_HIGH]) {
            for h in &mut self.ch {
                for k in 0..2 {
                    h.low_cut[k].set(SvfMode::Highpass, lo, Q[k], 0.0);
                    h.high_cut[k].set(SvfMode::Lowpass, hi.min(0.45 * sr), Q[k], 0.0);
                }
            }
        }
        let wants_key = c.choice(KEY) == 1;
        let key = c.sidechain.filter(|_| wants_key);
        let keyed = if key.is_some() { 1.0 } else { 0.0 };
        let monitor = c.choice(LISTEN);
        let look = Self::look_samples(c.get(LOOK), sr);
        if self.first {
            self.look = Glide { from: look, to: look, t: 1.0 };
            self.keyed.reset(keyed);
            for (i, s) in self.listen.iter_mut().enumerate() {
                s.reset((i == monitor) as u8 as f32);
            }
            self.gain_db = if off { 0.0 } else { -range };
            (self.rise, self.rise_from) = (1.0, db_to_lin(self.gain_db));
            self.first = false;
        }
        self.look.aim(look);
        if !self.shown {
            for (h, v) in [(0, SILENT), (1, 0.0), (2, 0.0), (3, 0.0)] {
                (0..HIST).for_each(|_| c.viz.push(h, v));
            }
            self.shown = true;
        }
        let every = sr * SECONDS / HIST as f32;
        let bucket = PEAK_MS * 0.001 * sr;

        for i in 0..c.n {
            let x = [l[i], r[i]];
            let ext = self.keyed.tick(keyed);
            let mut det = [0.0f32; 2];
            for j in 0..2 {
                let h = &mut self.ch[j];
                h.line.push(x[j]);
                let side = key.map_or(0.0, |(a, b)| if j == 0 { a[i] } else { b[i] });
                let mut d = lerp(x[j], side, ext);
                if cut_lo {
                    d = h.low_cut.iter_mut().fold(d, |d, f| f.tick(d));
                }
                if cut_hi {
                    d = h.high_cut.iter_mut().fold(d, |d, f| f.tick(d));
                }
                det[j] = d;
            }
            // Highest peak of the last 6 to 12 ms.
            self.peak_count += 1.0;
            if self.peak_count >= bucket {
                self.peak_count -= bucket;
                self.peaks = [0.0, self.peaks[0]];
            }
            self.peaks[0] = self.peaks[0].max(det[0].abs()).max(det[1].abs());
            let level = self.peaks[0].max(self.peaks[1]);

            let was = self.open;
            if off || level >= open_at || (self.open && level >= close_at) {
                self.open = true;
                self.hold = hold;
            } else if self.hold > 0.0 {
                self.hold -= per_ms;
            } else {
                self.open = false;
            }
            let goal = if self.open { 0.0 } else { closed_gain(to_db(level), threshold, ratio, range) };
            if self.open && (!was || self.rise >= 1.0 && self.gain_db < -0.001) {
                (self.rise, self.rise_from) = (0.0, db_to_lin(self.gain_db));
            }
            let g = if self.open {
                self.rise = (self.rise + rise_step).min(1.0);
                let g = lerp(self.rise_from, 1.0, smoothstep(self.rise));
                self.gain_db = to_db(g).max(-range);
                g
            } else {
                self.rise = 1.0;
                self.gain_db = if goal < self.gain_db {
                    (self.gain_db - fall_step).max(goal)
                } else {
                    (self.gain_db + range * rise_step).min(goal)
                };
                db_to_lin(self.gain_db)
            };

            self.look.t = (self.look.t + 100.0 / sr).min(1.0);
            let s: [f32; 3] = std::array::from_fn(|n| self.listen[n].tick((n == monitor) as u8 as f32));
            let mut heard = 0.0f32;
            for (j, y) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let d = self.look.read(&self.ch[j].line);
                heard = heard.max(d.abs());
                *y = d * g * s[0] + (d - d * g) * s[1] + det[j] * s[2];
            }

            self.seen = self.seen.max(heard);
            self.seen_key = self.seen_key.max(level);
            self.count += 1.0;
            if self.count >= every {
                self.count -= every;
                let k = to_db(self.seen_key);
                c.viz.push(0, k);
                c.viz.push(1, self.seen);
                c.viz.push(2, self.gain_db);
                c.viz.push(3, self.open as u8 as f32);
                self.share += 0.004 * (self.open as u8 as f32 - self.share);
                if k > -100.0 {
                    // Running 15th and 90th percentile of the key: what is bleed and what is a hit.
                    self.quiet += if k < self.quiet { -0.255 } else { 0.045 };
                    self.loud += if k < self.loud { -0.03 } else { 0.27 };
                }
                (self.seen, self.seen_key) = (0.0, 0.0);
            }
        }
        c.viz.set(0, self.open as u8 as f32);
        c.viz.set(1, self.gain_db);
        c.viz.set(2, to_db(self.peaks[0].max(self.peaks[1])));
        c.viz.set(3, self.quiet);
        c.viz.set(4, self.loud);
        c.viz.set(5, self.share * 100.0);
        c.viz.set(6, if !wants_key { 0.0 } else if key.is_some() { 1.0 } else { 2.0 });
    }
}
