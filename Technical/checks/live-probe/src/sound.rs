//! What the probes sound like: a wire with a delay and a tone, plain sines for notes, tones in more
//! outputs, or nothing.

use crate::plugins::{MORE_OUTS, probe};
use clack_plugin::prelude::Audio;
use ct_core::{Ctx, Note, Processor};
use std::f32::consts::TAU;

pub const DELAYS: [usize; 4] = [0, 82, 1024, 4096];
const LINE: usize = 8192;

/// Passes sound on, late by exactly what it reports.
pub struct Wire {
    line: Vec<[f32; 2]>,
    at: usize,
    phase: f32,
    loud: f32,
}
impl Wire {
    pub fn new() -> Self {
        Self { line: vec![[0.0; 2]; LINE], at: 0, phase: 0.0, loud: 0.0 }
    }
}
impl Processor for Wire {
    fn prepare(&mut self, _sr: f32) {
        self.reset();
    }
    fn reset(&mut self) {
        self.line.fill([0.0; 2]);
        self.phase = 0.0;
    }
    fn latency_for(&self, p: &dyn Fn(usize) -> f32) -> usize {
        DELAYS[p(probe::DELAY) as usize]
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        let late = DELAYS[c.choice(probe::DELAY)];
        let loud = if c.on(probe::TONE) { 0.1 } else { 0.0 };
        for (l, r) in l.iter_mut().zip(r) {
            self.loud += (loud - self.loud) * 0.002;
            self.phase = (self.phase + 1000.0 / c.sr).fract();
            let tone = self.loud * (TAU * self.phase).sin();
            self.line[self.at] = [*l + tone, *r + tone];
            [*l, *r] = self.line[(self.at + LINE - late) % LINE];
            self.at = (self.at + 1) % LINE;
        }
    }
}

pub struct Silent;
impl Processor for Silent {
    fn prepare(&mut self, _sr: f32) {}
    fn reset(&mut self) {}
    fn process(&mut self, _c: &mut Ctx, _l: &mut [f32], _r: &mut [f32]) {}
}

#[derive(Clone, Copy, Default)]
struct Voice {
    key: u8,
    ch: u8,
    held: bool,
    vel: f32,
    /// Bend in semitones, pressure and slide.
    touch: [f32; 3],
    phase: f32,
    loud: f32,
}
/// One sine per note, on top of what comes in. Bend, pressure (louder) and slide (an octave on top) go to the note they are
/// meant for, so that MPE can be heard.
#[derive(Default)]
pub struct Sines {
    voices: [Voice; 16],
    /// What each channel holds, for its next note.
    channels: [[f32; 3]; 16],
}
impl Sines {
    fn touch(&mut self, what: usize, v: f32, ch: u8, key: Option<u8>) {
        if key.is_none() {
            self.channels[ch as usize][what] = v;
        }
        let meant = |x: &&mut Voice| key.map_or(ch == 0 || x.ch == ch, |k| x.key == k && x.ch == ch);
        self.voices.iter_mut().filter(meant).for_each(|x| x.touch[what] = v);
    }
    fn note(&mut self, n: Note) {
        match n {
            Note::On { key, vel, ch } => {
                let rank = |v: &Voice| if v.held { 1.0 } else { v.loud };
                let free = (0..16).min_by(|a, b| rank(&self.voices[*a]).total_cmp(&rank(&self.voices[*b]))).unwrap_or(0);
                self.voices[free] = Voice { key, ch, vel, held: true, touch: self.channels[ch as usize], ..Voice::default() };
            }
            Note::Off { key, ch, .. } => self.voices.iter_mut().filter(|v| v.key == key && v.ch == ch).for_each(|v| v.held = false),
            Note::Bend { semis, ch, key } => self.touch(0, semis, ch, key),
            Note::Pressure { v, ch, key } => self.touch(1, v, ch, key),
            Note::Timbre { v, ch, key } => self.touch(2, v, ch, key),
            Note::AllOff => self.voices.iter_mut().for_each(|v| v.held = false),
            _ => {}
        }
    }
}
impl Processor for Sines {
    fn prepare(&mut self, _sr: f32) {
        self.reset();
    }
    fn reset(&mut self) {
        *self = Self::default();
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        for n in c.notes {
            self.note(*n);
        }
        for v in self.voices.iter_mut().filter(|v| v.held || v.loud > 1e-5) {
            let [bend, pressure, slide] = v.touch;
            let step = 440.0 * 2f32.powf((v.key as f32 + bend - 69.0) / 12.0) / c.sr;
            let loud = if v.held { 0.08 * v.vel * (1.0 + pressure) } else { 0.0 };
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                v.loud += (loud - v.loud) * 0.002;
                v.phase = (v.phase + step).fract();
                let x = v.loud * ((TAU * v.phase).sin() + 0.5 * slide * (2.0 * TAU * v.phase).sin());
                *l += x;
                *r += x;
            }
        }
    }
}

/// A quiet tone in each output after the main one: 330, 440, 550 and 660 Hz.
#[derive(Default)]
pub struct Hums([(f32, f32); MORE_OUTS]);
impl Hums {
    pub fn play(&mut self, audio: &mut Audio, on: [bool; MORE_OUTS], sr: f32) {
        for (k, (phase, loud)) in self.0.iter_mut().enumerate() {
            let Some(mut port) = audio.output_port(k + 1) else { continue };
            let Some(mut ch) = port.channels().ok().and_then(|c| c.into_f32()) else { continue };
            let (start, goal) = ((*phase, *loud), if on[k] { 0.05 } else { 0.0 });
            for c in 0..ch.channel_count() {
                (*phase, *loud) = start;
                for x in ch.channel_mut(c).into_iter().flatten() {
                    *loud += (goal - *loud) * 0.002;
                    *phase = (*phase + 110.0 * (k + 3) as f32 / sr).fract();
                    *x = *loud * (TAU * *phase).sin();
                }
            }
        }
    }
}
