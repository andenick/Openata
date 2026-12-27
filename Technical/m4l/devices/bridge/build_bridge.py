#!/usr/bin/env python3
"""Builds Bridge, which build.py refuses because of node.script.

  python3 build_bridge.py --out DIR [--test]

Every check of build.py runs on the device. Exactly one of its complaints is accepted: that node.script is unknown. What
that complaint stands for is checked here: ports, attributes, the frozen file and its code. The MCP program is written next
to the device as one file. Nothing outside --out is written.
"""
import argparse
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ME = Path(__file__).resolve().parent
ROOT = ME.parents[1]
sys.path.insert(0, str(ROOT))
from build import FOLDERS, one, picture  # noqa: E402
from builder import container, load  # noqa: E402
from builder.device import DEVICES  # noqa: E402
from check import validate  # noqa: E402

KNOWN = "unknown object 'node.script'"
TABLE = re.compile(r"/\*@tools\*/.*?/\*@\*/", re.S)


def problems(d, doc, data):
    """Everything wrong with the built device, except what is known and checked below."""
    u = container.unpack(data)
    inner = [(f["name"], f["type"], f["data"]) for f in u["files"][1:]]
    # The validator knows only files without a flag, so it gets the same device with the flag taken off.
    bad = [b for b in validate(container.pack(u["kind"], d.name, u["doc"], inner), d.type, d.name)[0] if KNOWN not in b]
    if container.frozen(u["kind"], [(f["name"], f["type"], f["data"], f["flag"], f["mdat"]) for f in u["files"]]) != data:
        bad.append("container does not survive a round trip")
    if d.build()[1] != data:
        bad.append("two builds differ")
    nodes = [b["box"] for b in doc["patcher"]["boxes"] if b["box"].get("text", "").startswith("node.script")]
    flagged = [f for f in u["files"] if f["flag"] == 8]
    if len(nodes) != 1 or len(flagged) != 1 or nodes[0]["text"].split(" ")[1] != flagged[0]["name"]:
        return bad + ["there must be one node.script, and its file must be the one flagged 8"]
    n = nodes[0]
    if (n["numinlets"], n["numoutlets"], len(n["outlettype"])) != (1, 2, 2) or n["saved_object_attributes"]["autostart"]:
        bad.append("node.script needs 1 inlet, 2 outlets and no autostart")
    r = subprocess.run(["node", "--check", "-"], input=flagged[0]["data"], capture_output=True)
    if r.returncode:
        bad.append("server: " + r.stderr.decode()[-300:])
    needs = set(re.findall(r"require\('([^']+)'\)", flagged[0]["data"].decode()))
    if needs - {"max-api", "net", "fs", "path", "os", "crypto"}:
        bad.append(f"server needs {needs}, but only Node's own modules and max-api travel with Max")
    return bad


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--out", type=Path, required=True)
    a.add_argument("--test", action="store_true")
    a = a.parse_args()
    out, d = a.out.resolve(), load("bridge")
    doc, data = d.build()
    bad = problems(d, doc, data)
    entry = one("bridge", out, DEVICES)[0]
    if bad:
        sys.exit("\n".join("PROBLEM " + b for b in bad))
    mcp = (ME / "mcp.js").read_text(encoding="utf-8")
    tools = json.dumps(json.loads((ME / "tools.json").read_text(encoding="utf-8")), separators=(",", ":"))
    mcp, n = TABLE.subn(lambda _: tools, mcp)
    assert n == 1, "mcp.js has lost its place for the tools"
    for path, content in ((out / FOLDERS[d.type] / f"{d.name}.amxd", data), (out / "patchers" / "bridge.maxpat", (json.dumps(doc, indent="\t", ensure_ascii=False) + "\n").encode()),
                          (out / "agent" / "common-tone-live-mcp.js", mcp.encode())):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    index = out / "index.json"
    old = json.loads(index.read_text())["devices"] if index.exists() else []
    entries = sorted([e for e in old if e["slug"] != "bridge"] + [entry], key=lambda e: e["slug"])
    index.write_text(json.dumps(dict(note="Built from Technical/m4l. opened_in_live comes from device.py, where a person sets it after LIVE_TEST_CHECKLIST.md.", devices=entries), indent=1, ensure_ascii=False) + "\n")
    env = dict(os.environ, CT_M4L_OUT=str(out))
    subprocess.run(["node", ROOT / "preview" / "render.mjs", out / "previews", "bridge"], env=env, check=True)
    picture(out / "previews")
    if a.test and subprocess.run(["node", "--test", *sorted(ME.glob("*.test.mjs"))], env=env).returncode:
        sys.exit("PROBLEM tests failed")
    print(f"Bridge built and valid -> {out}")


if __name__ == "__main__":
    main()
