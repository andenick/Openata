from builder.host import timing
from builder import Choice, Device, Float, Group, Int

DEVICE = Device(
    name="Hocket", type="midi_effect", family="Midi",
    summary="Deals your notes out to 2 to 6 parts, so one line jumps between registers, or between instruments with one copy per Rack chain. Round Robin only takes turns; this also deals by pitch, loudness, step or chance, and repeats exactly.",
    params=[
        Choice("rule", "Rule", "How a note finds its part. Order: parts take turns. Chance: drawn at random. Pitch: low to high. Loudness: soft to loud. Step: by its 1/16 step in the bar while Live plays, otherwise as Order.", ("Order", "Chance", "Pitch", "Loudness", "Step"), 0),
        Choice("turn", "Turn", "The way through the parts for Order and Step. Shuffle deals every round in a new order, with each part once.", ("Up", "Down", "Bounce", "Shuffle"), 0),
        Int("parts", "Parts", "How many parts share the notes.", 2, 6, 3),
        Int("run", "Run", "How many notes in a row a part gets before the next one. In Step it counts 1/16 steps. Pitch and Loudness ignore it.", 1, 8, 1),
        Choice("part", "Play", "All plays every part. Part 1 to 6 plays only that one: put copies with the same settings in the chains of a Rack, one per instrument. A part above Parts is silent.", ("All", "Part 1", "Part 2", "Part 3", "Part 4", "Part 5", "Part 6"), 0),
        Int("spread", "Spread", "Distance between neighbouring parts when Play is All. Above 0 later parts are higher. At 0 or with a single part, notes keep their pitch.", -24, 24, 12, "st"),
        Float("depth", "Depth", "Above 0 later parts are softer, below 0 earlier ones are. At 0 all are as loud as played.", -100, 100, 25, "%"),
        Float("ring", "Ring", "Lets a note sound on after its key is up, but only until its part gets the next note.", 0, 4000, 0, "ms", curve=2),
        Float("double", "Double", "Chance that a note also goes to the following part.", 0, 100, 0, "%"),
        Float("favour", "Favour", "For Chance: above 0 later parts get more notes, below 0 earlier ones. At 0 all are equally likely.", -100, 100, 0, "%"),
        Int("middle", "Middle", "For Pitch: the note in the middle of all parts.", 0, 127, 60, "note"),
        Int("band", "Band", "For Pitch: how much of the keyboard each part covers. The outer parts also take everything beyond.", 1, 24, 5, "st"),
        Choice("restart", "Restart", "Starts dealing again from the first part after this many bars. It always restarts when Live starts, or after 2 seconds of rest when Live is stopped.", ("Off", "1 Bar", "2 Bars", "4 Bars", "8 Bars"), 3),
        Int("seed", "Seed", "Picks another deal for Chance, Shuffle and Double. The same Seed always deals the same way.", 1, 127, 1, small=True),
    ],
    groups=[Group("Deal", ["parts", "run", "rule", "turn"]), Group("Parts", ["spread", "ring", "double", "depth", "part"]), Group("Bias", ["favour", "middle", "band"]), Group("Repeat", ["restart", "seed"])],
    macros=["rule", "turn", "parts", "run", "part", "spread", "ring", "double"],
    script="logic.js", hero="hero.js", clock="16n", host_meter=True,
)

timing(DEVICE)
