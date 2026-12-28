#!/bin/bash
# Builds Common Tone for Windows (x86-64) on Linux: the VST3 and CLAP library, the three programs and the
# setup program. Uses mingw-w64, with the C++ runtime inside our files.
#
# usage: build_windows.sh SOURCE [OUT] [--profile release|tools] [--jobs N] [--patch FILE] [--in-place] [--no-setup]
#
#   SOURCE       the repository. It is copied first and never changed; its target folder is not used
#   OUT          default: out/ next to this script. Gets plugins/ (what goes into the setup) and the setup program
#   --profile    release (default) as the real thing; tools compiles faster and runs almost as fast
#   --patch      a change to apply to the copy first, for instance proposal/repository.patch
#   --in-place   SOURCE is already a copy: build there
#   --no-setup   stop after the plugins and programs
#
# Needs: cargo with the target x86_64-pc-windows-gnu, gcc-mingw-w64-x86-64-win32, python3, patch; for the setup
# also wine and Xvfb. g++ for mingw and Inno Setup are fetched into this folder if they are not here yet.
set -euo pipefail
W=$(cd "$(dirname "$0")" && pwd)
profile=release jobs=2 copy=1 setup=1 change= places=()
while [ $# -gt 0 ]; do
  case $1 in
    --profile) profile=$2; shift ;;
    --jobs) jobs=$2; shift ;;
    --patch) change=$(realpath "$2"); shift ;;
    --in-place) copy= ;;
    --no-setup) setup= ;;
    -*) sed -n '2,17p' "$0"; exit 2 ;;
    *) places+=("$1") ;;
  esac
  shift
