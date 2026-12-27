"""Re-reads a built .amxd and proves everything about it that can be proved without Max. Returns a list of problems."""
import json
import re
import subprocess
from pathlib import Path

from builder import container, theme

HERE = Path(__file__).parent
ROOT_KEYS = "fileversion appversion classnamespace rect openrect openinpresentation boxes lines parameters project latency minimum_live_version".split()
MIDI_PARSE = ["", "", "", "int", "int", "", "int", ""]
# object: (inlets, outlets). None means "depends on the arguments", see ports().
PORTS = {
    "comment": (1, 0), "panel": (1, 0), "live.comment": (1, 0), "live.dial": (1, 2), "live.numbox": (1, 2), "live.menu": (1, 3), "live.tab": (1, 3), "live.text": (1, 2), "message": (2, 1),
    "live.thisdevice": (1, 3), "live.banks": (1, 1), "live.path": (1, 3), "live.observer": (2, 2), "live.miditool.in": (1, 2), "live.miditool.out": (1, 0), "plugin~": (2, 2), "plugout~": (2, 2), "plugphasor~": (1, 1),
    "midiin": (1, 1), "midiout": (1, 0), "midiparse": (1, 8), "midiformat": (7, 2), "prepend": (1, 1), "qlim": (2, 1), "snapshot~": (2, 1), "metro": (2, 1), "transport": (2, 9), "/": (2, 1), ">": (2, 1),
    "expr": (1, 1), "change": (1, 3), "counter": (5, 4), "thispoly~": (1, 3), "in": (0, 1), "out~": (1, 0),
}


def ports(name, args):
    n = len(args)
    return {"t": (1, n), "pipe": (n, n - 1), "pack": (n, 1), "unpack": (1, n), "sel": (2 if n == 1 else 1, n + 1)}.get(name) or PORTS.get(name)


def walk(patcher, where, bad, seen, files):
    ids = {}
    for w in patcher["boxes"]:
        b = w["box"]
        if b["id"] in ids:
            bad.append(f"{where}: id {b['id']} used twice")
        ids[b["id"]] = b
        cls, text = b["maxclass"], b.get("text", "")
        name = text.split(" ")[0] if cls == "newobj" else cls
        args = [a for a in text.split(" @")[0].split(" ")[1:] if a]
        gen = patcher.get("classnamespace") == "dsp.gen"
        want = (0, 1) if gen and name == "in" else (1, 0) if gen and name == "out" else ports(name, args)
        have = (b["numinlets"], b["numoutlets"])
        if name == "gen~":
            inner = [x["box"].get("text", "").split(" ")[0] for x in b["patcher"]["boxes"]]
            want = (max(1, inner.count("in")), inner.count("out"))
            walk(b["patcher"], f"{where}/gen~", bad, seen, files)
        elif name == "codebox":
            seen["gen"].append((where, b["code"], have))
            want = have
        elif name == "v8.codebox":
            seen["js"].append((f"{where}/{b.get('varname')}", b["code"], "v8", have))
            want = have
        elif name in ("v8ui", "jsui", "js"):
            f = args[0] if name == "js" else b["filename"]
            if f not in files:
                bad.append(f"{where}: {f} is not inside the device")
            else:
                seen["js"].append((f, files[f], "v8" if name == "v8ui" else "js", have))
            want = have
        elif name == "poly~":
            if args[0] not in files:
                bad.append(f"{where}: {args[0]} is not inside the device")
            want = (2, 2)
        if want is None:
            bad.append(f"{where}: unknown object '{name}'. Add its ports to check/validate.py after checking them in a real device")
        elif want != have:
            bad.append(f"{where}: {name} has {have} inlets and outlets, expected {want}")
        if b["numoutlets"] != len(b.get("outlettype", [])):
            bad.append(f"{where}: {name} outlettype does not match its outlets")
        if b.get("presentation"):
            seen["ui"].append(b)
        if b.get("parameter_enable"):
            seen["param"].append(b)
    for w in patcher["lines"]:
        for end, limit in (("source", "numoutlets"), ("destination", "numinlets")):
            i, port = w["patchline"][end]
            if i not in ids:
                bad.append(f"{where}: line to missing box {i}")
            elif not 0 <= port < ids[i][limit]:
                bad.append(f"{where}: line {end} {i}:{port} is out of range")
    return ids


def parameters(p, seen, bad):
    longs, shorts = {}, {}
    for b in seen["param"]:
        v = b["saved_attribute_attributes"]["valueof"]
        n = v["parameter_longname"]
        if n in longs:
            bad.append(f"parameter name '{n}' used twice")
        longs[n] = b
        shorts.setdefault(v["parameter_shortname"], []).append(n)
        if re.search(r"\[\d+\]", n):
            bad.append(f"parameter '{n}' has a default name")
        if not b.get("annotation") or not b.get("annotation_name") or not v.get("parameter_info"):
            bad.append(f"parameter '{n}' has no info text")
        lo, hi, first = v.get("parameter_mmin", 0), v.get("parameter_mmax", 127), v["parameter_initial"][0]
        if not lo <= first <= hi:
            bad.append(f"parameter '{n}': default {first} outside {lo} to {hi}")
        if v["parameter_type"] == 2 and len(v["parameter_enum"]) != hi + 1:
            bad.append(f"parameter '{n}': {len(v['parameter_enum'])} items but maximum {hi}")
        if v.get("parameter_invisible") != 2 and p["parameters"].get(b["id"], [None])[0] != n:
            bad.append(f"parameter '{n}' is missing from patcher.parameters")
    banks = p["parameters"]["parameterbanks"]
    if not 1 <= len(banks) <= 8:
        bad.append(f"{len(banks)} Push banks")
    banked = set()
    for k, b in banks.items():
        if len(b["parameters"]) != 8 or len(b["buttons"]) != 8 or str(b["index"]) != k or not b["name"]:
            bad.append(f"bank {k} is malformed")
        for n in b["parameters"] + b["buttons"]:
            if n != "-" and n not in longs:
                bad.append(f"bank {k} names '{n}', which is not a parameter")
            banked.add(n)
    for n, b in longs.items():
        if n not in banked and b["saved_attribute_attributes"]["valueof"].get("parameter_invisible") != 2:
            bad.append(f"parameter '{n}' is in no Push bank")


