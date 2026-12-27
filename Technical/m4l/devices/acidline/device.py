from builder import Choice, Device, Float, Int, Page

DEVICE = Device(
    name="Acidline", type="midi_generator", family="Midi",
    summary="Writes bass lines in the key of the Set with accents and real slides. Each knob adds or removes its own share, so the notes you like stay while you shape the line.",
    params=[
        Float("density", "Density", "Share of steps that play. Turning it up adds notes between those already there. 0 leaves only the first note.", 0, 100, 75, "%"),
        Float("slide", "Slide", "Share of neighbouring notes that are joined. The notes overlap, so a mono synth with legato glide slides between them.", 0, 100, 35, "%"),
        Float("accent", "Accent", "Share of notes that are played hard. Notes after a gap or a slide are chosen first.", 0, 100, 30, "%"),
        Int("seed", "Seed", "Picks another line. The same Seed always gives the same line. 0 follows the seed Live supplies, from Live 12.1.5.", 0, 127, 1),
        Float("colour", "Colour", "How many steps leave the home note for the seed's two or three other notes of the scale. 0 is a one-note line.", 0, 100, 50, "%"),
        Float("jumps", "Jumps", "How many steps leap an octave, mostly up. 0 keeps the line within one octave.", 0, 100, 25, "%"),
        Int("root", "Root", "The home note. When Scale is Live and the clip has a scale, the nearest root of that scale is used instead.", 24, 72, 36, "note"),
        Choice("scale", "Scale", "Notes the line may use. Live follows the clip's scale and key, or Minor on Root when the clip has none.", ("Live", "Minor", "Phrygian", "Dorian", "Blues", "Pentatonic", "Chromatic"), 0),
        Int("steps", "Steps", "Length of the line before it repeats. 16 is one bar of 1/16 steps; 12 or 15 drifts against the beat.", 1, 32, 16, "steps"),
        Choice("step", "Step Length", "Length of one step. Grid follows the clip's grid. T is triplet.", ("Grid", "1/32", "1/16T", "1/16", "1/8T", "1/8", "1/4"), 3, short="Step"),
        Float("swing", "Swing", "Where every second step falls: 50 is straight, 67 is triplet swing, 75 is dotted.", 50, 75, 50, "%"),
        Int("turn", "Turn", "Moves the line later by this many steps, within its own length.", 0, 31, 0, "steps"),
        Float("vary", "Vary", "Share of steps that change in every second repeat, mostly near its end. Needs a selection longer than Steps.", 0, 100, 25, "%"),
        Float("gate", "Gate", "Length of notes that do not slide, compared with one step. At 100 they touch but never overlap.", 5, 100, 55, "%"),
        Int("level", "Velocity", "Velocity of notes without an accent. Accents are 45 higher, up to 127.", 20, 100, 75),
    ],
    groups=[Page("Line", ["density", "slide", "accent", "seed"]), Page("Pitch", ["colour", "jumps", "root", "scale"]),
            Page("Time", ["steps", "step", "swing", "turn"]), Page("Play", ["vary", "gate", "level"])],
    macros=["density", "slide", "accent", "colour", "jumps", "vary", "root", "seed"],
    script="logic.js", hero="hero.js",
)
