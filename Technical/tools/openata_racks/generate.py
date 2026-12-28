"""Build and round-trip the Openata Ableton Live 12 Rack library."""

import argparse
from copy import deepcopy
from dataclasses import dataclass
import gzip
from io import BytesIO
import json
import math
from pathlib import Path
import struct
import subprocess
import tempfile
import textwrap
import uuid
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PLAN = ROOT / "Technical/docs/tools.json"
OUT = ROOT / "Outputs/Openata Racks"
FRAMES = ROOT / "Outputs/live_library/Test in Live"
MACROS = ["Push", "Tone", "Dirt", "Motion", "Space", "Length", "Weight", "Mix"]
RANGE = "MidiControllerRange/MidiControllerRange/"
DEVICES = "GroupDevicePreset/BranchPresets/*/DevicePresets"
GROUP = "GroupDevicePreset/Device/*"


def require(test, detail):
    if not test:
        raise ValueError(detail)


def compile_resolver(path):
    # Ask Cargo for the actual library locations. This works with both Cargo's
    # flat and its per-package output layouts, without adding a workspace member.
    process = subprocess.run(
        ["cargo", "build", "--locked", "--offline", "-p", "openata", "--lib",
         "--message-format=json-render-diagnostics"],
        cwd=ROOT, stdout=subprocess.PIPE, text=True, check=True,
    )
    flags, folders = [], set()
    for line in process.stdout.splitlines():
        artifact = json.loads(line)
        if artifact["reason"] != "compiler-artifact":
            continue
        name = artifact["target"]["name"]
        for file in artifact["filenames"]:
            if file.endswith((".rlib", ".so", ".dylib", ".dll")):
                folders.add(Path(file).parent)
            if file.endswith(".rlib") and name in ("openata", "ct_core"):
                flags.extend(["--extern", f"{name}={file}"])
    for folder in sorted(folders):
        flags.extend(["-L", f"dependency={folder}"])
    subprocess.run(["rustc", "--edition=2024", HERE / "resolve.rs", *flags, "-o", path],
                   cwd=ROOT, check=True)


def native(resolver, stages=(), validate=()):
    request = json.dumps(dict(stages=stages, validate=validate))
    return json.loads(subprocess.run([resolver], input=request, stdout=subprocess.PIPE,
                                     text=True, check=True).stdout)


@dataclass
class Device:
    slug: str
    state: dict
    mappings: list  # tuples of parameter index, macro index, normalised minimum and maximum


@dataclass
class Rack:
    path: Path
    note: str
    controls: list  # (name, normalised initial position), None for an unused slot
    devices: list
    level_db: float = 0.0
    instrument: bool = False


def mode_index(tool, name):
    return next(i for i, mode in enumerate(tool["modes"]) if mode["mode"] == name)


def preset(tool, entry, bank):
    if "start_from" in entry:
        title = entry["start_from"]
        sounds = [p for p in bank if p["name"] == title or
                  (p["origin"] and p["origin"][1] == title)]
        require(len(sounds) == 1, f"{tool['tool']} needs one preset named {title}")
        sound = sounds[0]
    elif "mode" in entry:
        # Sample Slicer is the one named mode without an older preset to inherit.
        title = tool["modes"][mode_index(tool, entry["mode"])]["name"]
        sound = next(p for p in bank if p["name"] == title)
    else:
        sound = bank[0]
    if "mode" in entry:
        require(sound["state"]["params"]["mode"] == mode_index(tool, entry["mode"]),
                f"{entry['name']} opens the wrong mode")
    return sound


