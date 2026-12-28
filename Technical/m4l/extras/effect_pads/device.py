"""The original Pad Pressure and a sixth mode in its own device."""
from dataclasses import replace
from textwrap import indent

from builder import Choice, Device, Float, Group, Int, Toggle, load

base = load("dig")


class Extended(Device):
    def script_source(self):
        return ("var original = (function () {\n" + indent(base.script_source(), "  ") +
                "  return { input:onMidi, changed:changed, tick:tick, stopped:stopped, start:start, forget:forget, shape:shape };\n"
                "})();\n" + super().script_source())

    def read(self, name):
        src = super().read(name)
        if name == self.hero:
            src = "function classic(w,h) {\n" + indent(base.read(base.hero), "  ") + "  draw(w,h);\n}\n" + src
        return src


def remotes(p):
    # Share the raw MIDI script's fourth outlet with the write-back controls.
    route = p.add("route glide bind", 920, 810, 3, 3)
    p.line(p.logic, 3, route)
    channels = " ".join(str(i) for i in range(32))
    for lane in range(2):
        split = p.add("route " + channels, 920 + 540 * lane, 850, 33, 33, w=510)
        p.line(route, lane, split)
        if not lane:
            values = split
    for i in range(32):
        x, y = 920 + 540 * (i // 16), 890 + 30 * (i % 16)
        ramp = p.add("line~", x, y, 2, 2, ["signal", "bang"])
        take = p.add("live.remote~ @normalized 1 @smoothing 0", x + 100, y, 2, 1,
                     saved_object_attributes={"_persistence": 0}, varname=f"remote_{i}")
        p.line(values, i, ramp)
        p.line(ramp, 0, take)
        p.line(split, i, take, 1)


mode = base.params[0]
extras = [
    Int("pad", "Pad", "Which of the sixteen pads you want to map.", 1, 16, 1),
    Choice("axis", "Axis", "Choose the pressure or slide target for this pad.", ("Press", "Slide")),
    Toggle("assign", "Map", "Turn on and click another device's continuous knob within fifteen seconds. Session only."),
    Toggle("unlink", "Unmap", "Free the selected pad's target for this axis."),
    Int("first", "First Key", "Lowest MIDI note in the sixteen-pad window.", 0, 112, 36, "note"),
    Float("depth", "Depth", "How far a full press or slide travels from the mapped value towards the limit.", 0, 100, 25, "%"),
    Float("back", "Return", "Time to return to the value captured when mapping.", 0, 5000, 300, "ms", curve=2),
    Float("twice", "Tap Gap", "Longest interval between strikes for a double tap to latch. Zero disables latching.", 0, 600, 270, "ms"),
]
DEVICE = Extended(
    name="Openata Pad Pressure - Effect Pads", type=base.type, family=base.family, raw=True,
    clock=base.clock, writes=base.writes + ["assign", "unlink"],
    summary="Press and slide on sixteen pads to move effect controls. Double tap to hold. Includes all five Pad Pressure modes.",
    params=[replace(mode, items=mode.items + ("Effect pads",), hi=5, default=5,
                    hint=mode.hint + " Effect pads moves mapped parameters on a dedicated track."), *base.params[1:], *extras],
    groups=[Group("Pads", ["pad", "first", "axis", "assign", "unlink"]),
            Group("Response", ["depth", "back", "twice"]), *base.groups],
    macros=["mode", "pad", "axis", "assign", "unlink", "depth", "back", "let_go"],
    banks=[("Response", ["first", "twice", "soft", "firm", "curve", "smooth"]), ("Original", base.macros), *base.banks],
    script="logic.js", hero="hero.js", hero_size=214, wiring=remotes)
