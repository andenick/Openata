//! The host's audio thread, translated for `ct_core::Engine`.

use crate::main_thread::{Host, Main, apply_param, flush_params, select_mode, send_edits};
use clack_extensions::{params::PluginAudioProcessorParams, tail::*};
use clack_plugin::{
    events::{Pckn, event_types::*, spaces::CoreEventSpace},
    prelude::*,
    process::audio::{InputChannels, OutputChannels},
};
use ct_core::{Engine, Note, Timed, Transport, engine::MAX_NOTES_PER_BLOCK};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Dense automation is applied at most this often, so a block is never cut into slivers.
const MIN_SEGMENT: u32 = 16;
/// Most notes with an id that are followed at once.
const HELD: usize = 128;

pub struct Audio<'a> {
    host: HostAudioProcessorHandle<'a>,
    shared: &'a Host<'a>,
    engine: Engine,
    l: Vec<f32>,
    r: Vec<f32>,
    side: [Vec<f32>; 2],
    notes: Vec<Timed>,
    out: Vec<Timed>,
    /// Held notes that have an id, and those that ended in this block.
    held: Vec<Pckn>,
    ended: Vec<Pckn>,
    sr: f64,
    timeline: crate::timeline::Timeline,
    /// Samples since the latency last differed from what the host knows, once it does.
    latency_wait: Option<u32>,
    /// The host plays: a reset now is heard, and one before the next start is not.
    running: bool,
}

