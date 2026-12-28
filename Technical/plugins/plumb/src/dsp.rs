//! The measurements. Everything is taken before Trim and Trim is added to the readings, so turning
//! it never spoils a finished measurement.

use crate::*;
use ct_dsp::filter::{Biquad, BiquadCoeffs, LinkwitzRiley4};
use ct_dsp::meter::{Correlation, LoudnessMeter, ThirdOctave};
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_dsp::spectral::SpectrumAnalyzer;
use ct_dsp::util::{Ramp, lin_to_db};

/// History points per second.
const RATE: usize = 20;
/// Ten minutes.
const HISTORY: usize = 600 * RATE;
/// Columns the picture shows, whatever the span. Published in curves 0 to 2.
pub const COLUMNS: usize = 200;
pub const BANDS: usize = ThirdOctave::BANDS;
pub const NOTHING: f32 = -200.0;
const FLOOR: f32 = -70.0;

/// Largest reconstructed magnitude: linear-phase interpolation to about 192 kHz, then a parabola
/// through the three points around each local maximum.
struct Reconstructed {
    os: Oversampler,
    last: [f32; 2],
}
impl Reconstructed {
    fn new() -> Self {
        Self { os: Oversampler::new(), last: [0.0; 2] }
    }
    fn prepare(&mut self, sr: f32) {
        self.os.prepare(sr, if sr < 80_000.0 { 4 } else { 2 }, OversamplePhase::Linear);
        self.last = [0.0; 2];
    }
    fn reset(&mut self) {
        self.os.reset();
        self.last = [0.0; 2];
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let last = &mut self.last;
        let mut top = x.abs();
        self.os.tick(x, |v| {
            let [a, b] = *last;
            top = top.max(b.abs());
            // Same sign and a turning point at b: refine.
            let (l, r) = (b - a, b - v);
            if l * r > 0.0 && l * b > 0.0 {
                let d = 0.5 * (a - v) / (a - 2.0 * b + v);
                top = top.max((b - 0.25 * (a - v) * d).abs());
            }
            *last = [b, v];
            0.0
        });
        top
    }
}

/// Which bins belong to a third-octave band, for the live line.
#[derive(Clone, Copy, Default)]
struct Bins {
    lo: f32,
    hi: f32,
}

pub struct Plumb {
    sr: f32,
    lufs: LoudnessMeter,
    integrated: Option<f32>,
    mono: LoudnessMeter,
    peak: [Reconstructed; 2],
    top: f32,
    column_top: f32,
    corr: Correlation,
    split: [LinkwitzRiley4; 2],
    /// Sums since the start: LL, RR, LR, and the same below 150 Hz.
    sums: [f64; 6],
    average: [ThirdOctave; 2],
    live: [SpectrumAnalyzer; 2],
    live_n: usize,
    live_wait: usize,
    /// Where `live_wait` and `count` begin.
    start: usize,
    bins: [Bins; BANDS],
    live_power: [f32; BANDS],
    history: Vec<[f32; 3]>,
    /// Points written since the start.
    points: usize,
    point_len: usize,
    count: usize,
    measuring: bool,
    was_playing: bool,
    silent: usize,
    samples: u64,
    /// Listen paths: gain of each choice, and their filters.
    mix: [Ramp; 5],
    bass: [LinkwitzRiley4; 2],
    phone: [Biquad; 4],
}

