//! Everything the host asks on its main thread: parameters, ports, state, window.

use crate::{audio::Audio, window::Window};
use clack_extensions::{
    audio_ports::*,
    clap_wrapper::vst3::{PluginAsVST3, PluginAsVST3Impl, SupportedNoteExpressions},
    gui::PluginGui,
    latency::*,
    note_ports::*,
    params::*,
    remote_controls::*,
    state::*,
    tail::*,
    track_info::*,
};
use clack_plugin::{
    events::{Pckn, event_types::*, spaces::CoreEventSpace},
    prelude::*,
    stream::{InputStream, OutputStream},
    utils::Cookie,
};
use ct_core::{Edit, Kind, Shared, serde_json};
use std::{
    cell::RefCell,
    ffi::CStr,
    fmt::Write as _,
    io::{Read, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
};

pub struct Wrapper;
impl Plugin for Wrapper {
    type AudioProcessor<'a> = Audio<'a>;
    type Shared<'a> = Host<'a>;
    type MainThread<'a> = Main<'a>;

    fn declare_extensions(b: &mut PluginExtensions<Self>, host: Option<&Host<'_>>) {
        b.register::<PluginAudioPorts>()
            .register::<PluginParams>()
            .register::<PluginState>()
            .register::<PluginLatency>()
            .register::<PluginTail>()
            .register::<PluginRemoteControls>()
            .register::<PluginTrackInfo>()
            .register::<PluginGui>();
        // A note port on an effect would add thousands of MIDI parameters in VST3 hosts.
        if host.is_none_or(|h| h.plugin.def.kind != Kind::Effect) {
            b.register::<PluginNotePorts>().register::<PluginAsVST3>();
        }
    }
}

/// A host handle that may outlive the borrow checker's view of it. Every holder is dropped or
/// disarmed in `Host::drop` or `Main`'s window teardown, both of which the host waits for before
/// it frees itself.
#[derive(Clone, Copy)]
pub struct HostRef(HostSharedHandle<'static>);
impl HostRef {
    fn new(h: HostSharedHandle<'_>) -> Self {
        // SAFETY: only the lifetime changes. See the type's documentation for why no copy is used
        // after the host is gone.
        Self(unsafe { std::mem::transmute::<HostSharedHandle<'_>, HostSharedHandle<'static>>(h) })
    }
    pub fn get(&self) -> &HostSharedHandle<'static> {
        &self.0
    }
}

pub struct Host<'a> {
    pub handle: HostSharedHandle<'a>,
    pub plugin: &'static ct_ui::Plugin,
    pub state: Arc<Shared>,
    pub latency: AtomicU32,
    pub tail: AtomicU32,
    pub active: AtomicBool,
}
impl<'a> PluginShared<'a> for Host<'a> {}
impl<'a> Host<'a> {
    pub fn new(handle: HostSharedHandle<'a>, plugin: &'static ct_ui::Plugin) -> Self {
        let state = Arc::new(Shared::new(plugin.def.params));
        Self { handle, plugin, state, latency: AtomicU32::new(0), tail: AtomicU32::new(48_000), active: AtomicBool::new(false) }
    }
    pub fn host_ref(&self) -> HostRef {
        HostRef::new(self.handle)
    }
}
impl Drop for Host<'_> {
    fn drop(&mut self) {
        self.state.set_waker(None);
    }
}

