//! Pixel: the voices of early sound chips, played with eight fingers.

pub mod chip;
mod picture;

use chip::*;
use ct_core::*;
use ct_dsp::delay::DelayLine;
use ct_dsp::synth::{Adsr, StartKind, VoiceAllocator, VoiceEvent, VoiceMode};
use ct_dsp::util::{DcBlock, sin_turns};
use ct_ui::Plugin;

pub(crate) const ARPS: [&[f32]; 6] = [&[0.0], &[0.0, 12.0], &[0.0, 4.0, 7.0], &[0.0, 3.0, 7.0], &[0.0, 4.0, 7.0, 10.0], &[0.0]];
const HELD: usize = 5;
/// Beats, or negative for hertz.
const SPEEDS: [f64; 6] = [0.25, 0.125, 0.0625, -15.0, -30.0, -60.0];
const ECHOES: [f64; 5] = [0.25, 1.0 / 3.0, 0.5, 0.75, 1.0];

params! {
    VOICE = P::choice("voice", "Voice", &["Pulse", "Stairs", "Wave", "Noise"], 0).desc("The kind of chip channel. Pulse is the bright lead, Stairs a soft bass made of a stepped triangle, Wave plays short stored waves, Noise makes drums and wind.");
    SHAPE = P::pct("shape", "Shape", 0.25).desc("Pulse: from full square to a thin needle. Stairs: triangle to saw. Wave: moves through eight stored waves. Noise: from hiss to short loops that buzz in tune.");
    ARP = P::choice("arp", "Arp", &["Off", "Octaves", "Major", "Minor", "Seventh", "Held keys"], 0).desc("Turns one voice into a chord by jumping between its notes very fast. Held keys jumps between the keys you hold.");
    SWEEP = P::lin("sweep", "Sweep", -48.0, 48.0, 0.0).unit(Unit::Semi).desc("Each note starts this far from its pitch and slides home. Up for zaps and drums, down for jumps.");
    DECAY = P::skew("decay", "Decay", 10.0, 6000.0, 500.0, 700.0).unit(Unit::Ms).desc("How long a note takes to fall to its sustain level.");
    VIBRATO = P::pct("vibrato", "Vibrato", 0.18).desc("Depth of the pitch wobble that sets in after the note has started. Full is one semitone each way.");
    BITS = P::lin("bits", "Bits", 1.0, 8.0, 4.0).desc("How finely waves and volume are stepped. 4 is the classic grain, 1 or 2 is rough, 8 is nearly smooth.");
    ECHO = P::pct("echo", "Echo", 0.25).desc("Quieter repeats left and right in time with the song, the way chip composers faked a room.");
    ATTACK = P::skew("attack", "Attack", 0.0, 2000.0, 100.0, 0.0).unit(Unit::Ms).group("Volume").desc("How long the note takes to rise.");
    SUSTAIN = P::pct("sustain", "Sustain", 0.45).group("Volume").desc("Level a held note settles to. At zero every note dies away by itself.");
    RELEASE = P::skew("release", "Release", 5.0, 4000.0, 300.0, 120.0).unit(Unit::Ms).group("Volume").desc("How long the note rings after the key is let go.");
    STEPPED = P::toggle("stepped", "Stepped", true).group("Volume").desc("Volume moves in the coarse steps of Bits, as on a chip. Off makes fades smooth.");
    LEVEL = P::db("level", "Level", -36.0, 6.0, -9.0).group("Volume").desc("Output level, before the host fader. Changes smoothly.");
    SPEED = P::choice("arp_speed", "Arp speed", &["1/16", "1/32", "1/64", "15 Hz", "30 Hz", "60 Hz"], 4).group("Motion").desc("How fast the arp jumps. 30 and 60 Hz are the frame rates of old consoles and blur into a chord; the others follow the song.");
    SWEEP_MS = P::skew("sweep_time", "Sweep time", 5.0, 2000.0, 150.0, 90.0).unit(Unit::Ms).group("Motion").desc("How long the Sweep takes to arrive.");
    MOVE = P::bipolar("shape_move", "Shape move", 0.0).group("Motion").desc("Shape starts this much away and moves back over the Decay time. Adds a chirp to pulses and waves.");
    VIB_HZ = P::lin("vibrato_speed", "Vibrato rate", 1.0, 14.0, 6.0).unit(Unit::Hz).group("Motion").desc("How fast the vibrato wobbles.");
    TWIN = P::pct("twin", "Twin", 0.0).group("Tone").desc("Adds a second channel, detuned up to 30 cents and spread left and right. Wide and shimmering.");
    TONE = P::hz("tone", "Tone", 500.0, 20000.0, 11000.0).group("Tone").desc("A gentle low-pass like a small speaker. Softer hits are darker.");
    HIT = P::bipolar("hit_shape", "Hit to shape", 0.3).group("Tone").desc("Hard hits push Shape up, soft hits down. With Pulse, hard is thinner and more nasal.");
    OCTAVE = P::int("octave", "Octave", -3, 3, 0).group("Play").desc("Transposes by octaves.");
    MODE = P::choice("mode", "Mode", &["Poly", "Mono", "Legato"], 0).group("Play").desc("Poly plays eight notes. Mono plays one, Legato does not restart it while notes overlap.");
    GLIDE = P::skew("glide", "Glide", 0.0, 1000.0, 120.0, 0.0).unit(Unit::Ms).group("Play").desc("Slides from the last note to the next.");
    ECHO_TIME = P::choice("echo_time", "Echo time", &["1/16", "1/8T", "1/8", "1/8D", "1/4"], 3).group("Play").desc("Time between the echoes.");
    PRESS_TO = P::choice("press_to", "Press to", &["Vibrato", "Shape", "Octave jump", "Swell"], 0).group("Touch").desc("What pushing harder on a held pad does. Octave jump trills to the octave above, faster the harder you press. Swell makes pressure the volume.");
    PRESS = P::bipolar("press", "Press depth", 0.5).group("Touch").desc("How strongly pressure acts.");
    SLIDE_TO = P::choice("slide_to", "Slide to", &["Shape", "Crush", "Pitch"], 0).group("Touch").desc("What moving the finger up the pad does, on controllers that send it (MPE). Crush takes bits away.");
    SLIDE = P::bipolar("slide", "Slide depth", 0.4).group("Touch").desc("How strongly the finger's position acts.");
}

