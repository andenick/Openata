//! Runs a plugin's own engine without a host: the same code the DAW hears, fed with captured
//! audio, a file, notes or a built-in test sound.

use crate::Error;
use ct_core::{Engine, Family, Kind, Movement, Note, PluginDef, Route, Shared, Sound, Source, Timed, Transport};
use std::f32::consts::TAU;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Audio {
    pub l: Vec<f32>,
    pub r: Vec<f32>,
    pub sr: f32,
}
impl Audio {
    pub fn silence(secs: f32, sr: f32) -> Self {
        let z = vec![0.0; (secs * sr) as usize];
        Self { l: z.clone(), r: z, sr }
    }
    pub fn len(&self) -> usize {
        self.l.len()
    }
    pub fn is_empty(&self) -> bool {
        self.l.is_empty()
    }
    pub fn peak(&self) -> f32 {
        self.l.iter().chain(&self.r).fold(0.0, |a, x| a.max(x.abs()))
    }
    pub fn skip(mut self, samples: usize) -> Self {
        let n = samples.min(self.len());
        self.l.drain(..n);
        self.r.drain(..n);
        self
    }
    pub fn truncate(&mut self, samples: usize) {
        if samples < self.len() {
            self.l.truncate(samples);
            self.r.truncate(samples);
            self.fade(false, true);
        }
    }
    /// 10 ms at either end. Sound cut off in mid-note has a click there, which in a quiet treble
    /// measures up to 30 dB louder than the sound itself.
    pub fn fade(&mut self, start: bool, end: bool) {
        let n = ((0.01 * self.sr) as usize).min(self.len() / 2);
        let last = self.len().saturating_sub(1);
        for i in 0..n {
            let g = 0.5 - 0.5 * (std::f32::consts::PI * i as f32 / n as f32).cos();
            for x in [&mut self.l, &mut self.r] {
                x[i] *= if start { g } else { 1.0 };
                x[last - i] *= if end { g } else { 1.0 };
            }
        }
    }
    pub fn report(&self) -> ct_analysis::Report {
        ct_analysis::analyse(&self.l, &self.r, self.sr)
    }
}

pub struct Rendered {
    /// Same length as the input, with the plugin's latency removed.
    pub audio: Audio,
    /// Notes a MIDI plugin sent, at absolute sample positions.
    pub notes: Vec<Timed>,
    /// Mean, lowest and highest reading of each of the plugin's meters.
    pub meters: Vec<[f32; 3]>,
}

/// Settings nobody touched yet.
pub fn defaults(def: &PluginDef) -> Sound {
    Sound { knobs: def.params.iter().map(|s| s.to_norm(s.default)).collect(), movement: Movement::default() }
}

pub fn latency(def: &PluginDef, knobs: &[f32], sr: f32) -> usize {
    let mut p = (def.new)();
    p.prepare(sr);
    p.latency_for(&|i| def.params[i].to_plain(knobs[i]))
}

/// Sets up a private instance. The camera rests, or a render would depend on who is in the room.
fn load(shared: &Shared, sound: &Sound) {
    for (i, &n) in sound.knobs.iter().enumerate() {
        shared.store_norm(i, n);
    }
    let mut m = sound.movement;
    for r in m.routes.iter_mut().filter(|r| matches!(r.source, Source::Camera(_))) {
        *r = Route { source: Source::None, param: 0, depth: 0.0 };
    }
    shared.set_movement(m);
}

/// Render `input` (silence for instruments) and `notes`, sorted by position. Starts from a freshly
/// reset plugin at the first beat of the song, so equal arguments give equal results. `None` if `go` said to stop.
pub fn render(def: &'static PluginDef, sound: &Sound, input: &Audio, notes: &[Timed], bpm: f32, go: &dyn Fn() -> bool) -> Option<Rendered> {
    render_at(def, sound, input, notes, Timing { bpm, bar: 4., frames: 512 }, go)
}

/// Keep timing identical for all candidates, even if the user starts a new
/// transport section or changes their interface during the comparison.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Timing {
    pub bpm: f32,
    pub bar: f32,
    pub frames: usize,
}
impl Timing {
    pub fn capture(sh: &Shared) -> Self {
        let local = sh.clock.local();
        let frames = sh.clock.frames.load(std::sync::atomic::Ordering::Relaxed) as usize;
        Self {
            bpm: local.map_or_else(|| sh.clock.host_bpm().unwrap_or_else(|| sh.viz.bpm.get()), |t| t.bpm),
            bar: local.map_or_else(|| sh.clock.host_meter().map_or_else(|| sh.clock.beats_per_bar.get(),
                |(n,d)| n as f32 * 4. / d as f32), |t| t.beats_per_bar() as f32),
            frames: if frames == 0 { 512 } else { frames },
        }
    }
}

