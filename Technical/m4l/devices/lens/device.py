from builder import Choice, Device, Float, Group, Int, Toggle
from check.validate import PORTS

PORT = 9010                                  # the camera program's default
BUS = f"ct-camera-{PORT}"                    # a name all Max devices in Live share, because only one of them can hold the port
SEEN = ("R High", "R Side", "R Open", "R Pinch", "R Tilt", "R Near", "L High", "L Side", "L Open", "L Pinch", "L Tilt", "L Near", "Apart", "Motion", "Mv Side", "Mv High", "Light", "Warmth")
FIRST = (0, 1, 2, 6, 7, 8, 12, 13)           # what the eight slots follow at first
SLOTS = range(1, 9)
# Ports of the objects only this device uses. All but live.remote~ were compared with real devices; live.remote~ is from memory, see CHECKS.md.
PORTS.update({"udpreceive": (1, 1), "s": (1, 0), "r": (0, 1), "line~": (2, 2), "iter": (1, 1), "pattr": (1, 3), "live.remote~": (2, 1)})


def camera(p):
    """The port, eight outputs that take over a parameter each, eight stored targets, and controllers as MIDI bytes."""
    box = {b["box"].get("text", "").split(" @")[0]: b["box"] for b in p.boxes}
    parse, fmt, note, out = (box[k]["id"] for k in ("midiparse", "midiformat", "prepend note", "midiout"))
    # Notes of the track do not visit the script, so pads keep their timing. The freed box tells the script that this Lens holds the port.
    p.lines = [w for w in p.lines if w["patchline"] != {"source": [parse, 0], "destination": [note, 0]} and w["patchline"]["source"] != [p.logic, 1]]
    p.line(parse, 0, fmt)
    box["prepend note"]["text"] = "prepend direct"
    udp, again, some = p.add(f"udpreceive {PORT}", 1000, 40), p.add(f"port {PORT}", 1000, 10, 2, 1, maxclass="message"), p.add("qlim 500", 1160, 70, 2, 1)
    p.line(again, 0, udp)
    p.line(udp, 0, p.add(f"s {BUS}", 1000, 70, 1, 0))
    p.chain(udp, some, note)
    p.line(p.add(f"r {BUS}", 1000, 130, 0, 1), 0, p.logic)
    p.line(p.device, 0, p.logic)
    split = p.add("route remote attach keep cc rebind", 1000, 200, 6, 6, w=260)
    p.line(p.logic, 1, split)
    slots = " ".join(map(str, SLOTS))
    by = [p.add(f"route {slots}", 1000 + 250 * i, 240, 9, 9, w=220) for i in range(3)]
    for i in range(3):
        p.line(split, i, by[i])
    p.chain(p.add("iter", 1260, 270), out)
    p.line(split, 3, p.boxes[-1]["box"]["id"])
    p.line(split, 4, again)
    p.line(split, 5, p.hero)
    for i in SLOTS:
        y = 280 + 30 * i
        ramp = p.add("line~", 1000, y, 2, 2, ["signal", "bang"])
        take = p.add("live.remote~ @normalized 1 @smoothing 0", 1080, y, 2, 1, saved_object_attributes={"_persistence": 0}, varname=f"remote_{i}")
        name = f"Slot {i} Target"
        keep = p.add(f"pattr target_{i} @parameter_enable 1", 1500, y, 1, 3, varname=f"target_{i}", saved_object_attributes={"parameter_enable": 1},
                     saved_attribute_attributes={"valueof": {"parameter_longname": name, "parameter_shortname": f"Target {i}", "parameter_type": 3, "parameter_invisible": 1}})
        p.line(by[0], i - 1, ramp)
        p.line(ramp, 0, take)
        p.line(by[1], i - 1, take, 1)
        p.line(by[2], i - 1, keep)
        p.chain(keep, p.add(f"prepend kept {i}", 1760, y), p.logic)


def slot(i):
    return [
        Choice(f"source_{i}", f"Slot {i} Source", f"What the camera follows for slot {i}. R and L are your right and left hand, High is height, Near is closeness, Apart is the distance between the hands, Mv is where the picture moves.", SEEN, FIRST[i - 1], short=f"Source {i}"),
        Toggle(f"map_{i}", f"Slot {i} Map", f"On gives slot {i} the parameter you last clicked in Live. If you clicked none, it waits and takes the next one you turn or click. Off lets the parameter go.", short=f"Map {i}"),
        Float(f"low_{i}", f"Slot {i} Low", "Where the parameter stands when the source is at 0. Set it above High to turn the movement round.", 0, 100, 0, "%", short=f"Low {i}", small=True),
        Float(f"high_{i}", f"Slot {i} High", "Where the parameter stands when the source is at 1.", 0, 100, 100, "%", short=f"High {i}", small=True),
        Float(f"smooth_{i}", f"Slot {i} Smooth", "How slowly the parameter follows. It covers two thirds of the way in this time.", 0, 3000, 60, "ms", curve=3, short=f"Smooth {i}", small=True),
        Float(f"curve_{i}", f"Slot {i} Curve", "Above 0 the parameter moves little at first and much near the end, below 0 the other way round.", -100, 100, 0, "%", short=f"Curve {i}", small=True),
    ]


each = lambda name: [f"{name}_{i}" for i in SLOTS]
DEVICE = Device(
    name="Lens", type="midi_effect", family="Motion",
    summary="Your hands in front of a webcam move any eight parameters of the Set and play notes with a pinch. Needs the free program Common Tone Camera with OSC switched on.",
    params=[
        Choice("play", "Play", "What happens when the source of Play From rises above Level: a note, a controller that jumps to 127 and back to 0, or nothing.", ("Off", "Note", "CC"), 1),
        Choice("play_from", "Play From", "What plays. A pinch is the most reliable. The names are the same as for the slots.", SEEN, 3, short="From"),
        Float("level", "Level", "How far the source must rise to play. The note ends a little below, so a trembling hand does not repeat it.", 10, 95, 60, "%"),
        Int("note", "Note", "The lowest note that plays.", 0, 108, 60, "note"),
        Int("reach", "Reach", "The height of the same hand chooses notes up to this far above Note, in the scale of the Set. At 0 only Note plays.", 0, 48, 12, "st"),
        Float("touch", "Touch", "How much the speed of the pinch decides the velocity. At 0 every note has velocity 100.", 0, 100, 60, "%"),
        Int("cc", "Controller", "The controller number that is sent when Play is CC.", 0, 127, 20, short="CC", small=True),
        Choice("lost", "When Lost", "What the parameters do when the camera program stops. Hold leaves them where they are. Return glides back to where they were and frees the knobs.", ("Hold", "Return"), short="Lost"),
        Toggle("freeze", "Freeze", "On holds every parameter and any playing note, so that you can take your hands away."),
        *[p for i in SLOTS for p in slot(i)],
    ],
    groups=[Group("Hands", ["note", "level", "reach", "touch", "play", "play_from", "cc", "lost", "freeze"]),
            *[Group(f"Slot {i}", [f"{n}_{i}" for n in ("smooth", "curve", "source", "map", "low", "high")]) for i in SLOTS]],
    macros=["map_1", "map_2", "map_3", "map_4", "play", "note", "lost", "freeze"],
    banks=[("Play", ["play", "play_from", "level", "note", "reach", "touch", "cc", "lost"]), ("Map", each("map")), ("Source", each("source")), ("Low", each("low")), ("High", each("high")), ("Smooth", each("smooth")), ("Curve", each("curve"))],
    script="logic.js", hero="hero.js", hero_size=276, wiring=camera,
)
