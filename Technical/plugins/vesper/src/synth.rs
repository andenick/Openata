//! The instrument: shares keys among voices, turns knobs and fingers into targets once per chunk,
//! and mixes the voices at twice the host rate.

use crate::keys::{Act, Keys, VOICES};
use crate::voice::*;
use crate::*;
use ct_dsp::pitch::Drift;
use ct_dsp::shape::Down;
use ct_dsp::util::{Rng, sin_turns};

/// Samples between two steps of the slow wander.
const WANDER: usize = 32;
/// Oscillator level into the filter at 0 dB of drive.
const FEED: f32 = 0.35;
/// Most that voices differ at full Drift, before the slow wander is added.
pub const TUNE_CT: f32 = 16.0;
const CUTOFF_OCT: f32 = 0.45;
const TIME: f32 = 0.4;

/// Filter coefficients and levels of four voices for one host sample.
#[derive(Clone, Copy, Default)]
struct Moves {
    g: Four,
    res: Four,
    left: Four,
    right: Four,
}
/// Everything that glides from chunk to chunk.
#[derive(Clone, Copy, Default)]
struct Aim {
    waves: [Waves; 2],
    inc: [f64; 2],
    cut: f32,
    res: f32,
    pw: f32,
    amp: f32,
    pan: [f32; 2],
    sweep: f32,
    cross: f32,
}
struct Voice {
    nature: Nature,
    osc: [Vco; 2],
    env: [Env; 2],
    times: [Times; 2],
    finger: Finger,
    vel: f32,
    pitch: f32,
    goal: f32,
    now: Aim,
    fresh: bool,
    vib: f32,
    sway: f32,
    wander: [Drift; 3],
    drifted: [f32; 3],
}
impl Voice {
    fn new(v: usize) -> Self {
        let nature = nature(v);
        Self {
            nature,
            osc: [Vco::new(), Vco::new()],
            env: Default::default(),
            times: Default::default(),
            finger: Finger::default(),
            vel: 0.0,
            pitch: -1.0,
            goal: 60.0,
            now: Aim::default(),
            fresh: true,
            vib: v as f32 * 0.29 % 1.0,
            sway: v as f32 * 0.41 % 1.0,
            wander: std::array::from_fn(|k| Drift::new((v * 3 + k) as u64 + 77)),
            drifted: [0.0; 3],
        }
    }
}

pub struct Vesper {
    sr: f32,
    over: usize,
    down: Down,
    /// Chunks until `down` has rung out.
    ringing: u32,
    warp: Warp,
    keys: Keys,
    touch: Touch,
    voices: Vec<Voice>,
    /// The filters of voices 0 to 3, 4 to 7 and 8 to 11.
    filters: [Filter; VOICES / 4],
    rng: Rng,
    clock: usize,
    taps: Taps,
    bus: [[f32; 64]; 2],
    timed: bool,
}

fn taps(slope: usize) -> Taps {
    match slope {
        0 => Taps { four: 1.0, ..Default::default() },
        1 => Taps { low: 1.0, ..Default::default() },
        2 => Taps { band: 1.0, ..Default::default() },
        _ => Taps { high: 1.0, ..Default::default() },
    }
}
/// Voices per note and whether only one note sounds.
pub fn arrangement(choice: usize) -> (usize, bool) {
    [(1, false), (2, false), (4, false), (1, true), (4, true), (12, true)][choice.min(5)]
}

