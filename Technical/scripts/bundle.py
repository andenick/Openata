#!/usr/bin/env python3
"""Build the suite and package it as CLAP, VST3 and (on macOS) Audio Units.

usage: bundle.py [--out DIR] [--target TRIPLE ...] [--only slug] [--au | --programs] [--no-agent]

One library holds every plugin: `CommonTone.clap` and `CommonTone.vst3`. Next to them goes
`common-tone`, the program that connects AI agents. `--no-agent` leaves out the program and
everything about agents in the plugins. Audio Units allow four
plugins per library, so `--au` builds one component per plugin instead. `--programs` builds the
programs with a window, Common Tone Camera and Common Tone Loader. Two `--target`s on macOS
are joined into a universal binary.

Technical/packaging/build.py turns the results into installers. To sign on macOS, set
CODESIGN_IDENTITY to the name of a "Developer ID Application" certificate.
"""
import argparse
import hashlib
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
EXE = ".exe" if OS == "Windows" else ""
PROGRAM = f"common-tone{EXE}"
# Programs with a window: crate, file, and name of the app on macOS.
WINDOWED = [("ct-camera", "common-tone-camera", "Common Tone Camera"), ("ct-loader", "common-tone-loader", "Common Tone Loader")]


def run(*cmd, **env):
    # Microsoft's C library goes into our files. Otherwise a computer that never had another program
    # install it could not load the plugins.
    runtime = {"CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS": "-C target-feature=+crt-static"} if OS == "Windows" else {}
    subprocess.run([str(c) for c in cmd], cwd=ROOT, check=True, env={**runtime, **os.environ, **env})


def mended_wrapper():
    """The C++ part of clap-wrapper with our repairs, in a folder of its own. See Technical/patches."""
    if own := os.environ.get("CLAP_WRAPPER_CPP_DIR"):
        return own
    patch = next((ROOT / "Technical/patches").glob("clap-wrapper-*.patch"))
    version = patch.stem.removeprefix("clap-wrapper-")
    run("cargo", "fetch", "--locked")
    packages = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT))["packages"]
    crate = next((p for p in packages if p["name"] == "clap-wrapper"), None)
    assert crate and crate["version"] == version, f"The patch is for clap-wrapper {version}. Look at Technical/patches/README.md."
    text = patch.read_bytes()
    stamp = hashlib.sha256(text + version.encode()).hexdigest()
    place = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve() / "clap-wrapper-mended"
    if not (place / "stamp").exists() or (place / "stamp").read_text() != stamp:
        fresh(place)
        shutil.copytree(Path(crate["manifest_path"]).parent / "external/clap-wrapper", place)
        # Git must not see the repository around this folder: then it would skip these files without a word.
        away = {**os.environ, "GIT_CEILING_DIRECTORIES": str(place.parent)}
        subprocess.run(["git", "apply", "-p1", "--whitespace=nowarn", "-"], cwd=place, input=text, check=True, env=away)
        back = subprocess.run(["git", "apply", "-p1", "--check", "-R", "-"], cwd=place, input=text, env=away)
        assert back.returncode == 0, "The repairs of clap-wrapper did not arrive."
        (place / "stamp").write_text(stamp)
    return str(place)


def build(targets, *flags, only="", package="ct-suite"):
    """Compile, and return a function that gives the path of a finished file by its name."""
    flags = ["-p", package, *flags]
    wrapper = {"CLAP_WRAPPER_CPP_DIR": mended_wrapper()} if package == "ct-suite" else {}
    for t in targets or [None]:
        run("cargo", "build", "--release", *flags, *(["--target", t] if t else []), CT_ONLY=only, **wrapper)

    def finished(file):
        base = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
        built = [base / (t or "") / "release" / file for t in targets or [None]]
        if len(built) == 1:
            return built[0]
        joined = built[0].parent / f"universal_{file}"
        run("lipo", "-create", "-output", joined, *built)
        return joined

    return finished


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
    sign(path)


def sign(path, *entitlements):
    """Without a certificate this is an ad-hoc seal: it shows damage, not who made the file.
    With one, the hardened runtime and a time stamp are added, because notarising asks for both."""
    who = os.environ.get("CODESIGN_IDENTITY") or "-"
    run("codesign", "--force", "--sign", who, *(["--options", "runtime", "--timestamp", *entitlements] if who != "-" else []), path)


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


def programs(targets, out):
    for package, file, name in WINDOWED:
        crate = ROOT / "Technical/crates" / package
        if not (crate / "Cargo.toml").exists():
            print(f"{name} is not in this version.")
            continue
        exe = build(targets, package=package)(file + EXE)
        if OS != "Darwin":
            shutil.copy2(exe, fresh(out / exe.name))
            continue
        # macOS shows a program's name when it asks for the camera, and only knows it from an app.
        app = fresh(out / f"{name}.app") / "Contents"
        (app / "MacOS").mkdir(parents=True)
        shutil.copy2(exe, app / "MacOS" / file)
        own = crate / "assets/Info.plist"
        info = plistlib.loads(own.read_bytes()) if own.exists() else {}
        base = plistlib.loads(plist(file, f"org.common-tone.{file.removeprefix('common-tone-')}"))
        info = {**base, "CFBundleName": name, "CFBundlePackageType": "APPL", **info, "CFBundleShortVersionString": version(), "CFBundleVersion": version()}
        (app / "Info.plist").write_bytes(plistlib.dumps(info))
        # The hardened runtime of a signed app refuses the camera unless the app declares it.
        needs = ROOT / "Technical/packaging/macos" / f"{file}.entitlements"
        sign(app.parent, *(["--entitlements", needs] if needs.exists() else []))


def audio_units(targets, out, only, flags):
    listing = json.loads(subprocess.check_output(["cargo", "run", "-q", "--release", "-p", "ct-suite", "--example", "list"], cwd=ROOT))
    for p in listing:
        if only and p["slug"] != only:
            continue
        lib = build(targets, *flags, only=p["slug"])(LIB)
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
    a.add_argument("--programs", action="store_true")
    o = a.parse_args()
    o.out.mkdir(parents=True, exist_ok=True)
    flags = ["--no-default-features"] if o.no_agent else []
    if o.programs:
        programs(o.target, o.out)
    elif o.au:
        assert OS == "Darwin", "Audio Units can only be built on macOS"
        audio_units(o.target, o.out, o.only, flags)
    else:
        program = not (o.no_agent or o.only)
        # In one go, because on their own the two would compile every plugin twice.
        finished = build(o.target, *flags, *(["-p", "ct-agent"] if program else []), only=o.only)
        suite(finished(LIB), o.out)
        fresh(o.out / PROGRAM)
        if program:
            shutil.copy2(finished(PROGRAM), o.out / PROGRAM)
            if OS == "Darwin":
                sign(o.out / PROGRAM)
    print("\n".join(sorted(str(p) for p in o.out.iterdir())))


if __name__ == "__main__":
    main()
