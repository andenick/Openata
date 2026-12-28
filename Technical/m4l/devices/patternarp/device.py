from builder.host import timing
from builder import Choice, Device, Float, Group, Int, Toggle

START = [1, 3, 2, 4, 1, 3, 5, 0, 1, 2, 3, 4, 5, 4, 3, 2]
STEPS = [Int(f"step_{'abcdefghijklmnop'[i]}", f"Step {i + 1}", f"What step {i + 1} plays: 0 rests, 1 to 8 pick a held note counted from the lowest, 9 plays the whole chord. Numbers above the size of the chord go on an octave up.", 0, 9, v) for i, v in enumerate(START)]

DEVICE = Device(
    name="Rungs", type="midi_effect", family="Midi",
    summary="An arpeggiator whose order you write yourself, one encoder for each step, with accents that run in a cycle of their own length. Live's Arpeggiator offers fixed orders; here the pattern fits any chord and drifts against its accents.",
    params=[
        Choice("rate", "Rate", "Length of one step. T is triplet, D is dotted.", ("1/4", "1/8D", "1/8", "1/8T", "1/16", "1/16T", "1/32"), 4),
        Int("length", "Pattern Length", "Number of steps before the pattern starts again.", 1, 16, 8, "steps", short="Length"),
        Int("shift", "Pattern Shift", "Starts the pattern this many steps further on, for another feel from the same steps.", 0, 15, 0, "steps", short="Shift"),
        Int("octaves", "Octaves", "Each pass of the pattern moves up an octave, over this many octaves, then returns.", 1, 4, 1),
        Toggle("latch", "Latch", "On: the chord goes on after you let go, until you play another one. Off: it stops.", 0),
        *STEPS,
        Float("gate", "Gate", "Note length compared with one step. Above 100 a note runs into the next one.", 5, 200, 60, "%"),
        Float("chance", "Chance", "How often a step plays. The same Seed leaves out the same steps.", 0, 100, 100, "%"),
        Int("accent_len", "Accent Length", "Accents one note in this many steps, whatever the length of the pattern. 0 turns accents off.", 0, 16, 3, "steps", short="Accents"),
        Float("accent", "Accent Amount", "How much louder accents are, and how much softer the other notes. 0 keeps the velocity you play.", 0, 100, 50, "%", short="Amount"),
        Float("swing", "Swing", "Where every second step falls: 50 is straight, 67 is triplet swing.", 50, 75, 50, "%"),
        Int("seed", "Seed", "Picks which steps Chance leaves out.", 0, 127, 1),
        Toggle("restart", "Restart", "On: each new chord starts the pattern at its first step. Off: the pattern keeps its place in the song.", 0),
    ],
    groups=[Group("Pattern", ["length", "shift", "octaves", "rate", "latch"]), Group("Steps", [p.id for p in STEPS]), Group("Touch", ["gate", "chance", "accent_len", "accent", "swing", "seed", "restart"])],
    macros=["rate", "length", "shift", "octaves", "accent_len", "gate", "chance", "latch"],
    banks=[("Steps 1-8", [p.id for p in STEPS[:8]]), ("Steps 9-16", [p.id for p in STEPS[8:]]), ("More", ["accent", "swing", "restart", "seed"])],
    script="logic.js", hero="hero.js", clock="64n",
)

timing(DEVICE)
