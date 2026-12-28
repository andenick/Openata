// Live 12 does not expose a clip subtype. With an explicit subtype, accept only a
// named MIDI Notes clip. Numeric beta enum values need verification on the host.
function notesClip(type) {
  return type === undefined || /^(?:midi[ _-]?)?notes$/i.test(String(type).trim());
}
