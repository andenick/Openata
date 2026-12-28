//! Stands between the host and our shell. Everything goes on to the shell; on the way it is counted.

use crate::{
    audio::Audio,
    main_thread::{Host, Main},
    plugins::{MORE_OUTS, Probe, Role, SIDE, after, numbers, probe::*},
    record::{Call, N, Record, thread},
    ruler::fill,
    sound::{DELAYS, Hums},
};
use clack_extensions::{
    audio_ports::*,
    clap_wrapper::vst3::{PluginAsVST3, PluginAsVST3Impl, SupportedNoteExpressions},
    gui::*,
    latency::*,
    note_ports::*,
    params::*,
    remote_controls::*,
    state::*,
    tail::*,
};
use clack_plugin::{
    events::{Pckn, event_types::*, spaces::CoreEventSpace},
    prelude::{Audio as Ports, *},
    stream::{InputStream, OutputStream},
    utils::Cookie,
};
use clap_sys::audio_buffer::clap_audio_buffer;
use ct_core::{Kind, serde_json};
use std::{
    ffi::CStr,
    fmt::Write as _,
    io::{Read, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

pub struct Frame;
impl Plugin for Frame {
    type AudioProcessor<'a> = FrameAudio<'a>;
    type Shared<'a> = FrameHost<'a>;
    type MainThread<'a> = FrameMain<'a>;

    // The same list as the shell's, and notes for one effect.
    fn declare_extensions(b: &mut PluginExtensions<Self>, host: Option<&FrameHost<'_>>) {
        b.register::<PluginAudioPorts>()
            .register::<PluginParams>()
            .register::<PluginState>()
            .register::<PluginLatency>()
            .register::<PluginTail>()
            .register::<PluginRemoteControls>()
            .register::<PluginGui>();
        if host.is_none_or(|h| h.shell.plugin.def.kind != Kind::Effect || h.role == Role::Listen) {
            b.register::<PluginNotePorts>().register::<PluginAsVST3>();
        }
    }
}

pub struct FrameHost<'a> {
    shell: Host<'a>,
    role: Role,
    record: Arc<Record>,
    /// Work for the main thread: tell the host about a mode, a number that moved or a latency.
    tell_mode: AtomicBool,
    tell_value: AtomicBool,
    tell_latency: AtomicBool,
}
impl<'a> PluginShared<'a> for FrameHost<'a> {}
impl<'a> FrameHost<'a> {
    pub fn new(handle: HostSharedHandle<'a>, probe: &'static Probe) -> Self {
        let shell = Host::new(handle, &probe.plugin);
        let record = Record::new(probe.plugin.def.name, shell.state.clone());
        let info = handle.info();
        let host = [info.name(), info.version()].map(|t| t.map_or(String::new(), |t| t.to_string_lossy().into_owned()));
        *record.host.lock().unwrap_or_else(|e| e.into_inner()) = host.join(" ");
        let no = || AtomicBool::new(false);
        Self { shell, role: probe.role, record, tell_mode: no(), tell_value: no(), tell_latency: no() }
    }
    fn plain(&self, i: usize) -> usize {
        self.shell.state.plain(i) as usize
    }
    fn ask(&self, what: &AtomicBool) {
        what.store(true, Relaxed);
        self.shell.handle.request_callback();
    }
    fn set_mode(&self, to: usize, by: N) {
        let (r, state) = (&self.record, &self.shell.state);
        let from = r.mode.swap(to as u32, Relaxed) as usize;
        if from == to {
            return;
        }
        r.add(by);
        r.set(N::TextsAsked, 0);
        for (k, knob) in r.knobs.iter().enumerate() {
            let was = state.norm(k);
            if self.plain(OWN) == 1 {
                r.own[from][k].set(was);
                state.store_norm(k, r.own[to][k].get());
            }
            knob.before.set(was);
            knob.after.set(state.norm(k));
            knob.since_mode.store(0, Relaxed);
        }
        self.ask(&self.tell_mode);
    }
    /// Looks at what the host sends before the shell acts on it.
    fn read(&self, input: &InputEvents) {
        let r = &self.record;
        r.raise(N::MostEvents, input.len() as u64);
        for e in input {
            match e.as_core_event() {
                Some(CoreEventSpace::ParamValue(p)) if self.role == Role::Modes => match p.param_id().map(|i| i.get()) {
                    Some(MODE_ID) if p.value().is_finite() => {
                        self.set_mode((p.value().round().max(0.0) as usize).min(MODES.len() - 1), N::ModeByHost);
                    }
                    Some(k) if (k as usize) < KNOBS => r.from_host(k as usize, p.value() as f32),
                    _ => {}
                },
                Some(CoreEventSpace::NoteOn(n)) => {
                    let p = n.pckn();
                    r.add(N::Notes);
                    if p.raw_note_id() >= 0 {
                        r.add(N::NotesWithId);
                    }
                    r.mark(N::NoteChannels, p.raw_channel() as u16);
                    r.set(N::LastId, (p.raw_note_id() as i64 + 1) as u64);
                    r.set(N::LastChannel, (p.raw_channel() as i64 + 1) as u64);
                    r.set(N::LastKey, p.raw_key().max(0) as u64);
                }
                Some(CoreEventSpace::NoteExpression(x)) => {
                    r.add(match x.expression_type() {
                        Some(NoteExpressionType::Tuning) => N::Tuning,
                        Some(NoteExpressionType::Pressure) => N::Pressure,
                        Some(NoteExpressionType::Brightness) => N::Brightness,
                        _ => N::Expression,
                    });
                    if x.pckn().raw_note_id() >= 0 {
                        r.add(N::ExpressionWithId);
                    }
                    if x.pckn().raw_channel() >= 0 {
                        r.mark(N::ExpressionChannels, x.pckn().raw_channel() as u16);
                    }
                }
                Some(CoreEventSpace::Midi(m)) => {
                    let [status, first, _] = m.data();
                    r.add(match (status & 0xf0, first) {
                        (0xe0, _) => N::MidiBend,
                        (0xd0, _) => N::MidiPressure,
                        (0xa0, _) => N::MidiPoly,
                        (0xb0, 74) => N::MidiSlide,
                        _ => N::MidiOther,
                    });
                    r.mark(N::MidiChannels, (status & 15).into());
                }
                _ => {}
            }
        }
    }
    /// A mode picked in our window becomes a normal parameter change.
    fn send_mode(&self, out: &mut OutputEvents) {
        let picked = self.record.picked.swap(0, Relaxed);
        if picked == 0 {
            return;
        }
        self.set_mode(picked as usize - 1, N::ModeByWindow);
        let id = ClapId::new(MODE_ID);
        let _ = out.try_push(ParamGestureBeginEvent::new(0, id));
        let _ = out.try_push(ParamValueEvent::new(0, id, Pckn::match_all(), (picked - 1) as f64));
        let _ = out.try_push(ParamGestureEndEvent::new(0, id));
    }
}

// ---- Audio thread -----------------------------------------------------------------------------

pub struct FrameAudio<'a> {
    shell: Audio<'a>,
    host: &'a FrameHost<'a>,
    rate: f32,
    running: bool,
    /// No block yet since the last activate.
    fresh: bool,
    thread: usize,
    /// Sidechain level in dB.
    side: f32,
    /// What the host knows of the number that moves, and samples since it was told.
    told: f32,
    wait: f32,
    hums: Hums,
}
impl<'a> PluginAudioProcessor<'a, FrameHost<'a>, FrameMain<'a>> for FrameAudio<'a> {
    fn activate(
        handle: HostAudioProcessorHandle<'a>,
        main: &FrameMain<'a>,
        host: &'a FrameHost<'a>,
        cfg: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        let r = &host.record;
        r.call(Call::Activate);
        r.set(N::Rate, cfg.sample_rate as u64);
        r.set(N::ToldMin, cfg.min_frames_count.into());
        r.set(N::ToldMax, cfg.max_frames_count.into());
        let before = host.shell.latency.load(Relaxed);
        let shell = Audio::activate(handle, &main.shell, &host.shell, cfg)?;
        if r.activates() > 1 && before != host.shell.latency.load(Relaxed) {
            r.add(N::DelayByRestart);
        }
        Ok(Self { shell, host, rate: cfg.sample_rate as f32, running: false, fresh: true, thread: 0, side: -100.0, told: 0.0, wait: 0.0, hums: Hums::default() })
    }
    fn deactivate(self, main: &FrameMain<'a>) {
        self.host.record.call(Call::Deactivate);
        self.shell.deactivate(&main.shell);
    }
    fn reset(&mut self) {
        self.host.record.call(Call::Reset);
        self.shell.reset();
    }
    fn start_processing(&mut self) -> Result<(), PluginError> {
        self.host.record.call(Call::Start);
        self.running = true;
        self.shell.start_processing()
    }
    fn stop_processing(&mut self) {
        self.host.record.call(Call::Stop);
        self.running = false;
        self.shell.stop_processing();
    }
    fn process(&mut self, process: Process, audio: Ports, events: Events) -> Result<ProcessStatus, PluginError> {
        let (host, r, n) = (self.host, &self.host.record, audio.frames_count());
        let playing = process.transport.is_some_and(|t| t.flags.contains(TransportFlags::IS_PLAYING));
        let song = process.steady_time.filter(|_| playing);
        self.count(n, song);
        host.read(events.input);
        host.send_mode(events.output);
        let (ins, outs) = audio.to_raw_buffers();
        let ins = ins.first().map(|b| [close(*b)]);
        let ins = ins.as_ref().map_or(&[][..], |b| &b[..]);
        for (i, b) in outs.iter_mut().enumerate() {
            *b = close(*b);
            r.mark(if b.data32.is_null() { N::OutsNull } else { N::OutsGiven }, i as u16);
        }
        if ins.iter().any(|b| b.data32.is_null()) {
            r.add(N::NullIn);
        }
        // SAFETY: here and below, the host's own buffers for this block, less those without an address.
        let audio = unsafe { Ports::from_raw_buffers(ins, outs, n) };
        if host.role == Role::Keys {
            self.hear(&audio, n);
        }
        let status = self.shell.process(process, audio, events);
        match host.role {
            Role::Modes => self.without_restart(),
            Role::Listen => self.show(0, (r.get(N::Notes) % 100) as f32 / 100.0, n),
            Role::Outs => {
                // SAFETY: as above; the shell is done with them.
                let mut audio = unsafe { Ports::from_raw_buffers(ins, outs, n) };
                self.hums.play(&mut audio, std::array::from_fn(|k| host.plain(k) == 1), self.rate);
                self.show(MORE_OUTS, r.get(N::OutsGiven).count_ones() as f32 / 8.0, n);
            }
            Role::Keys | Role::Many => {}
        }
        r.song.store(song.map_or(0, |s| s + n as u64), Relaxed);
        r.ended.store(r.micros(), Relaxed);
        status
    }
}
impl FrameAudio<'_> {
    fn count(&mut self, n: u32, song: Option<u64>) {
        let r = &self.host.record;
        r.add(N::Blocks);
        if r.on_main() {
            r.add(N::BlocksMain);
        }
        if self.thread != thread() {
            self.thread = thread();
            r.add(N::Threads);
        }
        if !self.running {
            r.add(N::Stopped);
        }
        if n == 0 {
            r.add(N::Empty);
        } else {
            r.lower(N::Smallest, n.into());
            r.raise(N::Largest, n.into());
            if n % 32 != 0 {
                r.add(N::Uneven);
            }
        }
        let fresh = std::mem::take(&mut self.fresh);
        if fresh {
            r.call(Call::FirstBlock);
        }
        let (ended, expected) = (r.ended.load(Relaxed), r.song.load(Relaxed));
        if ended == 0 {
            return;
        }
        let gap = r.micros() - ended;
        if fresh {
            r.set(N::GapUs, gap);
            r.raise(N::WorstGapUs, gap);
            r.set(N::JumpSamples, song.filter(|_| expected > 0).map_or(0, |s| s.saturating_sub(expected)));
        } else {
            r.raise(N::PauseUs, gap);
        }
    }
    /// The level at the sidechain, as text of the first control.
    fn hear(&mut self, audio: &Ports, n: u32) {
        let r = &self.host.record;
        let mut peak = 0f32;
        if let Some(ch) = audio.input_port(0).and_then(|p| p.channels().ok()).and_then(|c| c.into_f32()) {
            r.add(N::SideBlocks);
            for c in 0..ch.channel_count() {
                peak = ch.channel(c).unwrap_or(&[]).iter().fold(peak, |m, x| m.max(x.abs()));
            }
        }
        r.side_peak.set(r.side_peak.get().max(peak));
        self.side = (20.0 * peak.max(1e-5).log10()).max(self.side - 30.0 * n as f32 / self.rate);
        self.show(SIDE, side_norm(self.side), n);
    }
    /// Moves control `i`. The host is told at most twice a second.
    fn show(&mut self, i: usize, v: f32, n: u32) {
        self.host.shell.state.store_norm(i, v);
        self.wait += n as f32;
        if self.wait > 0.5 * self.rate && (v - self.told).abs() > 0.009 {
            (self.told, self.wait) = (v, 0.0);
            self.host.ask(&self.host.tell_value);
        }
    }
    /// "Latency only": the shell sees the new number in place and asks for no restart.
    fn without_restart(&mut self) {
        let host = self.host;
        let delay = DELAYS[host.plain(DELAY)] as u32;
        if host.plain(VIA) == 1 && host.shell.latency.swap(delay, Relaxed) != delay {
            host.record.add(N::DelayWithout);
            host.ask(&host.tell_latency);
        }
    }
}
impl PluginAudioProcessorParams for FrameAudio<'_> {
    fn flush(&mut self, input: &InputEvents, output: &mut OutputEvents) {
        self.host.record.add(N::FlushAudio);
        self.host.read(input);
        self.shell.flush(input, output);
        self.host.send_mode(output);
    }
}
impl PluginTailImpl for FrameAudio<'_> {
    fn get(&self) -> TailLength {
        self.shell.get()
    }
}

