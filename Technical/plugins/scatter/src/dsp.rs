use crate::pattern::*;
use crate::tape::{HALF, Tape};
use crate::*;
use ct_dsp::filter::{LinkwitzRiley4, Svf, SvfMode};
use ct_dsp::shape::Bitcrush;
use ct_dsp::util::{OnePoleSmoother, sin_turns, smoothstep};

#[derive(Clone, Copy, Default)]
struct Head {
    pos: f64,
    rate: f64,
    /// Blend, 0 to 1.
    fade: f32,
    step: f32,
    gain: f32,
    /// Closes the head when Length is short, 1 is open.
    gate: f32,
    close: f32,
    /// Change of speed at the start and samples since then: that corner is rounded off.
    turn: f64,
    since: f64,
}
const HEADS: usize = 6;
/// Seconds to either side of a change of speed that are rounded off.
const CORNER: f64 = 0.001;

impl Head {
    fn heard(&self, r: f64) -> f64 {
        let near = r - self.since.abs();
        if near > 0.0 { self.pos - self.turn * near * near / (4.0 * r) } else { self.pos }
    }
    /// Lets go of the grid: carry on in a straight line from wherever the corner had got to.
    fn straighten(&mut self, r: f64) {
        let near = r - self.since.abs();
        if near > 0.0 {
            self.pos = self.heard(r);
            self.rate += self.turn * near / (2.0 * r) * self.since.signum();
        }
        self.turn = 0.0;
    }
}

pub struct Scatter {
    sr: f32,
    tape: Tape,
    capacity: f64,
    heads: [Head; HEADS],
    main: usize,
    incoming: Option<usize>,
    /// Times in absolute beats.
    now: Segment,
    next: Segment,
    last_beat: f64,
    last_raw: f64,
    old_line: usize,
    first: bool,
    crush: [Bitcrush; 2],
    crush_on: OnePoleSmoother,
    /// Start of the block the crusher was set up for.
    crushing: f64,
    sweep: [Svf; 2],
    sweep_on: OnePoleSmoother,
    split: [LinkwitzRiley4; 4],
    low_on: OnePoleSmoother,
    apart: OnePoleSmoother,
    bin: usize,
    peak: f32,
}

/// The segment at `beat`, with its times moved from the cycle to the song.
fn locate(p: &dyn Fn(usize) -> f32, beat: f64, per_bar: f64) -> Segment {
    let (start, end, n) = cycle_at(p, beat, per_bar);
    let mut s = Pattern::resolve(p, n).segment(beat - start);
    s.start += start;
    s.block += start;
    s.end = (s.end + start).min(end);
    s
}

const SHAPING: [usize; 13] = [CHANCE, RATE, LENGTH, PITCH, FADE, MUTATE, SEED, STEPS, SIZE, VARIATION, RESTART, SWING, JOIN];

impl Scatter {
    pub fn new() -> Self {
        let s = Segment { start: 0.0, end: 0.0, fx: THRU, behind: 0.0, rate: 1.0, gain: 1.0, amt: 0.0, block: 0.0, span: 1.0, live: true };
        Self {
            sr: 48_000.0,
            tape: Tape::new(),
            capacity: 0.0,
            heads: [Head::default(); HEADS],
            main: 0,
            incoming: None,
            now: s,
            next: s,
            last_beat: 0.0,
            last_raw: 0.0,
            old_line: 0,
            first: true,
            crush: [Bitcrush::new(), Bitcrush::new()],
            crush_on: OnePoleSmoother::new(0.0),
            crushing: f64::NAN,
            sweep: [Svf::new(), Svf::new()],
            sweep_on: OnePoleSmoother::new(0.0),
            split: std::array::from_fn(|_| LinkwitzRiley4::new()),
            low_on: OnePoleSmoother::new(0.0),
            apart: OnePoleSmoother::new(0.0),
            bin: usize::MAX,
            peak: 0.0,
        }
    }
    /// Starts a head at `pos` over `fade` samples and lets every other one die away.
    fn jump(&mut self, pos: f64, rate: f64, gain: f32, fade: f64) -> usize {
        let keep = [Some(self.main), self.incoming];
        let loud = |h: &Head| h.fade * h.gate * h.gain;
        let k = (0..HEADS).filter(|k| !keep.contains(&Some(*k))).min_by(|a, b| loud(&self.heads[*a]).total_cmp(&loud(&self.heads[*b]))).unwrap_or(0);
        self.heads[k] = Head { pos, rate, gain, step: (1.0 / fade.max(1.0)) as f32, gate: 1.0, ..Head::default() };
        let (corner, s) = (CORNER * self.sr as f64, -(1.0 / fade.max(1.0)) as f32);
        for (j, h) in self.heads.iter_mut().enumerate() {
            if j != k {
                h.straighten(corner);
                h.step = if h.step < 0.0 { h.step.min(s) } else { s };
            }
        }
        k
    }
    /// Keeps a reverse or long jump inside the tape at very slow tempos.
    fn depth(&self, x: f64) -> f64 {
        x.min(self.capacity * 0.95)
    }
}

