//! Built-in automation. Every plugin has the same set of movers (LFOs, a step row, followers,
//! a recorded loop, the player's touch, the camera) and sixteen routes that let them turn knobs.
//!
//! A route adds `mover × depth` to the knob's position on its 0..1 travel, so 100 % depth from a
//! mover that goes 0..1 sweeps the whole knob. The knob itself, and what the host automates, stay
//! where they are.

use crate::camera::{Bus, CHANNELS};
use crate::{Note, ParamSpec, Transport};
use serde_json::{Value, json};
use std::sync::Arc;

pub const ROUTES: usize = 16;
pub const STEPS: usize = 16;
/// Points in a recorded loop.
pub const LOOP: usize = 128;
pub const LFOS: usize = 3;
pub const SHAPES: &[&str] = &["Sine", "Triangle", "Saw up", "Saw down", "Square", "Random", "Drift"];
/// Lengths of one cycle in quarter notes.
pub const LENGTHS: &[(&str, f64)] = &[
    ("8 bars", 32.0), ("4 bars", 16.0), ("2 bars", 8.0), ("1 bar", 4.0), ("1/2 dotted", 3.0), ("1/2", 2.0),
    ("1/2 triplet", 4.0 / 3.0), ("1/4 dotted", 1.5), ("1/4", 1.0), ("1/4 triplet", 2.0 / 3.0), ("1/8 dotted", 0.75),
    ("1/8", 0.5), ("1/8 triplet", 1.0 / 3.0), ("1/16", 0.25), ("1/16 triplet", 1.0 / 6.0), ("1/32", 0.125),
];

