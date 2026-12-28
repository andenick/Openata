//! Pitch-synchronous overlap-add: the voice is cut into grains two periods long, one centred on
//! every period, and the grains are laid out again at the new period. The grains themselves are
//! not stretched, so vowels keep their formants; reading them faster or slower moves the formants
//! on their own.
//!
//! Written from the description in E. Moulines and F. Charpentier, "Pitch-synchronous waveform
//! processing techniques for text-to-speech synthesis using diphones" (1990).

use ct_dsp::pitch::Yin;
use ct_dsp::util::hz_to_midi;

/// Samples a read needs on either side.
pub const HALF: usize = 16;
const TAPS: usize = 2 * HALF;
const PHASES: usize = 256;
/// Kernel cutoffs relative to Nyquist, for reading faster than normal.
const CUTS: [f64; 5] = [1.0, 0.84, 0.707, 0.595, 0.5];

/// A mono ring buffer read between samples through 32-tap windowed-sinc kernels.
pub struct Tape {
    buf: Vec<f32>,
    mask: i64,
    pub written: i64,
    kernels: Vec<[f32; TAPS]>,
}
fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
    while term > 1e-12 * sum {
        term *= (x / (2.0 * k)).powi(2);
        sum += term;
        k += 1.0;
    }
    sum
}
impl Tape {
    pub fn new() -> Self {
        Self { buf: vec![0.0; 1 + TAPS], mask: 0, written: 0, kernels: vec![] }
    }
    pub fn prepare(&mut self, samples: usize) {
        let n = (samples + 4 * TAPS).next_power_of_two();
        self.buf = vec![0.0; n + TAPS];
        self.mask = n as i64 - 1;
        self.written = 0;
        self.kernels.clear();
        for cut in CUTS {
            for p in 0..=PHASES {
                let mut k = [0.0f64; TAPS];
                for (j, k) in k.iter_mut().enumerate() {
                    let x = j as f64 - (HALF - 1) as f64 - p as f64 / PHASES as f64;
                    let w = 1.0 - (x / HALF as f64).powi(2);
                    let sinc = if x.abs() < 1e-9 { cut } else { (std::f64::consts::PI * cut * x).sin() / (std::f64::consts::PI * x) };
                    *k = if w > 0.0 { sinc * bessel_i0(8.0 * w.sqrt()) / bessel_i0(8.0) } else { 0.0 };
                }
                let sum: f64 = k.iter().sum();
                self.kernels.push(k.map(|v| (v / sum) as f32));
            }
        }
    }
    pub fn reset(&mut self) {
        self.buf.fill(0.0);
        self.written = 0;
    }
    #[inline]
    pub fn push(&mut self, x: f32) {
        let i = (self.written & self.mask) as usize;
        self.buf[i] = x;
        if i < TAPS {
            let n = self.mask as usize + 1;
            self.buf[n + i] = x;
        }
        self.written += 1;
    }
    #[inline]
    pub fn at(&self, pos: i64) -> f32 {
        self.buf[(pos & self.mask) as usize]
    }
    pub fn kernel(speed: f64) -> usize {
        CUTS.iter().position(|c| c * speed.abs() <= 1.001).unwrap_or(CUTS.len() - 1)
    }
    #[inline]
    pub fn read(&self, pos: f64, kernel: usize) -> f32 {
        let i = pos.floor();
        let ph = (pos - i) * PHASES as f64;
        let p = (ph as usize).min(PHASES - 1);
        let t = (ph - p as f64) as f32;
        let base = kernel * (PHASES + 1) + p;
        let (Some(a), Some(b)) = (self.kernels.get(base), self.kernels.get(base + 1)) else { return 0.0 };
        let start = ((i as i64 - (HALF as i64 - 1)) & self.mask) as usize;
        let mut y = [0.0f32; 8];
        for ((x, a), b) in self.buf[start..start + TAPS].chunks(8).zip(a.chunks(8)).zip(b.chunks(8)) {
            for m in 0..8 {
                y[m] += (a[m] + t * (b[m] - a[m])) * x[m];
            }
        }
        y.iter().sum()
    }
}

#[derive(Clone, Copy, Default)]
pub struct Mark {
    /// Centre of the period, in samples since the start.
    pub pos: f64,
    pub period: f64,
    /// Sung pitch as a MIDI note; meaningless when unvoiced.
    pub pitch: f32,
    pub voiced: bool,
}
pub const MARKS: usize = 256;

