from builder.host import timing
from builder import Choice, Device, Float, Group, Int

RATES = ("1/32", "1/16T", "1/16", "1/8T", "1/8", "1/4")
PATTERNS = ("Drawn", "Pulse", "Offbeat", "3-3-2", "5 in 16", "Pluck", "Rise", "Wave", "Random")
DRAWN = (100, 20, 60, 0, 100, 20, 0, 70, 0, 40, 100, 0, 80, 20, 60, 30)
STEPS = [Float(f"s{i + 1}", f"Step {i + 1}", f"Height of step {i + 1} when Pattern is Drawn. At 100 the step is loud and open, at 0 it is fully turned down.", 0, 100, v, "%") for i, v in enumerate(DRAWN)]

DEVICE = Device(
    name="Steps M", type="audio_effect", family="Motion",
    summary="Turns held sounds into rhythm: one lane of 16 steps moves volume, filter and pan, each by its own amount. Live's Auto Pan-Tremolo repeats one wave and has no steps.",
    params=[
        Choice("pattern", "Pattern", "The rhythm. Drawn uses the 16 Step controls. The others are ready-made. Random depends on Seed.", PATTERNS, 0),
        Float("depth", "Volume", "How far low steps turn the volume down. At 0 the volume does not move.", 0, 100, 85, "%"),
        Float("filter", "Filter", "How far low steps close the low-pass filter. At 0 there is no filter.", 0, 100, 40, "%"),
        Float("sides", "Pan", "Moves low steps to the left and high steps to the right. Below 0 the other way round.", -100, 100, 30, "%"),
        Choice("note", "Rate", "Length of one step at Live's tempo. T is triplet.", RATES, 2),
        Float("glide", "Smooth", "How long a step takes to reach its height, as a part of the step. At 0 it jumps, at 100 the steps join to one line.", 0, 100, 8, "%"),
        Float("hold", "Length", "How long each step sounds. Below 100 the volume closes before the next step, which gives short, choppy notes.", 5, 100, 100, "%"),
        Float("dry_wet", "Mix", "Balance of the input and the moving sound.", 0, 100, 100, "%"),
        Int("count", "Steps", "Number of steps before the pattern starts again. Other numbers than 16 shift against the bar.", 2, 16, 16),
        Float("swing", "Swing", "Delays every second step. 50 is straight, 67 is a triplet feel.", 50, 75, 50, "%"),
        Float("shift", "Shift Steps", "Moves the whole pattern against the beat. Use it to line the pattern up when Clock is Tempo.", -8, 8, 0, short="Shift"),
        Choice("clock", "Clock", "Beat follows Live's song position and runs on at the tempo when Live is stopped. Tempo only uses the tempo, so set Shift by ear.", ("Beat", "Tempo"), 0),
        Float("cutoff", "Low Point", "Where the filter closes to on a step at 0 when Filter is 100.", 60, 5000, 250, "Hz", curve=3),
        Float("reso", "Resonance", "Emphasis at the filter's edge. More gives a sharper, wah-like step.", 0, 100, 25, "%", short="Reso"),
        Int("filter_late", "Filter Late Steps", "Lets the filter read the pattern this many steps later than the volume, so that the two move apart.", 0, 15, 0, short="Filt Late"),
        Int("pan_late", "Pan Late Steps", "Lets the pan read the pattern this many steps later than the volume.", 0, 15, 3, short="Pan Late"),
        Int("seed", "Seed", "Chooses the pattern when Pattern is Random. The same number always gives the same steps.", 1, 99, 1),
        Float("level", "Output", "Output level after the mix.", -24, 12, 0, "dB"),
        *STEPS,
    ],
    groups=[
        Group("Move", ["depth", "filter", "sides", "glide", "hold", "swing", "pattern", "note"]),
        Group("Lanes", ["cutoff", "reso", "filter_late", "pan_late"]),
        Group("Time", ["count", "seed", "shift", "clock"]),
        Group("Out", ["dry_wet", "level"]),
        Group("Steps", [s.id for s in STEPS]),
    ],
    macros=["pattern", "depth", "filter", "sides", "note", "glide", "hold", "dry_wet"],
    banks=[("Steps 1-8", [s.id for s in STEPS[:8]]), ("Steps 9-16", [s.id for s in STEPS[8:]]), ("Time", ["count", "swing", "shift", "clock", "seed", "level"]), ("Lanes", ["cutoff", "reso", "filter_late", "pan_late"])],
    dsp="dsp.genexpr", hero="hero.js", hero_size=212, meters={"place": 3, "locked": 4}, tempo=True, beat=True,
)

timing(DEVICE)
