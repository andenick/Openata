from builder.host import timing
from builder import Choice, Device, Float, Group

NOTES = ("Free", "1/32", "1/16T", "1/16", "1/16D", "1/8T", "1/8", "1/8D", "1/4T", "1/4", "1/4D", "1/2", "1/1")

DEVICE = Device(
    name="Ebb", type="audio_effect", family="Space",
    summary="A warm stereo delay whose echoes step back while you play and return in the gaps.",
    params=[
        Float("time", "Delay Time", "Time between echoes when Sync is Free. Moving it bends the pitch, like tape.", 10, 2000, 380, "ms", curve=2, short="Time"),
        Choice("sync", "Sync", "Locks the echo to a note length at Live's tempo. T is triplet, D is dotted.", NOTES, 7),
        Float("feedback", "Feedback", "How much of each echo feeds the next. Above 100 the echoes grow until the saturation holds them.", 0, 110, 45, "%", short="Feedback"),
        Float("bounce", "Bounce", "Sends echoes across to the other side. At 100 they alternate left and right.", 0, 100, 30, "%"),
        Float("low_cut", "Low Cut", "Removes bass from every repeat, so the echoes get thinner over time.", 20, 2000, 120, "Hz", curve=3),
        Float("high_cut", "High Cut", "Removes treble from every repeat, so the echoes get darker over time.", 500, 20000, 5500, "Hz", curve=3),
        Float("drive", "Drive", "Saturates the echoes. Quiet echoes stay clean, loud ones thicken.", 0, 100, 25, "%"),
        Float("wobble", "Wobble", "Slow and fast pitch drift, like a worn tape machine.", 0, 100, 20, "%"),
        Float("duck", "Duck", "How far the echoes drop while the input is loud.", 0, 36, 9, "dB"),
        Float("recover", "Recover", "How long the echoes take to come back after the input stops.", 20, 2000, 300, "ms", curve=2),
        Float("dry_wet", "Mix", "Balance of input and echoes. The input stays at full level up to 50, then fades.", 0, 100, 35, "%"),
        Float("level", "Output", "Output level after the mix.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Echo", ["time", "feedback", "bounce", "wobble", "sync"]), Group("Tone", ["low_cut", "high_cut", "drive"]), Group("Duck", ["duck", "recover"]), Group("Out", ["dry_wet", "level"])],
    macros=["time", "feedback", "low_cut", "high_cut", "drive", "wobble", "duck", "dry_wet"],
    dsp="dsp.genexpr", hero="hero.js", hero_size=172, meters={"duck": 3, "echo": 4}, tempo=True,
)

timing(DEVICE)
