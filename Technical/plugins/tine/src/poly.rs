//! Turns note events into exact start, release and render orders for a fixed set of voices.
//!
//! A chunk is cut where a stolen voice restarts, so every order starts on the right sample.

use ct_core::{Ctx, Finger, Note, Touch};
use ct_dsp::synth::{StartKind, VoiceAllocator, VoiceEvent};

pub enum Do {
    /// `fresh` is false when the same key is struck again while it still rings.
    Start { key: u8, vel: f32, fresh: bool },
    Release,
    /// Silence the voice within a few milliseconds.
    Cut,
    /// Add samples `from..to`; the gain glides between the two values. Answer false when silent.
    Render { from: usize, to: usize, gain: (f32, f32) },
}

pub struct Poly<const N: usize> {
    va: VoiceAllocator<N>,
    pub touch: Touch,
    pub finger: [Finger; N],
    pub key: [u8; N],
    down: [bool; 128],
}

impl<const N: usize> Poly<N> {
    pub fn new() -> Self {
        Self { va: VoiceAllocator::new(), touch: Touch::default(), finger: [Finger::default(); N], key: [60; N], down: [false; 128] }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.va.prepare(sr);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.va.reset();
        self.touch.reset();
        self.finger = [Finger::default(); N];
        self.down = [false; 128];
    }
    fn event(&mut self, e: VoiceEvent, f: &mut impl FnMut(usize, &Finger, Do) -> bool) {
        match e {
            VoiceEvent::Start { voice, note, velocity, kind } => {
                self.key[voice] = note;
                let fresh = kind == StartKind::Fresh;
                if fresh {
                    self.finger[voice].start(&self.touch, note);
                }
                f(voice, &self.finger[voice], Do::Start { key: note, vel: velocity, fresh });
            }
            VoiceEvent::Release { voice } => {
                f(voice, &self.finger[voice], Do::Release);
            }
        }
    }
    pub fn run(&mut self, c: &Ctx, mut f: impl FnMut(usize, &Finger, Do) -> bool) {
        for n in c.notes {
            self.touch.note(n);
            match *n {
                Note::On { key, vel, .. } => {
                    self.down[key as usize & 127] = vel > 0.0;
                    self.va.note_on(key & 127, vel);
                }
                Note::Off { key, .. } => {
                    self.down[key as usize & 127] = false;
                    self.va.note_off(key & 127);
                }
                Note::Cc { cc: 64, v, .. } => self.va.set_pedal(v >= 0.5),
                Note::AllOff => {
                    self.down = [false; 128];
                    self.va.all_notes_off();
                    for v in 0..N {
                        f(v, &self.finger[v], Do::Cut);
                    }
                }
                _ => {}
            }
        }
        while let Some(e) = self.va.next_event() {
            self.event(e, &mut f);
        }
        for v in 0..N {
            if self.va.is_active(v) {
                let key = self.key[v];
                self.finger[v].follow(&self.touch, key, self.down[key as usize & 127], c.n, c.sr);
            }
        }
        let mut from = 0;
        while from < c.n {
            let before: [f32; N] = std::array::from_fn(|v| self.va.gain(v));
            // What starts at the end of this piece: one voice, or several if a chord took over a chord.
            let (mut to, mut event, mut next, mut count) = (from, None, [None; N], 0);
            while to < c.n && event.is_none() {
                self.va.tick();
                to += 1;
                event = self.va.next_event();
                // Notes come at the start of a chunk, so without a fade the rest is as now.
                if event.is_none() && (0..N).all(|v| self.va.gain(v) >= 1.0) {
                    to = c.n;
                }
            }
            while let Some(e) = event {
                next[count] = Some(e);
                count += 1;
                event = if count < N { self.va.next_event() } else { None };
            }
            for v in 0..N {
                if !self.va.is_active(v) {
                    continue;
                }
                let restarts = next.iter().flatten().any(|e| matches!(e, VoiceEvent::Start { voice, .. } if *voice == v));
                let gain = (before[v], if restarts { 0.0 } else { self.va.gain(v).max(0.0) });
                if !f(v, &self.finger[v], Do::Render { from, to, gain }) && !restarts {
                    self.va.voice_finished(v);
                }
            }
            next.into_iter().flatten().for_each(|e| self.event(e, &mut f));
            while let Some(e) = self.va.next_event() {
                self.event(e, &mut f);
            }
            from = to;
        }
    }
}
