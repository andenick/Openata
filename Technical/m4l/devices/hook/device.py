from builder.host import meter
from builder import Choice, Device, Float, Int, Page

KEYS = ("Live", "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B")

DEVICE = Device(
    name="Hook", type="midi_generator", family="Midi",
    summary="Writes a melody people can sing back: a short motif that returns, a question that stays open and an answer that comes home. Seed and Shape write separate notes; this one writes the form around them.",
    params=[
        Choice("form", "Form", "Order of the parts. The same letter is the same music. ABAC asks with B and answers with C. Whatever its letter, the last part ends at home.", ("ABAC", "AAAB", "AABA", "ABAB"), 0),
        Float("density", "Notes", "How many of the possible places in the motif hold a note.", 5, 100, 55, "%"),
        Float("contrast", "Contrast", "How far part B moves away from A in rhythm and pitch. At 0 only its ending differs.", 0, 100, 35, "%"),
        Int("seed", "Seed", "Picks another melody under the same rules. The same Seed always gives the same notes. 0 follows the seed Live supplies, from Live 12.1.5.", 0, 127, 1),
        Choice("contour", "Contour", "The path of the motif from its first note to its last.", ("Arch", "Valley", "Rise", "Fall", "Wave"), 0),
        Int("range", "Range", "Distance from the lowest to the highest note, in steps of the scale.", 1, 14, 6, "steps"),
        Float("leaps", "Leaps", "0 moves by step. More allows wider jumps, which usually turn back afterwards.", 0, 100, 30, "%"),
        Choice("ending", "Ending", "The note on which the last part ends. Root is the most final, Third and Fifth are softer.", ("Root", "Third", "Fifth"), 0),
        Choice("unit", "Part Length", "Length of one letter of the Form. Fit divides the selected time into four parts, or two if it is shorter than two bars.", ("Fit", "1/2", "1 bar", "2 bars"), 0, short="Part"),
        Choice("step", "Step Length", "The smallest distance between notes. Auto uses 1/8, or 1/16 when parts are shorter than a bar. T is triplet.", ("Auto", "1/8", "1/8T", "1/16"), 0, short="Step"),
        Float("offbeat", "Offbeat", "0 puts notes on the beats first, 100 between them first.", 0, 100, 40, "%"),
        Float("space", "Space", "Silence after each question and answer, as a share of one part.", 0, 75, 25, "%"),
        Float("vary", "Vary", "Changes some notes each time a part returns. At 0 it returns exactly.", 0, 100, 0, "%"),
        Float("gate", "Gate", "Note length compared with the space until the next note.", 10, 100, 80, "%"),
        Float("accent", "Accent", "Makes notes on the beat louder than the others.", 0, 100, 40, "%"),
        Int("level", "Velocity", "Velocity in the middle, before Accent.", 1, 127, 92),
        Choice("key", "Key", "The home note. Live follows the root of the clip's scale.", KEYS, 0),
        Choice("mode", "Scale", "The notes to choose from. Live follows the clip's scale. Major 5 and Minor 5 have five notes and are the easiest to sing.", ("Live", "Major", "Minor", "Major 5", "Minor 5"), 0),
        Int("centre", "Centre Note", "The middle of the range.", 36, 96, 69, "note", short="Centre"),
    ],
    groups=[Page("Form", ["form", "density", "contrast", "seed"]), Page("Line", ["contour", "range", "leaps", "ending"]), Page("Beat", ["offbeat", "step", "unit", "space"]),
            Page("Play", ["gate", "accent", "level", "vary"]), Page("Key", ["key", "mode", "centre"])],
    macros=["density", "contour", "range", "leaps", "offbeat", "contrast", "form", "seed"],
    script="logic.js", hero="hero.js",
)

meter(DEVICE)
