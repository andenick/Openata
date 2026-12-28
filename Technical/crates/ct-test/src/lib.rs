//! One call, [`standard`], checks what must be true of every plugin. Plugin-specific behaviour is
//! measured with [`Rig`].
//!
//! ```ignore
//! #[global_allocator]
//! static A: ct_test::CountingAlloc = ct_test::CountingAlloc;
//! #[test]
//! fn standard() { ct_test::standard(&ct_keel::PLUGIN); }
//! ```

use ct_core::{Engine, Kind, Note, ParamSpec, PluginDef, Shared, Timed, Transport};
use ct_ui::{Headless, Plugin};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::path::PathBuf;
use std::sync::{Arc, atomic::Ordering::Relaxed};
use std::time::Instant;

thread_local! { static ALLOCS: Cell<usize> = const { Cell::new(0) }; }
/// Counts allocations per thread so tests can prove the audio path makes none.
pub struct CountingAlloc;
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|a| a.set(a.get() + 1));
        unsafe { System.realloc(p, l, n) }
    }
}
pub fn allocations() -> usize {
    ALLOCS.with(|a| a.get())
}

pub struct Rng(pub u64);
impl Rng {
    pub fn next_f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn bipolar(&mut self) -> f32 {
        self.next_f32() * 2.0 - 1.0
    }
}

/// An engine with a simple way to push audio and notes through it.
pub struct Rig {
    pub engine: Engine,
    pub shared: Arc<Shared>,
    pub sr: f32,
    pub transport: Transport,
    pub block: usize,
    pub midi: Vec<Timed>,
}
impl Rig {
    pub fn new(def: &'static PluginDef, sr: f32) -> Self {
        let shared = Arc::new(Shared::new(def.params));
        let mut engine = Engine::new(def, shared.clone());
        engine.prepare(sr);
        Self { engine, shared, sr, transport: Transport { playing: true, ..Default::default() }, block: 256, midi: Vec::with_capacity(65536) }
    }
    /// Set parameters by id in plain units, without gliding.
    pub fn set(&mut self, values: &[(&str, f32)]) -> &mut Self {
        for (id, v) in values {
            let i = self.shared.index_of(id).unwrap_or_else(|| panic!("no parameter '{id}'"));
            self.shared.store_plain(i, *v);
        }
        self.shared.snap.store(true, Relaxed);
        self
    }
    pub fn preset(&mut self, name: &str) -> &mut Self {
        let def = self.engine.def;
        let p = def.library().iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no preset '{name}'"));
        for (i, v) in p.sound.knobs.iter().enumerate() {
            self.shared.store_norm(i, *v);
        }
        self.shared.set_movement(p.sound.movement);
        self.shared.snap.store(true, Relaxed);
        self
    }
    /// Process a whole signal; `notes` carry absolute sample positions and must be sorted.
    /// MIDI output is collected in `self.midi` with absolute positions.
    pub fn run(&mut self, l: &[f32], r: &[f32], side: Option<(&[f32], &[f32])>, notes: &[Timed]) -> (Vec<f32>, Vec<f32>) {
        let (mut l, mut r) = (l.to_vec(), r.to_vec());
        let mut out = Vec::with_capacity(8192);
        let mut pos = 0;
        self.midi.clear();
        while pos < l.len() {
            let n = self.block.min(l.len() - pos);
            let ev: Vec<Timed> = notes
                .iter()
                .filter(|t| (t.at as usize) >= pos && (t.at as usize) < pos + n)
                .map(|t| Timed { at: t.at - pos as u32, note: t.note })
                .collect();
            out.clear();
            let sc = side.map(|(a, b)| (&a[pos..pos + n], &b[pos..pos + n]));
            self.engine.process(&mut l[pos..pos + n], &mut r[pos..pos + n], sc, &ev, self.transport, &mut out);
            self.midi.extend(out.iter().map(|t| Timed { at: t.at + pos as u32, note: t.note }));
            self.transport.beat += n as f64 * self.transport.bpm / 60.0 / self.sr as f64;
            pos += n;
        }
        (l, r)
    }
    /// Mono in, left out.
    pub fn mono(&mut self, x: &[f32]) -> Vec<f32> {
        self.run(x, x, None, &[]).0
    }
    /// Play one note: `hold` seconds down, `total` seconds rendered.
    pub fn note(&mut self, key: u8, vel: f32, hold: f32, total: f32) -> (Vec<f32>, Vec<f32>) {
        let n = (total * self.sr) as usize;
        let z = vec![0.0; n];
        let off = ((hold * self.sr) as u32).min(n as u32 - 1);
        self.run(&z, &z, None, &[on(0, key, vel), Timed { at: off, note: Note::Off { key, vel: 0.5, ch: 0 } }])
    }
}
pub fn on(at: u32, key: u8, vel: f32) -> Timed {
    Timed { at, note: Note::On { key, vel, ch: 0 } }
}
pub fn off(at: u32, key: u8) -> Timed {
    Timed { at, note: Note::Off { key, vel: 0.5, ch: 0 } }
}