def solo(tool, entry, catalogue, folder):
    name = entry.get("name", tool["name"])
    slug = tool["tool"]
    sound = preset(tool, entry, catalogue["presets"])
    mode = entry.get("mode")
    slots = tool["slots"]
    if "macros" in entry:
        # A named Rack lists engine IDs. Several modes use different engine
        # controls in the same host slot, sometimes with the opposite polarity.
        def index(key):
            return next(i for i, slot in enumerate(slots)
                        if (slot.get("to", {}).get(mode) if mode else slot["id"]) == key)
        page = [(title, index(key)) for title, key in entry["macros"].items()]
    else:
        page = [(slot["name"], i) for i, slot in enumerate(slots[:8])]
    if tool["kind"] == "instrument":
        # Step Synth fills its third page with pitches. Its four exposed Touch
        # knobs precede that page. Put the sequencer controls in the spare places.
        touch = [12, 13, 14, 15, 8, 9, 10, 11] if slug == "step-synth" else range(16, 24)
        page.extend((slots[i]["name"], i) for i in touch)
    controls, mappings = [], []
    for macro, (title, i) in enumerate(page):
        reverse = mode in slots[i].get("reversed", [])
        start = sound["state"]["positions"][i]
        controls.append((title, 1 - start if reverse else start))
        mappings.append((i, macro, int(reverse), int(not reverse)))
    note = f"{tool['host_name']} · {sound['name']}" if sound["name"] != "Default" else tool["host_name"]
    return Rack(Path(folder, name + ".adg"), note, controls, [Device(slug, sound["state"], mappings)],
                instrument=tool["kind"] == "instrument")


def chains(doc, tools, resolver):
    recipes = json.loads((HERE / "chains.json").read_text())
    stages, racks = [], []
    for entry in doc["chain_racks"]:
        name = entry["name"]
        recipe = recipes[name.removesuffix(" (Openata)")]
        require([k for k, _ in recipe["steps"]] == entry["tools"], f"{name} stage order")
        starts = [x / 100 if x is not None else None for x in recipe["starts"]]
        controls = [None if x is None else (m, x) for m, x in zip(MACROS, starts, strict=True)]
        labels, devices, mix = [], [], []
        for key, settings in recipe["steps"]:
            slug, _, mode = key.partition("/")
            tool = tools[slug]
            index = mode_index(tool, mode) if mode else 0
            label = tool["modes"][index]["name"] if mode else tool["name"]
            labels.append(label)
            converted = {}
            for key, value in settings.items():
                if isinstance(value, list):
                    title, low, high = value
                    converted[key] = [MACROS.index(title), low, high]
                    if title == "Mix":
                        mix.append(label)
                else:
                    converted[key] = value
            stages.append(dict(tool=slug, mode=index, settings=converted, starts=starts))
            devices.append(Device(slug, {}, []))
        note = " → ".join(labels) + ". Mix blends " + " and ".join(mix) + "."
        racks.append(Rack(Path("4 Chains", name + ".adg"), note, controls, devices))
    results = native(resolver, stages=stages)
    devices = [d for rack in racks for d in rack.devices]
    for device, result in zip(devices, results, strict=True):
        device.state, device.mappings = result["state"], result["mappings"]
    return racks


def library(manifest, resolver):
    doc = json.loads(PLAN.read_text())
    tools = {t["tool"]: t for t in doc["tools"]}
    catalogue = {t["tool"]: t for t in manifest["tools"]}
    require(tools.keys() == catalogue.keys(), "native and planned tools differ")
    for slug, tool in tools.items():
        actual = catalogue[slug]
        require(actual["id"] == "org.openata." + slug == tool["id"], slug)
        serial = 1000
        for i, (planned, slot) in enumerate(zip(tool["slots"], actual["slots"], strict=True)):
            require(slot["id"] == planned["id"], f"{slug} slot {i}")
            selector = i == 8 and planned["id"] == "mode"
            require(slot["number"] == (990 if selector else serial), f"{slug} host ID at {i}")
            if not selector:
                serial += 10
    racks = [solo(tools[k], {}, catalogue[k], "1 Start here") for k in doc["start_here"]]
    racks.extend(solo(t, {}, catalogue[k], "2 Instruments") for k, t in tools.items()
                 if t["kind"] == "instrument" and k not in doc["start_here"])
    require(len(racks) == 32, "expected 32 plain Racks")
    for entry in doc["racks"]:
        key = entry["tool"]
        racks.append(solo(tools[key], entry, catalogue[key], "3 Sounds"))
    racks.extend(chains(doc, tools, resolver))
    require(len({r.path.stem.casefold() for r in racks}) == len(racks) == 125, "Rack count or duplicate")
    return racks, catalogue


