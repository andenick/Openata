"""Migrate the original kits by source slug and preset name, preserving every stage."""

import argparse
import json
from pathlib import Path
import tempfile
from urllib.parse import quote

from generate import ROOT, PLAN, Device, compile_resolver, encode, inspect, native, require, solo

KITS = ROOT / "Technical/crates/ct-kits/kits.json"
OUT = ROOT / "Outputs/Openata Kits"

# Rewrite instructions that name a retired device or quote old latency measurements.
TIPS = {
    "Set Ride first, by watching its line": "Set Compressor in Leveler mode first. Watch its gain line.",
    "Or your own kick: the chain after Thud stays the same": "For recorded kicks, copy Transient Shaper to your audio track.",
    "Plumb plays only the lows: switch it off after checking": "Meter solos the low end. Bypass it after checking.",
    "Berth delays by about 43 ms: for mixing, not for playing": "Use the Spectral Ducker when mixing. Its processing adds latency.",
    "A copy of the lead; set Chorale's key": "Copy the lead and set Harmony to the key of the song.",
    "Plumb last: aim at -14 LUFS, or stop sooner": "Keep Meter last and aim for −14 LUFS or quieter.",
    "Set Sympathy's Root to your song": "Set Root in Resonator to the key of the song.",
}


def line(text):
    return text.replace(";", ".").replace(": ", " — ").replace("|", "\\|")


def track_kind(part):
    return {"master": "Main", "return": "Return", "audio": "Audio"}.get(part, "MIDI")


def origin_index(catalogue):
    index = {}
    for slug, tool in catalogue.items():
        for preset in tool["presets"]:
            if preset.get("origin"):
                key = tuple(preset["origin"])
                require(key not in index, f"ambiguous origin {key}")
                require(preset["state"]["plugin"] == slug, key)
                index[key] = (slug, preset)
    return index


def migrate(kit, ordinal, tools, doc, index, catalogue):
    folder = Path(f"{ordinal:02} {kit['name']}")
    summary = {k: kit[k] for k in ("name", "group", "bpm", "tags")}
    summary.update(format=1, description=line(kit["desc"]), tracks=[])
    md = [f"# {kit['name']}", "", f"**{kit['bpm']:g} BPM** · {kit['group']}", "",
          line(kit["desc"]) + ".", "",
          "Load the numbered Racks in order on the indicated tracks. Use the existing Main track. "
          "The starting levels are inside the Racks. Leave the track faders at 0 dB to begin.", "",
          "| Rack | Track type | Devices and presets in order | Rack level |",
          "|---|---|---|---:|"]
    directions, files, states = [], {}, []
    sidechains = []
    for i, track in enumerate(kit["tracks"], 1):
        name, part = track["track"], track["part"]
        kind = track_kind(part)
        path = folder / f"{i:02} {name} ({kind}).adg"
        tip = line(TIPS.get(track["play"], track["play"]))
        mapped = dict(name=name, part=part, track_type=kind, rack=path.name, level_db=track["level"],
                      play=tip, chain=[])
        if tip:
            directions.append(f"- **{name}** — {tip.rstrip('.')}.")
        labels = []
        for order, source in enumerate(track["chain"]):
            key = tuple(source.split(": ", 1))
            slug, preset = index[key]
            tool = tools[slug]
            plays = tool["kind"] == "instrument"
            require(plays == (order == 0 and kind == "MIDI"), f"{path} misplaced {slug}")
            mode = None
            if tool["shape"] == "modes":
                mode = tool["modes"][int(preset["state"]["params"]["mode"])]
                require(mode["from"] == key[0], f"{path} wrong mode for {key}")
            entry = dict(tool=slug, host_name=tool["host_name"], id=tool["id"],
                         preset=preset["name"], origin=key, state=preset["state"])
            title = tool["name"]
            if mode:
                entry["mode"] = mode["mode"]
                title += f" ({mode['name']})"
            if key[0] in track.get("sidechain", {}):
                sender = track["sidechain"][key[0]]
                require(sender in {t["track"] for t in kit["tracks"]}, sender)
                entry["sidechain_from"] = sender
                sidechains.append(f"- On **{name}**, open **{title}** in position {order + 1}. "
                                  f"Select **{sender}** as its external sidechain input.")
            mapped["chain"].append(entry)
            labels.append(f"**{title}** · {preset['name']}")
            if order == 0:
                # Prefer the native mode's own labels when an equivalent named Rack exists.
                exemplar = next((r for r in doc["racks"] if mode and r["tool"] == slug
                                 and r.get("mode") == mode["mode"]), None)
                request = dict(exemplar, start_from=key[1]) if exemplar else {}
                rack = solo(tool, request, {"presets": [preset]}, folder)
                rack.path, rack.level_db = path, track["level"]
                rack.note = f"{kit['name']} · {kit['bpm']:g} BPM · {kind} · {tip}".rstrip(" ·")
            else:
                rack.devices.append(Device(slug, preset["state"], []))
        data = encode(rack, catalogue)
        states.extend(inspect(data, rack, catalogue))
        files[path] = data
        summary["tracks"].append(mapped)
        md.append(f"| [{i:02} {name}]({quote(path.name)}) | {kind} | {' → '.join(labels)} | {track['level']:g} dB |")
    if sidechains:
        md.extend(["", "## Connect the sidechain in Live", "", *sidechains])
    if directions:
        md.extend(["", "## Playing and routing", "", *directions])
    md.extend(["", "Set sends and sidechains in Live. The levels carry over from the original kit "
               "and still need a listening check with the new devices.", "",
               "[All settings and source presets](kit.json) · [All kits](../README.md)", ""])
    files[folder / "README.md"] = "\n".join(md).encode()
    files[folder / "kit.json"] = (json.dumps(summary, ensure_ascii=False, indent=2) + "\n").encode()
    return folder, files, states