pub struct Main<'a> {
    host: HostMainThreadHandle<'a>,
    pub shared: &'a Host<'a>,
    pub window: RefCell<Option<Window>>,
    stack_pages: bool,
    #[cfg(feature = "agent")]
    track: Option<HostTrackInfo>,
    #[cfg(feature = "agent")]
    agent: ct_bridge::Instance,
}
impl<'a> Main<'a> {
    pub fn new(host: HostMainThreadHandle<'a>, shared: &'a Host<'a>) -> Self {
        let (h, params) = (shared.host_ref(), shared.handle.get_extension::<HostParams>());
        shared.state.set_waker(Some(Box::new(move || {
            if let Some(p) = &params {
                p.request_flush(h.get());
            }
            h.get().request_callback();
            // A knob or a new movement may be heard without a note.
            h.get().request_process();
        })));
        #[cfg(feature = "agent")]
        let agent = {
            let name = shared.handle.info().name().map(|n| n.to_string_lossy().into_owned());
            ct_bridge::Instance::register(&shared.plugin.def, shared.state.clone(), name.unwrap_or_default())
        };
        let me = Self {
            host,
            shared,
            window: RefCell::new(None),
            stack_pages: shared.plugin.def.slug == "fx-stack"
                && std::env::var_os("OPENATA_STACK_REMOTE_PAGES").is_some_and(|v| v == "1"),
            #[cfg(feature = "agent")]
            track: shared.handle.get_extension(),
            #[cfg(feature = "agent")]
            agent,
        };
        me.read_track_name();
        me
    }
    fn read_track_name(&self) {
        #[cfg(feature = "agent")]
        {
            let mut host = self.host;
            let mut buf = TrackInfoBuffer::new();
            let info = self.track.as_ref().and_then(|t| t.get(&mut host, &mut buf));
            self.agent.set_track_name(info.and_then(|i| i.name().map(|n| String::from_utf8_lossy(n).into_owned())));
        }
    }
    fn params(&self) -> &'static [ct_core::ParamSpec] {
        let p = self.shared.plugin.def.params;
        &p[..p.partition_point(|s| s.host.is_none_or(|h| h.number.is_some()))]
    }
    fn index(&self, id: ClapId) -> Option<usize> {
        index(self.params(), id)
    }
}
impl<'a> PluginMainThread<'a, Host<'a>> for Main<'a> {
    fn on_main_thread(&self) {
        self.service_window();
        #[cfg(feature = "agent")]
        self.agent.poll();
        if self.shared.state.reread.swap(false, Relaxed)
            && let Some(p) = self.shared.handle.get_extension::<HostParams>()
        {
            let mut flags = ParamRescanFlags::VALUES;
            if self.params().iter().any(|s| s.is_selector()) { flags |= ParamRescanFlags::TEXT; }
            p.rescan(&self.host, flags);
        }
        if self.shared.state.unsaved.swap(false, Relaxed)
            && let Some(s) = self.shared.handle.get_extension::<HostState>()
        {
            s.mark_dirty(&self.host);
        }
    }
}

// ---- Parameters -------------------------------------------------------------------------------
//
// Continuous parameters are exposed as 0..1 so every host shows our curve and our text. Stepped
// ones are exposed as whole numbers. Preserve positional ids on the original suite.
fn index(params: &[ct_core::ParamSpec], id: ClapId) -> Option<usize> {
    let k = id.get() as usize;
    if params.first()?.host.is_none() { return (k < params.len()).then_some(k); }
    params.iter().enumerate().position(|(i,s)| s.host_id(i) == Some(id.get()))
}

/// What the host sees for a normalised value.
fn to_host(s: &ct_core::ParamSpec, norm: f32) -> f64 {
    match s.steps() {
        Some(n) => (norm * n as f32).round() as f64,
        None => norm as f64,
    }
}
fn from_host(s: &ct_core::ParamSpec, v: f64) -> f32 {
    match s.steps() {
        Some(n) => (v / n.max(1) as f64) as f32,
        None => v as f32,
    }
}

/// Apply the last mode selection before any other control at this timestamp.
/// CLAP permits the host to order simultaneous parameter events arbitrarily.
pub fn select_mode(state: &Shared, input: &InputEvents, first: u32) {
    if !state.specs.get(8).is_some_and(|p|p.is_selector()) { return; }
    let Some(start) = input.get(first) else {return;};
    let at = start.header().time();
    let mut selected = None;
    for j in first..input.len() {
        let Some(event) = input.get(j) else {break;};
        if event.header().time()!=at {break;}
        if let Some(CoreEventSpace::ParamValue(p)) = event.as_core_event()
            && p.param_id().is_some_and(|id|id.get()==990)
            && p.value().is_finite() {
            selected=Some(p.value());
        }
    }
    if let Some(v) = selected {state.store_plain(8,v as f32);}
}

pub fn flush_params(state: &Shared,input:&InputEvents) {
    let mut stamp=None;
    for j in 0..input.len(){
        if let Some(e)=input.get(j){
            if stamp!=Some(e.header().time()){
                select_mode(state,input,j);
                stamp=Some(e.header().time());
            }
            apply_param(state,e);
        }
    }
}
/// Returns the parameter if the event changes one.
pub fn apply_param(state: &Shared, e: &UnknownEvent) -> bool {
    let Some(CoreEventSpace::ParamValue(p)) = e.as_core_event() else { return false };
    if let Some(i) = p.param_id().and_then(|id| index(state.specs, id))
        && p.value().is_finite()
    {
        if !state.specs[i].is_selector() {
            state.store_norm(i, from_host(&state.specs[i], p.value()));
        }
        return true;
    }
    false
}