def frame(plays):
    # These are committed single-device outputs of ct-loader/src/frame.rs and
    # rack.rs. Replace all identity, state, mapping and Rack-specific fields.
    filename = "Club kick.adg" if plays else "Kick harmonics.adg"
    root = ET.fromstring(gzip.decompress((FRAMES / filename).read_bytes()))
    require(len(root.findall(".//Vst3Preset")) == 1, filename)
    return root


def uid(catalogue_entry):
    # Same namespace and byte order as ct-loader::rack::vst3_id and clap-wrapper.
    return struct.unpack(">4i", uuid.uuid5(uuid.NAMESPACE_DNS, catalogue_entry["id"]).bytes)


def put(root, path, value):
    if isinstance(value, float):
        value = f"{value:.10f}".rstrip("0").rstrip(".") or "0"
    root.find(path).set("Value", str(value))


def device_xml(proto, item, instrument, catalogue, order):
    vst = deepcopy(proto)
    vst.set("Id", str(order))
    put(vst, "MpeEnabled", int(instrument))
    put(vst, "DeviceType", 1 if instrument else 2)
    put(vst, "Name", "")
    vst.find("PresetRef").clear()
    for i, value in enumerate(uid(catalogue)):
        put(vst, f"Uid/Fields.{i}", value)
    state = json.dumps(item.state, separators=(",", ":"), ensure_ascii=False, allow_nan=False)
    vst.find("ProcessorState").text = "\n" + "\n".join(textwrap.wrap(state.encode().hex().upper(), 80)) + "\n"
    vst.find("ControllerState").clear()
    settings = vst.find("ParameterSettings")
    template = settings.find("PluginParameterSettings")
    settings.clear()
    for visual, (slot, macro, low, high) in enumerate(sorted(item.mappings)):
        mapping = deepcopy(template)
        mapping.set("Id", str(visual))
        put(mapping, "Index", slot)
        put(mapping, "VisualIndex", visual)
        put(mapping, "ParameterId", catalogue["slots"][slot]["number"])
        put(mapping, "MacroControlIndex", macro)
        put(mapping, RANGE + "Min", low)
        put(mapping, RANGE + "Max", high)
        settings.append(mapping)
    return vst


def encode(rack, catalogue):
    instrument = rack.instrument
    root = frame(instrument)
    group = root.find(GROUP)
    put(group, "Annotation", rack.note)
    put(group, "NumVisibleMacroControls", len(rack.controls))
    for i in range(16):
        assignment = rack.controls[i] if i < len(rack.controls) else None
        name, n = assignment or (f"Macro {i + 1}", 0)
        put(group, f"MacroDisplayNames.{i}", name)
        put(group, f"MacroControls.{i}/Manual", n * 127)
        put(group, f"MacroDefaults.{i}", n * 127 if assignment else -1)
    branch = root.find("GroupDevicePreset/BranchPresets/*")
    put(branch, "Name", rack.path.stem)
    put(branch, "MixerPreset/AbletonDevicePreset/Device/AudioBranchMixerDevice/Volume/Manual", 10 ** (rack.level_db / 20))
    devices = root.find(DEVICES)
    proto = devices.find("Vst3Preset")
    devices.clear()
    for index, device in enumerate(rack.devices):
        devices.append(device_xml(proto, device, instrument and index == 0, catalogue[device.slug], index))
    ET.indent(root, space="\t")
    data = ET.tostring(root, encoding="utf-8", xml_declaration=True)
    buf = BytesIO()
    with gzip.GzipFile(fileobj=buf, mode="wb", mtime=0) as packed:
        packed.write(data)
    return buf.getvalue()


def read(node, path):
    return node.find(path).attrib["Value"]


