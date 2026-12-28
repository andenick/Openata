"""Add subtype checks to the separate Openata build only. Reject missing insertion points."""
from pathlib import Path

HELPER = Path(__file__).with_name('clip_type.js').read_text(encoding='utf8')
BRIDGE = '''
function requireNotesClip(clip, created) {
  if (!/\\bmidi_clip_type\\b/.test(clip.info || "")) return;
  var kind;
  try { kind = one(clip, "midi_clip_type"); } catch (e) { kind = null; }
  if (kind === undefined || !notesClip(kind))
    refuse("unsupported_clip", (created ? "Live created an empty clip. " : "") +
      "Use a MIDI Notes clip. For a Step Sequencer clip, convert a duplicate to MIDI Notes first. Unknown clip types also require review.");
}
'''
TOOL = '''
  if (!notesClip(ctx.midi_clip_type) || (ctx.clip && !notesClip(ctx.clip.midi_clip_type))) {
    // Exactly one synchronous reply, even on a generator. Do not tidy or replace these notes.
    outlet(0, "dictionary", name);
    return;
  }
'''


def insert(source, marker, code):
    if source.count(marker) != 1:
        raise ValueError(f'Clip guard cannot identify {marker}')
    return source.replace(marker, marker+code)


def guarded(device):
    if not (device.tool or device.slug == 'bridge'):
        return device
    original = device.javascript

    def javascript(kind):
        source = original(kind)
        if kind != 'script':
            return source
        if device.tool:
            return insert(source, 'function notes(name) {', TOOL) + HELPER
        for fn in ('readNotes(c)', 'put(c, list)', 'takeOut(c, list)'):
            source = insert(source, f'function {fn} {{', ' requireNotesClip(c);')
        source = insert(source, 'if (!exists(o)) refuse("not_landed", "Live did not make the clip.");',
                        '\n      requireNotesClip(o, true);')
        return source + HELPER + BRIDGE

    device.javascript = javascript
    return device
