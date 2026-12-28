//! Everything in a Rack file that is not our sound: the frame.
//!
//! The built-in frame follows a Rack that Live 12.0.2 saved, the oldest one we have seen, because an
//! older Live is likely to refuse a file from a newer one. `tests/fixtures` holds its outline and a
//! test compares. A person can also save one Rack in their own Live and use that as the frame.

use crate::xml::{Node, el, val};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Has an instrument in it, so it belongs on a MIDI track.
    Instrument,
    /// Effects only.
    Effect,
}
impl Kind {
    pub fn device(self) -> &'static str {
        match self {
            Self::Instrument => "InstrumentGroupDevice",
            Self::Effect => "AudioEffectGroupDevice",
        }
    }
    fn branch(self) -> &'static str {
        match self {
            Self::Instrument => "InstrumentBranchPreset",
            Self::Effect => "AudioEffectBranchPreset",
        }
    }
}

/// Whether a Rack switches MPE on for an instrument, so that Push 3 bends each note by itself. Live
/// keeps a list of VST3 plugins that get it on their own, and ours are not on it
/// (`Inputs/research/14`, section 3.1). It needs plugins that listen to all sixteen channels; a test
/// in `rack.rs` watches that.
pub const MPE: bool = true;
/// How many macro places a Rack has in Live 12.
pub const MACROS: usize = 16;
/// The number that Live 12.0 writes into every device.
const PROTECTION: u32 = 3072;

fn range(min: impl ToString, max: impl ToString) -> Vec<Node> {
    vec![val("Min", min), val("Max", max)]
}
fn target(name: &str) -> Node {
    el(name, vec![val("LockEnvelope", 0)]).with("Id", 0)
}
/// A knob with its range.
fn knob(name: impl Into<String>, now: impl ToString, min: impl ToString, max: impl ToString) -> Node {
    el(name, vec![val("LomId", 0), val("Manual", now), el("MidiControllerRange", range(min, max)), target("AutomationTarget"), target("ModulationTarget")])
}
fn switch(name: &str) -> Node {
    el(name, vec![val("LomId", 0), val("Manual", true), target("AutomationTarget"), el("MidiCCOnOffThresholds", range(64, 127))])
}
/// What Live writes at the beginning of any device.
fn device_head(open: bool) -> Vec<Node> {
    vec![
        val("LomId", 0),
        val("LomIdView", 0),
        val("IsExpanded", open),
        switch("On"),
        val("ModulationSourceCount", 0),
        el("ParametersListWrapper", vec![]).with("LomId", 0),
        el("Pointee", vec![]).with("Id", 0),
        val("LastSelectedTimeableIndex", 0),
        val("LastSelectedClipEnvelopeIndex", 0),
        el("LastPresetRef", vec![el("Value", vec![])]),
        el("LockedScripts", vec![]),
        val("IsFolded", false),
        val("ShouldShowPresetName", true),
        val("UserName", ""),
        val("Annotation", ""),
        el("SourceContext", vec![el("Value", vec![])]),
        val("OverwriteProtectionNumber", PROTECTION),
    ]
}
/// "This began as Live's own default preset", which every Rack says about itself.
fn preset_ref(device: &str) -> Node {
    let file = el(
        "FileRef",
        vec![
            val("RelativePathType", 0),
            val("RelativePath", ""),
            val("Path", ""),
            val("Type", 2),
            val("LivePackName", ""),
            val("LivePackId", ""),
            val("OriginalFileSize", 0),
            val("OriginalCrc", 0),
        ],
    );
    el("PresetRef", vec![el("AbletonDefaultPresetRef", vec![file, el("DeviceId", vec![]).with("Name", device)]).with("Id", 0)])
}
fn zone() -> Vec<Node> {
    vec![val("ZoneType", 0), val("FirstNoteChannel", 1), val("LastNoteChannel", 15)]
}

