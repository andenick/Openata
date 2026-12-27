from builder import Choice, Device, Float, Group, Int, Toggle

DEVICE = Device(
    name="Hollow M", type="instrument", family="Synth",
    summary="Six voices that bend each other and an echo chamber that bends them back: hold one key for a drone that never quite repeats. Live has no instrument made for drones, and this one needs only one voice.",
    params=[
        Choice("stack", "Stack", "The pitches of the six voices over the key you play, in pure tuning. The voices slide to a new stack over the Glide time.", ("Unison", "Octaves", "Fifths", "Minor", "Major", "Suspended", "Seventh", "Harmonics"), 2),
        Float("cross", "Cross", "How much each voice bends the next one around the ring. 0 gives six pure tones, more gives reeds and metal, the last third turns rough and unstable.", 0, 100, 50, "%"),
        Float("again", "Feedback", "How much the chamber bends the voices that feed it. More makes the sound growl and wander. At 0 the chamber only listens.", 0, 100, 30, "%"),
        Float("drift", "Drift", "How far the voices wander in pitch and level, each on its own. At 0 they stand still.", 0, 100, 45, "%"),
        Float("tone", "Tone", "Low-pass filter for the voices. Lower is darker.", 80, 14000, 1900, "Hz", curve=3),
        Float("space", "Space", "Level and length of the chamber. 0 is dry, 50 rings for about 3 seconds, 100 for about 25.", 0, 100, 45, "%"),
        Float("detune", "Detune", "Fixed distance of the voices from pure tuning. More gives faster beating.", 0, 50, 5, "ct", curve=2),
        Toggle("hold", "Hold", "Keeps the drone sounding after you let the key go. Another key moves it there. Turn it off to let the drone fade."),
        Float("attack", "Attack", "How long the drone takes to reach 90 percent of its level.", 0.005, 20, 0.6, "s", curve=3),
        Float("release", "Release", "How long the voices take to fall by 60 dB when the key is let go. The chamber rings on after that.", 0.02, 30, 3, "s", curve=3),
        Float("glide", "Glide", "How long the voices take to slide to a new key while the drone sounds. At 0 they jump.", 0, 10, 0.4, "s", curve=3),
        Float("pace", "Pace", "How long one move of Drift takes, from about half to one and a half times this value.", 0.5, 60, 7, "s", curve=2),
        Float("touch", "Velocity", "How much playing softer lowers the level. At 0 every key is equally loud.", 0, 100, 40, "%"),
        Float("width", "Width", "Spreads the voices and the chamber to the left and the right. At 0 the sound is mono.", 0, 100, 80, "%"),
        Float("level", "Output", "Output level, after everything else.", -24, 12, 0, "dB"),
        Int("seed", "Seed", "Picks the path of Drift. The same seed drifts the same way every time a drone starts from silence.", 1, 100, 1, small=True),
    ],
    groups=[Group("Voices", ["cross", "detune", "tone", "glide", "stack"]), Group("Room", ["again", "space"]), Group("Motion", ["drift", "pace", "seed"]), Group("Play", ["attack", "release", "touch", "hold"]), Group("Out", ["level", "width"])],
    macros=["stack", "cross", "again", "drift", "tone", "space", "detune", "hold"],
    banks=[("More", ["attack", "release", "glide", "pace", "touch", "width", "level", "seed"])],
    dsp="voice.genexpr", hero="hero.js", hero_size=176, voices=1,
)
