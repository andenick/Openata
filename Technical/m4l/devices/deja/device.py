from builder.host import timing
from builder import Choice, Device, Float, Group, Int, Toggle

DEVICE = Device(
    name="Deja", type="midi_effect", family="Midi",
    summary="Plays a random melody in time with Live and lets one control decide how much of it repeats: from always new to a fixed loop. Live's Random and Arpeggiator forget each note; this keeps the ones that make a tune.",
    params=[
        Float("lock", "Loop Lock", "How much of the melody returns on each pass. 100 repeats the loop exactly, 0 plays new notes every time.", 0, 100, 80, "%", short="Lock"),
        Int("length", "Loop Length", "Steps before the melody comes round again.", 1, 32, 8, "steps", short="Length"),
        Choice("rate", "Rate", "Length of one step. T is triplet, D is dotted.", ("1/4", "1/8D", "1/8", "1/8T", "1/16", "1/16T", "1/32"), 4),
        Int("seed", "Seed", "Picks another melody. The same Seed always gives the same loop.", 0, 127, 57),
        Toggle("evolve", "Evolve", "On: a new note stays in the loop, so the melody wanders until Loop Lock is 100. Off: the loop returns to the melody of Seed. A melody found with Evolve is not saved in the Set.", 0),
        Float("density", "Density", "Share of steps that play. Turning it up adds notes and leaves the others as they are.", 0, 100, 75, "%"),
        Float("spread", "Spread", "Furthest distance of a note from Centre, up and down. 0 repeats one note.", 0, 24, 12, "st"),
        Float("bias", "Bias", "Where in the spread most notes fall: below 0 low, above 0 high.", -100, 100, 20, "%"),
        Int("root", "Centre", "The note the melody moves around. The last key you play takes its place until Centre is turned.", 24, 96, 60, "note"),
        Choice("tones", "Scale", "Scale for Scale Pull. Live Set follows the scale chosen in Live. The others start on the centre note.", ("Live Set", "Major", "Minor", "Dorian", "Major 5", "Minor 5", "Blues"), 0),
        Float("pull", "Scale Pull", "Share of notes moved to the nearest note of Scale. 0 leaves all twelve notes in play.", 0, 100, 100, "%", short="Pull"),
        Float("gate", "Gate", "Note length compared with one step. Above 100 a note runs into the next one.", 5, 200, 70, "%"),
        Float("swing", "Swing", "Where every second step falls: 50 is straight, 67 is triplet swing.", 50, 75, 50, "%"),
        Int("level", "Velocity", "Velocity of the loudest notes.", 1, 127, 104),
        Float("vary", "Vary", "How much softer some notes are than Velocity. Each step of the loop keeps its own loudness.", 0, 100, 40, "%"),
        Choice("play", "Play", "Always: runs with Live's transport, and keys move the centre. While Held: only sounds while you hold a key. With Live stopped, a held key always plays it.", ("Always", "While Held"), 0),
    ],
    groups=[Group("Loop", ["lock", "length", "seed", "rate", "evolve"]), Group("Notes", ["density", "spread", "bias", "root", "pull", "tones"]), Group("Touch", ["gate", "swing", "level", "vary", "play"])],
    macros=["lock", "length", "density", "spread", "bias", "rate", "gate", "seed"],
    banks=[("Notes", ["root", "tones", "pull", "evolve", "play", "swing", "level", "vary"])],
    script="logic.js", hero="hero.js", clock="64n",
)

timing(DEVICE)
