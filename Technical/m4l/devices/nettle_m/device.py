from builder import Choice, Device, Float, Group, Int

DEVICE = Device(
    name="Nettle M", type="instrument", family="Synth",
    summary="An acid bass you can programme from the velocity of each step: soft notes slide, hard notes accent, and accents in a row climb. Live has no diode filter or accent of this kind.",
    params=[
        Float("cutoff", "Cutoff", "Where the filter rests between notes. Lower is darker. The resonance whistles at this pitch.", 40, 6000, 260, "Hz", curve=3),
        Float("resonance", "Resonance", "How much the filter rings at its cutoff. High settings squelch and chirp, 100 whistles by itself.", 0, 100, 76, "%"),
        Float("env_mod", "Env Mod", "How far each note opens the filter above Cutoff, up to 5 octaves at 100.", 0, 100, 52, "%"),
        Float("decay", "Decay", "How long the filter takes to close again after each note. Accented notes close faster.", 40, 3000, 420, "ms", curve=3),
        Float("accent", "Accent", "How much louder and brighter hard notes are. Velocity above 100 accents, 120 and up in full. Accents in a row climb. At 0 all notes are alike.", 0, 100, 65, "%"),
        Float("glide", "Slide Time", "How long a sliding note takes to reach its pitch. Slide By decides which notes slide.", 5, 500, 65, "ms", curve=2, short="SlideTime"),
        Float("wave", "Wave", "The oscillator, from saw at 0 (buzzing) to square at 100 (hollow).", 0, 100, 0, "%"),
        Float("drive", "Drive", "Distortion after the filter. More is louder in feel and rougher, but peaks stay about the same. At 0 it is clean.", 0, 36, 8, "dB"),
        Choice("slide_by", "Slide By", "Which notes slide from the note held before them. Soft Notes are those with a velocity below 50. Overlap is for notes that overlap or touch, such as lines from Acidline.", ("Soft Notes", "Overlap", "Both", "Never"), 0),
        Int("tune", "Tune", "Transposes the whole line. -12 is an octave lower.", -24, 24, 0, "st"),
        Float("fall", "Release", "How long a note takes to fade after it is let go. Short is dry and rhythmic.", 5, 1000, 25, "ms", curve=3),
        Float("level", "Output", "Output level, after everything else.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Filter", ["cutoff", "env_mod", "resonance", "decay"]), Group("Steps", ["accent", "glide", "slide_by"]), Group("Sound", ["wave", "tune", "drive", "fall"]), Group("Out", ["level"])],
    macros=["cutoff", "resonance", "env_mod", "decay", "accent", "glide", "wave", "drive"],
    banks=[("Setup", ["slide_by", "tune", "fall", "level"])],
    dsp="voice.genexpr", hero="hero.js", hero_size=216, voices=1,
)
