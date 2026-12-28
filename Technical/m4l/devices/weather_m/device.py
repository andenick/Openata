"""Wind & Rain Lite: wind and rain on a key. voice.genexpr is one note with its own finger, bus.genexpr the ceiling behind all of them."""
from pathlib import Path

from builder import Device, Float, Group, Int, Play, preset_menu

GROUPS = [("electronic", "Electronic", "house, techno, broken beats"), ("hiphop", "Hip-Hop", "textures and chimes behind beats"), ("ambient", "Ambient", "ambient and film"), ("songs", "Songs", "beds and chimes behind a singer"), ("bands", "Bands", "swells, wind and chimes for a band")]
PLAY = Play(
    goals={"storm": "Wind", "pour": "Rain", "clarity": "Focus", "glow": "Ring", "air": "Tone"},
    press=("storm", 60), slide=("pour", 80), wheel=("clarity", -100), landing=True, chord=True,
)
FINGERS = PLAY.params()
for p in FINGERS:
    if p.id.endswith("_to"):
        p.hint += " Wind blows harder and louder, Rain lets more drops fall, Focus adds to its knob, Ring makes the drops of the note ring longer, Tone opens it. Each note has its own weather."
        p.hint += " Slide counts from where the finger landed." if p.id == "slide_to" else ""

DEVICE = Device(
    name="Wind & Rain Lite", type="instrument", family="Synth",
    summary="Wind and rain that you play like a synth: Focus takes them from open weather to a tuned pad with chiming drops. Press a held pad and the wind of that note rises, move the finger up and it rains harder. All of it is synthesised, so Push needs no samples. We know of no such instrument in Live.",
    params=[
        *(preset_menu(Path(__file__).with_name("presets.json"), *g) for g in GROUPS),
        Float("wind", "Wind", "Level of the wind, which whistles at the key you play. Pressing a pad can add to it.", 0, 100, 55, "%"),
        Float("rain", "Rain", "Level of the drops. Every key starts with one drop at its own pitch.", 0, 100, 70, "%"),
        Float("focus", "Focus", "How clearly the weather sings the key. 0 is plain noise and random drops, 100 a pure pitch, with drops only on its octaves and fifths.", 0, 100, 72, "%"),
        Float("density", "Density", "How many drops fall in a second, at random times. 1 is a leaking tap, 300 a downpour. The loudness stays about the same.", 0.3, 400, 9, "/s", curve=3),
        Float("ring", "Ring", "How long a drop rings until it is 60 dB down. 5 ms is dust and crackle, 100 ms water, 2 seconds chimes.", 3, 4000, 700, "ms", curve=3),
        Float("gusts", "Gusts", "How much the wind swells and falls. Without Focus its pitch moves with it. At 0 it blows evenly.", 0, 100, 55, "%"),
        Float("scatter", "Scatter", "How many octaves above the key the drops reach. At 0 all fall on the key.", 0, 5, 3, "oct"),
        Float("tone", "Tone", "Low-pass filter over everything. Lower sounds further away.", 150, 16000, 7000, "Hz", curve=3),
        Float("rise", "Rise", "How far the pitch of a drop climbs while it rings, as in a bubble of water. At 0 it is steady.", 0, 24, 0, "st", curve=2),
        Float("splash", "Splash", "Noise at the start of each drop, as on a roof or on leaves.", 0, 100, 25, "%"),
        Float("pace", "Pace", "How long one gust takes, from about half to one and a half times this value.", 0.2, 20, 2.5, "s", curve=2),
        Float("attack", "Attack", "How long the wind takes to reach 90 percent of its level. Drops start at once.", 0.005, 10, 0.5, "s", curve=3),
        Float("release", "Release", "How long wind and rain take to fall by 60 dB when the key is let go.", 0.02, 20, 2.5, "s", curve=3),
        Float("touch", "Velocity", "How much playing softer lowers the level. At 0 every key is equally loud.", 0, 100, 60, "%"),
        Float("width", "Width", "Spreads the wind and the drops to the left and the right. At 0 the sound is mono.", 0, 100, 85, "%"),
        Float("level", "Output", "Output level, after everything else. A ceiling behind it keeps every chord below full scale.", -24, 12, 0, "dB"),
        Int("seed", "Seed", "Picks the times, pitches and places of the drops and the course of the gusts. The same key and seed always give the same weather. Counts from the next note.", 1, 100, 1, small=True),
        *FINGERS,
    ],
    groups=[Group("Presets", [g for g, *_ in GROUPS]), Group("Weather", ["wind", "focus", "rain", "tone"]), Group("Drops", ["density", "ring", "scatter", "rise", "splash"]), Group("Gusts", ["gusts", "pace", "seed"]), Group("Play", ["attack", "release", "touch"]), Group("Out", ["level", "width"]), *PLAY.groups()],
    macros=["wind", "rain", "focus", "tone", "density", "splash", "gusts", "ring"],
    banks=[("Presets", [g for g, *_ in GROUPS]), ("Detail", ["scatter", "rise", "pace", "attack", "release", "touch", "width", "level"]), ("Fingers", ["press_to", "press_amt", "slide_to", "slide_amt", "wheel_to", "wheel_amt", "press_curve", "slide_curve"]),
           ("Bend & Strip", ["side_to", "side_amt", "strip_to", "strip_amt"]), ("Keys", ["chord", "spread", "strum", "seed"])],
    dsp="voice.genexpr", bus="bus.genexpr", script="logic.js", presets="presets.json", play=PLAY, voices=16,
    hero="hero.js", hero_size=212,
)
