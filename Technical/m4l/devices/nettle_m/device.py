"""Bass Synth Lite: one voice, a saw or square through a diode ladder. voice.genexpr is the whole instrument; builder/voices.js hands it the key that sounds and its finger."""
from pathlib import Path

from builder import Choice, Device, Float, Group, Int, Play, preset_menu

GROUPS = [("electronic", "Electronic", "house, techno, electro"), ("hiphop", "Hip-Hop", "basses for beats"), ("ambient", "Ambient", "drones and slow sequences"), ("songs", "Songs", "basses behind a singer"), ("bands", "Bands", "basses for a band")]
PLAY = Play(
    goals={"open_up": "Cutoff", "whistle": "Reso", "push_in": "Drive", "linger": "Decay", "shake": "Shake"},
    press=("open_up", 50), slide=("whistle", 100), wheel=("push_in", 60), landing=True, mode="mono",
)
FINGERS = PLAY.params()
for p in FINGERS:
    if p.id.endswith("_to"):
        p.hint += " Cutoff opens the filter by up to 4 octaves, Reso goes up until the filter whistles or down to none, Drive adds up to 24 dB of dirt but no loudness, Decay makes the filter close up to 8 times slower, Shake is vibrato and wah. It follows the key that sounds."
        p.hint += " Slide counts from where the finger landed." if p.id == "slide_to" else ""

DEVICE = Device(
    name="Bass Synth Lite", type="instrument", family="Synth",
    summary="An acid bass you can programme from the velocity of each step: soft notes slide, hard notes accent, and accents in a row climb. Press the held pad to open the filter, move the finger up to make it whistle. Live has no dedicated acid synth.",
    params=[
        *(preset_menu(Path(__file__).with_name("presets.json"), *g) for g in GROUPS),
        Float("cutoff", "Cutoff", "Where the filter rests between notes. Lower is darker. The resonance whistles at this pitch.", 40, 6000, 260, "Hz", curve=3),
        Float("resonance", "Resonance", "How much the filter rings at its cutoff. High settings squelch and chirp, 100 whistles by itself.", 0, 100, 76, "%"),
        Float("env_mod", "Env Mod", "How far each note opens the filter above Cutoff, up to 5 octaves at 100.", 0, 100, 52, "%"),
        Float("decay", "Decay", "How long the filter takes to close again after each note. Accented notes close faster.", 40, 3000, 420, "ms", curve=3),
        Float("accent", "Accent", "How much louder and brighter hard notes are. Velocity above 100 accents, 120 and up in full. Accents in a row climb. At 0 all notes are alike.", 0, 100, 65, "%"),
        Float("glide", "Slide Time", "How long a sliding note takes to reach its pitch. Slide By decides which notes slide.", 5, 500, 65, "ms", curve=2, short="SlideTime"),
        Float("form", "Wave", "The oscillator, from saw at 0 (buzzing) to square at 100 (hollow).", 0, 100, 0, "%"),
        Float("drive", "Drive", "Distortion after the filter. More is rougher and also louder, so turn Output down with it. A finger led here adds the dirt without the loudness. At 0 it is clean.", 0, 36, 8, "dB"),
        Choice("slide_by", "Slide By", "Which notes slide from the note held before them. Soft Notes are those with a velocity below 50. Overlap is for notes that overlap or touch, such as lines from Acidline. When you let go of a key and another is still down, the sound slides back to it, or jumps with Never.", ("Soft Notes", "Overlap", "Both", "Never"), 0),
        Choice("priority", "Priority", "Which key sounds when several are down: the last, the lowest or the highest.", ("Last", "Low", "High"), 0),
        Int("tune", "Tune", "Transposes the whole line. -12 is an octave lower.", -24, 24, 0, "st"),
        Float("fall", "Release", "How long a note takes to fade by 60 dB after it is let go. Short is dry and rhythmic.", 5, 1000, 35, "ms", curve=3),
        Float("level", "Output", "Output level, after everything else. A ceiling behind it keeps every sound below full scale.", -24, 12, 0, "dB"),
        *FINGERS,
    ],
    groups=[Group("Presets", ["songs", "bands", "electronic", "hiphop", "ambient"]), Group("Filter", ["cutoff", "env_mod", "resonance", "decay"]), Group("Steps", ["accent", "glide", "slide_by", "priority"]), Group("Sound", ["form", "tune", "fall"]), Group("Out", ["drive", "level"]), *PLAY.groups()],
    macros=["form", "cutoff", "resonance", "env_mod", "decay", "accent", "glide", "drive"],
    banks=[("Presets", [g for g, *_ in GROUPS]), ("Setup", ["slide_by", "priority", "tune", "fall", "level"]), ("Fingers", ["press_to", "press_amt", "slide_to", "slide_amt", "wheel_to", "wheel_amt", "press_curve", "slide_curve"]),
           ("Bend & Strip", ["side_to", "side_amt", "strip_to", "strip_amt"])],
    dsp="voice.genexpr", script="logic.js", presets="presets.json", play=PLAY, voices=1,
    hero="hero.js", hero_size=216,
)