pub fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |a, b| a.max(b.abs()))
}
pub fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64).sqrt() as f32
}
pub fn db(x: f32) -> f32 {
    20.0 * x.max(1e-10).log10()
}
pub fn sine(freq: f32, amp: f32, sr: f32, secs: f32) -> Vec<f32> {
    (0..(sr * secs) as usize).map(|i| amp * (std::f64::consts::TAU * freq as f64 * i as f64 / sr as f64).sin() as f32).collect()
}
/// A bar of something like music: a chord with a pluck, noise hits and a low pulse. Peak -6 dBFS.
pub fn music(sr: f32, secs: f32, seed: u64) -> (Vec<f32>, Vec<f32>) {
    let mut rng = Rng(seed | 1);
    let n = (sr * secs) as usize;
    let beat = 0.5 * sr;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    let mut lp = 0.0;
    for i in 0..n {
        let t = i as f32 / sr;
        let ph = (i as f32 % beat) / sr;
        let kick = (std::f32::consts::TAU * (50.0 * ph + 9.0 * (1.0 - (-ph * 30.0).exp()))).sin() * (-ph * 9.0).exp();
        let hat = rng.bipolar() * (-(((i as f32 + beat / 2.0) % beat) / sr) * 60.0).exp();
        let env = (-((i as f32 % (beat * 2.0)) / sr) * 2.0).exp();
        let chord = |d: f32| [220.0, 277.18, 329.63, 440.0f32].iter().map(|f| (std::f32::consts::TAU * f * d * t).sin()).sum::<f32>() * 0.25 * env;
        lp += (rng.bipolar() - lp) * 0.05;
        l[i] = 0.45 * kick + 0.12 * hat + 0.4 * chord(1.0) + 0.05 * lp;
        r[i] = 0.45 * kick + 0.10 * hat + 0.4 * chord(1.003) + 0.05 * lp;
    }
    let p = peak(&l).max(peak(&r)).max(1e-9);
    for x in l.iter_mut().chain(r.iter_mut()) {
        *x *= 0.5 / p;
    }
    (l, r)
}
/// A two-chord phrase as notes, for instruments and MIDI plugins.
pub fn phrase(sr: f32, secs: f32) -> Vec<Timed> {
    let mut v = vec![];
    let mut t = 0.0;
    let mut k = 0;
    while t + 0.5 < secs {
        for key in [[48, 60, 64, 67], [45, 57, 60, 64]][k % 2] {
            v.push(on((t * sr) as u32, key, 0.55 + 0.1 * (key % 4) as f32));
            v.push(off(((t + 0.42) * sr) as u32, key));
        }
        t += 0.5;
        k += 1;
    }
    v.sort_by_key(|t| t.at);
    v
}

/// Two bars of a plain beat on the General MIDI keys, for drum instruments.
pub fn beat(sr: f32, secs: f32) -> Vec<Timed> {
    let mut v = vec![];
    for step in 0.. {
        let t = step as f32 * 0.125;
        if t + 0.1 >= secs {
            break;
        }
        let s = step % 16;
        let mut hit = |key: u8, vel: f32| {
            v.push(on((t * sr) as u32, key, vel));
            v.push(off(((t + 0.1) * sr) as u32, key));
        };
        if [0, 6, 10].contains(&s) {
            hit(36, 0.9);
        }
        if s == 4 || s == 12 {
            hit(38, 0.85);
        }
        if s == 12 {
            hit(39, 0.7);
        }
        if s % 2 == 0 {
            hit(if s == 14 { 46 } else { 42 }, 0.6);
        }
        if s == 7 {
            hit(37, 0.5);
        }
    }
    v.sort_by_key(|t| t.at);
    v
}
/// The phrase that suits an instrument.
pub fn play(def: &PluginDef, sr: f32, secs: f32) -> Vec<Timed> {
    if def.family == ct_core::Family::Drum && def.kind == Kind::Instrument { beat(sr, secs) } else { phrase(sr, secs) }
}
/// What four pads do when they are struck hard, then pressed to the bottom, and slid to the top if `slide`.
/// This is the loudest thing a player's hand does, and what a pressure-sensitive pad does all the time.
pub struct Pressed {
    pub peak: f32,
    /// Constant offset as a share of the sound, in its worst half second. It is inaudible, eats headroom and clicks.
    pub offset: f32,
}
pub fn pressed(rig: &mut Rig, slide: bool) -> Pressed {
    let sr = rig.sr;
    let keys: [u8; 4] = if rig.engine.def.family == ct_core::Family::Drum { [36, 38, 42, 46] } else { [48, 55, 60, 64] };
    let mut ev: Vec<Timed> = keys.iter().map(|k| on(0, *k, 1.0)).collect();
    for i in 1..=40u32 {
        let (at, v) = ((0.2 * sr) as u32 + i * (0.01 * sr) as u32, i as f32 / 40.0);
        for k in keys {
            ev.push(Timed { at, note: Note::Pressure { v, ch: 0, key: Some(k) } });
            if slide {
                ev.push(Timed { at, note: Note::Timbre { v: 0.5 + 0.5 * v, ch: 0, key: Some(k) } });
            }
        }
    }
    let z = vec![0.0; (1.8 * sr) as usize];
    let out = rig.run(&z, &z, None, &ev);
    let offset = |x: &[f32]| {
        x.chunks_exact((0.45 * sr) as usize).filter(|c| rms(c) > 3e-3).map(|c| (c.iter().sum::<f32>() / c.len() as f32).abs() / rms(c)).fold(0.0, f32::max)
    };
    Pressed { peak: peak(&out.0).max(peak(&out.1)), offset: offset(&out.0).max(offset(&out.1)) }
}
/// Loudest a pressed chord may get: +6 dBFS.
pub const PRESSED_LIMIT: f32 = 2.0;
/// Largest constant offset: -20 dB under the sound.
pub const OFFSET_LIMIT: f32 = 0.1;

