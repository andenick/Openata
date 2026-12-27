from builder import Choice, Device, Int, Page, Toggle

DEVICE = Device(
    name="Motif", type="midi_transformation", family="Midi",
    summary="Takes the opening of the selection as a motif and develops it through the rest: each copy climbs by scale steps and may be inverted, reversed, stretched or shortened. Live's Invert and Reverse turn a clip once; this writes the whole phrase, in key.",
    params=[
        Choice("turn", "Turn", "How copies are varied. Invert turns rises into falls, Reverse plays backwards, Both does both.", ("None", "Invert", "Reverse", "Both"), 1),
        Int("climb", "Climb", "Scale steps each copy starts above the one before, or below with negative values. After an octave it starts over.", -7, 7, 1, "steps"),
        Choice("take", "Motif Length", "How much of the opening is the motif; the notes after it are replaced by copies. Auto takes 1, 2, 4 or more beats, up to the silence after the last note, but at most the first half. All turns, moves and stretches the whole selection once.", ("Auto", "All", "1 Beat", "2 Beats", "4 Beats", "8 Beats"), 0, short="Motif"),
        Choice("when", "Turn Which", "Which copies Turn applies to. Every Other answers each plain statement with a turned one.", ("Every Other", "Every Copy", "Last Copy"), 0, short="Which"),
        Choice("stretch", "Stretch", "Speed of the copies. 2 is twice as long and slow, 1/2 half as long and quick, so that more copies fit.", ("1/2", "2/3", "1", "3/2", "2"), 2),
        Choice("part", "Part", "How much of the motif the copies use. Shorter parts come more often and add drive.", ("Whole", "First Half", "Last Half"), 0),
        Choice("axis", "Invert Around", "The pitch that stays when Turn inverts. Middle keeps the copy between the same lowest and highest note.", ("First Note", "Middle", "Last Note"), 0, short="Around"),
        Toggle("home", "Come Home", "Ends the phrase on the root: moves the very last note to the nearest one, unless it belongs to a chord.", 1),
        Choice("scale", "Steps", "What counts as one step. Scale uses the clip's scale, or the key guessed from the notes while that is off. Semitones keeps exact intervals.", ("Scale", "Semitones"), 0),
    ],
    groups=[Page("Copy", ["turn", "climb", "take"]), Page("Shape", ["when", "stretch", "part"]), Page("Pitch", ["axis", "home", "scale"])],
    macros=["turn", "climb", "take", "stretch", "part", "when", "axis", "home"],
    script="logic.js", hero="hero.js",
)
