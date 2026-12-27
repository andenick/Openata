from builder import Choice, Device, Int, Page

SCALES = ("Major", "Minor", "Dorian", "Phrygian", "Lydian", "Mixolydian", "Locrian", "Harm. Minor", "Mel. Minor", "Major Penta", "Minor Penta", "Blues", "Whole Tone", "Diminished")
NOTES = ("C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B")

DEVICE = Device(
    name="Remap", type="midi_transformation", family="Midi",
    summary="Moves notes into another scale or key and keeps their job: the third stays the third. Major turns minor at once. Live's Fit to Scale only pushes each note to the nearest one, which can merge steps and flatten a tune.",
    params=[
        Choice("to_scale", "To Scale", "The scale the notes move to. Flip turns major into minor and minor into major. Live follows the clip's scale and root, and changes nothing while that is off.", ("Flip", "Live") + SCALES, 0),
        Choice("to_root", "To Root", "The root the notes move to. Same keeps the root. Not used when To Scale is Live.", ("Same",) + NOTES, 0),
        Choice("from_scale", "From Scale", "The scale the notes are in now. Guess finds major or minor and the root from the notes. Live takes both from the clip.", ("Guess", "Live") + SCALES, 0),
        Choice("from_root", "From Root", "The root the notes have now. Only used when From Scale names a scale.", NOTES, 0),
        Choice("rule", "Rule", "Matters if the scales differ in size. Degree keeps the root and fifth in place and skips or joins steps. Step keeps a run a run, so the tune may widen or narrow.", ("Degree", "Step"), 0),
        Choice("between", "Between", "What happens to notes outside the old scale. Follow keeps them between the same two neighbours. Snap puts them on the nearer one. Mute silences them.", ("Follow", "Snap", "Mute"), 0),
        Choice("way", "Direction", "Which way the notes go when the root changes. Nearest moves by at most six semitones.", ("Nearest", "Up", "Down"), 0),
        Int("leave", "Leave First", "Leaves this many beats at the start as they are, so that the key changes on the way.", 0, 64, 0, "beats", short="Leave"),
    ],
    groups=[Page("Scales", ["to_scale", "to_root", "from_scale", "from_root"]), Page("Rules", ["leave", "between", "rule", "way"])],
    macros=["to_scale", "to_root", "leave", "between", "from_scale", "from_root", "rule", "way"],
    script="logic.js", hero="hero.js",
)
