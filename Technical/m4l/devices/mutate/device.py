from builder.host import meter
from builder import Choice, Device, Float, Int, Page, Toggle

DEVICE = Device(
    name="Mutation", type="midi_transformation", family="Midi",
    summary="Writes a variation of the selected notes that is as close or as far as you dial in. Unlike Recombine, it holds the strong beats and the melody's shape, and turning Distance up only adds changes.",
    params=[
        Float("distance", "Distance", "Share of the free notes that change. Turning it up keeps the changes already made and adds more. 0 gives the original.", 0, 100, 35, "%"),
        Int("reach", "Pitch Reach", "The furthest a changed note moves, in steps of the notes chosen with Notes. 0 leaves pitch alone.", 0, 7, 2, "steps", short="Reach"),
        Float("rhythm", "Rhythm", "Share of the changes that move, split or drop a note instead of changing its pitch. 0 leaves rhythm alone.", 0, 100, 30, "%"),
        Float("density", "Density", "What rhythm changes do: above 0 they split notes into more, below 0 they drop notes, at 0 they mostly move them by one grid step.", -100, 100, 0, "%"),
        Float("touch", "Touch", "How much louder or softer the changed notes get. Unchanged notes keep their velocity.", 0, 100, 25, "%"),
        Choice("anchor", "Anchor", "Notes at the start of each of these spans never change, so the part stays recognisable. If that would hold most of the notes, only the first is held.", ("Off", "1 Bar", "2 Beats", "1 Beat"), 1),
        Toggle("contour", "Keep Shape", "When on, a melody that rose or fell between two notes still does. Repeated notes may move either way.", 1, short="Shape"),
        Choice("notes", "Notes", "Pitches that changed notes may land on. Scale is Live's scale, or the note names in the clip if Live's scale is off. Clip is only the exact notes in the clip, best for drums.", ("Scale", "Clip", "Any"), 0),
        Float("build", "Build", "At 0 the changes are spread evenly. Higher, they gather towards the end of the selection, so a loop starts as written and drifts away.", 0, 100, 0, "%"),
        Int("seed", "Seed", "Picks another variation at the same distance. The same Seed always gives the same one. 0 follows Live's seed.", 0, 127, 1),
    ],
    groups=[Page("Change", ["distance", "reach", "rhythm", "density", "touch"]), Page("Keep", ["anchor", "contour", "notes", "build", "seed"])],
    macros=["distance", "reach", "rhythm", "density", "touch", "anchor", "build", "seed"],
    script="logic.js", hero="hero.js",
)

meter(DEVICE)
