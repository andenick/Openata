//! Racks (`.adg`): the files that put our plugins, with a sound already loaded, onto a track in Live.
//!
//! The layout was worked out from Racks that Live itself saved; see `docs/LOADER.md`. **No Rack from
//! here has been opened in Live yet**, so every file is taken apart again and checked before it is
//! handed out.

use crate::frame::{self, Kind, MACROS};
use crate::xml::{Node, el, val};
use ct_core::{PluginDef, Shared, Sound, serde_json};
use std::io::{Read, Write};
use std::path::Path;
use uuid::Uuid;

/// How our plugins are numbered inside a VST3 host: position in the list. `ct-plugin` decides this;
/// a test reads its source and fails when the two part ways.
pub fn param_id(index: usize) -> usize {
    index
}
/// Nothing we write comes near this. It stops a file that unpacks into gigabytes.
const LARGEST: u64 = 32 << 20;

/// The plugin's VST3 ID. The wrapper makes it from the plugin's name, so it is the same everywhere.
pub fn vst3_id(def: &PluginDef) -> [u8; 16] {
    *Uuid::new_v5(&Uuid::NAMESPACE_DNS, def.clap_id().as_bytes()).as_bytes()
}
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02X}")).collect()
}
fn unhex(t: &str) -> Option<Vec<u8>> {
    let t: Vec<u8> = t.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let digit = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    t.len().is_multiple_of(2).then(|| t.chunks(2).map(|c| Some(digit(c[0])? << 4 | digit(c[1])?)).collect())?
}

/// What the plugin saves in a session: every knob, and movement if there is any.
pub fn state(def: &PluginDef, s: &Sound) -> String {
    let shared = Shared::new(def.params);
    s.knobs.iter().enumerate().for_each(|(i, n)| shared.store_norm(i, *n));
    shared.set_movement(s.movement);
    def.save(&shared).to_string()
}

#[derive(Clone)]
pub struct Slot {
    pub plugin: &'static ct_ui::Plugin,
    pub sound: Sound,
}
#[derive(Clone)]
pub struct Rack {
    pub name: String,
    /// Shown in Live's Info view.
    pub note: String,
    /// In signal order. An instrument comes first.
    pub chain: Vec<Slot>,
    /// Volume of the chain in dB.
    pub level: f32,
}

/// What stands around our sounds: built in, or learned from a Rack of the person's own Live.
#[derive(Clone)]
pub struct Frames {
    instrument: Node,
    effect: Node,
    /// Which of the two were learned.
    pub learned: Vec<Kind>,
}
impl Frames {
    pub fn built_in() -> Self {
        Self { instrument: frame::built_in(Kind::Instrument), effect: frame::built_in(Kind::Effect), learned: vec![] }
    }
    fn file(folder: &Path, k: Kind) -> std::path::PathBuf {
        folder.join(match k {
            Kind::Instrument => "instrument.adg",
            Kind::Effect => "effect.adg",
        })
    }
    /// Frames saved with [`Self::learn`], and the built-in ones where there are none.
    pub fn load(folder: &Path) -> Self {
        let mut f = Self::built_in();
        for k in [Kind::Instrument, Kind::Effect] {
            if let Some((kind, node)) = std::fs::read(Self::file(folder, k)).ok().and_then(|b| frame::learned(&unpack(&b).ok()?).ok())
                && kind == k
            {
                f.learned.push(k);
                *f.of_mut(k) = node;
            }
        }
        f
    }
    /// Takes the frame out of a Rack saved by Live and keeps it for all Racks to come.
    pub fn learn(folder: &Path, rack: &[u8]) -> Result<Kind, String> {
        let (kind, node) = frame::learned(&unpack(rack)?)?;
        std::fs::create_dir_all(folder).and_then(|_| std::fs::write(Self::file(folder, kind), pack(&node))).map_err(|e| format!("cannot keep the frame: {e}"))?;
        Ok(kind)
    }
    pub fn forget(folder: &Path) {
        [Kind::Instrument, Kind::Effect].iter().for_each(|k| _ = std::fs::remove_file(Self::file(folder, *k)));
    }
    fn of(&self, k: Kind) -> &Node {
        if k == Kind::Instrument { &self.instrument } else { &self.effect }
    }
    fn of_mut(&mut self, k: Kind) -> &mut Node {
        if k == Kind::Instrument { &mut self.instrument } else { &mut self.effect }
    }
}

