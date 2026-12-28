//! Joins the parts: keys drive the sequencer, the sequencer drives eight voices, then pressure
//! punches in and a little echo and room follow.

use crate::engines::{Dials, KIT as KIT_AT, Voice};
use crate::punch::{Press, Punch};
use crate::seq::{Out, Pattern, STEPS, Seq, snap};
use crate::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::reverb::Plate;
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_dsp::synth::{StartKind, VoiceAllocator, VoiceEvent};
use ct_dsp::util::{DcBlock, sin_turns};

const VOICES: usize = 8;
pub const RATES: [(f64, &str); 6] = [(1.0, "1/4"), (0.5, "1/8"), (1.0 / 3.0, "1/8 triplet"), (0.25, "1/16"), (1.0 / 6.0, "1/16 triplet"), (0.125, "1/32")];

/// A pad that is only held rests on the sensor, and a strike bounces on it. Pressure punches in above
/// this share of its range, and only once the strike is over.
pub const REST: f32 = 0.3;
const STRIKE_S: [f32; 2] = [0.10, 0.16];
/// How far a Swell is open for a latched pattern, which has no finger on it.
const NO_FINGER: f32 = 0.6;

struct Echo {
    line: [DelayLine; 2],
    time: f32,
    soft: [f32; 2],
}

pub struct Satchel {
    sr: f32,
    over: usize,
    seq: Seq,
    keys: VoiceAllocator<VOICES>,
    voices: Vec<Voice>,
    fingers: [Finger; VOICES],
    /// Played key behind each sounding note.
    from: [u8; 128],
    source: [u8; VOICES],
    gain: [f32; VOICES],
    touch: Touch,
    /// The hardest pressed finger, for the punch-ins, and the last one, for slide.
    push: f32,
    last: u8,
    slide: f32,
    held: [bool; 128],
    /// When each key went down, in samples since the start.
    struck: [u64; 128],
    clock: u64,
    /// Beat at which patterns begin: 0 in a song, the first key when the song is stopped.
    origin: f64,
    pedal: bool,
    was: usize,
    down: [Oversampler; 2],
    dc: [DcBlock; 2],
    bus: [[f32; 64]; 2],
    punch: Punch,
    echo: Echo,
    plate: Plate,
    space: bool,
}

