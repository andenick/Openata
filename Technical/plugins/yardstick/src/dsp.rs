//! Listening to mix and reference, and playing either back.

use crate::*;
use ct_dsp::filter::{Biquad, Crossover};
use ct_dsp::meter::{ThirdOctave, k_weighting};
use ct_dsp::spectral::SpectrumAnalyzer;
use ct_dsp::util::{OnePoleSmoother, Ramp};

pub const BANDS: usize = ThirdOctave::BANDS;
const SLOTS: usize = 3;
const LOOP_S: f32 = 20.0;
/// Shape histogram: half-dB steps from -80 to +20 dB relative to loudness.
const STEPS: usize = 200;
const SHAPE_LO: f32 = -80.0;
/// The reference's range describes averages of about this many seconds, not single hits.
const REF_AVG_S: f32 = 1.5;
/// Layout of curves 0 to 2, one per slot. They live as long as the plugin instance and so bring
/// the numbers back after the host restarts the audio engine.
pub mod curve {
    use super::BANDS;
    pub const LO: usize = 0;
    pub const MID: usize = BANDS;
    pub const HI: usize = 2 * BANDS;
    pub const SECONDS: usize = 3 * BANDS;
    pub const LOUD: usize = SECONDS + 1;
    pub const PUNCH: usize = SECONDS + 2;
    pub const WIDTH: usize = SECONDS + 3;
}
/// Curve 3: the mix, smoothing not applied.
pub const MIX: usize = 3;

pub fn to_db(p: f32) -> f32 {
    10.0 * p.max(1e-14).log10()
}
fn lufs(k: f32) -> f32 {
    -0.691 + to_db(k)
}

/// What a finished mix tends to look like: about 5 dB per octave of falling density between 100 Hz
/// and 4 kHz, steeper above, rolled off below 45 Hz. Levels per third octave, relative to loudness.
pub fn typical(b: usize) -> f32 {
    let f = ThirdOctave::center_hz(b);
    let oct = |hz: f32| (f / hz).log2();
    let mut d = -2.0 * oct(1000.0);
    d -= 2.0 * oct(4000.0).max(0.0);
    d += 2.0 * (-oct(100.0)).max(0.0) * -0.6;
    d -= 9.0 * (-oct(45.0)).max(0.0);
    d - 15.75
}

/// One analysed moment, about 85 ms apart.
struct Frame {
    band: [f32; BANDS],
    /// K-weighted power of both channels together.
    k: f32,
    peak: f32,
    mid: f32,
    side: f32,
}

/// Turns a stereo stream into frames.
struct Ears {
    an: [SpectrumAnalyzer; 2],
    k: [[Biquad; 2]; 2],
    n: usize,
    edges: [(f32, f32); BANDS],
    count: usize,
    start: usize,
    band: [f32; BANDS],
    acc: [f64; 3],
    peak: f32,
}

