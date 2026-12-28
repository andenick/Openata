use super::*;
use ct_core::{CHUNK, Ctx, Processor};
use std::f32::consts::{PI, TAU};

#[derive(Default)]
struct Line<const C: usize> {
    data: Vec<[f32; C]>,
    at: usize,
    valid: usize,
}
impl<const C: usize> Line<C> {
    fn prepare(&mut self, samples: usize) {
        self.data.resize(samples + 2, [0.; C]);
        self.clear();
    }
    // Forget the buffer in constant time. A tap only sees samples since clear.
    fn clear(&mut self) {
        self.at = 0;
        self.valid = 0;
    }
    fn read(&self, ch: usize, lag: usize) -> f32 {
        if lag > self.valid {
            return 0.;
        }
        let i = if self.at >= lag {
            self.at - lag
        } else {
            self.data.len() + self.at - lag
        };
        self.data[i][ch]
    }
    fn tap(&self, ch: usize, lag: f32) -> f32 {
        let n = lag.floor().max(1.) as usize;
        let a = self.read(ch, n);
        a + (self.read(ch, n + 1) - a) * lag.fract()
    }
    fn put(&mut self, x: [f32; C]) {
        self.data[self.at] = x;
        self.at += 1;
        if self.at == self.data.len() {
            self.at = 0;
        }
        self.valid = (self.valid + 1).min(self.data.len());
    }
}

#[derive(Default)]
struct Memory {
    low: [f32; 2],
    band: [f32; 2],
    damp: [f32; 4],
    phase: f32,
    envelope: f32,
    held: [f32; 2],
    hold: usize,
    echo: f32,
    next: f32,
    fade: f32,
    peak: f32,
}
#[derive(Default)]
struct Slot {
    m: Memory,
    delay: Line<2>,
    room: Line<4>,
}
fn period(c: &Ctx, x: f32) -> f32 {
    BEATS
        .get(division(x))
        .copied()
        .unwrap_or(c.transport.beats_per_bar.max(0.125) as f32)
}
pub fn cutoff(x: f32) -> f32 {
    70. * (225f32).powf(x)
}
pub fn rate(x: f32) -> f32 {
    0.06 * 64f32.powf(x)
}
pub fn bits(x: f32) -> i32 {
    16 - (x * 13.).round() as i32
}
pub fn hold(y: f32) -> usize {
    1 + (y * 31.).round() as usize
}