def inspect(data, rack, catalogue):
    root = ET.fromstring(gzip.decompress(data))
    group = root.find(GROUP)
    instrument = rack.instrument
    require(root.tag == "Ableton" and group.tag == ("InstrumentGroupDevice" if instrument
            else "AudioEffectGroupDevice"), rack.path)
    require(read(root, "GroupDevicePreset/BranchPresets/*/Name") == rack.path.stem, rack.path)
    level = read(root, "GroupDevicePreset/BranchPresets/*/MixerPreset/AbletonDevicePreset/Device/AudioBranchMixerDevice/Volume/Manual")
    require(abs(20 * math.log10(float(level)) - rack.level_db) < 1e-6, f"{rack.path} chain level")
    require(int(read(group, "NumVisibleMacroControls")) == len(rack.controls), rack.path)
    require(len(root.findall("GroupDevicePreset/BranchPresets/*")) == 1, rack.path)
    for i, control in enumerate(rack.controls):
        name, start = control or (f"Macro {i + 1}", 0)
        require(read(group, f"MacroDisplayNames.{i}") == name, f"{rack.path} macro {i}")
        for path, v in [(f"MacroControls.{i}/Manual", start * 127),
                        (f"MacroDefaults.{i}", start * 127 if control else -1)]:
            require(abs(float(read(group, path)) - v) < 1e-6, f"{rack.path} {path}")
    states, assigned = [], set()
    pairs = zip(root.find(DEVICES), rack.devices, strict=True)
    for order, (vst, device) in enumerate(pairs):
        entry = catalogue[device.slug]
        require(vst.tag == "Vst3Preset" and int(vst.attrib["Id"]) == order, rack.path)
        require(tuple(int(read(vst, f"Uid/Fields.{k}")) for k in range(4)) == uid(entry), rack.path)
        plays = instrument and order == 0
        require(int(read(vst, "DeviceType")) == (1 if plays else 2), rack.path)
        require(int(read(vst, "MpeEnabled")) == int(plays), rack.path)
        if plays:
            require([int(read(vst, "MpeSettings/" + k)) for k in ("ZoneType", "FirstNoteChannel",
                    "LastNoteChannel")] == [0, 1, 15], rack.path)
        state = json.loads(bytes.fromhex(vst.findtext("ProcessorState")))
        require(state == device.state and state["plugin"] == device.slug, f"{rack.path} wrong state")
        states.append(state)
        seen = set()
        for visual, (mapping, spec) in enumerate(zip(vst.find("ParameterSettings"),
                                                    sorted(device.mappings), strict=True)):
            slot = int(read(mapping, "Index"))
            macro = int(read(mapping, "MacroControlIndex"))
            number = int(read(mapping, "ParameterId"))
            require(slot not in seen and slot == spec[0] and macro == spec[1], rack.path)
            seen.add(slot)
            require(number != 990 and number == entry["slots"][slot]["number"], f"{rack.path} ID {number}")
            require(visual == int(mapping.attrib["Id"]) == int(read(mapping, "VisualIndex")), rack.path)
            low, high = (float(read(mapping, RANGE + k)) for k in ("Min", "Max"))
            require(0 <= low <= 1 and 0 <= high <= 1 and low != high, rack.path)
            require(abs(low - spec[2]) < 1e-7 and abs(high - spec[3]) < 1e-7, rack.path)
            start = float(read(group, f"MacroControls.{macro}/Manual")) / 127
            actual = low + (high - low) * start
            require(math.isclose(actual, state["positions"][slot], abs_tol=1e-6),
                    f"{rack.path} macro {macro + 1} would change {entry['slots'][slot]['name']} on load")
            assigned.add(macro)
    require(assigned == {i for i, m in enumerate(rack.controls) if m}, f"unmapped macro in {rack.path}")
    return states


def build(manifest, resolver, output, check):
    racks, catalogue = library(manifest, resolver)
    files, states = {}, []
    for rack in racks:
        data = encode(rack, catalogue)
        target = output / rack.path
        if check:
            require(data == target.read_bytes(), f"out of date: {target}")
        states.extend(inspect(data, rack, catalogue))
        files[target] = data
    native(resolver, validate=states)
    if not check:
        for path, data in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    require(set(output.rglob("*.adg")) == set(files), "unexpected Rack in output")
    print(f"{len(files)} Racks, {len(states)} native states, "
          f"{sum(len(d.mappings) for r in racks for d in r.devices)} verified mappings")


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("manifest", type=Path)
    args.add_argument("--resolver", type=Path, help="reuse an already compiled resolve.rs")
    args.add_argument("--output", type=Path, default=OUT)
    args.add_argument("--check", action="store_true", help="verify existing files without changing them")
    opts = args.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        resolver = opts.resolver or Path(temp) / "resolve"
        if not opts.resolver:
            compile_resolver(resolver)
        build(json.loads(opts.manifest.read_text()), resolver.resolve(), opts.output, opts.check)
