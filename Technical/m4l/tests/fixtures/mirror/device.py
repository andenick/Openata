from builder import Device, Group, Int, Float

DEVICE = Device(
    name="Mirror", type="midi_effect", family="Midi", summary="Test fixture: adds a note reflected around a centre, to prove the MIDI effect path.",
    params=[Int("centre", "Centre", "The pitch around which notes are reflected.", 0, 127, 60, "note"), Float("delay", "Delay", "Waits before the reflected note.", 0, 500, 0, "ms")],
    groups=[Group("Mirror", ["centre", "delay"])], macros=["centre", "delay"], script="logic.js", hero="hero.js", hero_size=100, clock="16n",
)
