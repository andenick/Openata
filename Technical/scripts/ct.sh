#!/bin/sh
# Quiet test runner: prints failures, measurements and compiler errors only.
# usage: ct.sh <crate> [cargo test args]
c=$1; shift
cargo test -p "$c" "$@" 2>&1 | grep -E "^error|^test |panicked|^ - | load |assert|^\s+left|^\s+right|^warning: unused (var|imp|mut)|test result: F|-->" -A7 | grep -vE "unused_workspace|unused workspace|Cargo.toml|^--$|^\s+(Compiling|Checking|Running|Doc-tests)|^running|^\s*$|= (help|note)"
