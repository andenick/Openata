//! The wrapper around small plugins and the whole suite, in a small host.

use crate::main_thread::{Host, Main, Wrapper};
use clack_extensions::params::{HostParams, HostParamsImplMainThread, HostParamsImplShared, ParamClearFlags, ParamRescanFlags};
use clack_host::events::event_types::{MidiEvent, NoteOnEvent};
use clack_host::{prelude::*, process::audio_buffers::{InputAudioBuffers, OutputAudioBuffers}};
use clap_sys::audio_buffer::clap_audio_buffer;
use clack_plugin::entry::prelude::{Entry, EntryFactories, EntryLoadError, PluginFactoryImpl, PluginFactoryWrapper};
use ct_core::*;
use std::cell::{Cell, RefCell};
use std::ffi::CStr;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
};

params! {
    LEVEL = P::pct("level", "Level", 0.5);
    OTHER = P::pct("other", "Other", 0.5);
}
thread_local! {
    /// Chunks the plugins of this test have processed, and the last start they were given.
    static CHUNKS: Cell<usize> = const { Cell::new(0) };
    static START: Cell<usize> = const { Cell::new(0) };
    static STATE: RefCell<Option<Arc<Shared>>> = const { RefCell::new(None) };
}

/// Holds `level` as a constant, and may say that it keeps a start.
struct Hum<const KEEPS: bool>;
impl<const KEEPS: bool> Processor for Hum<KEEPS> {
    fn prepare(&mut self, _: f32) {}
    fn reset(&mut self) {}
    fn set_start(&mut self, samples: usize) -> bool {
        START.set(samples);
        KEEPS
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        CHUNKS.set(CHUNKS.get() + 1);
        l.iter_mut().zip(r).for_each(|(l, r)| (*l, *r) = (*l + c.get(LEVEL), *r + c.get(LEVEL)));
    }
}
/// A sine gated by a note or reset.
#[derive(Default)]
struct Horn {
    phase: f32,
    on: bool,
}
impl Processor for Horn {
    fn prepare(&mut self, _: f32) {}
    fn reset(&mut self) {
        *self = Self::default();
    }
    fn process(&mut self, c: &mut Ctx, l: &mut [f32], r: &mut [f32]) {
        for note in c.notes {
            match note {
                Note::On { .. } => self.on = true,
                Note::Off { .. } => self.on = false,
                _ => {}
            }
        }
        for (l, r) in l.iter_mut().zip(r).filter(|_| self.on) {
            self.phase += std::f32::consts::TAU * 300.0 / c.sr;
            (*l, *r) = (self.phase.sin(), self.phase.sin());
        }
    }
}
const HUM: ct_ui::Plugin = ct_ui::Plugin {
    def: PluginDef {
        slug: "hum",
        name: "Hum",
        kind: Kind::Effect,
        family: Family::Space,
        tagline: "",
        guide: "",
        params: PARAMS,
        presets: &[],
        bank: "",
        meters: &[],
        sidechain: false,
        new: || Box::new(Hum::<true>),
    },
    hero: ct_ui::default_hero,
    hero_params: &[],
};
static PLUGINS: [ct_ui::Plugin; 3] = [
    HUM,
    ct_ui::Plugin { def: PluginDef { slug: "buzz", name: "Buzz", new: || Box::new(Hum::<false>), ..HUM.def }, ..HUM },
    ct_ui::Plugin { def: PluginDef { slug: "horn", name: "Horn", kind: Kind::Instrument, family: Family::Synth, new: || Box::new(Horn::default()), ..HUM.def }, ..HUM },
];

/// Our three, then the whole suite.
fn plugins() -> impl Iterator<Item = &'static ct_ui::Plugin> {
    PLUGINS.iter().chain(ct_registry::all().iter().copied())
}

/// Like the library's own factory, but the test gets the plugin's state as well.
struct Factory(Vec<PluginDescriptor>);
impl PluginFactoryImpl for Factory {
    fn plugin_count(&self) -> u32 {
        self.0.len() as u32
    }
    fn plugin_descriptor(&self, i: u32) -> Option<&PluginDescriptor> {
        self.0.get(i as usize)
    }
    fn create_plugin<'a>(&'a self, host: clack_plugin::host::HostInfo<'a>, id: &CStr) -> Option<clack_plugin::plugin::PluginInstance<'a>> {
        let i = self.0.iter().position(|d| d.id() == Some(id))?;
        let shared = move |handle| {
            let h = Host::new(handle, plugins().nth(i).unwrap());
            STATE.set(Some(h.state.clone()));
            Ok(h)
        };
        Some(clack_plugin::plugin::PluginInstance::new::<Wrapper>(host, &self.0[i], shared, |host, shared| Ok(Main::new(host, shared))))
    }
}
use clack_plugin::prelude::PluginDescriptor;
struct Library(PluginFactoryWrapper<Factory>);
impl Entry for Library {
    fn new(_: Option<&CStr>) -> Result<Self, EntryLoadError> {
        Ok(Self(PluginFactoryWrapper::new(Factory(plugins().map(|p| PluginDescriptor::new(p.def.slug, p.def.name)).collect()))))
    }
    fn declare_factories<'a>(&'a self, b: &mut EntryFactories<'a>) {
        b.register_factory(&self.0);
    }
}