impl Ears {
    fn new() -> Self {
        Self {
            an: std::array::from_fn(|_| SpectrumAnalyzer::new()),
            k: std::array::from_fn(|_| std::array::from_fn(|_| Biquad::new())),
            n: 8192,
            edges: [(0.0, 0.0); BANDS],
            count: 0,
            start: 0,
            band: [0.0; BANDS],
            acc: [0.0; 3],
            peak: 0.0,
        }
    }
    fn prepare(&mut self, sr: f32) {
        self.n = ((sr / 6.0) as usize).next_power_of_two();
        let bin = sr / self.n as f32;
        let half = 10f32.powf(0.05);
        self.edges = std::array::from_fn(|b| {
            let f = ThirdOctave::center_hz(b);
            (f / half / bin, (f * half / bin).min(self.n as f32 / 2.0))
        });
        for a in &mut self.an {
            a.prepare(sr, self.n);
        }
        for ch in &mut self.k {
            for (f, c) in ch.iter_mut().zip(k_weighting(sr)) {
                f.prepare(sr);
                f.set(c);
            }
        }
        self.reset();
    }
    fn reset(&mut self) {
        self.an.iter_mut().for_each(SpectrumAnalyzer::reset);
        self.k.iter_mut().flatten().for_each(Biquad::reset);
        self.count = self.start % self.hop();
        self.clear();
    }
    fn clear(&mut self) {
        self.band = [0.0; BANDS];
        self.acc = [0.0; 3];
        self.peak = 0.0;
    }
    fn hop(&self) -> usize {
        self.n / 2
    }
    fn transform(&mut self, ch: usize) {
        let lv = self.an[ch].update_power();
        for (&(lo, hi), p) in self.edges.iter().zip(&mut self.band) {
            let mut i = (lo + 0.5) as usize;
            while i < lv.len() && i as f32 - 0.5 < hi {
                let share = hi.min(i as f32 + 0.5) - lo.max(i as f32 - 0.5);
                if lv[i] > 1e-13 {
                    // Peak-sine reading to power (1/2) and Hann noise bandwidth (1/1.5).
                    *p += share.max(0.0) * lv[i] / 3.0;
                }
                i += 1;
            }
        }
    }
    #[inline]
    fn tick(&mut self, l: f32, r: f32) -> Option<Frame> {
        for (x, ch) in [l, r].into_iter().zip(&mut self.k) {
            let [a, b] = ch;
            self.acc[0] += b.tick64(a.tick64(x as f64)).powi(2);
        }
        let (m, s) = (0.5 * (l + r) as f64, 0.5 * (l - r) as f64);
        self.acc[1] += m * m;
        self.acc[2] += s * s;
        self.peak = self.peak.max(l.abs()).max(r.abs());
        self.an[0].push(l);
        self.an[1].push(r);
        self.count += 1;
        // The two transforms fall on different samples to spread the work.
        if self.count == self.hop() / 2 {
            self.transform(0);
        }
        if self.count < self.hop() {
            return None;
        }
        self.count = 0;
        self.transform(1);
        let [k, mid, side] = self.acc.map(|a| (a / self.hop() as f64) as f32);
        let f = Frame { band: self.band, k, mid, side, peak: self.peak };
        self.clear();
        Some(f)
    }
}

/// Running averages of frames. Early on it is a plain mean, later an exponential one.
#[derive(Clone)]
struct Average {
    band: [f32; BANDS],
    k: f32,
    mid: f32,
    side: f32,
    /// Peak above loudness, in dB.
    punch: f32,
    frames: f32,
}
impl Average {
    const EMPTY: Self = Self { band: [0.0; BANDS], k: 0.0, mid: 0.0, side: 0.0, punch: 0.0, frames: 0.0 };
    /// `span` in frames. Frames far below the average (pauses, tails) do not count.
    fn add(&mut self, f: &Frame, span: f32) -> bool {
        if lufs(f.k) < -60.0 || (self.frames > 4.0 && f.k < self.k * 0.03) {
            return false;
        }
        self.frames = (self.frames + 1.0).min(3.0 * span);
        let a = (1.0 / span).max(1.0 / self.frames);
        for (x, y) in self.band.iter_mut().zip(f.band) {
            *x += (y - *x) * a;
        }
        self.k += (f.k - self.k) * a;
        self.mid += (f.mid - self.mid) * a;
        self.side += (f.side - self.side) * a;
        self.punch += (2.0 * to_db(f.peak) - lufs(f.k) - self.punch) * a;
        true
    }
    /// Level per band relative to loudness.
    fn shape(&self, b: usize) -> f32 {
        to_db(self.band[b]) - lufs(self.k)
    }
    fn width(&self) -> f32 {
        (to_db(self.side) - to_db(self.mid)).clamp(-40.0, 20.0)
    }
}

struct Reference {
    loop_l: Vec<f32>,
    loop_r: Vec<f32>,
    write: usize,
    len: usize,
    /// K-weighted power per frame of the loop.
    k: Vec<f32>,
    k_write: usize,
    k_len: usize,
    loop_loud: f32,
    recent: Average,
    all: Average,
    hist: Vec<u32>,
    frames: u32,
}

