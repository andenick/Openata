//! Building blocks for instruments: envelope, voice allocation, parameter smoothing.

use crate::util::time_coef;

/// Current phase of an [`Adsr`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Finished; output is exactly 0.
    Idle,
    /// Rising to 1.
    Attack,
    /// Falling to the sustain level.
    Decay,
    /// Held.
    Sustain,
    /// Falling to 0.
    Release,
}

/// ADSR envelope with the curves of an analogue RC circuit.
///
/// The attack charges towards 1.3 and stops at 1, decay and release fall exponentially by 60 dB in
/// the given time. A retrigger continues from the current level, so it never clicks.
#[derive(Clone, Debug)]
pub struct Adsr {
    sr: f32,
    stage: Stage,
    level: f64,
    sustain: f64,
    peak: f64,
    att: f64,
    dec: f64,
    rel: f64,
}

const OVERSHOOT: f64 = 0.3;
const FLOOR: f64 = 0.001;

impl Adsr {
    /// Creates an envelope: 5 ms, 200 ms, 0.7, 200 ms at 48 kHz.
    pub fn new() -> Self {
        let mut e = Self {
            sr: 48000.0,
            stage: Stage::Idle,
            level: 0.0,
            sustain: 0.7,
            peak: 1.0,
            att: 1.0,
            dec: 1.0,
            rel: 1.0,
        };
        e.set(5.0, 200.0, 0.7, 200.0);
        e
    }
    /// Sets the sample rate and stops the envelope. Call [`set`](Self::set) afterwards.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        self.reset();
    }
    /// Stops at once (clicks if sounding).
    pub fn reset(&mut self) {
        self.stage = Stage::Idle;
        self.level = 0.0;
    }
    /// `attack_ms`: time from 0 to 1. `decay_ms`, `release_ms`: time to fall from 1 to 0 (reaching a
    /// higher level takes less, as in hardware). `sustain` 0..1. May change while sounding.
    pub fn set(&mut self, attack_ms: f32, decay_ms: f32, sustain: f32, release_ms: f32) {
        let coef = |ms: f32, span: f64| {
            let n = (ms.max(0.0) as f64 * 0.001 * self.sr as f64).max(1.0);
            -(-span.ln() / n).exp_m1()
        };
        self.att = coef(attack_ms, (1.0 + OVERSHOOT) / OVERSHOOT);
        self.dec = coef(decay_ms, (1.0 + FLOOR) / FLOOR);
        self.rel = coef(release_ms, (1.0 + FLOOR) / FLOOR);
        self.sustain = sustain.clamp(0.0, 1.0) as f64;
    }
    /// Starts or restarts the attack.
    pub fn trigger(&mut self) {
        self.stage = Stage::Attack;
    }
    /// Starts the release.
    pub fn release(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
        }
    }
    /// Next value, 0..1.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        match self.stage {
            Stage::Idle => {}
            Stage::Attack => {
                self.level += self.att * (self.peak + OVERSHOOT - self.level);
                if self.level >= self.peak {
                    self.level = self.peak;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                self.level += self.dec * (self.sustain - FLOOR - self.level);
                if self.level <= self.sustain {
                    self.level = self.sustain;
                    self.stage = Stage::Sustain;
                }
            }
            // Follow changes of the sustain knob smoothly.
            Stage::Sustain => self.level += self.dec.min(0.01) * (self.sustain - self.level),
            Stage::Release => {
                self.level += self.rel * (-FLOOR - self.level);
                if self.level <= 0.0 {
                    self.level = 0.0;
                    self.stage = Stage::Idle;
                }
            }
        }
        self.level as f32
    }
    /// Current value without advancing.
    pub fn level(&self) -> f32 {
        self.level as f32
    }
    /// Current stage.
    pub fn stage(&self) -> Stage {
        self.stage
    }
    /// False once the release has finished.
    #[inline]
    pub fn is_active(&self) -> bool {
        self.stage != Stage::Idle
    }
}

