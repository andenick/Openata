from builder.host import timing
from builder import Choice, Device, Float, Group, Int, Toggle

DEVICE = Device(
    name="Ripple", type="midi_effect", family="Midi",
    summary="Echoes notes instead of sound, and lets the echoes climb through Live's scale, turn back, bounce closer together and drop out by chance. One played note becomes a small figure; Live's Note Echo repeats with one fixed interval and even spacing.",
    params=[
        Choice("time", "Time", "Time between echoes, in step with Live's tempo. Free uses Free Time. T is triplet, D is dotted.", ("Free", "1/32", "1/16T", "1/16", "1/8T", "1/8", "1/4T", "1/8D", "1/4", "1/4D", "1/2"), 7),
        Float("free", "Free Time", "Time between echoes when Time is Free.", 20, 2000, 300, "ms", curve=2, short="Free Time"),
        Int("repeats", "Repeats", "Number of echoes after each note.", 0, 16, 5),
        Float("bounce", "Bounce", "Below 0 the echoes come closer together like a falling ball, above 0 they spread out, 0 keeps them even.", -100, 100, 0, "%"),
        Int("step", "Pitch Step", "How far each echo moves from the one before, up or down. 0 repeats the note.", -12, 12, 2, short="Step"),
        Choice("unit", "Step Unit", "Scale counts Pitch Step in notes of the scale chosen in Live. Semitones ignores the scale.", ("Scale", "Semitones"), 0, short="Unit"),
        Int("turn", "Turn After", "After this many echoes the pitch turns round and walks back, then sets out again.", 1, 16, 3, "echoes", short="Turn"),
        Float("feedback", "Feedback", "Velocity of each echo compared with the one before. 100 keeps them equal, more lets them grow.", 10, 120, 80, "%", short="Feedback"),
        Int("accent", "Accent Every", "Every echo of this number is as loud as the note you played. 0 turns accents off.", 0, 8, 0, short="Accent"),
        Float("chance", "Chance", "How often an echo plays. The same Seed leaves out the same echoes each time Live starts to play.", 0, 100, 100, "%"),
        Int("seed", "Seed", "Picks which echoes Chance leaves out.", 0, 127, 1),
        Choice("length", "Echo Length", "As Played holds each echo as long as you held the note. The others are shares of the time to the next echo.", ("As Played", "Quarter", "Half", "Full"), 0, short="Length"),
        Toggle("dry", "Dry", "On: the note you play is heard too. Off: only its echoes.", 1),
    ],
    groups=[Group("Time", ["repeats", "bounce", "free", "time"]), Group("Pitch", ["step", "turn", "unit"]), Group("Touch", ["feedback", "accent", "chance", "seed", "length", "dry"])],
    macros=["time", "repeats", "step", "turn", "feedback", "bounce", "chance", "length"],
    banks=[("More", ["free", "unit", "accent", "seed", "dry"])],
    script="logic.js", hero="hero.js", clock="8n",
)

timing(DEVICE)