/// Tell the host what the GUI or an agent changed.
pub fn send_edits(state: &Shared, out: &mut OutputEvents) {
    while let Some(e) = state.edits.pop() {
        let k = match &e { Edit::Begin(i) | Edit::End(i) | Edit::Set(i, _) => *i as usize };
        let Some(number) = state.specs[k].host_id(k) else {
            state.unsaved.store(true, Relaxed);
            continue;
        };
        let id = |_: u16| ClapId::new(number);
        let _ = match e {
            Edit::Begin(i) => out.try_push(ParamGestureBeginEvent::new(0, id(i))),
            Edit::End(i) => out.try_push(ParamGestureEndEvent::new(0, id(i))),
            Edit::Set(i, v) => {
                let v = to_host(&state.specs[i as usize], v);
                out.try_push(ParamValueEvent::new(0, id(i), Pckn::match_all(), v))
            }
        };
    }
}

impl PluginMainThreadParams for Main<'_> {
    fn count(&self) -> u32 {
        self.params().len() as u32
    }
    fn get_info(&self, index: u32, w: &mut ParamInfoWriter) {
        let Some(s) = self.params().get(index as usize) else { return };
        let mut flags = if s.host.is_none_or(|h| h.automatable) { ParamInfoFlags::IS_AUTOMATABLE } else { ParamInfoFlags::empty() };
        if s.steps().is_some() {
            flags |= ParamInfoFlags::IS_STEPPED;
        }
        if matches!(s.range, ct_core::Range::Choice(_)) {
            flags |= ParamInfoFlags::IS_ENUM;
        }
        w.set(&ParamInfo {
            id: ClapId::new(s.host_id(index as usize).unwrap()),
            flags,
            cookie: Cookie::empty(),
            name: s.name.as_bytes(),
            module: s.group.as_bytes(),
            min_value: 0.0,
            max_value: s.steps().unwrap_or(1) as f64,
            default_value: to_host(s, s.to_norm(s.default)),
        });
    }
    fn get_value(&self, id: ClapId) -> Option<f64> {
        self.index(id).map(|i| to_host(&self.params()[i], self.shared.state.norm(i)))
    }
    fn value_to_text(&self, id: ClapId, v: f64, w: &mut ParamDisplayWriter) -> std::fmt::Result {
        let s = &self.params()[self.index(id).ok_or(std::fmt::Error)?];
        let n = from_host(s, v);
        if let Some(t) = s.host.and_then(|h| h.targets.get(self.shared.state.mode())) {
            if let Some((p, rev)) = t {
                return w.write_str(&format!("{} {}", p.format(p.to_plain(if *rev { 1.0-n } else { n })), p.name));
            }
            return w.write_str("Inactive");
        }
        w.write_str(&s.format(s.to_plain(n)))
    }
    fn text_to_value(&self, id: ClapId, text: &CStr) -> Option<f64> {
        let s = &self.params()[self.index(id)?];
        if let Some(Some((p, rev))) = s.host.and_then(|h| h.targets.get(self.shared.state.mode())) {
            let text = text.to_str().ok()?;
            let n = p.to_norm(p.parse(text.strip_suffix(p.name).unwrap_or(text).trim())?);
            return Some(to_host(s, if *rev { 1.0-n } else { n }));
        }
        s.parse(text.to_str().ok()?).map(|p| to_host(s, s.to_norm(p)))
    }
    fn flush(&self, input: &InputEvents, output: &mut OutputEvents) {
        flush_params(&self.shared.state, input);
        send_edits(&self.shared.state, output);
    }
}

// ---- State ------------------------------------------------------------------------------------

impl PluginStateImpl for Main<'_> {
    fn save(&self, out: &mut OutputStream) -> Result<(), PluginError> {
        let v = self.shared.plugin.def.project_state(&self.shared.state);
        out.write_all(v.to_string().as_bytes())?;
        Ok(())
    }
    fn load(&self, input: &mut InputStream) -> Result<(), PluginError> {
        let mut text = String::new();
        // A recording can occupy twice its source size as hex in the JSON stream.
        const LIMIT: u64 = (2 * ct_core::media::MAX_BYTES + 2 * 1024 * 1024) as u64;
        input.take(LIMIT + 1).read_to_string(&mut text)?;
        if text.len() as u64 > LIMIT {
            return Err(PluginError::Message("Saved state is too large"));
        }
        let v: serde_json::Value = serde_json::from_str(&text).map_err(|_| PluginError::Message("Saved state is not readable"))?;
        drop(text);
        self.shared.plugin.def.restore_project(&self.shared.state, &v)
            .map_err(|_| PluginError::Message("Invalid device settings or recording"))?;
        if let Some(p) = self.shared.handle.get_extension::<HostParams>() {
            let mut flags = ParamRescanFlags::VALUES;
            if self.params().iter().any(|s| s.is_selector()) { flags |= ParamRescanFlags::TEXT; }
            p.rescan(&self.host, flags);
        }
        Ok(())
    }
}

