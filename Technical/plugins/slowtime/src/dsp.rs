use crate::tape::{HALF, Tape};
use crate::*;
use ct_dsp::filter::{LinkwitzRiley4, TiltEq};
use ct_dsp::util::{OnePoleSmoother, sin_turns, smoothstep};

/// One read head. Several can sound at once while jumps are blended.
#[derive(Clone, Copy, Default)]
struct Head {
    pos: f64,
    /// Samples of tape per sample of time, negative when running backwards.
    rate: f64,
    fade: f32,
    step: f32,
    level: f32,
    /// Change of speed at the start of the window and samples since then, to round that corner off.
    turn: f64,
    since: f64,
}
impl Head {
    /// Rounds the corner where the tape changes speed into a parabola `r` samples to either side.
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
const HEADS: usize = 6;
/// Seconds to either side of a change of direction that are rounded off.
const CORNER: f64 = 0.001;

pub struct Slowtime {
    sr: f32,
    tape: Tape,
    capacity: f64,
    heads: [Head; HEADS],
    main: usize,
    /// Head that fades in ahead of a window start and takes over on the beat.
    incoming: Option<usize>,
    octaves: f64,
    motor: f64,
    last_beat: f64,
    last_raw: f64,
    old_line: usize,
    last_window: f64,
    was: (usize, bool),
    first: bool,
    tilt: [TiltEq; 2],
    split: [LinkwitzRiley4; 4],
    low_on: OnePoleSmoother,
    apart: OnePoleSmoother,
    bin: usize,
    peaks: [f32; 2],
}

/// Everything about the window grid at one instant, in samples.
#[derive(Clone, Copy)]
struct Grid {
    /// Window length.
    w: f64,
    speed: f64,
    rev: bool,
}
impl Grid {
    /// Where the head belongs at `u`, as an offset from the start of the window.
    fn home(&self, u: f64) -> f64 {
        let run = self.speed * u;
        match (self.rev, self.speed > 1.0) {
            (false, false) => run,
            (false, true) => run.rem_euclid(self.w) - self.w,
            (true, false) => -run,
            (true, true) => -run.rem_euclid(self.w),
        }
    }
    fn rate(&self) -> f64 {
        if self.rev { -self.speed } else { self.speed }
    }
}

impl Slowtime {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            tape: Tape::new(),
            capacity: 0.0,
            heads: [Head::default(); HEADS],
            main: 0,
            incoming: None,
            octaves: 0.0,
            motor: 1.0,
            last_beat: 0.0,
            last_raw: 0.0,
            old_line: 0,
            last_window: 0.0,
            was: (0, false),
            first: true,
            tilt: [TiltEq::new(), TiltEq::new()],
            split: std::array::from_fn(|_| LinkwitzRiley4::new()),
            low_on: OnePoleSmoother::new(0.0),
            apart: OnePoleSmoother::new(0.0),
            bin: usize::MAX,
            peaks: [0.0; 2],
        }
    }
    /// Starts a head at `pos` over `fade` samples and lets every other one die away.
    fn jump(&mut self, pos: f64, rate: f64, fade: f64) -> usize {
        let keep = [Some(self.main), self.incoming];
        let k = (0..HEADS)
            .filter(|k| !keep.contains(&Some(*k)))
            .min_by(|a, b| self.heads[*a].fade.total_cmp(&self.heads[*b].fade))
            .unwrap_or(0);
        self.heads[k] = Head { pos, rate, fade: 0.0, step: (1.0 / fade.max(1.0)) as f32, level: 1.0, ..Head::default() };
        self.release(k, fade);
        k
    }
    fn release(&mut self, but: usize, fade: f64) {
        let corner = CORNER * self.sr as f64;
        for (j, h) in self.heads.iter_mut().enumerate() {
            if j != but {
                h.straighten(corner);
                let s = -(1.0 / fade.max(1.0)) as f32;
                h.step = if h.step < 0.0 { h.step.min(s) } else { s };
            }
        }
    }
}