/// VST3 allows null as the address of a channel when nobody uses that input or output, and the shell
/// would go there. A port without a list of channels it skips.
pub fn close(mut b: clap_audio_buffer) -> clap_audio_buffer {
    // SAFETY: if there is a list, it is as long as the port has channels.
    let list = |b: &clap_audio_buffer| unsafe { std::slice::from_raw_parts(b.data32, b.channel_count as usize) };
    if !b.data32.is_null() && list(&b).iter().any(|c| c.is_null()) {
        b.data32 = std::ptr::null_mut();
    }
    b
}

/// -60 to 0 dB as 0..1.
fn side_norm(db: f32) -> f32 {
    (db / 60.0 + 1.0).clamp(0.0, 1.0)
}

// ---- Main thread ------------------------------------------------------------------------------

pub struct FrameMain<'a> {
    host: HostMainThreadHandle<'a>,
    shared: &'a FrameHost<'a>,
    shell: Main<'a>,
}
impl<'a> FrameMain<'a> {
    pub fn new(host: HostMainThreadHandle<'a>, shared: &'a FrameHost<'a>) -> Self {
        Self { host, shared, shell: Main::new(host, &shared.shell) }
    }
    fn rescan(&self, flags: ParamRescanFlags) {
        if let Some(p) = self.shared.shell.handle.get_extension::<HostParams>() {
            p.rescan(&self.host, flags);
        }
    }
    fn tell_mode(&self) {
        use ParamRescanFlags as F;
        let (r, state) = (&self.shared.record, &self.shared.shell.state);
        match self.shared.plain(AFTER) {
            after::TEXTS => self.rescan(F::VALUES | F::TEXT),
            after::NAMES => {
                r.names.store(r.mode.load(Relaxed) + 1, Relaxed);
                self.rescan(F::VALUES | F::TEXT | F::INFO);
            }
            after::MOVE => {
                self.rescan(F::VALUES | F::TEXT);
                for k in 0..KNOBS {
                    state.begin(k);
                    state.set_norm(k, state.norm(k));
                    state.end(k);
                }
                state.wake();
            }
            _ => return,
        }
        r.add(N::Told);
    }
    fn modes(&self) -> bool {
        self.shared.role == Role::Modes
    }
    /// The text of a control that only shows something.
    fn readout(&self, id: usize) -> Option<String> {
        let r = &self.shared.record;
        if self.shared.role != Role::Modes {
            let (first, all) = numbers(self.shared.role);
            let (_, n) = all.get(id.checked_sub(first)?)?;
            return Some(match n {
                N::NoteChannels => format!("{:016b}", r.get(*n)),
                N::OutsGiven | N::OutsNull => outputs(r.get(*n)),
                _ => r.get(*n).to_string(),
            });
        }
        if !READOUTS.contains(&id) {
            return None;
        }
        Some(match id - READOUTS.start {
            0 => r.gap_text(),
            1 => format!("{} samples", r.get(N::JumpSamples)),
            2 => r.activates().to_string(),
            3 => r.get(N::TextsAsked).to_string(),
            4 => r.knobs.iter().map(|k| k.since_mode.load(Relaxed)).sum::<u32>().to_string(),
            5 => format!("{} of 8", r.pulled_back()),
            6 => format!("{} to {}", r.get(N::Smallest), r.get(N::Largest)),
            _ => r.get(N::MostEvents).to_string(),
        })
    }
}
impl<'a> PluginMainThread<'a, FrameHost<'a>> for FrameMain<'a> {
    fn on_main_thread(&self) {
        self.shell.on_main_thread();
        if self.shared.tell_mode.swap(false, Relaxed) {
            self.tell_mode();
        }
        if self.shared.tell_value.swap(false, Relaxed) {
            self.rescan(ParamRescanFlags::VALUES);
        }
        if self.shared.tell_latency.swap(false, Relaxed)
            && let Some(l) = self.shared.shell.handle.get_extension::<HostLatency>()
        {
            l.changed(&self.host);
        }
    }
}

