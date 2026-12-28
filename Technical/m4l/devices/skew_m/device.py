from builder.host import timing
from builder import Choice, Device, Float, Group

NOTES = ("Free", "1/32", "1/16T", "1/16", "1/16D", "1/8T", "1/8", "1/8D", "1/4T", "1/4", "1/4D", "1/2", "1/1")

DEVICE = Device(
    name="Skew M", type="audio_effect", family="Pitch",
    summary="An echo whose repeats keep sliding up or down in hertz: a little shift makes shimmering tails, a lot makes bells, and very short times make endless rising combs. Where Live's Shifter transposes a sound, this is one safe loop made for tails, with ducking and a shift that can beat in time.",
    params=[
        Float("shift", "Shift", "How far every repeat moves, when Beat is Free. 1 to 10 Hz shimmers and beats, above 50 Hz sounds turn into bells.", 0, 1000, 7, "Hz", curve=4),
        Choice("direction", "Direction", "Which way repeats slide. Apart sends the left side up and the right side down. Both is ring modulation: up and down at once.", ("Up", "Down", "Apart", "Both"), 2, short="Up/Down"),
        Choice("beat", "Beat", "Locks Shift to Live's tempo: one beating per note length. Free uses the Shift control.", ("Free", "4 Bars", "2 Bars", "1/1", "1/2", "1/4", "1/8", "1/16"), 0),
        Float("time", "Delay Time", "Time between repeats when Sync is Free. Below 20 ms the loop rings as a comb whose peaks glide.", 1, 1500, 280, "ms", curve=2.5, short="Time"),
        Choice("sync", "Sync", "Locks the repeats to a note length at Live's tempo. T is triplet, D is dotted.", NOTES, 6),
        Float("feedback", "Feedback", "How much of each repeat goes round again and is shifted once more.", 0, 100, 62, "%"),
        Float("low_cut", "Low Cut", "Removes bass from every repeat, so tails that slide down do not rumble.", 20, 2000, 90, "Hz", curve=3),
        Float("high_cut", "High Cut", "Removes treble from every repeat, so tails that slide up fade softly.", 500, 18000, 7000, "Hz", curve=3),
        Float("sway", "Sway", "Lets the shift swell and shrink every eight seconds. At 100 it goes from nothing to double.", 0, 100, 15, "%"),
        Float("duck", "Duck", "How far the repeats drop while the input is loud. At 0 they do not.", 0, 36, 6, "dB"),
        Float("dry_wet", "Mix", "Balance of input and repeats. The input stays at full level up to 50, then fades.", 0, 100, 38, "%"),
        Float("level", "Output", "Output level after the mix.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Shift", ["shift", "sway", "direction", "beat"]), Group("Loop", ["time", "feedback", "low_cut", "high_cut", "sync"]), Group("Out", ["dry_wet", "level", "duck"])],
    macros=["shift", "direction", "time", "sync", "feedback", "high_cut", "duck", "dry_wet"],
    dsp="dsp.genexpr", hero="hero.js", hero_size=180, meters={"duck": 3, "echo": 4}, tempo=True,
)

timing(DEVICE)