def build(manifest, resolver, output, check):
    doc = json.loads(PLAN.read_text())
    tools = {t["tool"]: t for t in doc["tools"]}
    catalogue = {t["tool"]: t for t in manifest["tools"]}
    index = origin_index(catalogue)
    kits = json.loads(KITS.read_text())["kits"]
    intro = ["# Openata Kits", "",
             "Install Openata VST3, open a kit folder and follow its README. Each numbered Rack holds "
             "one track's full device chain, including presets, movement and the original starting level. "
             "The macros control the first device. Instrument Racks have MPE enabled.", "",
             "Create or select the tracks in Live and connect sends and sidechains by hand. "
             "The device states have automated recall checks. Live and Push checks are still pending.", ""]
    files, states, group = {}, [], None
    for ordinal, kit in enumerate(kits, 1):
        folder, content, sounds = migrate(kit, ordinal, tools, doc, index, catalogue)
        states.extend(sounds)
        files.update(content)
        if group != kit["group"]:
            group = kit["group"]
            intro.extend([f"## {group}", "", "| Kit | BPM | Tracks | Sound |", "|---|---:|---:|---|"])
        intro.append(f"| [{kit['name']}]({quote(str(folder))}/README.md) | {kit['bpm']:g} | "
                     f"{len(kit['tracks'])} | {line(kit['desc'])} |")
        if ordinal == len(kits) or kits[ordinal]["group"] != group:
            intro.append("")
    files[Path("README.md")] = "\n".join(intro).encode()
    count = sum(f.suffix == ".adg" for f in files)
    require((len(kits), count, len(states)) == (28, 111, 217), "incomplete kit library")
    native(resolver, validate=states)
    for path, data in files.items():
        target = output / path
        if check:
            require(target.read_bytes() == data, f"out of date {path}")
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
    for pattern in ("*.adg", "kit.json"):
        require(set(output.rglob(pattern)) == {output / p for p in files if p.match(pattern)}, pattern)
    print(f"{len(kits)} kits, {count} track Racks, {len(states)} verified Openata states")


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("manifest", type=Path)
    args.add_argument("--resolver", type=Path)
    args.add_argument("--output", type=Path, default=OUT)
    args.add_argument("--check", action="store_true")
    opts = args.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        resolver = opts.resolver or Path(temp) / "resolve"
        if not opts.resolver:
            compile_resolver(resolver)
        build(json.loads(opts.manifest.read_text()), resolver.resolve(), opts.output, opts.check)
