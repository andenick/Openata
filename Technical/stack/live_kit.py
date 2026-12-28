"""Assemble a Windows x64 Live test kit from verified releases and offline references."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile
from zipfile import ZipFile, ZIP_DEFLATED

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "Technical/scripts"))
import openata


def build(args):
    entries = {}

    def add(name, path):
        if name in entries or path.is_symlink() or not path.is_file():
            raise ValueError(f"Invalid kit entry {name}")
        entries[name] = path.read_bytes()

    def folder(base, dest, patterns):
        for pattern in patterns:
            for f in sorted(base.glob(pattern)):
                if f.is_file():
                    add(dest + "/" + f.relative_to(base).as_posix(), f)

    for source, product in [(args.suite, "Openata"), (args.stack, "Openata FX Stack")]:
        files = openata.check_destination(source)
        if not files or not (source / (product + ".vst3") / "Contents/x86_64-win" / (product + ".vst3")).is_file():
            raise ValueError(f"Expected packaged Windows x64 {product}")
        folder(source, "Windows/" + product, ["**/*"])

    add("START HERE.md", HERE / "START_HERE.md")
    add("verify_kit.py", HERE / "verify_kit.py")
    add("Fallback/Openata FX Stack.amxd", args.fallback / "Openata FX Stack.amxd")
    for name in ["Openata FX Stack", "Openata Extras/FX Stack", "Openata Extras/Effect Pads"]:
        folder(ROOT / "Outputs" / name, "Outputs/" + name, ["**/*" + ext for ext in
               (".adg", ".amxd", ".json", ".png", ".svg", ".md", ".maxpat", ".js")])
    folder(HERE, "Technical/stack", ["README.md", "BOUNCE.md", "PROCESSOR_STRESS.md", "editor.png", "catalogue.json"])
    robot = ROOT / "Technical/checks/live_robot"
    folder(robot, "Technical/checks/live_robot", ["*.py", "*.ps1", "*.json", "README.md", "OpenataTestRobot/*.py"])
    for name in ["Technical/docs/LIVE_DAY.md", "Technical/tools/openata_racks/README.md"]:
        add(name, ROOT / name)
    for name in ["BOUNCE.md", "bounce_check.py"]:
        add("Bounce/" + name, HERE / name)
    with tempfile.TemporaryDirectory() as temp:
        dest = Path(temp) / "waves"
        subprocess.run([sys.executable, "-B", HERE / "bounce_check.py", "make", args.reference, dest], check=True)
        folder(dest, "Bounce", ["*.wav"])

    if sum(n.endswith(".adg") for n in entries) != 7 or sum(n.endswith(".amxd") for n in entries) != 4:
        raise ValueError("Expected seven Audio Effect Racks and four Max devices including fallback")
    entries["SHA256SUMS"] = "".join(f"{hashlib.sha256(blob).hexdigest()}  {path}\n"
                                for path, blob in sorted(entries.items())).encode()
    entries["Session.csv"] = ("Test,OS,Live,Max,Interface,Driver,Hz,Buffer,Push,Firmware,Result,Position,Notes\n" +
        "".join(test + "," * 12 + "\n" for test in ["Standard Max", "VST3", "Reorder", "Recall", "Clock",
        "Banks", "Pressure", "Display", "Standalone", "Blank bounce", "Two clocks bounce", "Load"])).encode()
    with ZipFile(args.out, "x", ZIP_DEFLATED, compresslevel=6) as z:
        for name, blob in sorted(entries.items()):
            z.writestr("Openata Live Test Kit/" + name, blob)
    with ZipFile(args.out) as z, tempfile.TemporaryDirectory() as temp:
        if z.testzip():
            raise ValueError("Damaged kit")
        z.extractall(temp)
        subprocess.run([sys.executable, "-B", Path(temp) / "Openata Live Test Kit/verify_kit.py"], check=True)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    for option in ("suite", "stack", "reference", "fallback", "out"):
        cli.add_argument("--" + option, type=Path, required=True)
    build(cli.parse_args())
