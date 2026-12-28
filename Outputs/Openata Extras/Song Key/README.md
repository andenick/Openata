# Openata Song Key

Drag **Openata Song Key.amxd** onto a MIDI track before the instrument. Live 12.2 or later with Max for Live is required. This standalone MIDI effect leaves the Set's scale, clips and track routing untouched.

- **Live** follows the Set's root and scale. With scale mode off or a missing key, notes pass through unchanged.
- **Manual** uses the Root and Scale menus. Choose **Snap** to move notes to the nearest, next lower or next higher scale tone. Ties go down. At either end of the keyboard the closest playable scale tone wins. **Shift** transposes before snapping. **Through** skips both steps.
- To play several tracks in the same key, turn **Share** on in one Live or Manual instance. Set **Source** to **Shared** on the others. Each track still has its own Shift and Snap controls. Use one sender per Max process. The header shows the connection, selected notes and last played pitch.

A note keeps its destination until release. Two keys on one MIDI channel that reach the same note sound together as a single held note. Repeated presses release in order. Separate channels stay separate. Polyphonic pressure follows the mapped pitch. Pitch bend, channel pressure and controllers keep their original channels. The device processes MIDI channel messages only.

## Max connection

The Max message address is `openata.songkey.v1`. Listen with `r openata.songkey.v1`. Send `request` to `s openata.songkey.v1` to ask the sender for its current scale. A reply is `songkey root enabled intervals...` with a root from 0 to 11, a 0 or 1 switch and ascending semitones relative to the root. For example, D major sends `songkey 2 1 0 2 4 5 7 9 11`. The sender emits `keygone` when sharing ends. Sharing uses Max's named message space. Other applications and native plug-in key settings remain independent.

## Testing

This device has automated patch tests. Live and Push checks are pending. Hold two pads while changing the key, release both, then disable the sender and check that a receiving track returns to Through. Check pressure on separate channels. Use the Editable folder for Max editing and keep its files together.

From the repository root, run `python3 -B Technical/m4l/extras/song_key/build.py`, then `node --test Technical/m4l/extras/song_key/song_key.test.mjs`.
