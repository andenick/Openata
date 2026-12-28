#!/usr/bin/env python3
"""Build the suite and package it as CLAP, VST3 and (on macOS) Audio Units.

usage: bundle.py [--out DIR] [--target TRIPLE ...] [--only slug] [--au] [--no-agent]

One library holds every plugin: `CommonTone.clap` and `CommonTone.vst3`. Next to them goes
`common-tone`, the program that connects AI agents. `--no-agent` leaves out the program and
everything about agents in the plugins. Audio Units allow four
plugins per library, so `--au` builds one component per plugin instead. Two `--target`s on macOS
are joined into a universal binary.
"""
import argparse
import json
import os
import platform
import plistlib
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NAME = "Common Tone"
FILE = "CommonTone"
OS = platform.system()
LIB = {"Linux": "libcommon_tone.so", "Darwin": "libcommon_tone.dylib", "Windows": "common_tone.dll"}[OS]
PROGRAM = "common-tone.exe" if OS == "Windows" else "common-tone"


def run(*cmd, **env):
    subprocess.run([str(c) for c in cmd], cwd=ROOT, check=True, env={**os.environ, **env})


def build(targets, only="", package="ct-suite", file=LIB, flags=()):
    """Compile and return the path of one finished library or program."""
    built = []
    for t in targets or [None]:
        run("cargo", "build", "--release", "-p", package, *flags, *(["--target", t] if t else []), CT_ONLY=only)
        base = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
        built.append(base / (t or "") / "release" / file)
    if len(built) == 1:
        return built[0]
    joined = built[0].parent / f"universal_{file}"
    run("lipo", "-create", "-output", joined, *built)
    return joined


def version():
    meta = json.loads(subprocess.check_output(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=ROOT))
    return next(p["version"] for p in meta["packages"] if p["name"] == "ct-suite")


def plist(name, ident, extra=None):
    return plistlib.dumps(
        {
            "CFBundleDevelopmentRegion": "English",
            "CFBundleExecutable": name,
            "CFBundleIdentifier": ident,
            "CFBundleInfoDictionaryVersion": "6.0",
            "CFBundleName": name,
            "CFBundlePackageType": "BNDL",
            "CFBundleShortVersionString": version(),
            "CFBundleSignature": "????",
            "CFBundleVersion": version(),
            "LSMinimumSystemVersion": "11.0",
            "NSHighResolutionCapable": True,
            **(extra or {}),
        }
    )


def fresh(path):
    if path.is_dir():
        shutil.rmtree(path)
    elif path.exists():
        path.unlink()
    return path


def mac_bundle(path, lib, ident, extra=None):
    name = path.stem
    macos = fresh(path) / "Contents" / "MacOS"
    macos.mkdir(parents=True)
    shutil.copy2(lib, macos / name)
    (path / "Contents" / "Info.plist").write_bytes(plist(name, ident, extra))
    (path / "Contents" / "PkgInfo").write_text("BNDL????")
    # Ad-hoc signature: enough for the machine that built it and for right-click > Open elsewhere.
    run("codesign", "--force", "--deep", "--sign", os.environ.get("CODESIGN_IDENTITY", "-"), path)


def suite(lib, out):
    if OS == "Darwin":
        mac_bundle(out / f"{FILE}.clap", lib, "org.common-tone.suite.clap")
        mac_bundle(out / f"{FILE}.vst3", lib, "org.common-tone.suite.vst3")
        return
    shutil.copy2(lib, fresh(out / f"{FILE}.clap"))
    arch = platform.machine().lower()
    folder, ext = (f"{arch}-linux", "so") if OS == "Linux" else ("x86_64-win" if arch in ("amd64", "x86_64") else "arm64-win", "vst3")
    inner = fresh(out / f"{FILE}.vst3") / "Contents" / folder
    inner.mkdir(parents=True)
    shutil.copy2(lib, inner / f"{FILE}.{ext}")


def audio_units(targets, out, only, flags):
    listing = json.loads(subprocess.check_output(["cargo", "run", "-q", "--release", "-p", "ct-suite", "--example", "list"], cwd=ROOT))
    for p in listing:
        if only and p["slug"] != only:
            continue
        lib = build(targets, p["slug"], flags=flags)
        major, minor, patch = (int(x) for x in version().split("."))
        component = {
            "type": p["au_type"],
            "subtype": p["au_subtype"],
            "manufacturer": p["au_vendor"],
            "name": f"{NAME}: {p['name']}",
            "description": p["tagline"],
            "version": (major << 16) | (minor << 8) | patch,
            "factoryFunction": "GetPluginFactoryAUV2",
            "sandboxSafe": False,
            "resourceUsage": {"temporary-exception.files.all.read-write": True},
        }
        mac_bundle(out / f"{FILE}_{p['name']}.component", lib, f"{p['id']}.component", {"AudioComponents": [component]})


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--out", type=Path, default=ROOT / "Outputs" / "plugins")
    a.add_argument("--target", action="append", default=[])
    a.add_argument("--only", default="")
    a.add_argument("--au", action="store_true")
    a.add_argument("--no-agent", action="store_true")
    o = a.parse_args()
    o.out.mkdir(parents=True, exist_ok=True)
    flags = ["--no-default-features"] if o.no_agent else []
    if o.au:
        assert OS == "Darwin", "Audio Units can only be built on macOS"
        audio_units(o.target, o.out, o.only, flags)
    else:
        suite(build(o.target, o.only, flags=flags), o.out)
        if not o.no_agent and not o.only:
            shutil.copy2(build(o.target, package="ct-agent", file=PROGRAM), fresh(o.out / PROGRAM))
            if OS == "Darwin":
                run("codesign", "--force", "--sign", os.environ.get("CODESIGN_IDENTITY", "-"), o.out / PROGRAM)
    print("\n".join(sorted(str(p) for p in o.out.iterdir())))


main()