impl<'a> PluginAudioProcessor<'a, Host<'a>, Main<'a>> for Audio<'a> {
    fn activate(
        host: HostAudioProcessorHandle<'a>,
        _main: &Main<'a>,
        shared: &'a Host<'a>,
        cfg: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        let mut engine = Engine::new(&shared.plugin.def, shared.state.clone());
        engine.prepare(cfg.sample_rate as f32);
        // Copies that start together, as they do when a set loads, would all do their Fourier transforms
        // in the same block. Steps of five land neighbours on different blocks for every hop and buffer
        // size in use.
        static STARTED: AtomicU32 = AtomicU32::new(0);
        let apart = STARTED.fetch_add(5, Relaxed) as usize % 32;
        let keeps = engine.set_start(apart * 64);
        // Some effects reserve a long host render tail at activation, then
        // shorten their internal sleep timeout once they see a route. Silent
        // warm-up must not shrink that reservation for subsequent automation.
        let reserved_tail = engine.tail();
        if engine.def.kind == ct_core::Kind::Effect {
            // Some work only happens in the first block, such as computing a room. Do it while there is
            // time. More silence sets apart those that have no start of their own, until the next reset.
            for _ in 0..1 + if keeps { 0 } else { apart } {
                engine.process(&mut [0.0; 64], &mut [0.0; 64], None, &[], Transport::default(), &mut vec![]);
            }
            shared.state.snap.store(true, Relaxed);
        }
        shared.latency.store(engine.latency() as u32, Relaxed);
        let tail = reserved_tail.max(engine.tail()) as f64 * cfg.sample_rate;
        shared.tail.store(tail.min(i32::MAX as f64) as u32, Relaxed);
        engine.rewind_clock();
        shared.state.clock.activate(cfg.max_frames_count);
        shared.active.store(true, Relaxed);
        let n = cfg.max_frames_count as usize;
        let buf = || vec![0.0; n];
        Ok(Self {
            host,
            shared,
            engine,
            l: buf(),
            r: buf(),
            side: [buf(), buf()],
            notes: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
            out: Vec::with_capacity(MAX_NOTES_PER_BLOCK),
            held: Vec::with_capacity(HELD),
            ended: Vec::with_capacity(HELD),
            sr: cfg.sample_rate,
            timeline: crate::timeline::Timeline::new(&shared.state.clock),
            latency_wait: None,
            running: false,
        })
    }
    fn deactivate(self, _main: &Main<'a>) {
        self.shared.state.clock.activate(0);
        self.shared.active.store(false, Relaxed);
    }
    fn start_processing(&mut self) -> Result<(), PluginError> {
        self.running = true;
        Ok(())
    }
    fn stop_processing(&mut self) {
        self.running = false;
    }
    fn reset(&mut self) {
        if self.running { self.engine.stop() } else { self.engine.reset() }
        self.held.clear();
    }

    fn process(&mut self, process: Process, mut audio: clack_plugin::prelude::Audio, events: Events) -> Result<ProcessStatus, PluginError> {
        let n = (audio.frames_count() as usize).min(self.l.len());
        let clock = &self.shared.state.clock;
        if let Some(t) = process.transport {
            self.timeline.update(t, clock, self.sr);
        }
        if n == 0 {
            for event in events.input.iter() {
                if let Some(CoreEventSpace::Transport(t)) = event.as_core_event() {
                    self.timeline.update(t, clock, self.sr);
                }
            }
            // Live sends parameter changes in empty blocks.
            PluginAudioProcessorParams::flush(self, events.input, events.output);
            return Ok(ProcessStatus::Continue);
        }
        let _fast = ct_core::engine::FlushDenormals::new();
        clock.frames.store(n as u32, Relaxed);
        let is_effect = self.engine.def.kind != ct_core::Kind::Instrument;
        read_port(&audio, if is_effect { 0 } else { usize::MAX }, &mut self.l[..n], &mut self.r[..n]);
        let side = self.engine.def.sidechain && {
            let [a, b] = &mut self.side;
            read_port(&audio, is_effect as usize, &mut a[..n], &mut b[..n])
        };
        self.out.clear();
        let (mut from, mut idx, count) = (0u32, 0u32, events.input.len());
        if count == 0 && !self.timeline.ramping() {
            // VST3 hosts are never told that a plugin sleeps, so it has to see to that itself.
            let sc = side.then(|| (&self.side[0][..n], &self.side[1][..n]));
            if self.engine.rest(&mut self.l[..n], &mut self.r[..n], sc, self.timeline.now) {
                self.timeline.span(n as u32, self.sr);
                from = n as u32;
            }
        }
        let mut stamp=None;
        while from < n as u32 {
            // Everything due at `from`, then up to the next parameter change.
            self.notes.clear();
            let mut to = n as u32;
            while idx < count {
                let Some(e) = events.input.get(idx) else { break };
                let at = e.header().time().min(n as u32 - 1);
                // Transport changes are sample-accurate, even closer than the
                // automation coalescing interval or in a block with no notes.
                if self.timeline.ramping() && at >= from + ct_core::CHUNK as u32 {
                    to = from + ct_core::CHUNK as u32;
                    break;
                }
                if let Some(CoreEventSpace::Transport(time)) = e.as_core_event() {
                    if at > from {
                        to = at;
                        break;
                    }
                    self.timeline.update(time, clock, self.sr);
                    idx += 1;
                    continue;
                }
                let is_param = matches!(e.as_core_event(), Some(CoreEventSpace::ParamValue(_)));
                if (is_param && at >= from + MIN_SEGMENT)
                    || (self.notes.len() == MAX_NOTES_PER_BLOCK && at > from + self.notes.last().unwrap().at)
                {
                    to = at;
                    break;
                }
                if stamp!=Some(e.header().time()){
                    select_mode(&self.shared.state,events.input,idx);
                    stamp=Some(e.header().time());
                }
                if !apply_param(&self.shared.state, e)
                    && let Some(note) = read_note(e)
                    && let Some(note) = ct_core::engine::admit(&mut self.notes, note, |n| n.note)
                    && self.is_current(e)
                {
                    if matches!(note, Note::AllOff | Note::SoundOff) {
                        for p in self.held.drain(..) {
                            if self.ended.len() < HELD {
                                self.ended.push(p);
                            }
                        }
                    }
                    self.notes.push(Timed { at: at.saturating_sub(from), note });
                }
                idx += 1;
            }
            if self.timeline.ramping() {
                to = to.min(from + ct_core::CHUNK as u32);
            }
            let transport = self.timeline.span(to - from, self.sr);
            let (a, b) = (from as usize, to as usize);
            let sc = side.then(|| (&self.side[0][a..b], &self.side[1][a..b]));
            let start = self.out.len();
            self.engine.process(&mut self.l[a..b], &mut self.r[a..b], sc, &self.notes, transport, &mut self.out);
            self.out[start..].iter_mut().for_each(|t| t.at += from);
            from = to;
        }

        write_port(&mut audio, &self.l[..n], &self.r[..n]);
        for t in &self.out {
            write_note(events.output, t);
        }
        send_edits(&self.shared.state, events.output);
        for p in self.ended.drain(..) {
            let _ = events.output.try_push(NoteEndEvent::new(n as u32 - 1, p));
        }
        self.watch_latency(n as u32);

        // Plugins that send notes must keep running to hear the transport.
        let may_sleep = self.engine.def.kind != ct_core::Kind::Midi && !self.engine.is_moving() && self.engine.is_quiet();
        Ok(if may_sleep { ProcessStatus::Sleep } else { ProcessStatus::Continue })
    }
}