/// Listens to the input, decides what is sung and marks every period.
pub struct Listener {
    sr: f32,
    pub tape: Tape,
    yins: [Yin; 3],
    range: usize,
    marks: [Mark; MARKS],
    /// Marks made so far; the newest is `count - 1`.
    pub count: usize,
    /// A pitch waiting to be believed, and how often it was confirmed.
    candidate: f32,
    last: f32,
    same: usize,
    misses: usize,
    pub pitch: Option<f32>,
    pub clarity: f32,
}
// Leave headroom below a bass guitar's open E (41.2 Hz) for tuning and vibrato.
pub const LOWEST: [f32; 3] = [40.0, 75.0, 130.0];

impl Listener {
    pub fn new() -> Self {
        Self { sr: 48_000.0, tape: Tape::new(), yins: std::array::from_fn(|_| Yin::new()), range: 1, marks: [Mark::default(); MARKS], count: 0, candidate: 0.0, last: 0.0, same: 0, misses: 99, pitch: None, clarity: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        for (y, lo) in self.yins.iter_mut().zip(LOWEST) {
            y.prepare(sr, lo, 1300.0);
            y.set_threshold(0.17);
        }
        self.tape.prepare((0.35 * sr) as usize);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.yins.iter_mut().for_each(Yin::reset);
        self.tape.reset();
        self.marks = [Mark { period: 0.005 * self.sr as f64, ..Mark::default() }; MARKS];
        (self.count, self.misses, self.pitch, self.clarity) = (1, 99, None, 0.0);
        (self.candidate, self.same) = (0.0, 0);
    }
    pub fn set_range(&mut self, range: usize) {
        if range != self.range {
            self.range = range.min(2);
            self.yins[self.range].reset();
        }
    }
    pub fn mark(&self, k: usize) -> Mark {
        self.marks[k % MARKS]
    }
    /// The mark nearest to a position.
    pub fn nearest(&self, pos: f64) -> Mark {
        let mut best = self.mark(self.count - 1);
        for k in 2..MARKS.min(self.count + 1) {
            let m = self.mark(self.count - k);
            if (m.pos - pos).abs() > (best.pos - pos).abs() {
                break;
            }
            best = m;
        }
        best
    }

    pub fn push(&mut self, x: f32) {
        self.tape.push(x);
        if self.yins[self.range].push(x) {
            let e = self.yins[self.range].estimate();
            self.clarity = e.map_or(0.0, |e| e.clarity);
            match e.filter(|e| e.clarity > 0.8) {
                Some(e) => {
                    let p = hz_to_midi(e.hz);
                    // A short gap does not wipe the memory of the last note.
                    let held = if self.misses < 20 { self.last } else { p };
                    // While the window straddles two notes, YIN may report a period long enough
                    // to fit both. So a leap has to be confirmed, and a long one down for a while.
                    let wait = match p - held {
                        d if d.abs() < 1.5 => 0,
                        d if d < -8.5 => 9,
                        d if d > 8.5 => 4,
                        _ => 1,
                    };
                    self.same = if (p - self.candidate).abs() < 0.8 { self.same + 1 } else { 0 };
                    self.candidate = p;
                    if self.same >= wait {
                        self.pitch = Some(p);
                        self.last = p;
                    }
                    if self.pitch.is_some() {
                        self.misses = 0;
                    }
                }
                None => {
                    self.misses += 1;
                    if self.misses > 1 {
                        self.pitch = None;
                    }
                }
            }
        }
        self.mark_periods();
    }

    fn mark_periods(&mut self) {
        let last = self.mark(self.count - 1);
        let now = self.tape.written - 1;
        let Some(pitch) = self.pitch else {
            let step = 0.005 * self.sr as f64;
            if last.pos + step <= now as f64 {
                self.add(Mark { pos: last.pos + step, period: step, pitch: last.pitch, voiced: false });
            }
            return;
        };
        let p = self.sr as f64 / (440.0 * ((pitch as f64 - 69.0) / 12.0).exp2());
        let search = (0.12 * p).max(3.0);
        let c = last.pos + p;
        if c + 0.5 * p + search + 2.0 > now as f64 {
            return;
        }
        let half = (0.5 * p) as i64;
        let mut pos = c;
        if last.voiced {
            pos = last.pos + self.lag(last.pos.round() as i64, p, search, half);
        }
        // Centre of energy within the period, as a fraction of it.
        let (mut a, mut b, mut e) = (0.0f64, 0.0f64, 1e-12f64);
        let mid = pos.round() as i64;
        let turn = std::f64::consts::TAU / p;
        let (cd, sd) = (turn.cos(), turn.sin());
        let (mut co, mut si) = ((turn * -half as f64).cos(), (turn * -half as f64).sin());
        for j in -half..=half {
            let x = self.tape.at(mid + j) as f64;
            let x = x * x;
            a += x * co;
            b += x * si;
            e += x;
            (co, si) = (co * cd - si * sd, si * cd + co * sd);
        }
        let away = b.atan2(a) / turn;
        // On a new note start there; later only lean towards it, so the grains stay in step.
        pos += if last.voiced { (0.06 * away * (a * a + b * b).sqrt() / e).clamp(-0.01 * p, 0.01 * p) } else { away };
        self.add(Mark { pos, period: p, pitch, voiced: true });
    }
    fn add(&mut self, m: Mark) {
        self.marks[self.count % MARKS] = m;
        self.count += 1;
    }
    /// How far on the waveform around `from` comes back, near `p`.
    fn lag(&self, from: i64, p: f64, search: f64, half: i64) -> f64 {
        let score = |lag: i64, stride: usize| {
            let (mut xy, mut yy) = (0.0f32, 1e-12f32);
            for j in (-half..=half).step_by(stride) {
                let (x, y) = (self.tape.at(from + j), self.tape.at(from + lag + j));
                xy += x * y;
                yy += y * y;
            }
            xy / yy.sqrt()
        };
        let (lo, hi) = ((p - search).ceil() as i64, (p + search).floor() as i64);
        let coarse = (half / 60).clamp(1, 8);
        let mut best = (f32::MIN, p.round() as i64);
        for lag in (lo..=hi).step_by(coarse as usize) {
            let s = score(lag, coarse as usize);
            if s > best.0 {
                best = (s, lag);
            }
        }
        if coarse > 1 {
            let c = best.1;
            best.0 = f32::MIN;
            for lag in c - coarse..=c + coarse {
                let s = score(lag, 2);
                if s > best.0 {
                    best = (s, lag);
                }
            }
        }
        let (a, b, c) = (score(best.1 - 1, 1), score(best.1, 1), score(best.1 + 1, 1));
        let den = a - 2.0 * b + c;
        best.1 as f64 + if den < 0.0 { (0.5 * (a - c) / den).clamp(-1.0, 1.0) as f64 } else { 0.0 }
    }
}

#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    /// Centre in the output and in the source, both in samples since the start.
    at: f64,
    from: f64,
    /// Half length before and after the centre, in output samples.
    rise: f64,
    fall: f64,
    speed: f64,
    kernel: usize,
    gain: f32,
}

