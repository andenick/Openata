from builder import Choice, Device, Float, Group, Int

NOTES = ("C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B")
SCALES = ("Major", "Minor", "Dorian", "Mixolydian", "Lydian", "Phrygian", "Harm Minor", "Major Pent", "Minor Pent", "Whole Tone", "Fifths", "Chromatic")

DEVICE = Device(
    name="Sympathy M", type="audio_effect", family="Colour",
    summary="Twelve strings in your key ring along whenever your sound holds one of their notes, like the open strings of a sitar. Live's Resonators have five voices around one note.",
    params=[
        Choice("root", "Root", "Key note of the strings. Set it to the key of your song. Changing it slides all strings.", NOTES, 0),
        Choice("key_scale", "Scale", "The notes the strings are tuned to. It does not follow the scale of the Live Set by itself.", SCALES, 0),
        Int("register", "Octave", "Octave of the lowest string. 2 starts at C2 when Root is C.", 0, 4, 1),
        Int("spacing", "Spacing", "Scale steps from one string to the next. 1 gives neighbours, 2 stacked thirds like a chord, 4 wide fifths.", 1, 4, 2),
        Int("strings", "Strings", "How many strings are strung, from the lowest up.", 1, 12, 12),
        Float("decay", "Decay", "How long a string takes to fall by 60 dB.", 0.1, 20, 3.5, "s", curve=3),
        Float("bright", "Bright", "How long the overtones last. At 0 only a soft hum rings on, at 100 all overtones last as long as the note.", 0, 100, 60, "%"),
        Float("pluck", "Pluck", "What wakes the strings. At 0 everything does, at 100 only the attacks do, as if a finger had plucked them.", 0, 100, 25, "%"),
        Float("spread", "Spread", "Spreads the strings from left to right. At 0 they are in the middle.", 0, 100, 70, "%"),
        Float("tune", "Fine Tune", "Shifts all strings by up to half a semitone, to match a recording that is not at concert pitch.", -50, 50, 0, "ct", short="Tune"),
        Float("dry_wet", "Mix", "Balance of input and strings. The input stays at full level up to 50, then fades.", 0, 100, 36, "%"),
        Float("level", "Output", "Output level after the mix.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Tuning", ["register", "spacing", "strings", "tune", "root", "key_scale"]), Group("Strings", ["decay", "bright", "pluck", "spread"]), Group("Out", ["dry_wet", "level"])],
    macros=["root", "key_scale", "register", "spacing", "decay", "bright", "pluck", "dry_wet"],
    dsp="dsp.genexpr", hero="hero.js", hero_size=176, meters={f"s{i}": i + 2 for i in range(1, 13)},
)
