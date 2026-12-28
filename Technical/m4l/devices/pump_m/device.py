from builder.host import timing
from builder import Choice, Device, Float, Group

RATES = ("1/16", "1/8T", "1/8", "1/4", "1/2", "1/1")

DEVICE = Device(
    name="Pump M", type="audio_effect", family="Dynamics",
    summary="Ducks a track on every beat with no sidechain to route, and can leave the treble alone, which Live's Compressor and Auto Pan-Tremolo cannot.",
    params=[
        Float("amount", "Amount", "How far the sound drops at each beat. At 0 nothing changes, at 100 it falls to silence.", 0, 100, 75, "%"),
        Float("span", "Length", "How much of each cycle the sound needs to come back. Short is a quick nod, 100 swells until the next dip.", 5, 100, 70, "%"),
        Float("shape", "Curve", "How the sound returns. Below 0 it jumps back early, above 0 it stays down and rushes back late.", -100, 100, 25, "%"),
        Float("offset", "Offset", "Moves the dip against the beat, as a part of the cycle. Below 0 is earlier, above 0 later. With Trigger on Input it can only be later.", -50, 50, 0, "%"),
        Choice("note", "Rate", "Time from one dip to the next, as a note length at Live's tempo. T is triplet. 1/4 is one dip per beat.", RATES, 3),
        Choice("trigger", "Trigger", "What starts a dip. Beat follows Live's song position and runs on at the tempo when Live is stopped. Tempo only uses the tempo, so set Offset by ear. Input waits for hits below Low Split in this track and lets each hit through first.", ("Beat", "Tempo", "Input"), 0),
        Float("highs", "High Duck", "How much the sound above Low Split takes part. At 100 everything ducks together, at 0 only the bass does.", 0, 100, 100, "%", short="High Duck"),
        Float("split", "Low Split", "Border between bass and the rest, used by High Duck and by Trigger on Input.", 40, 2000, 180, "Hz", curve=3),
        Float("sense", "Sensitivity", "Level a hit must reach to start a dip when Trigger is Input. Lower catches softer hits.", -60, 0, -30, "dB", short="Sense"),
        Float("level", "Output", "Output level after the dips.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Duck", ["amount", "shape", "span", "offset", "note", "trigger"]), Group("Bands", ["highs", "split"]), Group("Levels", ["sense", "level"])],
    macros=["amount", "span", "shape", "note", "offset", "highs", "split", "trigger"],
    dsp="dsp.genexpr", hero="hero.js", hero_size=196, meters={"phase": 3, "gain": 4, "locked": 5}, tempo=True, beat=True,
)

timing(DEVICE)
