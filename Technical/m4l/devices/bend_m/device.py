"""Phase Synth Lite: phase distortion. voice.genexpr is one note with its own finger, bus.genexpr the ceiling behind all of them."""
from pathlib import Path

from builder import Choice, Device, Float, Group, Int, Play, preset_menu

SHAPES = ("Saw", "Square", "Pulse", "Reso Saw", "Reso Tri", "Reso Wide")
GROUPS = [("electronic", "Electronic", "house, techno, garage"), ("hiphop", "Hip-Hop", "basses, keys and bells for beats"), ("ambient", "Ambient", "ambient and film"), ("songs", "Songs", "pads, keys and leads behind a singer"), ("bands", "Bands", "leads, basses and stabs for a band")]
PLAY = Play(
    goals={"bright": "Bend", "whistle": "Peak", "chime": "Ring", "lean": "Mix", "swell": "Level", "shake": "Shake"},
    press=("bright", 60), slide=("whistle", 100), wheel=("shake", 50), landing=True, chord=True, mode=("poly", "mono", "legato"),
)
FINGERS = PLAY.params()
for p in FINGERS:
    if p.id.endswith("_to"):
        p.hint += " Bend, Ring and Mix add to the knob of that name, Peak moves it by up to two octaves, Level fades or doubles the note, Shake is vibrato. Each note follows its own finger."
        p.hint += " Slide counts from where the finger landed." if p.id == "slide_to" else ""

DEVICE = Device(
    name="Phase Synth Lite", type="instrument", family="Synth",
    summary="Phase distortion in the manner of the 1980s: two lines bend a sine into saws, pulses and resonant sweeps without any filter. Press a held pad to bend that note further, move the finger up to raise its ringing peak. Live's Wavetable can warp one wave; this adds the resonant shapes and two lines that ring together.",
    params=[
        *(preset_menu(Path(__file__).with_name("presets.json"), *g) for g in GROUPS),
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
        Float("rest", "Rest Level", "Level of a key that is held but not pressed. Turn it down and lead Press to Level, and pressure brings each note in like a bow.", 0, 100, 100, "%", short="Rest"),
        Float("width", "Width", "Moves line A to the left and line B to the right. At 0 the sound is mono.", 0, 100, 45, "%"),
        Float("level", "Output", "Output level, after everything else. A ceiling behind it keeps every chord below full scale.", -24, 12, 0, "dB"),
        *FINGERS,
        Float("glide", "Glide", "How long the pitch takes to slide to the next key when Voices is on Mono or Legato. Poly ignores it.", 0, 2000, 0, "ms", curve=3),
    ],
    groups=[Group("Presets", ["songs", "bands", "electronic", "hiphop", "ambient"]), Group("Bend", ["warp", "sweep", "peak", "decay", "shape_a"]), Group("Lines", ["balance", "detune", "ring", "interval", "shape_b"]), Group("Note", ["attack", "sustain", "fall", "touch"]),
            Group("Out", ["width", "level"]), Group("Fingers", ["press_amt", "slide_amt", "side_amt", "strip_amt", "wheel_amt", "press_curve", "slide_curve", "rest", "press_to", "slide_to", "side_to", "strip_to", "wheel_to"]),
            Group("Keys", ["strum", "glide", "chord", "spread", "mode", "priority"])],
    macros=["shape_a", "shape_b", "warp", "sweep", "decay", "balance", "detune", "ring"],
    banks=[("Presets", [g for g, *_ in GROUPS]), ("Shape", ["peak", "interval", "attack", "sustain", "fall", "touch", "width", "level"]), ("Fingers", ["press_to", "press_amt", "slide_to", "slide_amt", "wheel_to", "wheel_amt", "rest", "press_curve"]),
           ("Bend & Strip", ["side_to", "side_amt", "strip_to", "strip_amt", "slide_curve"]), ("Keys", ["chord", "spread", "strum", "mode", "priority", "glide"])],
    dsp="voice.genexpr", bus="bus.genexpr", script="logic.js", presets="presets.json", play=PLAY, voices=16,
    hero="hero.js", hero_size=216,
)
