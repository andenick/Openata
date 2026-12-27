#!/bin/sh
# Runs clap-validator and pluginval on Outputs/plugins and photographs the first editor window.
# usage: validate.sh [tools dir]      Linux only; CI does the same on macOS and Windows.
# The tools dir needs `clap-validator` and `pluginval`. See Technical/docs/TESTING.md.
set -u
cd "$(dirname "$0")/../.."
tools=${1:-$HOME/.cache/common-tone-tools}
out=target/validate; mkdir -p "$out"
export COMMON_TONE_HOME="$PWD/$out/home"
"$tools/clap-validator" validate Outputs/plugins/CommonTone.clap >"$out/clap.log" 2>&1 & c=$!
xvfb-run -a -s "-screen 0 1000x900x24" sh -c '
  "$1/pluginval" --strictness-level 8 --validate-in-process Outputs/plugins/CommonTone.vst3 >"$2/vst3.log" 2>&1 & p=$!
  n=0; while kill -0 $p 2>/dev/null; do n=$((n+1)); [ $n -le 60 ] && import -window root "$2/window_$(printf %02d $n).png" 2>/dev/null; sleep 0.2; done
  wait $p' _ "$tools" "$out"; v=$?
wait $c; c=$?
sed 's/\x1b\[[0-9;]*m//g' "$out/clap.log" | grep -E "tests run|FAILED|WARNING" 
sed 's/\x1b\[[0-9;]*m//g' "$out/clap.log" | grep -B14 "FAILED" | head -80
echo "clap-validator exit $c, pluginval exit $v ($(tail -1 "$out/vst3.log"))"
[ "$c" = 0 ] && [ "$v" = 0 ]