/// Path taken by [`Smoothed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmoothStyle {
    /// Straight line, arrives exactly on time. For gains and mixes.
    Linear,
    /// Constant ratio per sample, arrives exactly on time. For frequencies and times: values must be
    /// positive.
    Log,
    /// One-pole; `ms` is the time constant. For values that change continuously.
    Exponential,
}

/// Smoothed parameter: set targets at block rate, read a value per sample.
#[derive(Clone, Debug)]
pub struct Smoothed {
    style: SmoothStyle,
    value: f64,
    target: f64,
    step: f64,
    left: u32,
    length: u32,
    coef: f64,
}

impl Smoothed {
    /// Creates a parameter resting at `value`.
    pub fn new(style: SmoothStyle, value: f32) -> Self {
        let value = value as f64;
        Self {
            style,
            value,
            target: value,
            step: 0.0,
            left: 0,
            length: 1,
            coef: 1.0,
        }
    }
    /// Sets the smoothing time; 10..50 ms is usual.
    pub fn prepare(&mut self, sample_rate: f32, ms: f32) {
        self.length = (sample_rate * ms.max(0.0) * 0.001).round().max(1.0) as u32;
        self.coef = time_coef(ms, sample_rate);
        self.reset(self.target as f32);
    }
    /// Jumps to `value` without smoothing.
    pub fn reset(&mut self, value: f32) {
        self.value = value as f64;
        self.target = self.value;
        self.left = 0;
    }
    /// Sets the value to move to. Calling it repeatedly with the same value is free.
    #[inline]
    pub fn set(&mut self, target: f32) {
        let target = target as f64;
        if target == self.target {
            return;
        }
        self.target = target;
        self.left = match self.style {
            SmoothStyle::Exponential => u32::MAX,
            _ => self.length,
        };
        self.step = match self.style {
            SmoothStyle::Log => {
                let (a, b) = (self.value.max(1e-9), target.max(1e-9));
                self.value = a;
                ((b / a).ln() / self.length as f64).exp()
            }
            _ => (target - self.value) / self.length as f64,
        };
    }
    /// Next value.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        if self.left > 0 {
            self.left -= 1;
            match self.style {
                SmoothStyle::Linear => self.value += self.step,
                SmoothStyle::Log => self.value *= self.step,
                SmoothStyle::Exponential => {
                    self.value += self.coef * (self.target - self.value);
                    if (self.target - self.value).abs() <= 1e-7 * self.target.abs().max(1e-3) {
                        self.left = 0;
                    }
                }
            }
            if self.left == 0 {
                self.value = self.target;
            }
        }
        self.value as f32
    }
    /// Current value.
    #[inline]
    pub fn value(&self) -> f32 {
        self.value as f32
    }
    /// Value being approached.
    #[inline]
    pub fn target(&self) -> f32 {
        self.target as f32
    }
    /// True while moving. Use it to skip coefficient updates.
    #[inline]
    pub fn is_moving(&self) -> bool {
        self.left > 0
    }
}

/// How a [`VoiceAllocator`] assigns notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceMode {
    /// One voice per note.
    Poly,
    /// One voice, last note wins, every new note restarts the envelopes.
    Mono,
    /// One voice, last note wins, overlapping notes only change the pitch.
    Legato,
}

/// Why a voice starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartKind {
    /// The voice is silent: reset its oscillators and filters, trigger its envelopes.
    Fresh,
    /// The voice is still sounding: trigger the envelopes but do not reset anything.
    Retrigger,
    /// Change of pitch only: leave the envelopes alone.
    Legato,
}

