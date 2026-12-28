//! Eight voices on one table, then a wide room.

use crate::voice::{Aim, Voice, quality};
use crate::waves::BANKS;
use crate::*;
use ct_dsp::reverb::Plate;
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_dsp::synth::{StartKind, VoiceAllocator, VoiceEvent};
use ct_dsp::util::{fast_tanh, sin_turns};
use std::sync::LazyLock;

pub const VOICES: usize = 8;
/// Seconds until the room has died away: two and a half times its decay to 60 dB down.
const TAIL: f32 = 8.0;

pub struct Loom {
    sr: f32,
    over: usize,
    keys: VoiceAllocator<VOICES>,
    voices: Vec<Voice>,
    fingers: [Finger; VOICES],
    notes: [u8; VOICES],
    held: [bool; 128],
    touch: Touch,
    last: f32,
    shake: f32,
    down: [Oversampler; 2],
    bus: [[f32; 64]; 2],
    plate: Plate,
    space: bool,
    /// Seconds since a voice sounded. The room rests once its tail is gone.
    idle: f32,
    /// Table in use; a change fades through silence so that the waves never jump.
    bank: usize,
    fade: f32,
    age: u32,
}

impl Loom {
    pub fn new() -> Self {
        LazyLock::force(&BANKS);
        Self {
            sr: 48_000.0,
            over: 2,
            keys: VoiceAllocator::new(),
            voices: (0..VOICES).map(|k| Voice::new(k as u64 + 3)).collect(),
            fingers: [Finger::default(); VOICES],
            notes: [60; VOICES],
            held: [false; 128],
            touch: Touch::default(),
            last: -1.0,
            shake: 0.0,
            down: [Oversampler::new(), Oversampler::new()],
            bus: [[0.0; 64]; 2],
            plate: Plate::new(),
            space: false,
            idle: TAIL,
            bank: 0,
            fade: 1.0,
            age: 0,
        }
    }
}