done
[ ${#places[@]} -ge 1 ] || { sed -n '2,17p' "$0"; exit 2; }
source=$(cd "${places[0]}" && pwd); mkdir -p "${places[1]:-$W/out}"; out=$(cd "${places[1]:-$W/out}" && pwd)
say() { printf '%s  %s\n' "$(date +%H:%M:%S)" "$*"; }
T=x86_64-pc-windows-gnu

# ---- The compiler. Ubuntu's C++ half of mingw, unpacked here and linked to the installed C half.
GCC=/usr/lib/gcc/x86_64-w64-mingw32/13-win32
if [ ! -x "$W/tc/usr/bin/x86_64-w64-mingw32-g++-win32" ] || [ ! -e "$W/tc$GCC/crtbegin.o" ]; then
  say "getting g++ for mingw"
  mkdir -p "$W/debs" "$W/tc"
  (cd "$W/debs" && apt-get download g++-mingw-w64-x86-64-win32 2>/dev/null)
  dpkg -x "$W"/debs/g++-mingw-w64-x86-64-win32_*.deb "$W/tc"
  for f in $GCC/* $GCC/include/*; do [ -e "$W/tc$f" ] || ln -s "$f" "$W/tc$f"; done
  ln -sfn /usr/x86_64-w64-mingw32 "$W/tc/usr/x86_64-w64-mingw32"
fi
export CXX_x86_64_pc_windows_gnu=$W/tc/usr/bin/x86_64-w64-mingw32-g++-win32 CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-win32
export AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc-ar-win32
# The C++ library goes into our file, so that no computer has to have it.
export CXXSTDLIB_STATIC_x86_64_pc_windows_gnu=1

# Two small libraries for the linker. mingw's own exp2, log2 and round use the old x87 unit and take about ten
# times as long as those of Windows (ucrtbase.dll, part of every Windows 10 and 11, and the same code that
# Microsoft's compiler puts into a file). And clap-wrapper asks for "Shell32", which Linux does not find.
mkdir -p "$W/libs" "$W/bin"
if [ ! -f "$W/libs/libctmath.a" ]; then
  { echo 'LIBRARY api-ms-win-crt-math-l1-1-0.dll'; echo EXPORTS
    for f in acos acosh asin asinh atan atan2 atanh cbrt ceil cos cosh erf erfc exp exp2 expm1 fdim floor fma fmax fmin fmod lgamma llrint llround \
             log log10 log1p log2 logb lrint lround nearbyint pow remainder rint round sin sinh sqrt tan tanh tgamma trunc; do echo "$f"; echo "${f}f"; done
    echo hypot; echo 'hypotf == _hypotf'; } > "$W/libs/ctmath.def"
  x86_64-w64-mingw32-dlltool -m i386:x86-64 -d "$W/libs/ctmath.def" -l "$W/libs/libctmath.a"
fi
ln -sfn /usr/x86_64-w64-mingw32/lib/libshell32.a "$W/libs/libShell32.a"
# The first library that knows a name wins, so ours stands in front of mingw's. rustc looks at the end of the name, "gcc".
cat > "$W/bin/common-tone-mingw32-gcc.new" <<'END'
#!/bin/bash
args=() seen=
for a in "$@"; do
  if [ -z "$seen" ] && [ "$a" = -lmsvcrt ]; then args+=(-lctmath); seen=1; fi
  args+=("$a")
done
exec x86_64-w64-mingw32-gcc-win32 "${args[@]}" -luuid
END
chmod +x "$W/bin/common-tone-mingw32-gcc.new"; mv "$W/bin/common-tone-mingw32-gcc.new" "$W/bin/common-tone-mingw32-gcc"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$W/bin/common-tone-mingw32-gcc
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-L native=$W/libs -L native=$W/tc$GCC --remap-path-prefix=$HOME/.cargo/registry/src=crates --remap-path-prefix=$W=build"
# Folders of this computer have no place in files for other people: messages name them without.
export CXXFLAGS_x86_64_pc_windows_gnu="-ffile-prefix-map=$W=build" CFLAGS_x86_64_pc_windows_gnu="-ffile-prefix-map=$HOME/.cargo/registry/src=crates"
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$W/target}

# ---- The source, always in the same folder, so that a second run only compiles what changed.
if [ "$copy" ]; then
  say "copying $source"
  mkdir -p "$W/src"
  find "$W/src" -mindepth 1 -maxdepth 1 -exec rm -rf {} +
  (cd "$source" && find . -mindepth 1 -maxdepth 1 ! -name target ! -name .git -exec cp -a -t "$W/src" {} +)
  source=$W/src
  [ -z "$change" ] || { say "applying $change"; patch -s -p1 -d "$source" < "$change"; }
fi

# ---- The wrapper that makes VST3 out of CLAP, with our corrections.
crate=$(cd "$source" && cargo metadata --locked --format-version 1 | python3 -c 'import json, os, sys; print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"] == "clap-wrapper"))')
fix=$source/Technical/patches/$(basename "$crate").patch
[ -f "$fix" ] || { echo "No patch for $(basename "$crate") in Technical/patches."; exit 1; }
wrapper=$W/wrapper/$(sha256sum "$fix" | cut -c1-12)
if [ ! -d "$wrapper/clap-wrapper" ]; then
  say "correcting $(basename "$crate")"
  rm -rf "$wrapper.new"; mkdir -p "$wrapper.new"
  cp -r "$crate/external/clap-wrapper" "$wrapper.new/"
  patch -s -d "$wrapper.new/clap-wrapper" -p1 -F0 < "$fix"
  mv "$wrapper.new" "$wrapper"
fi
export CLAP_WRAPPER_CPP_DIR=$wrapper/clap-wrapper

# ---- Compile. In the order of bundle.py: the library and the agent program in one go, then each program with a window.
cd "$source"
for what in "-p ct-suite -p ct-agent" "-p ct-loader" "-p ct-camera"; do
  say "cargo build $what ($profile)"
  nice -n 5 cargo build --locked --profile "$profile" --target $T -j "$jobs" $what
done
built=$CARGO_TARGET_DIR/$T/$profile
plugins=$out/plugins
rm -rf "$plugins"; mkdir -p "$plugins/CommonTone.vst3/Contents/x86_64-win"
cp "$built/common_tone.dll" "$plugins/CommonTone.vst3/Contents/x86_64-win/CommonTone.vst3"
cp "$built/common_tone.dll" "$plugins/CommonTone.clap"
cp "$built"/common-tone{,-loader,-camera}.exe "$plugins/"

say "what the files need from Windows"
python3 Technical/packaging/tests/needs.py "$plugins"
for f in "$plugins/CommonTone.clap" "$plugins"/*.exe; do
  echo "$(basename "$f"): $(x86_64-w64-mingw32-objdump -p "$f" | sed -n 's/.*DLL Name: //p' | sort -f | tr '\n' ' ')"
done
[ "$setup" ] || exit 0

# ---- The setup program. Inno Setup is a Windows program; the version and its checksum are those of get-inno.ps1.
ps=Technical/packaging/windows/get-inno.ps1
version=$(sed -n "s/^\$version = '\(.*\)'.*/\1/p" $ps); sum=$(sed -n "s/^\$sha256 = '\(.*\)'.*/\1/p" $ps | tr A-F a-f)
inno=$W/inno-$version
if [ ! -f "$inno/tools/ISCC.exe" ]; then
  say "getting Inno Setup $version"
  mkdir -p "$W/inno_dl" "$inno"
  curl -fsS -m 300 -o "$W/inno_dl/inno.zip" "https://api.nuget.org/v3-flatcontainer/tools.innosetup/$version/tools.innosetup.$version.nupkg"
  echo "$sum  $W/inno_dl/inno.zip" | sha256sum -c - || { rm -rf "$W/inno_dl" "$inno"; exit 1; }
  python3 -I -m zipfile -e "$W/inno_dl/inno.zip" "$inno"
fi
mkdir -p "$W/wh"; [ -d "$W/prefix" ] || "$W/wine.sh" wineboot -i </dev/null >/dev/null 2>&1
xvfb=
if ! [ -e /tmp/.X11-unix/X593 ]; then Xvfb :593 -screen 0 1600x1200x24 >/dev/null 2>&1 & xvfb=$!; sleep 2; fi
trap '[ -z "$xvfb" ] || kill $xvfb' EXIT
say "making the setup program"
COMMON_TONE_WINE=$W/wine.sh COMMON_TONE_ISCC=$inno/tools/ISCC.exe PYTHONDONTWRITEBYTECODE=1 \
  python3 Technical/packaging/build.py windows --plugins "$plugins" --out "$out"
say "done"
(cd "$out" && sha256sum CommonTone-*-Setup.exe plugins/CommonTone.clap plugins/CommonTone.vst3/Contents/x86_64-win/CommonTone.vst3 plugins/*.exe | tee SHA256SUMS && ls -l CommonTone-*-Setup.exe plugins/*.* plugins/CommonTone.vst3/Contents/x86_64-win/)