impl Reference {
    fn new() -> Self {
        Self {
            loop_l: vec![],
            loop_r: vec![],
            write: 0,
            len: 0,
            k: vec![],
            k_write: 0,
            k_len: 0,
            loop_loud: -70.0,
            recent: Average::EMPTY,
            all: Average::EMPTY,
            hist: vec![0; BANDS * STEPS],
            frames: 0,
        }
    }
    fn prepare(&mut self, sr: f32, hop: usize) {
        let n = (LOOP_S * sr) as usize;
        // Zeroed allocations are not backed by memory until something is captured.
        self.loop_l = vec![0.0; n];
        self.loop_r = vec![0.0; n];
        self.k = vec![0.0; n / hop + 1];
        self.start();
    }
    fn start(&mut self) {
        (self.write, self.len, self.k_write, self.k_len, self.frames) = (0, 0, 0, 0, 0);
        self.loop_loud = -70.0;
        (self.recent, self.all) = (Average::EMPTY, Average::EMPTY);
        self.hist.fill(0);
    }
    #[inline]
    fn record(&mut self, l: f32, r: f32) {
        self.loop_l[self.write] = l;
        self.loop_r[self.write] = r;
        self.write += 1;
        if self.write == self.loop_l.len() {
            self.write = 0;
        }
        self.len = (self.len + 1).min(self.loop_l.len());
    }
    fn frame(&mut self, f: &Frame, span: f32) {
        self.k[self.k_write] = f.k;
        self.k_write = (self.k_write + 1) % self.k.len();
        self.k_len = (self.k_len + 1).min(self.k.len());
        // Loudness of the loop with the usual -10 LU gate.
        let k = &self.k[..self.k_len];
        let mean = k.iter().sum::<f32>() / k.len() as f32;
        let (sum, n) = k.iter().filter(|p| **p >= mean * 0.1).fold((0.0, 0), |(s, n), p| (s + p, n + 1));
        self.loop_loud = lufs(sum / n.max(1) as f32);
        self.all.add(f, f32::MAX);
        if self.recent.add(f, span) {
            self.frames += 1;
            for b in 0..BANDS {
                let i = ((self.recent.shape(b) - SHAPE_LO) * 2.0).clamp(0.0, STEPS as f32 - 1.0) as usize;
                self.hist[b * STEPS + i] += 1;
            }
        }
    }
    fn publish(&self, v: &Viz, s: usize, frame_s: f32) {
        if self.frames == 0 {
            v.set_curve(s, curve::SECONDS, 0.0);
            return;
        }
        for b in 0..BANDS {
            let h = &self.hist[b * STEPS..(b + 1) * STEPS];
            let at = |q: f32| {
                let want = (q * (self.frames - 1) as f32) as u32;
                let mut seen = 0;
                for (i, n) in h.iter().enumerate() {
                    seen += n;
                    if seen > want {
                        return SHAPE_LO + (i as f32 + 0.5) * 0.5;
                    }
                }
                0.0
            };
            v.set_curve(s, curve::LO + b, at(0.1));
            v.set_curve(s, curve::MID + b, self.all.shape(b));
            v.set_curve(s, curve::HI + b, at(0.9));
        }
        v.set_curve(s, curve::LOUD, lufs(self.all.k));
        v.set_curve(s, curve::PUNCH, self.all.punch);
        v.set_curve(s, curve::WIDTH, self.all.width());
        v.set_curve(s, curve::SECONDS, self.all.frames * frame_s);
    }
}

/// Gaussian average over neighbouring bands, `octaves` wide at half height. Values in dB.
pub fn smooth(x: &[f32; BANDS], octaves: f32) -> [f32; BANDS] {
    let s = (octaves * 3.0 / 2.355).max(0.05);
    let bell: [f32; BANDS] = std::array::from_fn(|d| (-0.5 * (d as f32 / s).powi(2)).exp());
    std::array::from_fn(|b| {
        let (mut sum, mut w) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let g = bell[i.abs_diff(b)];
            sum += g * v;
            w += g;
        }
        sum / w
    })
}

/// The reference in `slot` as (low, middle, high), smoothed, never narrower than 3 dB: a steady
/// loop would otherwise leave no room at all.
pub fn reference(v: &Viz, slot: usize, octaves: f32) -> [[f32; BANDS]; 3] {
    let known = v.curve(slot, curve::SECONDS) > 0.0;
    let get = |at: usize| {
        let raw: [f32; BANDS] = std::array::from_fn(|b| if known { v.curve(slot, at + b) } else { typical(b) });
        smooth(&raw, octaves)
    };
    let mid = get(curve::MID);
    let (mut lo, mut hi) = (get(curve::LO), get(curve::HI));
    let least = if known { 1.5 } else { 3.5 };
    for b in 0..BANDS {
        lo[b] = lo[b].min(mid[b] - least);
        hi[b] = hi[b].max(mid[b] + least);
    }
    [lo, mid, hi]
}

