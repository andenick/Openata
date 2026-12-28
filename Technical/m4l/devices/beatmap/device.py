from builder.host import meter
from builder import Choice, Device, Float, Int, Page

DEVICE = Device(
    name="Beatmap", type="midi_generator", family="Midi",
    summary="Moves a whole four-piece drum beat between four styles on one map: straight, broken, half-time and rolling. Every spot is a playable beat, and each drum has its own amount.",
    params=[
        Float("x", "Map X", "With Map Y low, goes from Straight on the left, all on the beat, to Broken on the right, off the beat. With Map Y high, goes from Half-time to Rolling.", 0, 100, 30, "%"),
        Float("y", "Map Y", "Low keeps the snare on beats 2 and 4. High moves it away: Half-time on the left, Rolling threes on the right.", 0, 100, 15, "%"),
        Float("chaos", "Chaos", "Lets every bar differ from the map a little. Weak hits change places first, strong ones last. 0 repeats the bar exactly.", 0, 100, 15, "%"),
        Int("seed", "Seed", "Picks other changes for Chaos and Fill. The same Seed always gives the same beat. 0 follows the seed Live supplies, from Live 12.1.5.", 0, 127, 1),
        Float("kick", "Kick", "How many kicks play. 50 is what suits the spot on the map, 0 is none, 100 is every kick the map has there.", 0, 100, 50, "%"),
        Float("snare", "Snare", "How many snares play. 50 suits the spot on the map; above it quiet ghost notes come in.", 0, 100, 50, "%"),
        Float("hat", "Hat", "How many closed hats play. 50 suits the spot on the map, 100 is close to steady 1/16 notes.", 0, 100, 50, "%"),
        Float("open", "Open Hat", "How many open hats play. 50 suits the spot on the map. An open hat replaces the closed one on its step.", 0, 100, 50, "%"),
        Float("swing", "Swing", "Where every second step falls: 50 is straight, 67 is triplet swing, 75 is dotted.", 50, 75, 54, "%"),
        Float("accent", "Accent", "Difference between strong and weak hits. 0 plays everything equally loud, 100 makes weak hits very quiet.", 0, 100, 60, "%"),
        Float("fill", "Fill", "Snare hits that build up at the end of every fourth bar of the clip. 0 is no fill, 100 fills half the bar.", 0, 100, 40, "%"),
        Choice("speed", "Speed", "Half stretches one bar of the map over two bars, Double fits two into one.", ("Half", "Normal", "Double"), 1),
        Int("note_kick", "Kick Note", "The note the kick plays. C1 is the first pad of a Drum Rack.", 0, 127, 36, "note"),
        Int("note_snare", "Snare Note", "The note the snare plays.", 0, 127, 38, "note"),
        Int("note_hat", "Hat Note", "The note the closed hat plays.", 0, 127, 42, "note"),
        Int("note_open", "Open Hat Note", "The note the open hat plays.", 0, 127, 46, "note", short="Open Note"),
    ],
    groups=[Page("Map", ["x", "y", "chaos", "seed"]), Page("Kit", ["kick", "snare", "hat", "open"]),
            Page("Feel", ["swing", "accent", "fill", "speed"]), Page("Notes", ["note_kick", "note_snare", "note_hat", "note_open"])],
    macros=["x", "y", "kick", "snare", "hat", "open", "chaos", "fill"],
    script="logic.js", hero="hero.js",
)

meter(DEVICE)