#[derive(Default)]
struct Asked {
    callback: AtomicBool,
    process: AtomicBool,
    rescans: AtomicUsize,
}
struct OnAnyThread(Arc<Asked>);
impl SharedHandler<'_> for OnAnyThread {
    fn request_restart(&self) {}
    fn request_process(&self) {
        self.0.process.store(true, Relaxed);
    }
    fn request_callback(&self) {
        self.0.callback.store(true, Relaxed);
    }
}
impl HostParamsImplShared for OnAnyThread {
    fn request_flush(&self) {}
}
struct OnMainThread(Arc<Asked>);
impl MainThreadHandler<'_> for OnMainThread {}
impl HostParamsImplMainThread for OnMainThread {
    fn rescan(&self, flags: ParamRescanFlags) {
        assert_eq!(flags, ParamRescanFlags::VALUES);
        self.0.rescans.fetch_add(1, Relaxed);
    }
    fn clear(&self, _: ClapId, _: ParamClearFlags) {}
}
struct Daw;
impl HostHandlers for Daw {
    type Shared<'a> = OnAnyThread;
    type MainThread<'a> = OnMainThread;
    type AudioProcessor<'a> = ();
    fn declare_extensions(b: &mut HostExtensions<Self>, _: &OnAnyThread) {
        b.register::<HostParams>();
    }
}

fn open(id: &CStr) -> (PluginInstance<Daw>, Arc<Shared>, Arc<Asked>) {
    let info = HostInfo::new("Test DAW", "Test", "https://example.com", "1").unwrap();
    let entry = PluginEntry::load_from_clack::<Library>(c"/").unwrap();
    let asked = Arc::new(Asked::default());
    let (a, b) = (asked.clone(), asked.clone());
    let p = PluginInstance::new(|_| OnAnyThread(a), |_| OnMainThread(b), &entry, id, &info).unwrap();
    (p, STATE.take().unwrap(), asked)
}
const SR: f32 = 48_000.0;
fn activate(p: &mut PluginInstance<Daw>) -> StoppedPluginAudioProcessor<Daw> {
    p.activate(|_, _| (), PluginAudioConfiguration { sample_rate: SR as f64, min_frames_count: 1, max_frames_count: 4096 }).unwrap()
}
/// Silence in, the left channel out, with what the plugin says about sleeping and how many events it sent.
fn block(p: &mut StartedPluginAudioProcessor<Daw>, n: usize, events: &EventBuffer) -> (Vec<f32>, ProcessStatus, u32) {
    let (mut ins, mut outs) = (AudioPorts::with_capacity(2, 1), AudioPorts::with_capacity(2, 1));
    let (mut a, mut b) = (vec![vec![0.0f32; n]; 2], vec![vec![0.0f32; n]; 2]);
    let input = ins.with_input_buffers([AudioPortBuffer { latency: 0, channels: AudioPortBufferType::f32_input_only(a.iter_mut().map(|c| InputChannel::variable(&mut c[..]))) }]);
    let mut output = outs.with_output_buffers([AudioPortBuffer { latency: 0, channels: AudioPortBufferType::f32_output_only(b.iter_mut().map(|c| c.as_mut_slice())) }]);
    let mut sent = EventBuffer::new();
    let status = p.process(&input, &mut output, &InputEvents::from_buffer(events), &mut OutputEvents::from_buffer(&mut sent), None, None).unwrap();
    (b.swap_remove(0), status, sent.len() as u32)
}
/// Pushes `level` up by a quarter for as long as it is connected.
fn up() -> Movement {
    let mut m = Movement::default();
    m.connect(Source::Steps, LEVEL, 0.25);
    m.steps = [1.0; movement::STEPS];
    m
}

