#!/bin/bash
# Tries what build_windows.sh made, under Wine: plays all plugins in three hosts, opens their windows, saves
# and restores, installs, runs both doctors, removes. Wine is not Windows and none of the hosts is Live.
#
# usage: test_windows.sh [OUT] [--quick] [--linux CommonTone.vst3]
#   OUT       what build_windows.sh wrote, default out/
#   --quick   without pluginval, clap-validator and the MPE run over all plugins (about 5 minutes instead of 20)
#   --linux   a Linux build of the same source: compares every take with it, and exchanges saved states
set -u
W=$(cd "$(dirname "$0")" && pwd); cd "$W" || exit 2
out=$W/out quick= linux=
while [ $# -gt 0 ]; do case $1 in --quick) quick=1 ;; --linux) linux=$(realpath "$2"); shift ;; *) out=$(realpath "$1") ;; esac; shift; done
win() { echo "Z:$1" | tr / '\\'; }
t=$out/tests; rm -rf "$t"; mkdir -p "$t/play" "$t/windows" "$t/linux"
bad=0
note() { local r=$1; shift; printf '%s  %s\n' "$([ "$r" = 0 ] && echo 'ok    ' || { echo FAILED; })" "$*" | tee -a "$t/summary.txt"; [ "$r" = 0 ] || bad=$((bad + 1)); }
# Python for Windows does not start under Wine when it reads or writes a file directly, so everything goes through a pipe.
wine() { local file=$1; shift; nice -n 5 ./wine.sh "$@" </dev/null 2>&1 | tr -d '\r' >"$file"; return "${PIPESTATUS[0]}"; }
[ -e /tmp/.X11-unix/X593 ] || { Xvfb :593 -screen 0 1600x1200x24 >/dev/null 2>&1 & trap "kill $!" EXIT; sleep 2; }
[ -d prefix ] || ./wine.sh wineboot -i </dev/null >/dev/null 2>&1
# Two things about this Wine, not about Windows. Inno Setup wants a Windows that can also run 32-bit programs,
# as every Windows 10 and 11 for x64 can, and looks for one file. And pluginval's own window (JUCE, Direct2D)
# never opens with Wine's Direct3D; without it JUCE draws in the old way. Ours use OpenGL.
[ -e prefix/drive_c/windows/syswow64/kernel32.dll ] || cp prefix/drive_c/windows/system32/kernel32.dll prefix/drive_c/windows/syswow64/
./wine.sh reg add 'HKCU\Software\Wine\Direct3D' /v renderer /d no3d /f </dev/null >/dev/null 2>&1
[ -x host/probe.exe ] || host/build.sh || exit 2
vst3=$(win "$out/plugins/CommonTone.vst3"); py=python/tools/python.exe
src=$W/src

wine "$t/ids.txt" host/probe.exe "$vst3" ids; r=$?
grep -oE '[0-9A-F]{32} \|' "$t/ids.txt" | cut -c1-32 | sort >"$t/ids.got"; grep -v '^#' "$src/Technical/crates/ct-loader/tests/fixtures/vst3_ids.txt" | grep -oE '[0-9A-F]{32}$' | sort >"$t/ids.want"
cmp -s "$t/ids.got" "$t/ids.want"; note $((r + $?)) "VST3: $(tail -1 "$t/ids.txt"), IDs as on Linux: $(comm -12 "$t/ids.got" "$t/ids.want" | wc -l) of $(wc -l <"$t/ids.want")"
wine "$t/load.txt" host/probe.exe "$vst3" load 10; r=$?; [ "$(grep -c ' unloaded' "$t/load.txt")" = 10 ]; note $((r + $?)) "loaded and unloaded 10 times"
wine "$t/play.txt" host/probe.exe "$vst3" play "$(win "$t/play")"; note $? "played, saved, restored: $(tail -1 "$t/play.txt")"
if [ "$linux" ]; then
  COMMON_TONE_HOME=$W/home nice host/probe "$linux" play "$t/linux" >"$t/play_linux.txt" 2>/dev/null
  python3 host/compare.py "$t/linux" "$t/play" >"$t/compare.txt"; note $? "against Linux: $(tail -1 "$t/compare.txt")"
  wine "$t/read.txt" host/probe.exe "$vst3" read "$(win "$t/linux")"; r=$?
  COMMON_TONE_HOME=$W/home nice host/probe "$linux" read "$t/play" >"$t/read_linux.txt" 2>/dev/null; note $((r + $?)) "states exchanged with Linux, both ways"
fi
T=1500 wine "$t/window.txt" host/probe.exe "$vst3" window "$(win "$t/windows")"; note $? "windows: $(tail -1 "$t/window.txt")"
T=3000 wine "$t/juce.txt" $py host/juce_host.py "$vst3"; note $? "in a JUCE host made with Microsoft's compiler: $(grep -c '^ok' "$t/juce.txt") of $(grep -cE '^(ok|FAIL)' "$t/juce.txt")"
T=3000 wine "$t/mpe.txt" host/mpe_host.exe "$vst3"; note $? "MPE, four instruments in full: $(tail -1 "$t/mpe.txt")"
if [ ! "$quick" ]; then
  T=3000 wine "$t/mpe_all.txt" host/mpe_host.exe "$vst3" --all; note $? "MPE, all: $(tail -1 "$t/mpe_all.txt")"
  T=7000 wine "$t/pluginval.txt" pv/pluginval.exe --strictness-level ${LEVEL:-5} --timeout-ms 600000 --validate "$vst3"; note $? "pluginval, level ${LEVEL:-5}: $(grep -c 'Testing plugin' "$t/pluginval.txt") plugins, $(grep -c '!!!' "$t/pluginval.txt") complaints"
  [ ! -f cv/clap-validator.exe ] || { T=7000 wine "$t/clap.txt" cv/clap-validator.exe validate --only-failed "$(win "$out/plugins/CommonTone.clap")"; note $? "clap-validator: $(grep 'tests run' "$t/clap.txt")"; }
fi

setup=$(ls "$out"/CommonTone-*-Setup.exe)
rmdir prefix/drive_c/users/*/AppData/Roaming/Ableton 2>/dev/null
WENV="COMMON_TONE_TEST_INSTALL=yes PYTHONDONTWRITEBYTECODE=1" T=1500 wine "$t/installer.txt" $py "$(win "$src/Technical/packaging/tests/try_installer.py")" "$(win "$setup")"; note $? "setup: installed, looked at, installed again, removed: $(tail -1 "$t/installer.txt")"

# Once more by hand, for the Loader's own doctor and to see what is left.
C=$W/prefix/drive_c
everything() { (cd "$C" && find . -path ./windows -prune -o -print | grep -v '/Temp/' | sort); }
everything >"$t/before.txt"
./wine.sh "$setup" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART </dev/null >/dev/null 2>&1; r=$?
app=$C/"Program Files/Common Tone"
wine "$t/loader_doctor.txt" "$app/common-tone-loader.exe" doctor; wine "$t/agent.txt" "$app/common-tone.exe" list --all; grep -q '^ *anvil .*Anvil' "$t/agent.txt"; note $((r + $?)) "the agent program starts and lists plugins"
# Wine runs everything as administrator, which the Loader rightly calls a problem.
problems=$(grep PROBLEM "$t/loader_doctor.txt" | grep -v 'runs as administrator'); [ -s "$t/loader_doctor.txt" ] && [ -z "$problems" ]; note $? "the Loader's doctor: ${problems:-no problem}"
./wine.sh "$app/unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART </dev/null >/dev/null 2>&1; sleep 5
everything >"$t/after.txt"; diff "$t/before.txt" "$t/after.txt" >"$t/left.txt"; note $? "removed; left behind: $(grep -c '^>' "$t/left.txt")"
echo "$bad failed. Everything is in $t"
exit $((bad > 0))