impl Plumb {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            lufs: LoudnessMeter::new(),
            integrated: None,
            mono: LoudnessMeter::new(),
            peak: std::array::from_fn(|_| Reconstructed::new()),
            top: 0.0,
            column_top: 0.0,
            corr: Correlation::new(),
            split: std::array::from_fn(|_| LinkwitzRiley4::new()),
            sums: [0.0; 6],
            average: std::array::from_fn(|_| ThirdOctave::new()),
            live: std::array::from_fn(|_| SpectrumAnalyzer::new()),
            live_n: 8192,
            live_wait: 0,
            start: 0,
            bins: [Bins::default(); BANDS],
            live_power: [0.0; BANDS],
            history: vec![[NOTHING; 3]; HISTORY],
            points: 0,
            point_len: 2400,
            count: 0,
            measuring: true,
            was_playing: false,
            silent: 0,
            samples: 0,
            mix: std::array::from_fn(|k| Ramp::new((k == 0) as u8 as f32)),
            bass: std::array::from_fn(|_| LinkwitzRiley4::new()),
            phone: std::array::from_fn(|_| Biquad::new()),
        }
    }

    /// Clears the averages. The rhythm of the transforms and points stays: all copies do this at once
    /// when the song starts, and would work in the same block from then on.
    fn restart(&mut self) {
        self.lufs.reset();
        self.integrated = None;
        self.mono.reset();
        self.average.iter_mut().for_each(ThirdOctave::reset);
        (self.top, self.column_top) = (0.0, 0.0);
        self.sums = [0.0; 6];
        self.history.fill([NOTHING; 3]);
        (self.points, self.samples) = (0, 0);
    }

    fn update_live(&mut self, ch: usize, averaging_ms: f32) {
        // Each channel lands every half window.
        let k = 1.0 - (-(self.live_n as f32 / 2.0) / (averaging_ms * 1e-3 * self.sr)).exp();
        let lv = self.live[ch].update_power();
        for (b, p) in self.bins.iter().zip(&mut self.live_power) {
            let mut sum = 0.0;
            let mut i = (b.lo + 0.5) as usize;
            while i < lv.len() && i as f32 - 0.5 < b.hi {
                let share = b.hi.min(i as f32 + 0.5) - b.lo.max(i as f32 - 0.5);
                if lv[i] > 1e-13 {
                    sum += share.max(0.0) * lv[i];
                }
                i += 1;
            }
            // Peak-sine reading to RMS (1/2), Hann noise bandwidth (1/1.5). The two channels take
            // turns in the same average, which therefore holds their mean.
            *p += (sum / 3.0 - *p) * k;
        }
    }

    /// One more point of history, and the slower readings in turn.
    fn point(&mut self, c: &Ctx) {
        let (s, m) = (self.lufs.short_term(), self.lufs.momentary());
        self.history[self.points % HISTORY] = [s, m, lin_to_db(self.column_top)];
        self.points += 1;
        self.column_top = 0.0;
        match self.points % 2 {
            0 => {
                self.integrated = self.lufs.integrated();
                c.viz.set(slot::RANGE, self.lufs.range());
            }
            _ => {
                // A mix that cancels completely leaves the mono meter empty.
                let mono = self.mono.integrated().unwrap_or(NOTHING);
                let both = self.lufs.integrated().map(|a| mono - a);
                c.viz.set(slot::MONO_CHANGE, both.map_or(0.0, |d| d.max(-60.0)));
            }
        }
    }

    fn publish(&mut self, c: &Ctx, trim: f32) {
        let v = c.viz;
        // The shortest span that holds everything heard, up to the chosen one: a check of a few
        // seconds then has as much detail as a long one.
        let span = SPANS[..c.choice(SPAN)].iter().copied().find(|s| self.points <= *s as usize * RATE).unwrap_or(SPANS[c.choice(SPAN)]);
        v.set(slot::SHOWN, span);
        let k = span as usize * RATE / COLUMNS;
        let last = self.points.max(1) - 1;
        for i in 0..COLUMNS {
            let mut col = [NOTHING; 3];
            // Columns start at multiples of k so that the shape scrolls without shimmering.
            let age = COLUMNS - 1 - i;
            if let Some(start) = (last / k).checked_sub(age).map(|b| b * k) {
                for p in start..(start + k).min(self.points) {
                    if p + HISTORY >= self.points + 1 {
                        let h = self.history[p % HISTORY];
                        col = [h[0], col[1].max(h[1]), col[2].max(h[2])];
                    }
                }
            }
            for (j, x) in col.into_iter().enumerate() {
                v.set_curve(j, i, x);
            }
        }
        let limit = c.get(LIMIT) - trim;
        let from = self.points.saturating_sub(HISTORY);
        v.set(slot::OVERS, (from..self.points).filter(|p| self.history[p % HISTORY][2] > limit).count() as f32);

        let floor = |x: f32| if x <= FLOOR { FLOOR } else { (x + trim).max(FLOOR) };
        let integrated = self.integrated.unwrap_or(NOTHING);
        v.set(slot::INTEGRATED, floor(integrated));
        v.set(slot::TO_TARGET, if integrated <= FLOOR { 0.0 } else { c.get(TARGET) - integrated - trim });
        v.set(slot::SHORT, floor(self.lufs.short_term()));
        v.set(slot::MOMENTARY, floor(self.lufs.momentary()));
        v.set(slot::MAX_SHORT, floor(self.lufs.max_short_term()));
        v.set(slot::MAX_MOMENTARY, floor(self.lufs.max_momentary()));
        let tp = lin_to_db(self.top);
        v.set(slot::TRUE_PEAK, if tp < -120.0 { -120.0 } else { tp + trim });
        v.set(slot::PLR, if integrated <= FLOOR { 0.0 } else { tp - integrated });
        v.set(slot::CORRELATION, self.corr.value());
        let r = |a: f64, b: f64, x: f64| if a * b < 1e-16 { 0.0 } else { (x / (a * b).sqrt()).clamp(-1.0, 1.0) as f32 };
        let [ll, rr, lr, bll, brr, blr] = self.sums;
        v.set(slot::CORRELATION_AVG, r(ll, rr, lr));
        v.set(slot::CORRELATION_LOW, r(bll, brr, blr));
        v.set(slot::BALANCE, if ll + rr < 1e-9 { 0.0 } else { (10.0 * ((rr + 1e-12) / (ll + 1e-12)).log10()).clamp(-60.0, 60.0) as f32 });
        v.set(slot::SECONDS, (self.samples as f64 / self.sr as f64) as f32);

        let [a, b] = [self.average[0].levels_db(), self.average[1].levels_db()];
        let pw = |x: f32| 10f32.powf(x * 0.1);
        let mean: [f32; BANDS] = std::array::from_fn(|i| 0.5 * (pw(a[i]) + pw(b[i])));
        let db = |p: f32| 10.0 * p.max(1e-12).log10() + trim;
        for i in 0..BANDS {
            v.set_curve(3, i, db(mean[i]));
            v.set_curve(3, BANDS + i, db(self.live_power[i]));
        }
        let oct: [f32; 10] = std::array::from_fn(|o| db(mean[1 + 3 * o..4 + 3 * o].iter().sum()));
        for (o, x) in oct.iter().enumerate() {
            v.set(slot::OCTAVES + o, *x);
        }
        // Least-squares line through 63 Hz to 8 kHz: octaves 1 to 8, centred on 4.5.
        let tilt = (1..9).map(|o| (o as f32 - 4.5) * oct[o]).sum::<f32>() / 42.0;
        v.set(slot::TILT, if self.samples == 0 || oct[5] < -115.0 { 0.0 } else { tilt });
    }

    #[inline]
    fn measure(&mut self, l: f32, r: f32, averaging_ms: f32) {
        self.lufs.tick(l, r);
        let m = 0.5 * (l + r);
        self.mono.tick(m, m);
        let p = self.peak[0].tick(l).max(self.peak[1].tick(r));
        self.top = self.top.max(p);
        self.column_top = self.column_top.max(p);
        self.corr.tick(l, r);
        let (bl, br) = (self.split[0].tick(l).0 as f64, self.split[1].tick(r).0 as f64);
        let (l64, r64) = (l as f64, r as f64);
        for (s, x) in self.sums.iter_mut().zip([l64 * l64, r64 * r64, l64 * r64, bl * bl, br * br, bl * br]) {
            *s += x;
        }
        self.average[0].tick(l);
        self.average[1].tick(r);
        self.live[0].push(l);
        self.live[1].push(r);
        self.live_wait += 1;
        let half = self.live_n / 2;
        if self.live_wait == half / 2 {
            self.update_live(0, averaging_ms);
        } else if self.live_wait >= half {
            self.live_wait = 0;
            self.update_live(1, averaging_ms);
        }
        self.samples += 1;
    }
}

