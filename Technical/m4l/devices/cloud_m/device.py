from builder import Device, Float, Group, Int, Toggle

DEVICE = Device(
    name="Cloud M", type="audio_effect", family="Space",
    summary="Turns what you just played into a cloud of overlapping grains, and Freeze holds that moment as a pad you can scan and transpose. Live's Grain Delay cannot hold its sound.",
    params=[
        Float("position", "Position", "How far back in the recent sound the grains are taken from. While Freeze is on, turn it to move through the held sound.", 0, 3000, 150, "ms", curve=2),
        Float("grain", "Grain Size", "Length of each grain. Short grains sound like sand, long ones like a smooth pad.", 20, 400, 180, "ms", curve=2, short="Size"),
        Float("density", "Density", "How many grains sound at once. Below 1 there are gaps between them. The level stays about the same.", 0.5, 8, 5, "", curve=1.5),
        Int("transpose", "Pitch", "Transposes the grains without changing their speed of events. 0 leaves the pitch alone.", -24, 24, 0, "st"),
        Float("spray", "Spray", "Scatters where and when grains start. At 0 they form an even stream, more gives a blurred cloud.", 0, 1000, 140, "ms", curve=2),
        Float("octaves", "Octaves", "Chance that a grain plays an octave higher or lower than Pitch. At 0 none does.", 0, 100, 25, "%"),
        Float("reverse", "Reverse", "Chance that a grain plays backwards. At 0 none does, at 100 all do.", 0, 100, 0, "%"),
        Float("spread", "Spread", "Places each grain at its own spot between left and right. At 0 all stay where the input was.", 0, 100, 60, "%"),
        Toggle("freeze", "Freeze", "Stops recording and keeps making grains from the last seconds. New sound stays dry, so you can play over it."),
        Float("low_cut", "Low Cut", "Removes bass below this frequency from the grains, not from the input.", 20, 2000, 120, "Hz", curve=3),
        Float("high_cut", "High Cut", "Removes treble above this frequency from the grains, not from the input.", 500, 20000, 9000, "Hz", curve=3),
        Float("dry_wet", "Mix", "Balance of input and grains. The input stays at full level up to 50, then fades.", 0, 100, 45, "%"),
        Float("level", "Output", "Output level after the mix.", -24, 12, 0, "dB"),
        Int("seed", "Seed", "Chooses another sequence of chance. The same number always scatters the grains in the same way after Freeze is switched on.", 1, 128, 1, small=True),
    ],
    groups=[Group("Grains", ["position", "grain", "density", "spray", "freeze", "seed"]), Group("Pitch", ["transpose", "octaves", "reverse", "spread"]), Group("Tone", ["low_cut", "high_cut"]), Group("Out", ["dry_wet", "level"])],
    macros=["position", "grain", "density", "transpose", "spray", "octaves", "freeze", "dry_wet"],
    dsp="dsp.genexpr", hero="hero.js", hero_size=172, meters={"level": 3, "input": 4},
)
