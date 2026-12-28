//! Renders sounds of one plugin, several at a time, and keeps count of what it cost.

use crate::measure::{Marks, Profile, Stereo, Steps};
use ct_core::{Entry, Family, Kind, Movement, Note, PluginDef, Timed};
use ct_test::{Rig, cpu_seconds, music, off, on, play};
use ct_ui::Plugin;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

pub const SR: f32 = 48_000.0;

/// A complete setting of a plugin.
#[derive(Clone, Debug)]
pub struct Setting {
    pub name: String,
    pub knobs: Vec<f32>,
    pub movement: Movement,
}
impl Setting {
    pub fn start(d: &PluginDef) -> Self {
        Self { name: "default".into(), knobs: d.params.iter().map(|s| s.to_norm(s.default)).collect(), movement: Movement::default() }
    }
    pub fn of(e: &Entry) -> Self {
        Self { name: e.name.clone(), knobs: e.sound.knobs.clone(), movement: e.sound.movement }
    }
    pub fn with(&self, i: usize, norm: f32) -> Self {
        let mut s = self.clone();
        s.knobs[i] = norm;
        s
    }
    /// Values by id in plain units. `None` if the plugin has lost one of the knobs.
    pub fn plain(d: &PluginDef, values: &[(&str, f32)]) -> Option<Self> {
        let mut s = Self::start(d);
        for (id, v) in values {
            let i = d.params.iter().position(|p| p.id == *id)?;
            s.knobs[i] = d.params[i].to_norm(*v);
        }
        Some(s)
    }
}

/// What is played, and for how long.
#[derive(Clone, Debug)]
pub struct Phrase {
    pub secs: f32,
    /// Effects hear music until here, then silence. If there is a note, an effect hears a held
    /// buzz of that pitch instead, because a wobble of the pitch is lost in music.
    pub sounding: f32,
    pub notes: Vec<Timed>,
    pub marks: Marks,
}
fn at(t: f32) -> u32 {
    (t * SR) as u32
}
impl Phrase {
    /// Two overlapping notes, so that attack, decay, glide and release can all be heard. Drums get
    /// a kick by itself and then five other keys, so that knobs of the snare count too.
    fn pair(d: &PluginDef, a: f32, b: f32, end: f32) -> Self {
        let over = 0.1 * a;
        let mut notes = vec![on(0, 48, 0.8), off(at(a), 48), on(at(a - over), 55, 0.8), off(at(b), 55)];
        if d.family == Family::Drum {
            let (from, step) = (a - over, (b - a + over) / 5.0);
            notes = vec![on(0, 36, 0.8), off(at(from) - 64, 36)];
            for (i, k) in [42u8, 38, 46, 43, 49].iter().enumerate() {
                notes.extend([on(at(from + i as f32 * step), *k, 0.8), off(at(from + (i + 1) as f32 * step) - 64, *k)]);
            }
        }
        notes.sort_by_key(|t| t.at);
        Self { secs: end, sounding: b, notes, marks: Marks { held: (0.0, a - over), tail: (b + 0.01, end) } }
    }
    pub fn short(d: &PluginDef) -> Self {
        if d.kind == Kind::Effect {
            // Ends on the last chord, not on a silent beat.
            Self { secs: 1.6, sounding: 1.1, notes: vec![], marks: Marks { held: (0.0, 0.0), tail: (1.12, 1.6) } }
        } else {
            Self::pair(d, 0.55, 1.0, 1.5)
        }
    }
    /// For knobs that set times or slow speeds.
    pub fn long(d: &PluginDef) -> Self {
        if d.kind == Kind::Effect {
            Self { secs: 4.0, sounding: 2.0, notes: vec![], marks: Marks { held: (0.0, 0.0), tail: (2.02, 4.0) } }
        } else {
            Self::pair(d, 2.2, 3.0, 4.0)
        }
    }
    /// A held buzz for effects.
    pub fn buzz() -> Self {
        Self { secs: 2.6, sounding: 2.2, notes: vec![on(0, 57, 1.0)], marks: Marks { held: (0.0, 2.2), tail: (2.22, 2.6) } }
    }
    /// Every key of a drum kit once, so that a knob for the rim or the cowbell is heard.
    pub fn whole_kit() -> Self {
        let notes = (35u8..=59).enumerate().flat_map(|(i, k)| [on(at(0.12 * i as f32), k, 0.8), off(at(0.12 * i as f32 + 0.1), k)]).collect();
        Self { secs: 3.6, sounding: 3.0, notes, marks: Marks { held: (0.0, 0.0), tail: (3.0, 3.6) } }
    }
    /// Pressure and slide on the held notes, rising over 0.15 s.
    pub fn touched(mut self, press: f32, slide: f32) -> Self {
        let starts: Vec<(u32, u8)> = self.notes.iter().filter_map(|t| if let Note::On { key, .. } = t.note { Some((t.at, key)) } else { None }).collect();
        for (from, key) in starts {
            for i in 1..=15u32 {
                let (t, x) = (from + at(0.05) + i * at(0.01), i as f32 / 15.0);
                self.notes.push(Timed { at: t, note: Note::Pressure { v: press * x, ch: 0, key: Some(key) } });
                if slide > 0.0 {
                    self.notes.push(Timed { at: t, note: Note::Timbre { v: slide * x, ch: 0, key: Some(key) } });
                }
            }
        }
        self.notes.sort_by_key(|t| t.at);
        self
    }
    /// What suits a preset: chords, one held chord for slow sounds, low notes for basses, a beat
    /// for drums. 2.5 s.
    pub fn for_use(d: &PluginDef, words: &str) -> Self {
        let secs = 2.5;
        let marks = Marks { held: (0.0, 0.4), tail: (2.2, secs) };
        let has = |list: &[&str]| list.iter().any(|w| words.contains(w));
        if d.kind == Kind::Effect {
            // Long enough after the music to tell one echo or room from another.
            return Self { secs: 3.4, sounding: 2.1, notes: vec![], marks: Marks { held: (0.0, 0.0), tail: (2.13, 3.4) } };
        }
        if d.family == Family::Drum {
            return Self { secs, sounding: 2.1, notes: play(d, SR, 2.2), marks };
        }
        if has(&["pad", "drone", "swell", "texture", "atmos", "ambien", "slow", "rise", "bed", "cloud", "wash"]) {
            let notes = [48, 55, 60, 64].iter().map(|k| on(0, *k, 0.7)).chain([48, 55, 60, 64].iter().map(|k| off(at(2.1), *k))).collect();
            return Self { secs, sounding: 2.1, notes, marks: Marks { held: (0.0, 2.1), tail: (2.12, secs) } };
        }
        if has(&["bass", "sub ", "low end"]) {
            let mut notes = vec![];
            for (i, k) in [36u8, 36, 43, 34].iter().enumerate() {
                notes.push(on(at(i as f32 * 0.5), *k, 0.8));
                notes.push(off(at(i as f32 * 0.5 + 0.42), *k));
            }
            return Self { secs, sounding: 2.1, notes, marks };
        }
        Self { secs, sounding: 2.1, notes: play(d, SR, 2.2), marks }
    }
    pub fn note(key: u8, vel: f32, hold: f32, secs: f32) -> Self {
        let notes = vec![on(0, key, vel), off(at(hold.min(secs - 0.001)), key)];
        Self { secs, sounding: hold, notes, marks: Marks { held: (0.0, hold), tail: (hold + 0.01, secs) } }
    }
}