impl Processor for Scatter {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.capacity = 33.0 * sr as f64;
        self.tape.prepare(self.capacity as usize);
        self.crush.iter_mut().for_each(|x| x.prepare(sr));
        self.sweep.iter_mut().for_each(|x| x.prepare(sr));
        self.split.iter_mut().for_each(|x| x.prepare(sr));
        for s in [&mut self.crush_on, &mut self.sweep_on] {
            s.prepare(sr, 1.0);
        }
        self.low_on.prepare(sr, 15.0);
        self.apart.prepare(sr, 5.0);
        self.reset();
    }
    fn reset(&mut self) {
        self.tape.reset();
        self.heads = [Head::default(); HEADS];
        self.old_line = 0;
        (self.main, self.incoming, self.first) = (0, None, true);
        (self.bin, self.peak, self.crushing) = (usize::MAX, 0.0, f64::NAN);
        self.crush.iter_mut().for_each(|x| x.reset());
        self.sweep.iter_mut().for_each(|x| x.reset());
        self.split.iter_mut().for_each(|x| x.reset());
        for s in [&mut self.crush_on, &mut self.sweep_on, &mut self.low_on, &mut self.apart] {
            s.reset(0.0);
        }
    }
    fn latency(&self) -> usize {
        HALF
    }
    fn tail(&self) -> f32 {
        2.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let sr = c.sr as f64;
        let per_bar = c.transport.beats_per_bar.clamp(1.0, 16.0);
        let bps = c.transport.bpm / 60.0 / sr;
        let mut edited = !self.first && (c.any_changed(&SHAPING) || (FX1..FX1 + 16).chain(AMT1..AMT1 + 16).any(|i| c.changed(i)));
        let smooth = c.get(SMOOTH) as f64 * 1e-3 * sr;
        let follow = (1.0 - (-1.0 / (0.0005 * sr)).exp()) as f32;
        let corner = CORNER * sr;
        let length = c.get(LENGTH) as f64;
        if c.changed(LOW) {
            self.split.iter_mut().for_each(|s| s.set_freq(c.get(LOW).max(21.0)));
        }
        let low_goal = if c.get(LOW) > 20.5 { 1.0 } else { 0.0 };
        if self.first {
            self.low_on.reset(low_goal);
        }
        let mut mix = c.ramp(MIX);
        // The filter always listens, wide open between sweeps, so it never starts from a stale state.
        if self.now.fx == SWEEP {
            let t = ((c.beat_at(0) - HALF as f64 * bps - self.now.block) / self.now.span).clamp(0.0, 1.0) as f32;
            let floor = 3000.0 * 0.03f32.powf(self.now.amt);
            let hz = 18_000.0 * (floor / 18_000.0).powf(t.powf(0.7));
            self.sweep.iter_mut().for_each(|x| x.set(SvfMode::Lowpass, hz, 1.6, 0.0));
        } else if self.sweep_on.value() < 1e-3 {
            self.sweep.iter_mut().for_each(|x| x.set(SvfMode::Lowpass, 18_000.0, 1.6, 0.0));
        }

        for i in 0..c.n {
            self.tape.push(l[i], r[i]);
            let t = self.tape.now() as f64;
            let raw = c.beat_at(i);
            if (raw - self.last_raw - bps).abs() > 0.5 * bps + 1e-4 && !self.first {
                self.old_line = HALF; // The song jumped. What we play now still belongs before the jump.
            }
            self.last_raw = raw;
            let beat = if self.old_line > 0 { self.last_beat + bps } else { raw - HALF as f64 * bps };
            self.old_line = self.old_line.saturating_sub(1);
            let jumped = (beat - self.last_beat - bps).abs() > 0.5 * bps + 1e-4;
            self.last_beat = beat;

            // Which segment are we in, and is its head already playing?
            let u = |s: &Segment| (beat - s.start) / bps;
            let place = |s: &Segment, depth: f64| t - depth + (u(s) * (s.rate - 1.0)).min(depth);
            // An automation update on the beat must still let the prepared head take over.
            if !self.first && !jumped && beat >= self.now.end - 1e-9 {
                self.now = self.next;
                self.next = locate(&|i| c.get(i), self.now.end + 1e-9, per_bar);
                let depth = self.depth(self.now.behind / bps);
                if let Some(k) = self.incoming.take() {
                    self.main = k;
                    self.heads[k].pos = place(&self.now, depth);
                    self.heads[k].rate = self.now.rate;
                }
            }
            if self.first {
                self.now = locate(&|i| c.get(i), beat, per_bar);
                self.next = locate(&|i| c.get(i), self.now.end, per_bar);
                self.heads[0] = Head { pos: t, rate: 1.0, fade: 1.0, gain: self.now.gain, gate: 1.0, ..Head::default() };
                self.first = false;
            } else if jumped || edited {
                let s = locate(&|i| c.get(i), beat, per_bar);
                let n = locate(&|i| c.get(i), s.end + 1e-9, per_bar);
                // Fade changes level only. Repeat and Gate Amounts select a discrete period,
                // already reflected in the segment times. Neither needs a new tape head.
                let same = |a: &Segment, b: &Segment| {
                    (a.start - b.start).abs() < 1e-6
                        && (a.end - b.end).abs() < 1e-6
                        && (a.fx, a.behind, a.rate, a.span) == (b.fx, b.behind, b.rate, b.span)
                        && (matches!(a.fx, REPEAT | GATE) || a.amt == b.amt)
                };
                let through = |s: &Segment| s.live && !matches!(s.fx, REPEAT | GATE | MUTE);
                let ready = self.incoming;
                if jumped || !same(&s, &self.now) || !same(&n, &self.next) {
                    self.crushing = f64::NAN;
                    let whole = through(&s) && through(&self.now) || !jumped && same(&s, &self.now);
                    if ready.is_some() || !whole {
                        // A song loop that starts a new segment meets a head that is already fading in.
                        self.incoming = None;
                        self.main = match ready {
                            Some(k) if jumped && u(&s) < 2.0 => k,
                            _ => self.jump(t, s.rate, s.gain, 0.004 * sr),
                        };
                        let h = &mut self.heads[self.main];
                        h.pos = if s.live { t } else { place(&s, (s.behind / bps).min(0.95 * self.capacity)) };
                        (h.rate, h.gain) = (s.rate, s.gain);
                    }
                }
                (self.now, self.next) = (s, n);
            }
            edited = false;
            if self.now.fx == CRUSH && self.crushing != self.now.block {
                self.crushing = self.now.block;
                let a = self.now.amt;
                for x in &mut self.crush {
                    x.reset();
                    x.set(11.0 - 8.0 * a, 14_000.0 * 0.09f32.powf(a), false);
                }
            }

            // Get the next head going before it is needed, so its attack arrives whole.
            let (s, n) = (self.now, self.next);
            let u = u(&s);
            let rem = (s.end - beat) / bps;
            let span = (s.end - s.start) / bps;
            let fade = smooth.min(0.4 * span).max(1.0);
            // Length: a repeat may stop early. A gate is open for half the time at most.
            let open = match s.fx {
                REPEAT => length * span,
                GATE => 0.5 * length * span,
                _ => f64::MAX,
            };
            if u >= open - fade && open < span - fade {
                self.heads[self.main].close = (1.0 / fade) as f32;
            }
            let runs_on = s.live && n.live && s.gain == n.gain && open >= span - 1.0;
            if rem <= fade && rem > 0.0 && !runs_on {
                let depth = self.depth(n.behind / bps);
                let from_live = n.behind == 0.0;
                let pos = if from_live { t } else { t - depth + rem - rem * n.rate };
                let k = match self.incoming {
                    Some(k) => k,
                    None => {
                        // After a late edit there is less room; finish the blend past the beat instead.
                        let k = self.jump(pos, 1.0, n.gain, rem.max(0.6 * fade));
                        self.heads[k].turn = if from_live { 1.0 - n.rate } else { 0.0 };
                        self.heads[k].since = -rem;
                        k
                    }
                };
                self.incoming = Some(k);
                self.heads[k].pos = pos;
                self.heads[k].rate = if from_live { 1.0 } else { n.rate };
                self.heads[k].gain += (n.gain - self.heads[k].gain) * follow;
            }

            let m = &mut self.heads[self.main];
            m.gain += (s.gain - m.gain) * follow;
            if s.fx == HALT {
                // A linear brake that reaches standstill after a part of the block set by Amount.
                let t = u / (s.span / bps * (1.0 - 0.75 * s.amt as f64)).max(1.0);
                m.rate = (1.0 - t).max(0.0);
                m.gain = smoothstep((m.rate as f32 * 5.0).min(1.0));
            } else if s.live {
                m.rate = 1.0;
            } else if m.rate > 1.0 && m.pos + m.rate * fade * 1.5 > t {
                m.close = (1.0 / fade) as f32; // A fast repeat has used up its slice.
            }

            let mut wet = [0.0f32; 2];
            for h in &mut self.heads {
                h.fade = (h.fade + h.step).clamp(0.0, 1.0);
                h.gate = (h.gate - h.close).max(0.0);
                let gain = h.gain * h.gate;
                if h.fade > 0.0 && gain > 0.0 {
                    let gain = if h.fade >= 1.0 { gain } else { gain * sin_turns(0.25 * h.fade) };
                    let x = self.tape.read(h.heard(corner), Tape::kernel(h.rate));
                    wet[0] += gain * x[0];
                    wet[1] += gain * x[1];
                }
                h.pos += h.rate;
                h.since += 1.0;
            }

            let crush = self.crush_on.tick((s.fx == CRUSH) as u8 as f32);
            let sweep = self.sweep_on.tick((s.fx == SWEEP) as u8 as f32);
            let low_on = self.low_on.tick(low_goal);
            let m = self.heads[self.main];
            let same = s.live && s.fx != CRUSH && s.fx != SWEEP && m.gain * m.gate == 1.0;
            let apart = self.apart.tick(if same { 0.0 } else { 1.0 });
            let dry = self.tape.at(t as i64);
            let x = mix.tick();
            // An untouched signal adds in phase, a displaced one does not: move between the two laws.
            let (sd, sw) = (sin_turns(0.25 * (1.0 - x)), sin_turns(0.25 * x));
            let (gd, gw) = (1.0 - x + apart * (sd - 1.0 + x), x + apart * (sw - x));
            for (k, out) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let mut y = wet[k];
                if crush > 1e-4 {
                    y += crush * (self.crush[k].tick(y) - y);
                }
                let swept = self.sweep[k].tick(y);
                if sweep > 1e-4 {
                    y += sweep * (swept - y);
                }
                if low_on > 1e-4 {
                    let low = self.split[k].tick(dry[k]).0;
                    let high = self.split[2 + k].tick(y).1;
                    y += low_on * (low + high - y);
                }
                *out = gd * dry[k] + gw * y;
            }

            // Picture: output peaks by position in the pattern.
            if i % 8 == 0 {
                let (start, _, number) = cycle_at(&|i| c.get(i), beat, per_bar);
                let len = c.get(STEPS) as f64;
                let size = SIZE_BEATS[(c.choice(SIZE)).min(5)];
                let place = ((beat - start) / size).clamp(0.0, 15.999);
                let bin = (place * 16.0) as usize;
                if bin != self.bin {
                    if self.bin < 256 {
                        c.viz.set_curve(0, self.bin, self.peak);
                    }
                    (self.bin, self.peak) = (bin, 0.0);
                }
                if i == 0 {
                    c.viz.set(0, 1.0 + place.min(len) as f32);
                    c.viz.set(1, s.fx as f32);
                    c.viz.set(2, ((t - m.pos) * bps / size) as f32);
                    c.viz.set(3, number.rem_euclid(1 << 16) as f32);
                }
            }
            self.peak = self.peak.max(l[i].abs()).max(r[i].abs());
        }
    }
}
