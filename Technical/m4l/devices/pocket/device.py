from builder.host import meter
from builder import Choice, Device, Float, Int, Page

DEVICE = Device(
    name="Pocket", type="midi_transformation", family="Midi",
    summary="Gives selected notes a player's timing and touch: swing, lean, drifting looseness, accents and strummed chords.",
    params=[
        Float("swing", "Swing", "Where the off-beat falls: 50 is straight, 67 is triplet swing, 75 is dotted.", 50, 75, 56, "%"),
        Choice("pair", "Swing Grid", "The note length that swings.", ("1/16", "1/8"), 0, short="Grid"),
        Float("lean", "Lean", "Plays everything early (below 0) or late (above 0), as a share of a 1/16 note.", -50, 50, 0, "%"),
        Float("loose", "Loose", "Random timing that drifts like a player's, instead of jumping from note to note. Chords move together.", 0, 100, 25, "%"),
        Int("seed", "Seed", "Picks another performance. The same Seed always plays the same way. 0 follows Live's seed.", 0, 127, 1),
        Float("accent", "Accent", "Raises beats and lowers the notes between them.", 0, 100, 25, "%"),
        Float("touch", "Touch", "Random velocity that drifts from note to note.", 0, 100, 25, "%"),
        Float("strum", "Strum", "Spreads chords: above 0 from the lowest note up, below 0 from the highest down.", -100, 100, 0, "%"),
        Float("length", "Length", "Scales note lengths. A repeated note never overlaps itself.", 10, 200, 100, "%"),
    ],
    groups=[Page("Time", ["swing", "pair", "lean", "loose", "seed"]), Page("Touch", ["accent", "touch", "strum", "length"])],
    macros=["swing", "lean", "loose", "seed", "accent", "touch", "strum", "length"],
    script="logic.js", hero="hero.js",
)

meter(DEVICE)