impl Audio<'_> {
    /// False for an expression whose note is over. A note id belongs to the latest note that has it, but
    /// the VST3 wrapper keeps every note until it hears of its end, and repeats an expression for each
    /// note that ever had the id. So a bend would also reach the key an earlier note was on.
    fn is_current(&mut self, e: &UnknownEvent) -> bool {
        let same = |a: &Pckn, b: &Pckn| a.raw_note_id() == b.raw_note_id();
        match e.as_core_event() {
            Some(CoreEventSpace::NoteOn(n)) if n.pckn().raw_note_id() >= 0 => {
                let p = n.pckn();
                self.held.retain(|h| !same(h, &p));
                // Ending the old note now would end this one with it.
                self.ended.retain(|h| !same(h, &p) || h.raw_channel() != p.raw_channel());
                if self.held.len() == HELD {
                    self.held.remove(0);
                }
                self.held.push(p);
            }
            Some(CoreEventSpace::NoteOff(n)) => {
                if let Some(i) = self.held.iter().position(|h| same(h, &n.pckn())) {
                    let p = self.held.remove(i);
                    if self.ended.len() < HELD {
                        self.ended.push(p);
                    }
                }
            }
            Some(CoreEventSpace::NoteChoke(n)) => {
                if let Some(i) = self.held.iter().position(|h| same(h, &n.pckn())) {
                    let p = self.held.remove(i);
                    if self.ended.len() < HELD { self.ended.push(p); }
                }
            }
            Some(CoreEventSpace::NoteExpression(x)) if x.pckn().raw_note_id() >= 0 => {
                return self.held.iter().any(|h| same(h, &x.pckn()) && h.matches(&x.pckn()));
            }
            _ => {}
        }
        true
    }

    /// Ask for a restart once a changed latency has been still for a third of a second, so
    /// turning a lookahead knob does not interrupt the sound on every step.
    fn watch_latency(&mut self, n: u32) {
        if self.engine.latency() as u32 == self.shared.latency.load(Relaxed) {
            self.latency_wait = None;
            return;
        }
        let limit = (self.sr * 0.33) as u32;
        let w = self.latency_wait.unwrap_or(0);
        if w < limit && w + n >= limit {
            self.host.request_restart();
        }
        self.latency_wait = Some(w.saturating_add(n));
    }
}

impl PluginAudioProcessorParams for Audio<'_> {
    fn flush(&mut self, input: &InputEvents, output: &mut OutputEvents) {
        flush_params(&self.shared.state,input);
        send_edits(&self.shared.state, output);
    }
}
impl PluginTailImpl for Audio<'_> {
    fn get(&self) -> TailLength {
        TailLength::Finite(self.shared.tail.load(Relaxed))
    }
}

/// VST3 hosts may give null as the address of a channel that nobody uses (ivstaudioprocessor.h).
/// Turning such a channel into a slice would crash, so look at the address first.
fn is_there<S>(channels: &[*mut S], c: u32) -> bool {
    channels.get(c as usize).is_some_and(|x| !x.is_null())
}
/// Copies a port into two channels. Mono becomes both; a missing port or channel becomes silence.
/// False if nothing is there.
fn read_port(audio: &clack_plugin::prelude::Audio, port: usize, l: &mut [f32], r: &mut [f32]) -> bool {
    fn read<S: Copy>(ch: InputChannels<S>, f32: impl Fn(S) -> f32, out: [&mut [f32]; 2]) -> bool {
        let mut any = false;
        for (c, out) in (0..).zip(out) {
            let c = if ch.channel_count() == 1 { 0 } else { c };
            if is_there(ch.raw_data(), c)
                && let Some(x) = ch.channel(c)
            {
                out.iter_mut().zip(x).for_each(|(o, x)| *o = f32(*x));
                any = true;
            }
        }
        any
    }
    l.fill(0.0);
    r.fill(0.0);
    match audio.input_port(port).and_then(|p| p.channels().ok()) {
        Some(SampleType::F32(ch) | SampleType::Both(ch, _)) => read(ch, |x| x, [l, r]),
        Some(SampleType::F64(ch)) => read(ch, |x| x as f32, [l, r]),
        None => false,
    }
}
fn write_port(audio: &mut clack_plugin::prelude::Audio, l: &[f32], r: &[f32]) {
    fn write<S: Copy>(mut ch: OutputChannels<S>, main: bool, sample: impl Fn(f32) -> S, l: &[f32], r: &[f32]) {
        let channels = ch.channel_count();
        for c in 0..channels {
            if !is_there(ch.raw_data(), c) {
                continue;
            }
            let Some(out) = ch.channel_mut(c) else { continue };
            let out = out.iter_mut().zip(l.iter().zip(r));
            match (main, c, channels) {
                (true, 0, 1) => out.for_each(|(o, (l, r))| *o = sample(0.5 * (l + r))),
                (true, 0, _) => out.for_each(|(o, (l, _))| *o = sample(*l)),
                (true, 1, _) => out.for_each(|(o, (_, r))| *o = sample(*r)),
                _ => out.for_each(|(o, _)| *o = sample(0.0)),
            }
        }
    }
    for port in 0..audio.output_port_count() {
        let Some(mut p) = audio.output_port(port) else { continue };
        match p.channels() {
            Ok(SampleType::F32(ch) | SampleType::Both(ch, _)) => write(ch, port == 0, |x| x, l, r),
            Ok(SampleType::F64(ch)) => write(ch, port == 0, |x| x as f64, l, r),
            Err(_) => {}
        }
    }
}

