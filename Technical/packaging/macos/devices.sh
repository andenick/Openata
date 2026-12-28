#!/bin/sh
# Max for Live devices in the person's Ableton User Library, for the macOS package.
#
#   devices.sh find                       every User Library, best first: folder, tab, how it was found
#   devices.sh install LIBRARY SOURCE     SOURCE holds one folder per kind of device
#   devices.sh remove LIBRARY
#
# The rules are those of ../devices.py, which explains them. Run this as the person whose library it
# is, never as administrator. parts.sh, written by build.py, must lie beside it.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/parts.sh"
tab=$(printf '\t')

say() { printf '%s\n' "$*"; }

checksum() {
  if command -v shasum >/dev/null 2>&1; then shasum -a 256 <"$1"; else sha256sum <"$1"; fi | cut -c1-64
}

attribute() { xmllint --xpath "string(//UserLibrary/LibraryProject/$2/@Value)" "$1" 2>/dev/null || true; }

find_libraries() {
  top=$HOME${live_settings#"{Home}"}
  {
    # "Live 12.4.16" as text that sorts after 12.4.9. A beta comes before its release.
    for f in "$top"/Live\ [0-9]*; do
      [ ! -d "$f" ] || say "${f##*/}"
    done | awk '{
      s = substr($0, 6); beta = 1000000
      if (match(s, /^[0-9]+([.][0-9]+)*( ?b[0-9]+)?/)) {
        s = substr(s, 1, RLENGTH)
        if (i = index(s, "b")) { beta = substr(s, i + 1) + 0; s = substr(s, 1, i - 1) }
        split(s, n, ".")
        printf "%07d%07d%07d%07d%07d\t%s\n", n[1], n[2], n[3], n[4], beta, $0
      }
    }' | sort -r | cut -f2- | while IFS= read -r name; do
      for cfg in "$top/$name/Library.cfg" "$top/$name/Preferences/Library.cfg"; do
        [ -f "$cfg" ] || continue
        place=$(attribute "$cfg" ProjectPath)
        leaf=$(attribute "$cfg" ProjectName)
        if [ -n "$place" ] && [ -n "$leaf" ]; then say "${place%/}/$leaf$tab$name uses it"; fi
      done
    done
    say "$HOME${live_library#"{Home}"}${tab}the usual place"
  } | awk -F "$tab" '!seen[$1]++' | while IFS= read -r line; do
    [ ! -d "${line%%"$tab"*}" ] || say "$line"
  done
}

