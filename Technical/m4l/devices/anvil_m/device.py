"""Bells & Mallets Lite: struck strings, bars, bells and drums. voice.genexpr is one note with its own finger, bus.genexpr the pulse and the ceiling behind all of them."""
from pathlib import Path

from builder import Device, Float, Group, Play, preset_menu

GROUPS = [("electronic", "Electronic", "house, techno, broken beats"), ("hiphop", "Hip-Hop", "bells, keys and basses for beats"), ("ambient", "Ambient", "ambient and film"), ("songs", "Songs", "singer and band ballads, soul, pop"), ("bands", "Bands", "mallets and drums for a band")]
PLAY = Play(
    goals={"scrub": "Rub", "morph": "Shape", "glow": "Ring", "edge": "Bright", "shake": "Pulse"}, shared=("shake",),
    press=("scrub", 60), slide=("morph", 50), wheel=("shake", 100), landing=True, chord=True,
)
FINGERS = PLAY.params()
for p in FINGERS:
    if p.id.endswith("_to"):
        p.hint += " Rub and Shape add to the knobs of those names, Ring makes the note last longer, or chokes it below 0, Bright hardens mallet and object, Pulse is one for all notes."
        p.hint += " Slide counts from where the finger landed." if p.id == "slide_to" else ""

DEVICE = Device(
    name="Bells & Mallets Lite", type="instrument", family="Synth",
    summary="Struck strings, bars, bells and drums on one Shape dial that can move while a note rings. Press a held pad to rub that note into a singing tone, move the finger up to turn wood into metal. Live's Collision, a Suite device, has fixed resonator types instead.",
    params=[
        *(preset_menu(Path(__file__).with_name("presets.json"), *g) for g in GROUPS),
        Float("shape", "Shape", "What is struck. 0 is a string, 25 a marimba bar, 50 a plain metal bar, 75 a bell, 100 a drumhead. Between them the overtones glide from one to the next, also while a note rings.", 0, 100, 25, ""),
        Float("decay", "Decay", "How long middle C rings until it is 60 dB down. Two octaves higher rings half as long, two octaves lower twice as long.", 0.05, 20, 4, "s", curve=3),
        Float("material", "Material", "How long the overtones last beside the lowest tone. 0 is wood or rubber, where they die at once, 100 is metal, where all ring equally long.", 0, 100, 70, "%"),
        Float("hard", "Mallet", "Hardness of the mallet. 0 is soft felt with a round tone, 100 is steel with a bright one. The loudness stays about the same.", 0, 100, 62, "%"),
        Float("place", "Position", "Where it is struck. 50 is the middle, hollow because every second overtone is missing, low values are near the end, thin and nasal.", 2, 50, 21, "%"),
        Float("rub", "Rub", "Rubs the object with noise for as long as the key is held, which turns the hit into a pad. At 0 there is only the hit. Pressing a pad can add to it.", 0, 100, 0, "%"),
        Float("slack", "Slack", "How far a full hit pulls the pitch up before it settles, as on a loose string or drum. At 0 the pitch is steady.", 0, 12, 0, "st", curve=2),
        Float("release", "Release", "How long the note takes to fall by 60 dB after the key is let go. Long values let it ring.", 0.03, 20, 1.5, "s", curve=3),
        Float("grit", "Noise", "Noise in the hit itself, like a stick or a scrape. At 0 the hit is clean.", 0, 100, 15, "%"),
        Float("touch", "Velocity", "How much playing softer lowers the level and softens the mallet. At 0 every hit is equally hard.", 0, 100, 70, "%"),
        Float("tune", "Tune", "Shifts the pitch.", -12, 12, 0, "st"),
        Float("pulse", "Pulse", "Depth of a slow swell in level for all notes, like the turning discs of a vibraphone. At 0 it is off. The mod wheel adds to it.", 0, 100, 0, "%"),
        Float("speed", "Pulse Rate", "Speed of the pulse. Needs Pulse above 0, or a finger or wheel that adds to it.", 0.3, 12, 5, "Hz", curve=2, short="Rate"),
        Float("width", "Width", "Spreads the overtones to the left and the right. The lowest tone stays in the middle. At 0 the sound is mono.", 0, 100, 55, "%"),
        Float("level", "Output", "Output level, after everything else. A ceiling behind it keeps every chord below full scale.", -24, 12, 0, "dB"),
        *FINGERS,
    ],
    groups=[Group("Presets", [g for g, *_ in GROUPS]), Group("Object", ["shape", "material", "decay", "slack"]), Group("Strike", ["hard", "place", "grit", "rub"]), Group("Play", ["release", "touch"]), Group("Pulse", ["pulse", "speed"]), Group("Out", ["tune", "level", "width"]), *PLAY.groups()],
    macros=["shape", "hard", "material", "place", "rub", "decay", "release", "slack"],
    banks=[("Presets", [g for g, *_ in GROUPS]), ("More", ["grit", "touch", "tune", "pulse", "speed", "width", "level"]), ("Fingers", ["press_to", "press_amt", "slide_to", "slide_amt", "wheel_to", "wheel_amt", "press_curve", "slide_curve"]),
           ("Bend & Strip", ["side_to", "side_amt", "strip_to", "strip_amt"]), ("Keys", ["chord", "spread", "strum"])],
    dsp="voice.genexpr", bus="bus.genexpr", script="logic.js", presets="presets.json", play=PLAY, voices=16,
    hero="hero.js", hero_size=212,
)