impl PluginMainThreadParams for FrameMain<'_> {
    fn count(&self) -> u32 {
        PluginMainThreadParams::count(&self.shell) + self.modes() as u32
    }
    fn get_info(&self, index: u32, w: &mut ParamInfoWriter) {
        let i = index as usize;
        let names = self.shared.record.names.load(Relaxed) as usize;
        if !self.modes() || i > MODE_AT && i - 1 != NOT_AUTOMATABLE || i < KNOBS && names == 0 {
            return self.shell.get_info(index - (self.modes() && i > MODE_AT) as u32, w);
        }
        let info = |id: usize, flags, name: &str, max: usize, default: f64, w: &mut ParamInfoWriter| {
            w.set(&ParamInfo {
                id: ClapId::new(id as u32),
                flags,
                cookie: Cookie::empty(),
                name: name.as_bytes(),
                module: b"",
                min_value: 0.0,
                max_value: max as f64,
                default_value: default,
            });
        };
        let spec = |i: usize| &self.shared.shell.plugin.def.params[i];
        use ParamInfoFlags as F;
        if i < KNOBS {
            let name = format!("{} {}", MODES[names - 1].0, i + 1);
            info(i, F::IS_AUTOMATABLE, &name, 1, spec(i).default as f64, w);
        } else if i == MODE_AT {
            info(MODE_ID as usize, F::IS_AUTOMATABLE | F::IS_STEPPED | F::IS_ENUM, "Mode", MODES.len() - 1, 0.0, w);
        } else {
            info(i - 1, F::empty(), spec(i - 1).name, 1, spec(i - 1).default as f64, w);
        }
    }
    fn get_value(&self, id: ClapId) -> Option<f64> {
        if self.modes() && id.get() == MODE_ID {
            return Some(self.shared.record.mode.load(Relaxed) as f64);
        }
        self.shell.get_value(id)
    }
    fn value_to_text(&self, id: ClapId, v: f64, w: &mut ParamDisplayWriter) -> std::fmt::Result {
        let (r, i) = (&self.shared.record, id.get() as usize);
        if let Some(t) = self.readout(i) {
            return w.write_str(&t);
        }
        match self.shared.role {
            Role::Modes if id.get() == MODE_ID => w.write_str(MODES[(v.round().max(0.0) as usize).min(MODES.len() - 1)].0),
            Role::Modes if i < KNOBS => {
                r.add(N::TextsAsked);
                w.write_str(&knob_text(v, r.mode.load(Relaxed) as usize))
            }
            Role::Keys if i == SIDE && v <= 0.0 => w.write_str("silent"),
            Role::Keys if i == SIDE => write!(w, "{:.0} dB", v * 60.0 - 60.0),
            _ => self.shell.value_to_text(id, v, w),
        }
    }
    fn text_to_value(&self, id: ClapId, text: &CStr) -> Option<f64> {
        let (i, t) = (id.get() as usize, text.to_str().ok()?.trim());
        let number = || t.split_whitespace().next()?.parse::<f64>().ok();
        if self.readout(i).is_some() {
            return self.shell.get_value(id);
        }
        match self.shared.role {
            Role::Modes if id.get() == MODE_ID => MODES.iter().position(|m| m.0.eq_ignore_ascii_case(t)).map(|m| m as f64),
            Role::Modes if i < KNOBS => number().map(|n| (n / 99.0).clamp(0.0, 1.0)),
            Role::Keys if i == SIDE && t == "silent" => Some(0.0),
            Role::Keys if i == SIDE => number().map(|n| side_norm(n as f32) as f64),
            _ => self.shell.text_to_value(id, text),
        }
    }
    fn flush(&self, input: &InputEvents, output: &mut OutputEvents) {
        self.shared.record.add(N::FlushMain);
        self.shared.read(input);
        self.shell.flush(input, output);
        self.shared.send_mode(output);
    }
}

