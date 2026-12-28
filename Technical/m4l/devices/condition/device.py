from builder.host import timing
from builder import Choice, Device, Float, Group, Int, Toggle

DEVICE = Device(
    name="Condition", type="midi_effect", family="Midi",
    summary="Decides for every note whether it plays, turns into a ghost note or rolls: by chance, by its turn in a cycle, or both. Clip chance in Live can only drop a note; this works on live playing and any clip, and repeats exactly from its Seed.",
    params=[
        Float("chance", "Chance", "How often a note plays as written. What the others do is set by Skipped.", 0, 100, 75, "%"),
        Int("safe", "Safe Above", "Notes with this velocity or more ignore Chance, so accents always play. 127 protects only the very loudest.", 1, 127, 110, short="Safe"),
        Choice("other", "Skipped", "What a note does when Chance or the cycle skips it. Ghost plays it at a third of its velocity.", ("Silence", "Ghost", "Octave Up", "Octave Down"), 1),
        Toggle("fill", "Fill", "On: every note plays and every note rolls, whatever the other controls say. Switch it on for the last beats of a phrase.", 0),
        Int("cycle", "Cycle Length", "Notes only play on one turn out of this many. 1 plays on every turn.", 1, 8, 1, short="Cycle"),
        Int("turn", "Cycle Turn", "The turn of the cycle on which notes play. Past the end of the cycle it counts on from the start.", 1, 8, 1, short="Turn"),
        Choice("count", "Turn Every", "What makes a turn. Notes counts each pitch by itself. Beats follow Live's position and are ignored while Live is stopped.", ("Note", "4 Beats", "8 Beats", "16 Beats"), 0, short="Every"),
        Toggle("flip", "Except", "On: notes play on all turns except Cycle Turn.", 0),
        Float("roll", "Roll Chance", "How often a note that plays is split into quick repeats.", 0, 100, 25, "%", short="Roll"),
        Int("hits", "Roll Hits", "Number of repeats in a roll. 1 means no rolls.", 1, 8, 3, "hits", short="Hits"),
        Float("shape", "Roll Shape", "Velocity across a roll: below 0 it fades away, above 0 it builds up to the note's velocity.", -100, 100, -40, "%", short="Shape"),
        Choice("span", "Roll Length", "Time a roll takes. The hits share it evenly, and the last one lasts as long as you hold the note.", ("1/32", "1/16", "1/8T", "1/8", "1/4"), 1, short="Span"),
        Int("low", "Lowest Note", "Notes below this one pass through untouched.", 0, 127, 0, "note", short="Lowest"),
        Int("high", "Highest Note", "Notes above this one pass through untouched. Set both to one pad to treat only that drum.", 0, 127, 127, "note", short="Highest"),
        Int("seed", "Seed", "Picks another set of decisions. The same Seed gives the same result each time Live starts to play.", 0, 127, 93),
    ],
    groups=[Group("Play", ["chance", "safe", "seed", "other", "fill"]), Group("Cycle", ["cycle", "turn", "count", "flip"]), Group("Roll", ["roll", "hits", "shape", "span"]), Group("Range", ["low", "high"])],
    macros=["chance", "cycle", "turn", "roll", "hits", "shape", "span", "fill"],
    banks=[("More", ["other", "safe", "count", "flip", "low", "high", "seed"])],
    script="logic.js", hero="hero.js", clock="64n",
)

timing(DEVICE)
