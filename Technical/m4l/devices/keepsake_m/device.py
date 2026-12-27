from builder import Device, Float, Group, Toggle

DEVICE = Device(
    name="Keepsake M", type="audio_effect", family="Colour",
    summary="Turns a clean track into a worn recording: wobble, drive, old sampler, dust and a small room behind one row of knobs. In Live that takes Vinyl Distortion, Redux, a chorus and a reverb.",
    params=[
        Float("age", "Age", "Wears the recording. Bass and treble fade away, and higher up the level starts to drop out. At 100 it is a small old radio.", 0, 100, 40, "%"),
        Float("wobble", "Wobble", "Pitch drift of a tired tape motor. At 30 it is a gentle sway, at 100 the tune bends by almost half a semitone.", 0, 100, 30, "%"),
        Float("drive", "Drive", "Warm tape saturation. Loud parts thicken, the level stays about the same.", 0, 100, 30, "%"),
        Float("crush", "Crush", "Old sampler sound. Lowers the sample rate to 3.5 kHz and the depth to 4 bits.", 0, 100, 0, "%"),
        Float("dust", "Hiss", "Tape hiss under the sound.", 0, 100, 25, "%"),
        Float("crackle", "Crackle", "Dust on the record. More is denser and louder.", 0, 100, 25, "%"),
        Float("space", "Space", "Puts the sound into a small, dark room.", 0, 100, 20, "%"),
        Float("tone", "Tone", "Tilts the worn sound. Below 0 is darker, above 0 brighter.", -100, 100, 0, "%"),
        Float("level", "Output", "Output level after the mix.", -24, 12, 0, "dB"),
        Float("dry_wet", "Mix", "Balance of the input and the worn sound. Between the ends, Wobble thickens the sound like a chorus.", 0, 100, 100, "%"),
        Toggle("quiet", "Noise Gate", "On: hiss and crackle fade out when the music stops. Off: they always run.", 1, short="Gate"),
    ],
    groups=[Group("Tape", ["age", "drive", "wobble", "crush"]), Group("Dust", ["dust", "crackle", "quiet"]), Group("Out", ["space", "level", "tone", "dry_wet"])],
    macros=["age", "wobble", "drive", "crush", "dust", "crackle", "space", "dry_wet"],
    banks=[("More", ["tone", "level", "quiet"])],
    dsp="dsp.genexpr", hero="hero.js", hero_size=184, meters={"sway": 3, "level": 4}, latency=2,
)
