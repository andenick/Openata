//! The plugins in this file.

use crate::{page, record::N, ruler::fill, sound};
use ct_core::{Family, Kind, MeterSpec, P, ParamSpec, PluginDef, Processor};
use ct_ui::Plugin;
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    /// Mode, texts, names, flags, delay.
    Modes,
    /// An instrument with a sidechain.
    Keys,
    /// More controls than Live shows.
    Many,
    /// An effect with a note input.
    Listen,
    /// An instrument with four more outputs.
    Outs,
}
pub struct Probe {
    pub id: &'static str,
    pub maker: &'static str,
    pub role: Role,
    pub plugin: Plugin,
}

/// Positions in the table of [`Role::Modes`]. The host sees Mode between the knobs and the rest.
pub mod probe {
    pub const KNOBS: usize = 8;
    pub const AFTER: usize = 8;
    pub const OWN: usize = 9;
    pub const NOT_AUTOMATABLE: usize = 11;
    pub const DELAY: usize = 12;
    pub const VIA: usize = 13;
    pub const TONE: usize = 14;
    pub const READOUTS: std::ops::Range<usize> = 15..23;

    pub const MODES: [(&str, usize); 5] = [("Four", 4), ("Eight", 8), ("Twelve", 12), ("Sixteen", 16), ("Twenty-four", 24)];
    pub const MODE_ID: u32 = 990;
    /// Where the host finds Mode: it is control number nine.
    pub const MODE_AT: usize = 8;
}
/// Choices of [`probe::AFTER`].
pub mod after {
    pub const TEXTS: usize = 0;
    pub const NAMES: usize = 1;
    pub const MOVE: usize = 2;
}
/// The sidechain level of [`Role::Keys`].
pub const SIDE: usize = 0;
/// Outputs of [`Role::Outs`] beside the main one. The first controls switch their tones.
pub const MORE_OUTS: usize = 4;

/// Controls that only show a number: the place of the first one, and what they show.
pub fn numbers(role: Role) -> (usize, &'static [(&'static str, N)]) {
    match role {
        Role::Keys => (1, &[
            ("Side blocks", N::SideBlocks),
            ("Refused blocks", N::FlushAudio),
            ("Notes", N::Notes),
            ("Notes with id", N::NotesWithId),
            ("Channels", N::NoteChannels),
            ("Bends per note", N::Tuning),
            ("Bends by MIDI", N::MidiBend),
        ]),
        Role::Listen => (0, &[
            ("Notes", N::Notes),
            ("Last key", N::LastKey),
            ("Notes with id", N::NotesWithId),
            ("Channels", N::NoteChannels),
            ("Bends per note", N::Tuning),
            ("Bends by MIDI", N::MidiBend),
            ("Refused blocks", N::FlushAudio),
            ("Blocks", N::Blocks),
        ]),
        Role::Outs => (MORE_OUTS, &[
            ("Outputs given", N::OutsGiven),
            ("No address", N::OutsNull),
            ("Refused blocks", N::FlushAudio),
            ("Notes", N::Notes),
        ]),
        _ => (0, &[]),
    }
}

fn def(slug: &'static str, name: &'static str, kind: Kind, tagline: &'static str, params: Vec<ParamSpec>, new: fn() -> Box<dyn Processor>) -> PluginDef {
    PluginDef {
        slug,
        name,
        kind,
        family: if kind == Kind::Instrument { Family::Synth } else { Family::Utility },
        tagline,
        guide: "",
        params: params.leak(),
        presets: &[],
        bank: "",
        meters: &[] as &[MeterSpec],
        sidechain: slug == "probe-keys",
        new,
    }
}
fn text(s: String) -> &'static str {
    s.leak()
}

