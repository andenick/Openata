from builder import Choice, Device, Float, Int, Page, Toggle

DEVICE = Device(
    name="Doctor", type="midi_transformation", family="Midi",
    summary="Examines the selected notes, says what is wrong and repairs it: overlaps, stuck and tiny notes, chords no hand can reach, notes outside the scale. Healthy notes are never touched, unlike with Live's Quantize or Fit to Scale.",
    params=[
        Choice("treat", "Treat", "What happens to a note with a problem. Mute silences it, so that you find it in the clip. Report changes nothing and only counts.", ("Repair", "Mute", "Report"), 0),
        Choice("overlap", "Overlaps", "Same Note ends a note before its own pitch starts again. Line also ends every note when the next one starts, which cleans up bass and lead lines but removes glides.", ("Off", "Same Note", "Line"), 1),
        Choice("scale", "Off Scale", "Moves notes outside the scale to the nearest free note inside. Live uses the clip's scale and does nothing while that is off. Guess finds the key from the notes. Use Off for drums.", ("Off", "Live", "Guess"), 1),
        Float("longest", "Longest Note", "A note longer than this, and four times longer than is typical here, counts as stuck and is cut to the typical length.", 1, 64, 8, "beats", curve=2, short="Longest"),
        Float("shortest", "Shortest Note", "Shorter notes are lengthened to this, as far as there is room. 0 accepts any length.", 0, 0.5, 0.04, "beats", curve=2, short="Shortest"),
        Toggle("passing", "Keep Passing", "Accepts a short note outside the scale if it steps between two neighbours inside it.", 1, short="Passing"),
        Choice("hands", "Hands", "Folds chord notes by octaves until this many hands can reach them. Off accepts any chord.", ("Off", "One", "Two"), 2),
        Int("reach", "Reach", "The widest distance one hand can span when Hands is One or Two. 12 is an octave.", 12, 24, 14, "st"),
    ],
    groups=[Page("Main", ["treat", "overlap", "scale"]), Page("Length", ["longest", "shortest"]), Page("Pitch", ["passing", "hands", "reach"])],
    macros=["treat", "overlap", "scale", "hands", "longest", "shortest", "passing", "reach"],
    script="logic.js", hero="hero.js",
)
