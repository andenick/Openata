#!/bin/sh
# Run from the repository root on Linux. Requires Xvfb, xauth, Xlib and g++.
set -eu
work=$(mktemp -d)
trap 'rm -f "$work/probe"; if [ -d "$work/home" ]; then rm -r "$work/home"; fi; rmdir "$work"' EXIT
pkg=${1:-"target/Openata FX Stack/Openata FX Stack.clap"}
include=$(cargo metadata --format-version 1 --offline --locked --filter-platform "$(rustc -vV | awk '/^host:/{print $2}')" |
  python3 -c 'import json, sys, pathlib
p = next(p for p in json.load(sys.stdin)["packages"] if p["name"] == "clap-wrapper")
print(pathlib.Path(p["manifest_path"]).parent / "external/clap/include")')
g++ -std=c++17 -O2 -I "$include" Technical/stack/examples/window_probe.cpp -lX11 -ldl -o "$work/probe"
COMMON_TONE_HOME="$work/home" LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a -s "-screen 0 1440x1050x24 -dpi 96 -nolisten tcp" timeout 35 "$work/probe" "$pkg"
