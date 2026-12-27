#!/usr/bin/env python3
"""Copy built plugins, Max for Live devices and the agent program to where they are looked for.

usage: install.py [--dry-run] [--live-library DIR]

Plugins go to your personal plugin folders, so no administrator rights are needed (Windows VST3 is
the exception: Live only scans the common folder there). Existing Common Tone files are replaced,
nothing else is touched.
"""
import argparse
import os
import platform
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OS, HOME = platform.system(), Path.home()
if OS == "Darwin":
    P = HOME / "Library/Audio/Plug-Ins"
    CLAP, VST3, AU = P / "CLAP", P / "VST3", P / "Components"
    LIBRARY = HOME / "Music/Ableton/User Library"
elif OS == "Windows":
    CLAP = Path(os.environ["LOCALAPPDATA"]) / "Programs/Common/CLAP"
    VST3, AU = Path(os.environ["COMMONPROGRAMFILES"]) / "VST3", None
    LIBRARY = HOME / "Documents/Ableton/User Library"
else:
    CLAP, VST3, AU = HOME / ".clap", HOME / ".vst3", None
    LIBRARY = None

# Live's own folder names for each kind of Max device.
M4L = {
    "Audio Effects": "Presets/Audio Effects/Max Audio Effect",
    "Instruments": "Presets/Instruments/Max Instrument",
    "MIDI Effects": "Presets/MIDI Effects/Max MIDI Effect",
    "MIDI Generators": "MIDI Tools/Max Generators",
    "MIDI Transformations": "MIDI Tools/Max Transformations",
}


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--dry-run", action="store_true")
    a.add_argument("--live-library", type=Path, default=LIBRARY)
    o = a.parse_args()
    jobs = []
    for f in sorted((ROOT / "Outputs/plugins").glob("CommonTone*")):
        where = {".clap": CLAP, ".vst3": VST3, ".component": AU}.get(f.suffix)
        if where:
            jobs.append((f, where / f.name))
    if o.live_library:
        for kind, folder in M4L.items():
            for f in sorted((ROOT / "Outputs/max_for_live" / kind).glob("*.amxd")):
                jobs.append((f, o.live_library / folder / "Common Tone" / f.name))
    if not jobs:
        raise SystemExit("Nothing to install. Run Technical/scripts/bundle.py first.")
    for src, dst in jobs:
        print(f"{src.name} -> {dst.parent}")
        if o.dry_run:
            continue
        dst.parent.mkdir(parents=True, exist_ok=True)
        if dst.is_dir():
            shutil.rmtree(dst)
        (shutil.copytree if src.is_dir() else shutil.copy2)(src, dst)
    print(f"{len(jobs)} {'would be ' if o.dry_run else ''}installed. Rescan plugins in your DAW.")


main()