pub fn pack(n: &Node) -> Vec<u8> {
    // No time stamp: the same sound gives the same file, so an update can tell what changed.
    let mut z = flate2::GzBuilder::new().mtime(0).write(vec![], flate2::Compression::best());
    z.write_all(n.write().as_bytes()).and_then(|_| z.finish()).expect("writing to memory")
}
pub fn unpack(b: &[u8]) -> Result<Node, String> {
    let mut text = String::new();
    let mut z = flate2::read::GzDecoder::new(b).take(LARGEST + 1);
    z.read_to_string(&mut text).map_err(|e| format!("not a file that Live packs: {e}"))?;
    if text.len() as u64 > LARGEST {
        return Err("far too large for a Rack".into());
    }
    let n = Node::read(&text)?;
    if n.name != "Ableton" {
        return Err("not a file from Live".into());
    }
    Ok(n)
}

const DEVICES: &str = "GroupDevicePreset/BranchPresets/*/DevicePresets";
const VOLUME: &str = "MixerPreset/AbletonDevicePreset/Device/AudioBranchMixerDevice/Volume/Manual";

fn number(x: f64) -> String {
    let t = format!("{x:.6}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t.is_empty() || t == "-0" { "0".into() } else { t.into() }
}

impl Rack {
    pub fn kind(&self) -> Kind {
        if self.chain.first().is_some_and(|s| s.plugin.def.kind == ct_core::Kind::Instrument) { Kind::Instrument } else { Kind::Effect }
    }
    /// The finished file, already checked. With `macros`, the first plugin's eight most useful knobs
    /// become the Rack's, so that Push shows them at once.
    pub fn file(&self, frames: &Frames, macros: bool) -> Result<Vec<u8>, String> {
        let b = pack(&self.node(frames, macros)?);
        let c = check(&b).map_err(|e| format!("{}: {e}", self.name))?;
        let same = c.chain.len() == self.chain.len()
            && c.chain.iter().zip(&self.chain).all(|(a, b)| a.0.slug == b.plugin.def.slug && close(&a.1, &b.sound) && a.1.movement == settled(b).movement);
        if same && c.name == clean(&self.name) { Ok(b) } else { Err(format!("{}: the file does not hold the sound it was made from", self.name)) }
    }

    fn node(&self, frames: &Frames, macros: bool) -> Result<Node, String> {
        let kind = self.kind();
        let misplaced = |(i, s): (usize, &Slot)| match s.plugin.def.kind {
            ct_core::Kind::Instrument => i > 0,
            ct_core::Kind::Effect => false,
            ct_core::Kind::Midi => true,
        };
        if self.chain.is_empty() || self.chain.iter().enumerate().any(misplaced) {
            return Err(format!("{}: a chain is one instrument and then effects, or effects only", self.name));
        }
        let mut root = frames.of(kind).clone();
        let proto = root.at(&format!("{DEVICES}/Vst3Preset")).ok_or("the frame has no place for a plugin")?.clone();
        root.at_mut(DEVICES).ok_or("the frame has no chain")?.kids = self.chain.iter().enumerate().map(|(i, s)| device(&proto, i, s, macros && i == 0)).collect();
        let chain = root.at_mut("GroupDevicePreset/BranchPresets/*").ok_or("the frame has no chain")?;
        if !chain.put("Name", clean(&self.name)) || !chain.put(VOLUME, number(10f64.powf(self.level as f64 / 20.0))) {
            return Err("the frame has no name or no volume".into());
        }
        let first = &self.chain[0];
        let dev = root.at_mut("GroupDevicePreset/Device/*").ok_or("the frame has no Rack")?;
        dev.put("Annotation", clean(&self.note));
        let mapped = if macros { first.plugin.def.params.len().min(8) } else { 0 };
        dev.put("NumVisibleMacroControls", 8);
        for i in 0..MACROS {
            let (name, now) = match first.plugin.def.params.get(i).filter(|_| i < mapped) {
                Some(p) => (p.name.to_string(), first.sound.knobs[i] as f64 * 127.0),
                None => (format!("Macro {}", i + 1), 0.0),
            };
            dev.put(&format!("MacroDisplayNames.{i}"), name);
            dev.put(&format!("MacroControls.{i}/Manual"), number(now));
            // Where the knob returns to on a double-click: the preset, not zero.
            dev.put(&format!("MacroDefaults.{i}"), if i < mapped { number(now) } else { "-1".into() });
        }
        Ok(root)
    }
}

fn device(proto: &Node, i: usize, s: &Slot, macros: bool) -> Node {
    let def = &s.plugin.def;
    let mut n = proto.clone().with("Id", i);
    let id = vst3_id(def);
    for (k, part) in id.chunks(4).enumerate() {
        n.put(&format!("Uid/Fields.{k}"), i32::from_be_bytes(part.try_into().expect("four bytes")));
    }
    let plays = def.kind == ct_core::Kind::Instrument;
    n.put("DeviceType", if plays { 1 } else { 2 });
    if i > 0 {
        n.put("MpeEnabled", 0);
    }
    n.put("Name", "");
    let text = hex(state(def, &s.sound).as_bytes());
    let rows: Vec<&str> = text.as_bytes().chunks(80).map(|r| std::str::from_utf8(r).expect("only digits")).collect();
    for (name, text) in [("ProcessorState", rows.join("\n")), ("ControllerState", String::new())] {
        if let Some(k) = n.at_mut(name) {
            k.text = text;
        }
    }
    if let Some(p) = n.at_mut("PresetRef") {
        p.kids.clear();
    }
    if let Some(p) = n.at_mut("ParameterSettings") {
        // If Live wrote one in the frame, follow it: it knows its own form better than we do.
        let proto = p.kids.iter().find(|k| k.name == "PluginParameterSettings").cloned().unwrap_or_else(mapping);
        p.kids = if macros { (0..def.params.len().min(8)).map(|i| map(&proto, i)).collect() } else { vec![] };
    }
    n
}

/// One knob of the plugin on one macro of the Rack.
fn mapping() -> Node {
    // Live stores the knob's own scale here. Our VST3 parameters all run from 0 to 1, stepped ones
    // too: the wrapper leaves Steinberg's `Parameter::toPlain` as it is.
    let range = el("MidiControllerRange", vec![el("MidiControllerRange", vec![val("Min", 0), val("Max", 1)]).with("Id", 0)]);
    let k = vec![val("Index", 0), val("VisualIndex", 0), val("ParameterId", 0), val("Type", "PluginFloatParameter"), val("MacroControlIndex", 0), range, val("LomId", 0)];
    el("PluginParameterSettings", k).with("Id", 0)
}
fn map(proto: &Node, i: usize) -> Node {
    let mut n = proto.clone().with("Id", i);
    n.put("Index", i);
    n.put("VisualIndex", i);
    n.put("ParameterId", param_id(i));
    n.put("MacroControlIndex", i);
    // The full way of the knob, whatever part of it somebody had chosen in the frame.
    n.put("MidiControllerRange/MidiControllerRange/Min", 0);
    n.put("MidiControllerRange/MidiControllerRange/Max", 1);
    n
}

/// Names come from people and go into a file: one line, no control characters.
fn clean(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().to_string()
}
/// The sound after one trip through the plugin's own saving and loading.
fn settled(s: &Slot) -> Sound {
    let v = serde_json::from_str(&state(&s.plugin.def, &s.sound)).unwrap_or_default();
    s.plugin.def.load_sound(&v).unwrap_or_else(|_| s.sound.clone())
}
fn close(a: &Sound, b: &Sound) -> bool {
    a.knobs.len() == b.knobs.len() && a.knobs.iter().zip(&b.knobs).all(|(a, b)| (a - b).abs() < 1e-3)
}

/// What a Rack holds.
pub struct Checked {
    pub kind: Kind,
    pub name: String,
    pub chain: Vec<(&'static PluginDef, Sound)>,
    /// Name, and the knob of the first plugin that it turns.
    pub macros: Vec<(String, usize)>,
    pub level: f32,
}

/// Takes a Rack apart and says what is wrong with it. As strict as we can be without Live.
pub fn check(b: &[u8]) -> Result<Checked, String> {
    let root = unpack(b)?;
    for a in ["MajorVersion", "MinorVersion", "SchemaChangeCount", "Creator", "Revision"] {
        root.attr(a).filter(|v| !v.is_empty()).ok_or(format!("does not say {a}"))?;
    }
    let kind = frame::kind_of(&root).ok_or("neither an Instrument Rack nor an Audio Effect Rack")?;
    let dev = root.at("GroupDevicePreset/Device/*").ok_or("no Rack inside")?;
    let chains = root.at("GroupDevicePreset/BranchPresets").ok_or("no chains")?;
    let [chain] = chains.kids.as_slice() else { return Err(format!("{} chains instead of one", chains.kids.len())) };
    let devices = &chain.at("DevicePresets").ok_or("no devices")?.kids;
    if devices.is_empty() {
        return Err("the chain is empty".into());
    }
    let mut found = vec![];
    let mut macros: Vec<(usize, String, usize)> = vec![];
    for (i, d) in devices.iter().enumerate() {
        let (def, sound) = check_device(d, i)?;
        let plays = def.kind == ct_core::Kind::Instrument;
        if plays != (kind == Kind::Instrument && i == 0) {
            return Err(format!("{} is in the wrong place", def.name));
        }
        for m in &d.at("ParameterSettings").ok_or("no list of mapped knobs")?.kids {
            let number = |k: &str| m.value(k).and_then(|v| v.parse::<usize>().ok()).ok_or(format!("a mapped knob has no {k}"));
            let (at, to) = (number("MacroControlIndex")?, number("ParameterId")?);
            let param = (0..def.params.len()).find(|p| param_id(*p) == to).ok_or(format!("{} has no knob number {to}", def.name))?;
            if at >= MACROS || macros.iter().any(|(a, ..)| *a == at) || i > 0 {
                return Err(format!("macro {at} is used twice or does not exist"));
            }
            let place = dev.value(&format!("MacroControls.{at}/Manual")).and_then(|v| v.parse::<f32>().ok()).ok_or(format!("macro {at} has no position"))?;
            // A mapped macro moves the knob when the Rack loads, so the two must agree.
            if (place / 127.0 - sound.knobs[param]).abs() > 1e-3 {
                return Err(format!("macro {} stands at {:.3}, but the sound has {} at {:.3}", at + 1, place / 127.0, def.params[param].name, sound.knobs[param]));
            }
            macros.push((at, dev.value(&format!("MacroDisplayNames.{at}")).unwrap_or_default().to_string(), param));
        }
        found.push((def, sound));
    }
    let level: f32 = chain.value(VOLUME).and_then(|v| v.parse().ok()).ok_or("the chain has no volume")?;
    if !(0.0003..=1.9953).contains(&level) {
        return Err(format!("the chain's volume, {level}, is outside Live's fader"));
    }
    let name = chain.value("Name").unwrap_or_default().to_string();
    macros.sort_by_key(|m| m.0);
    Ok(Checked { kind, name, chain: found, macros: macros.into_iter().map(|(_, n, p)| (n, p)).collect(), level: 20.0 * level.log10() })
}

fn check_device(d: &Node, i: usize) -> Result<(&'static PluginDef, Sound), String> {
    if d.name != "Vst3Preset" || d.attr("Id") != Some(&i.to_string()) {
        return Err(format!("device {} is not a numbered VST3 plugin", i + 1));
    }
    let mut id = vec![];
    for k in 0..4 {
        let part: i32 = d.value(&format!("Uid/Fields.{k}")).and_then(|v| v.parse().ok()).ok_or("a plugin has no ID")?;
        id.extend(part.to_be_bytes());
    }
    let def = ct_registry::all().iter().map(|p| &p.def).find(|p| vst3_id(p)[..] == id[..]).ok_or(format!("plugin {} is not one of ours", hex(&id)))?;
    let kind = if def.kind == ct_core::Kind::Instrument { "1" } else { "2" };
    if d.value("DeviceType") != Some(kind) {
        return Err(format!("{} has the wrong device type", def.name));
    }
    let raw = unhex(&d.at("ProcessorState").ok_or("a plugin has no sound")?.text).ok_or("the sound is damaged")?;
    let v: serde_json::Value = serde_json::from_slice(&raw).map_err(|e| format!("the sound of {} is damaged: {e}", def.name))?;
    let sound = def.load_sound(&v)?;
    // Later defaults must not change old Racks, so a Rack lists every knob.
    if let Some(p) = def.params.iter().find(|p| !v["params"][p.id].is_number()) {
        return Err(format!("{} does not say where {} stands", def.name, p.name));
    }
    Ok((def, sound))
}

/// Compares a Rack that Live saved with ours for the same sounds. This is the first test for a real
/// copy of Live: every line of the answer is something we may have wrong.
pub fn compare(live: &[u8]) -> Result<Vec<String>, String> {
    let theirs = unpack(live)?;
    let kind = frame::kind_of(&theirs).ok_or("this is not an Instrument Rack or an Audio Effect Rack")?;
    let devices = &theirs.at(DEVICES).ok_or("the Rack has no chains")?.kids;
    let mut chain = vec![];
    for (i, d) in devices.iter().enumerate() {
        // Live may number devices in another way, which is not what this looks at.
        let (def, sound) = check_device(&d.clone().with("Id", i), i)?;
        chain.push(Slot { plugin: ct_registry::find(def.slug).expect("was just found"), sound });
    }
    let name = theirs.value("GroupDevicePreset/BranchPresets/*/Name").unwrap_or_default().to_string();
    let mapped = !devices[0].at("ParameterSettings").is_none_or(|p| p.kids.is_empty());
    // The person's own note and volume are no difference.
    let note = theirs.value("GroupDevicePreset/Device/*/Annotation").unwrap_or_default().to_string();
    let volume: f32 = theirs.value(&format!("GroupDevicePreset/BranchPresets/*/{VOLUME}")).and_then(|v| v.parse().ok()).unwrap_or(1.0);
    let ours = Rack { name, note, chain, level: 20.0 * volume.max(1e-6).log10() }.node(&Frames::built_in(), mapped)?;
    let mut out = vec![format!("{} saved by {}", if kind == Kind::Instrument { "Instrument Rack" } else { "Audio Effect Rack" }, theirs.attr("Creator").unwrap_or("an unknown program"))];
    differences(&theirs, &ours, "", &mut out);
    Ok(out)
}
fn differences(live: &Node, ours: &Node, path: &str, out: &mut Vec<String>) {
    let p = if path.is_empty() { live.name.clone() } else { format!("{path}/{}", live.name) };
    for (k, v) in &live.attrs {
        let o = ours.attr(k);
        let same = o == Some(v) || matches!((v.parse::<f64>(), o.map(str::parse::<f64>)), (Ok(a), Some(Ok(b))) if (a - b).abs() < 1e-3);
        if !same {
            out.push(format!("{p}: Live has {k} {v:?}, we have {}", o.map_or("nothing".into(), |o| format!("{o:?}"))));
        }
    }
    let digits = |n: &Node| n.text.split_whitespace().collect::<String>();
    if live.name != "ProcessorState" && digits(live) != digits(ours) {
        out.push(format!("{p}: Live has other contents"));
    }
    // The same name can come several times, so the n-th belongs to the n-th.
    let nth = |n: &Node, name: &str, k: usize| n.kids.iter().filter(|x| x.name == name).nth(k).cloned();
    let mut seen: Vec<(&str, usize)> = vec![];
    for k in &live.kids {
        let at = seen.iter().filter(|s| s.0 == k.name).count();
        seen.push((&k.name, at));
        match nth(ours, &k.name, at) {
            Some(o) => differences(k, &o, &p, out),
            None => out.push(format!("{p}/{}: only Live has this", k.name)),
        }
    }
    for k in &ours.kids {
        let have = live.kids.iter().filter(|x| x.name == k.name).count();
        if ours.kids.iter().filter(|x| x.name == k.name).count() > have && !out.iter().any(|l| l.starts_with(&format!("{p}/{}: only we", k.name))) {
            out.push(format!("{p}/{}: only we have this", k.name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::MPE;
    use std::sync::Arc;

    pub fn sound(slug: &str, preset: &str) -> Slot {
        let plugin = ct_registry::find(slug).unwrap();
        let e = plugin.def.library().iter().find(|e| e.name == preset).unwrap_or_else(|| panic!("{slug} has no {preset}"));
        Slot { plugin, sound: e.sound.clone() }
    }
    fn kick() -> Rack {
        Rack { name: "Club kick".into(), note: "Firm <house> kick".into(), chain: vec![sound("thud", "Club kick")], level: 0.0 }
    }

    /// Compared with IDs that a built library reported, not with our own arithmetic.
    #[test]
    fn ids_are_those_of_the_built_plugins() {
        let mut seen = 0;
        for l in include_str!("../tests/fixtures/vst3_ids.txt").lines().filter(|l| !l.starts_with('#')) {
            let (slug, id) = l.split_once(' ').unwrap();
            if let Some(p) = ct_registry::find(slug) {
                assert_eq!(hex(&vst3_id(&p.def)), id, "{slug}");
                seen += 1;
            }
        }
        assert!(seen >= 60, "{seen}");
    }

    /// If this fails, `ct-plugin` changed what the host sees and Racks have to follow.
    #[test]
    fn the_plugins_still_number_their_knobs_like_this() {
        let source = include_str!("../../ct-plugin/src/main_thread.rs");
        assert!(source.contains("id: ClapId::new(index),\n            flags,"), "parameters are numbered in a new way: change param_id");
        assert!(source.contains("max_value: s.steps().unwrap_or(1) as f64"), "the range of parameters changed: look at mapping()");
        let all = source.split("fn num_midi_channels").nth(1).unwrap().split('}').next().unwrap().lines().any(|l| l.trim() == "16");
        assert_eq!(all, MPE, "Racks may switch MPE on only if the plugins listen to all channels: change frame::MPE");
    }

    #[test]
    fn a_rack_holds_the_sound_and_the_macros() {
        let b = kick().file(&Frames::built_in(), true).unwrap();
        let c = check(&b).unwrap();
        assert_eq!((c.kind, c.name.as_str(), c.chain.len()), (Kind::Instrument, "Club kick", 1));
        let names: Vec<&str> = c.macros.iter().map(|m| m.0.as_str()).collect();
        assert_eq!(names, ["Tune", "Punch", "Sweep", "Decay", "Click", "Drive", "Tone", "Level"]);
        let root = unpack(&b).unwrap();
        assert_eq!(root.value("GroupDevicePreset/BranchPresets/*/DevicePresets/*/Uid/Fields.0"), Some("607638834"));
        assert_eq!(root.value("GroupDevicePreset/Device/*/Annotation"), Some("Firm <house> kick"));
        assert_eq!(root.value(&format!("{DEVICES}/*/MpeEnabled")), Some("1"));
        assert_eq!(b, kick().file(&Frames::built_in(), true).unwrap(), "the same sound must give the same file");
        assert!(check(&kick().file(&Frames::built_in(), false).unwrap()).unwrap().macros.is_empty());
    }

    #[test]
    fn a_chain_keeps_its_order_and_level() {
        let r = Rack { chain: vec![sound("thud", "Club kick"), sound("shear", "Drum bus headroom")], level: -12.0, ..kick() };
        let b = r.file(&Frames::built_in(), true).unwrap();
        let mpe = |k: usize| unpack(&b).unwrap().at(DEVICES).unwrap().kids[k].value("MpeEnabled").map(str::to_string);
        assert_eq!((mpe(0).as_deref(), mpe(1).as_deref()), (Some("1"), Some("0")), "only the instrument");
        let c = check(&b).unwrap();
        assert_eq!(c.chain.iter().map(|d| d.0.slug).collect::<Vec<_>>(), ["thud", "shear"]);
        assert!((c.level + 12.0).abs() < 0.01, "{}", c.level);
        let wrong = Rack { chain: r.chain.into_iter().rev().collect(), ..kick() };
        assert!(wrong.file(&Frames::built_in(), true).is_err());
    }

    #[test]
    fn effects_make_an_effect_rack() {
        let r = Rack { chain: vec![sound("shear", "Drum bus headroom")], ..kick() };
        let b = r.file(&Frames::built_in(), true).unwrap();
        let root = unpack(&b).unwrap();
        assert_eq!(root.at("GroupDevicePreset/Device/*").unwrap().name, "AudioEffectGroupDevice");
        assert_eq!(root.at("GroupDevicePreset/BranchPresets/*").unwrap().name, "AudioEffectBranchPreset");
        assert_eq!(root.value("GroupDevicePreset/BranchPresets/*/DevicePresets/*/DeviceType"), Some("2"));
    }

    /// Every factory sound becomes a Rack that gives the very same sound back.
    #[test]
    fn every_preset_survives() {
        let frames = Frames::built_in();
        let mut n = 0;
        for p in ct_registry::all() {
            for e in p.def.library() {
                let r = Rack { name: e.name.clone(), note: e.desc.clone(), chain: vec![Slot { plugin: p, sound: e.sound.clone() }], level: 0.0 };
                r.file(&frames, true).unwrap_or_else(|e| panic!("{}: {e}", p.def.slug));
                n += 1;
            }
        }
        println!("{n} presets");
        assert!(n > 1000);
    }

    #[test]
    fn damaged_and_foreign_files_are_refused() {
        let good = unpack(&kick().file(&Frames::built_in(), true).unwrap()).unwrap();
        let with = |f: &dyn Fn(&mut Node)| {
            let mut n = good.clone();
            f(&mut n);
            check(&pack(&n)).err().expect("must be refused")
        };
        let dev = format!("{DEVICES}/Vst3Preset");
        assert!(with(&|n| _ = n.put(&format!("{dev}/Uid/Fields.2"), 5)).contains("not one of ours"));
        assert!(with(&|n| _ = n.put(&format!("{dev}/DeviceType"), 2)).contains("wrong device type"));
        assert!(with(&|n| n.at_mut(&format!("{dev}/ProcessorState")).unwrap().text = "7B7".into()).contains("damaged"));
        assert!(with(&|n| n.at_mut(&format!("{dev}/ProcessorState")).unwrap().text = hex(br#"{"format":1,"plugin":"thud","params":{}}"#)).contains("does not say where"));
        assert!(with(&|n| _ = n.put("GroupDevicePreset/Device/*/MacroControls.0/Manual", 3)).contains("macro 1 stands at"));
        assert!(with(&|n| _ = n.put(&format!("{dev}/ParameterSettings/*/ParameterId"), 900)).contains("no knob number 900"));
        for b in [&b""[..], b"not packed", &pack(&val("Something", 1))] {
            assert!(check(b).is_err());
        }
        // Zeros pack a thousandfold.
        let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::best());
        z.write_all(&vec![b' '; LARGEST as usize + 10]).unwrap();
        assert!(check(&z.finish().unwrap()).err().unwrap().contains("too large"));
    }

    #[test]
    fn a_rack_from_live_can_be_compared_and_used_as_frame() {
        let mut live = unpack(&kick().file(&Frames::built_in(), true).unwrap()).unwrap().with("Creator", "Ableton Live 12.9.9");
        live.put(&format!("{DEVICES}/Vst3Preset/MpeEnabled"), 7);
        live.at_mut(&format!("{DEVICES}/Vst3Preset")).unwrap().kids.push(val("Brandnew", 1));
        live.put(&format!("{DEVICES}/Vst3Preset/ParameterSettings/*/Type"), "PluginNewParameter");
        live.put("GroupDevicePreset/Device/*/Annotation", "");
        let d = compare(&pack(&live)).unwrap();
        assert!(d[0].contains("12.9.9"));
        assert!(d.iter().any(|l| l.contains("MpeEnabled: Live has Value \"7\"")), "{d:#?}");
        assert!(d.iter().any(|l| l.contains("Brandnew: only Live has this")), "{d:#?}");
        assert_eq!(d.len(), 5, "{d:#?}");

        let folder = std::env::temp_dir().join(format!("ct-loader-frames-{}", std::process::id()));
        assert_eq!(Frames::learn(&folder, &pack(&live)).unwrap(), Kind::Instrument);
        let f = Frames::load(&folder);
        assert_eq!(f.learned, [Kind::Instrument]);
        let n = unpack(&kick().file(&f, true).unwrap()).unwrap();
        assert_eq!(n.attr("Creator"), Some("Ableton Live 12.9.9"));
        assert_eq!(n.value(&format!("{DEVICES}/Vst3Preset/Brandnew")), Some("1"));
        assert_eq!(n.at(&format!("{DEVICES}/Vst3Preset/ParameterSettings")).unwrap().kids.iter().filter(|k| k.value("Type") == Some("PluginNewParameter")).count(), 8);
        Frames::forget(&folder);
        assert!(Frames::load(&folder).learned.is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// The state goes through the plugin's own reading code and into a running engine.
    #[test]
    fn the_sound_in_a_rack_plays() {
        let c = check(&kick().file(&Frames::built_in(), true).unwrap()).unwrap();
        let (def, s) = &c.chain[0];
        let shared = Arc::new(Shared::new(def.params));
        s.knobs.iter().enumerate().for_each(|(i, n)| shared.store_norm(i, *n));
        let mut e = ct_core::Engine::new(def, shared);
        e.prepare(48_000.0);
        let (mut l, mut r) = (vec![0.0; 4800], vec![0.0; 4800]);
        let hit = [ct_core::Timed { at: 0, note: ct_core::Note::On { key: 36, vel: 1.0, ch: 0 } }];
        e.process(&mut l, &mut r, None, &hit, Default::default(), &mut Vec::with_capacity(64));
        assert!(l.iter().fold(0.0f32, |a, x| a.max(x.abs())) > 0.1);
    }
}