impl Processor for Plumb {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.lufs.prepare(sr);
        self.mono.prepare(sr);
        self.peak.iter_mut().for_each(|p| p.prepare(sr));
        self.corr.prepare(sr, 300.0);
        for f in self.split.iter_mut().chain(&mut self.bass) {
            f.prepare(sr);
            f.set_freq(150.0);
        }
        self.average.iter_mut().for_each(|a| a.prepare(sr));
        self.live_n = ((sr / 6.0) as usize).next_power_of_two();
        for a in &mut self.live {
            a.prepare(sr, self.live_n);
        }
        let bin = sr / self.live_n as f32;
        let edge = 10f32.powf(0.05);
        self.bins = std::array::from_fn(|b| {
            let f = ThirdOctave::center_hz(b);
            Bins { lo: f / edge / bin, hi: (f * edge / bin).min(self.live_n as f32 / 2.0) }
        });
        // Rounded to the loudness meter's 10 ms grid, so a point sees whole blocks. When the song starts the
        // meter's grid begins anew, and a point may then read a block that is up to 10 ms old.
        self.point_len = (sr / 100.0).round() as usize * 5;
        for (k, f) in self.phone.iter_mut().enumerate() {
            f.prepare(sr);
            f.set(if k % 2 == 0 { BiquadCoeffs::highpass(sr, 400.0, 0.9) } else { BiquadCoeffs::lowpass(sr, 9000.0, 0.7) });
        }
        self.mix.iter_mut().for_each(|m| m.prepare(sr, 10.0));
        self.reset();
    }
    fn reset(&mut self) {
        self.restart();
        self.peak.iter_mut().for_each(Reconstructed::reset);
        self.corr.reset();
        self.split.iter_mut().chain(&mut self.bass).for_each(LinkwitzRiley4::reset);
        self.phone.iter_mut().for_each(Biquad::reset);
        self.live.iter_mut().for_each(SpectrumAnalyzer::reset);
        self.live_power = [0.0; BANDS];
        (self.live_wait, self.count, self.silent) = (self.start % (self.live_n / 2), self.start % self.point_len, 0);
        (self.measuring, self.was_playing) = (true, false);
        for (k, m) in self.mix.iter_mut().enumerate() {
            m.reset((k == 0) as u8 as f32);
        }
    }
    fn set_start(&mut self, samples: usize) -> bool {
        self.start = samples;
        true
    }
    fn tail(&self) -> f32 {
        0.05
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let on = c.on(MEASURE);
        let started = c.transport.playing && !self.was_playing;
        if (on && !self.measuring) || (started && c.on(AUTO) && on) {
            self.restart();
        }
        (self.measuring, self.was_playing) = (on, c.transport.playing);

        // After three silent seconds with the transport stopped, hold: the last reading is what the
        // user wants to look at, and silence would only push it out of the picture.
        if l.iter().chain(r.iter()).all(|x| x.abs() < 1e-6) {
            self.silent = self.silent.saturating_add(c.n);
        } else {
            self.silent = 0;
        }
        let idle = !c.transport.playing && self.silent as f32 > 3.0 * self.sr;
        let mut due = c.any_changed(&[TARGET, LIMIT, SPAN, TRIM]);
        if on && !idle {
            let ms = c.get(SPEED);
            for (l, r) in l.iter().zip(r.iter()) {
                self.measure(*l, *r, ms);
                self.count += 1;
                if self.count == self.point_len {
                    self.count = 0;
                    self.point(c);
                    due = true;
                }
            }
        }
        if due {
            self.publish(c, c.get(TRIM));
        }

        let mut trim = c.ramp_db(TRIM);
        let listen = c.choice(LISTEN);
        for (k, m) in self.mix.iter_mut().enumerate() {
            m.set_target((k == listen) as u8 as f32);
        }
        if listen == 0 && !self.mix.iter().any(Ramp::is_moving) {
            for (l, r) in l.iter_mut().zip(r) {
                let g = trim.tick();
                *l *= g;
                *r *= g;
            }
            return;
        }
        for (l, r) in l.iter_mut().zip(r) {
            let g = trim.tick();
            let (a, b) = (*l * g, *r * g);
            let (mid, side) = (0.5 * (a + b), 0.5 * (a - b));
            let low = (self.bass[0].tick(a).0, self.bass[1].tick(b).0);
            let ph = self.phone.iter_mut().fold(mid, |x, f| f.tick(x));
            let [s, m, d, lo, p] = std::array::from_fn(|k| self.mix[k].tick());
            *l = s * a + m * mid + d * side + lo * low.0 + p * ph;
            *r = s * b + m * mid + d * side + lo * low.1 + p * ph;
        }
    }
}