/// Every word that says what a preset is for, in lower case.
pub fn words_of(e: &Entry) -> String {
    format!("{} {} {} {}", e.name, e.group, e.desc, e.tags.join(" ")).to_lowercase()
}

pub struct Stage {
    pub plugin: &'static Plugin,
    pub threads: usize,
    /// Share of one core for the default sound.
    pub load: f32,
    /// Making a new instance takes long, so instances are used again after a reset.
    reuse: bool,
    /// It reports a delay to the host.
    late: bool,
    pool: Mutex<Vec<Rig>>,
    faults: AtomicU32,
    /// Samples rendered.
    audio: AtomicU64,
    /// Processor time of all threads in microseconds.
    cpu: AtomicU64,
}

impl Stage {
    pub fn new(plugin: &'static Plugin, threads: usize) -> Self {
        let mut s = Self {
            plugin,
            threads: threads.max(1),
            load: 0.0,
            reuse: false,
            late: plugin.def.kind == Kind::Effect && Rig::new(&plugin.def, SR).engine.latency() > 0,
            pool: Mutex::default(),
            faults: AtomicU32::new(0),
            audio: AtomicU64::new(0),
            cpu: AtomicU64::new(0),
        };
        let start = Setting::start(&plugin.def);
        let p = Phrase::short(&plugin.def);
        // Once to warm up tables that are made only once per process.
        s.render(&start, &p);
        let t = cpu_seconds();
        drop(Rig::new(&plugin.def, SR));
        let make = cpu_seconds() - t;
        s.reuse = make > 0.004;
        if s.reuse {
            // Some plugins carry the last sound over a reset, such as a room that is worked out anew
            // only when its knobs differ. Then every render needs a fresh instance after all.
            s.reuse = false;
            let fresh = s.render(&start, &p);
            s.reuse = true;
            if let Some(other) = plugin.def.library().last() {
                s.render(&Setting::of(other), &p);
            }
            let used = s.render(&start, &p);
            s.reuse = fresh == used;
            s.pool.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        s.render(&start, &p);
        let t = cpu_seconds();
        s.render(&start, &p);
        s.load = (((cpu_seconds() - t) - if s.reuse { 0.0 } else { make }) / p.secs as f64) as f32;
        s
    }
    pub fn def(&self) -> &'static PluginDef {
        &self.plugin.def
    }
    pub fn faults(&self) -> u32 {
        self.faults.load(Relaxed)
    }
    pub fn seconds_rendered(&self) -> f32 {
        self.audio.load(Relaxed) as f32 / SR
    }
    pub fn cpu_used(&self) -> f32 {
        self.cpu.load(Relaxed) as f32 * 1e-6
    }