pub struct Yardstick {
    sr: f32,
    mix_ears: Ears,
    ref_ears: Ears,
    side_ears: Ears,
    mix: Average,
    side: Average,
    refs: [Reference; SLOTS],
    /// Slot being captured.
    capturing: Option<usize>,
    was_on: bool,
    play: usize,
    /// Slot whose loop is audible; follows the parameter once `turn` has faded it out.
    playing: usize,
    turn: Ramp,
    active: f32,
    source: [Ramp; 3],
    band: [Ramp; 6],
    channel: [Ramp; 3],
    gain: OnePoleSmoother,
    split: [Crossover; 2],
}

const SPLITS: [f32; 4] = [120.0, 500.0, 2000.0, 6000.0];

impl Yardstick {
    pub fn new() -> Self {
        let first = |k: usize| Ramp::new((k == 0) as u8 as f32);
        Self {
            sr: 48_000.0,
            mix_ears: Ears::new(),
            ref_ears: Ears::new(),
            side_ears: Ears::new(),
            mix: Average::EMPTY,
            side: Average::EMPTY,
            refs: std::array::from_fn(|_| Reference::new()),
            capturing: None,
            was_on: false,
            play: 0,
            playing: 0,
            turn: Ramp::new(1.0),
            active: 0.0,
            source: std::array::from_fn(first),
            band: std::array::from_fn(first),
            channel: std::array::from_fn(first),
            gain: OnePoleSmoother::new(1.0),
            split: std::array::from_fn(|_| Crossover::new()),
        }
    }
    fn frame_s(&self) -> f32 {
        self.mix_ears.hop() as f32 / self.sr
    }

    /// Next sample of the loop, crossfaded over 30 ms where the end meets the start.
    fn loop_sample(&mut self, s: usize) -> (f32, f32) {
        let r = &self.refs[s];
        if r.len < 64 {
            return (0.0, 0.0);
        }
        let x = ((0.03 * self.sr) as usize).min(r.len / 4);
        let base = if r.len == r.loop_l.len() { r.write } else { 0 };
        let at = |p: usize| {
            let i = (base + p) % r.loop_l.len();
            (r.loop_l[i], r.loop_r[i])
        };
        if self.play >= r.len {
            self.play = 0;
        }
        let (mut l, mut rr) = at(self.play);
        let left = r.len - self.play;
        if left <= x {
            let t = 1.0 - left as f32 / x as f32;
            let (a, b) = at(x - left);
            (l, rr) = (l + (a - l) * t, rr + (b - rr) * t);
        }
        self.play += 1;
        if self.play == r.len {
            self.play = x;
        }
        (l, rr)
    }

    fn compare(&self, c: &Ctx) {
        let v = c.viz;
        let s = c.choice(SLOT);
        let known = v.curve(s, curve::SECONDS) > 0.0;
        let heard = self.mix.frames >= 1.0;
        for b in 0..BANDS {
            v.set_curve(MIX, b, if heard { self.mix.shape(b) } else { -100.0 });
        }
        v.set(slot::MIX_SECONDS, self.mix.frames * self.frame_s());
        let ref_loud = if known { v.curve(s, curve::LOUD) } else { -70.0 };
        v.set(slot::REF_LOUDNESS, ref_loud);
        v.set(slot::SECONDS, v.curve(s, curve::SECONDS));
        let mix_loud = if heard { lufs(self.mix.k).max(-70.0) } else { -70.0 };
        v.set(slot::MIX_LOUDNESS, mix_loud);
        let both = |x: f32| if known && heard { x } else { 0.0 };
        v.set(slot::LOUDNESS_DIFF, both(mix_loud - ref_loud));
        v.set(slot::PUNCH_DIFF, both(self.mix.punch - v.curve(s, curve::PUNCH)));
        v.set(slot::WIDTH_DIFF, both(self.mix.width() - v.curve(s, curve::WIDTH)));

        let oct = c.get(SMOOTH);
        let [lo, mid, hi] = reference(v, s, oct);
        let raw: [f32; BANDS] = std::array::from_fn(|b| self.mix.shape(b));
        let mix = smooth(&raw, oct);
        let (mut worst, mut out) = ((0.0f32, 0usize), 0);
        // 40 Hz to 16 kHz: outside that, small differences mean little.
        for b in 3..30 {
            let d = mix[b] - mid[b];
            if d.abs() > worst.0.abs() {
                worst = (d, b);
            }
            out += (mix[b] > hi[b] || mix[b] < lo[b]) as usize;
        }
        let show = |x: f32| if heard { x } else { 0.0 };
        v.set(slot::WORST_DB, show(worst.0));
        v.set(slot::WORST_HZ, show(ThirdOctave::center_hz(worst.1)));
        v.set(slot::OUTSIDE, show(100.0 * out as f32 / 27.0));
        // Octaves straight from the unsmoothed levels, as sums of power.
        let pw = |x: f32| 10f32.powf(x * 0.1);
        let r_raw: [f32; BANDS] = std::array::from_fn(|b| if known { v.curve(s, curve::MID + b) } else { typical(b) });
        for o in 0..10 {
            let sum = |x: &[f32; BANDS]| to_db(x[1 + 3 * o..4 + 3 * o].iter().map(|v| pw(*v)).sum());
            v.set(slot::DIFF + o, show((sum(&raw) - sum(&r_raw)).clamp(-60.0, 60.0)));
        }
    }
}