fn finite(x: &(Vec<f32>, Vec<f32>)) -> bool {
    x.0.iter().chain(&x.1).all(|v| v.is_finite())
}
fn feed(rig: &mut Rig, secs: f32, seed: u64) -> (Vec<f32>, Vec<f32>) {
    let sr = rig.sr;
    match rig.engine.def.kind {
        Kind::Effect => {
            let (l, r) = music(sr, secs, seed);
            let side = rig.engine.def.sidechain.then(|| music(sr, secs, seed + 7));
            rig.run(&l, &r, side.as_ref().map(|(a, b)| (a.as_slice(), b.as_slice())), &[])
        }
        _ => {
            let z = vec![0.0; (sr * secs) as usize];
            let notes = play(rig.engine.def, sr, secs);
            rig.run(&z, &z, None, &notes)
        }
    }
}

/// Where screenshots go: `Outputs/screenshots/<slug>.png` in the repository.
pub fn screenshot_dir() -> PathBuf {
    std::env::var_os("CT_SCREENSHOTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Outputs/screenshots"))
}
/// Render the Movement panel, showing `source`, after a second of sound.
pub fn movement_shot(p: &'static Plugin, preset: Option<&str>, source: ct_core::Source, dark: bool, file: &str) -> PathBuf {
    let mut rig = Rig::new(&p.def, 48_000.0);
    if let Some(n) = preset {
        rig.preset(n);
    }
    rig.shared.watching.store(true, Relaxed);
    feed(&mut rig, 1.95, 3);
    let mut h = Headless::new(p, rig.shared.clone(), dark, 2.0);
    h.editor.show_mover(source);
    for _ in 0..6 {
        h.frame(vec![]);
    }
    let path = screenshot_dir().join(file);
    h.save(&path).expect("screenshot written");
    path
}
/// Render the editor after a second of sound, in the given preset.
pub fn screenshot(p: &'static Plugin, preset: Option<&str>, dark: bool, file: &str) -> PathBuf {
    let mut rig = Rig::new(&p.def, 48_000.0);
    if let Some(n) = preset {
        rig.preset(n);
        rig.shared.with_history(|h| h.preset = Some(n.to_string()));
    }
    feed(&mut rig, 1.95, 3);
    let mut h = Headless::new(p, rig.shared.clone(), dark, 2.0);
    for _ in 0..6 {
        h.frame(vec![]);
    }
    let path = screenshot_dir().join(file);
    h.save(&path).expect("screenshot written");
    path
}

/// Processor time this thread has used, so that other programs on the machine do not count.
pub fn cpu_seconds() -> f64 {
    #[cfg(unix)]
    {
        let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: a valid clock and a valid place to write to.
        if unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) } == 0 {
            return t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9;
        }
    }
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// The slowest block, as a share of the time it may take, at 48 kHz. Each block is timed in
/// several identical runs and the quickest counts, so that other programs do not disturb it.
pub fn worst_block(p: &'static Plugin, size: usize) -> f32 {
    let d = &p.def;
    let blocks = 48_000 / size;
    let mut best = vec![f32::MAX; blocks];
    let (sl, sr) = music(48_000.0, 1.0, 1);
    let notes = if d.kind == Kind::Effect { vec![] } else { phrase(48_000.0, 1.0) };
    let mut out = Vec::with_capacity(8192);
    for _ in 0..5 {
        let mut rig = Rig::new(d, 48_000.0);
        let (mut l, mut r) = (sl.clone(), sr.clone());
        for (b, best) in best.iter_mut().enumerate() {
            let a = b * size;
            let ev: Vec<Timed> = notes
                .iter()
                .filter(|t| (a..a + size).contains(&(t.at as usize)))
                .map(|t| Timed { at: t.at - a as u32, note: t.note })
                .collect();
            out.clear();
            let t = cpu_seconds();
            rig.engine.process(&mut l[a..a + size], &mut r[a..a + size], None, &ev, rig.transport, &mut out);
            *best = best.min((cpu_seconds() - t) as f32);
            rig.transport.beat += size as f64 / 24_000.0;
        }
    }
    // The first blocks fill caches and are over before anyone plays.
    best[4..].iter().fold(0.0f32, |a, b| a.max(*b)) * 48_000.0 / size as f32
}

