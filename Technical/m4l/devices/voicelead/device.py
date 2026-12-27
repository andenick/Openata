from builder import Choice, Device, Int, Page, Toggle

DEVICE = Device(
    name="Voicelead", type="midi_transformation", family="Midi",
    summary="Re-voices a whole chord progression by octaves so that its voices move as few semitones as possible. Live's Stacks and Chord place each chord on its own; this one weighs all chords of three or more notes together and leaves other notes alone.",
    params=[
        Choice("bass", "Bass", "Stay keeps the lowest note where it is. Same lets it change octave but stay lowest. Free lets any note be lowest. Auto means Stay if the lowest note lies an octave or more below the others, else Free.", ("Auto", "Stay", "Same", "Free"), 0),
        Toggle("top", "Keep Top", "Keeps the highest note of every chord where it is, for chords that carry a tune.", 0),
        Choice("voices", "Voices", "How many notes every chord gets. Extra notes double what moves least. Missing notes drop the fifth first.", ("As Written", "3", "4", "5", "6"), 0),
        Int("gap", "Smallest Gap", "The least distance between neighbouring voices. 1 allows clusters, 5 opens the chords.", 1, 9, 1, "st", short="Gap"),
        Int("widest", "Widest Chord", "The most distance from the lowest to the highest moving voice. Less keeps chords compact.", 7, 48, 24, "st", short="Widest"),
        Choice("parallels", "Parallels", "Avoid keeps two voices from moving together in fifths or octaves, if there is another way.", ("Allow", "Avoid"), 0),
        Int("low", "Low", "Moving voices never go below this note.", 0, 84, 36, "note"),
        Int("high", "High", "Moving voices never go above this note.", 48, 127, 84, "note"),
        Toggle("loop", "Loop", "Also counts the step from the last chord back to the first, so that a looping clip closes smoothly.", 1),
    ],
    groups=[Page("Voices", ["bass", "top", "voices"]), Page("Space", ["gap", "widest", "parallels"]), Page("Range", ["low", "high", "loop"])],
    macros=["bass", "top", "gap", "widest", "voices", "parallels", "low", "high"],
    script="logic.js", hero="hero.js",
)