impl Processor for Slowtime {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        // Two four-bar windows at 60 bpm. Slower songs fall back to shorter windows.
        self.capacity = 33.0 * sr as f64;
        self.tape.prepare(self.capacity as usize);
        self.low_on.prepare(sr, 15.0);
        self.apart.prepare(sr, 20.0);
        self.tilt.iter_mut().for_each(|t| t.prepare(sr));
        self.split.iter_mut().for_each(|s| s.prepare(sr));
        self.reset();
    }
    fn reset(&mut self) {
        self.tape.reset();
        self.heads = [Head::default(); HEADS];
        self.old_line = 0;
        (self.main, self.incoming, self.motor, self.first) = (0, None, 1.0, true);
        (self.bin, self.peaks) = (usize::MAX, [0.0; 2]);
        self.tilt.iter_mut().for_each(|t| t.reset());
        self.split.iter_mut().for_each(|s| s.reset());
        self.low_on.reset(0.0);
        self.apart.reset(0.0);
    }
    fn latency(&self) -> usize {
        HALF
    }
    fn tail(&self) -> f32 {
        8.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let per_bar = c.transport.beats_per_bar.clamp(1.0, 16.0);
        let bps = c.transport.bpm / 60.0 / c.sr as f64;
        let mut wb = window_beats(c.choice(WINDOW), per_bar);
        while 2.2 * wb / bps > self.capacity {
            wb *= 0.5;
        }
        let w = wb / bps;
        let goal = (snapped(c.get(SPEED), c.choice(SNAP)) as f64).log2();
        let glide = if c.get(GLIDE) < 0.5 { 1.0 } else { 1.0 - (-1.0 / (c.get(GLIDE) as f64 * 0.3e-3 * c.sr as f64)).exp() };
        let rev = c.on(REVERSE);
        let brake = bps / stop_beats(c.choice(STOP_TIME), per_bar);
        let start = [0.0, 0.25, 0.5, 1.0, 2.0][c.choice(START_TIME)];
        let spin = if start == 0.0 { 1.0 } else { bps / start };
        let period = auto_beats(c.choice(AUTO_STOP), per_bar);
        let now = (c.choice(WINDOW), rev);
        let mut mode_changed = now != self.was && !self.first;
        self.was = now;
        if c.changed(TONE) {
            self.tilt.iter_mut().for_each(|t| t.set(800.0, 9.0 * c.get(TONE)));
        }
        if c.changed(LOW) {
            self.split.iter_mut().for_each(|s| s.set_freq(c.get(LOW).max(21.0)));
        }
        let low_goal = if c.get(LOW) > 20.5 { 1.0 } else { 0.0 };
        if self.first {
            self.octaves = goal;
            self.low_on.reset(low_goal);
        }
        let corner = CORNER * c.sr as f64;
        let mut mix = c.ramp(MIX);

        for i in 0..c.n {
            self.tape.push(l[i], r[i]);
            let t = self.tape.now() as f64;
            // The host moves everything back by our latency, so this sample belongs to that much earlier.
            let raw = c.beat_at(i);
            if (raw - self.last_raw - bps).abs() > 0.5 * bps + 1e-4 && !self.first {
                self.old_line = HALF; // The song jumped. What we play now still belongs before the jump.
            }
            self.last_raw = raw;
            let beat = if self.old_line > 0 { self.last_beat + bps } else { raw - HALF as f64 * bps };
            self.old_line = self.old_line.saturating_sub(1);
            let jumped = (beat - self.last_beat - bps).abs() > 0.5 * bps + 1e-4;
            let window = (beat / wb + 1e-9).floor();
            let u = (beat - window * wb).max(0.0) / bps;
            let new_window = window != self.last_window;
            (self.last_beat, self.last_window) = (beat, window);

            self.octaves += (goal - self.octaves) * glide;
            if (goal - self.octaves).abs() < 1e-5 {
                self.octaves = goal;
            }
            let origin = t - u;
            // The preceding window has to be on tape before it can be read backwards or at double speed.
            // This also covers starting playback partway through a window. Allow for beat rounding.
            let speed = self.octaves.exp2();
            let waiting = (rev || speed > 1.0) && origin < w - 1e-5;
            let g = if waiting { Grid { w, speed: 1.0, rev: false } } else { Grid { w, speed, rev } };
            // Blends must fit inside a window, twice over when it is replayed at speed.
            let fade = (c.get(FADE) as f64 * 1e-3 * c.sr as f64).min(0.3 * w / g.speed.max(1.0)).max(1.0);
            let quick = fade.min(0.012 * c.sr as f64);

            // Brake.
            let (mut auto, mut restart, mut left) = (false, false, f64::MAX);
            if let Some(p) = period {
                let into = (beat + 1e-9 * p).rem_euclid(p);
                left = (p - into) / bps;
                auto = p - into <= (1.0 / brake * bps).min(p);
                restart = into < bps * 1.0001;
            }
            let stopping = c.on(STOP) || auto;
            if self.first {
                self.heads[0] = Head { pos: origin + g.home(u), rate: g.rate(), fade: 1.0, step: 0.0, level: 1.0, ..Head::default() };
                self.first = false;
            } else if restart && !c.on(STOP) && self.motor < 1.0 {
                self.motor = 1.0;
                self.main = match self.incoming.take() {
                    Some(k) => k,
                    None => self.jump(origin + g.home(u), g.rate(), quick),
                };
                self.heads[self.main].pos = origin + g.home(u);
            } else if jumped || mode_changed {
                if self.motor >= 1.0 {
                    // A song loop that ends on a window boundary meets the head already fading in.
                    let to = origin + g.home(u);
                    self.main = match self.incoming.take() {
                        Some(k) if jumped && u < 2.0 && !mode_changed => k,
                        None if (self.heads[self.main].pos - to).abs() <= 2.0
                            && (self.heads[self.main].rate - g.rate()).abs() <= 1e-6 && !mode_changed => self.main,
                        _ => self.jump(to, g.rate(), quick),
                    };
                    self.heads[self.main].pos = to;
                }
                self.incoming = None;
            } else if new_window && self.motor >= 1.0 {
                if let Some(k) = self.incoming.take() {
                    self.main = k;
                    self.heads[k].pos = origin + g.home(u);
                } else if (self.heads[self.main].pos - origin - g.home(u)).abs() > 2.0
                    || (self.heads[self.main].rate - g.rate()).abs() > 1e-6 {
                    // The first reverse window starts exactly at the live position but changes direction.
                    self.main = self.jump(origin + g.home(u), g.rate(), quick);
                }
            }
            mode_changed = false;
            if stopping {
                self.motor = (self.motor - brake).max(0.0);
            } else if self.motor < 1.0 {
                if self.motor == 0.0 {
                    self.heads[self.main].pos = t;
                }
                self.motor = (self.motor + spin).min(1.0);
            }

            // At unity even a fraction of a sample behind makes a permanent comb filter with the dry
            // signal. Crossfade the remaining offset once, then follow the exact latency-compensated clock.
            if g.rate() == 1.0 && self.motor >= 1.0 && !stopping && self.incoming.is_none() {
                if (self.heads[self.main].pos - t).abs() > 1e-6 {
                    self.main = self.jump(t, 1.0, quick);
                }
                self.heads[self.main].pos = t;
            }

            // Get the next head going before it is needed.
            let main = self.heads[self.main];
            let rem = if auto { left } else { w - u };
            // After a brake there is nothing to blend with, only an attack to protect.
            let fade = if auto { fade.min(0.002 * c.sr as f64) } else { fade };
            let ready = if auto { !c.on(STOP) } else { self.motor >= 1.0 && !stopping };
            if ready && rem <= fade && rem > 1.0 {
                let at_window = (rem - (w - u)).abs() < 2.0;
                let from_live = at_window && (g.rev || g.speed <= 1.0);
                let ahead = if at_window { if from_live { w } else { 0.0 } } else { g.home(u + rem) };
                let pos = if from_live { t } else { origin + ahead - g.rate() * rem };
                let needed = auto || (main.pos + main.rate * rem - origin - ahead).abs() > 2.0;
                if needed {
                    let k = match self.incoming {
                        Some(k) => k,
                        // After a late change there is less room; finish the blend past the beat instead.
                        None => self.jump(pos, 0.0, rem.max(0.6 * fade)),
                    };
                    self.incoming = Some(k);
                    self.heads[k].pos = pos;
                    self.heads[k].rate = if from_live { 1.0 } else { g.rate() };
                    self.heads[k].turn = if from_live { 1.0 - g.rate() } else { 0.0 };
                    self.heads[k].since = -rem;
                }
            } else if let Some(k) = self.incoming.take_if(|_| !ready) {
                // Someone pressed Stop during the blend: stay with the old head.
                let m = self.main;
                self.release(m, quick);
                self.heads[k].step = -(1.0 / quick) as f32;
                self.heads[m].step = (1.0 / quick) as f32;
            }

            // Above normal speed the previous window is replayed until the new one begins.
            if self.motor >= 1.0 && self.incoming.is_none() && g.speed > 1.0 {
                let to_edge = if rev { main.pos - (origin - w) } else { origin - main.pos };
                let time = to_edge / g.speed;
                if time <= fade && time < w - u - 2.0 {
                    let pos = main.pos + if rev { w } else { -w };
                    self.main = self.jump(pos.min(t), g.rate(), fade);
                }
            }

            let m = &mut self.heads[self.main];
            m.rate = g.rate() * self.motor;
            m.level = smoothstep((self.motor as f32 * 4.0).min(1.0));
            let mut wet = [0.0f32; 2];
            for h in &mut self.heads {
                h.fade = (h.fade + h.step).clamp(0.0, 1.0);
                if h.fade > 0.0 {
                    let gain = if h.fade >= 1.0 { h.level } else { h.level * sin_turns(0.25 * h.fade) };
                    let x = self.tape.read(h.heard(corner), Tape::kernel(h.rate));
                    wet[0] += gain * x[0];
                    wet[1] += gain * x[1];
                }
                h.pos += h.rate;
                h.since += 1.0;
            }

            let dry = self.tape.at(t as i64);
            let m = self.heads[self.main];
            let far = if (t - (m.pos - m.rate)).abs() < 0.5 && self.motor >= 1.0 { 0.0 } else { 1.0 };
            let apart = self.apart.tick(far);
            let low_on = self.low_on.tick(low_goal);
            let x = mix.tick();
            // An untouched signal adds in phase, a slowed one does not: move between the two laws.
            let (sd, sw) = (sin_turns(0.25 * (1.0 - x)), sin_turns(0.25 * x));
            let (gd, gw) = (1.0 - x + apart * (sd - 1.0 + x), x + apart * (sw - x));
            for (k, out) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let mut y = if c.get(TONE) == 0.0 { wet[k] } else { self.tilt[k].tick(wet[k]) };
                if low_on > 1e-4 {
                    let low = self.split[k].tick(dry[k]).0;
                    let high = self.split[2 + k].tick(y).1;
                    y += low_on * (low + high - y);
                }
                *out = gd * dry[k] + gw * y;
            }

            // Picture: peaks of what came in and what went out, by position in the window.
            let bin = ((u / w * 256.0) as usize).min(255);
            if bin != self.bin {
                if self.bin < 256 {
                    let odd = (window as i64 - (bin < self.bin) as i64).rem_euclid(2) as usize;
                    c.viz.set_curve(odd, self.bin, self.peaks[0]);
                    c.viz.set_curve(2, self.bin, self.peaks[1]);
                }
                (self.bin, self.peaks) = (bin, [0.0; 2]);
            }
            self.peaks[0] = self.peaks[0].max(dry[0].abs()).max(dry[1].abs());
            self.peaks[1] = self.peaks[1].max(l[i].abs()).max(r[i].abs());
            if i + 1 == c.n {
                c.viz.set(0, m.rate as f32);
                c.viz.set(1, 12.0 * goal as f32);
                c.viz.set(2, ((t - m.pos) * 1000.0 / c.sr as f64) as f32);
                c.viz.set(3, (u / w) as f32);
                c.viz.set(4, ((m.pos - origin) / w) as f32);
                c.viz.set(5, window.rem_euclid(1024.0) as f32);
                c.viz.set(6, self.motor as f32);
            }
        }
    }
}