pub fn standard(p: &'static Plugin) {
    let mut bad = vec![];
    metadata(p, &mut bad);
    settings(p, &mut bad);
    library(p, &mut bad);
    sound(p, &mut bad);
    if p.def.kind == Kind::Instrument {
        silence(p, &mut bad);
        stealing(p, &mut bad);
    } else {
        starts(p, &mut bad);
    }
    interface(p, &mut bad);
    assert!(bad.is_empty(), "{} fails the standard battery:\n - {}", p.def.slug, bad.join("\n - "));
}

fn metadata(p: &'static Plugin, bad: &mut Vec<String>) {
    let d = &p.def;
    let mut need = |ok: bool, m: String| {
        if !ok {
            bad.push(m)
        }
    };
    need(d.slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()), "slug must be lowercase letters and digits".into());
    need(!d.tagline.is_empty() && d.tagline.len() <= 60, format!("tagline must be 1..=60 characters, is {}", d.tagline.len()));
    need(d.guide.len() >= 120, "guide should explain purpose, approach and pitfalls (120+ characters)".into());
    need((1..=64).contains(&d.params.len()), format!("{} parameters; Live hides devices with more than 64", d.params.len()));
    need(d.presets.len() >= 5, format!("only {} presets, want 5 or more", d.presets.len()));
    let mut seen = std::collections::HashSet::new();
    for s in d.params {
        need(seen.insert(s.id), format!("duplicate parameter id {}", s.id));
        need(s.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), format!("{}: ids are snake_case", s.id));
        need(s.desc.len() >= 20, format!("{}: description too short to help anyone", s.id));
        need(s.name.len() <= 16, format!("{}: name '{}' is too long for a knob", s.id, s.name));
        need(s.default >= s.min() && s.default <= s.max(), format!("{}: default out of range", s.id));
    }
    for (i, s) in d.params.iter().enumerate().skip(8) {
        let hidden = p.hero_params.iter().any(|r| r.contains(&i));
        need(hidden || !s.group.is_empty(), format!("{}: needs a group (it is not one of the eight macros)", s.id));
    }
    let mut names = std::collections::HashSet::new();
    for pr in d.presets {
        need(names.insert(pr.name), format!("duplicate preset {}", pr.name));
        need(pr.desc.len() >= 10, format!("preset {}: say what it is for", pr.name));
        for (id, v) in pr.values {
            match d.params.iter().find(|s| s.id == *id) {
                None => need(false, format!("preset {}: unknown parameter {id}", pr.name)),
                Some(s) => need(*v >= s.min() - 1e-4 && *v <= s.max() + 1e-4, format!("preset {}: {id} = {v} is out of range", pr.name)),
            }
        }
    }
}

/// Values survive being saved and being read back from their text, for any position of any knob.
pub fn settings(p: &'static Plugin, bad: &mut Vec<String>) {
    let d = &p.def;
    let mut rng = Rng(0x5EED_CAFE);
    let shared = Shared::new(d.params);
    let sure = |s: &ParamSpec, n: f32| {
        let text = s.format(s.to_plain(n));
        let again = |p: Option<f32>| p.map(|p| s.format(s.to_plain(s.to_norm(p))));
        ([again(s.parse(&text)), again(s.parse_strict(&text).ok())] != [Some(text.clone()), Some(text.clone())]).then_some(text)
    };
    for s in d.params {
        if let Some(text) = (0..=1000).map(|k| k as f32 / 1000.0).chain((0..1000).map(|_| rng.next_f32())).find_map(|n| sure(s, n)) {
            bad.push(format!("{}: \"{text}\" does not read back as itself", s.id));
        }
    }
    for _ in 0..200 {
        for i in 0..d.params.len() {
            shared.store_norm(i, rng.next_f32());
        }
        let text = d.save(&shared).to_string();
        let back = ct_core::serde_json::from_str(&text).ok().and_then(|v| d.load(&v).ok()).unwrap_or_default();
        let lost = d.params.iter().enumerate().find(|(i, _)| back.get(*i).is_none_or(|n| n.to_bits() != shared.norm(*i).to_bits()));
        if let Some((_, s)) = lost {
            return bad.push(format!("{}: a saved value comes back changed", s.id));
        }
    }
}

