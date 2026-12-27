from builder import Choice, Device, Float, Group, Int, Toggle

DEVICE = Device(
    name="One Key", type="midi_effect", family="Midi",
    summary="Plays a chord of the Set's scale from a single key and moves each voice as little as possible to the next chord. Live's Chord adds fixed intervals and Expressive Chords recalls stored sets; this works out every voicing from the one before.",
    params=[
        Int("notes", "Notes", "How many notes a chord has, without the bass: 3 is a triad, 4 adds the seventh, 5 the ninth.", 2, 6, 4),
        Choice("stack", "Stack", "What the chord is built from, always inside the scale.", ("Thirds", "Fourths", "Sus 2", "Sus 4", "Sixth"), 0),
        Choice("voicing", "Voicing", "Smooth moves the voices as little as possible from the last chord. Key on Top harmonises a melody: the chord hangs below the key you play. Root stacks the chord upwards from the key you play.", ("Smooth", "Key on Top", "Root"), 0),
        Choice("bass", "Bass", "Adds the root of the chord as a bass note in this octave: Oct 1 is C1 to B1.", ("Off", "Oct 2", "Oct 1", "Oct 0"), 2),
        Int("centre", "Centre", "The pitch that Smooth voicings stay around. Other voicings ignore it.", 36, 96, 62, "note"),
        Int("width", "Width", "Distance from the lowest to the highest note that Smooth aims for. More sounds more open.", 5, 36, 14, "st"),
        Float("touch", "Touch", "Hard hits add one or two more notes to the chord. More makes it happen at lower velocity. At 0 every hit gives the same chord.", 0, 100, 0, "%"),
        Float("top", "Top", "Brings out the highest note by playing the others softer. At 0 all notes are as loud as the key.", 0, 100, 20, "%"),
        Toggle("tie", "Tie", "On: notes that two overlapping chords share ring on. Off: every chord is struck anew.", 1),
        Choice("scale", "Scale", "Live follows the scale of the Set, which Push also shows. The others start from Key.", ("Live", "Major", "Minor", "Dorian", "Phrygian", "Lydian", "Mixolydian", "Harm Min", "Mel Min"), 0),
        Choice("key", "Key", "The first note of the scale. Ignored when Scale is Live.", ("C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"), 0),
        Choice("outside", "Outside", "What keys outside the scale play. Dominant: a seventh chord that leads to the next scale note above. Nearest: the chord of the closest scale note.", ("Dominant", "Nearest"), 0),
    ],
    groups=[Group("Chord", ["notes", "touch", "stack", "voicing"]), Group("Voices", ["centre", "width", "top", "tie", "bass"]), Group("Scale", ["scale", "key", "outside"])],
    macros=["notes", "stack", "voicing", "bass", "centre", "width", "touch", "tie"],
    script="logic.js", hero="hero.js",
)