#[test]
fn movement_outlives_a_restart() {
    let (mut p, state, _) = open(c"hum");
    state.set_movement(up());
    // A host restarts a plugin when it likes, and whenever the plugin's latency changed.
    for run in 0..3 {
        let mut a = activate(&mut p).start_processing().unwrap();
        let y = (0..20).map(|_| block(&mut a, 480, &EventBuffer::new()).0[479]).last().unwrap();
        assert!((y - 0.75).abs() < 1e-3, "run {run}: {y}");
        p.deactivate(a.stop_processing());
    }
}

#[test]
fn a_preset_makes_the_host_read_all_values_once() {
    let (mut p, state, asked) = open(c"hum");
    let mut a = activate(&mut p).start_processing().unwrap();
    state.apply_sound("Preset", &Sound { knobs: vec![0.1, 0.9], movement: Movement::default() }, None);
    state.wake();
    assert!(asked.callback.load(Relaxed) && asked.process.load(Relaxed));
    p.call_on_main_thread_callback();
    p.call_on_main_thread_callback();
    assert_eq!((asked.rescans.load(Relaxed), block(&mut a, 64, &EventBuffer::new()).2), (1, 0));
    // A hand on a knob: begin, value, end.
    state.edit_plain(LEVEL, 0.3);
    assert_eq!(block(&mut a, 64, &EventBuffer::new()).2, 3);
    p.call_on_main_thread_callback();
    assert_eq!(asked.rescans.load(Relaxed), 1);
    p.deactivate(a.stop_processing());
}

#[test]
fn all_sound_off_and_a_reset_end_an_instrument_without_a_click() {
    let (mut p, _, _) = open(c"horn");
    let mut a = activate(&mut p).start_processing().unwrap();
    let key = Pckn::new(0u16, 0u16, 60u16, 0u32);
    let struck = |at: u32| {
        let mut b = EventBuffer::new();
        b.push(&NoteOnEvent::new(at, key, 0.8));
        b
    };
    let steepest = std::f32::consts::TAU * 300.0 / SR;
    let ends = |y: &[f32], from: usize, how: &str| {
        assert!(y[..from].iter().any(|x| x.abs() > 0.9), "{how}: it never sounded");
        assert!(y[from + 144..].iter().all(|x| *x == 0.0), "{how}: something is left after 3 ms");
        let step = y.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
        assert!(step < 1.1 * steepest, "{how}: a click of {step}");
    };
    let mut y = block(&mut a, 700, &struck(0)).0;
    let mut off = EventBuffer::new();
    (0..16).for_each(|ch| off.push(&MidiEvent::new(100, 0, [0xb0 | ch, 120, 0])));
    y.extend(block(&mut a, 700, &off).0);
    ends(&y, 800, "all sound off");
    // A reset between two blocks, with a new note right behind it.
    let mut y = block(&mut a, 715, &struck(0)).0;
    a.reset();
    y.extend(block(&mut a, 700, &EventBuffer::new()).0);
    ends(&y, 715, "reset");
    block(&mut a, 715, &struck(0));
    a.reset();
    let y = block(&mut a, 700, &struck(0)).0;
    assert!((y[300] - (301.0 * steepest).sin()).abs() < 1e-3, "the new note is not late");
    // Stopped in between: the next start is a new beginning, such as an export.
    let mut a = a.stop_processing();
    a.reset();
    let mut a = a.start_processing().unwrap();
    assert!(block(&mut a, 700, &EventBuffer::new()).0.iter().all(|x| *x == 0.0));
    p.deactivate(a.stop_processing());
}

#[test]
fn copies_of_an_effect_start_apart_and_warm() {
    for id in [c"hum", c"buzz"] {
        let mut starts = vec![];
        for _ in 0..8 {
            let (mut p, _, _) = open(id);
            let before = CHUNKS.get();
            let a = activate(&mut p);
            let chunks = CHUNKS.get() - before;
            assert!(chunks > 0, "work of the first block would fall into the first block that is heard");
            starts.push(if id == c"hum" { START.get() } else { chunks });
            p.deactivate(a);
        }
        starts.sort();
        starts.dedup();
        assert_eq!(starts.len(), 8, "{id:?}: {starts:?}");
    }
}

#[test]
fn only_a_plugin_that_cannot_wake_by_itself_sleeps() {
    for id in [c"hum", c"horn"] {
        for moving in [false, true] {
            let (mut p, state, _) = open(id);
            state.store_norm(LEVEL, 0.0);
            if moving {
                let mut m = up();
                m.steps = [0.0; movement::STEPS];
                state.set_movement(m);
            }
            let mut a = activate(&mut p).start_processing().unwrap();
            let last = (0..400).map(|_| block(&mut a, 4096, &EventBuffer::new()).1).last().unwrap();
            assert_eq!(last, if moving { ProcessStatus::Continue } else { ProcessStatus::Sleep }, "{id:?}, moving: {moving}");
            p.deactivate(a.stop_processing());
        }
    }
}