impl Satchel {
    pub fn new() -> Self {
        Self {
            sr: 48_000.0,
            over: 2,
            seq: Seq::new(),
            keys: VoiceAllocator::new(),
            voices: (0..VOICES).map(|k| Voice::new(k as u64 + 11)).collect(),
            fingers: [Finger::default(); VOICES],
            from: std::array::from_fn(|k| k as u8),
            source: [60; VOICES],
            gain: [0.0; VOICES],
            touch: Touch::default(),
            push: 0.0,
            last: 60,
            slide: 0.0,
            held: [false; 128],
            struck: [0; 128],
            clock: 0,
            origin: 0.0,
            pedal: false,
            was: 1,
            down: [Oversampler::new(), Oversampler::new()],
            dc: [DcBlock::new(), DcBlock::new()],
            bus: [[0.0; 64]; 2],
            punch: Punch::new(),
            echo: Echo { line: [DelayLine::new(), DelayLine::new()], time: 0.0, soft: [0.0; 2] },
            plate: Plate::new(),
            space: false,
        }
    }
    fn pattern(c: &Ctx, slide: f32) -> Pattern {
        let kit = c.choice(ENGINE) == KIT_AT;
        // Drums have names, not intervals: no scale may swap them.
        let scale = if kit { 0 } else { c.choice(SCALE) };
        let ratchet = if c.choice(SLIDE_TO) == 2 { 1 + ((slide * c.get(SLIDE).abs() * 2.0).min(1.0) * 3.0).round() as u32 } else { 1 };
        Pattern {
            pitch: std::array::from_fn(|k| snap(c.int(PITCH_1 + k), scale)),
            gate: std::array::from_fn(|k| c.get(GATE_1 + k)),
            accent: std::array::from_fn(|k| c.get(ACCENT_1 + k)),
            length: c.int(LENGTH).clamp(1, STEPS as i32) as usize,
            beats: RATES[c.choice(RATE).min(5)].0,
            swing: c.get(SWING) as f64,
            repeats: ratchet,
            kit,
        }
    }
    /// Sound from sample `a` to `b` of this chunk.
    #[allow(clippy::too_many_arguments)]
    fn render(&mut self, c: &Ctx, d: &Dials, swell: f32, vibrato: f32, a: usize, b: usize) {
        if a == b {
            return;
        }
        let patterned = c.choice(MODE) > 0;
        while let Some(e) = self.keys.next_event() {
            match e {
                VoiceEvent::Start { voice, note, velocity, kind } => {
                    let key = self.from[note as usize];
                    self.source[voice] = key;
                    self.fingers[voice].start(&self.touch, key);
                    if patterned {
                        // The finger was there before the step, so the step does not fade in.
                        self.fingers[voice].pressure = if self.held[key as usize & 127] { self.touch.pressure(key) } else { NO_FINGER };
                    }
                    // A pattern of drums is tuned by the key: C as they are, up to six semitones either way.
                    let above = (key % 12) as f32;
                    let tune = if patterned { if above > 6.0 { above - 12.0 } else { above } } else { 0.0 };
                    self.voices[voice].start(c.choice(ENGINE), note, velocity, d, kind == StartKind::Fresh, tune);
                    if kind == StartKind::Fresh {
                        self.gain[voice] = -1.0;
                    }
                }
                VoiceEvent::Release { voice } => self.voices[voice].release(),
            }
        }
        // Allocator gains (fades of stolen voices) move over the stretch.
        let faded: [f32; VOICES] = std::array::from_fn(|k| self.keys.gain(k));
        (a..b).for_each(|_| self.keys.tick());
        // A gain that grew means that a stolen voice was handed over inside this stretch. Its new note starts with the
        // next one, so the old one only has to finish fading, and the voice is not free.
        let handed: [bool; VOICES] = std::array::from_fn(|k| self.keys.gain(k) > faded[k]);
        let (from, to) = (a * self.over, b * self.over);
        for (k, v) in self.voices.iter_mut().enumerate() {
            if v.is_silent() {
                if self.keys.is_active(k) && !handed[k] {
                    self.keys.voice_finished(k);
                }
                continue;
            }
            let key = self.source[k];
            let f = &mut self.fingers[k];
            f.follow(&self.touch, key, self.held[key as usize & 127], b - a, self.sr);
            let p = f.pressure;
            // Once the finger is up, a ringing note keeps the level it had.
            let rise = 1.0 - 0.98 * swell + swell * 1.1 * p * (0.3 + 0.7 * p);
            let goal = if handed[k] { 0.0 } else { self.keys.gain(k) * rise };
            let start = if self.gain[k] < 0.0 { goal } else { self.gain[k] };
            self.gain[k] = goal;
            let (l, r) = self.bus.split_at_mut(1);
            v.render(d, f.bend + vibrato, [start, goal], &mut l[0][from..to], &mut r[0][from..to]);
            if v.is_silent() && !handed[k] {
                self.keys.voice_finished(k);
            }
        }
    }
}