def presentation(p, seen, bad):
    _, _, w, h = p["openrect"]
    shown = []
    pages = {}
    for b in seen["ui"]:
        x, y, bw, bh = b["presentation_rect"]
        name = b.get("varname") or b.get("text") or b["maxclass"]
        if x < 0 or y < 0 or x + bw > w or y + bh > h:
            bad.append(f"'{name}' leaves the {w} x {h} view")
        if b["maxclass"] == "panel":
            if not b.get("background"):
                bad.append("a panel is not in the background layer")
        else:
            shown.append((name, x, y, bw, bh))
            pages[name] = b.get("hidden", 0)
        if b["maxclass"] == "live.comment":
            # Ableton Sans Medium averages about 0.52 em per character; 0.56 leaves a margin
            if len(b["text"]) * b["fontsize"] * 0.56 > bw + 1:
                bad.append(f"label '{b['text']}' is too long for {bw} px")
            if b["fontsize"] < 10:
                bad.append(f"label '{b['text']}' is smaller than 10 px")
    pager = next((c for n, c, *_ in seen["js"] if "var PAGES" in c), None)
    group = {}
    if pager:
        for i, names in enumerate(json.loads(re.search(r"var PAGES = (.*);", pager)[1])):
            group.update({n: i for n in names})
        for n, i in group.items():
            if n in pages and bool(pages[n]) != (i != 0):
                bad.append(f"'{n}' on page {i} has the wrong starting visibility")
    for i, a in enumerate(shown):
        for b in shown[i + 1:]:
            if group.get(a[0], -1) != group.get(b[0], -1) and -1 not in (group.get(a[0], -1), group.get(b[0], -1)):
                continue
            if a[1] < b[1] + b[3] and b[1] < a[1] + a[3] and a[2] < b[2] + b[4] and b[2] < a[2] + a[4]:
                bad.append(f"'{a[0]}' overlaps '{b[0]}'")


def validate(data, kind, name):
    """Check .amxd bytes. Returns (problems, warnings)."""
    bad, seen = [], dict(ui=[], param=[], js=[], gen=[])
    try:
        u = container.unpack(data)
    except (ValueError, KeyError, UnicodeDecodeError) as e:
        return [f"container: {e}"], []
    if u["kind"] != container.KINDS[kind]:
        bad.append(f"container type {u['kind']} is not {kind}")
    if u["meta"] != (7 if u["files"] else 0):
        bad.append(f"meta is {u['meta']}")
    if not u["main"].endswith(b"\0"):
        bad.append("the patcher does not end with a zero byte")
    if u["files"]:
        at = 16
        for i, f in enumerate(u["files"]):
            if f["offset"] != at or f["flag"] != (0x11 if i == 0 else 0):
                bad.append(f"file entry {f['name']} is wrong")
            at += len(f["data"])
        if u["files"][0]["name"] != name + ".amxd":
            bad.append("the first file is not the device")
    if container.pack(u["kind"], name, u["doc"], [(f["name"], f["type"], f["data"]) for f in u["files"][1:]]) != data:
        bad.append("container does not survive a round trip")
    p, files = u["doc"]["patcher"], {f["name"]: f["data"].decode() for f in u["files"][1:]}
    bad += [f"root key '{k}' missing" for k in ROOT_KEYS if k not in p]
    if bad:
        return bad, []
    if p["project"]["amxdtype"] != int.from_bytes(u["kind"], "big"):
        bad.append("amxdtype does not match the container")
    if not p["openinpresentation"]:
        bad.append("the device would open in patching view")
    if kind.startswith("midi_") and kind != "midi_effect":
        if p["openrect"][2] > 182 or p["openrect"][3] > 176:
            bad.append("a MIDI tool must not be larger than 182 x 176, the largest seen in a real device")
    elif p["openrect"][3] != 169:
        bad.append("device height must be 169")
    walk(p, name, bad, seen, files)
    for f, text in files.items():
        if f.endswith(".maxpat"):
            walk(json.loads(text)["patcher"], f, bad, seen, files)
    parameters(p, seen, bad)
    presentation(p, seen, bad)
    if re.search(rb"/(Users|home)/|[A-Z]:\\\\", data):
        bad.append("an absolute path is inside the device")
    job = dict(js=[dict(name=n, code=c, engine=e, ports=h) for n, c, e, h in seen["js"]], gen=[dict(name=n, code=c, ports=h) for n, c, h in seen["gen"]])
    r = subprocess.run(["node", HERE / "code.mjs"], input=json.dumps(job), capture_output=True, text=True)
    if r.returncode:
        return bad + [f"code check failed to run: {r.stderr[-400:]}"], []
    code = json.loads(r.stdout)
    return bad + code["errors"], code["warnings"]
