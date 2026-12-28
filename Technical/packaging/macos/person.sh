# For the package's scripts, which run as administrator: who is at the Mac, and how to do things as
# that person. A person's own files must never be written by the administrator.
person=$(stat -f %Su /dev/console 2>/dev/null || true)
case $person in '' | root | loginwindow | _*) person=${SUDO_USER:-} ;; esac
home=
[ -z "$person" ] || home=$(dscl . -read "/Users/$person" NFSHomeDirectory 2>/dev/null | sed 's/^[^:]*: *//')

as_person() { sudo -u "$person" env HOME="$home" "$@"; }

# Windows and questions need the person's own session.
ask_person() { launchctl asuser "$(id -u "$person")" sudo -u "$person" osascript "$@"; }

# Apple's `installer` command sets this. Then there is nobody to ask.
silent() { [ -n "${COMMAND_LINE_INSTALL:-}" ]; }

# Whether something with a name like ours really is ours. A bundle says so in its identifier.
ours() (
  IFS=' '
  case ${1##*/} in CommonTone* | "Common Tone "* | common-tone*) ;; *) return 1 ;; esac
  [ -d "$1" ] || return 0
  id=$(PATH=$PATH:/usr/libexec PlistBuddy -c 'Print :CFBundleIdentifier' "$1/Contents/Info.plist" 2>/dev/null) || return 1
  for i in $identifiers; do
    case $id in "$i"*) return 0 ;; esac
  done
  return 1
)
