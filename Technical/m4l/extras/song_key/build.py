"""Build only the standalone Song Key MIDI effect and its editable patch."""
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from builder import load
from builder.container import unpack
from check import validate

OUT = HERE.parents[3] / "Outputs/Openata Extras/Song Key"


def build():
    device = load(HERE.name, HERE.parent)
    doc, raw = device.build()
    bad, warnings = validate(raw, device.type, device.name)
    if bad or raw != device.build()[1]:
        raise ValueError(bad or "nondeterministic build")
    edit = OUT / "Editable"
    edit.mkdir(parents=True, exist_ok=True)
    for entry in unpack(raw)["files"][1:]:
        (edit / entry["name"]).write_bytes(entry["data"])
    (edit / "Song Key.maxpat").write_text(json.dumps(doc, indent="\t", ensure_ascii=False) + "\n")
    (OUT / (device.name + ".amxd")).write_bytes(raw)
    (OUT / "README.md").write_bytes((HERE / "README.md").read_bytes())
    print(device.name, len(raw), "bytes", *warnings)


if __name__ == "__main__":
    build()