// ---- Ports ------------------------------------------------------------------------------------

impl PluginAudioPortsImpl for Main<'_> {
    fn count(&self, input: bool) -> u32 {
        let d = &self.shared.plugin.def;
        match (input, d.kind) {
            (true, Kind::Instrument) => d.sidechain as u32,
            (true, _) => 1 + d.sidechain as u32,
            (false, _) => 1,
        }
    }
    fn get(&self, index: u32, input: bool, w: &mut AudioPortInfoWriter) {
        if index >= PluginAudioPortsImpl::count(self, input) {
            return;
        }
        let main = index == 0 && !(input && self.shared.plugin.def.kind == Kind::Instrument);
        w.set(&AudioPortInfo {
            id: ClapId::new(match (input, main) {
                (true, true) => 0,
                (true, false) => 1,
                _ => 2,
            }),
            name: if main { b"Main" } else { b"Sidechain" },
            channel_count: 2,
            flags: if main { AudioPortFlags::IS_MAIN } else { AudioPortFlags::empty() },
            port_type: Some(AudioPortType::STEREO),
            in_place_pair: None,
        });
    }
}

impl PluginNotePortsImpl for Main<'_> {
    fn count(&self, input: bool) -> u32 {
        match self.shared.plugin.def.kind {
            Kind::Effect => 0,
            Kind::Instrument => input as u32,
            Kind::Midi => 1,
        }
    }
    fn get(&self, index: u32, input: bool, w: &mut NotePortInfoWriter) {
        if index < PluginNotePortsImpl::count(self, input) {
            w.set(&NotePortInfo {
                id: ClapId::new(index + if input { 0 } else { 1 }),
                name: if input { b"Notes in" } else { b"Notes out" },
                preferred_dialect: Some(NoteDialect::Clap),
                supported_dialects: NoteDialects::CLAP | NoteDialects::MIDI | NoteDialects::MIDI_MPE,
            });
        }
    }
}

impl PluginAsVST3Impl for Main<'_> {
    fn num_midi_channels(&self, _port: u32) -> u32 {
        // All of them. With MPE a host plays each note on its own channel, and for a channel that is not
        // declared the wrapper answers "parameter 0": a finger's slide would move the first macro.
        16
    }
    fn supported_note_expressions(&self) -> SupportedNoteExpressions {
        use SupportedNoteExpressions as E;
        E::AS_VST3_NOTE_EXPRESSION_TUNING | E::AS_VST3_NOTE_EXPRESSION_BRIGHTNESS | E::AS_VST3_NOTE_EXPRESSION_PRESSURE
    }
}

// ---- Small print ------------------------------------------------------------------------------

impl PluginLatencyImpl for Main<'_> {
    fn get(&self) -> u32 {
        self.shared.latency.load(Relaxed)
    }
}

impl PluginRemoteControlsImpl for Main<'_> {
    fn count(&self) -> u32 {
        self.params().len().div_ceil(8) as u32 + if self.stack_pages { 6 } else { 0 }
    }
    fn get(&self, index: u32, w: &mut RemoteControlsPageWriter) {
        // Append pages after the five legacy ones. Keep page and slot IDs
        // independent of the current signal order, matching the Max banks.
        if index >= PluginRemoteControlsImpl::count(self) { return; }
        let pages = self.params().len().div_ceil(8) as u32;
        if index >= pages {
            let i = (index - pages) as usize;
            let base = 9 + 4 * i;
            let slots = [base, base + 2, base + 3, i, base + 1];
            w.set(&RemoteControlsPage {
                section_name: b"FX Stack",
                page_id: ClapId::new(0x100 + i as u32),
                page_name: [b"Pedal A", b"Pedal B", b"Pedal C", b"Pedal D", b"Pedal E", b"Pedal F"][i],
                param_ids: std::array::from_fn(|k| {
                    let j = *slots.get(k)?;
                    self.params().get(j)?.host_id(j).map(ClapId::new)
                }),
                is_for_preset: false,
            });
            return;
        }
        let first = index as usize * 8;
        let Some(s) = self.params().get(first) else { return };
        let n = self.params().len();
        w.set(&RemoteControlsPage {
            section_name: b"Common Tone",
            page_id: ClapId::new(index),
            page_name: if index == 0 { b"Macros" } else { s.group.as_bytes() },
            param_ids: std::array::from_fn(|k| (first + k < n).then(|| ClapId::new(self.params()[first + k].host_id(first+k).unwrap()))),
            is_for_preset: false,
        });
    }
}

impl PluginTrackInfoImpl for Main<'_> {
    fn changed(&self) {
        self.read_track_name();
    }
}
