from builder import Choice, Device, Float, Int, Page, Toggle

DEVICE = Device(
    name="Automaton", type="midi_generator", family="Midi",
    summary="Grows notes from a row of living cells and one small rule: a note starts when a cell comes alive and ends when it dies, so patterns develop instead of repeating or wandering.",
    params=[
        Int("rule", "Rule", "Decides from each cell and its two neighbours who lives next. Every number works: 30 and 110 keep changing, 90 and 150 make symmetrical shapes, 204 holds chords.", 0, 255, 110),
        Choice("start", "Start", "The first row, and each new row after a pattern dies out: One cell in the middle, or a Few, Half or Most of the cells at random.", ("One", "Few", "Half", "Most"), 1),
        Float("noise", "Noise", "Chance that a cell does not obey the rule. 0 follows the rule exactly, 100 is pure chance.", 0, 100, 0, "%"),
        Int("seed", "Seed", "Picks another random first row. The same Seed always gives the same notes. 0 follows the seed Live supplies, from Live 12.1.5.", 0, 127, 1),
        Choice("read", "Read As", "Notes: each cell is a pitch and each step in time is a new row. Rhythm: each cell is a step in time and each voice plays its own row, passing it to the voice below after every round.", ("Notes", "Rhythm"), 0, short="Read As"),
        Int("cells", "Cells", "Width of the row. More cells reach higher as Notes, and make a longer round as Rhythm.", 3, 32, 9, "cells"),
        Int("rows", "Loop", "Number of rows before the pattern starts again. As Notes 16 rows are 16 steps, as Rhythm 16 rounds.", 1, 64, 16, "rows"),
        Choice("step", "Step Length", "Length of one step. Grid follows the clip's grid. T is triplet.", ("Grid", "1/32", "1/16T", "1/16", "1/8T", "1/8", "1/4"), 5, short="Step"),
        Int("root", "Root", "The lowest note. When Scale is Live and the clip has a scale, the nearest root of that scale is used instead.", 12, 96, 48, "note"),
        Choice("scale", "Scale", "Notes the cells may play. Live follows the clip's scale and key, or Pentatonic on Root when the clip has none. Choose Chromatic with Leap 1 for the pads of a Drum Rack.", ("Live", "Pentatonic", "Minor", "Major", "Dorian", "Whole Tone", "Chromatic"), 0),
        Int("leap", "Leap", "Scale steps from one cell to the next. In a seven-note scale 1 gives clusters, 2 stacks thirds and 4 stacks fifths.", 1, 7, 2, "steps"),
        Int("voices", "Voices", "Most notes at once. As Notes 1 makes a melody and more make chords; as Rhythm it is the number of rows heard together.", 1, 8, 3),
        Toggle("hold", "Hold", "On holds a note for as long as its cell lives. Off strikes it again on every step.", 1),
        Float("gate", "Gate", "Note length compared with the time it could sound.", 5, 100, 90, "%"),
        Float("accent", "Accent", "Raises notes on the beat and lowers those between beats.", 0, 100, 40, "%"),
        Int("level", "Velocity", "Velocity before Accent.", 1, 127, 85),
    ],
    groups=[Page("Grow", ["rule", "start", "noise", "seed"]), Page("Time", ["read", "cells", "rows", "step"]),
            Page("Notes", ["root", "scale", "leap", "voices"]), Page("Touch", ["hold", "gate", "accent", "level"])],
    macros=["rule", "seed", "voices", "leap", "cells", "rows", "noise", "root"],
    script="logic.js", hero="hero.js",
)