pub fn cycle_beats(index: u8, beats_per_bar: f64) -> f64 {
    let beats = LENGTHS[(index as usize).min(LENGTHS.len() - 1)].1;
    if index < 4 { beats * 0.25 * beats_per_bar } else { beats }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    None,
    Lfo(u8),
    Steps,
    /// Loudness of the input, or of the sidechain when one is connected.
    Follow,
    /// Attack and decay started by each note.
    Envelope,
    Velocity,
    Pressure,
    Slide,
    Key,
    Wheel,
    Loop,
    Camera(u8),
}
impl Source {
    /// Every source, in the order menus show them.
    pub fn all() -> impl Iterator<Item = Source> {
        use Source::*;
        [Lfo(0), Lfo(1), Lfo(2), Steps, Loop, Follow, Envelope, Velocity, Pressure, Slide, Key, Wheel]
            .into_iter()
            .chain((0..CHANNELS.len() as u8).map(Camera))
    }
    pub fn id(self) -> String {
        match self {
            Self::None => "none".into(),
            Self::Lfo(k) => format!("lfo{}", k + 1),
            Self::Steps => "steps".into(),
            Self::Follow => "follow".into(),
            Self::Envelope => "envelope".into(),
            Self::Velocity => "velocity".into(),
            Self::Pressure => "pressure".into(),
            Self::Slide => "slide".into(),
            Self::Key => "key".into(),
            Self::Wheel => "wheel".into(),
            Self::Loop => "loop".into(),
            Self::Camera(k) => format!("camera_{}", CHANNELS[k as usize].0),
        }
    }
    pub fn name(self) -> String {
        match self {
            Self::None => "Nothing".into(),
            Self::Lfo(k) => format!("LFO {}", k + 1),
            Self::Follow => "Loudness".into(),
            Self::Loop => "Recorded move".into(),
            Self::Key => "Key position".into(),
            Self::Wheel => "Mod wheel".into(),
            Self::Camera(k) => CHANNELS[k as usize].1.into(),
            _ => {
                let s = self.id();
                s[..1].to_uppercase() + &s[1..]
            }
        }
    }
    pub fn parse(id: &str) -> Option<Self> {
        Self::all().find(|s| s.id() == id)
    }
    /// Goes below zero as well as above.
    pub fn is_bipolar(self) -> bool {
        matches!(self, Self::Lfo(_) | Self::Steps | Self::Loop)
    }
    /// Needs a keyboard.
    pub fn is_played(self) -> bool {
        matches!(self, Self::Envelope | Self::Velocity | Self::Pressure | Self::Slide | Self::Key | Self::Wheel)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lfo {
    /// Index into [`SHAPES`].
    pub shape: u8,
    /// Locked to the song position, or free in Hz.
    pub sync: bool,
    /// Index into [`LENGTHS`].
    pub length: u8,
    pub hz: f32,
    /// Start point, 0..1 of a cycle.
    pub phase: f32,
    /// Start again at every note.
    pub retrigger: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Route {
    pub source: Source,
    /// Parameter index.
    pub param: u16,
    /// -1..1.
    pub depth: f32,
}
const NO_ROUTE: Route = Route { source: Source::None, param: 0, depth: 0.0 };

/// Complete settings. Plain data of fixed size, so handing it to the audio thread never allocates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Movement {
    pub lfo: [Lfo; LFOS],
    /// -1..1.
    pub steps: [f32; STEPS],
    pub step_count: u8,
    /// Length of one step, index into [`LENGTHS`].
    pub step_length: u8,
    /// 0 jumps, 1 glides all the way.
    pub step_glide: f32,
    pub env_attack: f32,
    pub env_decay: f32,
    pub follow_attack: f32,
    pub follow_release: f32,
    /// A recorded knob movement, as distance from where the knob rested.
    pub looped: [f32; LOOP],
    /// In quarter notes; 0 when nothing is recorded.
    pub loop_beats: f32,
    /// Bar loops stretch with the meter. Legacy recordings retain fixed beat lengths.
    pub loop_bars: u8,
    /// Keep the last value when the hand leaves the picture, instead of returning to rest.
    pub camera_hold: bool,
    pub routes: [Route; ROUTES],
}
impl Default for Movement {
    fn default() -> Self {
        let l = |length, hz| Lfo { shape: 0, sync: true, length, hz, phase: 0.0, retrigger: false };
        let mut steps = [0.0; STEPS];
        for (k, s) in steps.iter_mut().enumerate() {
            *s = [1.0, -0.3, 0.4, -0.3][k % 4];
        }
        Self {
            lfo: [l(3, 0.5), l(8, 2.0), l(1, 0.1)],
            steps,
            step_count: 16,
            step_length: 13,
            step_glide: 0.1,
            env_attack: 5.0,
            env_decay: 400.0,
            follow_attack: 10.0,
            follow_release: 150.0,
            looped: [0.0; LOOP],
            loop_beats: 0.0,
            loop_bars: 0,
            camera_hold: false,
            routes: [NO_ROUTE; ROUTES],
        }
    }
}

impl Movement {
    pub fn loop_length(&self, bar: f64) -> f64 {
        if self.loop_bars == 0 { self.loop_beats as f64 } else { self.loop_bars as f64 * bar }
    }
    pub fn routes(&self) -> impl Iterator<Item = &Route> {
        self.routes.iter().filter(|r| r.source != Source::None && r.depth != 0.0)
    }
    pub fn is_idle(&self) -> bool {
        self.routes().next().is_none()
    }
    pub fn depth(&self, source: Source, param: usize) -> f32 {
        self.routes.iter().find(|r| r.source == source && r.param as usize == param).map_or(0.0, |r| r.depth)
    }
    /// Add, change or (with depth 0) remove a route. False when all sixteen are taken.
    pub fn connect(&mut self, source: Source, param: usize, depth: f32) -> bool {
        let at = self.routes.iter().position(|r| r.source == source && r.param as usize == param);
        let free = || self.routes.iter().position(|r| r.source == Source::None);
        match (at, depth) {
            (Some(k), 0.0) => self.routes[k] = NO_ROUTE,
            (None, 0.0) => {}
            _ => match at.or_else(free) {
                Some(k) => self.routes[k] = Route { source, param: param as u16, depth: depth.clamp(-1.0, 1.0) },
                None => return false,
            },
        }
        true
    }
    pub fn uses(&self, f: impl Fn(Source) -> bool) -> bool {
        self.routes().any(|r| f(r.source))
    }
    /// The camera's values, if a route needs them. The first use in a process opens a file.
    pub(crate) fn bus(&self) -> Option<Arc<Bus>> {
        self.uses(|s| matches!(s, Source::Camera(_))).then(crate::camera::shared).flatten()
    }

    /// Only what differs from the defaults, by name, for sessions, presets and agents.
    pub fn save(&self, specs: &[ParamSpec]) -> Value {
        let d = Self::default();
        let mut o = serde_json::Map::new();
        for (k, (a, b)) in self.lfo.iter().zip(&d.lfo).enumerate() {
            if a != b {
                o.insert(format!("lfo{}", k + 1), json!({
                    "shape": SHAPES[a.shape as usize], "sync": a.sync, "length": LENGTHS[a.length as usize].0,
                    "hz": a.hz, "phase": a.phase, "retrigger": a.retrigger }));
            }
        }
        if (self.steps, self.step_count, self.step_length, self.step_glide) != (d.steps, d.step_count, d.step_length, d.step_glide) {
            o.insert("steps".into(), json!({ "values": self.steps[..self.step_count as usize].to_vec(),
                "length": LENGTHS[self.step_length as usize].0, "glide": self.step_glide }));
        }
        if (self.env_attack, self.env_decay) != (d.env_attack, d.env_decay) {
            o.insert("envelope".into(), json!({ "attack": self.env_attack, "decay": self.env_decay }));
        }
        if (self.follow_attack, self.follow_release) != (d.follow_attack, d.follow_release) {
            o.insert("follow".into(), json!({ "attack": self.follow_attack, "release": self.follow_release }));
        }
        if self.loop_beats > 0.0 {
            let mut span = json!({ "beats": self.loop_beats, "values": self.looped.to_vec() });
            if self.loop_bars > 0 { span["bars"] = self.loop_bars.into(); }
            o.insert("loop".into(), span);
        }
        if self.camera_hold {
            o.insert("camera_hold".into(), true.into());
        }
        let routes: Vec<Value> = self
            .routes()
            .filter_map(|r| Some(json!({ "from": r.source.id(), "to": specs.get(r.param as usize)?.id, "depth": r.depth })))
            .collect();
        if !routes.is_empty() {
            o.insert("routes".into(), routes.into());
        }
        Value::Object(o)
    }
    /// Reads what [`Self::save`] wrote or an agent composed. Says what is wrong instead of guessing.
    pub fn load(v: &Value, specs: &[ParamSpec]) -> Result<Self, String> {
        let mut m = Self::default();
        let o = match v {
            Value::Null => return Ok(m),
            Value::Object(o) => o,
            _ => return Err("movement must be an object".into()),
        };
        let num = |v: &Value, key: &str, lo: f32, hi: f32, was: f32| match v.get(key) {
            None => Ok(was),
            Some(x) => x.as_f64().map(|x| (x as f32).clamp(lo, hi)).ok_or(format!("'{key}' must be a number")),
        };
        let word = |v: &Value, key: &str, list: &mut dyn Iterator<Item = &'static str>, was: u8| match v.get(key) {
            None => Ok(was),
            Some(x) => {
                let all: Vec<_> = list.collect();
                let at = all.iter().position(|s| x.as_str().is_some_and(|x| x.eq_ignore_ascii_case(s)));
                at.map(|k| k as u8).ok_or(format!("'{key}' must be one of: {}", all.join(", ")))
            }
        };
        for (key, v) in o {
            match key.as_str() {
                "lfo1" | "lfo2" | "lfo3" => {
                    let l = &mut m.lfo[(key.as_bytes()[3] - b'1') as usize];
                    l.shape = word(v, "shape", &mut SHAPES.iter().copied(), l.shape)?;
                    l.length = word(v, "length", &mut LENGTHS.iter().map(|x| x.0), l.length)?;
                    l.hz = num(v, "hz", 0.01, 30.0, l.hz)?;
                    l.phase = num(v, "phase", 0.0, 1.0, l.phase)?;
                    // Naming a rate in Hz means a free LFO unless said otherwise.
                    let free = v.get("hz").is_some() && v.get("length").is_none();
                    l.sync = v.get("sync").and_then(Value::as_bool).unwrap_or(!free);
                    l.retrigger = v.get("retrigger").and_then(Value::as_bool).unwrap_or(false);
                }
                "steps" => {
                    if let Some(a) = v.get("values").and_then(Value::as_array) {
                        if a.is_empty() || a.len() > STEPS {
                            return Err(format!("'steps' takes 1 to {STEPS} values"));
                        }
                        m.step_count = a.len() as u8;
                        for (s, x) in m.steps.iter_mut().zip(a) {
                            *s = x.as_f64().ok_or("step values must be numbers")?.clamp(-1.0, 1.0) as f32;
                        }
                    }
                    m.step_length = word(v, "length", &mut LENGTHS.iter().map(|x| x.0), m.step_length)?;
                    m.step_glide = num(v, "glide", 0.0, 1.0, m.step_glide)?;
                }
                "envelope" => {
                    m.env_attack = num(v, "attack", 0.5, 10_000.0, m.env_attack)?;
                    m.env_decay = num(v, "decay", 5.0, 20_000.0, m.env_decay)?;
                }
                "follow" => {
                    m.follow_attack = num(v, "attack", 0.5, 2000.0, m.follow_attack)?;
                    m.follow_release = num(v, "release", 5.0, 10_000.0, m.follow_release)?;
                }
                "loop" => {
                    m.loop_beats = num(v, "beats", 0.0, 64.0, 0.0)?;
                    if let Some(bars) = v.get("bars") {
                        m.loop_bars = bars.as_u64().filter(|n| matches!(*n, 1 | 2 | 4 | 8)).ok_or("Invalid bar length")? as u8;
                    }
                    let a = v.get("values").and_then(Value::as_array).filter(|a| !a.is_empty()).ok_or("'loop' needs values")?;
                    for k in 0..LOOP {
                        // Any number of points is stretched over the loop.
                        let x = k as f32 / LOOP as f32 * a.len() as f32;
                        let at = |i: usize| a[i % a.len()].as_f64().unwrap_or(0.0) as f32;
                        m.looped[k] = (at(x as usize) + (at(x as usize + 1) - at(x as usize)) * x.fract()).clamp(-1.0, 1.0);
                    }
                }
                "camera_hold" => m.camera_hold = v.as_bool().ok_or("'camera_hold' must be true or false")?,
                "routes" => {
                    for r in v.as_array().ok_or("'routes' must be a list")? {
                        let from = r["from"].as_str().unwrap_or_default();
                        let to = r["to"].as_str().unwrap_or_default();
                        let source = Source::parse(from).ok_or_else(|| {
                            format!("no mover '{from}'; there are: {}", Source::all().map(|s| s.id()).collect::<Vec<_>>().join(", "))
                        })?;
                        let Some(param) = specs.iter().position(|s| s.id == to) else {
                            // A session from a newer version may name a knob this one lacks.
                            continue;
                        };
                        let depth = num(r, "depth", -1.0, 1.0, 0.25)?;
                        if !m.connect(source, param, depth) {
                            return Err(format!("at most {ROUTES} routes"));
                        }
                    }
                }
                _ => return Err(format!("unknown movement setting '{key}'")),
            }
        }
        Ok(m)
    }
}

/// Repeatable noise: the same cycle of the same LFO always gives the same value, so an export
/// matches what was heard.
fn noise(lfo: usize, cycle: i64) -> f32 {
    let mut x = (cycle as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((lfo as u64 + 1) << 40);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((x ^ (x >> 31)) >> 40) as f32 / (1u64 << 23) as f32 - 1.0
}
/// Value of a shape at `cycles`, whose whole part numbers the cycle.
pub fn shape(kind: u8, lfo: usize, cycles: f64) -> f32 {
    let (c, t) = (cycles.floor() as i64, cycles.rem_euclid(1.0) as f32);
    match kind {
        0 => (std::f32::consts::TAU * t).sin(),
        1 => 1.0 - 4.0 * ((t + 0.25).fract() - 0.5).abs(),
        2 => 2.0 * t - 1.0,
        3 => 1.0 - 2.0 * t,
        4 => if t < 0.5 { 1.0 } else { -1.0 },
        5 => noise(lfo, c),
        _ => {
            let (a, b) = (noise(lfo, c), noise(lfo, c + 1));
            a + (b - a) * t * t * (3.0 - 2.0 * t)
        }
    }
}

/// Runs the movers on the audio thread.
pub(crate) struct Movers {
    pub set: Movement,
    pub offsets: Vec<f32>,
    /// Latest value of each source, for the window.
    free: [f64; LFOS],
    origin: [f64; LFOS],
    follow: f32,
    env: f32,
    rising: bool,
    velocity: f32,
    key: f32,
    wheel: f32,
    key_pressure: [f32; 128],
    ch_pressure: [f32; 16],
    pressure: f32,
    slide: f32,
    held: u32,
    glided: [f32; 3],
    bus: Option<Arc<Bus>>,
    camera: [f32; CHANNELS.len()],
    camera_live: bool,
    camera_check: f32,
}
impl Movers {
    pub fn new(params: usize) -> Self {
        Self {
            set: Movement::default(),
            offsets: vec![0.0; params],
            free: [0.0; LFOS],
            origin: [0.0; LFOS],
            follow: 0.0,
            env: 0.0,
            rising: false,
            velocity: 0.0,
            key: 0.0,
            wheel: 0.0,
            key_pressure: [0.0; 128],
            ch_pressure: [0.0; 16],
            pressure: 0.0,
            slide: 0.0,
            held: 0,
            glided: [0.0; 3],
            bus: None,
            camera: [0.0; CHANNELS.len()],
            camera_live: false,
            camera_check: 0.0,
        }
    }
    pub fn set_bus(&mut self, b: Arc<Bus>) -> Option<Arc<Bus>> {
        self.bus.replace(b)
    }
    pub fn has_bus(&self) -> bool {
        self.bus.is_some()
    }
    pub fn reset(&mut self) {
        let keep = (self.set, std::mem::take(&mut self.offsets), self.bus.take());
        *self = Self { set: keep.0, bus: keep.2, offsets: keep.1, ..Self::new(0) };
        self.offsets.fill(0.0);
    }
    pub fn note(&mut self, n: &Note, beat: f64) {
        match *n {
            Note::On { key, vel, .. } => {
                self.velocity = vel;
                self.key = ((key as f32 - 24.0) / 72.0).clamp(0.0, 1.0);
                self.held += 1;
                self.rising = true;
                for k in 0..LFOS {
                    if self.set.lfo[k].retrigger {
                        self.free[k] = 0.0;
                        self.origin[k] = beat;
                    }
                }
            }
            Note::Off { key, .. } => {
                self.held = self.held.saturating_sub(1);
                self.key_pressure[(key & 127) as usize] = 0.0;
                if self.held == 0 {
                    self.key_pressure = [0.0; 128];
                    self.ch_pressure = [0.0; 16];
                }
                self.press();
            }
            Note::Pressure { v, key: Some(k), .. } => {
                self.key_pressure[(k & 127) as usize] = v;
                self.press();
            }
            Note::Pressure { v, ch, key: None } => {
                self.ch_pressure[(ch & 15) as usize] = v;
                self.press();
            }
            Note::Timbre { v, .. } => self.slide = v,
            Note::Cc { cc: 1, v, .. } => self.wheel = v,
            Note::AllOff => {
                self.held = 0;
                self.key_pressure = [0.0; 128];
                self.ch_pressure = [0.0; 16];
                self.pressure = 0.0;
            }
            _ => {}
        }
    }
    /// The hardest-pressed key counts.
    fn press(&mut self) {
        self.pressure = self.key_pressure.iter().chain(&self.ch_pressure).fold(0.0, |a, b| a.max(*b));
    }
    fn value(&self, s: Source, t: &Transport) -> f32 {
        let m = &self.set;
        match s {
            Source::None => 0.0,
            Source::Lfo(k) => {
                let k = (k as usize).min(LFOS - 1);
                let l = &m.lfo[k];
                let cycles = if l.sync { (t.beat - self.origin[k]) / cycle_beats(l.length, t.beats_per_bar) } else { self.free[k] };
                shape(l.shape, k, cycles + l.phase as f64)
            }
            Source::Steps => {
                let n = (m.step_count as i64).clamp(1, STEPS as i64);
                let x = t.beat / cycle_beats(m.step_length, t.beats_per_bar);
                let at = |k: i64| m.steps[k.rem_euclid(n) as usize];
                let (k, f) = (x.floor() as i64, x.rem_euclid(1.0) as f32);
                let g = m.step_glide;
                // The glide fills the end of a step, so each step still starts on time.
                let u = if g > 0.0 { ((f - (1.0 - g)) / g).clamp(0.0, 1.0) } else { 0.0 };
                at(k) + (at(k + 1) - at(k)) * u
            }
            Source::Loop => {
                if m.loop_beats <= 0.0 {
                    return 0.0;
                }
                let x = (t.beat / m.loop_length(t.beats_per_bar)).rem_euclid(1.0) as f32 * LOOP as f32;
                let (a, b) = (m.looped[x as usize % LOOP], m.looped[(x as usize + 1) % LOOP]);
                a + (b - a) * x.fract()
            }
            Source::Follow => self.follow,
            Source::Envelope => self.env,
            Source::Velocity => self.velocity,
            Source::Key => self.key,
            Source::Pressure => self.glided[0],
            Source::Slide => self.glided[1],
            Source::Wheel => self.glided[2],
            Source::Camera(k) => self.camera[(k as usize).min(CHANNELS.len() - 1)],
        }
    }
    /// Advance by one chunk of `n` samples whose loudest input sample is `level`, and work out how
    /// far each knob is pushed.
    pub fn tick(&mut self, n: usize, sr: f32, t: &Transport, level: f32) {
        let dt = n as f32 / sr;
        let ease = |ms: f32| 1.0 - (-dt * 1000.0 / ms.max(0.1)).exp();
        for k in 0..LFOS {
            self.free[k] += self.set.lfo[k].hz as f64 * dt as f64;
        }
        // -48 dB to 0 dB becomes 0 to 1, which moves the way loudness is heard.
        let want = if level > 1e-5 { (1.0 + 20.0 * level.log10() / 48.0).clamp(0.0, 1.0) } else { 0.0 };
        self.follow += (want - self.follow) * ease(if want > self.follow { self.set.follow_attack } else { self.set.follow_release });
        if self.rising {
            self.env += dt * 1000.0 / self.set.env_attack;
            if self.env >= 1.0 {
                (self.env, self.rising) = (1.0, false);
            }
        } else {
            self.env *= 1.0 - ease(self.set.env_decay * 0.25);
        }
        let k = ease(8.0);
        for (g, v) in self.glided.iter_mut().zip([self.pressure, self.slide, self.wheel]) {
            *g += (v - *g) * k;
        }
        if let Some(bus) = self.bus.as_ref().filter(|_| self.set.uses(|s| matches!(s, Source::Camera(_)))) {
            // Asking for the time is a system call on some machines, so only now and then.
            self.camera_check -= dt;
            if self.camera_check <= 0.0 {
                self.camera_check = 0.05;
                self.camera_live = bus.is_live();
            }
            let live = self.camera_live;
            if live || !self.set.camera_hold {
                // 40 ms hides the steps between pictures; 300 ms lets go gently.
                let k = ease(if live { 40.0 } else { 300.0 });
                for (i, c) in self.camera.iter_mut().enumerate() {
                    let v = if live { bus.value(i) } else { 0.0 };
                    *c += (v - *c) * k;
                }
            }
        }
        self.offsets.fill(0.0);
        for i in 0..ROUTES {
            let r = self.set.routes[i];
            if r.source != Source::None && r.depth != 0.0 {
                let v = self.value(r.source, t);
                if let Some(o) = self.offsets.get_mut(r.param as usize) {
                    *o += v * r.depth;
                }
            }
        }
    }
    pub fn peek(&self, s: Source, t: &Transport) -> f32 {
        self.value(s, t)
    }
}
