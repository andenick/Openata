from builder import Choice, Device, Float, Group, Toggle

DEVICE = Device(
    name="Thud M", type="instrument", family="Drum",
    summary="A kick that stretches into a sliding 808 bass. Tuned in Hz, every hit identical, and Drive keeps the peak. Live's kick synths play single hits; this one also slides between notes.",
    params=[
        Float("tune", "Tune", "Where the pitch comes to rest: the note of the kick. 41 to 55 Hz suits most club systems. Keys can move it, see Keys.", 25, 130, 49, "Hz", curve=2),
        Float("decay", "Decay", "How long the sound rings after Hold, until it is 60 dB down. Past 1 second it becomes an 808 bass.", 40, 4000, 450, "ms", curve=3),
        Float("punch", "Punch", "How far above its resting note the pitch starts. More gives a harder knock, 0 gives a pure tone.", 0, 60, 34, "st"),
        Float("sweep", "Sweep", "How long the pitch takes to fall. Short is a tight tap, long is a zap.", 4, 400, 45, "ms", curve=3),
        Float("curve", "Curve", "Shape of the pitch fall. Low drops evenly, high falls fast and then settles.", 0, 100, 50, "%"),
        Float("hold", "Hold", "Keeps the sound at full level before Decay starts. More adds weight.", 0, 400, 20, "ms", curve=2),
        Float("click", "Click", "Level of the beater tick that lets the kick cut through on small speakers. At 0 there is none.", 0, 100, 30, "%"),
        Float("snap", "Click Tone", "Pitch of the click. Around 1 kHz it is wood, above 5 kHz it is a sharp tick.", 500, 12000, 3200, "Hz", curve=3, short="ClickTone"),
        Float("drive", "Drive", "Pushes the sound into a soft clipper. More adds harmonics, so the bass is heard on phones. At 0 it is clean. The peak stays the same.", 0, 30, 6, "dB"),
        Float("tone", "Tone", "Rounds off the top. Lower gives a dull, deep kick.", 200, 18000, 9000, "Hz", curve=3),
        Float("level", "Output", "Output level, after everything else.", -24, 12, 0, "dB"),
        Float("touch", "Velocity", "How much playing softer lowers the level, the punch and the click. At 0 every hit is equally hard.", 0, 100, 50, "%"),
        Float("glide", "Glide", "Time for the pitch to reach the next note when Slide is on.", 5, 500, 90, "ms", curve=2),
        Toggle("bind", "Slide", "For 808 lines. When on, a new key that overlaps or touches the last note bends the ringing sound to its pitch over the Glide time. The same key always hits again."),
        Toggle("damp", "Stop on Release", "When on, letting go of the key ends the sound within 40 ms. Leave it off for drum pads.", short="Gate"),
        Choice("keys", "Keys", "Which keys play the Tune pitch. Any C keeps every key within one octave above Tune, C1 and C3 play the whole keyboard in tune from there, Fixed plays Tune on every key.", ("Fixed", "Any C", "C1", "C3"), 1),
    ],
    groups=[Group("Kick", ["tune", "punch", "hold", "decay", "sweep", "curve"]), Group("Click", ["click", "snap"]), Group("Out", ["drive", "level", "tone"]), Group("Play", ["glide", "touch", "bind", "damp", "keys"])],
    macros=["tune", "decay", "punch", "sweep", "click", "drive", "tone", "bind"],
    banks=[("Shape", ["hold", "curve", "snap", "touch", "level", "keys", "glide", "damp"])],
    dsp="voice.genexpr", hero="hero.js", hero_size=216, voices=1,
)
