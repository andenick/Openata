#!/usr/bin/env python3
"""Run Apple's auval on every built Audio Unit. usage: auval.py list.json components_dir"""
import json
import subprocess
import sys
from pathlib import Path

plugins = json.loads(Path(sys.argv[1]).read_text())
built = {p.stem for p in Path(sys.argv[2]).glob("*.component")}
failed = []
for p in plugins:
    if f"CommonTone_{p['name']}" not in built:
        continue
    r = subprocess.run(["auval", "-v", p["au_type"], p["au_subtype"], p["au_vendor"]], capture_output=True, text=True)
    ok = "AU VALIDATION SUCCEEDED" in r.stdout
    print(f"{p['name']:<14} {'passed' if ok else 'FAILED'}", flush=True)
    if not ok:
        failed.append(p["name"])
        print(r.stdout[-3000:], r.stderr[-1000:])
sys.exit(f"{len(failed)} failed: {', '.join(failed)}" if failed else 0)