impl Processor for Loom {
    fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.over = if sr > 80_000.0 { 1 } else { 2 };
        self.keys.prepare(sr);
        self.voices.iter_mut().for_each(|v| v.prepare(sr * self.over as f32));
        self.down.iter_mut().for_each(|d| d.prepare(sr, self.over, OversamplePhase::LowLatency));
        self.plate.prepare(sr);
        self.plate.set(3.2, 22.0, 10_000.0, 5000.0, 0.7);
        self.reset();
    }
    fn reset(&mut self) {
        self.keys.reset();
        self.voices.iter_mut().for_each(Voice::reset);
        self.touch.reset();
        self.held = [false; 128];
        self.down.iter_mut().for_each(Oversampler::reset);
        self.plate.reset();
        (self.last, self.space, self.fade, self.age, self.idle) = (-1.0, false, 1.0, 0, TAIL);
    }
    fn latency(&self) -> usize {
        self.down[0].latency()
    }
    fn tail(&self) -> f32 {
        TAIL
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let (sr, n) = (self.sr, c.n);
        for note in c.notes {
            self.touch.note(note);
            match *note {
                Note::On { key, vel, .. } => {
                    self.held[key as usize & 127] = true;
                    self.keys.note_on(key & 127, vel);
                }
                Note::Off { key, .. } => {
                    self.held[key as usize & 127] = false;
                    self.keys.note_off(key & 127);
                }
                Note::Cc { cc: 64, v, .. } => self.keys.set_pedal(v >= 0.5),
                Note::AllOff => {
                    self.held = [false; 128];
                    self.keys.all_notes_off();
                }
                _ => {}
            }
        }
        while let Some(e) = self.keys.next_event() {
            match e {
                VoiceEvent::Start { voice, note, velocity, kind } => {
                    self.notes[voice] = note;
                    self.fingers[voice].start(&self.touch, note);
                    let from = if c.get(GLIDE) >= 1.0 && self.last >= 0.0 { self.last } else { note as f32 };
                    self.voices[voice].start(note, velocity, from, kind == StartKind::Fresh);
                    self.last = note as f32;
                }
                VoiceEvent::Release { voice } => self.voices[voice].release(),
            }
        }
        // A new table waits until the old one has faded, which takes 6 ms.
        let want = c.choice(BANK).min(BANKS.len() - 1);
        if self.age == 0 {
            self.bank = want;
        }
        self.age = self.age.saturating_add(1);
        let before = self.fade;
        let move_by = n as f32 / (0.003 * sr);
        if want != self.bank {
            self.fade = (self.fade - move_by).max(0.0);
            if before == 0.0 {
                self.bank = want;
            }
        } else {
            self.fade = (self.fade + move_by).min(1.0);
        }
        let table = &BANKS[self.bank].table;

        let place = |to: usize, depth: usize| -> [f32; 5] {
            let mut v = [0.0; 5];
            v[c.choice(to).min(4)] = c.get(depth);
            v
        };
        let press = place(PRESS_TO, PRESS);
        let slide = place(SLIDE_TO, SLIDE);
        self.shake = (self.shake + 5.3 * n as f32 / sr).fract();
        let motion = c.get(MOTION);
        let hard = c.get(VELOCITY);
        let unison = c.int(UNISON).clamp(1, crate::voice::MOST as i32) as usize;
        // The patch and LFO are shared by all voices for the whole chunk.
        let drive = ct_dsp::util::db_to_lin(c.get(DRIVE));
        let cutoff = c.get(CUTOFF).log2();
        let vibrato = sin_turns(self.shake);
        let faded: [f32; VOICES] = std::array::from_fn(|k| self.keys.gain(k));
        (0..n).for_each(|_| self.keys.tick());
        // A gain that grew means that a stolen voice was handed over inside this chunk. Its new note starts with the
        // next one, so the old one only has to finish fading.
        let handed: [bool; VOICES] = std::array::from_fn(|k| self.keys.gain(k) > faded[k]);

        let m = n * self.over;
        self.bus[0][..m].fill(0.0);
        self.bus[1][..m].fill(0.0);
        let mut busy = 0;
        for (k, v) in self.voices.iter_mut().enumerate() {
            c.viz.set(k * 4, 0.0);
            if v.is_silent() {
                if self.keys.is_active(k) {
                    self.keys.voice_finished(k);
                }
                continue;
            }
            busy += 1;
            let key = self.notes[k];
            let f = &mut self.fingers[k];
            f.follow(&self.touch, key, self.held[key as usize & 127], n, sr);
            let (p, s) = (f.pressure, f.slide);
            let own = v.wander(c.get(MOTION_RATE), n as f32 / sr);
            // Swell plays from a whisper to a little above the plain level.
            let swell = press[3].abs();
            let loud = 1.0 - 0.98 * swell + 1.15 * swell * p * (0.35 + 0.65 * p);
            let strike = 1.0 - hard * (1.0 - v.vel);
            let vib = (self.touch.wheel + press[4].abs() * p).min(1.0) * 0.5 * vibrato;
            let aim = Aim {
                semis: f.bend + vib,
                position: c.get(POSITION) + 0.32 * motion * own + 1.3 * press[0] * p + slide[0] * s + 0.12 * hard * (v.vel - 0.7),
                warp_kind: c.choice(WARP_TYPE),
                warp: c.get(WARP) + 1.2 * press[1] * p + slide[1] * s,
                unison,
                detune: c.get(DETUNE),
                spread: c.get(SPREAD),
                cutoff: cutoff + c.get(KEY_FOLLOW) * (v.at_pitch() + f.bend - 60.0) / 12.0 + 5.0 * press[2] * p + 2.0 * press[0].abs() * p + 3.6 * hard * (v.vel - 0.75) + 0.25 * motion * own,
                env_cutoff: 7.0 * c.get(FILTER_ENV),
                env_position: c.get(ENV_POSITION),
                env_warp: c.get(ENV_WARP),
                q: quality((c.get(RESONANCE) + slide[2] * s).clamp(0.0, 1.0)),
                mode: c.choice(FILTER),
                drive,
                sub: 0.55 * c.get(SUB),
                level: if handed[k] { 0.0 } else { self.keys.gain(k) } * loud * strike * strike * self.fade,
                glide: c.get(GLIDE),
                env: [c.get(ATTACK), c.get(DECAY), c.get(SUSTAIN), c.get(RELEASE)],
            };
            let (a, b) = self.bus.split_at_mut(1);
            v.render(table, &aim, &mut a[0][..m], &mut b[0][..m]);
            if v.is_silent() {
                self.keys.voice_finished(k);
            }
            c.viz.set(k * 4, v.shown[0] * loud.min(1.0));
            c.viz.set(k * 4 + 1, v.shown[1]);
            c.viz.set(k * 4 + 2, v.shown[2]);
            c.viz.set(k * 4 + 3, (aim.warp + aim.env_warp * v.shown[0]).clamp(0.0, 1.0));
        }
        c.viz.set(32, busy as f32);

        for (ch, out) in [&mut *l, &mut *r].into_iter().enumerate() {
            let mut k = 0;
            let bus = &self.bus[ch];
            for y in out.iter_mut() {
                *y = self.down[ch].tick(0.0, |_| {
                    k += 1;
                    bus[k - 1]
                });
            }
        }
        self.idle = if busy > 0 { 0.0 } else { (self.idle + n as f32 / sr).min(TAIL) };
        self.space |= c.get(SPACE) > 0.0;
        let room = self.space && self.idle < TAIL;
        let mut space = c.ramp(SPACE);
        let mut level = c.ramp_db(LEVEL);
        for (l, r) in l.iter_mut().zip(r) {
            let (mut x, mut y) = (*l, *r);
            let s = space.tick();
            if room {
                let p = self.plate.tick(x * s, y * s);
                (x, y) = (x + 0.8 * p.0, y + 0.8 * p.1);
            }
            let g = level.tick() * 0.36;
            let clip = |v: f32| if v.abs() < 0.5 { v } else { v.signum() * (0.5 + 0.5 * fast_tanh((v.abs() - 0.5) * 2.0)) };
            (*l, *r) = (clip(x * g), clip(y * g));
        }
    }
}
