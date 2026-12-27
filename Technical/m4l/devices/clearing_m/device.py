from builder import Device, Float, Group, Toggle

DEVICE = Device(
    name="Clearing M", type="audio_effect", family="Space",
    summary="A light reverb that bows out while you play, fills the gaps, and can hold its tail forever with Freeze. Live's Reverb has no ducking of its own.",
    params=[
        Float("decay", "Decay", "How long the tail takes to fall by 60 dB. Freeze overrides it.", 0.2, 20, 2.8, "s", curve=3, short="Decay"),
        Float("size", "Size", "From a tiled room to a cathedral. More gives wider spacing between reflections. Moving it bends the tail's pitch for a moment.", 0, 100, 55, "%"),
        Float("pre_delay", "Pre-Delay", "Silence between your sound and its reverb. More keeps attacks clear.", 0, 250, 18, "ms", curve=2, short="Pre-Delay"),
        Float("damping", "Damping", "How much sooner the treble dies than the rest. At 0 all pitches last equally long, at 100 the tail turns dark at once.", 0, 100, 45, "%"),
        Float("low_cut", "Low Cut", "Keeps bass below this frequency out of the reverb. More gives a thinner, cleaner tail.", 20, 1000, 180, "Hz", curve=3),
        Float("motion", "Motion", "Slowly turns the reflections inside the tail, so it shimmers instead of ringing. It adds no pitch wobble.", 0, 100, 40, "%"),
        Float("duck", "Duck", "How far the reverb drops while the input is loud. At 0 it does not duck.", 0, 36, 10, "dB"),
        Float("recover", "Recover", "How long the reverb takes to rise again after the input stops.", 20, 3000, 500, "ms", curve=2),
        Toggle("freeze", "Freeze", "Holds the tail at its present level for as long as it is on. New sound stays dry, so you can play over it."),
        Float("width", "Width", "Stereo width of the reverb. At 0 it is mono, the input is not changed.", 0, 100, 100, "%"),
        Float("dry_wet", "Mix", "Balance of input and reverb. The input stays at full level up to 50, then fades. Use 100 on a return track.", 0, 100, 32, "%"),
        Float("level", "Output", "Output level after the mix.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Space", ["decay", "size", "pre_delay", "motion", "freeze"]), Group("Tone", ["damping", "low_cut"]), Group("Duck", ["duck", "recover"]), Group("Out", ["dry_wet", "level", "width"])],
    macros=["decay", "size", "pre_delay", "damping", "low_cut", "duck", "freeze", "dry_wet"],
    dsp="dsp.genexpr", hero="hero.js", hero_size=172, meters={"duck": 3, "level": 4},
)
