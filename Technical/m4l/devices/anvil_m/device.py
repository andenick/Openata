from builder import Device, Float, Group

DEVICE = Device(
    name="Anvil M", type="instrument", family="Synth",
    summary="Struck strings, bars, bells and drums on one Shape dial that can move while a note rings. Live's Collision and Tension need Suite and set the object with menus.",
    params=[
        Float("shape", "Shape", "What is struck. 0 is a string, 25 a marimba bar, 50 a plain metal bar, 75 a bell, 100 a drumhead. Between them the overtones glide from one to the next, also while a note rings.", 0, 100, 25, ""),
        Float("decay", "Decay", "How long middle C rings until it is 60 dB down. Two octaves higher rings half as long, two octaves lower twice as long.", 0.05, 20, 4, "s", curve=3),
        Float("material", "Material", "How long the overtones last beside the lowest tone. 0 is wood or rubber, where they die at once, 100 is metal, where all ring equally long.", 0, 100, 70, "%"),
        Float("hard", "Mallet", "Hardness of the mallet. 0 is soft felt with a round tone, 100 is steel with a bright one. The loudness stays about the same.", 0, 100, 62, "%"),
        Float("place", "Position", "Where it is struck. 50 is the middle, hollow because every second overtone is missing, low values are near the end, thin and nasal.", 2, 50, 21, "%"),
        Float("rub", "Rub", "Rubs the object with noise for as long as the key is held, which turns the hit into a pad. At 0 there is only the hit.", 0, 100, 0, "%"),
        Float("slack", "Slack", "How far a full hit pulls the pitch up before it settles, as on a loose string or drum. At 0 the pitch is steady.", 0, 12, 0, "st", curve=2),
        Float("release", "Release", "How long the note takes to fall by 60 dB after the key is let go. Long values let it ring.", 0.03, 20, 1.5, "s", curve=3),
        Float("grit", "Noise", "Noise in the hit itself, like a stick or a scrape. At 0 the hit is clean.", 0, 100, 15, "%"),
        Float("touch", "Velocity", "How much playing softer lowers the level and softens the mallet. At 0 every hit is equally hard.", 0, 100, 70, "%"),
        Float("tune", "Tune", "Shifts the pitch.", -12, 12, 0, "st"),
        Float("width", "Width", "Spreads the overtones to the left and the right. The lowest tone stays in the middle. At 0 the sound is mono.", 0, 100, 55, "%"),
        Float("level", "Output", "Output level, after everything else.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Object", ["shape", "material", "decay", "slack"]), Group("Strike", ["hard", "place", "grit", "rub"]), Group("Play", ["release", "touch"]), Group("Out", ["tune", "level", "width"])],
    macros=["shape", "decay", "material", "hard", "place", "rub", "slack", "release"],
    banks=[("More", ["grit", "touch", "tune", "width", "level"])],
    dsp="voice.genexpr", hero="hero.js", hero_size=212, voices=8,
)
