from builder import Choice, Device, Float, Group

DEVICE = Device(
    name="Snap M", type="audio_effect", family="Dynamics",
    summary="Makes hits sharper or softer and their tails longer or drier, at any volume and without delay. Bass and treble are shaped apart, which Drum Buss cannot do, and it runs in every edition with Max for Live.",
    params=[
        Float("attack", "Attack", "Level of the hit itself. Up gives more knock, down pushes the sound back. Works the same on quiet and loud notes.", -18, 18, 6, "dB"),
        Float("sustain", "Sustain", "Level the sound moves to as it dies away. Up brings out ring and room, down makes it tight and dry.", -18, 18, -4, "dB"),
        Float("hit_ms", "Hit Length", "How long the hit lasts before it counts as body. Short lifts only the click, long lifts the whole punch.", 2, 120, 20, "ms", curve=2, short="Length"),
        Float("focus", "Focus", "Where Attack and Sustain work. Below 0 more on the bass, above 0 more on the treble, at 0 on both.", -100, 100, 0, "%"),
        Float("split", "Split", "Border between bass and treble. Each side finds its own hits, so a kick does not move the hats.", 60, 4000, 250, "Hz", curve=3),
        Float("ceiling", "Clip", "Cuts peaks above this level softly, after the shaping. Lower trades raised hits for loudness. At 0 it is off.", -18, 0, 0, "dB"),
        Float("level", "Output", "Output level after the clip and the mix.", -24, 12, 0, "dB"),
        Float("dry_wet", "Mix", "Balance of the input and the shaped sound.", 0, 100, 100, "%"),
        Float("tail", "Tail Time", "How long Sustain keeps comparing with the last hit. Short acts just after the hit, long reaches into the room.", 60, 2000, 400, "ms", curve=2, short="Tail"),
        Choice("listen", "Listen", "Hear only what counts as the hit, or only the rest, to set Hit Length. The two add up to the input. Set it back to All afterwards.", ("All", "Hit", "Body"), 0),
    ],
    groups=[Group("Shape", ["attack", "hit_ms", "sustain", "tail", "listen"]), Group("Bands", ["focus", "split"]), Group("Out", ["ceiling", "dry_wet", "level"])],
    macros=["attack", "sustain", "hit_ms", "focus", "split", "ceiling", "level", "dry_wet"],
    banks=[("Detect", ["tail", "listen"])],
    dsp="dsp.genexpr", hero="hero.js", hero_size=196, meters={"hit": 3, "body": 4},
)
