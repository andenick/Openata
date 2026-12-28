"""Optional Live 13 display variant. Ordinary FX Stack never depends on live.push."""
import argparse
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2]))
from builder import container, load
from check.validate import PORTS, validate
from unittest.mock import patch

DEST = HERE.parents[4] / "Outputs/Openata FX Stack/Push Display Lab"
NAME = "Openata FX Stack Display Lab"


def build():
    d = load("fx_stack", HERE.parents[1])
    board = d.patch()
    source = "var INITIAL = " + json.dumps(next(iter(d.bank.values()))) + ";\n" + (HERE / "display.js").read_text()
    ui = board.add("Banks", 1940, 1260, 1, 2, ["", ""], maxclass="live.text", texton="Screen", mode=1,
                   fontname="Arial", fontsize=10., parameter_enable=0, presentation=1,
                   presentation_rect=[1082, 140, 46, 17], varname="display_switch",
                   annotation="Show the FX Stack overview on Push 2 or 3. Turn off to see the normal banks.")
    screen = board.add(None, 2110, 1260, 1, 1, maxclass="v8.codebox", w=320, h=104, code=source,
                       filename="none", varname="display_driver", saved_object_attributes={"parameter_enable": 0})
    push = board.add("live.push @display 0", 2110, 1390, 1, 3, ["bang", "", "int"], varname="push_screen")
    board.chain(ui, board.add("prepend screen", 1940, 1300), screen, push)
    board.line(push, 0, screen)
    # Manual/automated gestures and silent preset or order writes take distinct paths.
    board.line(board.events, 0, screen)
    sync = board.add("prepend param", 2350, 1200)
    board.line(board.logic, 1, sync)
    board.line(sync, 0, screen)
    doc = board.root()
    doc["patcher"]["minimum_live_version"] = "13.0"
    doc["patcher"]["minimum_max_version"] = "9.2"
    raw = container.pack(container.KINDS[d.type], NAME, doc, board.files)
    # Cycling ’74 documents three reports. Keep this provisional port contract
    # local to the lab until checked in Max on the target computer.
    with patch.dict(PORTS, {"live.push": (1, 3)}):
        bad, warnings = validate(raw, d.type, NAME)
    if bad:
        raise ValueError(bad)
    return raw, source


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--out", type=Path, default=DEST)
    args = parser.parse_args()
    raw, _ = build()
    target = args.out / (NAME + ".amxd")
    if args.check:
        if raw != target.read_bytes():
            raise SystemExit("Stale display variant")
    else:
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(raw)
    print(f"Validated {target} ({len(raw):,} bytes)")
