"""Drone Synth Lite: the drone. voice.genexpr is one key with its own ring, chamber and finger, bus.genexpr the output, logic.js Hold."""
from pathlib import Path

from builder import Choice, Device, Float, Group, Int, Play, Toggle, preset_menu

GROUPS = [("electronic", "Electronic", "techno, industrial, breakdowns"), ("hiphop", "Hip-Hop", "beds and basses for beats"), ("ambient", "Ambient", "ambient and film"), ("songs", "Songs", "quiet beds behind a singer"), ("bands", "Bands", "intros, noise and organ points for a band")]
PLAY = Play(
    goals={"snarl": "Cross", "bright": "Tone", "feed": "Feed", "swell": "Level", "roam": "Drift", "loose": "Detune"},
    press=("snarl", 50), slide=("bright", 60), wheel=("feed", 70), landing=True, mode=("poly", "mono", "legato"),
)
FINGERS = PLAY.params()
for p in FINGERS:
    if p.id.endswith("_to"):
        p.hint += " Cross and Feed move the knob of that name for this note, at 100 all the way to its end, and Cross opens the filter along with it so that the note does not sink. Drift and Detune add to their knobs. Tone opens the filter by up to three octaves, Level fades or doubles the note. Each note follows its own finger."
        p.hint += " Slide counts from where the finger landed." if p.id == "slide_to" else ""
    if p.id == "mode":
        p.hint += " On Mono and Legato the voices glide from key to key."

DEVICE = Device(
    name="Drone Synth Lite", type="instrument", family="Synth",
    summary="A drone for every finger: six voices that bend each other and an echo chamber that bends them back, so a held key never quite repeats. Press a key to make that note snarl, move the finger up to open it, and hold it all with Hold.",
    params=[
        *(preset_menu(Path(__file__).with_name("presets.json"), *g) for g in GROUPS),
        Choice("stack", "Stack", "The pitches of the six voices over the key you play, in pure tuning. Minor to Seventh make a chord of every key. The voices slide to a new stack over the Glide time.", ("Unison", "Octaves", "Fifths", "Minor", "Major", "Suspended", "Seventh", "Harmonics"), 2),
        Float("cross", "Cross", "How much each voice bends the next one around the ring. 0 gives six pure tones, more gives reeds and metal, the last third turns rough and unstable.", 0, 100, 50, "%"),
        Float("again", "Feedback", "How much the chamber bends the voices that feed it. More makes the sound growl and wander. At 0 the chamber only listens.", 0, 100, 30, "%"),
        Float("drift", "Drift", "How far the voices wander in pitch and level, each on its own. At 0 they stand still.", 0, 100, 45, "%"),
        Float("tone", "Tone", "Low-pass filter for the voices. Lower is darker.", 80, 14000, 1900, "Hz", curve=3),
        Float("space", "Space", "Level and length of the chamber. 0 is dry, 50 rings for about 3 seconds, 100 for about 25.", 0, 100, 45, "%"),
        Float("detune", "Detune", "Fixed distance of the voices from pure tuning. More gives faster beating.", 0, 50, 5, "ct", curve=2),
        Toggle("hold", "Hold", "Keeps the notes sounding after you let the keys go. The next key you play begins a new grip and ends the old one. With the sustain pedal down it adds to it. Turn Hold off to let the drone fade. Presets leave it as it is."),
        Float("attack", "Attack", "How long the drone takes to reach 90 percent of its level.", 0.005, 20, 0.25, "s", curve=3),
        Float("release", "Release", "How long the voices take to fall by 60 dB when the key is let go. The chamber rings on after that.", 0.02, 30, 3, "s", curve=3),
        Float("glide", "Glide", "How long the voices take to slide to a new key on a note that still sounds, or to a new Stack. At 0 they jump.", 0, 10, 0.4, "s", curve=3),
        Float("pace", "Pace", "How long one move of Drift takes, from about half to one and a half times this value.", 0.5, 30, 7, "s", curve=2),
        Float("touch", "Velocity", "How much playing softer lowers the level. At 0 every key is equally loud.", 0, 100, 40, "%"),
        Float("rest", "Rest Level", "Level of a key that is held but not pressed. Turn it down and lead Press to Level, and pressure brings each note in like a bow.", 0, 100, 100, "%", short="Rest"),
        Float("width", "Width", "Spreads the voices and the chamber to the left and the right. At 0 the sound is mono.", 0, 100, 80, "%"),
        Float("level", "Output", "Output level, after everything else. A limiter behind it keeps every chord below full scale.", -24, 12, 0, "dB"),
        Int("seed", "Seed", "Picks the path of Drift. The same seed drifts the same way every time a drone starts from silence.", 1, 100, 1, small=True),
        *FINGERS,
    ],
    groups=[Group("Presets", ["songs", "bands", "electronic", "hiphop", "ambient"]), Group("Voices", ["cross", "detune", "tone", "glide", "stack"]), Group("Room", ["again", "space"]), Group("Motion", ["drift", "pace", "seed"]), Group("Play", ["attack", "release", "touch", "hold"]), Group("Out", ["level", "width"]),
            Group("Fingers", ["press_amt", "slide_amt", "side_amt", "strip_amt", "wheel_amt", "press_curve", "slide_curve", "rest", "press_to", "slide_to", "side_to", "strip_to", "wheel_to"]), Group("Keys", ["mode", "priority"])],
    macros=["stack", "cross", "again", "drift", "tone", "space", "detune", "hold"],
    banks=[("Presets", [g for g, *_ in GROUPS]), ("More", ["attack", "release", "glide", "pace", "touch", "width", "level", "seed"]), ("Fingers", ["press_to", "press_amt", "slide_to", "slide_amt", "wheel_to", "wheel_amt", "rest", "press_curve"]),
           ("Bend & Keys", ["side_to", "side_amt", "strip_to", "strip_amt", "slide_curve", "mode", "priority"])],
    dsp="voice.genexpr", bus="bus.genexpr", script="logic.js", presets="presets.json", play=PLAY, voices=16,
    hero="hero.js", hero_size=176,
)
