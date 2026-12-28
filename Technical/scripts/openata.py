#!/usr/bin/env python3
"""Build and package the Openata CLAP and VST3 plugins for this computer.

    python Technical/scripts/openata.py --test
    python Technical/scripts/openata.py --dev --skip-build --out target/Openata-dev

The default profile is tools (optimized). Use --release for thin LTO. On macOS
--universal builds Intel and Apple Silicon together. On Linux --probe builds
the repository's VST3 test host and exercises each packaged plugin.

Choose a dedicated output directory. Only an empty directory or an intact
package from this script can be replaced. Nothing is installed or published.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import stat
import subprocess
import tempfile

import bundle

ROOT = bundle.ROOT
SYSTEM = platform.system()
LIB = {"Windows": "openata.dll", "Darwin": "libopenata.dylib", "Linux": "libopenata.so"}[SYSTEM]
MANIFEST = "Openata-files.json"
MAC_TARGETS = ("aarch64-apple-darwin", "x86_64-apple-darwin")


def link(path):
    # Directory junctions on Windows must not be traversed or replaced.
    info = path.lstat()
    return stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT


def inventory(root):
    files = {}
    for child in root.iterdir():
        if link(child):
            raise ValueError(f"Link inside package: {child}")
        if child.is_dir():
            files[child.name] = inventory(child)
        elif child.is_file():
            digest = hashlib.sha256()
            with child.open("rb") as f:
                for chunk in iter(lambda: f.read(1024 * 1024), b""):
                    digest.update(chunk)
            files[child.name] = digest.hexdigest()
        else:
            raise ValueError(f"Unexpected file: {child}")
    return files


def check_destination(out):
    if not os.path.lexists(out):
        return None
    if link(out) or not out.is_dir():
        raise ValueError(f"Choose an ordinary output directory instead of {out}.")
    manifest = out / MANIFEST
    if any(out.iterdir()) and not manifest.is_file():
        raise ValueError(f"{out} already contains files. Choose an empty --out directory.")
    files = inventory(out)
    if files:
        files.pop(MANIFEST)
        if json.loads(manifest.read_text(encoding="utf-8")) != {"openata": 1, "files": files}:
            raise ValueError(f"{out} has changed. Keeping your files. Choose another --out directory.")
    return files


def package(lib, stage):
    if not lib.is_file() or not lib.stat().st_size:
        raise ValueError(f"No library at {lib}. Check the selected profile or omit --skip-build.")
    clap, vst = stage / "Openata.clap", stage / "Openata.vst3"
    if SYSTEM == "Darwin":
        # The original suite and Openata inherit the same workspace version.
        bundle.mac_bundle(clap, lib, "org.openata.suite.clap")
        bundle.mac_bundle(vst, lib, "org.openata.suite.vst3")
    else:
        machine = platform.machine().lower()
        if SYSTEM == "Windows":
            folder = "arm64-win" if machine in ("aarch64", "arm64") else "x86_64-win"
            ext = "vst3"
        else:
            folder = f"{machine}-linux"
            ext = "so"
        inner = vst / "Contents" / folder
        inner.mkdir(parents=True)
        shutil.copy2(lib, inner / f"Openata.{ext}")
        shutil.copy2(lib, clap)
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE.md"]:
        shutil.copy2(ROOT / name, stage / name)
    for name in ["install.py", "README.md"]:
        shutil.copy2(ROOT / "Technical/native" / name, stage / name)
    record = {"openata": 1, "files": inventory(stage)}
    (stage / MANIFEST).write_text(json.dumps(record, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def probe_linux(vst, work):
    """Build only the Linux host from packaging/windows/on_linux/host/build.sh."""
    host = subprocess.check_output(["rustc", "-vV"], cwd=ROOT, text=True)
    triple = next(line[6:] for line in host.splitlines() if line.startswith("host: "))
    packages = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--offline", "--locked", "--format-version", "1", "--filter-platform", triple],
        cwd=ROOT))["packages"]
    wrapper = next(p for p in packages if p["name"] == "clap-wrapper")
    external = Path(wrapper["manifest_path"]).parent / "external"
    sdk = external / "vst3sdk"
    clap = work / "clap-check"
    bundle.run("g++", "-std=c++17", "-O2", "-I", external / "clap/include",
               ROOT / "Technical/native/clap_check.cpp", "-ldl", "-o", clap)
    bundle.run(clap, vst.with_suffix(".clap"), COMMON_TONE_HOME=str(work / "home"))
    sources = sdk / "public.sdk/source"
    hosting = sources / "vst/hosting"
    iids = work / "iids.cpp"
    iids.write_text('#include "pluginterfaces/base/funknown.h"\n#include "pluginterfaces/gui/iplugview.h"\n'
                    'namespace Steinberg { DEF_CLASS_IID(IPlugView) DEF_CLASS_IID(IPlugFrame) }\n', encoding="ascii")
    modules = ["module", "module_linux", "hostclasses", "eventlist", "parameterchanges", "processdata", "pluginterfacesupport"]
    probe = work / "probe"
    bundle.run("g++", "-std=gnu++17", "-O2", "-DRELEASE=1", "-include", "unistd.h", "-I", sdk, "-o", probe,
               ROOT / "Technical/packaging/windows/on_linux/host/probe.cpp", iids,
               *(hosting / f"{unit}.cpp" for unit in modules), sources / "vst/utility/stringconvert.cpp",
               sources / "vst/vstinitiids.cpp", sources / "common/commonstringconvert.cpp", sources / "common/memorystream.cpp",
               *sorted((sdk / "pluginterfaces/base").glob("*.cpp")), "-ldl", "-lpthread")
    tools = json.loads((ROOT / "Technical/docs/tools.json").read_text(encoding="utf-8"))["tools"]
    env = {**os.environ, "COMMON_TONE_HOME": str(work / "home")}
    for action in ["ids", "play"]:
        result = subprocess.run([probe, vst, action, work], cwd=work, env=env, stdout=subprocess.PIPE, text=True)
        print(result.stdout, end="")
        result.check_returncode()
        lines = result.stdout.splitlines()
        if not lines or lines[-1] != f"{len(tools)} plugins, 0 bad, file unloaded":
            raise ValueError(f"Expected {len(tools)} working VST3 plugins during {action}.")
        if action == "ids":
            ids = {line.split(" | ", 1)[0].rsplit(" ", 2)[-1] for line in lines[:-1]}
            if len(ids) != len(tools):
                raise ValueError("Duplicate VST3 identifiers.")


def build(args, work):
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    profile = "debug" if args.profile == "dev" else args.profile
    targets = MAC_TARGETS if args.universal else ("",)
    if not args.skip_build:
        wrapper = Path(bundle.mended_wrapper()).resolve()
        flags = ["--locked", "-p", "openata", "--profile", args.profile]
        if args.test:
            bundle.run("cargo", "test", *flags, "--lib", "--tests", CLAP_WRAPPER_CPP_DIR=str(wrapper))
        for triple in targets:
            bundle.run("cargo", "build", *flags, "--lib", *(["--target", triple] if triple else []),
                       CLAP_WRAPPER_CPP_DIR=str(wrapper))
    libs = [target / triple / profile / LIB for triple in targets]
    if not args.universal:
        return libs[0]
    joined = work / LIB
    bundle.run("lipo", "-create", "-output", joined, *libs)
    return joined


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", type=Path, default=ROOT / "target/Openata")
    profiles = parser.add_mutually_exclusive_group()
    profiles.add_argument("--profile", choices=["tools", "release", "dev"], default="tools")
    profiles.add_argument("--dev", dest="profile", action="store_const", const="dev")
    profiles.add_argument("--release", dest="profile", action="store_const", const="release")
    parser.add_argument("--universal", action="store_true", help="Join both macOS architectures")
    parser.add_argument("--probe", action="store_true", help="Exercise the Linux VST3 package")
    step = parser.add_mutually_exclusive_group()
    step.add_argument("--skip-build", action="store_true", help="Use an existing build of the selected profile")
    step.add_argument("--test", action="store_true", help="Run native tests with the same repaired wrapper before building")
    args = parser.parse_args()
    if args.universal and SYSTEM != "Darwin":
        parser.error("--universal requires macOS.")
    if args.probe and SYSTEM != "Linux":
        parser.error("--probe requires Linux.")
    out = args.out.expanduser().absolute()
    try:
        previous = check_destination(out)
        out.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix=".openata-", dir=out.parent) as tmp:
            work = Path(tmp)
            stage = work / "Openata"
            stage.mkdir()
            package(build(args, work), stage)
            if args.probe:
                probe_linux(stage / "Openata.vst3", work)
            if previous != check_destination(out):
                raise ValueError(f"{out} changed during the build. Keeping the existing files.")
            # Keep the old package outside automatic temporary cleanup until the
            # new directory has taken its place. A failed rename can roll back.
            backup = work.with_suffix(".previous")
            if previous is not None:
                out.rename(backup)
            try:
                stage.rename(out)
            except OSError:
                if previous is not None:
                    backup.rename(out)
                raise
            if previous is not None:
                shutil.rmtree(backup)
    except (ValueError, OSError, subprocess.CalledProcessError) as exc:
        parser.error(str(exc))
    print(out / "Openata.clap")
    print(out / "Openata.vst3")


if __name__ == "__main__":
    main()