impl Vesper {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            over: 2,
            down: Down::new(2),
            ringing: 0,
            warp: Warp::new(96_000.0),
            keys: Keys::new(),
            touch: Touch::default(),
            voices: (0..VOICES).map(Voice::new).collect(),
            filters: Default::default(),
            rng: Rng::new(0x7665_7370_6572),
            clock: 0,
            taps: taps(0),
            bus: [[0.0; 64]; 2],
            timed: false,
        }
    }
    fn act(&mut self, a: Act) {
        let n = self.keys.stack();
        match a {
            Act::Start { group, key, vel } => {
                for (k, v) in self.voices.iter_mut().enumerate().skip(group * n).take(n) {
                    if v.env[1].is_idle() {
                        // Free-running oscillators would be anywhere by now.
                        for o in &mut v.osc {
                            o.start(self.rng.uniform());
                        }
                        self.filters[k / 4].clear(k % 4);
                        v.fresh = true;
                    }
                    v.vel = vel;
                    v.goal = key as f32;
                    if v.pitch < 0.0 {
                        v.pitch = v.goal;
                    }
                    v.env.iter_mut().for_each(Env::trigger);
                    v.finger.start(&self.touch, key);
                }
            }
            Act::Move { group, key } => {
                for v in &mut self.voices[group * n..(group + 1) * n] {
                    v.goal = key as f32;
                }
            }
            Act::Release { group } => {
                for v in &mut self.voices[group * n..(group + 1) * n] {
                    v.env.iter_mut().for_each(Env::release);
                }
            }
        }
    }
    fn notes(&mut self, c: &Ctx) {
        for n in c.notes {
            self.touch.note(n);
            match *n {
                Note::On { key, vel, .. } => {
                    let a = self.keys.on(key, vel);
                    self.act(a);
                }
                Note::Off { key, .. } => {
                    if let Some(a) = self.keys.off(key) {
                        self.act(a);
                    }
                }
                Note::Cc { cc: 64, v, .. } => {
                    let (n, voices) = (self.keys.stack(), &mut self.voices);
                    self.keys.pedal(v >= 0.5, |g| voices[g * n..(g + 1) * n].iter_mut().for_each(|v| v.env.iter_mut().for_each(Env::release)));
                }
                Note::AllOff => {
                    let (n, voices) = (self.keys.stack(), &mut self.voices);
                    self.keys.all_off(|g| voices[g * n..(g + 1) * n].iter_mut().for_each(|v| v.env.iter_mut().for_each(Env::release)));
                }
                _ => {}
            }
        }
    }
}