/// Instruction from the [`VoiceAllocator`] to the instrument.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VoiceEvent {
    /// Start `voice`.
    Start {
        /// Voice index.
        voice: usize,
        /// MIDI note.
        note: u8,
        /// Velocity 0..1.
        velocity: f32,
        /// What to do with running state.
        kind: StartKind,
    },
    /// Release the envelopes of `voice`.
    Release {
        /// Voice index.
        voice: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VoiceState {
    Free,
    Held,
    Sustained,
    Released,
}

#[derive(Clone, Copy, Debug)]
struct Voice {
    state: VoiceState,
    note: u8,
    age: u64,
    pitch: f32,
    target: f32,
    step: f32,
    gain: f32,
    pending: Option<(u8, f32, bool)>, // note, velocity, still held
    starts: u8,                       // `Start` events still in the queue
    taken: bool,                      // a `Start` was read since the last tick
}

/// Maps MIDI notes to `N` voices: polyphony, mono, legato, glide, sustain pedal and click-free
/// stealing.
///
/// Usage: call [`note_on`](Self::note_on) and [`note_off`](Self::note_off); then for every sample
/// call [`tick`](Self::tick) and drain [`next_event`](Self::next_event); render each voice at
/// [`pitch`](Self::pitch) and multiply it by [`gain`](Self::gain); report voices whose envelope has
/// ended with [`voice_finished`](Self::voice_finished).
///
/// A stolen voice fades out for 3 ms through `gain`, then receives its `Start` event.
#[derive(Clone, Debug)]
pub struct VoiceAllocator<const N: usize> {
    voices: [Voice; N],
    mode: VoiceMode,
    clock: u64,
    glide: f32,
    fade: f32,
    sr: f32,
    last_note: Option<u8>,
    pedal: bool,
    stack: [(u8, f32); 32],
    held: usize,
    queue: [Option<VoiceEvent>; 128],
    head: usize,
    len: usize,
    any_taken: bool,
}

impl<const N: usize> VoiceAllocator<N> {
    /// Creates a polyphonic allocator without glide.
    pub fn new() -> Self {
        const { assert!(N > 0 && N <= 128) }
        let v = Voice {
            state: VoiceState::Free,
            note: 0,
            age: 0,
            pitch: 60.0,
            target: 60.0,
            step: 0.0,
            gain: 1.0,
            pending: None,
            starts: 0,
            taken: false,
        };
        Self {
            voices: [v; N],
            mode: VoiceMode::Poly,
            clock: 0,
            glide: 0.0,
            fade: 1.0 / 144.0,
            sr: 48000.0,
            last_note: None,
            pedal: false,
            stack: [(0, 0.0); 32],
            held: 0,
            queue: [None; 128],
            head: 0,
            len: 0,
            any_taken: false,
        }
    }
    /// Sets the sample rate and frees all voices.
    pub fn prepare(&mut self, sample_rate: f32) {
        self.sr = sample_rate;
        self.fade = 1.0 / (0.003 * sample_rate);
        self.reset();
    }
    /// Frees all voices at once and forgets held notes.
    pub fn reset(&mut self) {
        for v in &mut self.voices {
            v.state = VoiceState::Free;
            v.pending = None;
            v.gain = 1.0;
            (v.starts, v.taken) = (0, false);
        }
        self.held = 0;
        self.len = 0;
        self.pedal = false;
        self.last_note = None;
    }
    /// Changes the mode. Sounding voices are released.
    pub fn set_mode(&mut self, mode: VoiceMode) {
        if mode != self.mode {
            self.all_notes_off();
            self.mode = mode;
        }
    }
    /// Glide time; 0 is off. In poly mode a voice glides from the previously played note, in
    /// legato mode only overlapping notes glide.
    pub fn set_glide_ms(&mut self, ms: f32) {
        self.glide = ms.max(0.0) * 0.001 * self.sr;
    }
    fn send(&mut self, e: VoiceEvent) {
        if self.len < self.queue.len() {
            self.queue[(self.head + self.len) % self.queue.len()] = Some(e);
            self.len += 1;
            if let VoiceEvent::Start { voice, .. } = e {
                self.voices[voice].starts += 1;
            }
        }
    }
    /// Next pending instruction. Drain it before rendering each sample or block.
    #[inline]
    pub fn next_event(&mut self) -> Option<VoiceEvent> {
        if self.len == 0 {
            return None;
        }
        let e = self.queue[self.head].take();
        self.head = (self.head + 1) % self.queue.len();
        self.len -= 1;
        if let Some(VoiceEvent::Start { voice, .. }) = e {
            self.voices[voice].starts -= 1;
            self.voices[voice].taken = true;
            self.any_taken = true;
        }
        e
    }
    fn set_pitch(&mut self, i: usize, note: u8, from: Option<f32>) {
        let v = &mut self.voices[i];
        v.target = note as f32;
        match from {
            Some(p) if self.glide >= 1.0 => {
                v.pitch = p;
                v.step = (v.target - p) / self.glide;
            }
            _ => {
                v.pitch = v.target;
                v.step = 0.0;
            }
        }
    }
    fn start(
        &mut self,
        i: usize,
        note: u8,
        velocity: f32,
        kind: StartKind,
        glide_from: Option<f32>,
    ) {
        self.clock += 1;
        self.set_pitch(i, note, glide_from);
        let v = &mut self.voices[i];
        v.state = VoiceState::Held;
        v.note = note;
        v.age = self.clock;
        v.gain = 1.0;
        v.pending = None;
        self.send(VoiceEvent::Start {
            voice: i,
            note,
            velocity,
            kind,
        });
    }
    /// Note on; `velocity` 0..1. A velocity of 0 is a note off, as in MIDI.
    pub fn note_on(&mut self, note: u8, velocity: f32) {
        if velocity <= 0.0 {
            return self.note_off(note);
        }
        if self.mode == VoiceMode::Poly {
            let from = self.last_note.map(|n| n as f32);
            self.last_note = Some(note);
            self.poly_on(note, velocity, from);
            return;
        }
        self.remove_held(note);
        if self.held == self.stack.len() {
            self.stack.copy_within(1.., 0);
            self.held -= 1;
        }
        let overlapping = self.held > 0;
        self.stack[self.held] = (note, velocity);
        self.held += 1;
        let v = self.voices[0];
        let kind = match v.state {
            VoiceState::Free => StartKind::Fresh,
            _ if self.mode == VoiceMode::Legato && overlapping => StartKind::Legato,
            _ => StartKind::Retrigger,
        };
        let glide = v.state != VoiceState::Free && (self.mode == VoiceMode::Mono || overlapping);
        self.start(0, note, velocity, kind, glide.then_some(v.pitch));
    }
    fn poly_on(&mut self, note: u8, velocity: f32, from: Option<f32>) {
        // The same key again reuses its voice.
        let same = |v: &Voice| v.state != VoiceState::Free && v.note == note && v.pending.is_none();
        if let Some(i) = self.voices.iter().position(same) {
            let p = self.voices[i].pitch;
            return self.start(i, note, velocity, StartKind::Retrigger, Some(p));
        }
        let oldest = |want: &dyn Fn(&Voice) -> bool| {
            (0..N)
                .filter(|&i| want(&self.voices[i]))
                .min_by_key(|&i| self.voices[i].age)
        };
        if let Some(i) = oldest(&|v| v.state == VoiceState::Free) {
            return self.start(i, note, velocity, StartKind::Fresh, from);
        }
        let victim = oldest(&|v| v.state == VoiceState::Released && v.pending.is_none())
            .or_else(|| oldest(&|v| v.pending.is_none()))
            .or_else(|| oldest(&|_| true));
        if let Some(i) = victim {
            self.clock += 1;
            self.voices[i].age = self.clock;
            self.voices[i].pending = Some((note, velocity, true));
        }
    }
    fn remove_held(&mut self, note: u8) {
        if let Some(i) = self.stack[..self.held].iter().position(|s| s.0 == note) {
            self.stack.copy_within(i + 1..self.held, i);
            self.held -= 1;
        }
    }
    /// Note off.
    pub fn note_off(&mut self, note: u8) {
        if self.mode == VoiceMode::Poly {
            for i in 0..N {
                if let Some(p) = &mut self.voices[i].pending
                    && p.0 == note
                {
                    p.2 = false; // starts after the fade, then releases
                } else if self.voices[i].state == VoiceState::Held && self.voices[i].note == note {
                    self.release_voice(i);
                }
            }
            return;
        }
        let was_top = self.held > 0 && self.stack[self.held - 1].0 == note;
        self.remove_held(note);
        if self.voices[0].state != VoiceState::Held {
            return;
        }
        if self.held == 0 {
            if was_top {
                self.release_voice(0);
            }
        } else if was_top {
            // Fall back to the note still held.
            let (n, vel) = self.stack[self.held - 1];
            let p = self.voices[0].pitch;
            self.start(0, n, vel, StartKind::Legato, Some(p));
        }
    }
    fn release_voice(&mut self, i: usize) {
        if self.pedal {
            self.voices[i].state = VoiceState::Sustained;
        } else {
            self.voices[i].state = VoiceState::Released;
            self.send(VoiceEvent::Release { voice: i });
        }
    }
    /// Sustain pedal (MIDI CC 64).
    pub fn set_pedal(&mut self, down: bool) {
        self.pedal = down;
        if !down {
            for i in 0..N {
                if self.voices[i].state == VoiceState::Sustained {
                    self.release_voice(i);
                }
            }
        }
    }
    /// Releases everything, including notes held by the pedal.
    pub fn all_notes_off(&mut self) {
        self.held = 0;
        self.pedal = false;
        for i in 0..N {
            self.voices[i].pending = None;
            self.voices[i].gain = 1.0;
            if matches!(
                self.voices[i].state,
                VoiceState::Held | VoiceState::Sustained
            ) {
                self.release_voice(i);
            }
        }
    }
    /// Tells the allocator that a voice has become silent.
    ///
    /// A note that dies away while its voice is being handed to a new one means the old note: the
    /// report is ignored while the new `Start` waits in the queue, and after it has been read until
    /// the next [`tick`](Self::tick). So render the old note to its end first, report, then start.
    pub fn voice_finished(&mut self, voice: usize) {
        if let Some(v) = self.voices.get_mut(voice)
            && v.pending.is_none()
            && v.starts == 0
            && !v.taken
        {
            v.state = VoiceState::Free;
        }
    }
    /// Advances glides and steal fades by one sample.
    #[inline]
    pub fn tick(&mut self) {
        if std::mem::take(&mut self.any_taken) {
            self.voices.iter_mut().for_each(|v| v.taken = false);
        }
        for i in 0..N {
            let v = &mut self.voices[i];
            if v.step != 0.0 {
                v.pitch += v.step;
                if (v.target - v.pitch) * v.step <= 0.0 {
                    v.pitch = v.target;
                    v.step = 0.0;
                }
            }
            if let Some((note, velocity, held)) = v.pending {
                v.gain -= self.fade;
                if v.gain <= 0.0 {
                    self.start(i, note, velocity, StartKind::Fresh, None);
                    if !held {
                        self.release_voice(i);
                    }
                }
            }
        }
    }
    /// Pitch of a voice as a fractional MIDI note, including glide.
    #[inline]
    pub fn pitch(&self, voice: usize) -> f32 {
        self.voices[voice.min(N - 1)].pitch
    }
    /// Steal-fade gain of a voice, normally 1.
    #[inline]
    pub fn gain(&self, voice: usize) -> f32 {
        self.voices[voice.min(N - 1)].gain
    }
    /// True if the voice is sounding.
    #[inline]
    pub fn is_active(&self, voice: usize) -> bool {
        self.voices[voice.min(N - 1)].state != VoiceState::Free
    }
}
