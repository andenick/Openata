#!/bin/sh
# Removes Common Tone from this Mac: everything the package installed, and nothing else.
#   uninstall.sh          asks first
#   uninstall.sh --yes    does not ask; needs administrator rights (sudo)
set -u
root=${COMMON_TONE_ROOT:-} # Only for tests: a folder that stands for the whole disk.
support="$root/Library/Application Support/Common Tone"
apps="$root/Applications/Common Tone"
. "$support/parts.sh"
. "$support/person.sh"
tab=$(printf '\t')

if [ "${1:-}" != --yes ]; then
  echo "This removes Common Tone from this Mac."
  echo "Live Sets that use it will show gaps until you install it again."
  echo "Your own presets and settings stay in ~/Library/Application Support/Common Tone."
  printf 'Remove it? Type yes and press Return: '
  read -r answer
  case $answer in [Yy] | [Yy][Ee][Ss]) ;; *) echo "Nothing was changed."; exit 0 ;; esac
fi
if [ -z "$root" ] && [ "$(id -u)" != 0 ]; then
  echo "macOS now asks for your password, because the plugins belong to all people who use this Mac."
  exec sudo sh "$0" --yes
fi

# Devices in the User Libraries, each as its owner.
if [ -f "$support/libraries.txt" ]; then
  while IFS=$tab read -r who where; do
    if [ -d "$where" ]; then
      sudo -u "$who" sh "$support/devices.sh" remove "$where"
    else
      echo "The User Library cannot be reached, so the Max for Live devices stay there: $where"
    fi
  done <"$support/libraries.txt"
fi

printf '%s\n' "$table" | while IFS=$tab read -r id kind folder pattern rest; do
  [ -n "$folder" ] && [ -n "$pattern" ] || continue
  [ "$kind" != devices ] || continue
  IFS= # So that a space in a name does not make two names of it.
  for f in "$root$folder"/$pattern; do
    [ -e "$f" ] || continue
    if ours "$f"; then rm -rf "${f:?}"; else echo "Not ours, so it stays: $f"; fi
  done
done
link="$root/usr/local/bin/common-tone"
[ "$(readlink "$link" 2>/dev/null)" != "$apps/common-tone" ] || rm -f "${link:?}"
# By name, because somebody may have put files of their own next to ours.
printf '%s\n' "$papers" | while IFS= read -r f; do rm -f "$apps/${f:?}"; done
if [ -f "$support/devices.txt" ]; then
  while IFS= read -r f; do rm -f "$apps/Max for Live/${f:?}"; done <"$support/devices.txt"
fi
rm -f "${apps:?}/Uninstall Common Tone.command"
find "$apps" -name .DS_Store -exec rm -f {} + 2>/dev/null
find "$apps" -depth -mindepth 1 -type d -empty -exec rmdir {} \; 2>/dev/null
rmdir "$apps" 2>/dev/null || [ ! -d "$apps" ] || echo "There are other files in $apps, so the folder stays."
if [ -z "$root" ]; then
  for p in $(pkgutil --pkgs | grep "^org\.common-tone\.pkg\."); do
    pkgutil --forget "$p" >/dev/null
  done
fi
rm -f "${support:?}/libraries.txt" "${support:?}/devices.txt" "${support:?}/parts.sh" "${support:?}/person.sh" "${support:?}/devices.sh" "${support:?}/uninstall.sh"
rmdir "$support" 2>/dev/null
echo "Common Tone has been removed."