impl Processor for Satchel {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.over = if sr > 80_000.0 { 1 } else { 2 };
        self.keys.prepare(sr);
        self.voices.iter_mut().for_each(|v| v.prepare(sr * self.over as f32));
        self.down.iter_mut().for_each(|d| d.prepare(sr, self.over, OversamplePhase::LowLatency));
        self.dc.iter_mut().for_each(|d| d.prepare(sr));
        self.punch.prepare(sr);
        self.echo.line.iter_mut().for_each(|d| d.prepare(sr, 2000.0));
        self.plate.prepare(sr);
        self.plate.set(1.9, 8.0, 9000.0, 5200.0, 0.5);
        self.reset();
    }
    fn reset(&mut self) {
        self.seq = Seq::new();
        self.keys.reset();
        self.voices.iter_mut().for_each(Voice::reset);
        self.touch.reset();
        self.held = [false; 128];
        (self.push, self.slide, self.pedal, self.space) = (0.0, 0.0, false, false);
        (self.struck, self.clock, self.origin) = ([0; 128], 0, 0.0);
        self.down.iter_mut().for_each(Oversampler::reset);
        self.dc.iter_mut().for_each(DcBlock::reset);
        self.punch.reset();
        self.echo.line.iter_mut().for_each(DelayLine::reset);
        (self.echo.time, self.echo.soft) = (0.0, [0.0; 2]);
        self.plate.reset();
    }
    fn latency(&self) -> usize {
        self.down[0].latency()
    }
    fn tail(&self) -> f32 {
        6.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (sr, n) = (self.sr, c.n);
        let mode = c.choice(MODE);
        let latch = mode == 2 || self.pedal;
        if mode != self.was {
            // Changing the mode ends what the old one started.
            self.seq.stop();
            self.keys.all_notes_off();
            self.was = mode;
        }
        if c.transport.playing {
            self.origin = 0.0;
        }
        for note in c.notes {
            self.touch.note(note);
            match *note {
                Note::On { key, vel, .. } => {
                    self.held[key as usize & 127] = true;
                    self.struck[key as usize & 127] = self.clock;
                    self.last = key;
                    if mode == 0 {
                        self.from[key as usize & 127] = key;
                        self.keys.note_on(key, vel);
                    } else {
                        if !self.seq.is_running() && !c.transport.playing {
                            self.origin = c.transport.beat;
                        }
                        self.seq.on(key, vel, mode == 2);
                    }
                }
                Note::Off { key, .. } => {
                    self.held[key as usize & 127] = false;
                    if mode == 0 { self.keys.note_off(key) } else { self.seq.off(key, latch) }
                }
                Note::Cc { cc: 64, v, .. } => {
                    self.pedal = v >= 0.5;
                    if mode == 0 {
                        self.keys.set_pedal(self.pedal);
                    } else if !self.pedal && mode != 2 {
                        self.seq.unlatch();
                    }
                }
                Note::AllOff => {
                    self.held = [false; 128];
                    self.seq.stop();
                    self.keys.all_notes_off();
                }
                _ => {}
            }
        }
        // The hardest finger punches in; it eases out on its own when all are up.
        let since = |k: u8| ((self.clock - self.struck[k as usize]) as f32 / sr - STRIKE_S[0]) / (STRIKE_S[1] - STRIKE_S[0]);
        let weight = (0..128u8).filter(|k| self.held[*k as usize]).map(|k| self.touch.pressure(k) * since(k).clamp(0.0, 1.0)).fold(0.0f32, f32::max);
        let hardest = ((weight - REST) / (1.0 - REST)).max(0.0);
        let near = 1.0 - (-(n as f32) / (0.006 * sr)).exp();
        self.push += (hardest - self.push) * near;
        if self.push < 1e-3 && hardest == 0.0 {
            self.push = 0.0;
        }
        let depth = c.get(PRESS);
        let hit = (self.push * depth.abs() * 2.0).min(1.0);
        let to = |k: usize, v: f32| if c.choice(PRESS_TO) == k { v } else { 0.0 };
        let press = Press { stutter: to(0, hit), dive: to(1, hit * depth.signum()), half: to(2, hit), crush: to(3, hit) };
        let swell = to(4, depth.abs());

        self.slide += (self.touch.slide(self.last) - self.slide) * near;
        let slide = self.slide;
        let lean = slide * c.get(SLIDE);
        let two_bars = (c.transport.beat / 8.0).fract() as f32;
        let dials = Dials {
            tone: (c.get(TONE) + if c.choice(SLIDE_TO) == 0 { lean } else { 0.0 }).clamp(0.0, 1.0),
            shape: (c.get(SHAPE) + if c.choice(SLIDE_TO) == 1 { lean } else { 0.0 }).clamp(0.0, 1.0),
            motion: c.get(MOTION),
            tail: c.get(TAIL),
            sway: sin_turns(two_bars),
        };
        let vibrato = if self.touch.wheel > 0.0 { 0.5 * self.touch.wheel * sin_turns((c.transport.beat * 2.5).fract() as f32) } else { 0.0 };

        self.bus[0][..n * self.over].fill(0.0);
        self.bus[1][..n * self.over].fill(0.0);
        let pattern = Self::pattern(c, slide);
        let mut done = 0;
        if mode > 0 {
            let mut list = [Out::Off { note: 0 }; 16];
            for i in 0..n {
                let mut count = 0;
                self.seq.tick(c.beat_at(i) - self.origin, &pattern, |o| {
                    if count < list.len() {
                        list[count] = o;
                        count += 1;
                    }
                });
                if count > 0 {
                    self.render(c, &dials, swell, vibrato, done, i);
                    done = i;
                    for o in &list[..count] {
                        match *o {
                            Out::On { note, from, vel } => {
                                self.from[note as usize] = from;
                                self.keys.note_on(note, vel);
                            }
                            Out::Off { note } => self.keys.note_off(note),
                        }
                    }
                }
            }
        }
        self.render(c, &dials, swell, vibrato, done, n);
        for (ch, out) in [&mut *l, &mut *r].into_iter().enumerate() {
            let mut k = 0;
            let bus = &self.bus[ch];
            for y in out.iter_mut() {
                let x = self.down[ch].tick(0.0, |_| {
                    k += 1;
                    bus[k - 1]
                });
                // Squelch and Fold lean to one side, which eats headroom and clicks.
                *y = self.dc[ch].tick(x);
            }
        }

        let beat = 60.0 / c.transport.bpm * sr as f64;
        self.punch.process(&press, beat, c.transport.beat - self.origin, l, r);

        // Dotted-eighth echo from side to side, and a small bright plate.
        let mut space = c.ramp(SPACE);
        let goal = ((0.75 * beat) as f32).min(1.95 * sr);
        if self.echo.time == 0.0 {
            self.echo.time = goal;
        }
        let creep = 1.0 - (-1.0 / (0.08 * sr)).exp();
        let dull = 1.0 - (-std::f32::consts::TAU * 3800.0 / sr).exp();
        self.space |= c.get(SPACE) > 0.0;
        let mut level = c.ramp_db(LEVEL);
        for (l, r) in l.iter_mut().zip(r) {
            let g = level.tick() * 0.5;
            let s = space.tick();
            let (x, y) = (*l, *r);
            let mut wet = (0.0, 0.0);
            if self.space {
                self.echo.time += (goal - self.echo.time) * creep;
                let e = [0, 1].map(|k| self.echo.line[k].read_linear(self.echo.time - 1.0));
                for (z, e) in self.echo.soft.iter_mut().zip(e) {
                    *z += (e - *z) * dull;
                }
                let send = s.min(1.0);
                self.echo.line[0].push((0.5 * (x + y) * send) + 0.42 * self.echo.soft[1]);
                self.echo.line[1].push(0.75 * self.echo.soft[0]);
                let p = self.plate.tick(x * send + 0.3 * e[0] * send, y * send + 0.3 * e[1] * send);
                wet = (0.55 * e[0] + 0.5 * p.0, 0.55 * e[1] + 0.5 * p.1);
            }
            // Glue: straight up to half scale, round above.
            let clip = |v: f32| if v.abs() < 0.5 { v } else { v.signum() * (0.5 + 0.5 * ct_dsp::util::fast_tanh((v.abs() - 0.5) * 2.0)) };
            *l = clip((x + wet.0) * g);
            *r = clip((y + wet.1) * g);
        }
        if self.space && c.get(SPACE) == 0.0 && self.echo.soft.iter().all(|z| z.abs() < 1e-6) {
            self.space = false;
        }

        let running = mode > 0 && self.seq.is_running();
        c.viz.set(0, if running { pattern.index(self.seq.step()) as f32 } else { -1.0 });
        c.viz.set(1, hit);
        c.viz.set(2, self.punch.zone as f32);
        c.viz.set(3, self.voices.iter().filter(|v| !v.is_silent()).count() as f32);
        c.viz.set(4, pattern.repeats as f32);
        c.viz.set(5, weight);
        c.viz.set(6, self.last as f32);
        self.clock += n as u64;
    }
}
