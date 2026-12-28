from builder.host import timing
from builder import Choice, Device, Float, Group, Int

DEVICE = Device(
    name="Spiral M", type="audio_effect", family="Motion",
    summary="A phaser whose notches can climb or fall for ever without turning back, like a barber's pole. Live's Phaser-Flanger only sweeps to and fro.",
    params=[
        Choice("motion", "Motion", "Rise and Fall move without end. Sweep goes up and down like a classic phaser.", ("Rise", "Fall", "Sweep"), 0),
        Float("pace", "Rate", "Speed when Sync is Free. For Rise and Fall, how many notches pass a point each second. For Sweep, turns per second.", 0.02, 8, 0.25, "Hz", curve=3),
        Float("centre", "Centre", "The middle of the notches. They lie closest together around this pitch.", 80, 8000, 900, "Hz", curve=3),
        Int("notches", "Notches", "How many notches there are. Each takes two phaser stages, so 12 is a 24-stage phaser.", 1, 12, 4),
        Float("feedback", "Feedback", "Makes the peaks between the notches ring. Below 0 the notches turn sharp instead and the peaks wide.", -90, 90, 45, "%"),
        Float("spread", "Spread", "How far the right side is ahead of the left. At 100 one side peaks where the other has a notch.", 0, 100, 30, "%"),
        Float("sweep", "Sweep", "How far the notches travel when Motion is Sweep, in octaves up and down.", 0, 3, 1.5, "oct"),
        Float("dry_wet", "Mix", "Balance of the input and the effect. At 100 the notches are deepest.", 0, 100, 100, "%"),
        Float("env", "Follow", "Loud input moves Centre. Above 0 it goes up, below 0 down, at 100 by up to three octaves.", -100, 100, 0, "%"),
        Choice("sync", "Sync", "Length of one full turn at Live's tempo, instead of Rate. It keeps the speed, not the position in the bar.", ("Free", "1/4", "1/2", "1 bar", "2 bars", "4 bars", "8 bars"), 4),
        Float("level", "Output", "Output level after the mix.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Motion", ["pace", "sweep", "env", "spread", "motion", "sync"]), Group("Notches", ["centre", "notches", "feedback"]), Group("Out", ["dry_wet", "level"])],
    macros=["motion", "pace", "centre", "notches", "feedback", "spread", "sweep", "dry_wet"],
    banks=[("More", ["env", "sync", "level"])],
    dsp="dsp.genexpr", hero="hero.js", hero_size=220, meters={"turn": 3, "middle": 4}, tempo=True,
)

timing(DEVICE)