/// The grouped collection in presets.json, and touch parameters of instruments.
fn library(p: &'static Plugin, bad: &mut Vec<String>) {
    let d = &p.def;
    let (all, wrong) = d.read_library();
    bad.extend(wrong);
    for e in &all {
        if e.name.len() > 28 || e.desc.len() < 10 || e.desc.len() > 110 {
            bad.push(format!("preset {}: names have 28 characters at most, descriptions 10 to 110", e.name));
        }
    }
    let mut same: Vec<(&str, &str)> = vec![];
    for (k, a) in all.iter().enumerate() {
        for b in &all[k + 1..] {
            let far = a.sound.knobs.iter().zip(&b.sound.knobs).fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
            if far < 0.02 && a.sound.movement == b.sound.movement {
                same.push((&a.name, &b.name));
            }
        }
    }
    for (a, b) in same {
        bad.push(format!("presets {a} and {b} are the same sound"));
    }
    if d.kind == Kind::Instrument {
        let ids: Vec<_> = d.params.iter().filter(|s| s.group == "Touch").map(|s| s.id).collect();
        for id in ["press_to", "press", "slide_to", "slide"] {
            if !ids.contains(&id) {
                bad.push(format!("instruments need a parameter '{id}' in the group Touch (see PLUGIN_GUIDE)"));
            }
        }
        // Pressure must be heard with the defaults.
        let play = |v: f32| {
            let mut rig = Rig::new(d, 48_000.0);
            let z = vec![0.0; 48_000];
            let mut ev = vec![on(0, 48, 0.8)];
            ev.extend((0..20).map(|k| Timed { at: 9_600 + k * 480, note: Note::Pressure { v: v * (k + 1) as f32 / 20.0, ch: 0, key: Some(48) } }));
            rig.run(&z, &z, None, &ev).0
        };
        let (soft, hard) = (play(0.0), play(1.0));
        let diff: Vec<f32> = soft[24_000..].iter().zip(&hard[24_000..]).map(|(a, b)| a - b).collect();
        let change = db(rms(&diff).max(1e-9) / rms(&soft[24_000..]).max(1e-6));
        println!("{:<12} pressure changes the sound by {change:+.0} dB relative to it", d.slug);
        if change < -30.0 {
            bad.push(format!("pressing harder changes almost nothing ({change:.0} dB); see Touch in PLUGIN_GUIDE"));
        }
    }
}