    /// Hands out an instance in the given setting, freshly started, at 48 kHz.
    pub fn with<T>(&self, s: &Setting, f: impl FnOnce(&mut Rig) -> T) -> T {
        self.at(s, SR, f)
    }
    pub fn at<T>(&self, s: &Setting, sr: f32, f: impl FnOnce(&mut Rig) -> T) -> T {
        let keep = self.reuse && sr == SR;
        let old = if keep { self.pool.lock().unwrap_or_else(|e| e.into_inner()).pop() } else { None };
        let mut rig = match old {
            Some(mut r) => {
                r.engine.reset();
                r.transport = ct_core::Transport { playing: true, ..Default::default() };
                r.block = 256;
                r
            }
            None => Rig::new(self.def(), sr),
        };
        for (i, v) in s.knobs.iter().enumerate() {
            rig.shared.store_norm(i, *v);
        }
        rig.shared.set_movement(s.movement);
        rig.shared.snap.store(true, Relaxed);
        let before = rig.shared.viz.faults.load(Relaxed);
        let out = f(&mut rig);
        self.faults.fetch_add(rig.shared.viz.faults.load(Relaxed) - before, Relaxed);
        if keep {
            self.pool.lock().unwrap_or_else(|e| e.into_inner()).push(rig);
        }
        out
    }
    /// Play a phrase on an instance.
    pub fn play(&self, rig: &mut Rig, p: &Phrase, lead: f32) -> Stereo {
        // An effect that answers late is heard to its end, and then moved to where the host puts it.
        let late = if self.late { SR as usize / 5 } else { 0 };
        let n = ((lead + p.secs) * SR) as usize + late;
        self.audio.fetch_add(n as u64, Relaxed);
        let skip = at(lead);
        let feed = |seed: u64| {
            let (l, r) = material(p.sounding, seed);
            let place = |x: &[f32]| {
                let mut o = vec![0.0; n];
                let m = x.len().min(n - skip as usize);
                o[skip as usize..skip as usize + m].copy_from_slice(&x[..m]);
                o
            };
            (place(l), place(r))
        };
        let d = self.def();
        rig.transport.beat = -(skip as f64) / SR as f64 * rig.transport.bpm / 60.0;
        let mut out = if d.kind == Kind::Effect {
            let x = if p.notes.is_empty() {
                feed(11)
            } else {
                // 220 Hz with ten overtones, -12 dBFS, faded in and out over 10 ms.
                let mut o = vec![0.0f32; n];
                let m = (p.sounding * SR) as usize;
                for (i, y) in o[skip as usize..].iter_mut().enumerate().take(m) {
                    let ph = 220.0 * i as f64 / SR as f64;
                    let ends = (i.min(m - i) as f32 / (0.01 * SR)).min(1.0);
                    *y = 0.14 * ends * (1..=10).map(|h| ((h as f64 * ph).fract() as f32 * std::f32::consts::TAU).sin() / h as f32).sum::<f32>();
                }
                (o.clone(), o)
            };
            // Another track with a rhythm of its own: a kick on every beat.
            let side = d.sidechain.then(|| {
                let mut o = vec![0.0f32; n];
                for (i, y) in o[skip as usize..].iter_mut().enumerate().take((p.sounding * SR) as usize) {
                    let t = (i % at(0.5) as usize) as f32 / SR;
                    *y = 0.7 * (std::f32::consts::TAU * 55.0 * t).sin() * (-14.0 * t).exp();
                }
                (o.clone(), o)
            });
            rig.run(&x.0, &x.1, side.as_ref().map(|(a, b)| (&a[..], &b[..])), &[])
        } else {
            let z = vec![0.0; n];
            let notes: Vec<Timed> = p.notes.iter().map(|t| Timed { at: t.at + skip, note: t.note }).collect();
            rig.run(&z, &z, None, &notes)
        };
        let late = if late > 0 { rig.engine.latency().min(late) } else { 0 };
        for x in [&mut out.0, &mut out.1] {
            x.drain(..skip as usize + late);
            x.truncate((p.secs * SR) as usize);
        }
        out
    }
    pub fn render(&self, s: &Setting, p: &Phrase) -> Stereo {
        self.with(s, |rig| self.play(rig, p, 0.0))
    }
    pub fn profile(&self, s: &Setting, p: &Phrase) -> Profile {
        Profile::of(&self.render(s, p), SR, p.marks)
    }
    /// How much a sound differs from itself when it starts a moment later: free oscillators stand
    /// elsewhere and noise is other noise. This is the ruler for every comparison.
    pub fn own_spread(&self, s: &Setting, p: &Phrase, first: &Profile) -> Steps {
        [0.0731, 0.1919].map(|lead| first.steps_to(&Profile::of(&self.with(s, |rig| self.play(rig, p, lead)), SR, p.marks))).iter().fold(Steps::default(), |a, b| a.max(b))
    }
    /// Counts sound made without [`Stage::play`].
    pub fn count(&self, samples: usize) {
        self.audio.fetch_add(samples as u64, Relaxed);
    }

