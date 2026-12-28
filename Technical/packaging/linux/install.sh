#!/bin/sh
# Installs Common Tone for you alone. No administrator rights, nothing goes online.
#
#   ./install.sh                       shows what goes where, asks, installs or updates
#   ./install.sh --parts vst3,clap     only some parts: vst3, clap, loader, camera, agent
#   ./install.sh --yes                 does not ask
#   ./install.sh --dry-run             only shows
#   ./install.sh --remove              removes everything it installed, and nothing else
#
# Run it again at any time, also with other parts: what you leave out is then taken away.
# A copy stays in ~/.local/share/common-tone, so you can remove Common Tone without this folder.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/parts.sh"
tab=$(printf '\t')
: "${HOME:?}"
own=$HOME/.local/share/common-tone
menus=$HOME/.local/share/applications
list=$own/installed.txt # What we put where: part, tab, place in the home folder.
[ -d "$HOME" ] || { echo "Your home folder, $HOME, is not there." >&2; exit 1; }

say() { printf '%s\n' "$*"; }
stop() { say "$*" >&2; exit 1; }

action=install parts='' yes='' dry=''
while [ $# -gt 0 ]; do
  case $1 in
    --remove | --uninstall) action=remove ;;
    --parts) parts=${2:?--parts needs a list, such as vst3,clap}; shift ;;
    --parts=*) parts=${1#*=} ;;
    --yes | -y) yes=1 ;;
    --dry-run) dry=1 ;;
    -h | --help) sed -n '2,13s/^# \{0,1\}//p' "$0"; exit 0 ;;
    *) stop "Unknown option $1. Try --help." ;;
  esac
  shift
done

ask() {
  [ -z "$yes" ] || return 0
  [ -t 0 ] || stop "Nobody is here to answer. Use --yes to go ahead without asking."
  printf '%s Type yes and press Return: ' "$1"
  read -r answer
  case $answer in [Yy] | [Yy][Ee][Ss]) ;; *) say "Nothing was changed."; exit 0 ;; esac
}

parts=$(printf '%s' "$parts" | tr -d ' ') # "vst3, clap" means the same as "vst3,clap".

# Whether a line of our lists stays inside the home folder. Anyone can edit them.
inside() { case /$1/ in // | //* | */../*) return 1 ;; esac; }

# Deletes one thing of ours. Refuses every name that we do not use, whatever the list says.
drop() {
  inside "$1" || return 0
  case ${1##*/} in
    CommonTone.vst3 | CommonTone.clap | common-tone | common-tone-camera | common-tone-loader | org.common-tone.*.desktop) rm -rf "$HOME/${1:?}" ;;
  esac
}

# Puts a file or folder in its place in one step. A program that has the old one open keeps it.
swap_in() {
  mkdir -p "${2%/*}"
  new=${2%/*}/.${2##*/}.new old=${2%/*}/.${2##*/}.old
  rm -rf "${new:?}" "${old:?}"
  cp -R "$1" "$new"
  if [ -e "$2" ] || [ -L "$2" ]; then mv "$2" "$old"; fi
  mv "$new" "$2"
  rm -rf "${old:?}"
}

if [ "$action" = remove ]; then
  [ -f "$list" ] || { say "Common Tone was not installed with this script, so there is nothing to remove."; exit 0; }
  say "This removes from $HOME:"
  cut -f2 "$list" | sort -u
  say "Your own presets and settings in $HOME${kept#"{Home}"} stay. Projects that use Common Tone will show gaps."
  [ -z "$dry" ] || exit 0
  ask "Remove it?"
  while IFS=$tab read -r _ path; do drop "$path"; done <"$list"
  # Then the folders that did not exist before us, if they are empty.
  folders=$(sort -ru "$own/folders.txt" 2>/dev/null || true)
  for f in installed.txt installed.txt.new folders.txt parts.sh install.sh; do rm -f "${own:?}/$f"; done
  rmdir "$own" 2>/dev/null || true
  say "$folders" | while IFS= read -r f; do
    if inside "$f"; then rmdir "$HOME/$f" 2>/dev/null || true; fi
  done
  say "Common Tone has been removed."
  exit 0
fi

[ -d "$here/files" ] || stop "This copy of the script can only remove (--remove). To install, use the one in the downloaded folder."
[ "$(id -u)" != 0 ] || say "You are the administrator now, so this installs for the administrator only. For yourself, run it without sudo."
known=$(say "$table" | cut -f1 | sort -u | tr '\n' ' ')
for p in $(say "$parts" | tr ',' ' '); do
  case " $known" in *" $p "*) ;; *) stop "There is no part $p here. There are: $known" ;; esac