# Lines of the list that name a file we could have written, as checksum, two spaces, place. The list
# is an ordinary text file that anyone can edit, so it must not be able to point anywhere else.
listed() {
  [ -f "$library/$record" ] || return 0
  tr -d '\r' <"$library/$record" | while IFS= read -r line || [ -n "$line" ]; do
    case $line in "#"*) continue ;; esac
    place=${line#????????????????????????????????????????????????????????????????  }
    [ "$place" != "$line" ] || continue
    name=${place##*/}
    case $name in *[\\:*?\"\<\>\|]*) continue ;; ?*.amxd) ;; *) continue ;; esac
    if is_kind "${place%/*}"; then say "$line"; fi
  done
}

is_kind() {
  say "$kinds" | cut -f2 | while IFS= read -r k; do
    [ "$1" != "$k/$sub" ] || say yes
  done | grep -q yes
}

# Folders that did not exist before us: Live's own, on the way to the devices.
made() {
  [ -f "$library/$record" ] || return 0
  sed -n "s/^$made_mark//p" "$library/$record" | tr -d '\r' | while IFS= read -r m; do
    say "$kinds" | cut -f2 | while IFS= read -r k; do
      case "$k/" in "$m"/*) [ -z "$m" ] || say "$m" ;; esac
    done
  done | sort -u
}

spare_name() {
  n=1 stem=${1%.*}
  spare="$stem (my version).${1##*.}"
  while [ -e "$spare" ]; do
    n=$((n + 1))
    spare="$stem (my version $n).${1##*.}"
  done
}

# Deletes one device of ours unless the person changed it.
forget() {
  f=$library/$2
  [ -f "$f" ] || return 0
  if [ "$(checksum "$f")" = "$1" ]; then
    rm -f "${library:?}/${2:?}"
  else
    say "You had changed ${f##*/}, so it stays: $f"
  fi
}

# Whatever happened, the list must say what is there now. What is left in "old" was not dealt with.
finish() {
  code=$?
  trap - EXIT
  cut -c67- "$work/new" >"$work/names"
  {
    say "$record_head" &&
      sort -u "$work/made" | sed "s/^/$made_mark/" &&
      cat "$work/new" &&
      while IFS= read -r line; do
        say "$line" | cut -c67- | grep -qxF -f "$work/names" || say "$line"
      done <"$work/old"
  } >"$library/$record.new" && mv -f "$library/$record.new" "$library/$record" || { rm -f "$library/$record.new"; code=1; }
  rm -rf "${work:?}"
  exit "$code"
}

install_devices() {
  source=$1
  work=$(mktemp -d)
  listed >"$work/old"
  made >"$work/made"
  : >"$work/new"
  trap finish EXIT
  say "$kinds" | while IFS=$tab read -r kind place; do
    for f in "$source/$kind"/*.amxd; do
      [ -f "$f" ] || continue
      spot="$place/$sub/${f##*/}" dst="$library/$place/$sub/${f##*/}"
      sum=$(checksum "$f")
      if [ -f "$dst" ]; then
        is=$(checksum "$dst")
        if [ "$is" != "$sum" ] && ! grep -qxF "$is  $spot" "$work/old"; then
          spare_name "$dst"
          mv "$dst" "$spare"
          say "You had changed ${dst##*/}. Your version is now called ${spare##*/}, in the same folder."
        fi
      fi
      # Which of Live's own folders were missing, so that removing can take them away again.
      step='' rest=$place/
      while [ -n "$rest" ]; do
        step=$step${rest%%/*}
        rest=${rest#*/}
        [ -d "$library/$step" ] || say "$step" >>"$work/made"
        step=$step/
      done
      mkdir -p "$library/$place/$sub"
      { cp "$f" "$dst.new" && mv -f "$dst.new" "$dst"; } || { rm -f "$dst.new"; exit 1; }
      say "$sum  $spot" >>"$work/new"
    done
  done
  # Devices that this version no longer has.
  while IFS= read -r line; do
    cut -c67- "$work/new" | grep -qxF "$(say "$line" | cut -c67-)" || forget "${line%% *}" "$(say "$line" | cut -c67-)"
  done <"$work/old"
  : >"$work/old"
}

# rmdir refuses if there is anything in the folder. Finder's own .DS_Store does not count.
empty() {
  [ -d "$1" ] || return 0
  if [ "$(ls -A "$1")" = .DS_Store ]; then rm -f "${1:?}/.DS_Store"; fi
  rmdir "$1" 2>/dev/null || true
}

remove_devices() {
  listed | while IFS= read -r line; do
    forget "${line%% *}" "$(say "$line" | cut -c67-)"
  done
  say "$kinds" | cut -f2 | while IFS= read -r k; do empty "$library/$k/$sub"; done
  made | sort -r | while IFS= read -r m; do empty "$library/$m"; done
  rm -f "${library:?}/${record:?}"
}

case ${1:-} in
  find) find_libraries ;;
  install)
    library=${2%/}
    [ -d "$library" ] || { say "There is no folder $library."; exit 1; }
    install_devices "$3"
    ;;
  remove)
    library=${2%/}
    [ -d "$library" ] || { say "There is no folder $library."; exit 1; }
    remove_devices
    ;;
  *) sed -n '2,9s/^# \{0,1\}//p' "$0"; exit 2 ;;
esac
