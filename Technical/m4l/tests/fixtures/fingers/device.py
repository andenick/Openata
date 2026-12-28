from builder import Device, Float, Group, Play

PLAY = Play(
    goals={"bright": "Tone", "swell": "Level", "shake": "Pulse"}, shared=("shake",), press=("swell", 100), slide=("bright", 100), wheel=("shake", 100),
    menus=("press", "slide", "side", "strip", "wheel", "lift"), curves=("press", "slide", "side", "strip", "wheel", "lift"), chord=True, mode=("poly", "mono", "legato"), raw={"flick": "lift"}, ring=10,
)
DEVICE = Device(
    name="Fingers", type="instrument", family="Synth", summary="Test fixture: a sine with everything that Play can do, to prove voices, fingers, chords and pedals.",
    params=[Float("fall", "Release", "Time for a note to fade after it is let go.", 5, 3000, 50, "ms", curve=2), Float("level", "Output", "Output level of all notes together.", -24, 12, 0, "dB"), *PLAY.params()],
    groups=[Group("Voice", ["fall", "level"]), *PLAY.groups()], macros=["fall", "level", "press_amt", "slide_amt", "chord", "spread", "strum", "mode"],
    dsp="voice.genexpr", shared="shared.genexpr", bus="bus.genexpr", play=PLAY, voices=16, tempo=True,
)
