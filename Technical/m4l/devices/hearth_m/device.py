"""String Machine Lite. voice.genexpr is one key with its own finger, bus.genexpr the phaser and ensemble that all keys share."""
from pathlib import Path

from builder import Device, Float, Group, Play, preset_menu

GROUPS = [("electronic", "Electronic", "house, disco, techno"), ("hiphop", "Hip-Hop", "dusty chords for beats"), ("ambient", "Ambient", "ambient and film"), ("songs", "Songs", "beds and lines behind a singer"), ("bands", "Bands", "stage strings and organs for a band")]
PLAY = Play(
    goals={"bright": "Bright", "upper": "Violin", "swell": "Level", "beat": "Beat", "shake": "Shake", "swirl": "Swirl"}, shared=("swirl",),
    press=("bright", 75), slide=("upper", 60), wheel=("swirl", 100), landing=True, chord=True,
)
FINGERS = PLAY.params()
for p in FINGERS:
    if p.id.endswith("_to"):
        p.hint += " Bright opens Tone by up to four octaves, Violin moves Register for this note, up to the violins or down to the cellos, Level fades or doubles the note, Beat is a tremolo, Shake is vibrato. Each note follows its own finger. Swirl stirs the ensemble of all notes."
        p.hint += " Slide counts from where the finger landed." if p.id == "slide_to" else ""

DEVICE = Device(
    name="String Machine Lite", type="instrument", family="Synth",
    summary="A 1970s string machine: three organ-like registers from one divider, blurred by a three-phase ensemble. Press a held pad to open that note, move the finger up to bring in its violins and down for the cellos. Live has no string machine: its Chorus-Ensemble brings the blur, not the registers or the locked octaves.",
    params=[
        *(preset_menu(Path(__file__).with_name("presets.json"), *g) for g in GROUPS),
        Float("stops", "Register", "Mix of the three octaves: only the low one at 0 (16', cello), all three in the middle, only the high one at 100 (4', violin).", 0, 100, 45, "%"),
        Float("tone", "Tone", "Brightness. Lower is a dark pad, higher is thin and glassy.", 200, 14000, 2200, "Hz", curve=3),
        Float("attack", "Attack", "How long a note takes to swell to full level. Short plays like an organ, long like a slow bow.", 2, 5000, 90, "ms", curve=3),
        Float("fall", "Release", "How long a note takes to fade by 60 dB after it is let go. Long lets chords melt into each other.", 10, 10000, 1400, "ms", curve=3),
        Float("depth", "Ensemble", "How deep the three delay lines swing. This is what turns the buzz into strings. At 0 it is one plain, mono organ.", 0, 100, 60, "%"),
        Float("speed", "Rate", "Speed of the slow swing of the ensemble. A faster shimmer goes along with it. Needs Ensemble above 0.", 0.1, 3, 0.6, "Hz", curve=2),
        Float("phaser", "Phaser", "A slow four-stage phaser before the ensemble, the classic partner of these machines. At 0 it is off.", 0, 100, 25, "%"),
        Float("age", "Age", "Wear: each of the twelve notes drifts out of tune in its own way and the delay lines lose treble. Octaves of a note stay locked. At 0 it is new.", 0, 100, 30, "%"),
        Float("touch", "Velocity", "How much playing softer lowers the level. The originals had none, which is 0.", 0, 100, 40, "%"),
        Float("rest", "Rest Level", "Level of a key that is held but not pressed. Turn it down and lead Press to Level, and pressure brings each note in like a bow.", 0, 100, 100, "%", short="Rest"),
        Float("width", "Width", "Stereo width of the ensemble. At 0 it is mono.", 0, 100, 80, "%"),
        Float("level", "Output", "Output level, after everything else. A limiter behind it keeps every chord below full scale.", -24, 12, 0, "dB"),
        *FINGERS,
    ],
    groups=[Group("Presets", ["songs", "bands", "electronic", "hiphop", "ambient"]), Group("Strings", ["stops", "attack", "tone", "fall"]), Group("Ensemble", ["depth", "speed", "phaser", "age"]), Group("Out", ["touch", "level", "width"]),
            Group("Fingers", ["press_amt", "slide_amt", "side_amt", "strip_amt", "wheel_amt", "press_curve", "slide_curve", "rest", "press_to", "slide_to", "side_to", "strip_to", "wheel_to"]), Group("Keys", ["strum", "chord", "spread"])],
    macros=["stops", "speed", "phaser", "tone", "attack", "fall", "depth", "age"],
    banks=[("Presets", [g for g, *_ in GROUPS]), ("Fingers", ["press_to", "press_amt", "slide_to", "slide_amt", "wheel_to", "wheel_amt", "rest", "press_curve"]),
           ("Bend & Strip", ["side_to", "side_amt", "strip_to", "strip_amt", "slide_curve"]), ("Keys & Out", ["chord", "spread", "strum", "touch", "width", "level"])],
    dsp="voice.genexpr", shared="shared.genexpr", bus="bus.genexpr", script="logic.js", presets="presets.json", play=PLAY, voices=24,
    hero="hero.js", hero_size=216, meters=dict(slow=3, fast=4),
)
