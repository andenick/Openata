#!/usr/bin/env python3
"""Compare our devices with real ones, structure only. Real files are data: parsed, never run.

  python3 -I check/compare.py <folder with .amxd and .maxpat files>
"""
import json
import os
import sys
from collections import Counter, defaultdict
from pathlib import Path
from struct import error as struct_error

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from builder import container  # noqa: E402
from check.validate import ports  # noqa: E402

OUT = HERE.parents[2] / "Outputs" / "max_for_live"


def patchers(p):
    yield p
    for w in p.get("boxes", []):
        if isinstance(w["box"].get("patcher"), dict):
            yield from patchers(w["box"]["patcher"])


def documents(folder, kinds=(".amxd", ".maxpat")):
    for d, _, names in os.walk(folder):
        for n in names:
            f = Path(d) / n
            try:
                if n.endswith(".amxd") and ".amxd" in kinds:
                    u = container.unpack(f.read_bytes())
                    yield f, u["doc"]["patcher"], u
                    for x in u["files"][1:]:
                        if x["name"].endswith(".maxpat"):
                            yield f, json.loads(x["data"].rstrip(b"\0"))["patcher"], None
                elif n.endswith(".maxpat") and ".maxpat" in kinds:
                    yield f, json.loads(f.read_text("utf-8", "replace"))["patcher"], None
            except (ValueError, KeyError, struct_error):
                yield f, None, None




def collect(folder, kinds=(".amxd", ".maxpat")):
    c = dict(keys=defaultdict(Counter), n=Counter(), io=defaultdict(Counter), root=Counter(), value=defaultdict(Counter), files=0, unread=[], frozen=0, rebuilt=0, odd=[])
    for f, p, u in documents(folder, kinds):
        if p is None:
            c["unread"].append(f.name)
            continue
        if u:
            c["files"] += 1
            c["root"].update(list(p))
            if u["files"]:
                c["frozen"] += 1
                same = container.frozen(u["kind"], [(x["name"], x["type"], x["data"], x["flag"], x["mdat"]) for x in u["files"]], u["meta"]) == f.read_bytes()
                c["rebuilt"] += same
                c["odd"] += [] if same else [f.name]
        for q in patchers(p):
            gen = q.get("classnamespace") == "dsp.gen"
            for w in q.get("boxes", []):
                b = w["box"]
                name = str(b.get("text", "")).split(" ")[0] if b["maxclass"] == "newobj" else b["maxclass"]
                name = ("gen:" if gen else "") + name
                c["n"][name] += 1
                c["keys"][name].update(list(b))
                args = [a for a in str(b.get("text", "")).split(" @")[0].split(" ")[1:] if a]
                c["io"][name][(b.get("numinlets"), b.get("numoutlets"), tuple(args) if name in ("t", "pipe", "pack", "unpack", "sel", "route") else ())] += 1
                c["value"][name].update(list(b.get("saved_attribute_attributes", {}).get("valueof", {})))
    return c


def main():
    real, ours = collect(sys.argv[1]), collect(OUT, (".amxd",))
    for extra in sys.argv[2:]:
        more = collect(extra, (".amxd",))
        for k in ("keys", "io", "value"):
            for n, v in more[k].items():
                ours[k][n].update(v)
        ours["n"].update(more["n"])
    print(f"Real .amxd read: {real['files']} ({real['frozen']} frozen, {real['rebuilt']} rebuilt byte for byte by our writer, not: {real['odd']}); unreadable: {real['unread']}. Real boxes: {sum(real['n'].values())}. Our .amxd: {ours['files']}.")
    print("\nPORTS: our objects against real ones with the same name (and arguments, where they set the count)")
    for name in sorted(ours["n"]):
        if name.startswith("gen:") or name in ("gen~", "poly~", "v8.codebox", "v8ui", "js"):
            continue
        want, same, other = {(i, o) for i, o, _ in ours["io"][name]}, 0, Counter()
        for (i, o, args), n in real["io"][name].items():
            w = ports(name, list(args)) if args else next(iter(want))
            if w == (i, o):
                same += n
            else:
                other[(i, o)] += n
        print(f"  {name:20} ours {sorted(want)}  real {same}/{same + sum(other.values())} agree {dict(other.most_common(3)) or ''}")
    print("\nKEYS: in ours but in no real box of that kind / in over 95% of real boxes but not in ours")
    for name in sorted(ours["n"]):
        r, n = real["keys"][name], real["n"][name]
        if not n:
            print(f"  {name}: no real example")
            continue
        extra, missing = sorted(set(ours["keys"][name]) - set(r)), sorted(k for k, v in r.items() if v > 0.95 * n and k not in ours["keys"][name])
        if extra or missing:
            print(f"  {name} ({n} real): only ours {extra}; missing {missing}")
        extra = sorted(set(ours["value"][name]) - set(real["value"][name]))
        if extra:
            print(f"  {name} valueof: only ours {extra}")
    print("\nROOT: only ours", sorted(set(ours["root"]) - set(real["root"])), "; in over 95% of real devices but not ours", sorted(k for k, v in real["root"].items() if v > 0.95 * real["files"] and k not in ours["root"]))


if __name__ == "__main__":
    main()