fn sorted(mut notes: Vec<Timed>) -> Vec<Timed> {
    notes.sort_by_key(|t| t.at);
    notes
}
fn sound(p: &'static Plugin, bad: &mut Vec<String>) {
    let d = &p.def;
    // Every preset, at a sensible level, without faults.
    let mut loudest = (0.0f32, "");
    for (k, pr) in d.library().iter().enumerate() {
        let mut rig = Rig::new(d, 48_000.0);
        rig.preset(&pr.name);
        // The large collection gets a shorter listen, to keep the battery quick.
        let out = feed(&mut rig, if k < d.presets.len() { 2.0 } else { 1.0 }, 11);
        let pk = peak(&out.0).max(peak(&out.1));
        if pk > loudest.0 {
            loudest = (pk, &pr.name);
        }
        if rig.shared.viz.faults.load(Relaxed) > 0 || !finite(&out) {
            bad.push(format!("preset {}: produced NaN or infinity", pr.name));
        }
        if pk > 1.6 {
            bad.push(format!("preset {}: peaks at {:+.1} dBFS from a -6 dBFS source", pr.name, db(pk)));
        }
        if d.kind == Kind::Midi {
            if rig.midi.is_empty() {
                bad.push(format!("preset {}: sent no notes", pr.name));
            }
            let mut held = [0i32; 128];
            for t in &rig.midi {
                match t.note {
                    Note::On { key, .. } => held[key as usize] += 1,
                    Note::Off { key, .. } => held[key as usize] -= 1,
                    _ => {}
                }
            }
            if held.iter().any(|h| *h < 0) {
                bad.push(format!("preset {}: note-off without note-on", pr.name));
            }
        } else if rms(&out.0).max(rms(&out.1)) < 1e-4 {
            bad.push(format!("preset {}: silent", pr.name));
        }
    }
    // Hard hands: a full chord, struck and pressed. Pressing may bring a sound out, not blow it up.
    if d.kind == Kind::Instrument {
        let mut hot = (0.0f32, "");
        for pr in d.library() {
            for slide in [false, true] {
                let mut rig = Rig::new(d, 48_000.0);
                rig.preset(&pr.name);
                let Pressed { peak: pk, offset } = pressed(&mut rig, slide);
                if offset > OFFSET_LIMIT {
                    bad.push(format!("preset {}: constant offset {:.0} dB under the sound{}", pr.name, db(offset), if slide { " when slid up" } else { "" }));
                }
                if pk > hot.0 {
                    hot = (pk, &pr.name);
                }
                if !(pk <= PRESSED_LIMIT) {
                    bad.push(format!("preset {}: a pressed chord{} peaks at {:+.1} dBFS", pr.name, if slide { " slid up" } else { "" }, db(pk)));
                }
            }
        }
        println!("{:<12} loudest pressed chord {:+.1} dBFS ({})", d.slug, db(hot.0), hot.1);
    }
    // Sample rates. No sound card runs at the first two, but hosts and validators try them.
    for sr in [1_234.57, 8_000.0, 22_050.0, 44_100.0, 96_000.0, 192_000.0] {
        let mut rig = Rig::new(d, sr);
        let mut out = feed(&mut rig, 0.5, 5);
        if sr < 10_000.0 && d.kind == Kind::Instrument {
            // Few samples for each period: up the whole keyboard, with bends.
            let bend = |at, key| Timed { at, note: Note::Bend { semis: 7.3, ch: 0, key: Some(key) } };
            let climb: Vec<Timed> = (0..88).flat_map(|i| [on(500 * i, 21 + i as u8, 0.9), bend(500 * i + 200, 21 + i as u8), off(500 * i + 700, 21 + i as u8)]).collect();
            let z = vec![0.0; 45_000];
            let (l, r) = rig.run(&z, &z, None, &sorted(climb));
            out.0.extend(l);
            out.1.extend(r);
        }
        if rig.shared.viz.faults.load(Relaxed) > 0 || !finite(&out) {
            bad.push(format!("unstable at {sr} Hz"));
        }
    }
    // Random settings changing under it, odd block sizes, corners of every range.
    let mut rng = Rng(0x9E37_79B9);
    let mut rig = Rig::new(d, 48_000.0);
    let mut worst = 0.0f32;
    for round in 0..60 {
        for i in 0..d.params.len() {
            let u = rng.next_f32();
            let v = if u < 0.2 { 0.0 } else if u > 0.8 { 1.0 } else { rng.next_f32() };
            if round % 3 != 2 || rng.next_f32() < 0.3 {
                rig.shared.store_norm(i, v);
            }
        }
        rig.block = 1 + (rng.next_f32() * 700.0) as usize;
        let out = feed(&mut rig, 0.12, round + 1);
        worst = worst.max(peak(&out.0)).max(peak(&out.1));
    }
    if rig.shared.viz.faults.load(Relaxed) > 0 {
        bad.push(format!("random settings caused {} NaN faults", rig.shared.viz.faults.load(Relaxed)));
    }
    if worst > 32.0 && !d.params.iter().any(|s| s.max() >= 30.0 && s.unit == ct_core::Unit::Db) {
        bad.push(format!("random settings reached {:+.0} dBFS; something runs away", db(worst)));
    }
    // Everything moving at once, as the built-in movers allow.
    {
        let mut rig = Rig::new(d, 48_000.0);
        let mut m = ct_core::Movement::default();
        (m.lfo[0].sync, m.lfo[0].hz, m.lfo[1].sync, m.lfo[1].hz) = (false, 7.0, false, 0.9);
        for i in 0..d.params.len().min(ct_core::movement::ROUTES) {
            m.connect(ct_core::Source::Lfo((i % 2) as u8), i, 0.6);
        }
        rig.shared.set_movement(m);
        let out = feed(&mut rig, 1.0, 5);
        if rig.shared.viz.faults.load(Relaxed) > 0 || !finite(&out) {
            bad.push("moving knobs quickly caused NaN".into());
        }
    }
    // Bad input must not poison state.
    if d.kind == Kind::Effect {
        let mut rig = Rig::new(d, 48_000.0);
        let nasty: Vec<f32> = (0..4800).map(|i| [f32::NAN, f32::INFINITY, 1e-40, 0.0, -1.0][i % 5]).collect();
        rig.mono(&nasty);
        let after = feed(&mut rig, 0.5, 2);
        if !finite(&after) || peak(&after.0) > 8.0 {
            bad.push("does not recover from NaN input".into());
        }
    }
    // Silence in, near-silence out, eventually.
    {
        let mut rig = Rig::new(d, 48_000.0);
        feed(&mut rig, 0.5, 2);
        rig.engine.reset();
        let z = vec![0.0; 48_000];
        let out = rig.run(&z, &z, None, &[]);
        if peak(&out.0) > 1e-3 {
            bad.push(format!("reset leaves sound behind ({:.0} dBFS)", db(peak(&out.0))));
        }
    }
    // Same input, same output.
    {
        let render = || feed(&mut Rig::new(d, 48_000.0), 0.4, 9);
        if render() != render() {
            bad.push("two fresh instances disagree; seed random generators with constants".into());
        }
    }
    // No allocation on the audio path, and a CPU budget.
    {
        let mut rig = Rig::new(d, 48_000.0);
        let (sl, sr_) = music(48_000.0, 3.0, 1);
        let notes = phrase(48_000.0, 3.0);
        let mut out = Vec::with_capacity(8192);
        let (mut l, mut r) = (sl.clone(), sr_.clone());
        let probe = allocations();
        drop(std::hint::black_box(vec![1u8; 64]));
        let counting = allocations() != probe;
        let mut ev: Vec<Timed> = Vec::with_capacity(1024);
        let before = allocations();
        let t0 = cpu_seconds();
        let mut k = 0;
        for b in 0..l.len() / 256 {
            let a = b * 256;
            ev.clear();
            while k < notes.len() && (notes[k].at as usize) < a + 256 {
                ev.push(Timed { at: notes[k].at - a as u32, note: notes[k].note });
                k += 1;
            }
            out.clear();
            if b == 200 {
                rig.engine.stop();
            } else if b % 100 == 50 {
                ev.push(Timed { at: 255, note: Note::SoundOff });
            }
            let ev: &[Timed] = if d.kind == Kind::Effect { &[] } else { &ev };
            rig.engine.process(&mut l[a..a + 256], &mut r[a..a + 256], None, ev, rig.transport, &mut out);
        }
        let load = (cpu_seconds() - t0) as f32 / 3.0;
        let n = allocations() - before;
        if !counting {
            bad.push("install ct_test::CountingAlloc as the global allocator in this test file".into());
        } else if n > 0 {
            bad.push(format!("{n} allocations while processing"));
        }
        let lat = rig.engine.latency();
        println!("{:<12} load {:>5.1} % of one core at 48 kHz, latency {lat} samples, loudest preset {:+.1} dBFS ({})", d.slug, load * 100.0, db(loudest.0), loudest.1);
        let worst = worst_block(p, 64);
        println!("{:<12} worst block of 64 samples takes {:.0} % of its time", d.slug, worst * 100.0);
        if worst > 1.0 {
            bad.push(format!("a single block of 64 samples takes {:.0} % of the time there is; spread the work", worst * 100.0));
        }
        // Generous: test builds are only lightly optimised.
        if load > 0.6 {
            bad.push(format!("uses {:.0} % of a core", load * 100.0));
        }
    }
}