    /// Works through a list on all threads, keeping the order.
    pub fn each<T: Sync, U: Send>(&self, items: &[T], f: impl Fn(&T) -> U + Sync) -> Vec<U> {
        let next = AtomicUsize::new(0);
        let out: Vec<Mutex<Option<U>>> = items.iter().map(|_| Mutex::new(None)).collect();
        std::thread::scope(|scope| {
            let work = || {
                let t = cpu_seconds();
                loop {
                    let i = next.fetch_add(1, Relaxed);
                    let Some(x) = items.get(i) else { break };
                    *out[i].lock().unwrap_or_else(|e| e.into_inner()) = Some(f(x));
                }
                self.cpu.fetch_add(((cpu_seconds() - t) * 1e6) as u64, Relaxed);
            };
            let handles: Vec<_> = (0..self.threads.min(items.len())).map(|_| scope.spawn(work)).collect();
            for h in handles {
                if let Err(e) = h.join() {
                    std::panic::resume_unwind(e);
                }
            }
        });
        out.into_iter().map(|m| m.into_inner().unwrap_or_else(|e| e.into_inner()).expect("every item was worked on")).collect()
    }
}

/// `music` from the test battery, made once per length and seed.
fn material(secs: f32, seed: u64) -> &'static Stereo {
    type Kept = Vec<((u32, u64), &'static Stereo)>;
    static ALL: OnceLock<Mutex<Kept>> = OnceLock::new();
    let mut all = ALL.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let key = (secs.to_bits(), seed);
    if let Some((_, s)) = all.iter().find(|(k, _)| *k == key) {
        return s;
    }
    let s: &'static Stereo = Box::leak(Box::new(music(SR, secs, seed)));
    all.push((key, s));
    s
}

/// Music with nothing above 15 kHz, the same at every sample rate: a rich chord, a low pulse and
/// bright hits made of sines instead of noise.
pub fn rate_free_music(sr: f32, secs: f32) -> Stereo {
    use std::f64::consts::TAU;
    let n = (sr * secs) as usize;
    let mut out = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut add = |hz: f64, amp: f32, fade: f32, from: f32, until: f32, pan: f32| {
        // A turning pointer is much quicker than a sine per sample.
        let (s, c) = (TAU * hz / sr as f64).sin_cos();
        let (mut x, mut y) = ((TAU * hz * 0.37).cos(), (TAU * hz * 0.37).sin());
        let (a, b) = ((from * sr) as usize, ((until * sr) as usize).min(n));
        let k = (-1.0 / (fade as f64 * sr as f64)).exp();
        let mut g = amp as f64;
        for i in a..b {
            // One millisecond of attack.
            let v = (y * g * ((i - a) as f64 / (0.001 * sr as f64)).min(1.0)) as f32;
            out.0[i] += v * (1.0 - pan);
            out.1[i] += v * (1.0 + pan);
            (x, y) = (x * c - y * s, x * s + y * c);
            g *= k;
        }
    };
    let mut rng = ct_test::Rng(77);
    let mut t = 0.0;
    while t < secs {
        for f in [220.0, 277.18, 329.63, 440.0] {
            for h in 1..=12 {
                add(f * h as f64, 0.05 / h as f32, 0.4, t, t + 1.0, 0.1 * (h % 3) as f32 - 0.1);
            }
        }
        for b in [0.0, 0.5] {
            add(55.0, 0.3, 0.12, t + b, t + b + 0.5, 0.0);
            for _ in 0..30 {
                add(5_000.0 + 10_000.0 * rng.next_f32() as f64, 0.006, 0.02, t + b + 0.25, t + b + 0.45, 0.3 * rng.bipolar());
            }
        }
        t += 1.0;
    }
    out
}