impl Processor for Vesper {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.over = if sr > 80_000.0 { 1 } else { 2 };
        let fast = sr * self.over as f32;
        self.warp = Warp::new(fast);
        self.down = Down::new(self.over);
        self.reset();
    }
    fn reset(&mut self) {
        self.keys = Keys::new();
        self.touch.reset();
        self.rng = Rng::new(0x7665_7370_6572);
        self.clock = 0;
        self.timed = false;
        self.down.reset();
        self.ringing = 0;
        self.filters = Default::default();
        for (k, v) in self.voices.iter_mut().enumerate() {
            *v = Voice::new(k);
            for (w, hz) in v.wander.iter_mut().zip([0.35, 0.35, 0.2]) {
                w.prepare(self.sr / WANDER as f32, hz);
            }
        }
    }
    fn latency(&self) -> usize {
        self.down.latency()
    }
    fn tail(&self) -> f32 {
        10.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (sr, n, over) = (self.sr, c.n, self.over);
        let (stack, solo) = arrangement(c.choice(VOICING));
        if self.keys.arrange(stack, solo) {
            self.voices.iter_mut().for_each(|v| v.env.iter_mut().for_each(Env::release));
        }
        self.notes(c);

        self.clock += n;
        while self.clock >= WANDER {
            self.clock -= WANDER;
            for v in &mut self.voices {
                for (w, d) in v.wander.iter_mut().zip(&mut v.drifted) {
                    *d = w.tick();
                }
            }
        }
        let drift = c.get(DRIFT);
        if !self.timed || c.any_changed(&[ATTACK, RELEASE, DRIFT, F_ATTACK, F_DECAY, F_SUSTAIN, DECAY, SUSTAIN]) {
            self.timed = true;
            for v in &mut self.voices {
                let k = 1.0 + TIME * drift * v.nature.time;
                let release = c.get(RELEASE) * k;
                v.times = [
                    Times::new(c.get(F_ATTACK) * k, c.get(F_DECAY) * k, c.get(F_SUSTAIN), release, sr),
                    Times::new(c.get(ATTACK) * k, c.get(DECAY) * k, c.get(SUSTAIN), release, sr),
                ];
            }
        }
        // Filter type fades over a few milliseconds.
        let want = taps(c.choice(SLOPE));
        let k = 1.0 - (-(n as f32) / (0.004 * sr)).exp();
        let t = &mut self.taps;
        for (a, b) in [(&mut t.four, want.four), (&mut t.low, want.low), (&mut t.band, want.band), (&mut t.high, want.high)] {
            *a += (b - *a) * k;
            if (b - *a).abs() < 1e-3 {
                *a = b;
            }
        }
        let taps = self.taps;

        let to = |i: usize, k: usize, v: f32| if c.choice(i) == k { v } else { 0.0 };
        let detune = c.get(DETUNE);
        let width = c.get(WIDTH);
        let mix = c.get(MIX);
        // `edge` blends a pulse into waves that have none; upside down for the saw, whose step it would
        // cancel otherwise.
        let shape = |i: usize, gain: f32, sub: f32, edge: f32| {
            let (saw, pulse, tri) = [(1.0 - 0.65 * edge, -0.55 * edge, 0.0), (0.0, 0.9, 0.0), (0.7, 0.63, 0.0), (0.0, 0.63 * edge, 1.3 - 0.15 * edge)][c.choice(i).min(3)];
            Waves { saw: saw * gain, pulse: pulse * gain, tri: tri * gain, sub }
        };
        let blend = |mix: f32, edge: f32| [shape(WAVE_1, (1.0 - mix).sqrt(), c.get(SUB) * 0.8, edge), shape(WAVE_2, mix.sqrt(), 0.0, edge)];
        let waves = blend(mix, 0.0);
        // How much a change of pulse width would go unheard.
        let edgeless = (1.0 - 2.5 * (waves[0].pulse + waves[1].pulse)).max(0.0);
        let (noise, sync) = (c.get(NOISE).powi(2) * 0.6, c.on(SYNC));
        let sweep = c.get(SWEEP) * 36.0 / 12.0;
        let env_oct = c.get(ENV) * 7.0;
        let push = 10f32.powf(c.get(DRIVE) / 20.0);
        let feed = FEED * push;
        // Undo the loudness that drive adds, not its tone. Fitted to the level of a held C2.
        let amp_push = 0.9 * push.powf(0.6);
        let grown = push.powf(1.6);
        let slow = 6.0 * std::f32::consts::TAU / (sr * over as f32);
        let level = 0.31 * 10f32.powf(c.get(LEVEL) / 20.0) * (1.0 + 0.125 * grown) / (0.45 * grown) / (stack as f32).sqrt();
        let follow = c.get(KEY);
        let base = c.get(CUTOFF).log2();
        let glide = c.get(GLIDE);
        let dt = n as f32 / sr;
        let up = 1.0 / (sr * over as f32);
        // Four voices at a time: what each sends into its filter, then the filters together.
        let mut feeds = [[0.0f32; 4]; 64];
        let mut moves = [Moves::default(); 32];
        let mut waiting = false;
        let (mut busy, mut cents) = (0u32, [f32::MAX, f32::MIN]);

        for (k, v) in self.voices.iter_mut().enumerate() {
            let lane = k % 4;
            if v.env[1].is_idle() {
                c.viz.set(k * 4, 0.0);
            } else {
                busy += 1;
                waiting = true;
                let nat = v.nature;
                let group = k / stack;
                v.finger.follow(&self.touch, self.keys.key(group), self.keys.is_held(group), n, sr);
                let (press, slide) = (v.finger.pressure * c.get(PRESS), v.finger.slide * c.get(SLIDE));

                // Portamento: every voice slides from the note it played last, each at its own pace.
                if glide < 1.0 {
                    v.pitch = v.goal;
                } else {
                    let tau = glide * 0.001 / 3.0 * (1.0 + 0.5 * drift * nat.glide);
                    v.pitch += (v.goal - v.pitch) * (1.0 - (-dt / tau).exp());
                }
                let lazy = 1.0 + 0.25 * drift * nat.rate;
                v.vib = (v.vib + 5.3 * lazy * dt).fract();
                v.sway = (v.sway + 0.43 * (1.0 + 0.5 * nat.rate) * dt).fract();
                let vib = 55.0 * (to(PRESS_TO, 1, press).abs() + to(SLIDE_TO, 3, slide).abs() + 0.8 * self.touch.wheel);
                let vib = if vib > 0.0 { vib * sin_turns(v.vib) } else { 0.0 };
                let spread = (detune + 45.0 * to(PRESS_TO, 3, press)).max(0.0);
                let off = |i: usize| spread * (fan(k, stack) + i as f32 - 0.5) + drift * (TUNE_CT * nat.tune[i] + 4.0 * v.drifted[i]);
                let ct = [off(0), off(1)];
                let note = v.pitch + c.get(TUNE) + v.finger.bend + vib * 0.01;
                let hz = |semi: f32| 440.0 * 2f32.powf((semi - 69.0) / 12.0);

                let soft_vel = 1.0 - c.get(VEL) * (1.0 - v.vel);
                let p = v.finger.pressure;
                let depth = to(PRESS_TO, 2, c.get(PRESS).abs());
                let swell = 1.0 - 0.98 * depth + depth * p * (0.35 + 0.65 * p) * 1.4;
                let pw = c.get(PW) + 0.32 * c.get(PWM) * (2.0 * (2.0 * v.sway - 1.0).abs() - 1.0) + 0.04 * drift * nat.pulse + 0.4 * to(SLIDE_TO, 1, slide);
                // A finger must not act on something that is not there: it brings in the pulse whose width
                // it moves, or the oscillator it modulates or detunes.
                let edge = edgeless * (3.0 * to(SLIDE_TO, 1, slide).abs()).min(1.0);
                let apart = if stack == 1 { 0.8 * to(PRESS_TO, 3, press).clamp(0.0, 0.5) } else { 0.0 };
                let second = mix.clamp(apart, 1.0 - apart).max(0.6 * (2.0 * to(SLIDE_TO, 2, slide)).clamp(0.0, 1.0));
                let waves = if edge > 0.0 || second != mix { blend(second, edge) } else { waves };
                let pan = seat(k) * width;
                let turn = |x: f32| sin_turns((1.0 + x) * 0.125) * std::f32::consts::SQRT_2;
                let aim = Aim {
                    waves,
                    inc: [ct[0] * 0.01, ct[1] * 0.01 + c.get(PITCH_2)].map(|d| (hz(note + d) * up).min(0.45) as f64),
                    cut: base
                        + follow * (note - 60.0) / 12.0
                        + drift * (CUTOFF_OCT * nat.cutoff + 0.08 * v.drifted[2])
                        + 3.6 * to(PRESS_TO, 0, press)
                        + 2.0 * depth * (p - 0.4),
                    res: (c.get(RES) + 0.75 * to(SLIDE_TO, 0, slide)).clamp(0.0, 1.0),
                    pw: pw.clamp(0.04, 0.96),
                    amp: level * (soft_vel * (1.0 + 0.12 * drift * nat.level)) * swell * (1.0 + 0.35 * to(PRESS_TO, 0, press).max(0.0)),
                    pan: [turn(-pan), turn(pan)],
                    sweep,
                    cross: (c.get(CROSS) + to(SLIDE_TO, 2, slide)).clamp(0.0, 1.0).powi(2) * 3.0,
                };
                if v.fresh {
                    v.fresh = false;
                    v.now = aim;
                    // Fill the oscillators' 16-sample delay, so that the note starts now and clean.
                    let pw = aim.pw as f64;
                    for _ in 0..17 {
                        v.osc[0].tick(aim.inc[0], pw, &aim.waves[0], None);
                        v.osc[1].tick(aim.inc[1], pw, &aim.waves[1], None);
                    }
                }
                let m = n as f32;
                let now = &mut v.now;
                let dw = [now.waves[0].step(&aim.waves[0], m), now.waves[1].step(&aim.waves[1], m)];
                let di = [(aim.inc[0] - now.inc[0]) / n as f64, (aim.inc[1] - now.inc[1]) / n as f64];
                let d = |a: f32, b: f32| (b - a) / m;
                let (dc, dr, dp, da) = (d(now.cut, aim.cut), d(now.res, aim.res), d(now.pw, aim.pw), d(now.amp, aim.amp));
                let (dl, drr) = (d(now.pan[0], aim.pan[0]), d(now.pan[1], aim.pan[1]));
                let (dsweep, dcross) = (d(now.sweep, aim.sweep), d(now.cross, aim.cross));
                // Velocity reaches further into the filter than into the level.
                let amount = env_oct * (1.0 - 1.35 * c.get(VEL) * (1.0 - v.vel)).max(0.0);
                let mut env = [0.0; 2];
                // Oscillators that nobody hears need not be computed.
                let silent = [0, 1].map(|i| now.waves[i].is_silent() && aim.waves[i].is_silent());
                let deaf = [silent[0] && !sync && now.cross == 0.0 && aim.cross == 0.0, silent[1]];
                for i in 0..n {
                    env = [v.env[0].tick(&v.times[0]), v.env[1].tick(&v.times[1])];
                    now.waves[0].add(&dw[0]);
                    now.waves[1].add(&dw[1]);
                    now.inc[0] += di[0];
                    now.inc[1] += di[1];
                    now.cut += dc;
                    now.res += dr;
                    now.pw += dp;
                    now.amp += da;
                    now.pan[0] += dl;
                    now.pan[1] += drr;
                    now.sweep += dsweep;
                    now.cross += dcross;
                    let m = &mut moves[i];
                    m.g[lane] = self.warp.at(now.cut + amount * env[0]);
                    m.res[lane] = now.res;
                    let a = now.amp * env[1];
                    (m.left[lane], m.right[lane]) = (a * now.pan[0], a * now.pan[1]);
                    let second = if now.sweep != 0.0 { now.inc[1] * (now.sweep * env[0]).exp2() as f64 } else { now.inc[1] };
                    let pw = now.pw as f64;
                    for x in &mut feeds[i * over..(i + 1) * over] {
                        let (a, wrap) = if deaf[0] { (0.0, None) } else { v.osc[0].tick(now.inc[0], pw, &now.waves[0], None) };
                        let b = if deaf[1] {
                            0.0
                        } else {
                            let inc = if now.cross > 0.0 { second * (1.0 + now.cross * v.osc[0].mellow()).max(0.0) as f64 } else { second };
                            v.osc[1].tick(inc.min(0.45), pw, &now.waves[1], if sync { wrap } else { None }).0
                        };
                        let hiss = if noise > 0.0 { noise * self.rng.bipolar() } else { 0.0 };
                        x[lane] = (a + b + hiss) * feed;
                    }
                }
                for (o, k) in v.osc.iter_mut().zip(0..).filter(|(_, k)| deaf[*k]) {
                    o.skip(aim.inc[k], n * over);
                }
                c.viz.set(k * 4, env[1] * (soft_vel * swell).clamp(0.0, 1.0));
                c.viz.set(k * 4 + 1, ct[0] + vib);
                c.viz.set(k * 4 + 2, ct[1] + vib);
                c.viz.set(k * 4 + 3, now.cut + amount * env[0]);
                for x in ct {
                    cents = [cents[0].min(x), cents[1].max(x)];
                }
                // Land exactly, so that what has faded out is silent and not nearly so.
                v.now = aim;
            }
            if lane == 3 && std::mem::take(&mut waiting) {
                let filter = &mut self.filters[k / 4];
                let [bl, br] = &mut self.bus;
                for (i, m) in moves[..n].iter().enumerate() {
                    let tune = Tune::new(m.g, m.res);
                    for j in i * over..(i + 1) * over {
                        let y = filter.tick(feeds[j], &tune, &taps);
                        let y = filter.amplify(y, amp_push, slow);
                        bl[j] += (0..4).map(|k| y[k] * m.left[k]).sum::<f32>();
                        br[j] += (0..4).map(|k| y[k] * m.right[k]).sum::<f32>();
                    }
                }
                // Clean for the next four, some of which may be silent.
                (feeds, moves) = ([[0.0; 4]; 64], [Moves::default(); 32]);
            }
        }
        for g in 0..self.keys.groups() {
            if self.voices[g * stack..(g + 1) * stack].iter().all(|v| v.env[1].is_idle()) {
                self.keys.finished(g);
            }
        }
        if busy > 0 {
            self.ringing = 100;
        }
        if self.ringing > 0 {
            self.ringing -= 1;
            self.down.run(&mut self.bus, l, r);
        } else {
            l.fill(0.0);
            r.fill(0.0);
        }
        c.viz.set(48, busy as f32);
        c.viz.set(49, if busy > 0 { cents[1] - cents[0] } else { 0.0 });
    }
}