/// Pitch of the sweep `ms` after the start, as a share of its full depth.
pub(crate) fn sweep_at(ms: f32, time: f32) -> f32 {
    let t = 1.0 - (ms / time).min(1.0);
    t * t
}
/// Vibrato sets in between 150 and 450 ms.
pub(crate) fn vibrato_at(ms: f32) -> f32 {
    ((ms - 150.0) / 300.0).clamp(0.0, 1.0)
}

struct Voice {
    chips: [Chip; 2],
    env: Adsr,
    finger: Finger,
    key: u8,
    down: bool,
    vel: f32,
    ms: f32,
    start_beat: f64,
    inc: f32,
    amp: f32,
    /// Phase of the vibrato and of the pressure trill.
    wobble: f32,
    trill: f32,
    low: [f32; 2],
    /// Samples since the volume reached zero.
    idle: u32,
}

const VOICES: usize = 8;

struct Pixel {
    sr: f32,
    alloc: VoiceAllocator<VOICES>,
    voices: [Voice; VOICES],
    memory: Memory,
    touch: Touch,
    held: [u8; 16],
    count: usize,
    lines: [DelayLine; 2],
    gap: f32,
    quiet: u32,
    dc: [DcBlock; 2],
    newest: usize,
}

impl Pixel {
    fn new() -> Self {
        Self {
            sr: 48_000.0,
            alloc: VoiceAllocator::new(),
            voices: std::array::from_fn(|_| Voice {
                chips: [Chip::new(), Chip::new()],
                env: Adsr::new(),
                finger: Finger::default(),
                key: 60,
                down: false,
                vel: 0.0,
                ms: 0.0,
                start_beat: 0.0,
                inc: 0.0,
                amp: 0.0,
                wobble: 0.0,
                trill: 0.0,
                low: [0.0; 2],
                idle: 0,
            }),
            memory: Memory::new(),
            touch: Touch::default(),
            held: [0; 16],
            count: 0,
            lines: [DelayLine::new(), DelayLine::new()],
            gap: 0.0,
            quiet: u32::MAX,
            dc: [DcBlock::new(), DcBlock::new()],
            newest: 0,
        }
    }
    fn let_go(&mut self, key: u8) {
        if let Some(i) = self.held[..self.count].iter().position(|k| *k == key) {
            self.held.copy_within(i + 1..self.count, i);
            self.count -= 1;
        }
    }
    /// Starts and releases voices as the allocator says. Stolen voices start inside a chunk.
    fn events(&mut self, beat: f64) {
        while let Some(e) = self.alloc.next_event() {
            match e {
                VoiceEvent::Start { voice, note, velocity, kind } => {
                    let v = &mut self.voices[voice];
                    v.key = note;
                    v.down = true;
                    self.newest = voice;
                    if kind == StartKind::Legato {
                        continue;
                    }
                    (v.vel, v.ms, v.idle, v.start_beat, v.trill, v.wobble) = (velocity, 0.0, 0, beat, 0.0, 0.0);
                    v.finger.start(&self.touch, note);
                    if kind == StartKind::Fresh {
                        v.chips[0].reset(0.0);
                        v.chips[1].reset(0.37);
                        (v.inc, v.amp, v.low) = (0.0, -1.0, [0.0; 2]);
                        v.env.reset();
                    }
                    v.env.trigger();
                }
                VoiceEvent::Release { voice } => {
                    self.voices[voice].down = false;
                    self.voices[voice].env.release();
                }
            }
        }
    }
}