/// Which outputs a mask names, such as "1 2 5".
pub fn outputs(mask: u64) -> String {
    let all: Vec<_> = (0..16).filter(|i| mask >> i & 1 == 1).map(|i| (i + 1).to_string()).collect();
    if all.is_empty() { "none".into() } else { all.join(" ") }
}

/// The position from 0 to 99, then signs that count up to the length of the mode.
pub fn knob_text(v: f64, mode: usize) -> String {
    fill(&format!("{:.0} ", v.clamp(0.0, 1.0) * 99.0), MODES[mode].1)
}

impl PluginStateImpl for FrameMain<'_> {
    fn save(&self, out: &mut OutputStream) -> Result<(), PluginError> {
        let (r, shell) = (&self.shared.record, &self.shared.shell);
        let mut v = shell.plugin.def.save(&shell.state);
        v["mode"] = r.mode.load(Relaxed).into();
        v["own"] = r.own.iter().map(|m| m.iter().map(|k| k.get()).collect::<Vec<_>>()).collect::<Vec<_>>().into();
        out.write_all(v.to_string().as_bytes())?;
        Ok(())
    }
    fn load(&self, input: &mut InputStream) -> Result<(), PluginError> {
        let mut text = String::new();
        input.read_to_string(&mut text)?;
        let v: serde_json::Value = serde_json::from_str(&text).map_err(|_| PluginError::Message("Saved state is not readable"))?;
        self.shell.load(&mut InputStream::from_reader(&mut text.as_bytes()))?;
        let r = &self.shared.record;
        r.mode.store(v["mode"].as_u64().unwrap_or(0).min(MODES.len() as u64 - 1) as u32, Relaxed);
        for (m, own) in r.own.iter().enumerate() {
            for (k, knob) in own.iter().enumerate() {
                knob.set(v["own"][m][k].as_f64().map_or(knob.get(), |x| x.clamp(0.0, 1.0) as f32));
            }
        }
        // The shell has told the host already, but before the mode was in place.
        self.rescan(ParamRescanFlags::VALUES);
        Ok(())
    }
}

