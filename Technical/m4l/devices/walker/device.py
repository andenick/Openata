from builder.host import meter
from builder import Choice, Device, Float, Int, Page

KEYS = ("Live", "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B")

DEVICE = Device(
    name="Walker", type="midi_generator", family="Midi",
    summary="Writes a walking bass that knows where it is going: roots on the chord changes, and the note before each change leads into the next root. It reads the chords you select, or walks through its own changes.",
    params=[
        Float("chromatic", "Chromatic", "How the line slips into the next root. 0 uses notes of the scale, 100 half steps from outside it.", 0, 100, 50, "%"),
        Float("leaps", "Leaps", "0 walks by step wherever it can. More brings in chord notes, fifths and octaves.", 0, 100, 30, "%"),
        Float("skips", "Skips", "Chance of a short, soft extra note between two steps.", 0, 100, 12, "%"),
        Int("seed", "Seed", "Picks another line over the same chords. The same Seed always gives the same line. 0 follows the seed Live supplies, from Live 12.1.5.", 0, 127, 2),
        Choice("source", "Chords From", "Auto reads the chords from the notes you selected, if there are any, and otherwise plays Changes. Changes ignores the selected notes.", ("Auto", "Changes"), 0, short="From"),
        Choice("changes", "Changes", "The chords to walk through when none are read from the clip. They follow the key and scale of the clip, but i VII VI V is always minor. Fifths visits all seven chords of the key.", ("I vi ii V", "ii V I", "I V vi IV", "i VII VI V", "Fifths", "Blues", "One chord"), 0),
        Choice("pace", "Chord Length", "Length of one chord of Changes. Fit takes one bar, or half a bar if the selected time is too short for all of them.", ("Fit", "1/2", "1 bar", "2 bars"), 0, short="Pace"),
        Choice("key", "Key", "The home note of Changes. Live follows the root of the clip's scale.", KEYS, 0),
        Choice("step", "Step Length", "Length of one step of the walk. 1/2 is a relaxed two-feel, 1/8 a running line.", ("1/2", "1/4", "1/8"), 1, short="Step"),
        Float("swing", "Swing", "Where notes between the beats fall: 50 is straight, 67 is triplet swing, 75 is dotted.", 50, 75, 64, "%"),
        Float("gate", "Gate", "Note length compared with the space until the next note.", 10, 100, 88, "%"),
        Float("accent", "Backbeat", "Makes beats 2 and 4 louder than 1 and 3.", 0, 100, 40, "%"),
        Int("low", "Lowest Note", "The line never goes below this note. E0 is the lowest string of a bass.", 12, 72, 28, "note", short="Low"),
        Int("high", "Highest Note", "The line never goes above this note, but it always has at least one octave to move in.", 24, 96, 52, "note", short="High"),
        Int("level", "Velocity", "Velocity in the middle, before Backbeat.", 1, 127, 92),
    ],
    groups=[Page("Line", ["chromatic", "leaps", "skips", "seed"]), Page("Roots", ["source", "changes", "pace", "key"]),
            Page("Feel", ["step", "swing", "gate", "accent"]), Page("Range", ["low", "high", "level"])],
    macros=["chromatic", "leaps", "skips", "swing", "changes", "low", "step", "seed"],
    script="logic.js", hero="hero.js",
)

meter(DEVICE)