impl Processor for Pixel {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.alloc.prepare(sr);
        self.voices.iter_mut().for_each(|v| v.env.prepare(sr));
        self.lines.iter_mut().for_each(|l| l.prepare(sr, 3000.0));
        self.dc.iter_mut().for_each(|d| d.prepare_with_cutoff(sr, 10.0));
        self.reset();
    }
    fn reset(&mut self) {
        self.alloc.reset();
        self.touch.reset();
        for v in &mut self.voices {
            v.env.reset();
            v.chips.iter_mut().for_each(|c| c.reset(0.0));
        }
        self.lines.iter_mut().for_each(DelayLine::reset);
        self.dc.iter_mut().for_each(DcBlock::reset);
        (self.count, self.gap, self.quiet) = (0, 0.0, u32::MAX);
    }
    fn latency(&self) -> usize {
        ct_dsp::osc::Osc::LATENCY
    }
    fn tail(&self) -> f32 {
        5.0
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (arp, mode) = (c.choice(ARP), c.choice(MODE));
        self.alloc.set_mode(if arp == HELD { VoiceMode::Legato } else { [VoiceMode::Poly, VoiceMode::Mono, VoiceMode::Legato][mode] });
        self.alloc.set_glide_ms(if arp == HELD { 0.0 } else { c.get(GLIDE) });
        for n in c.notes {
            self.touch.note(n);
            match *n {
                Note::On { key, vel, .. } => {
                    self.let_go(key);
                    if self.count < 16 {
                        self.held[self.count] = key;
                        self.count += 1;
                    }
                    self.alloc.note_on(key, vel);
                }
                Note::Off { key, .. } => {
                    self.let_go(key);
                    self.alloc.note_off(key);
                }
                Note::Cc { cc: 64, v, .. } => self.alloc.set_pedal(v >= 0.5),
                Note::AllOff => {
                    self.count = 0;
                    self.alloc.all_notes_off();
                }
                _ => {}
            }
        }
        let n = c.n;
        let beat = c.transport.beat;
        // Glides and steal fades run per sample; their gain is applied below.
        let mut fade = [[1.0f32; CHUNK]; VOICES];
        for i in 0..n {
            self.alloc.tick();
            self.events(beat);
            for (v, f) in fade.iter_mut().enumerate() {
                f[i] = self.alloc.gain(v);
            }
        }
        let speed = SPEEDS[c.choice(SPEED) % 6];
        let step_of = |ms: f32, start: f64| -> usize {
            if speed > 0.0 {
                ((beat / speed + 1e-6).floor() - (start / speed + 1e-6).floor()).max(0.0) as usize
            } else {
                (ms as f64 * 1e-3 * -speed) as usize
            }
        };
        let (kind, bits) = (c.choice(VOICE), c.get(BITS));
        let (pto, sto) = (c.choice(PRESS_TO), c.choice(SLIDE_TO));
        let to = |now: usize, k: usize, v: f32| if now == k { v } else { 0.0 };
        let twin = c.get(TWIN);
        let stepped_on = c.on(STEPPED);
        let mut order = self.held;
        order[..self.count].sort_unstable();
        let (mut suml, mut sumr) = ([0.0f32; CHUNK], [0.0f32; CHUNK]);
        let mut any = false;
        for i in 0..VOICES {
            if !self.alloc.is_active(i) {
                continue;
            }
            any = true;
            let v = &mut self.voices[i];
            v.finger.follow(&self.touch, v.key, v.down, n, self.sr);
            v.env.set(c.get(ATTACK), c.get(DECAY), c.get(SUSTAIN), c.get(RELEASE));
            let mut env = 0.0;
            for _ in 0..n {
                env = v.env.tick();
            }
            let (press, slide) = (v.finger.pressure * c.get(PRESS), v.finger.slide * c.get(SLIDE));
            // Pitch.
            let step = step_of(v.ms, v.start_beat);
            let base = if arp == HELD && self.count > 0 { order[step % self.count] as f32 } else { self.alloc.pitch(i) + ARPS[arp][step % ARPS[arp].len()] };
            v.wobble = (v.wobble + c.get(VIB_HZ) * n as f32 / self.sr).fract();
            v.trill = (v.trill + (4.0 + 26.0 * press.abs()) * n as f32 / self.sr).fract();
            let jump = if pto == 2 && press.abs() > 0.03 && v.trill >= 0.5 { 12.0 * press.signum() } else { 0.0 };
            let depth = c.get(VIBRATO).powi(2) * vibrato_at(v.ms) + 2.0 * to(pto, 0, press.abs()).powi(2);
            let note = base + 12.0 * c.int(OCTAVE) as f32 + v.finger.bend + jump + 12.0 * to(sto, 2, slide)
                + c.get(SWEEP) * sweep_at(v.ms, c.get(SWEEP_MS))
                + depth * sin_turns(v.wobble);
            let hz = (440.0 * ((note - 69.0) / 12.0).exp2()).clamp(8.0, 9000.0);
            let goal = hz / self.sr;
            // An arp jumps, everything else glides within the chunk.
            let from = if v.inc <= 0.0 || arp > 0 || jump != 0.0 { goal } else { v.inc };
            // Colour.
            let moved = c.get(MOVE) * (-3.0 * v.ms / c.get(DECAY)).exp();
            let shape = (c.get(SHAPE) + moved + c.get(HIT) * (v.vel - 0.7) + 0.9 * to(pto, 1, press) + 0.9 * to(sto, 0, slide)).clamp(0.0, 1.0);
            let bits = (bits - 6.0 * to(sto, 1, slide)).clamp(1.0, 8.0);
            let swell = to(pto, 3, 1.0) * c.get(PRESS).abs();
            let loud = 1.0 - swell + swell * 1.3 * v.finger.pressure;
            let table = if kind == STAIRS || kind == TABLE { self.memory.table(kind, shape, bits) } else { [0.0; STEPS] };
            let duty = duty(shape);
            let noise = noise_loop(shape);
            // Thin pulses carry less power and soft channels sound quieter.
            let even = match kind {
                PULSE => 0.62 / (duty * (1.0 - duty)).sqrt().max(0.25),
                STAIRS | TABLE => evened(&table),
                _ => 0.95,
            };
            let hit = 0.2 + 0.8 * v.vel;
            let (vol, gain) = if stepped_on { (stepped(env * hit, bits.max(2.0)), loud) } else { (1.0, env * hit * loud) };
            let gain = gain * even * 0.5;
            if v.amp < 0.0 {
                v.amp = if stepped_on { gain } else { 0.0 };
            }
            let (mut a, da) = (v.amp, (gain - v.amp) / n as f32);
            let (mut inc, dinc) = (from, (goal - from) / n as f32);
            let cut = c.get(TONE) * (0.12 + 0.88 * v.vel * v.vel);
            let k = 1.0 - (-std::f32::consts::TAU * (cut / self.sr).min(0.45)).exp();
            let (up, down) = (1.0 + 0.0087 * twin, 1.0 - 0.0087 * twin);
            for s in 0..n {
                a += da;
                inc += dinc;
                let g = a * fade[i][s];
                let x = v.chips[0].tick(kind, inc * up, &table, duty, noise, vol);
                v.low[0] += (x - v.low[0]) * k;
                if twin > 0.0 {
                    let y = v.chips[1].tick(kind, inc * down, &table, duty, noise, vol);
                    v.low[1] += (y - v.low[1]) * k;
                    // From one channel in the middle to one on each side.
                    let (near, far) = (0.75, 0.75 - 0.6 * twin);
                    suml[s] += g * (near * v.low[0] + far * twin.min(1.0) * v.low[1]);
                    sumr[s] += g * (far * v.low[0] + near * twin * v.low[1] + (0.75 - far) * (1.0 - twin) * v.low[0]);
                } else {
                    suml[s] += g * v.low[0] * 0.75;
                    sumr[s] += g * v.low[0] * 0.75;
                }
            }
            v.amp = gain;
            v.inc = goal;
            v.ms += n as f32 * 1000.0 / self.sr;
            if i == self.newest {
                c.viz.set(0, v.ms);
                c.viz.set(1, hz);
                c.viz.set(2, if stepped_on { vol * loud } else { env * hit * loud });
                c.viz.set(3, shape);
            }
            if !v.env.is_active() || (vol <= 0.0 && !v.down) {
                v.idle += n as u32;
                // Let the last band-limited step ring out.
                if v.idle > 80 {
                    self.alloc.voice_finished(i);
                    c.viz.set(2, 0.0);
                }
            }
        }
        // Echo: mono in, left and right in turn.
        let echo = c.get(ECHO);
        let gap = (ECHOES[c.choice(ECHO_TIME) % 5] * 60.0 / c.transport.bpm * self.sr as f64) as f32;
        let gap = gap.min(self.lines[0].max_delay() as f32 - 2.0);
        if self.gap <= 0.0 {
            self.gap = gap;
        }
        self.quiet = if any { 0 } else { self.quiet.saturating_add(n as u32) };
        let ringing = (self.quiet as f32) < 12.0 * gap;
        let mut level = c.ramp_db(LEVEL);
        for s in 0..n {
            let (mut a, mut b) = (suml[s], sumr[s]);
            if ringing {
                self.gap += (gap - self.gap) * 0.0008;
                let left = self.lines[0].read_linear(self.gap - 1.0);
                let right = self.lines[1].read_linear(self.gap - 1.0);
                self.lines[0].push(0.5 * (a + b) + right * (0.25 + 0.4 * echo));
                self.lines[1].push(left * 0.8);
                a += left * echo * 0.75;
                b += right * echo * 0.75;
            }
            let g = level.tick();
            l[s] = self.dc[0].tick(a) * g;
            r[s] = self.dc[1].tick(b) * g;
        }
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "pixel",
        name: "Pixel",
        kind: Kind::Instrument,
        family: Family::Synth,
        tagline: "Sound chip voices: pulse, stairs, waves and noise",
        guide: "Use Pixel for game-music leads, fast arpeggios that blur into chords, stepped basses, zaps and noise drums. Pick Voice first: Pulse for leads, Stairs for bass, Wave for keys and bells, Noise for percussion. Shape is the main tone control in every voice. For chords from one key use Arp Major or Minor at 30 or 60 Hz; for your own chords use Held keys. Sweep of 24 to 48 semitones with a short Decay and Sustain 0 makes kicks (Stairs), snares (Noise) and lasers (Pulse). Bits at 4 is the classic grain. Echo 20 to 35 % gives leads their space. Press a held pad for vibrato.",
        params: PARAMS,
        presets: &[
            Preset { name: "Hero theme", desc: "Singing pulse lead with late vibrato and echo; press for more vibrato", values: &[("shape", 0.55), ("vibrato", 0.35), ("echo", 0.35), ("decay", 900.0), ("sustain", 0.6), ("release", 160.0), ("twin", 0.25), ("level", -11.0)] },
            Preset { name: "One-finger chords", desc: "Minor chord blurred from a single key at 60 frames a second", values: &[("arp", 3.0), ("arp_speed", 5.0), ("shape", 0.0), ("decay", 1200.0), ("sustain", 0.35), ("vibrato", 0.0), ("echo", 0.2), ("twin", 0.4), ("level", -8.0)] },
            Preset { name: "Cellar bass", desc: "Stepped triangle bass, round with a gritty edge", values: &[("voice", 1.0), ("shape", 0.08), ("octave", -1.0), ("sustain", 0.8), ("vibrato", 0.0), ("echo", 0.0), ("release", 40.0), ("mode", 2.0), ("glide", 25.0), ("bits", 4.0)] },
            Preset { name: "Glass menu", desc: "Soft stored-wave bells for menus, pads and lullabies", values: &[("voice", 2.0), ("shape", 0.72), ("decay", 2200.0), ("sustain", 0.0), ("release", 1400.0), ("bits", 6.0), ("echo", 0.4), ("twin", 0.5), ("stepped", 0.0), ("hit_shape", 0.15), ("level", -13.0)] },
            Preset { name: "Coin and laser", desc: "Zaps that fall four octaves; low keys for impacts, high keys for shots", values: &[("shape", 0.35), ("sweep", 40.0), ("sweep_time", 260.0), ("decay", 260.0), ("sustain", 0.0), ("release", 200.0), ("vibrato", 0.0), ("shape_move", 0.6), ("echo", 0.3), ("level", -14.0)] },
            Preset { name: "Static drums", desc: "Noise snares and hats across the keyboard, low is thick, high is thin", values: &[("voice", 3.0), ("shape", 0.0), ("sweep", 30.0), ("sweep_time", 60.0), ("decay", 180.0), ("sustain", 0.0), ("release", 120.0), ("vibrato", 0.0), ("echo", 0.08), ("octave", 1.0), ("tone", 16000.0)] },
            Preset { name: "Broken cartridge", desc: "Two bits, jumping octaves and buzzing loops; harsh and unstable", values: &[("voice", 2.0), ("shape", 0.95), ("bits", 1.6), ("arp", 1.0), ("arp_speed", 3.0), ("shape_move", -0.7), ("echo", 0.45), ("echo_time", 0.0), ("press_to", 2.0), ("twin", 0.7)] },
            Preset { name: "Breath of the grid", desc: "Smooth wave pad that waits in the distance until you press", values: &[("voice", 2.0), ("shape", 0.2), ("press_to", 3.0), ("press", 0.8), ("stepped", 0.0), ("sustain", 1.0), ("attack", 60.0), ("release", 700.0), ("bits", 5.0), ("twin", 0.8), ("vibrato", 0.3), ("echo", 0.35), ("slide", 0.7), ("tone", 7000.0), ("level", -11.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "position", unit: "ms", desc: "Time since the newest note began." },
            MeterSpec { slot: 1, id: "pitch", unit: "Hz", desc: "Pitch of the newest note right now, with arp, sweep and vibrato." },
            MeterSpec { slot: 2, id: "volume", unit: "", desc: "Volume of the newest note, 0 to 1, in chip steps." },
        ],
        sidechain: false,
        new: || Box::new(Pixel::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
