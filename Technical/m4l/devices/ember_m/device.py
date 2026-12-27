from builder import Choice, Device, Float, Group

DEVICE = Device(
    name="Ember M", type="audio_effect", family="Colour",
    summary="A saturator that stays as loud as the input at every setting, so you hear the colour and not the volume. Live's Saturator and Roar leave that to your ears.",
    params=[
        Float("drive", "Drive", "How hard the sound is pushed into the curve. At 0 the sound passes unchanged. The loudness stays the same at any setting.", 0, 36, 14, "dB"),
        Choice("character", "Curve", "The kind of saturation. Soft rounds evenly, Tape bends early and mostly in the treble, Tube bends one side more, Clip cuts flat, Fold turns loud peaks back down.", ("Soft", "Tape", "Tube", "Clip", "Fold"), 1),
        Float("bias", "Bias", "Pushes the sound off centre on the curve. More adds even harmonics, which sound fuller and rougher.", 0, 100, 20, "%"),
        Float("focus", "Focus", "Which part is driven most. Below 0 the bass, above 0 the treble. The balance of clean sounds does not change.", -100, 100, 0, "%"),
        Float("tone", "Tone", "Tilts the driven sound. Below 0 is darker, above 0 brighter.", -100, 100, 0, "%"),
        Float("punch", "Punch", "Gives the driven sound the loud and soft of the input back. At 0 the curve flattens hits, at 100 they stand out as before.", 0, 100, 35, "%"),
        Float("level", "Output", "Output level after the automatic match.", -24, 12, 0, "dB"),
        Float("dry_wet", "Mix", "Balance of the input and the driven sound.", 0, 100, 100, "%"),
    ],
    groups=[Group("Drive", ["drive", "bias", "character"]), Group("Shape", ["focus", "tone", "punch"]), Group("Out", ["level", "dry_wet"])],
    macros=["drive", "character", "bias", "focus", "tone", "punch", "level", "dry_wet"],
    dsp="dsp.genexpr", hero="hero.js", hero_size=212, meters={"push": 3, "match": 4}, latency=7,
)
