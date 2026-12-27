from builder import Device, Float, Group

DEVICE = Device(
    name="Classic", type="midi_transformation", family="Midi", summary="Test fixture: the js engine for Live 12.0, which freezes its script.",
    params=[Float("amount", "Amount", "Scales velocity of every note.", 0, 200, 100, "%")], groups=[Group("All", ["amount"])], macros=["amount"], script="logic.js", engine="js",
)