fn read_note(e: &UnknownEvent) -> Option<Note> {
    let key = |p: Pckn| u8::try_from(p.raw_key()).ok().filter(|k| *k < 128);
    let ch = |p: Pckn| u8::try_from(p.raw_channel()).unwrap_or(0).min(15);
    Some(match e.as_core_event()? {
        CoreEventSpace::NoteOn(n) => Note::On { key: key(n.pckn())?, vel: n.velocity().clamp(0.0, 1.0) as f32, ch: ch(n.pckn()) },
        CoreEventSpace::NoteOff(n) => match key(n.pckn()) {
            Some(k) => Note::Off { key: k, vel: n.velocity().clamp(0.0, 1.0) as f32, ch: ch(n.pckn()) },
            None => Note::AllOff,
        },
        CoreEventSpace::NoteChoke(n) => match key(n.pckn()) {
            Some(k) => Note::Off { key: k, vel: 1.0, ch: ch(n.pckn()) },
            None => Note::SoundOff,
        },
        CoreEventSpace::NoteExpression(x) => {
            let (key, ch, v) = (key(x.pckn()), ch(x.pckn()), x.value() as f32);
            if !v.is_finite() {
                return None;
            }
            match x.expression_type()? {
                NoteExpressionType::Tuning => Note::Bend { semis: v, ch, key },
                NoteExpressionType::Pressure => Note::Pressure { v: v.clamp(0.0, 1.0), ch, key },
                NoteExpressionType::Brightness => Note::Timbre { v: v.clamp(0.0, 1.0), ch, key },
                _ => return None,
            }
        }
        CoreEventSpace::Midi(m) => {
            let [s, a, b] = m.data();
            let (ch, a, b) = (s & 15, a & 127, b & 127);
            let u = |x: u8| x as f32 / 127.0;
            match s & 0xf0 {
                0x90 if b > 0 => Note::On { key: a, vel: u(b), ch },
                0x80 | 0x90 => Note::Off { key: a, vel: u(b), ch },
                0xa0 => Note::Pressure { v: u(b), ch, key: Some(a) },
                0xb0 if a == 120 => Note::SoundOff,
                0xb0 if a == 123 => Note::AllOff,
                0xb0 if a == 74 => Note::Timbre { v: u(b), ch, key: None },
                0xb0 => Note::Cc { cc: a, v: u(b), ch },
                0xd0 => Note::Pressure { v: u(a), ch, key: None },
                0xe0 => {
                    let x = (((b as i32) << 7 | a as i32) - 8192) as f32 / 8192.0;
                    // MPE's defaults: two semitones on the master channel, 48 on note channels.
                    Note::Bend { semis: x * if ch == 0 { 2.0 } else { 48.0 }, ch, key: None }
                }
                _ => return None,
            }
        }
        _ => return None,
    })
}

fn write_note(out: &mut OutputEvents, t: &Timed) {
    let p = |key: u8, ch: u8| Pckn::new(0u16, ch as u16, key as u16, clack_plugin::events::Match::All);
    let midi = |s: u8, a: u8, v: f32| MidiEvent::new(t.at, 0, [s, a, (v * 127.0).round().clamp(0.0, 127.0) as u8]);
    let _ = match t.note {
        Note::On { key, vel, ch } => out.try_push(NoteOnEvent::new(t.at, p(key, ch), vel as f64)),
        Note::Off { key, vel, ch } => out.try_push(NoteOffEvent::new(t.at, p(key, ch), vel as f64)),
        Note::Cc { cc, v, ch } => out.try_push(midi(0xb0 | ch, cc, v)),
        Note::Timbre { v, ch, .. } => out.try_push(midi(0xb0 | ch, 74, v)),
        Note::Pressure { v, ch, .. } => out.try_push(MidiEvent::new(t.at, 0, [0xd0 | ch, (v * 127.0) as u8 & 127, 0])),
        Note::Bend { semis, ch, .. } => {
            let x = ((semis / if ch == 0 { 2.0 } else { 48.0 } + 1.0) * 8192.0).clamp(0.0, 16383.0) as u16;
            out.try_push(MidiEvent::new(t.at, 0, [0xe0 | ch, (x & 127) as u8, (x >> 7) as u8]))
        }
        Note::AllOff => out.try_push(midi(0xb0, 123, 0.0)),
        Note::SoundOff => out.try_push(midi(0xb0, 120, 0.0)),
    };
}
