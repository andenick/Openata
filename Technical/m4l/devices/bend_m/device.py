from builder import Choice, Device, Float, Group, Int

SHAPES = ("Saw", "Square", "Pulse", "Reso Saw", "Reso Tri", "Reso Wide")

DEVICE = Device(
    name="Bend M", type="instrument", family="Synth",
    summary="A phase distortion synth in the manner of the 1980s: two lines bend a sine into saws, pulses and resonant sweeps without any filter. Live's Wavetable can warp one wave; this adds the resonant shapes and two lines that ring together.",
    params=[
        Choice("shape_a", "Shape A", "What line A turns into as Bend rises. Saw, Square and Pulse start from a sine. The Reso shapes ring like a filter sweep, up to Peak.", SHAPES, 0),
        Choice("shape_b", "Shape B", "What line B turns into as Bend rises. The same choices as Shape A.", SHAPES, 3),
        Float("warp", "Bend", "How far the waves are bent. At 0 they are round, at 100 bright and sharp.", 0, 100, 22, "%"),
        Float("sweep", "Env Bend", "How much each note adds to Bend at its start, falling away over Decay. Below 0 the note starts round and gets brighter.", -100, 100, 58, "%"),
        Float("decay", "Decay", "How long a note takes to fall from its start to Bend and to Sustain.", 10, 8000, 800, "ms", curve=3),
        Float("balance", "Line Mix", "Balance of the lines: 0 is only A, 100 is only B.", 0, 100, 45, "%"),
        Float("detune", "Detune", "How far line B is out of tune with line A, in hundredths of a semitone. A little makes the sound wide and alive.", 0, 50, 9, "ct", curve=2),
        Float("ring", "Ring", "Fades from the two lines to their product, which is hollow and bell-like. Interval sets its colour.", 0, 100, 0, "%"),
        Float("peak", "Peak", "The harmonic that the Reso shapes ring at when Bend is at 100. Other shapes ignore it.", 2, 32, 14, "x", curve=2),
        Int("interval", "Interval", "Moves line B away from line A in semitones.", -24, 24, 0, "st"),
        Float("attack", "Attack", "How long a note takes to reach full level.", 1, 4000, 3, "ms", curve=3),
        Float("sustain", "Sustain", "Level that a held note settles at after Decay. At 0 it dies away like a pluck.", 0, 100, 55, "%"),
        Float("fall", "Release", "How long a note takes to fade by 60 dB after it is let go.", 5, 8000, 450, "ms", curve=3),
        Float("touch", "Velocity", "How much playing softer lowers the level and Env Bend.", 0, 100, 60, "%"),
        Float("spread", "Width", "Moves line A to the left and line B to the right. At 0 the sound is mono.", 0, 100, 45, "%"),
        Float("level", "Output", "Output level, after everything else.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Bend", ["warp", "sweep", "peak", "decay", "shape_a"]), Group("Lines", ["balance", "detune", "ring", "interval", "shape_b"]), Group("Note", ["attack", "sustain", "fall", "touch"]), Group("Out", ["spread", "level"])],
    macros=["shape_a", "shape_b", "warp", "sweep", "decay", "balance", "detune", "ring"],
    banks=[("Shape", ["peak", "interval", "attack", "sustain", "fall", "touch", "spread", "level"])],
    dsp="voice.genexpr", hero="hero.js", hero_size=216, voices=8,
)
