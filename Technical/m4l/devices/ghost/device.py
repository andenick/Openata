from builder.host import meter
from builder import Choice, Device, Float, Int, Page

DEVICE = Device(
    name="Ghost", type="midi_transformation", family="Midi",
    summary="Adds quiet ghost notes, flams and rolls to one drum. Unlike Ornament, it reads the whole beat first: it leaves room for the kick and the main hits, and plays with the clip's own swing.",
    params=[
        Float("ghosts", "Ghosts", "Share of the free 1/16 steps in each bar that get a quiet note. The best places fill first.", 0, 100, 25, "%"),
        Float("level", "Level", "Velocity of the added notes compared with the drum's main hits.", 5, 80, 35, "%"),
        Float("flams", "Flams", "Share of the main hits that get a quick grace note just before them. The loudest hits get theirs first.", 0, 100, 25, "%"),
        Choice("roll", "Roll", "Length of a rising roll that leads into the next phrase.", ("Off", "1/8", "1/4", "1/2", "1 Bar"), 0),
        Choice("every", "Roll Every", "Phrase length: how often a Roll comes. If the selection is shorter, the Roll comes at its end.", ("1 Bar", "2 Bars", "4 Bars", "8 Bars"), 2, short="Every"),
        Int("pad", "Drum", "The pad that gets the notes. D1 is the snare in most Drum Racks. If it is not in the selection, the pad that plays most on beats 2 and 4 is used.", 0, 127, 38, "note", short="Drum"),
        Float("vary", "Vary", "At 0 every bar gets the same ghost notes and flams if it has the same hits. Higher makes the bars differ.", 0, 100, 20, "%"),
        Int("seed", "Seed", "Picks other places and velocities. The same Seed always gives the same part. 0 follows Live's seed.", 0, 127, 1),
        Float("gap", "Flam Gap", "Time between the grace note and its main hit, as a share of a 1/16 note. Higher sounds looser.", 5, 50, 22, "%"),
        Choice("speed", "Roll Speed", "Distance between the notes of a Roll. T is triplet.", ("1/16", "1/16T", "1/32", "1/32T"), 2, short="Speed"),
    ],
    groups=[Page("Ghosts", ["ghosts", "level", "pad", "vary", "seed"]), Page("Flam & Roll", ["flams", "gap", "roll", "every", "speed"])],
    macros=["ghosts", "level", "flams", "roll", "every", "pad", "vary", "seed"],
    script="logic.js", hero="hero.js",
)

meter(DEVICE)