fn modes() -> Vec<ParamSpec> {
    let mut v: Vec<_> = (1..=8).map(|k| P::pct(text(format!("knob_{k}")), text(format!("Knob {k}")), k as f32 / 10.0)).collect();
    v.extend([
        P::choice("after", "After change", &["New texts", "Texts and names", "Texts, move knobs", "Tell nothing"], 0)
            .group("Mode")
            .desc("What the host is told when the mode changes."),
        P::toggle("own", "Own positions", false).group("Mode").desc("Every mode keeps its own positions of the eight knobs."),
        P::pct("automatable", "Automatable", 0.5).group("Automation"),
        P::pct("not_automatable", "Not automatable", 0.5).group("Automation").desc("The host is told that this one is not for automation."),
        P::choice("delay", "Delay (look ahead)", &["0 samples", "82 samples", "1024 samples", "4096 samples"], 0)
            .group("Delay")
            .desc("Delays the sound by this much and reports it."),
        P::choice("via", "Told by", &["Restart", "Latency only"], 0).group("Delay").desc("Restart is what our plugins do today."),
        P::toggle("tone", "Tone", false).group("Delay").desc("A steady 1 kHz, to hear the gap."),
    ]);
    let readouts = ["Gap", "Jump", "Activates", "Texts asked", "Host writes", "Pulled back", "Blocks", "Events"];
    v.extend(readouts.iter().map(|n| P::pct(text(n.to_lowercase().replace(' ', "_")), n, 0.0)));
    v.extend([16, 24, 32, 48, 64].map(|n| P::pct(text(format!("name_{n}")), text(fill("Name ", n)), 0.5)));
    v.extend([P::db("db", "Unit dB", -60.0, 12.0, -6.5), P::hz("hz", "Unit Hz", 20.0, 20_000.0, 1250.0), P::ms("ms", "Unit ms", 1.0, 5000.0, 12.5)]);
    v
}
fn keys() -> Vec<ParamSpec> {
    let mut v = vec![P::pct("c1", "Side level", 0.0)];
    v.extend(readouts(Role::Keys));
    v.extend((v.len() + 1..=64).map(|k| P::pct(text(format!("c{k}")), text(format!("Control {k}")), 0.0)));
    v
}
fn readouts(role: Role) -> impl Iterator<Item = ParamSpec> {
    let (first, all) = numbers(role);
    all.iter().enumerate().map(move |(i, (name, _))| P::pct(text(format!("c{}", first + i + 1)), name, 0.0))
}
fn outs() -> Vec<ParamSpec> {
    let mut v: Vec<_> = (2..MORE_OUTS + 2).map(|k| P::toggle(text(format!("tone_{k}")), text(format!("Tone in Out {k}")), false)).collect();
    v.extend(readouts(Role::Outs));
    v
}
fn many() -> Vec<ParamSpec> {
    let note = |k: usize| match k {
        63 => " one below",
        64 => " the limit",
        65 => " one above",
        _ => "",
    };
    (1..=128).map(|k| P::pct(text(format!("c{k}")), text(format!("Control {k}{}", note(k))), 0.0)).collect()
}

pub fn all() -> &'static [Probe] {
    static ALL: LazyLock<Vec<Probe>> = LazyLock::new(|| {
        let long = text(fill("Openata Probe 128 ", 60));
        vec![
            Probe {
                id: "org.openata.probe",
                maker: "Openata",
                role: Role::Modes,
                plugin: Plugin {
                    def: def("probe", "Openata Probe", Kind::Effect, "Modes, names and delay", modes(), || Box::new(sound::Wire::new())),
                    hero: page::show,
                    hero_params: &[15..31],
                },
            },
            Probe {
                id: "org.openata.probe-keys",
                maker: "Openata",
                role: Role::Keys,
                plugin: Plugin {
                    def: def("probe-keys", "Openata Probe Keys", Kind::Instrument, "Notes and a sidechain", keys(), || Box::new(sound::Sines::default())),
                    hero: page::show,
                    hero_params: &[8..64],
                },
            },
            Probe {
                id: "org.openata.probe-128",
                maker: "Openata",
                role: Role::Many,
                plugin: Plugin {
                    def: def("probe-128", long, Kind::Effect, "More controls than Live shows", many(), || Box::new(sound::Silent)),
                    hero: page::show,
                    hero_params: &[8..128],
                },
            },
            Probe {
                id: "org.openata.probe-notes",
                maker: "Openata",
                role: Role::Listen,
                plugin: Plugin {
                    def: def("probe-notes", "Openata Probe Notes In", Kind::Effect, "An effect that hears notes", readouts(Role::Listen).collect(), || {
                        Box::new(sound::Sines::default())
                    }),
                    hero: page::show,
                    hero_params: &[],
                },
            },
            Probe {
                id: "org.openata.probe-outs",
                maker: "Openata More",
                role: Role::Outs,
                plugin: Plugin {
                    def: def("probe-outs", "Openata Probe Outs", Kind::Instrument, "Four more outputs", outs(), || Box::new(sound::Sines::default())),
                    hero: page::show,
                    hero_params: &[],
                },
            },
        ]
    });
    &ALL
}
