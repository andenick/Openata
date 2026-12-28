"""Build the optional device without modifying either standard roster."""
import json
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from builder import load
from builder.container import unpack
from check import validate

out = HERE.parents[3] / "Outputs/Openata Extras/Effect Pads"
d = load(HERE.name, HERE.parent)
doc, data = d.build()
assert data == d.build()[1]
bad, warn = validate(data, d.type, d.name)
if bad:
    raise ValueError(bad)
for w in warn:
    print(w)
editable = out / "Editable"
editable.mkdir(parents=True, exist_ok=True)
(out / (d.name + ".amxd")).write_bytes(data)
(editable / (d.name + ".maxpat")).write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
for f in unpack(data)["files"][1:]:
    (editable / f["name"]).write_bytes(f["data"])
shutil.copy2(HERE / "README.md", out / "README.md")
if "--test" in sys.argv:
    subprocess.run(["node", "--test", "--test-isolation=none", HERE / "effect_pads.test.mjs"], check=True)