fn rack(kind: Kind) -> Node {
    let many = |name: &str, v: &dyn Fn(usize) -> String| -> Vec<Node> { (0..MACROS).map(|i| val(format!("{name}.{i}"), v(i))).collect() };
    let same = |name: &str, v: &str| many(name, &|_| v.to_string());
    let mut k = device_head(true);
    k.extend([
        el("Branches", vec![]),
        val("IsBranchesListVisible", false),
        val("IsReturnBranchesListVisible", false),
        val("IsRangesEditorVisible", false),
        val("AreDevicesVisible", true),
        val("NumVisibleMacroControls", 8),
    ]);
    k.extend((0..MACROS).map(|i| knob(format!("MacroControls.{i}"), 0, 0, 127)));
    k.extend(many("MacroDisplayNames", &|i| format!("Macro {}", i + 1)));
    k.extend(same("MacroDefaults", "-1"));
    k.extend(same("MacroAnnotations", ""));
    k.extend(same("ForceDisplayGenericValue", "false"));
    k.extend([
        val("AreMacroControlsVisible", true),
        val("IsAutoSelectEnabled", false),
        knob("ChainSelector", 0, 0, 127),
        val("ChainSelectorRelativePosition", -1073741824),
        val("ViewsToRestoreWhenUnfolding", 0),
        el("ReturnBranches", vec![]),
        val("BranchesSplitterProportion", 0.5),
        val("ShowBranchesInSessionMixer", false),
    ]);
    k.extend(same("MacroColor", "-1"));
    k.extend([
        val("LockId", 0),
        val("LockSeal", 0),
        el("ChainsListWrapper", vec![]).with("LomId", 0),
        el("ReturnChainsListWrapper", vec![]).with("LomId", 0),
        el("MacroVariations", vec![el("MacroSnapshots", vec![])]),
    ]);
    k.extend(same("ExcludeMacroFromRandomization", "false"));
    k.extend(same("ExcludeMacroFromSnapshots", "false"));
    k.push(val("AreMacroVariationsControlsVisible", false));
    if kind == Kind::Instrument {
        k.extend([val("ChainSelectorFilterMidiCtrl", false), val("RangeTypeIndex", 1), val("ShowsZonesInsteadOfNoteNames", false)]);
    }
    el(kind.device(), k).with("Id", 0)
}

/// An empty place for one of our plugins.
fn plugin(kind: Kind) -> Node {
    el(
        "Vst3Preset",
        vec![
            val("OverwriteProtectionNumber", PROTECTION),
            val("MpeEnabled", (MPE && kind == Kind::Instrument) as u8),
            el("MpeSettings", zone()),
            el("ParameterSettings", vec![]),
            val("IsOn", true),
            val("PowerMacroControlIndex", -1),
            el("PowerMacroMappingRange", range(64, 127)),
            val("IsFolded", false),
            val("StoredAllParameters", true),
            val("DeviceLomId", 0),
            val("DeviceViewLomId", 0),
            val("IsOnLomId", 0),
            val("ParametersListWrapperLomId", 0),
            el("Uid", (0..4).map(|i| val(format!("Fields.{i}"), 0)).collect()),
            val("DeviceType", 1),
            el("ProcessorState", vec![]),
            el("ControllerState", vec![]),
            val("Name", ""),
            el("PresetRef", vec![]),
        ],
    )
    .with("Id", 0)
}

/// Volume and place of the chain.
fn mixer() -> Node {
    let name = "AudioBranchMixerDevice";
    let mut k = device_head(true);
    k.extend([
        switch("Speaker"),
        knob("Volume", 1, "0.0003162277571", "1.99526238"),
        knob("Panorama", 0, -1, 1),
        el("SendInfos", vec![]),
        el(
            "RoutingHelper",
            vec![
                el("Routable", vec![val("Target", "AudioOut/None"), val("UpperDisplayString", "No Output"), val("LowerDisplayString", ""), el("MpeSettings", zone())]),
                val("TargetEnum", 0),
            ],
        ),
        el("SendsListWrapper", vec![]).with("LomId", 0),
    ]);
    let device = el("Device", vec![el(name, k).with("Id", 0)]);
    el("MixerPreset", vec![el("AbletonDevicePreset", vec![val("OverwriteProtectionNumber", PROTECTION), device, preset_ref(name)]).with("Id", 0)])
}