pub(crate) fn render_at(def: &'static PluginDef, sound: &Sound, input: &Audio, notes: &[Timed], time: Timing, go: &dyn Fn() -> bool) -> Option<Rendered> {
    let Timing { bpm, bar, frames } = time;
    let shared = Arc::new(Shared::new(def.params));
    load(&shared, sound);
    let mut engine = Engine::new(def, shared.clone());
    engine.prepare(input.sr);
    let lat = engine.latency();
    let mut out = input.clone();
    out.l.resize(input.len() + lat, 0.0);
    out.r.resize(input.len() + lat, 0.0);
    let mut transport = Transport { playing: true, bpm: bpm as f64, beats_per_bar: bar as f64, ..Default::default() };
    let (mut sent, mut all) = (Vec::with_capacity(4096), vec![]);
    let mut meters = vec![[0.0, f32::MAX, f32::MIN]; def.meters.len()];
    let blocks = out.len().div_ceil(frames).max(1) as f32;
    let (mut pos, mut next) = (0, 0);
    while pos < out.len() {
        if !go() {
            return None;
        }
        let n = frames.min(out.len() - pos);
        let mut events = vec![];
        while let Some(t) = notes.get(next).filter(|t| (t.at as usize) < pos + n) {
            events.push(Timed { at: t.at - pos as u32, note: t.note });
            next += 1;
        }
        sent.clear();
        engine.process(&mut out.l[pos..pos + n], &mut out.r[pos..pos + n], None, &events, transport, &mut sent);
        all.extend(sent.iter().map(|t| Timed { at: t.at + pos as u32, note: t.note }));
        for (m, spec) in meters.iter_mut().zip(def.meters) {
            let x = shared.viz.get(spec.slot);
            *m = [m[0] + x / blocks, m[1].min(x), m[2].max(x)];
        }
        transport.beat += n as f64 * bpm as f64 / 60.0 / input.sr as f64;
        pos += n;
    }
    Some(Rendered { audio: out.skip(lat), notes: all, meters })
}

// ---- notes -------------------------------------------------------------------------------------

