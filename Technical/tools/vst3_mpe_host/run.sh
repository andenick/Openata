#!/bin/sh
# Builds the host, and a bundle to test if none is given, then plays the instruments with MPE.
# usage: run.sh [bundle.vst3 [--all | --timing | plugin name ...]]        Linux only. See README.md.
set -eu
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../.." && pwd)
out=${MPE_HOST_BUILD:-$root/target/vst3_mpe_host}; mkdir -p "$out"

# Steinberg's headers and host classes come with the wrapper, which cargo has already fetched.
wrapper=$(cd "$root" && cargo metadata --format-version 1 --offline --filter-platform "$(rustc -vV | sed -n 's/^host: //p')" | python3 -c '
import json, os, sys
print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"] == "clap-wrapper"))')
sdk=$wrapper/external/vst3sdk; v=$sdk/public.sdk/source/vst
if [ ! -x "$out/host" ] || [ "$here/host.cpp" -nt "$out/host" ]; then
  g++ -std=c++17 -O2 -Wno-format -DRELEASE=1 -I "$sdk" -o "$out/host" "$here/host.cpp" \
    "$v/hosting/module.cpp" "$v/hosting/module_linux.cpp" "$v/hosting/hostclasses.cpp" "$v/hosting/eventlist.cpp" \
    "$v/hosting/parameterchanges.cpp" "$v/hosting/processdata.cpp" "$v/hosting/pluginterfacesupport.cpp" \
    "$v/utility/stringconvert.cpp" "$v/vstinitiids.cpp" "$sdk/public.sdk/source/common/commonstringconvert.cpp" \
    "$sdk/public.sdk/source/common/memorystream.cpp" "$sdk"/pluginterfaces/base/*.cpp -ldl -lpthread
fi

if [ $# -eq 0 ]; then
  export CARGO_PROFILE_RELEASE_LTO=${CARGO_PROFILE_RELEASE_LTO:-off} CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$out/cargo}"
  export CLAP_WRAPPER_CPP_DIR=$(cd "$root/Technical/scripts" && python3 -c 'import bundle; print(bundle.mended_wrapper())' | tail -1)
  (cd "$root" && cargo build --locked --release -p ct-suite)
  inner="$out/CommonTone.vst3/Contents/$(uname -m)-linux"; mkdir -p "$inner"
  # A copy under the old name would be loaded without a word if the build had failed; `set -e` stops before that.
  cp "$CARGO_TARGET_DIR/release/libcommon_tone.so" "$inner/CommonTone.so"
  set -- "$out/CommonTone.vst3"
fi
# No plugin window opens, and nothing of the user's own settings is read or written.
export COMMON_TONE_HOME="$out/home"
exec "$out/host" "$@" 2>"$out/log.txt"
