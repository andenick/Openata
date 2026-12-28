from builder import Device, Float, Group

DEVICE = Device(
    name="Hearth M", type="instrument", family="Synth",
    summary="A 1970s string machine: three organ-like registers from one divider, blurred by a three-phase ensemble. Live has no string machine: its Chorus-Ensemble brings the blur, not the registers or the locked octaves.",
    params=[
        Float("stops", "Register", "Mix of the three octaves, from low at 0 (16', cello) through all three at 50 to high at 100 (4', violin).", 0, 100, 45, "%"),
        Float("tone", "Tone", "Brightness. Lower is a dark pad, higher is thin and glassy.", 200, 14000, 3800, "Hz", curve=3),
        Float("attack", "Attack", "How long a note takes to swell to full level. Short plays like an organ, long like a slow bow.", 2, 5000, 90, "ms", curve=3),
        Float("fall", "Release", "How long a note takes to fade by 60 dB after it is let go. Long lets chords melt into each other.", 10, 10000, 1400, "ms", curve=3),
        Float("depth", "Ensemble", "How deep the three delay lines swing. This is what turns the buzz into strings. At 0 it is one plain, mono organ.", 0, 100, 60, "%"),
        Float("speed", "Rate", "Speed of the slow swing of the ensemble. A faster shimmer goes along with it. Needs Ensemble above 0.", 0.1, 3, 0.6, "Hz", curve=2),
        Float("phaser", "Phaser", "A slow four-stage phaser before the ensemble, the classic partner of these machines. At 0 it is off.", 0, 100, 25, "%"),
        Float("age", "Age", "Wear: each of the twelve notes drifts out of tune in its own way and the delay lines lose treble. Octaves of a note stay locked. At 0 it is new.", 0, 100, 30, "%"),
        Float("touch", "Velocity", "How much playing softer lowers the level. The originals had none, which is 0.", 0, 100, 40, "%"),
        Float("spread", "Width", "Stereo width of the ensemble. At 0 it is mono.", 0, 100, 80, "%"),
        Float("level", "Output", "Output level, after everything else.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Strings", ["stops", "attack", "tone", "fall"]), Group("Ensemble", ["depth", "speed", "phaser", "age"]), Group("Out", ["touch", "level", "spread"])],
    macros=["stops", "tone", "attack", "fall", "depth", "speed", "phaser", "age"],
    banks=[("Out", ["touch", "spread", "level"])],
    dsp="voice.genexpr", shared="shared.genexpr", hero="hero.js", hero_size=216, voices=8,
)
