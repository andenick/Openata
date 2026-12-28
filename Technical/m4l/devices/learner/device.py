from builder.host import meter
from builder import Choice, Device, Float, Int, Page

DEVICE = Device(
    name="Learner", type="midi_transformation", family="Midi",
    summary="Learns how the selected notes move and writes new ones in the same style, from as few as eight notes. No Live tool learns from your clip, and a limit keeps Learner from copying it.",
    params=[
        Float("novelty", "Novelty", "How readily it leaves the learned paths. Low stays close to moves heard in the clip, high makes new ones.", 0, 100, 40, "%"),
        Int("memory", "Memory", "How many notes back it looks before it chooses the next. Higher keeps longer figures together.", 1, 6, 3, "notes"),
        Int("copies", "Copy Limit", "The longest run of notes in a row that may match the clip in both pitch and rhythm. Lower is further from the original. For drum loops try 8 or more.", 2, 16, 4, "notes", short="Copy Max"),
        Float("keep", "Keep", "Leaves the first part of the selection as it is and writes the rest as an answer. At 0 everything is new.", 0, 100, 0, "%"),
        Float("density", "Density", "Above 0 it prefers the shorter steps of the clip's rhythm, below 0 the longer ones.", -100, 100, 0, "%"),
        Choice("phrase", "Phrase", "Every second phrase of this length starts like the one before it and then goes its own way, so the line has a form.", ("Off", "1 Bar", "2 Bars", "4 Bars"), 1),
        Choice("ending", "Ending", "Home ends on the root of Live's scale, or on the clip's likely home note if Live's scale is off: long, and first or last. Clips with chords end on their first chord, if a beat is left.", ("Free", "Home"), 1),
        Int("seed", "Seed", "Writes another version. The same Seed always writes the same one. 0 follows Live's seed.", 0, 127, 1),
        Float("link", "Link", "How strongly pitches stick to the places in the bar where the clip has them. At 0 pitch and rhythm are learned apart.", 0, 100, 50, "%"),
        Int("range", "Range", "How far a single-note line may go above and below the clip's own range, in semitones. It stays on Live's scale, or on the clip's note names if Live's scale is off.", 0, 12, 2, "st"),
    ],
    groups=[Page("Learn", ["novelty", "memory", "copies", "link", "range"]), Page("Write", ["keep", "density", "phrase", "ending", "seed"])],
    macros=["novelty", "memory", "copies", "keep", "density", "phrase", "ending", "seed"],
    script="logic.js", hero="hero.js",
)

meter(DEVICE)
