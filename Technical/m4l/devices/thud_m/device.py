"""Kick Lite: one falling sine, a click and a clipper. voice.genexpr is the whole instrument; builder/voices.js hands it the key that sounds and its finger."""
from pathlib import Path

from builder import Choice, Device, Float, Group, Play, Toggle, preset_menu

GROUPS = [("electronic", "Electronic", "house, techno, drum and bass"), ("hiphop", "Hip-Hop", "kicks and long sliding basses for beats"), ("ambient", "Ambient", "low pulses and booms for ambient and film"), ("songs", "Songs", "kicks behind a singer"), ("bands", "Bands", "kicks for a band")]
PLAY = Play(
    goals={"glow": "Ring", "push_in": "Drive", "air": "Tone", "shake": "Shake"},
    press=("glow", 60), slide=("push_in", 60), wheel=("shake", 100), landing=True,
)
FINGERS = PLAY.params()
for p in FINGERS:
    if p.id.endswith("_to"):
        p.hint += " Ring makes the sound fall up to 8 times slower, Drive adds up to 24 dB of dirt, Tone opens or closes the filter by up to 4 octaves, Shake makes the tail tremble. It follows the key that sounds."
        p.hint += " Slide counts from where the finger landed." if p.id == "slide_to" else ""

DEVICE = Device(
    name="Kick Lite", type="instrument", family="Drum",
    summary="A kick that stretches into a long sliding bass. Tuned in Hz, every hit identical, and Drive keeps the peak. Hold the pad down and press to let it ring on. Live's kick synths play single hits; this one also slides between notes.",
    params=[
        *(preset_menu(Path(__file__).with_name("presets.json"), *g) for g in GROUPS),
        Float("tune", "Tune", "Where the pitch comes to rest: the note of the kick. 41 to 55 Hz suits most club systems. Keys can move it, see Keys.", 25, 130, 49, "Hz", curve=2),
        Float("decay", "Decay", "How long the sound rings after Hold, until it is 60 dB down. Past 1 second it becomes a bass note. Pressing a pad can stretch it.", 40, 4000, 450, "ms", curve=3),
        Float("punch", "Punch", "How far above its resting note the pitch starts. More gives a harder knock, 0 gives a pure tone.", 0, 60, 34, "st"),
        Float("sweep", "Sweep", "How long the pitch takes to fall. Short is a tight tap, long is a zap.", 4, 400, 45, "ms", curve=3),
        Float("curve", "Curve", "Shape of the pitch fall. Low drops evenly, high falls fast and then settles.", 0, 100, 50, "%"),
        Float("hold", "Hold", "Keeps the sound at full level before Decay starts. More adds weight.", 0, 400, 20, "ms", curve=2),
        Float("click", "Click", "Level of the beater tick that lets the kick cut through on small speakers. At 0 there is none.", 0, 100, 30, "%"),
        Float("snap", "Click Tone", "Pitch of the click. Around 1 kHz it is wood, above 5 kHz it is a sharp tick.", 500, 12000, 3200, "Hz", curve=3, short="ClickTone"),
        Float("drive", "Drive", "Pushes the sound into a soft clipper. More adds harmonics, so the bass is heard on phones. At 0 it is clean. The peak stays the same.", 0, 30, 6, "dB"),
        Float("tone", "Tone", "Rounds off the top. Lower gives a dull, deep kick.", 200, 18000, 9000, "Hz", curve=3),
        Float("level", "Output", "Output level, after everything else. A ceiling behind it keeps every sound below full scale.", -24, 12, 0, "dB"),
        Float("touch", "Velocity", "How much playing softer lowers the level, the punch and the click. At 0 every hit is equally hard.", 0, 100, 50, "%"),
        Float("glide", "Glide", "Time for the pitch to reach the next note when Legato is on.", 5, 500, 90, "ms", curve=2),
        Toggle("bind", "Legato", "For bass lines. When on, a new key that overlaps or touches the last note bends the ringing sound to its pitch over the Glide time, and letting go of it bends back to a key that is still down. The same key always hits again."),
        Toggle("damp", "Stop on Release", "When on, letting go of the key ends the sound within 40 ms. Leave it off for drum pads.", short="Gate"),
        Choice("keys", "Keys", "Which keys play the Tune pitch. Any C keeps every key within one octave above Tune, C1 and C3 play the whole keyboard in tune from there, Fixed plays Tune on every key.", ("Fixed", "Any C", "C1", "C3"), 1),
        Choice("priority", "Priority", "Which key sounds when Legato is on and several are down: the last, the lowest or the highest. With Legato off every key hits.", ("Last", "Low", "High"), 0),
        *FINGERS,
    ],
    groups=[Group("Presets", ["songs", "bands", "electronic", "hiphop", "ambient"]), Group("Kick", ["tune", "punch", "hold", "decay", "sweep", "curve"]), Group("Click", ["click", "snap"]), Group("Out", ["drive", "level", "tone"]), Group("Play", ["glide", "touch", "bind", "damp", "keys", "priority"]), *PLAY.groups()],
    macros=["tune", "punch", "click", "tone", "sweep", "decay", "hold", "drive"],
    banks=[("Presets", [g for g, *_ in GROUPS]), ("Shape", ["curve", "snap", "touch", "level", "keys", "bind", "glide", "damp"]), ("Fingers", ["press_to", "press_amt", "slide_to", "slide_amt", "wheel_to", "wheel_amt", "press_curve", "slide_curve"]),
           ("Bend & Strip", ["side_to", "side_amt", "strip_to", "strip_amt", "priority"])],
    dsp="voice.genexpr", script="logic.js", presets="presets.json", play=PLAY, voices=1,
    hero="hero.js", hero_size=216,
)
