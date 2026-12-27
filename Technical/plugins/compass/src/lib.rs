//! Compass: a map with a sound in every corner. Each note walks its own path across it.

mod pool;
mod view;
pub mod waves;

use ct_core::*;
use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::osc::WavetableOsc;
use ct_dsp::reverb::Plate;
use ct_dsp::synth::{Adsr, StartKind, VoiceEvent};
use ct_dsp::util::{Rng, midi_to_hz, sin_turns};
use ct_ui::Plugin;
use pool::{Pool, VOICES};

params! {
    X = P::pct("x", "West to east", 0.24).desc("Where notes begin, from the plain sounds in the west to the colourful ones in the east. The same as dragging the big point sideways.");
    Y = P::pct("y", "South to north", 0.42).desc("Where notes begin, from the mellow sounds in the south to the bright ones in the north. The same as dragging the big point up and down.");
    SET = P::choice("waves", "Waves", waves::SETS, 0).desc("The four sounds in the corners. South is always mellow and north bright, so your movements keep their meaning.");
    PATH = P::pct("path", "Path size", 0.6).desc("How much of the drawn path each note walks. At 0 % notes stand still where you put the big point.");
    TIME = P::skew("path_time", "Path time", 100.0, 30_000.0, 3000.0, 5000.0).unit(Unit::Ms).desc("How long one walk along the path takes. Under a second it becomes a rhythm, above ten a slow drift.");
    CUTOFF = P::hz("cutoff", "Brightness", 80.0, 18_000.0, 3000.0).desc("Low-pass filter over everything. Playing harder opens it further.");
    DETUNE = P::skew("detune", "Detune", 0.0, 50.0, 12.0, 8.0).unit(Unit::Cents).desc("Spreads the oscillators left and right of the note, for width and slow beating. Zero is exact and mono.");
    RELEASE = P::skew("release", "Release", 10.0, 8000.0, 700.0, 700.0).unit(Unit::Ms).desc("How long a note takes to die away after you let go.");
    SW = P::choice("sw_wave", "South-west", waves::CHOICES, 0).group("Corners").desc("Sound of the mellow, plain corner. Leave it on From set, or choose your own.");
    SE = P::choice("se_wave", "South-east", waves::CHOICES, 0).group("Corners").desc("Sound of the mellow, colourful corner. Leave it on From set, or choose your own.");
    NW = P::choice("nw_wave", "North-west", waves::CHOICES, 0).group("Corners").desc("Sound of the bright, plain corner. Leave it on From set, or choose your own.");
    NE = P::choice("ne_wave", "North-east", waves::CHOICES, 0).group("Corners").desc("Sound of the bright, colourful corner. Leave it on From set, or choose your own.");
    SW_TUNE = P::int("sw_tune", "SW tune", -24, 24, 0).unit(Unit::Semi).group("Corners").desc("Moves the south-west corner up or down in semitones, on top of the set's own tuning.");
    SE_TUNE = P::int("se_tune", "SE tune", -24, 24, 0).unit(Unit::Semi).group("Corners").desc("Moves the south-east corner up or down in semitones, on top of the set's own tuning.");
    NW_TUNE = P::int("nw_tune", "NW tune", -24, 24, 0).unit(Unit::Semi).group("Corners").desc("Moves the north-west corner up or down in semitones, on top of the set's own tuning.");
    NE_TUNE = P::int("ne_tune", "NE tune", -24, 24, 0).unit(Unit::Semi).group("Corners").desc("Moves the north-east corner up or down in semitones, on top of the set's own tuning.");
    MODE = P::choice("path_mode", "Path mode", &["Loop", "There and back", "Once"], 0).group("Path").desc("Loop walks round and round, There and back turns at the end, Once walks to the last point and stays there.");
    SYNC = P::toggle("path_sync", "In time", false).group("Path").desc("Rounds Path time to a note length of the song, an eighth to eight bars, and lets all notes walk together with the beat. Once still starts with each note.");
    WANDER = P::pct("wander", "Wander", 0.15).group("Path").desc("Lets every voice stray a little from the path on its own, so repeated notes are never quite alike.");
    PRESS_TO = P::choice("press_to", "Press to", &["North", "Brightness", "Vibrato", "Swell", "Path speed"], 0).group("Touch").desc("What pushing harder on a held pad does. North pushes that note towards the bright corners.");
    PRESS = P::bipolar("press", "Press depth", 0.55).group("Touch").desc("How strongly pressure acts. Negative values turn it around, so that North becomes south.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["East", "Brightness", "Path size", "Detune"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE). With East, one finger steers the note over the whole map.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.5).group("Touch").desc("How strongly the finger's position acts.");
    VEL = P::pct("velocity", "Velocity", 0.6).group("Touch").desc("How much playing harder makes notes louder, opens the filter and starts them further north.");
    ATTACK = P::skew("attack", "Attack", 1.0, 4000.0, 120.0, 9.0).unit(Unit::Ms).group("Sound").desc("How long a note takes to reach full level.");
    DECAY = P::skew("decay", "Decay", 20.0, 8000.0, 900.0, 1800.0).unit(Unit::Ms).group("Sound").desc("How long a held note takes to settle to its sustain level. The filter settles in under half that time.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.6).group("Sound").desc("Level of a held note after the decay. Zero makes plucks.");
    RESO = P::pct("resonance", "Resonance", 0.12).group("Sound").desc("Emphasis at the filter's edge. Above half it starts to whistle.");
    FENV = P::lin("filter_env", "Filter pluck", -48.0, 48.0, 19.0).unit(Unit::Semi).group("Sound").desc("How far each note opens the filter at its start, before it settles with the decay. Negative values make it swell open instead.");
    VMODE = P::choice("voices", "Voices", &["Poly", "Mono", "Legato"], 0).group("Voice").desc("Poly plays eight notes. Mono plays one and restarts it. Legato slides between overlapping notes without a new attack.");
    GLIDE = P::skew("glide", "Glide", 0.0, 2000.0, 150.0, 0.0).unit(Unit::Ms).group("Voice").desc("Time to slide from the last note to the next.");
    SPACE = P::pct("space", "Space", 0.22).group("Voice").desc("A built-in plate reverb. Turn it off if you use one of your own.");
    LEVEL = P::db("level", "Level", -36.0, 12.0, 0.0).group("Voice").desc("Output level, to match this sound to the rest of the song.");
    P1X = P::bipolar("p1_x", "Point 1 east", 0.03).group("Path points").desc("First point of the path, measured east from where notes begin.");
    P1Y = P::bipolar("p1_y", "Point 1 north", 0.38).group("Path points").desc("First point of the path, measured north from where notes begin.");
    P2X = P::bipolar("p2_x", "Point 2 east", 0.36).group("Path points").desc("Second point of the path, measured east from where notes begin.");
    P2Y = P::bipolar("p2_y", "Point 2 north", 0.46).group("Path points").desc("Second point of the path, measured north from where notes begin.");
    P3X = P::bipolar("p3_x", "Point 3 east", 0.6).group("Path points").desc("Third point of the path, measured east from where notes begin.");
    P3Y = P::bipolar("p3_y", "Point 3 north", 0.08).group("Path points").desc("Third point of the path, measured north from where notes begin.");
    P4X = P::bipolar("p4_x", "Point 4 east", 0.31).group("Path points").desc("Last point of the path, measured east from where notes begin.");
    P4Y = P::bipolar("p4_y", "Point 4 north", -0.24).group("Path points").desc("Last point of the path, measured north from where notes begin.");
}

/// Slots: x, y and level of each voice, then these.
pub const SOUNDING: usize = 24;
pub const NEWEST_X: usize = 25;
pub const NEWEST_Y: usize = 26;
pub const WALK: usize = 27;
pub const LAP: usize = 28;

/// Offset from home after the share `t` (0..=1) of the walk: a smooth curve through all points,
/// closed when it loops.
pub fn along(pts: &[[f32; 2]; 5], t: f32, closed: bool) -> [f32; 2] {
    let segs = if closed { 5 } else { 4 };
    let s = t.clamp(0.0, 1.0) * segs as f32;
    let i = (s as usize).min(segs - 1);
    let u = s - i as f32;
    let at = |k: i32| pts[if closed { k.rem_euclid(5) } else { k.clamp(0, 4) } as usize];
    let i = i as i32;
    let p = [at(i - 1), at(i), at(i + 1), at(i + 2)];
    // Catmull-Rom through p1..p2.
    [0, 1].map(|c| {
        let [a, b, d, e] = [p[0][c], p[1][c], p[2][c], p[3][c]];
        b + 0.5 * u * (d - a + u * (2.0 * a - 5.0 * b + 4.0 * d - e + u * (3.0 * (b - d) + e - a)))
    })
}

/// Where on the walk a voice is after `laps` walks.
pub fn walk(mode: usize, laps: f64) -> f32 {
    match mode {
        0 => laps.fract() as f32,
        1 => {
            let t = (laps * 0.5).fract() as f32 * 2.0;
            let t = if t > 1.0 { 2.0 - t } else { t };
            t * t * (3.0 - 2.0 * t)
        }
        _ => laps.min(1.0) as f32,
    }
}

/// Seconds per walk, and its length in beats when rounded to the song.
pub fn lap_time(ms: f32, sync: bool, bpm: f64) -> (f64, Option<f64>) {
    let s = ms as f64 * 1e-3;
    if !sync {
        return (s, None);
    }
    let beats = (s * bpm / 60.0).log2().round().clamp(-1.0, 5.0).exp2();
    (beats * 60.0 / bpm, Some(beats))
}

/// Shares of the four corners (SW, SE, NW, NE) at a place on the map, scaled so that the loudness
/// stays about even: half way between adding amplitudes and adding powers.
pub fn weights(x: f32, y: f32) -> [f32; 4] {
    let w = [(1.0 - x) * (1.0 - y), x * (1.0 - y), (1.0 - x) * y, x * y];
    let k = w.iter().map(|v| v * v).sum::<f32>().sqrt().sqrt().recip();
    w.map(|v| v * k)
}

struct Voice {
    osc: [[WavetableOsc; 4]; 2],
    amp: Adsr,
    filt: [[Svf; 2]; 2],
    pluck: f32,
    vel: f32,
    laps: f64,
    pos: [f32; 2],
    w: [f32; 4],
    gain: f32,
    cut: f32,
    vib: f32,
    stray: [f32; 4],
    stray_rate: [f32; 4],
    /// The position must jump, not glide, in the first chunk.
    fresh: bool,
}

struct Compass {
    sr: f32,
    pool: Pool,
    voices: [Voice; VOICES],
    tables: &'static [ct_dsp::osc::Wavetable],
    /// Wave in each corner, the one before it, and how far the change has come.
    wave: [usize; 4],
    old: [usize; 4],
    swap: f32,
    newest: usize,
    plate: Plate,
    /// Samples since the last voice ended; the reverb is skipped once it has rung out.
    idle: f32,
}

const PLATE_S: f32 = 2.2;

impl Compass {
    fn new() -> Self {
        let mut rng = Rng::new(0x636F_6D70);
        Self {
            sr: 48_000.0,
            pool: Pool::new(),
            voices: std::array::from_fn(|_| Voice {
                osc: std::array::from_fn(|_| std::array::from_fn(|_| WavetableOsc::new())),
                amp: Adsr::new(),
                filt: std::array::from_fn(|_| std::array::from_fn(|_| Svf::new())),
                pluck: 0.0,
                vel: 0.0,
                laps: 0.0,
                pos: [0.0; 2],
                w: [0.0; 4],
                gain: 0.0,
                cut: 1000.0,
                vib: 0.0,
                stray: std::array::from_fn(|_| rng.uniform()),
                stray_rate: std::array::from_fn(|k| rng.range(0.07, 0.16) * if k % 2 == 0 { 1.0 } else { 2.3 }),
                fresh: true,
            }),
            tables: waves::tables(),
            wave: [0; 4],
            old: [0; 4],
            swap: 1.0,
            newest: 0,
            plate: Plate::new(),
            idle: f32::MAX,
        }
    }
}

impl Processor for Compass {
    fn prepare(&mut self, sr: f32) {
        *self = Self::new();
        self.sr = sr;
        self.pool.prepare(sr);
        for v in &mut self.voices {
            v.osc.iter_mut().flatten().for_each(|o| o.prepare(sr));
            v.filt.iter_mut().flatten().for_each(|f| f.prepare(sr));
            v.amp.prepare(sr);
        }
        self.plate.prepare(sr);
        self.plate.set(PLATE_S, 14.0, 9000.0, 4500.0, 0.5);
    }
    fn reset(&mut self) {
        self.pool.prepare(self.sr);
        for v in &mut self.voices {
            v.amp.reset();
            v.osc.iter_mut().flatten().for_each(|o| o.reset());
        }
        self.plate.reset();
        self.plate.set(PLATE_S, 14.0, 9000.0, 4500.0, 0.5);
        (self.idle, self.swap) = (f32::MAX, 1.0);
    }
    fn tail(&self) -> f32 {
        10.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (n, sr) = (c.n, self.sr);
        let secs = n as f32 / sr;
        self.pool.set_mode(c.choice(VMODE), c.get(GLIDE));
        let (voices, newest) = (&mut self.voices, &mut self.newest);
        self.pool.begin(c.notes, n, sr, |e| match e {
            VoiceEvent::Start { voice, velocity, kind, .. } => {
                let v = &mut voices[voice];
                *newest = voice;
                if kind == StartKind::Legato {
                    return;
                }
                if kind == StartKind::Fresh {
                    v.osc.iter_mut().flatten().for_each(|o| o.reset());
                    v.filt.iter_mut().flatten().for_each(|f| f.reset());
                    v.amp.reset();
                    v.fresh = true;
                    v.vib = 0.0;
                }
                (v.vel, v.laps, v.pluck) = (velocity, 0.0, 1.0);
                v.amp.trigger();
            }
            VoiceEvent::Release { voice } => voices[voice].amp.release(),
        });

        // The four corners. A new wave fades in over 20 ms; tuning may jump, the phase does not.
        let set = c.choice(SET);
        let corner: [(usize, f32); 4] = std::array::from_fn(|k| waves::corner(set, k, c.choice(SW + k), c.get(SW_TUNE + k)));
        if self.swap >= 1.0 {
            self.old = self.wave;
            self.wave = corner.map(|k| k.0);
            if self.old != self.wave {
                self.swap = 0.0;
            }
        }
        let swap = (self.swap, (self.swap + secs / 0.02).min(1.0));
        self.swap = swap.1;

        // The walk.
        let (lap, beats) = lap_time(c.get(TIME), c.on(SYNC), c.transport.bpm);
        let mode = c.choice(MODE);
        let mut pts = [[0.0; 2]; 5];
        for k in 0..4 {
            pts[k + 1] = [c.get(P1X + 2 * k), c.get(P1Y + 2 * k)];
        }

        let to = |i: usize, k: usize, v: f32| if c.choice(i) == k { v } else { 0.0 };
        let glide = |ms: f32| 1.0 - (-1000.0 * secs / ms).exp();
        let (settle, fall) = (glide(9.0), (-6.9 * 1000.0 * secs / (0.4 * c.get(DECAY))).exp());
        let release = if self.pool.choke { 12.0 } else { c.get(RELEASE) };
        let reso = c.get(RESO);
        let q = [0.541, 1.307 * 7f32.powf(reso)];
        let mut sounding = 0;
        let ratio: [f32; 4] = std::array::from_fn(|k| 2f32.powf(corner[k].1 / 12.0));

        for (i, v) in self.voices.iter_mut().enumerate() {
            if !self.pool.va.is_active(i) {
                c.viz.set(i * 3 + 2, 0.0);
                continue;
            }
            sounding += 1;
            let f = self.pool.finger[i];
            let (press, slide) = (f.pressure * c.get(PRESS), f.slide * c.get(SLIDE));

            // Place on the map.
            v.laps += secs as f64 / lap * 4f64.powf(to(PRESS_TO, 4, press) as f64 * 1.5);
            let laps = if beats.is_some() && mode != 2 { c.transport.beat.max(0.0) / beats.unwrap_or(1.0) } else { v.laps };
            let t = walk(mode, laps);
            let off = along(&pts, t, mode == 0);
            let size = (c.get(PATH) + to(SLIDE_TO, 2, slide)).clamp(0.0, 1.0);
            for (p, r) in v.stray.iter_mut().zip(v.stray_rate) {
                *p = (*p + r * secs).fract();
            }
            let stray = [0, 2].map(|k| 0.16 * c.get(WANDER) * (sin_turns(v.stray[k]) + 0.6 * sin_turns(v.stray[k + 1])));
            let want = [
                (c.get(X) + size * off[0] + stray[0] + to(SLIDE_TO, 0, slide)).clamp(0.0, 1.0),
                (c.get(Y) + size * off[1] + stray[1] + 0.7 * c.get(VEL) * (v.vel - 0.8) + to(PRESS_TO, 0, press)).clamp(0.0, 1.0),
            ];
            for k in 0..2 {
                v.pos[k] = if v.fresh { want[k] } else { v.pos[k] + (want[k] - v.pos[k]) * settle };
            }
            let w = weights(v.pos[0], v.pos[1]);

            // Pitch.
            let shake = 0.6 * to(PRESS_TO, 2, press.abs()) + 0.35 * self.pool.touch.wheel;
            v.vib = (v.vib + 5.4 * secs).fract();
            let pitch = self.pool.pitch[i] + shake * sin_turns(v.vib);
            let hz = midi_to_hz(pitch);
            let cents = (c.get(DETUNE) + to(SLIDE_TO, 3, slide) * 40.0).max(0.0);
            for (side, osc) in v.osc.iter_mut().enumerate() {
                for (k, o) in osc.iter_mut().enumerate() {
                    // Every corner leans by its own amount, so mixtures beat slowly inside too.
                    let lean = [1.0, -0.83, 0.91, -1.12][k] * if side == 0 { 1.0 } else { -1.0 };
                    o.set_freq(hz * ratio[k] * (1.0 + lean * cents * 0.000_577_8));
                }
            }

            // Filter and level.
            v.pluck *= fall;
            let hard = c.get(VEL) * (v.vel - 0.8);
            let bright = to(PRESS_TO, 1, press) + to(SLIDE_TO, 1, slide);
            let octaves = (pitch - 60.0) / 12.0 * 0.4 + c.get(FENV) / 12.0 * v.pluck + 3.2 * hard + 4.0 * bright;
            let cut = (c.get(CUTOFF) * octaves.exp2()).clamp(30.0, 0.46 * sr);
            let from = if v.fresh { cut } else { v.cut };
            let mut swell = 1.0;
            if c.choice(PRESS_TO) == 3 {
                let d = c.get(PRESS).abs();
                let p = if c.get(PRESS) < 0.0 { 1.0 - f.pressure } else { f.pressure };
                // Never quite silent, so that an unpressed note can be found.
                swell = 1.0 - d + d * (0.05 + p.powf(1.4) * 1.25);
            }
            let g1 = (1.0 + 1.25 * hard).max(0.05) * swell;
            let g0 = if v.fresh { g1 } else { v.gain };
            let w0 = if v.fresh { w } else { v.w };
            (v.gain, v.cut, v.w, v.fresh) = (g1, cut, w, false);
            v.amp.set(c.get(ATTACK), c.get(DECAY), c.get(SUSTAIN), release);

            let (fade0, fade1) = self.pool.fade[i];
            let step = 1.0 / n as f32;
            let mut s = 0;
            while s < n {
                // The filter follows its envelope eight samples at a time.
                let e = (s + 8).min(n);
                let hz = from * (cut / from).powf(e as f32 * step);
                for side in &mut v.filt {
                    side[0].set(SvfMode::Lowpass, hz, q[0], 0.0);
                    side[1].set(SvfMode::Lowpass, hz, q[1], 0.0);
                }
                for j in s..e {
                    let t = (j + 1) as f32 * step;
                    let amp = v.amp.tick() * (g0 + (g1 - g0) * t) * (fade0 + (fade1 - fade0) * t) * 0.3;
                    let mut out = [0.0; 2];
                    for (side, osc) in v.osc.iter_mut().enumerate() {
                        let mut x = 0.0;
                        for (k, o) in osc.iter_mut().enumerate() {
                            let share = w0[k] + (w[k] - w0[k]) * t;
                            x += share
                                * if swap.0 < 1.0 {
                                    // A copy reads the wave that is leaving, at the same phase.
                                    let was = o.clone().tick(&self.tables[self.old[k]]);
                                    let now = o.tick(&self.tables[self.wave[k]]);
                                    was + (now - was) * (swap.0 + (swap.1 - swap.0) * t)
                                } else {
                                    o.tick(&self.tables[self.wave[k]])
                                };
                        }
                        let [a, b] = &mut v.filt[side];
                        out[side] = b.tick(a.tick(x)) * amp;
                    }
                    l[j] += out[0];
                    r[j] += out[1];
                }
                s = e;
            }
            c.viz.set(i * 3, v.pos[0]);
            c.viz.set(i * 3 + 1, v.pos[1]);
            c.viz.set(i * 3 + 2, v.amp.level() * g1);
            if !v.amp.is_active() {
                self.pool.va.voice_finished(i);
            }
            if i == self.newest {
                c.viz.set(NEWEST_X, v.pos[0]);
                c.viz.set(NEWEST_Y, v.pos[1]);
                c.viz.set(WALK, t);
            }
        }
        c.viz.set(SOUNDING, sounding as f32);
        c.viz.set(LAP, lap as f32);

        // Resonance raises the level; take half of it back.
        let tame = 1.0 / (1.0 + 0.8 * reso);
        self.idle = if sounding > 0 { 0.0 } else { self.idle + secs };
        let (mut level, mut space) = (c.ramp_db(LEVEL), c.ramp(SPACE));
        let ringing = self.idle < 2.0 * PLATE_S;
        for (l, r) in l.iter_mut().zip(r) {
            let (g, wet) = (level.tick(), space.tick());
            let (x, y) = (*l * tame, *r * tame);
            let (a, b) = if ringing { self.plate.tick(x, y) } else { (0.0, 0.0) };
            *l = (x + a * wet * 0.9) * g;
            *r = (y + b * wet * 0.9) * g;
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "compass",
        name: "Compass",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Four sounds in the corners, and a path between them",
        guide: "Use Compass for pads, keys and evolving tones that move without any set-up. Choose Waves first: it puts four sounds in the corners, always mellow in the south, bright in the north, plain in the west and colourful in the east. West to east and South to north say where a note begins; Path size and Path time say how far and how fast it wanders from there. Path size 0 holds still. For rhythm switch In time on and set Path time under a second. Brightness and Release finish the sound; Attack 1 ms with Sustain 0 gives plucks, Attack above 400 ms gives pads. Pressure pushes the held note north and finger position moves it east, so a pad works as a joystick for each note. Eight voices.",
        params: PARAMS,
        presets: &[
            Preset { name: "Slow weather", desc: "Wide pad that crosses the whole map in twelve seconds", values: &[("waves", 0.0), ("x", 0.2), ("y", 0.25), ("path", 0.95), ("path_time", 12_000.0), ("cutoff", 5200.0), ("detune", 13.0), ("release", 2200.0), ("attack", 650.0), ("sustain", 0.85), ("filter_env", -9.6), ("space", 0.4), ("wander", 0.35)] },
            Preset { name: "Morning keys", desc: "Clear glassy keys that mellow as they ring; plays chords and melodies", values: &[("waves", 3.0), ("x", 0.62), ("y", 0.62), ("path", 0.7), ("path_time", 1400.0), ("path_mode", 2.0), ("p1_x", -0.1), ("p1_y", -0.2), ("p2_x", -0.2), ("p2_y", -0.38), ("p3_x", -0.35), ("p3_y", -0.5), ("p4_x", -0.5), ("p4_y", -0.6), ("attack", 1.5), ("decay", 2600.0), ("sustain", 0.12), ("release", 900.0), ("detune", 5.0), ("cutoff", 7000.0), ("space", 0.25)] },
            Preset { name: "Sixteenth engine", desc: "Path runs in time and turns held chords into a pulse", values: &[("waves", 1.0), ("x", 0.08), ("y", 0.05), ("path", 1.0), ("path_time", 250.0), ("path_sync", 1.0), ("p1_x", 0.0), ("p1_y", 0.85), ("p2_x", 0.15), ("p2_y", 0.1), ("p3_x", 0.8), ("p3_y", 0.75), ("p4_x", 0.4), ("p4_y", 0.0), ("cutoff", 2400.0), ("resonance", 0.3), ("detune", 11.0), ("wander", 0.0), ("release", 260.0), ("sustain", 0.9), ("space", 0.12)] },
            Preset { name: "Pressed choir", desc: "Silent until you press: lean into the pads to bring voices in", values: &[("waves", 2.0), ("x", 0.45), ("y", 0.3), ("path", 0.5), ("path_time", 7000.0), ("press_to", 3.0), ("press", 1.0), ("slide_to", 0.0), ("slide", 0.5), ("attack", 30.0), ("sustain", 1.0), ("release", 1400.0), ("cutoff", 6500.0), ("filter_env", 0.0), ("detune", 16.0), ("space", 0.42)] },
            Preset { name: "Low road", desc: "Mono bass that bites when you press and slides between notes", values: &[("waves", 7.0), ("x", 0.35), ("y", 0.2), ("path", 0.45), ("path_time", 320.0), ("path_mode", 2.0), ("p1_x", 0.0), ("p1_y", 0.9), ("p2_x", 0.1), ("p2_y", 0.45), ("p3_x", 0.1), ("p3_y", 0.15), ("p4_x", 0.0), ("p4_y", 0.0), ("voices", 2.0), ("glide", 70.0), ("attack", 1.5), ("decay", 900.0), ("sustain", 0.7), ("release", 120.0), ("cutoff", 1100.0), ("resonance", 0.32), ("filter_env", 21.6), ("detune", 4.0), ("wander", 0.0), ("space", 0.0), ("level", 2.0)] },
            Preset { name: "Brass steps", desc: "Warm section that opens with velocity; good for stabs and slow chords", values: &[("waves", 8.0), ("x", 0.2), ("y", 0.55), ("path", 0.3), ("path_time", 2500.0), ("cutoff", 1500.0), ("resonance", 0.1), ("filter_env", 19.2), ("attack", 38.0), ("decay", 900.0), ("sustain", 0.75), ("release", 260.0), ("velocity", 0.95), ("detune", 12.0), ("press_to", 1.0), ("press", 0.5), ("space", 0.2)] },
            Preset { name: "Broken radio", desc: "Restless digital tones that jump between corners several times a second", values: &[("waves", 9.0), ("x", 0.5), ("y", 0.5), ("path", 1.0), ("path_time", 430.0), ("path_mode", 0.0), ("p1_x", 0.5), ("p1_y", 0.5), ("p2_x", -0.5), ("p2_y", 0.5), ("p3_x", 0.5), ("p3_y", -0.5), ("p4_x", -0.5), ("p4_y", -0.5), ("wander", 0.7), ("cutoff", 9000.0), ("resonance", 0.4), ("detune", 24.0), ("release", 300.0), ("press_to", 4.0), ("press", 0.8), ("space", 0.3), ("level", -2.0)] },
            Preset { name: "Metal rain", desc: "Short bright drops with a long tail, for arpeggios high up", values: &[("waves", 6.0), ("x", 0.75), ("y", 0.7), ("path", 0.8), ("path_time", 600.0), ("path_mode", 2.0), ("p1_x", -0.2), ("p1_y", 0.1), ("p2_x", -0.4), ("p2_y", -0.2), ("p3_x", -0.55), ("p3_y", -0.45), ("p4_x", -0.7), ("p4_y", -0.7), ("attack", 1.0), ("decay", 700.0), ("sustain", 0.0), ("release", 1100.0), ("cutoff", 8500.0), ("detune", 9.0), ("space", 0.6), ("wander", 0.4)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: SOUNDING, id: "voices", unit: "", desc: "Notes sounding now, 0 to 8." },
            MeterSpec { slot: NEWEST_X, id: "east", unit: "", desc: "Place of the newest note from west (0) to east (1)." },
            MeterSpec { slot: NEWEST_Y, id: "north", unit: "", desc: "Place of the newest note from south (0) to north (1)." },
            MeterSpec { slot: LAP, id: "path_seconds", unit: "s", desc: "Time one walk takes, after rounding to the song." },
        ],
        sidechain: false,
        new: || Box::new(Compass::new()),
    },
    hero: view::hero,
    hero_params: &[P1X..P4Y + 1],
};