fn branch(kind: Kind) -> Node {
    let fade = |a: i32, b: i32| vec![val("Min", a), val("Max", b), val("CrossfadeMin", a), val("CrossfadeMax", b)];
    let mut k = vec![
        val("Name", ""),
        val("IsSoloed", false),
        el("DevicePresets", vec![plugin(kind)]),
        mixer(),
        el("BranchSelectorRange", fade(0, 0)),
        val("SessionViewBranchWidth", 55),
        val("DocumentColorIndex", 12),
        val("AutoColored", true),
        val("AutoColorScheme", 0),
        el("SourceContext", vec![]),
    ];
    if kind == Kind::Instrument {
        k.push(el("ZoneSettings", vec![el("KeyRange", fade(0, 127)), el("VelocityRange", fade(1, 127))]));
    }
    el(kind.branch(), k).with("Id", 0)
}

pub fn built_in(kind: Kind) -> Node {
    let root = el("Ableton", vec![el(
        "GroupDevicePreset",
        vec![
            val("OverwriteProtectionNumber", PROTECTION),
            el("Device", vec![rack(kind)]),
            preset_ref(kind.device()),
            el("BranchPresets", vec![branch(kind)]),
            el("ReturnBranchPresets", vec![]),
        ],
    )]);
    // The version of Live whose layout this is. Live reads it to know how old a file is.
    root.with("MajorVersion", 5)
        .with("MinorVersion", "12.0_12049")
        .with("SchemaChangeCount", 7)
        .with("Creator", "Ableton Live 12.0.2")
        .with("Revision", "491da1ed8895d44bdc37957be5734e06410c070f")
}

pub fn kind_of(rack: &Node) -> Option<Kind> {
    let name = &rack.at("GroupDevicePreset/Device/*")?.name;
    [Kind::Instrument, Kind::Effect].into_iter().find(|k| k.device() == name)
}