// ---- Straight on to the shell, but for the outputs and the note input that it does not have ---

impl PluginAudioPortsImpl for FrameMain<'_> {
    fn count(&self, input: bool) -> u32 {
        let more = if self.shared.role == Role::Outs && !input { MORE_OUTS as u32 } else { 0 };
        PluginAudioPortsImpl::count(&self.shell, input) + more
    }
    fn get(&self, index: u32, input: bool, w: &mut AudioPortInfoWriter) {
        if input || index == 0 {
            return PluginAudioPortsImpl::get(&self.shell, index, input, w);
        }
        if index < PluginAudioPortsImpl::count(self, input) {
            w.set(&AudioPortInfo {
                id: ClapId::new(10 + index),
                name: format!("Out {}", index + 1).as_bytes(),
                channel_count: 2,
                flags: AudioPortFlags::empty(),
                port_type: Some(AudioPortType::STEREO),
                in_place_pair: None,
            });
        }
    }
}
impl PluginNotePortsImpl for FrameMain<'_> {
    fn count(&self, input: bool) -> u32 {
        if self.shared.role == Role::Listen { input as u32 } else { PluginNotePortsImpl::count(&self.shell, input) }
    }
    fn get(&self, index: u32, input: bool, w: &mut NotePortInfoWriter) {
        if self.shared.role != Role::Listen {
            return PluginNotePortsImpl::get(&self.shell, index, input, w);
        }
        if input && index == 0 {
            // As our instruments have it.
            w.set(&NotePortInfo {
                id: ClapId::new(0),
                name: b"Notes in",
                preferred_dialect: Some(NoteDialect::Clap),
                supported_dialects: NoteDialects::CLAP | NoteDialects::MIDI | NoteDialects::MIDI_MPE,
            });
        }
    }
}
impl PluginAsVST3Impl for FrameMain<'_> {
    fn num_midi_channels(&self, port: u32) -> u32 {
        self.shell.num_midi_channels(port)
    }
    fn supported_note_expressions(&self) -> SupportedNoteExpressions {
        self.shell.supported_note_expressions()
    }
}
impl PluginLatencyImpl for FrameMain<'_> {
    fn get(&self) -> u32 {
        PluginLatencyImpl::get(&self.shell)
    }
}
impl PluginRemoteControlsImpl for FrameMain<'_> {
    fn count(&self) -> u32 {
        PluginRemoteControlsImpl::count(&self.shell)
    }
    fn get(&self, index: u32, w: &mut RemoteControlsPageWriter) {
        PluginRemoteControlsImpl::get(&self.shell, index, w);
    }
}
impl PluginGuiImpl for FrameMain<'_> {
    fn is_api_supported(&self, c: GuiConfiguration) -> bool {
        self.shell.is_api_supported(c)
    }
    fn get_preferred_api(&self) -> Option<GuiConfiguration<'_>> {
        self.shell.get_preferred_api()
    }
    fn create(&self, c: GuiConfiguration) -> Result<(), PluginError> {
        self.shell.create(c)
    }
    fn destroy(&self) {
        self.shell.destroy();
    }
    fn set_scale(&self, scale: f64) -> Result<(), PluginError> {
        self.shell.set_scale(scale)
    }
    fn get_size(&self) -> Option<GuiSize> {
        self.shell.get_size()
    }
    fn adjust_size(&self, size: GuiSize) -> Option<GuiSize> {
        self.shell.adjust_size(size)
    }
    fn set_size(&self, size: GuiSize) -> Result<(), PluginError> {
        self.shell.set_size(size)
    }
    fn set_parent(&self, parent: Window) -> Result<(), PluginError> {
        self.shell.set_parent(parent)?;
        #[cfg(windows)]
        if let Some(h) = parent.as_win32_hwnd() {
            crate::drop::watch(h, &self.shared.record);
        }
        Ok(())
    }
    fn set_transient(&self, w: Window) -> Result<(), PluginError> {
        self.shell.set_transient(w)
    }
    fn show(&self) -> Result<(), PluginError> {
        self.shell.show()
    }
    fn hide(&self) -> Result<(), PluginError> {
        self.shell.hide()
    }
}
