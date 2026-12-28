//! Voices under fingers: allocation, glide, pedal, stealing, pressure, slide, bend and vibrato.
//! Began as the file of Sextet, Bend and Partials; this copy also rests when nothing fades.

use ct_core::{Ctx, Finger, Note, Touch};
use ct_dsp::synth::{StartKind, VoiceAllocator, VoiceEvent, VoiceMode};
use ct_dsp::util::sin_turns;

/// What one sounding voice needs to know about its finger, renewed every chunk.
#[derive(Clone, Copy, Default)]
pub struct Hand {
    pub note: u8,
    pub vel: f32,
    /// MIDI note with glide and bend.
    pub pitch: f32,
    /// 0..=1, smoothed.
    pub press: f32,
    pub slide: f32,
    /// Vibrato movement, -1..=1.
    pub vib: f32,
    /// Fade of a stolen voice at the start and end of the segment; normally 1.
    pub gain: [f32; 2],
    finger: Finger,
    held: bool,
    lfo: f32,
}

pub trait Bank {
    /// Begin a note. `Legato` only changes the pitch.
    fn start(&mut self, v: usize, hand: &Hand, kind: StartKind);
    /// `quick`: everything must stop.
    fn release(&mut self, v: usize, quick: bool);
    /// Add samples `from..to` of the chunk; false when the voice has become silent.
    fn render(&mut self, v: usize, hand: &Hand, from: usize, to: usize) -> bool;
}

pub struct Hands<const N: usize> {
    va: VoiceAllocator<N>,
    pub touch: Touch,
    pub hand: [Hand; N],
    /// Voice that started last, for the picture.
    pub newest: usize,
}

impl<const N: usize> Hands<N> {
    pub fn new() -> Self {
        Self { va: VoiceAllocator::new(), touch: Touch::default(), hand: [Hand::default(); N], newest: 0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.va.prepare(sr);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.va.reset();
        self.touch.reset();
        self.hand = [Hand::default(); N];
        self.newest = 0;
    }
    pub fn is_active(&self, v: usize) -> bool {
        self.va.is_active(v)
    }
    pub fn sounding(&self) -> usize {
        (0..N).filter(|&v| self.va.is_active(v)).count()
    }
    /// `mode` 0 poly, 1 mono, 2 legato. Call once per chunk.
    pub fn run(&mut self, c: &Ctx, mode: usize, glide_ms: f32, bank: &mut impl Bank) {
        self.va.set_mode([VoiceMode::Poly, VoiceMode::Mono, VoiceMode::Legato][mode.min(2)]);
        self.va.set_glide_ms(if glide_ms < 0.5 { 0.0 } else { glide_ms });
        for n in c.notes {
            self.touch.note(n);
            match *n {
                Note::On { key, vel, .. } => self.va.note_on(key, vel),
                Note::Off { key, .. } => self.va.note_off(key),
                Note::Cc { cc: 64, v, .. } => self.va.set_pedal(v >= 0.5),
                Note::AllOff => {
                    self.va.all_notes_off();
                    (0..N).filter(|&v| self.va.is_active(v)).for_each(|v| bank.release(v, true));
                }
                _ => {}
            }
        }
        self.events(bank);
        for (v, h) in self.hand.iter_mut().enumerate() {
            if !self.va.is_active(v) {
                continue;
            }
            h.finger.follow(&self.touch, h.note, h.held, c.n, c.sr);
            (h.press, h.slide) = (h.finger.pressure, h.finger.slide);
            h.lfo = (h.lfo + 5.4 * c.n as f32 / c.sr).fract();
            h.vib = sin_turns(h.lfo);
        }
        let mut from = 0;
        for i in 0..c.n {
            self.va.tick();
            // Stolen voices have just faded out, several at once if a chord was struck: finish all of them before
            // their new notes begin.
            if let Some(first) = self.va.next_event() {
                let mut waiting = [None; N];
                let (mut next, mut count) = (Some(first), 0);
                while let Some(e) = next {
                    if let VoiceEvent::Start { voice, .. } = e {
                        self.hand[voice].gain[1] = 0.0;
                    }
                    waiting[count] = Some(e);
                    count += 1;
                    next = if count < N { self.va.next_event() } else { None };
                }
                self.render(from, i, bank);
                from = i;
                waiting.into_iter().flatten().for_each(|e| self.event(e, bank));
                self.events(bank);
            }
            let mut fading = false;
            for (v, h) in self.hand.iter_mut().enumerate() {
                h.gain[1] = self.va.gain(v).max(0.0);
                fading |= h.gain[1] < 1.0;
            }
            // Notes come at the start of a chunk, so without a fade or a glide the rest is as now.
            if !fading && glide_ms < 0.5 {
                break;
            }
        }
        self.render(from, c.n, bank);
    }
    fn render(&mut self, from: usize, to: usize, bank: &mut impl Bank) {
        if to <= from {
            return;
        }
        for v in 0..N {
            if !self.va.is_active(v) {
                continue;
            }
            let h = &mut self.hand[v];
            h.pitch = self.va.pitch(v) + h.finger.bend;
            // At gain 0 the voice already belongs to a note that has yet to start.
            if !bank.render(v, h, from, to) && h.gain[1] > 0.0 {
                self.va.voice_finished(v);
            }
            h.gain[0] = h.gain[1];
        }
    }
    fn events(&mut self, bank: &mut impl Bank) {
        while let Some(e) = self.va.next_event() {
            self.event(e, bank);
        }
    }
    fn event(&mut self, e: VoiceEvent, bank: &mut impl Bank) {
        match e {
            VoiceEvent::Start { voice, note, velocity, kind } => {
                let h = &mut self.hand[voice];
                (h.note, h.vel, h.held) = (note, velocity, true);
                if kind != StartKind::Legato {
                    h.finger.start(&self.touch, note);
                    h.lfo = 0.0;
                }
                h.gain = [1.0; 2];
                bank.start(voice, h, kind);
                self.newest = voice;
            }
            VoiceEvent::Release { voice } => {
                self.hand[voice].held = false;
                bank.release(voice, false);
            }
        }
    }
}