/// Copies of an effect in different places of their Fourier windows, see `Processor::set_start`, must
/// not fall into step when the host resets them.
fn starts(p: &'static Plugin, bad: &mut Vec<String>) {
    // The same sound in a fresh copy and again after a reset.
    let twice = |start: usize| {
        let mut rig = Rig::new(&p.def, 48_000.0);
        rig.engine.set_start(start);
        let fresh = feed(&mut rig, 0.4, 9);
        rig.engine.reset();
        (fresh, feed(&mut rig, 0.4, 9))
    };
    let (zero, late) = (twice(0), twice(640));
    // Some reverbs keep their slow motion through a reset, and never repeat themselves exactly.
    let kept = if zero.0 == zero.1 { late.0 == late.1 } else { late.1 != zero.1 };
    if late.0 != zero.0 && !kept {
        bad.push("a reset loses the start that set_start gave".into());
    }
}

/// What MIDI asks of an instrument that is told to be quiet.
fn silence(p: &'static Plugin, bad: &mut Vec<String>) {
    let d = &p.def;
    let keys = if d.family == ct_core::Family::Drum { [36, 38, 46] } else { [48, 60, 67] };
    // All sound off: nothing after 5 ms, and no click on the way there.
    const AT: usize = 14_417;
    let z = vec![0.0; AT + 7_200];
    for pr in d.library() {
        let render = |ev: &[Timed]| {
            let mut rig = Rig::new(d, 48_000.0);
            rig.preset(&pr.name);
            rig.run(&z, &z, None, ev).0
        };
        let (chord, alone) = (keys.map(|k| on(0, k, 0.8)), peak(&render(&[])));
        // On all channels, as hosts do.
        let y = render(&[&chord[..], &[Timed { at: AT as u32, note: Note::SoundOff }; 16]].concat());
        let left = peak(&y[AT + 240..]);
        // What sounds without a key, such as Wand under a still hand, begins anew.
        if left > 1e-6 + 1.1 * alone {
            bad.push(format!("preset {}: {:.0} dBFS are left 5 ms after all sound off", pr.name, db(left)));
        }
        let step = |y: &[f32]| y.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
        let there = step(&y[AT - 1..]);
        let clicks = |sound: f32| there > 1.1 * sound + 1e-3;
        // Some sounds grow steeper by themselves just then, so ask how this one would have gone on.
        if clicks(step(&y[..AT])) && clicks(step(&render(&chord)[..AT + 240])) {
            bad.push(format!("preset {}: all sound off clicks, {:.0} dB above the steepest step until then", pr.name, db(there / step(&y[..AT]))));
        }
    }
    // All notes off: the same as lifting the finger, or the pedal that holds the note.
    for pedal in [false, true] {
        let render = |last: Note| {
            let mut ev = vec![Timed { at: 0, note: Note::Cc { cc: 64, v: pedal as u8 as f32, ch: 0 } }, on(0, keys[1], 0.8)];
            ev.extend(pedal.then(|| off(4_800, keys[1])));
            ev.push(Timed { at: 9_600, note: last });
            let z = vec![0.0; 38_400];
            Rig::new(d, 48_000.0).run(&z, &z, None, &ev).0
        };
        let lifted = render(if pedal { Note::Cc { cc: 64, v: 0.0, ch: 0 } } else { off(0, keys[1]).note });
        if render(Note::AllOff) != lifted {
            bad.push(format!("all notes off is not the same as lifting the {}", if pedal { "pedal" } else { "key" }));
        }
    }
}