impl Processor for Yardstick {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for e in [&mut self.mix_ears, &mut self.ref_ears, &mut self.side_ears] {
            e.prepare(sr);
        }
        let hop = self.mix_ears.hop();
        self.refs.iter_mut().for_each(|r| r.prepare(sr, hop));
        for m in self.source.iter_mut().chain(&mut self.band).chain(&mut self.channel) {
            m.prepare(sr, 10.0);
        }
        self.turn.prepare(sr, 10.0);
        self.gain.prepare(sr, 60.0);
        self.split.iter_mut().for_each(|x| x.prepare(sr, &SPLITS));
        self.reset();
    }
    /// Keeps what was captured: hosts reset plugins when playback stops, and a reference that
    /// vanished then would be useless.
    fn reset(&mut self) {
        for e in [&mut self.mix_ears, &mut self.ref_ears, &mut self.side_ears] {
            e.reset();
        }
        (self.mix, self.side) = (Average::EMPTY, Average::EMPTY);
        (self.capturing, self.was_on, self.play, self.active) = (None, false, 0, 0.0);
        for set in [&mut self.source[..], &mut self.band[..], &mut self.channel[..]] {
            for (k, m) in set.iter_mut().enumerate() {
                m.reset((k == 0) as u8 as f32);
            }
        }
        self.gain.reset(1.0);
        self.turn.reset(1.0);
        self.split.iter_mut().for_each(Crossover::reset);
    }
    /// Not the reference's: its first frame would then be a short one, and it starts on a click.
    fn set_start(&mut self, samples: usize) -> bool {
        (self.mix_ears.start, self.side_ears.start) = (samples, samples);
        true
    }
    fn tail(&self) -> f32 {
        0.05
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (on, from_side) = (c.on(CAPTURE), c.choice(FROM) == 1);
        if on && !self.was_on {
            let s = c.choice(SLOT);
            self.refs[s].start();
            self.ref_ears.reset();
            self.capturing = Some(s);
            self.play = 0;
        } else if !on && self.was_on {
            self.capturing = None;
        }
        self.was_on = on;
        c.viz.set(slot::CAPTURING, self.capturing.is_some() as u8 as f32);

        let frame_s = self.frame_s();
        let mut news = c.any_changed(&[SLOT, SMOOTH]);
        let listen = c.choice(LISTEN);
        // The reference passing through this track is not the mix.
        let mix_paused = self.capturing.is_some() && !from_side;
        for i in 0..c.n {
            let side = c.sidechain.map_or((0.0, 0.0), |(a, b)| {
                let ok = |x: f32| if x.is_finite() { x } else { 0.0 };
                (ok(a[i]), ok(b[i]))
            });
            if let Some(s) = self.capturing {
                let (a, b) = if from_side { side } else { (l[i], r[i]) };
                // Do not record the silence before the reference starts.
                if self.refs[s].len > 0 || a.abs().max(b.abs()) > 1e-4 {
                    self.refs[s].record(a, b);
                    if let Some(f) = self.ref_ears.tick(a, b) {
                        self.refs[s].frame(&f, REF_AVG_S / frame_s);
                        self.refs[s].publish(c.viz, s, frame_s);
                        news = true;
                    }
                }
            }
            if !mix_paused && let Some(f) = self.mix_ears.tick(l[i], r[i]) {
                self.mix.add(&f, (c.get(SPEED) / frame_s).max(1.0));
                news = true;
            }
            if listen == 2 && let Some(f) = self.side_ears.tick(side.0, side.1) {
                self.side.add(&f, (c.get(SPEED) / frame_s).max(1.0));
            }
        }
        if news {
            self.compare(c);
        }

        // What is there to listen to? Without a reference, stay on the mix.
        let slot_now = c.choice(SLOT);
        let playable = self.refs[slot_now].len > (0.2 * self.sr) as usize && self.capturing != Some(slot_now);
        let source = match listen {
            1 if playable => 1,
            2 if c.sidechain.is_some() => 2,
            _ => 0,
        };
        let loud = if source == 2 { if self.side.frames > 0.0 { lufs(self.side.k) } else { -70.0 } } else { self.refs[slot_now].loop_loud };
        let gain = if c.on(MATCH) && self.mix.frames > 0.0 && loud > -70.0 { (lufs(self.mix.k) - loud).clamp(-40.0, 18.0) } else { 0.0 };
        c.viz.set(slot::MATCH_GAIN, gain);
        let gain = 10f32.powf((gain + c.get(REF_TRIM)) * 0.05);

        // The loop runs while the host plays or the mix sounds, not forever after Stop.
        let busy = c.transport.playing || l.iter().chain(r.iter()).any(|x| x.abs() > 1e-5);
        let fall = c.n as f32 / (0.25 * self.sr);
        self.active = if busy { 1.0 } else { (self.active - fall).max(0.0) };

        let pick = |set: &mut [Ramp], k: usize| {
            for (i, m) in set.iter_mut().enumerate() {
                m.set_target((i == k) as u8 as f32);
            }
            set.iter().any(Ramp::is_moving)
        };
        let (band, channel) = (c.choice(BAND), c.choice(CHANNEL));
        let m0 = pick(&mut self.source, source);
        let m1 = pick(&mut self.band, band);
        let m2 = pick(&mut self.channel, channel);
        if source != 1 && !m0 {
            self.play = 0;
            self.playing = slot_now;
        }
        if self.playing != slot_now && self.turn.value() <= 0.0 {
            self.playing = slot_now;
            self.play = 0;
        }
        self.turn.set_target((self.playing == slot_now) as u8 as f32);
        if !(m0 || m1 || m2) && source == 0 && band == 0 && channel == 0 {
            self.gain.tick(gain);
            return;
        }
        for i in 0..c.n {
            let [a, b, d] = std::array::from_fn(|k| self.source[k].tick());
            let g = self.gain.tick(gain);
            let cap = if b > 0.0 && self.active > 0.0 { self.loop_sample(self.playing) } else { (0.0, 0.0) };
            let live = c.sidechain.map_or((0.0, 0.0), |(x, y)| if d > 0.0 && x[i].is_finite() && y[i].is_finite() { (x[i], y[i]) } else { (0.0, 0.0) });
            let (b, d) = (b * g * self.active * self.turn.tick(), d * g);
            let x = [a * l[i] + b * cap.0 + d * live.0, a * r[i] + b * cap.1 + d * live.1];
            let solo: [f32; 6] = std::array::from_fn(|k| self.band[k].tick());
            let y: [f32; 2] = std::array::from_fn(|ch| {
                let parts = self.split[ch].tick(x[ch]);
                solo[0] * x[ch] + parts[..5].iter().zip(&solo[1..]).map(|(p, g)| p * g).sum::<f32>()
            });
            let [st, mono, side] = std::array::from_fn(|k| self.channel[k].tick());
            let (m, s) = (0.5 * (y[0] + y[1]), 0.5 * (y[0] - y[1]));
            l[i] = st * y[0] + mono * m + side * s;
            r[i] = st * y[1] + mono * m + side * s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The built-in curve must sit where a capture of the same sound would: at a loudness of 0.
    #[test]
    fn typical_mix_is_normalised() {
        let k = k_weighting(48_000.0);
        let p: f32 = (0..BANDS)
            .map(|b| {
                let f = ThirdOctave::center_hz(b);
                let w = k[0].magnitude_at(f, 48_000.0) * k[1].magnitude_at(f, 48_000.0);
                10f32.powf(typical(b) * 0.1) * w * w
            })
            .sum();
        assert!(lufs(p).abs() < 0.1, "{}", lufs(p));
    }
}