/// Turns a Rack that a person saved in their own Live into a frame. What it said about their
/// computer (folders, Packs, names, notes) is taken out, so it does not travel in every new Rack.
pub fn learned(rack: &Node) -> Result<(Kind, Node), String> {
    let kind = kind_of(rack).ok_or("this is not an Instrument Rack or an Audio Effect Rack")?;
    let mut f = rack.clone();
    let chains = f.at_mut("GroupDevicePreset/BranchPresets").ok_or("the Rack has no chains")?;
    chains.kids.truncate(1);
    let chain = chains.kids.first_mut().ok_or("the Rack has no chains")?;
    let plugins = chain.at_mut("DevicePresets").ok_or("the chain is empty")?;
    plugins.kids.retain(|d| d.name == "Vst3Preset");
    plugins.kids.truncate(1);
    if plugins.kids.is_empty() {
        return Err("there is no VST3 plugin in the first chain. Put one Common Tone plugin into the Rack".into());
    }
    f.each(&mut |n| match n.name.as_str() {
        "Path" | "RelativePath" | "LivePackName" | "LivePackId" | "SourceHint" | "UserName" | "Annotation" => n.set("Value", ""),
        "LastPresetRef" | "SourceContext" => n.kids.iter_mut().for_each(|k| k.kids.clear()),
        "MacroSnapshots" => n.kids.clear(),
        _ => {}
    });
    if let Some(r) = f.at_mut("GroupDevicePreset/PresetRef") {
        *r = preset_ref(kind.device());
    }
    Ok((kind, f))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One line per element, as in the fixtures.
    fn outline(n: &Node, path: &str, out: &mut Vec<String>) {
        let name = match n.name.rsplit_once('.') {
            Some((a, b)) if b.bytes().all(|c| c.is_ascii_digit()) => format!("{a}.N"),
            _ => n.name.clone(),
        };
        let p = if path.is_empty() { name } else { format!("{path}/{name}") };
        if !out.iter().any(|l| l.split(' ').next() == Some(&p)) {
            let quiet = p == "Ableton" || p.contains("Uid/Fields") || p.ends_with("/DocumentColorIndex") || p.ends_with("/ProcessorState");
            let a = if quiet { String::new() } else { n.attrs.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" ") };
            out.push(format!("{p} {a}").trim_end().to_string());
        }
        n.kids.iter().for_each(|k| outline(k, &p, out));
    }
    fn lines(text: &str) -> Vec<&str> {
        text.lines().filter(|l| !l.starts_with('#')).collect()
    }

    #[test]
    fn the_instrument_frame_is_the_one_live_12_0_2_saved() {
        let mut ours = vec![];
        outline(&built_in(Kind::Instrument), "", &mut ours);
        let live = lines(include_str!("../tests/fixtures/live_12_0_2_instrument_rack.txt"));
        // That Rack shows four macros, and one mapped knob is listed.
        let wanted: Vec<String> = live
            .iter()
            .filter(|l| !l.contains("/ParameterSettings/"))
            .map(|l| l.replace("NumVisibleMacroControls Value=4", "NumVisibleMacroControls Value=8"))
            .collect();
        assert_eq!(ours, wanted);
    }

    /// We have no effect Rack from 12.0.2. One from 12.3.2 must hold everything ours holds, in the
    /// same order, and what it has more must be the additions that instrument Racks got as well.
    #[test]
    fn the_effect_frame_agrees_with_live_12_3_2() {
        let mut ours = vec![];
        outline(&built_in(Kind::Effect), "", &mut ours);
        let live = lines(include_str!("../tests/fixtures/live_12_3_2_effect_rack.txt"));
        let name = |l: &str| l.split(' ').next().unwrap().to_string();
        let ours: Vec<String> = ours.iter().map(|l| name(l)).collect();
        let more: Vec<&str> = live.iter().map(|l| l.split(' ').next().unwrap()).filter(|l| !ours.iter().any(|o| o == l)).collect();
        assert!(more.iter().all(|l| ["BreakoutIsExpanded", "MpePitchBendUsesTuning", "ViewData", "SourceHint"].contains(&l.rsplit('/').next().unwrap())), "{more:?}");
        let live: Vec<String> = live.iter().map(|l| name(l)).filter(|l| !more.contains(&l.as_str())).collect();
        assert_eq!(ours, live);
    }

    #[test]
    fn a_saved_rack_loses_what_it_says_about_the_computer() {
        let mut r = built_in(Kind::Instrument);
        r.put("GroupDevicePreset/PresetRef/AbletonDefaultPresetRef/FileRef/Path", "C:/Users/Somebody/Music");
        r.put("GroupDevicePreset/Device/InstrumentGroupDevice/Annotation", "Somebody's notes");
        r.at_mut("GroupDevicePreset/Device/InstrumentGroupDevice/LastPresetRef/Value").unwrap().kids.push(val("Path", "C:/Users/Somebody"));
        let chain = r.at("GroupDevicePreset/BranchPresets/*").unwrap().clone();
        r.at_mut("GroupDevicePreset/BranchPresets").unwrap().kids.push(chain);
        let (kind, f) = learned(&r).unwrap();
        assert_eq!(kind, Kind::Instrument);
        assert!(!f.write().contains("Somebody"));
        assert_eq!(f.at("GroupDevicePreset/BranchPresets").unwrap().kids.len(), 1);
        assert!(learned(&val("Ableton", 1)).is_err());
    }
}