done
wanted() { [ -z "$parts" ] || case ",$parts," in *",$1,"*) ;; *) return 1 ;; esac; }

say "Common Tone $version goes into these folders:"
say "$table" | while IFS=$tab read -r id _ folder _ title _ note; do
  if wanted "$id"; then say "  $title: $HOME${folder#"{Home}"}"; fi
done
[ -z "$dry" ] || exit 0
ask "Install it?"

# Remembers which folders are missing on the way to $1, so that removing can take them away again.
# Stops, before anything is changed, where you may not write.
missing=
note_folder() {
  f=$1
  while [ ! -d "$f" ]; do
    [ ! -e "$f" ] && [ ! -L "$f" ] || stop "$f is in the way: it should be a folder. Nothing was changed."
    missing=$missing${f#"$HOME"/}$newline
    f=${f%/*}
  done
  [ -w "$f" ] || stop "You may not write to $f. Nothing was changed. Make yourself the owner of that folder, or leave this part out with --parts."
}
newline='
'
note_folder "$own"
note_folder "$menus"
usual=$IFS IFS=$newline
for folder in $(say "$table" | while IFS=$tab read -r id _ folder _; do if wanted "$id"; then say "$folder"; fi; done | sort -u); do
  note_folder "$HOME${folder#"{Home}"}"
done
IFS=$usual

half_way() {
  [ $? = 0 ] || say "This stopped half-way. The line above says why. Put that right and run it again, or take away what is there: sh \"$own/install.sh\" --remove" >&2
}
trap half_way EXIT
mkdir -p "$own"
cp "$here/install.sh" "$here/parts.sh" "$own/" # First, so that removing works even if this stops half-way.
printf '%s' "$missing" >>"$own/folders.txt"
: >"$list.new"
touch "$list"
# Noted at once in the old list too, so that nothing is forgotten if this stops half-way.
note() {
  say "$1$tab${2#"$HOME"/}" | tee -a "$list" >>"$list.new"
}
# The folder for programs is shared. One with our name that we did not put there is somebody else's.
keep_theirs() {
  [ -e "$1" ] || [ -L "$1" ] || return 0
  ! cut -f2 "$list" | grep -qxF "${1#"$HOME"/}" && ! cmp -s "$1" "$2" || return 0
  aside=$1.before-common-tone n=1
  while [ -e "$aside" ] || [ -L "$aside" ]; do n=$((n + 1)) aside=$1.before-common-tone-$n; done
  mv "$1" "$aside"
  say "There was another ${1##*/} already. It is now called ${aside##*/}, in the same folder."
}
say "$table" | while IFS=$tab read -r id kind folder name title menu comment; do
  wanted "$id" || continue
  folder=$HOME${folder#"{Home}"}
  [ "$kind" = plugin ] || keep_theirs "$folder/$name" "$here/files/$name"
  swap_in "$here/files/$name" "$folder/$name"
  note "$id" "$folder/$name"
  [ "$menu" != - ] || continue
  mkdir -p "$menus"
  entry=$menus/org.common-tone.$id.desktop
  # In this format a program's path stands in quotes, with a backslash before some letters.
  program=$(say "$folder/$name" | sed 's/\\/\\\\\\\\/g; s/["`$]/\\\\&/g; s/%/%%/g')
  printf '[Desktop Entry]\nType=Application\nName=%s\nComment=%s\nExec="%s"\nCategories=AudioVideo;Audio;\nTerminal=false\n' "$menu" "$comment" "$program" >"$entry"
  note "$id" "$entry"
done
# Parts that were installed before and are not wanted any more.
while IFS=$tab read -r _ path; do
  cut -f2 "$list.new" | grep -qxF "$path" || drop "$path"
done <"$list"
mv "$list.new" "$list"
trap - EXIT

say "Done. Let your music program look for new plugins."
case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) say "The programs are in $HOME/.local/bin. Your terminal does not look there yet; use the full path, or the entries in your menu." ;; esac
say "To remove everything: sh \"$own/install.sh\" --remove"
