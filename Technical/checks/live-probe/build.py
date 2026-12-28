#!/usr/bin/env python3
"""Build the probe: OpenataProbe.clap and OpenataProbe.vst3. Windows and Linux.

usage: build.py [--out DIR] [--target TRIPLE]
"""
import argparse
import json
import os
import shutil
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
NAME = "OpenataProbe"


def mended_wrapper(target):
    """clap-wrapper with the repairs of the suite, as in Technical/scripts/bundle.py."""
    patch = next((HERE / "../../patches").glob("clap-wrapper-*.patch"))
    packages = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"], cwd=HERE))["packages"]
    crate = next(p for p in packages if p["name"] == "clap-wrapper")
    assert patch.stem == f"clap-wrapper-{crate['version']}", "The patch is for another clap-wrapper."
    place = target / "clap-wrapper-mended"
    shutil.rmtree(place, ignore_errors=True)
    # Dates stay as they were, so that nothing is compiled again without need.
    shutil.copytree(Path(crate["manifest_path"]).parent / "external/clap-wrapper", place)
    away = {**os.environ, "GIT_CEILING_DIRECTORIES": str(place.parent)}
    for extra in ([], ["--check", "-R"]):
        subprocess.run(["git", "apply", "-p1", "--whitespace=nowarn", *extra, "-"], cwd=place, input=patch.read_bytes(), check=True, env=away)
    return place


def flags(target, triple):
    """Flags for both compilers. No folder of this computer may end up in the files: it can hold a name."""
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).resolve()
    folders = {HERE.parents[2]: "source", target: "build", cargo: "cargo"}
    own = f"CARGO_TARGET_{triple.upper().replace('-', '_')}_RUSTFLAGS"
    rust = os.environ.get(own, "").split() + [f"--remap-path-prefix={a}={b}" for a, b in folders.items()]
    if "msvc" in triple:
        # Microsoft's C library goes into the file, as in the suite. Its compiler has no such switch for folders.
        return {"CARGO_ENCODED_RUSTFLAGS": "\x1f".join([*rust, "-Ctarget-feature=+crt-static"])}
    return {"CARGO_ENCODED_RUSTFLAGS": "\x1f".join(rust), "CXXFLAGS": " ".join(f"-ffile-prefix-map={a}={b}" for a, b in folders.items())}


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--out", type=Path, default=HERE / "target" / "plugins")
    a.add_argument("--target", default="")
    o = a.parse_args()
    target = Path(os.environ.get("CARGO_TARGET_DIR", HERE / "target")).resolve()
    target.mkdir(parents=True, exist_ok=True)
    host = next(line[6:] for line in subprocess.check_output(["rustc", "-vV"], text=True).splitlines() if line.startswith("host: "))
    triple = o.target or host
    windows = "windows" in triple
    env = {**os.environ, **flags(target, triple), "CLAP_WRAPPER_CPP_DIR": str(mended_wrapper(target))}
    subprocess.run(["cargo", "build", "--release", "--locked", *(["--target", o.target] if o.target else [])], cwd=HERE, check=True, env=env)
    lib = target / o.target / "release" / ("openata_probe.dll" if windows else "libopenata_probe.so")
    inner = o.out / f"{NAME}.vst3/Contents" / ("x86_64-win" if windows else f"{triple.split('-')[0]}-linux")
    shutil.rmtree(o.out / f"{NAME}.vst3", ignore_errors=True)
    inner.mkdir(parents=True)
    shutil.copy2(lib, o.out / f"{NAME}.clap")
    shutil.copy2(lib, inner / f"{NAME}.{'vst3' if windows else 'so'}")
    print(o.out)


main()
