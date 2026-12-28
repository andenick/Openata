from builder import Choice, Device, Group, Int, Toggle


def connect(patch):
    # A bus is a pair of Max send/receive objects. Prefix incoming data so that
    # arbitrary named messages can never reach the device's other functions.
    address = "openata.songkey.v1"
    patch.line(patch.logic, 3, patch.add("s " + address, 480, 685, 1, 0, w=166))
    patch.chain(patch.add("r " + address, 480, 570, 0, 1, w=166),
                patch.add("prepend bus", 480, 610), patch.logic)
    playing = patch.add("prepend playing", 640, 340)
    patch.observe("is_playing", playing, 640)
    patch.line(playing, 0, patch.logic)


DEVICE = Device(
    name="Openata Song Key", type="midi_effect", family="Midi",
    summary="Read the Set's scale, choose a key by hand or follow another Song Key. Move incoming notes to the scale while keeping their channels, pressure and releases.",
    params=[
        Choice("source", "Source", "Live reads the Set. Manual uses Root and Scale. Shared follows another Song Key with Share on.",
               ("Live", "Manual", "Shared"), 0),
        Choice("root", "Root", "Choose the first note of the scale in Manual mode.",
               ("C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"), 0),
        Choice("scale", "Scale", "Choose a scale when Source is Manual.",
               ("Major", "Minor", "Dorian", "Phrygian", "Lydian", "Mixolydian", "Harm minor", "Major pent", "Minor pent", "Chromatic"), 0),
        Choice("snap", "Snap", "Nearest favours the lower note on a tie. Through leaves pitches unchanged and keeps sharing the key.",
               ("Nearest", "Down", "Up", "Through"), 0),
        Int("shift", "Shift", "Transpose in semitones before snapping. Through skips this step.", -12, 12, 0, "st"),
        Toggle("share", "Share", "Send the current key to other Song Key devices. Choose one sender per Set. Shared never sends its key back.", 0),
    ],
    groups=[Group("Key", ["source", "root", "scale"]), Group("Play", ["snap", "shift", "share"])],
    macros=["source", "root", "scale", "snap", "shift", "share"],
    raw=True, script="logic.js", hero="hero.js", hero_size=220, wiring=connect,
)
