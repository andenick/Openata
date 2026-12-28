"""Create FX Stack Live Racks or exchange a static chain between hosts."""
import argparse
import itertools
import json
import math
from pathlib import Path
import struct

from generate import ROOT, Device, Rack, encode, inspect, uid

OUT = ROOT / "Outputs/Openata FX Stack"
LETTERS = "ABCDEF"
ORDERS = tuple("".join(p) for p in itertools.permutations(LETTERS))
MACROS = ["Wet " + c for c in LETTERS] + ["Stack mix", "Output"]
FORMAT = "openata.fx-stack/1"
CAT = json.loads((ROOT / "Technical/stack/catalogue.json").read_text(encoding="utf-8"))
SLOTS = CAT["slots"]
EFFECTS = CAT["effects"]
TOOLS = {"fx-stack": CAT}


def check(condition, detail):
    if not condition:
        raise ValueError(detail)


def unique(items):
    result = {}
    for k, v in items:
        check(k not in result, "Duplicate field " + k)
        result[k] = v
    return result


def fields(obj, keys):
    check(isinstance(obj, dict) and set(obj) == set(keys), "Expected fields " + ", ".join(keys))


def number(v, lo, hi, key):
    check(type(v) in (float, int) and lo <= v <= hi, f"Invalid {key}, expected {lo} to {hi}")
    return v


def position(slot, value):
    lo, hi, key = slot["min"], slot["max"], slot["id"]
    number(value, lo, hi, key)
    if slot["steps"]:
        check(value == int(value), "Fractional choice " + key)
    return (value - lo) / (hi - lo)


def state(controls):
    fields(controls, [s["id"] for s in SLOTS])
    positions = [position(s, controls[s["id"]]) for s in SLOTS]
    return {"plugin": "fx-stack", "format": 1, "params": controls, "positions": positions}


def portable(native, name):
    # Refuse rather than silently discarding project-specific movement or clock data.
    fields(native, ["plugin", "format", "params", "positions"])
    check(native["plugin"] == "fx-stack" and type(native["format"]) is int
          and native["format"] == 1, "Unsupported native state")
    params = native["params"]
    expected = state(params)["positions"]
    actual = native["positions"]
    check(isinstance(actual, list) and len(actual) == len(expected), "Invalid position count")
    for v, want in zip(actual, expected):
        check(math.isclose(want, number(v, 0, 1, "position"), abs_tol=1e-6), "Inconsistent native position")
    slots = {}
    for c in LETTERS:
        k = c.lower() + "_"
        slots[c] = dict(effect=EFFECTS[int(params[k + "effect"])], on=bool(params[k + "on"]),
                        x=params[k + "x"], y=params[k + "y"], wet=params[k + "mix"])
    return dict(format=FORMAT, name=title(name), order=ORDERS[int(params["order"])],
                slots=slots, mix=params["mix"], output_db=params["output"])


def title(name):
    check(isinstance(name, str) and 0 < len(name) <= 64 and name.strip() == name
          and name.isprintable() and not set(name) & set('/\\:*?"<>|'), "Invalid preset name")
    return name


def decode(doc):
    fields(doc, ["format", "name", "order", "slots", "mix", "output_db"])
    title(doc["name"])
    check(doc["format"] == FORMAT and doc["order"] in ORDERS, "Invalid format or signal order")
    fields(doc["slots"], LETTERS)
    p = dict(mix=doc["mix"], output=doc["output_db"], order=ORDERS.index(doc["order"]))
    for c, row in doc["slots"].items():
        fields(row, ["effect", "on", "x", "y", "wet"])
        check(row["effect"] in EFFECTS and type(row["on"]) is bool, "Invalid " + c + " effect or switch")
        k = c.lower() + "_"
        p[k + "effect"] = EFFECTS.index(row["effect"])
        p[k + "on"] = int(row["on"])
        p[k + "x"], p[k + "y"], p[k + "mix"] = row["x"], row["y"], row["wet"]
    return state({s["id"]: p[s["id"]] for s in SLOTS})


def rack(path, name, native):
    controls = list(zip(MACROS, native["positions"][:8], strict=True))
    plugin = Device("fx-stack", native, [(i, i, 0, 1) for i in range(8)])
    return Rack(path, "Openata FX Stack · " + title(name) + " · requires FX Stack VST3", controls, [plugin])


def adg(path, name, native):
    item = rack(path, name, native)
    data = encode(item, TOOLS)
    inspect(data, item, TOOLS)
    return data


def dump(doc):
    return (json.dumps(doc, allow_nan=False, ensure_ascii=False, indent=2) + "\n").encode()


def factory():
    check(struct.pack(">4i", *uid(CAT)).hex().upper() == "A17137A76D615F7BA59E02A01FE90DC1", "Wrong VST3 ID")
    check(len(SLOTS) == 33 and all(s["number"] == 1000 + i * 10 and s["automatable"] == (i != 8)
                                   for i, s in enumerate(SLOTS)), "Wrong parameter IDs or automation")
    seen = set()
    for entry in CAT["presets"]:
        name, native = entry["name"], entry["state"]
        doc = portable(native, name)
        check(name.casefold() not in seen and decode(doc)["params"] == entry["controls"], "Bad preset " + name)
        seen.add(name.casefold())
        path = Path("Racks", "FX Stack - " + name + ".adg")
        yield path, adg(path, name, native)
        yield Path("Presets", name + ".json"), dump(doc)


def generate(folder, verify):
    files = list(factory())
    # Compare XML via the round-trip inspector plus exact decompressed content.
    # Gzip metadata and the compressor can vary between Python installations.
    import gzip
    for path, data in files:
        dest = folder / path
        if dest.exists():
            actual = dest.read_bytes()
            if path.suffix == ".adg":
                actual, data = gzip.decompress(actual), gzip.decompress(data)
            check(actual == data, f"Different content in {dest}. Back up your edits or use a fresh folder.")
        else:
            check(not verify, f"Missing {dest}")
    for path, data in files:
        dest = folder / path
        if not verify and not dest.exists():
            dest.parent.mkdir(exist_ok=True, parents=True)
            with dest.open("xb") as f:
                f.write(data)


def convert(source, path, kind):
    doc = json.loads(source.read_text(encoding="utf-8"), object_pairs_hook=unique)
    if isinstance(doc, dict) and "plugin" in doc:
        doc = portable(doc, source.stem)
    native = decode(doc)
    name = doc["name"]
    if kind == "rack":
        check(path.suffix.lower() == ".adg", "Use an .adg destination for a Live Rack")
        data = adg(path, name, native)
    else:
        check(path.suffix.lower() == ".json", "Use a .json destination")
        bank = {"format": 1, "presets": [{"name": name, "controls": native["params"]}]}
        data = dump({"native": native, "portable": doc, "max": bank}[kind])
    with path.open("xb") as f:
        f.write(data)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(required=True, dest="command")
    maker = sub.add_parser("factory")
    maker.add_argument("--check", action="store_true")
    maker.add_argument("--out", type=Path, default=OUT)
    transfer = sub.add_parser("convert")
    transfer.add_argument("source", type=Path)
    transfer.add_argument("kind", choices=["rack", "portable", "native", "max"])
    transfer.add_argument("destination", type=Path)
    args = parser.parse_args()
    try:
        if args.command == "factory":
            generate(args.out, args.check)
            print(f"Checked {len(CAT['presets'])} FX Stack Racks and portable presets")
        else:
            convert(args.source, args.destination, args.kind)
    except (ValueError, OSError) as error:
        parser.error(str(error))