/// A chord takes over voices whose notes die away at that very moment: its notes are heard, and they stop.
fn stealing(p: &'static Plugin, bad: &mut Vec<String>) {
    let d = &p.def;
    let at = |t: f32| (t * 48_000.0) as u32;
    let z = vec![0.0; at(0.45) as usize];
    // How loud the last of the new keys is while it is held and after it, by itself or as it takes a voice.
    let last = |voices: u8, alone: bool, t: f32| {
        let mut rig = Rig::new(d, 48_000.0);
        for id in ["mode", "attack", "release", "tail", "ring", "sympathy", "room", "space", "echo", "vibrato", "looseness"] {
            if let Some(i) = rig.shared.index_of(id) {
                rig.shared.store_norm(i, 0.0);
            }
        }
        rig.shared.snap.store(true, Relaxed);
        // Three keys go up while the others stay down, and a little later three new ones are struck.
        let mut ev: Vec<Timed> = (0..voices).flat_map(|i| [on(0, 36 + 2 * i, 0.8), off(at(if i < 3 { 0.06 } else { t + 0.02 }), 36 + 2 * i)]).collect();
        ev.extend((voices..voices + 3).flat_map(|i| [on(at(t), 36 + 2 * i, 0.8), off(at(t + if i == voices + 2 { 0.15 } else { 0.02 }), 36 + 2 * i)]));
        ev.retain(|e| !alone || matches!(e.note, Note::On { key, .. } | Note::Off { key, .. } if key == 36 + 2 * (voices + 2)));
        ev.sort_by_key(|e| e.at);
        let y = rig.run(&z, &z, None, &ev).0;
        let level = |a: f32, b: f32| rms(&y[at(t + a) as usize..at(t + b) as usize]);
        (level(0.1, 0.15), level(0.25, 0.33))
    };
    for voices in [6, 8, 10, 12, 24] {
        let alone = last(voices, true, 0.06);
        let worst = (0..36).map(|k| last(voices, false, 0.06 + k as f32 * 64.0 / 48_000.0)).fold((f32::MAX, 0.0f32), |w, v| (w.0.min(v.0), w.1.max(v.1)));
        println!("{:<12} {voices:>2} keys: the last of three new ones is at {:+.0} dB, then {:+.0} dB (alone {:+.0}, {:+.0})", d.slug, db(worst.0), db(worst.1), db(alone.0), db(alone.1));
        if worst.0 < 0.2 * alone.0 {
            bad.push(format!("a new note that takes a dying voice of {voices} is lost"));
        }
        // A drum rings on whatever the key does.
        if d.family != ct_core::Family::Drum && worst.1 > 4.0 * alone.1 + 3e-4 {
            bad.push(format!("a new note that takes a dying voice of {voices} does not end"));
        }
    }
}

fn interface(p: &'static Plugin, bad: &mut Vec<String>) {
    let d = &p.def;
    screenshot(p, None, true, &format!("{}_dark.png", d.slug));
    screenshot(p, d.presets.first().map(|p| p.name), false, &format!("{}_light.png", d.slug));
    let size = ct_ui::preferred_size(p);
    if size.y > 900.0 {
        bad.push(format!("window is {} points tall; laptops show about 900", size.y));
    }
    // Dragging the first macro must change it, tell the host, and undo cleanly.
    let shared = Arc::new(Shared::new(d.params));
    let mut h = Headless::new(p, shared.clone(), true, 1.0);
    h.frame(vec![]);
    let l = ct_ui::editor::layout(p);
    if let Some((i, r)) = l.macros.iter().find(|(i, _)| d.params[*i].steps().is_none()) {
        let c = ct_ui::pos2(r.center().x, r.top() + 34.0);
        let before = shared.norm(*i);
        let dy = if before > 0.5 { 60.0 } else { -60.0 };
        h.drag(c, c + ct_ui::vec2(0.0, dy), Default::default());
        if (shared.norm(*i) - before).abs() < 0.05 {
            bad.push(format!("dragging {} did nothing", d.params[*i].id));
        }
        if shared.edits.is_empty() {
            bad.push("the host was not told about a knob move".into());
        }
        shared.undo();
        if (shared.norm(*i) - before).abs() > 1e-4 {
            bad.push("undo did not restore the knob".into());
        }
    }
}