/// "C3" or "F#2" (C3 is middle C, as in Ableton Live), or a MIDI number.
pub fn parse_key(t: &str) -> Option<u8> {
    if let Ok(n) = t.parse::<u8>() {
        return (n < 128).then_some(n);
    }
    let mut c = t.chars();
    let base = match c.next()?.to_ascii_uppercase() {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = c.as_str();
    let (shift, octave) = match rest.chars().next()? {
        '#' => (1, &rest[1..]),
        'b' => (-1, &rest[1..]),
        _ => (0, rest),
    };
    let key = base + shift + 12 * (octave.parse::<i32>().ok().filter(|o| (-2..=8).contains(o))? + 2);
    u8::try_from(key).ok().filter(|k| *k < 128)
}

/// "C3@0:1 E3@0.5:1:90": key, start in beats, length in beats and an optional velocity of 1 to 127.
pub fn parse_notes(text: &str, bpm: f32, sr: f32) -> Result<Vec<Timed>, Error> {
    let bad = |t: &str| {
        Error::new(
            "bad_notes",
            format!("Cannot read the note \"{}\". Write KEY@START:LENGTH[:VELOCITY] in beats, for example \"C3@0:1 E3@0.5:1:90\". C3 is middle C (60).", crate::clean(t, 40)),
        )
    };
    let mut out = vec![];
    for t in text.split([' ', ',', '\n']).filter(|t| !t.is_empty()) {
        let one = || {
            let (key, rest) = t.split_once('@')?;
            let mut n = rest.split(':').map(|x| x.parse::<f32>().ok().filter(|v| v.is_finite()));
            let (start, len, vel) = (n.next()??, n.next()??, n.next().unwrap_or(Some(100.0))?);
            let ok = start >= 0.0 && len > 0.0 && (1.0..=127.0).contains(&vel) && n.next().is_none() && start + len <= 4096.0;
            ok.then_some((parse_key(key)?, start, len, vel / 127.0))
        };
        let (key, start, len, vel) = one().ok_or_else(|| bad(t))?;
        let at = |beat: f32| (beat as f64 * 60.0 / bpm as f64 * sr as f64).round() as u32;
        out.push(Timed { at: at(start), note: Note::On { key, vel, ch: 0 } });
        out.push(Timed { at: at(start + len), note: Note::Off { key, vel: 0.5, ch: 0 } });
    }
    if out.is_empty() || out.len() > 4096 {
        return Err(bad(text));
    }
    // Releases first, so a repeated key is not cut off by its predecessor.
    out.sort_by_key(|t| (t.at, matches!(t.note, Note::On { .. })));
    Ok(out)
}

/// Something suitable to play when nobody said what: a beat for drums, otherwise two chords over a
/// bass note. Eight beats long.
pub fn default_notes(def: &PluginDef) -> &'static str {
    if def.family == Family::Drum {
        "C1@0:0.25 F#1@0:0.25:70 F#1@0.5:0.25:50 D1@1:0.25 F#1@1:0.25:70 F#1@1.5:0.25:50 C1@2:0.25 F#1@2:0.25:70 C1@2.5:0.25:80 \
         D1@3:0.25 F#1@3:0.25:70 A#1@3.5:0.25:80 C1@4:0.25 F#1@4:0.25:70 F#1@4.5:0.25:50 D1@5:0.25 F#1@5:0.25:70 C1@5.5:0.25:80 \
         C1@6:0.25 F#1@6:0.25:70 D1@7:0.25 A#1@7:0.5:80"
    } else {
        "C2@0:3.5 C3@0:1.5 E3@0:1.5 G3@0:1.5 C3@2:1.5:80 E3@2:1.5:80 G3@2:1.5:80 \
         A1@4:3.5 A2@4:1.5 C3@4:1.5 E3@4:1.5 A2@6:1.5:80 C3@6:1.5:80 E3@6:1.5:80"
    }
}

// ---- test sounds -------------------------------------------------------------------------------