impl Slot {
    fn clear(&mut self) {
        self.m = Memory::default();
        self.delay.clear();
        self.room.clear();
    }
    fn run(&mut self, c: &Ctx, slot: usize, kind: usize, l: &mut [f32], r: &mut [f32]) {
        let (x, y) = (c.get(base(slot) + 2), c.get(base(slot) + 3));
        let sr = c.sr;
        let m = &mut self.m;
        let mut mix = c.ramp(slot);
        // Compute coefficients once per engine chunk, not inside the inner loop.
        let drive = if kind == 0 { (x * 4.).exp2() } else { 1. };
        let scale = drive.sqrt();
        let tone = if kind == 0 {
            1. - (-TAU * 600. * 30f32.powf(y) / sr).exp()
        } else {
            0.
        };
        let g = if kind == 1 {
            (PI * (cutoff(x) / sr).min(0.44)).tan()
        } else {
            0.
        };
        let damping = 2. - 1.65 * y;
        let svf = 1. / (1. + g * (g + damping));
        let speed = if kind == 2 { rate(x) / sr } else { 0. };
        let pulse = if kind == 5 { period(c, x) as f64 } else { 1. };
        let threshold = if kind == 7 {
            10f32.powf((-6. - 36. * x) / 20.)
        } else {
            1.
        };
        let exponent = if kind == 7 { 1. - 1. / (1. + 11. * y) } else { 0. };
        let steps = if kind == 8 { (1 << bits(x)) as f32 } else { 1. };
        let lengths = if kind == 4 {
            [0.0297, 0.0371, 0.0411, 0.0473].map(|t| (t * sr).round().max(1.) as usize)
        } else {
            [0; 4]
        };
        if kind == 3 {
            let lag = (period(c, x) * 60. / (c.transport.bpm.max(1.) as f32)).min(4.) * sr;
            if m.echo == 0. {
                m.echo = lag;
            }
            if m.fade <= 0. && (lag - m.echo).abs() > 0.1 {
                m.next = lag;
                m.fade = 1.;
            }
        }
        for i in 0..c.n {
            let a = [l[i], r[i]];
            let mut w = a;
            match kind {
                0 => {
                    for ch in 0..2 {
                        let sat = (a[ch] * drive).tanh() / scale;
                        m.low[ch] += tone * (sat - m.low[ch]);
                        w[ch] = m.low[ch];
                    }
                }
                1 => {
                    // topology-preserving two-pole low pass
                    for ch in 0..2 {
                        let b = svf * (m.band[ch] + g * (a[ch] - m.low[ch]));
                        w[ch] = m.low[ch] + g * b;
                        m.band[ch] = 2. * b - m.band[ch];
                        m.low[ch] = 2. * w[ch] - m.low[ch];
                    }
                }
                2 => {
                    for ch in 0..2 {
                        let wobble = (TAU * (m.phase + 0.25 * ch as f32)).sin();
                        w[ch] = self.delay.tap(ch, (0.014 + 0.009 * y * wobble) * sr);
                    }
                    self.delay.put(a);
                    m.phase = (m.phase + speed).fract();
                }
                3 => {
                    // crossfade stationary taps over 15 ms on clock or division changes
                    for ch in 0..2 {
                        w[ch] = self.delay.tap(ch, m.echo);
                        if m.fade > 0. {
                            w[ch] += (self.delay.tap(ch, m.next) - w[ch]) * (1. - m.fade);
                        }
                    }
                    self.delay.put([a[0] + 0.70 * y * w[1], a[1] + 0.70 * y * w[0]]);
                    if m.fade > 0. {
                        m.fade = (m.fade - 1. / (0.015 * sr)).max(0.);
                        if m.fade == 0. {
                            m.echo = m.next;
                        }
                    }
                }
                4 => {
                    // four unequal delays coupled through an orthogonal reflection
                    let mut sum = 0.;
                    for (ch, t) in lengths.iter().enumerate() {
                        m.damp[ch] += (self.room.read(ch, *t) - m.damp[ch]) * (1. - 0.92 * y);
                        sum += m.damp[ch];
                    }
                    let feed = std::array::from_fn(|j| 0.4 * a[j % 2] + (m.damp[j] - 0.5 * sum) * (0.32 + 0.6 * x));
                    self.room.put(feed);
                    w = [m.damp[0] + m.damp[2], m.damp[1] + m.damp[3]];
                }
                5 => {
                    let phase = (c.beat_at(i) / pulse).rem_euclid(1.) as f32;
                    // Ease clock jumps and division changes over about 1.25 ms.
                    m.envelope += (0.5 * y * (1. - (TAU * phase).cos()) - m.envelope) * (800. / sr).min(1.);
                    let gain = 1. - m.envelope;
                    w = [a[0] * gain, a[1] * gain];
                }
                6 => {
                    let mid = 0.5 * (a[0] + a[1]);
                    let side = (a[0] - a[1]) * x;
                    w = [(mid + side) * (2. - 2. * y).min(1.), (mid - side) * (2. * y).min(1.)];
                }
                7 => {
                    let peak = a[0].abs().max(a[1].abs());
                    m.envelope += (peak - m.envelope) * (if peak > m.envelope { 250. } else { 10. }) / sr;
                    let gain = if m.envelope <= threshold { 1. } else { (threshold / m.envelope).powf(exponent) };
                    w = [a[0] * gain, a[1] * gain];
                }
                8 => {
                    if m.hold == 0 {
                        m.held = a.map(|v| (v * steps).round() / steps);
                        m.hold = hold(y);
                    }
                    w = m.held;
                    m.hold -= 1;
                }
                _ => {}
            }
            let wet = mix.tick();
            l[i] = a[0] + (w[0] - a[0]) * wet;
            r[i] = a[1] + (w[1] - a[1]) * wet;
            m.peak = (m.peak * (1. - 12. / sr)).max(l[i].abs()).max(r[i].abs());
        }
        c.viz.set(slot, m.peak);
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Routing {
    order: [usize; N],
    effect: [Option<usize>; N],
}
#[derive(Default)]
struct Stack {
    slots: [Slot; N],
    route: Option<Routing>,
    blend: f32,
}
pub fn new() -> Box<dyn Processor> {
    Box::<Stack>::default()
}
impl Processor for Stack {
    fn prepare(&mut self, sr: f32) {
        for s in &mut self.slots {
            s.delay.prepare((sr * 4.).ceil() as usize);
            s.room.prepare((sr * 0.05).ceil() as usize);
        }
        self.reset();
    }
    fn reset(&mut self) {
        for s in &mut self.slots {
            s.clear();
        }
        self.route = None;
        self.blend = 1.;
    }
    fn tail(&self) -> f32 {
        // The host asks at activation, before a route is known. Reserve a
        // conservative render tail for six long feedback delays in series.
        // During playback Engine::rest counts *consecutive silent* seconds.
        // Each active echo can hide another four seconds before the next
        // audible sample. Any audible output restarts the silence counter.
        match self.route {
            None => 240.,
            Some(route) => 1. + 4. * route.effect.iter().filter(|&&e| e == Some(3)).count() as f32,
        }
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let desired = Routing {
            order: decode(c.choice(ORDER)),
            effect: std::array::from_fn(|s| c.on(base(s) + 1).then(|| c.choice(base(s)))),
        };
        // Take a short detour through dry on topology changes. Commit only at
        // zero wet gain. A move preserves each letter’s memory and repeats.
        let mut route = self.route.unwrap_or(desired);
        if self.blend == 0. {
            for s in 0..N {
                if route.effect[s] != desired.effect[s] {
                    self.slots[s].clear();
                }
            }
            route = desired;
        }
        self.route = Some(route);
        let step = if route == desired { 1. } else { -1. } / (0.005 * c.sr);
        let mut dry = [[0.; CHUNK]; 2];
        dry[0][..c.n].copy_from_slice(l);
        dry[1][..c.n].copy_from_slice(r);
        for s in route.order {
            if let Some(kind) = route.effect[s] {
                self.slots[s].run(c, s, kind, l, r);
            } else {
                c.viz.set(s, 0.);
            }
        }
        let mut mix = c.ramp(MIX);
        let mut output = c.ramp_db(OUTPUT);
        for i in 0..c.n {
            self.blend = (self.blend + step).clamp(0., 1.);
            let wet = mix.tick() * self.blend;
            let gain = output.tick();
            let render = |input: f32, fx: f32| {
                let y = (input + (fx - input) * wet) * gain;
                // Round excess peaks without clipping a hot dry channel or
                // introducing a discontinuity as the wet mix reaches zero.
                let knee = (input * gain).abs().max(1.);
                if y.abs() > knee {
                    y.signum() * (knee + 0.2 * ((y.abs() - knee) * 5.).tanh())
                } else {
                    y
                }
            };
            l[i] = render(dry[0][i], l[i]);
            r[i] = render(dry[1][i], r[i]);
        }
    }
}