/// One block of 0.25 on every input. `open` has two bits for each port, the output last: is there a left
/// and a right channel, or null? What stays 9 was never written.
fn with_holes<S: Copy + Into<f64>>(p: &mut StartedPluginAudioProcessor<Daw>, ports: usize, open: usize, sample: fn(f32) -> S) -> [f64; 2] {
    const N: usize = 64;
    let (mut x, mut y) = (vec![sample(0.25); N], [vec![sample(9.0); N], vec![sample(9.0); N]]);
    let null = std::ptr::null_mut();
    let there = |bit: usize, x: &mut Vec<S>| if open >> bit & 1 == 1 { x.as_mut_ptr() } else { null };
    let mut channels: Vec<[*mut S; 2]> = (0..ports).map(|i| [there(2 * i, &mut x), there(2 * i + 1, &mut x)]).collect();
    channels.push([there(2 * ports, &mut y[0]), there(2 * ports + 1, &mut y[1])]);
    let port = |c: &mut [*mut S; 2]| {
        let mut b = clap_audio_buffer { data32: null.cast(), data64: null.cast(), channel_count: 2, latency: 0, constant_mask: 0 };
        if size_of::<S>() == 4 { b.data32 = c.as_mut_ptr().cast() } else { b.data64 = c.as_mut_ptr().cast() }
        b
    };
    let mut all: Vec<_> = channels.iter_mut().map(port).collect();
    let (ins, outs) = all.split_at_mut(ports);
    // SAFETY: each address is null or leads to N samples of the kind its port says.
    let (ins, mut outs) = unsafe { (InputAudioBuffers::from_raw_buffers(ins, N as u32), OutputAudioBuffers::from_raw_buffers(outs, N as u32)) };
    p.process(&ins, &mut outs, &InputEvents::empty(), &mut OutputEvents::void(), None, None).unwrap();
    y.map(|y| y[N - 1].into())
}

/// VST3 lets a host give null for a channel that nobody uses. Every port of every plugin gets every
/// mixture of channels and holes.
#[test]
fn a_channel_without_an_address_is_silent_or_skipped() {
    for (i, plugin) in plugins().enumerate() {
        let def = &plugin.def;
        let (mut p, _, _) = open(&std::ffi::CString::new(def.slug).unwrap());
        let mut a = activate(&mut p).start_processing().unwrap();
        let ports = (def.kind != Kind::Instrument) as usize + def.sidechain as usize;
        for open in 0..4 << (2 * ports) {
            for y in [with_holes(&mut a, ports, open, |x| x), with_holes(&mut a, ports, open, |x| x as f64)] {
                for (c, y) in y.into_iter().enumerate() {
                    let (input, output) = (open >> c & 1, open >> (2 * ports + c) & 1);
                    assert_eq!(y == 9.0, output == 0, "{}, {open:b}: channel {c} gave {y}", def.slug);
                    // The first plugin adds a half to what comes in.
                    assert!(i > 0 || output == 0 || y == 0.5 + 0.25 * input as f64, "{open:b}: channel {c} gave {y}");
                }
            }
        }
        p.deactivate(a.stop_processing());
    }
}

#[test]
fn pressured_notes_end_at_the_correct_sample_even_when_the_event_buffer_fills() {
    use clack_host::events::event_types::NoteOffEvent;
    for total in [1023,1024,1025] {
        for at in [0,120] {
            let (mut p,_,_)=open(c"horn");
            let mut a=activate(&mut p).start_processing().unwrap();
            let key=Pckn::new(0u16,1u16,60u16,43u32);
            let mut b=EventBuffer::new();
            b.push(&NoteOnEvent::new(0,key,0.8));
            block(&mut a,128,&b);
            let mut b=EventBuffer::new();
            for _ in 1..total {b.push(&MidiEvent::new(0,0,[0xd1,94,0]));}
            b.push(&NoteOffEvent::new(at,key,0.));
            let (y,_,ends)=block(&mut a,256,&b);
            assert_eq!(ends,1);
            assert!(at==0 || y[..at as usize].iter().any(|s|s.abs()>0.8));
            assert!(y[at as usize..].iter().all(|&s|s==0.));
            p.deactivate(a.stop_processing());
        }
    }
}
