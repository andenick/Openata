from builder.host import timing
from builder import Choice, Device, Float, Group, Int

DEVICE = Device(
    name="Rake", type="midi_effect", family="Midi",
    summary="Strums the chord you play, once or in a rhythm of down and up strokes. Live's own Strum rewrites notes in the clip view; this strums as you play, so it also works on Push alone.",
    params=[
        Choice("play", "Play", "What sets off a strum. Once: each chord when you play it. Pattern: the held chord in rhythm while Live plays, or once when Live is stopped. Keys: keys below Split strum the chord held above it.", ("Once", "Pattern", "Keys"), 0),
        Float("sweep", "Sweep", "Time from the first note of a strum to the last. In Pattern it never takes longer than one stroke.", 0, 600, 90, "ms", curve=2),
        Choice("way", "Direction", "Down starts at the lowest note, Up at the highest. Auto plays single chords down, and moves down and up in Pattern and Keys. Swap also alternates in Once.", ("Auto", "Down", "Up", "Swap"), 0, short="Way"),
        Float("fade", "Fade", "Loudness across a strum. Below 0 the last notes are softer, above 0 the first ones are. At 0 all are as loud as played.", -100, 100, -25, "%"),
        Float("curve", "Curve", "Above 0 a strum speeds up towards its end, below 0 it slows down. At 0 the notes are evenly spaced.", -100, 100, 25, "%"),
        Float("loose", "Loose", "Small variations in timing and loudness from stroke to stroke. At 0 every strum is the same.", 0, 100, 20, "%"),
        Int("strokes", "Strokes", "How many of the 8 movements of the hand touch the strings in Pattern, spread as evenly as possible. 8 plays them all.", 1, 8, 6),
        Choice("rate", "Rate", "How fast the hand moves in Pattern: one stroke per 1/4, 1/8 or 1/16 note.", ("1/4", "1/8", "1/16"), 1),
        Int("shift", "Shift", "Starts the rhythm of Pattern later by this many strokes. The hand keeps going down on even strokes.", 0, 7, 0),
        Float("swing", "Swing", "Delays every second stroke in Pattern: 50 is straight, 67 is triplet swing.", 50, 75, 50, "%"),
        Int("up_notes", "Up Notes", "How many notes an up stroke reaches in Pattern and Keys, counted from the highest. Lower notes keep ringing.", 1, 8, 3),
        Float("up_level", "Up Level", "Loudness of up strokes compared with down strokes.", 20, 100, 80, "%"),
        Int("split", "Split", "In Keys, keys below this note strum and make no sound of their own. Other modes ignore it.", 0, 127, 48, "note", small=True),
        Float("wait", "Wait", "Time to collect the notes of a chord before it is strummed, so strums start late by this much. At 0 notes are strummed in the order they arrive.", 0, 50, 15, "ms", small=True),
        Int("seed", "Seed", "Picks another set of variations for Loose. The same Seed always gives the same ones.", 1, 127, 1, small=True),
    ],
    groups=[Group("Strum", ["sweep", "fade", "curve", "loose", "play", "way"]), Group("Rhythm", ["strokes", "shift", "swing", "rate"]), Group("Up", ["up_notes", "up_level"]), Group("Input", ["split", "wait", "seed"])],
    macros=["play", "sweep", "way", "fade", "strokes", "rate", "curve", "loose"],
    script="logic.js", hero="hero.js", clock="16n",
)

timing(DEVICE)
