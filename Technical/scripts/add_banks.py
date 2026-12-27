#!/usr/bin/env python3
"""Give every plugin its presets.json and make its definition read it. Safe to run again."""
import pathlib, re
root = pathlib.Path(__file__).resolve().parents[1] / "plugins"
for lib in sorted(root.glob("*/src/lib.rs")):
    text = lib.read_text()
    if "PluginDef {" not in text:
        continue
    bank = lib.parents[1] / "presets.json"
    if not bank.exists():
        bank.write_text('{"presets": []}\n')
    if "bank: include_str!" not in text:
        new, n = re.subn(r"^(\s*)meters:", r'\1bank: include_str!("../presets.json"),\n\1meters:', text, count=1, flags=re.M)
        if n != 1:
            raise SystemExit(f"{lib}: no 'meters:' line to put the bank before")
        lib.write_text(new)
        print("added", lib.parents[1].name)
