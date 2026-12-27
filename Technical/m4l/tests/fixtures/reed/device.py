from builder import Choice, Device, Float, Group, Toggle

DEVICE = Device(
    name="Reed", type="instrument", family="Synth", summary="Test fixture: a plain subtractive voice, to prove the instrument path.",
    params=[Float("cutoff", "Cutoff", "Brightness of the filter.", 50, 15000, 3000, "Hz", curve=3), Float("fall", "Release", "Time for a note to fade after it is let go.", 5, 3000, 200, "ms", curve=2),
            Choice("shape", "Shape", "The oscillator waveform.", ("Saw", "Square")), Toggle("thick", "Thick", "Adds a second oscillator slightly out of tune.", 0)],
    groups=[Group("Voice", ["cutoff", "fall", "shape", "thick"])], macros=["cutoff", "fall", "shape", "thick"], dsp="voice.genexpr", voices=4,
)