/// Lays grains out again, for one voice.
pub struct Singer {
    grains: [Grain; 24],
    /// Centre of the next grain.
    next: f64,
}
/// What a voice should do with the period it is about to repeat.
pub struct Plan {
    /// Output pitch as a MIDI note.
    pub pitch: f32,
    /// Formant shift in semitones.
    pub formant: f32,
    pub gain: f32,
}
impl Singer {
    pub fn new() -> Self {
        Self { grains: [Grain::default(); 24], next: 0.0 }
    }
    pub fn reset(&mut self) {
        *self = Self::new();
    }
    /// Starts whatever begins within the next `ahead` samples after `t`. `plan` is asked once for
    /// every grain, with the period it takes and how long the voice waits until the next one.
    pub fn schedule(&mut self, ear: &Listener, sr: f32, t: f64, ahead: f64, delay: f64, mut plan: impl FnMut(&Mark) -> Plan) {
        if self.next < t - 0.05 * sr as f64 {
            self.next = t + ahead;
        }
        for _ in 0..8 {
            let m = ear.nearest(self.next - delay);
            // Formants may move by an octave at most, so no grain is longer than this.
            if self.next - 2.0 * m.period > t + ahead {
                return;
            }
            let p = plan(&m);
            let speed = if m.voiced { (p.formant as f64 / 12.0).exp2() } else { 1.0 };
            let half = m.period / speed;
            if self.next - half > t + ahead {
                return;
            }
            let step = if m.voiced { sr as f64 / (440.0 * ((p.pitch as f64 - 69.0) / 12.0).exp2()) } else { m.period };
            let g = Grain {
                on: true,
                at: self.next,
                from: m.pos,
                rise: half.min(self.next - t).max(8.0),
                fall: half,
                speed,
                kernel: Tape::kernel(speed),
                // More grains per second and shorter ones: keep the power the same.
                gain: p.gain * ((step / m.period * speed) as f32).sqrt(),
            };
            if let Some(slot) = self.grains.iter_mut().find(|g| !g.on) {
                *slot = g;
            }
            self.next += step.max(16.0);
        }
    }
    #[inline]
    pub fn tick(&mut self, tape: &Tape, t: f64) -> f32 {
        let mut y = 0.0;
        for g in self.grains.iter_mut().filter(|g| g.on) {
            let d = t - g.at;
            if d >= g.fall {
                g.on = false;
            } else if d > -g.rise {
                let x = (d / if d < 0.0 { g.rise } else { g.fall }) as f32;
                let w = ct_dsp::util::sin_turns(0.25 * (1.0 - x.abs()));
                y += g.gain * w * w * tape.read(g.from + d * g.speed, g.kernel);
            }
        }
        y
    }
}