pub const SOURCES: &[(&str, &str)] = &[
    ("drum_loop", "kick, snare and hats at the chosen tempo"),
    ("bass_loop", "a plucked bass line"),
    ("chord", "sustained, wide four-note chord"),
    ("pink", "stereo pink noise: every octave equally loud"),
    ("sweep", "sine from 20 Hz to 20 kHz"),
    ("sine_1k", "1 kHz sine at -12 dBFS"),
    ("impulse", "one full-scale sample"),
];

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// A built-in test sound. All but the impulse and the sines peak at -6 dBFS.
pub fn source(name: &str, secs: f32, sr: f32, bpm: f32) -> Option<Audio> {
    let n = (secs * sr) as usize;
    let beat = 60.0 / bpm;
    let mut rng = Rng(0x2545_F491);
    let mut make = |f: &mut dyn FnMut(f32, &mut Rng) -> [f32; 2]| {
        let (l, r) = (0..n).map(|i| f(i as f32 / sr, &mut rng)).map(|[a, b]| (a, b)).unzip();
        Audio { l, r, sr }
    };
    let sine = |phase: f32| (TAU * phase.fract()).sin();
    let faded = |mut a: Audio| {
        a.fade(false, true);
        a
    };
    let mut a = match name {
        "impulse" => {
            let mut a = Audio::silence(secs, sr);
            if n > 0 {
                (a.l[0], a.r[0]) = (1.0, 1.0);
            }
            return Some(a);
        }
        "sine_1k" => return Some(faded(make(&mut |t, _| [0.25 * sine(1000.0 * t); 2]))),
        "sweep" => {
            let k = 1000f32.ln();
            return Some(faded(make(&mut |t, _| {
                let x = t / secs;
                [0.5 * (TAU as f64 * 20.0 * secs as f64 / k as f64 * ((k * x) as f64).exp_m1()).sin() as f32; 2]
            })));
        }
        "pink" => {
            // Paul Kellet's filter, one state per channel.
            let mut z = [[0.0f32; 3]; 2];
            make(&mut |_, rng| {
                std::array::from_fn(|c| {
                    let w = rng.next();
                    let z = &mut z[c];
                    z[0] = 0.99765 * z[0] + w * 0.099_046;
                    z[1] = 0.963 * z[1] + w * 0.296_516_4;
                    z[2] = 0.57 * z[2] + w * 1.052_691_3;
                    z[0] + z[1] + z[2] + w * 0.1848
                })
            })
        }
        "drum_loop" => {
            let mut last = [0.0f32; 2];
            make(&mut |t, rng| {
                let b = t / beat;
                let since = |at: f32, every: f32| (b - at).rem_euclid(every) * beat;
                let k = since(0.0, 2.0).min(since(2.5, 4.0));
                let s = since(1.0, 2.0);
                let h = since(0.0, 0.5);
                let started = |at: f32| (b >= at) as u8 as f32;
                let kick = sine(48.0 * k + 5.0 * (1.0 - (-k * 28.0).exp())) * (-k * 8.0).exp();
                let snare = 0.5 * sine(190.0 * s) * (-s * 22.0).exp();
                std::array::from_fn(|c| {
                    let w = rng.next();
                    let high = w - last[c];
                    last[c] = w;
                    kick + started(1.0) * (snare + 0.45 * w * (-s * 16.0).exp()) + 0.16 * high * (-h * 55.0).exp()
                })
            })
        }
        "bass_loop" => {
            const LINE: [f32; 8] = [55.0, 55.0, 82.41, 55.0, 65.41, 65.41, 98.0, 73.42];
            make(&mut |t, _| {
                let step = t / beat * 2.0;
                let (f, x) = (LINE[step as usize % 8], step.fract() * beat * 0.5);
                let v: f32 = (1..=8).map(|h| sine(f * h as f32 * x) / h as f32 * (-x * (3.0 + 2.5 * h as f32)).exp()).sum();
                let edges = (1.0 - (-x * 800.0).exp()) * ((beat * 0.5 - x) * 200.0).min(1.0);
                [v * edges; 2]
            })
        }
        "chord" => make(&mut |t, _| {
            let fade = (t * 8.0).min(1.0);
            [1.0, 1.0035].map(|d| {
                [110.0, 220.0, 277.18, 329.63, 440.0f32]
                    .iter()
                    .map(|f| (1..=6).map(|h| sine(f * d * h as f32 * t) / (h * h) as f32).sum::<f32>())
                    .sum::<f32>()
                    * fade
            })
        }),
        _ => return None,
    };
    let g = 0.5 / a.peak().max(1e-9);
    a.l.iter_mut().chain(&mut a.r).for_each(|x| *x *= g);
    Some(faded(a))
}

/// Which input suits a plugin when nobody chose one.
pub fn default_source(def: &PluginDef) -> &'static str {
    match (def.kind, def.family) {
        (Kind::Effect, Family::Dynamics | Family::Utility) => "drum_loop",
        (Kind::Effect, Family::Tone) => "pink",
        (Kind::Effect, _) => "chord",
        _ => "notes",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bass line has almost no treble. Starting to record in mid-note must not add any.
    #[test]
    fn where_a_recording_starts_does_not_change_its_tone() {
        let line = source("bass_loop", 8.0, 48_000.0, 120.0).unwrap();
        let treble = |start: usize, fade: bool| {
            let mut a = line.clone().skip(start);
            a.truncate(4 * 48_000);
            a.fade(fade, false);
            a.report().bands[7].db.unwrap()
        };
        let whole = treble(0, false);
        assert!(treble(6000, false) > whole + 20.0, "the problem");
        for start in [6000, 7000, 9000, 11_900] {
            assert!((treble(start, true) - whole).abs() < 1.0, "from sample {start}: {} dB, not {whole}", treble(start, true));
        }
    }

    #[test]
    fn notes_read_as_written() {
        let n = parse_notes("C3@0:1 F#1@0.5:0.25:127, Bb-1@1:1", 60.0, 1000.0).unwrap();
        let on: Vec<(u32, u8)> = n.iter().filter_map(|t| if let Note::On { key, .. } = t.note { Some((t.at, key)) } else { None }).collect();
        assert_eq!(on, [(0, 60), (500, 42), (1000, 22)]);
        for bad in ["", "C3", "C3@0", "C3@-1:1", "C3@0:0", "C3@0:1:0", "H3@0:1", "C9@0:1", "C3@0:1:2:3", "C3@NaN:1", "G#8@0:1"] {
            assert_eq!(parse_notes(bad, 120.0, 48_000.0).err().map(|e| e.code), Some("bad_notes".into()), "{bad}");
        }
    }
}
