"""Drum Kit Lite: a whole drum kit in one voice of one device. NOTES.md says why it is built this way.

It needs three things that the builder does not do, so it brings its own small Patch and Device:
- Notes, pressure and slide of every finger reach the voice as numbered events (`KitPatch.ring`), so a chord in one instant stays whole.
- Live is told that the device understands the expression of single fingers (is_mpe).
- A small script holds the kits and turns the controls when another kit is chosen.
"""
import json
import re
from dataclasses import dataclass

from builder import Choice, Device, Float, Group, container, layout
from builder.device import Patch

PLACES = 16                                       # events of each kind that may arrive in one instant
COLUMNS = ("kick", "snare", "rim", "clap", "tom", "hat", "cym", "perc")
SPOKEN = ("Kick", "Snare", "Rim", "Clap", "Toms", "Hats", "Cymbals", "Percussion")
BRIEF = ("Kick", "Snr", "Rim", "Clap", "Tom", "Hat", "Cym", "Perc")
SHAPES = ("punch", "wires", "wood", "hands", "drop", "metal", "ping", "body")


class KitPatch(Patch):
    def instrument(self):
        self.logic = self.script("script", 700, 510, 3)
        super().instrument()
        parse = next(b["box"]["id"] for b in self.boxes if b["box"].get("text") == "midiparse")
        # Key, velocity, channel. midiparse names the channel before it gives the note.
        note = self.add("pack 0 0 1", 420, 440, 3, 1)
        self.line(parse, 0, note)
        self.line(parse, 6, note, 2)
        self.ring(note, 420, ("key", "val", "how"), "count")
        # Pressure of one key (1), pressure of a channel (2), slide, which is controller 74 (3).
        one, all_, slide = (self.add(f"{a} {b} {c}", 1400 + 160 * i, 475, 2, 1, maxclass="message") for i, (a, b, c) in enumerate((("$1", "$2", 1), ("$2", "$1", 2), ("$2", "$1", 3))))
        self.line(parse, 1, one)
        for port, first, to in ((4, None, all_), (2, "route 74", slide)):
            pack, source = self.add("pack 0 1", 1400 + 80 * port, 440, 2, 1), parse
            if first:
                source, port = self.add(first, 1400 + 80 * port, 410, 2, 2), 0
                self.line(parse, 2, source)
            self.line(source, port, pack)
            self.line(parse, 6, pack, 1)
            self.line(pack, 0, to)
        merge = self.add("t l", 1400, 505, 1, 1)
        for box in (one, all_, slide):
            self.line(box, 0, merge)
        self.ring(merge, 1400, ("who", "amt", "way"), "moves")
        # The script: a bang when the stored values are back, then one message for each control that a kit turns.
        self.line(self.device, 0, self.logic)
        self.line(self.logic, 1, self.hero)
        self.line(self.logic, 2, self.dsp)

    def ring(self, source, x, names, count):
        """Write lists of three numbers to sixteen places in turn. The running count goes last, and tells the voice what is new."""
        split, three = self.add("t b b l", x, 540, 1, 3, ["bang", "bang", ""]), self.add("unpack 0 0 0", x + 200, 570, 1, 3)
        four, turn, total = self.add("pack 0 0 0 0", x + 100, 640, 4, 1), self.add(f"counter 0 {PLACES - 1}", x + 100, 605, 5, 4, ["int", "", "", "int"]), self.add("counter 1 100000000", x, 605, 5, 4, ["int", "", "", "int"])
        self.line(source, 0, split)
        self.line(split, 2, three)
        for i in range(3):
            self.line(three, i, four, i + 1)
        self.line(split, 1, turn)
        self.line(turn, 0, four)
        route = self.add("route " + " ".join(str(i) for i in range(PLACES)), x + 100, 675, PLACES + 1, PLACES + 1)
        self.line(four, 0, route)
        for i in range(PLACES):
            box = self.add("target 0" + "".join(f", param {n}{i} ${k + 1}" for k, n in enumerate(names)), x + 100, 710 + 26 * i, 2, 1, maxclass="message")
            self.line(route, i, box)
            self.line(box, 0, self.dsp)
        self.line(split, 0, total)
        self.line(total, 0, self.voices_param(count, x, 640))

    def voice(self):
        """The builder's voice, but the DSP hears of hits only (velocity 0 then means: the device was switched off) and has no pitch."""
        doc = super().voice()["patcher"]
        ids = {b["box"].get("text"): b["box"]["id"] for b in doc["boxes"]}
        doc["boxes"] = [b for b in doc["boxes"] if b["box"]["id"] != ids["prepend pitch"]]
        doc["lines"] = [n for n in doc["lines"] if ids["prepend pitch"] not in (n["patchline"]["source"][0], n["patchline"]["destination"][0]) and n["patchline"]["destination"][0] != ids["prepend velocity"]]
        doc["lines"].append({"patchline": {"source": [ids["sel 0"], 1], "destination": [ids["prepend velocity"], 0]}})
        return {"patcher": doc}

    def present(self):
        usual, layout.plan = layout.plan, plan
        try:
            super().present()
        finally:
            layout.plan = usual
        turned = self.d.kit_ids()
        route = self.add("route " + " ".join(turned), 20, 1240, len(turned) + 1, len(turned) + 1)
        self.line(self.logic, 0, route)
        for i, name in enumerate(turned):
            put = self.add("prepend set", 20 + 90 * (i % 20), 1280 + 30 * (i // 20))
            self.line(route, i, put)
            self.line(put, 0, next(b["box"]["id"] for b in self.boxes if b["box"].get("varname") == name))


def plan(d):
    """The window: the drawn kit with its table of numbers below, one column for each drum, and three cards of dials."""
    m, left, wide, high = layout.M, 44, 52, 86
    hero = (m, m, left + 8 * wide, high)
    cards, labels, controls = [(m, m + high + 3, hero[2], layout.HEIGHT - 2 * m - high - 3)], [], {}
    for r, (title, ids) in enumerate(TABLE):
        y = cards[0][1] + 1 + 16.5 * r
        labels.append((title, (m + 3, y, left - 4, 15), 10, 0, None))
        for c, name in enumerate(ids):
            controls[name] = ((m + left + c * wide + 1, y, wide - 2, 15), 0)
    x = m + hero[2] + m
    for g, (cols, menus) in zip(d.groups[1:], ((4, {"kit": (0, 2, 4)}), (3, {"press_to": (1, 1, 1), "move_to": (2, 1, 1), "drum": (0, 2, 2), "keys": (2, 2, 1)}), (2, {}))):
        cards.append((x, m, cols * layout.COL + 4, layout.HEIGHT - 2 * m))
        labels.append((g.title, (x + 5, m + 2, cols * layout.COL - 4, 16), 11, 0, None))
        for i, name in enumerate(i for i in g.params if i not in menus):
            controls[name] = ((x + 4 + i % cols * layout.COL, layout.ROW_Y[i // cols], *layout.DIAL), 0)
        for name, (c, r, span) in menus.items():           # column, row (2 is the bottom row), columns wide
            at, y = x + 4 + c * layout.COL, layout.SMALL_Y if r == 2 else layout.ROW_Y[r] + 22
            controls[name] = ((at, y, span * layout.COL - 4, layout.SMALL_H), 0)
            labels.append((d.by_id[name].short, (at - 1, y - 15, span * layout.COL - 2, 14), 10, 0, name))
        x += cols * layout.COL + 4 + m
    return dict(size=(x, layout.HEIGHT), hero=hero, cards=cards, labels=labels, controls=controls, tab=None)


@dataclass
class Kit(Device):
    def kits(self):
        return json.loads(self.read("kits.json"))

    def kit_ids(self):
        """The controls that a kit turns. The drum that is chosen and how the pads answer stay as the player set them."""
        mine = {"kit", "drum", "keys", "touch", "press", "press_to", "move", "move_to"}
        return [p.id for p in self.params if p.id not in mine]

    def genexpr(self, file=None):
        """Writes the lines "// @events" and "// @history a b" of voice.genexpr out in full."""
        events = [f"Param {n}{i}(0, min=0, max=127);" for n in ("key", "val", "how", "who", "amt", "way") for i in range(PLACES)] + [f"Param {n}(0, min=0, max=100000000);" for n in ("count", "moves")]
        code = super().genexpr(file).replace("// @events\n", "\n".join(events) + "\n")
        return re.sub(r"^// @history (.*)$", lambda m: "\n".join(f"History {n}(0);" for n in m[1].split()), code, flags=re.M)

    def javascript(self, kind):
        if kind != "script":
            return super().javascript(kind)
        head = super().javascript("pager").split("\n")[0] + "\nvar P = " + json.dumps({p.id: p.default for p in self.params}) + ";\n"
        for kit in self.kits():
            if wrong := [i for i, v in kit["values"].items() if i not in self.kit_ids() or not self.by_id[i].lo <= v <= self.by_id[i].hi]:
                raise ValueError(f"{self.name}: kit {kit['name']} has no such control or value: {', '.join(wrong)}")
        head += "var IDS = " + json.dumps(self.kit_ids()) + ";\nvar KITS = " + json.dumps([k["values"] for k in self.kits()], separators=(",", ":")) + ";\n"
        return head + "function param(id, value) { P[id] = value; changed(id, value); }\n" + self.read(self.script)

    def build(self):
        patch = KitPatch(self)
        patch.doc["patcher"]["is_mpe"] = 1        # the builder sets this for MIDI effects alone
        return patch.doc, container.pack(container.KINDS[self.type], self.name, patch.doc, patch.files)


def table(row, unit, lo, hi, default, word, hint, **k):
    return [Float(f"{c}_{row}", f"{s} {word}", hint.format(s.lower()), lo, hi, default, unit, small=True, short=f"{b} {k.get('brief', word)}", curve=k.get("curve", 1)) for c, s, b in zip(COLUMNS, SPOKEN, BRIEF)]


def number(id, name, hint, default, lo=0, short=""):
    return Float(id, name, hint, lo, 100, default, "%", small=True, short=short)


KITS = json.loads((__import__("pathlib").Path(__file__).parent / "kits.json").read_text(encoding="utf-8"))
SHAPE = [
    number("punch", "Kick Punch", "How far the kick falls in pitch at the start. High values knock, 0 is a pure low tone.", 50, short="KickPunch"),
    number("wires", "Snare Wires", "How much the wires rattle, and for how long. At 0 the snare is a small tom.", 55, short="Snr Wires"),
    number("wood", "Rim Wood", "From a thin click to a round, hollow knock of wood.", 30),
    number("hands", "Clap Hands", "How far the hands of a clap lie apart. 0 is one tight slap, 100 a loose group.", 40, short="ClapHands"),
    number("drop", "Tom Drop", "How far the toms fall in pitch after the hit.", 40),
    number("metal", "Hat Metal", "From soft noise to ringing metal, for hats and cymbals.", 60),
    number("ping", "Cymbal Ping", "How clearly the stick is heard on the cymbals, over their wash.", 40, short="Cym Ping"),
    number("body", "Percussion Body", "Below 0 percussion turns to wood, above 0 to bells, and the shaker gets jingles.", 0, -100, "Perc Body"),
]
TUNE = table("tune", "st", -12, 12, 0, "Tune", "Tunes the {}, on top of Tune.")
LENGTH = table("ring", "%", 20, 400, 100, "Length", "How long the {} ring, on top of Length.", brief="Len", curve=2.25)
LEVEL = table("level", "dB", -30, 12, 0, "Level", "How loud the {} are beside the other drums.", brief="Vol")
TABLE = [(title, [p.id for p in row]) for title, row in (("Shape", SHAPE), ("Tune", TUNE), ("Length", LENGTH), ("Level", LEVEL))]
DRUMS = ("Whole Kit", "Kick", "Snare", "Rim", "Clap", "Low Tom", "High Tom", "Closed Hat", "Open Hat", "Crash", "Ride", "Percussion", "Shaker")

DEVICE = Kit(
    name="Drum Kit Lite", type="instrument", family="Drum",
    summary="A synthesized drum kit on the usual drum keys from C1, or one drum of it for a pad of a Drum Rack. Pressure and slide shape each drum while it rings.",
    params=[
        Float("tune", "Tune", "Tunes the whole kit.", -12, 12, 0, "st"),
        Choice("kit", "Kit", "Chooses a finished kit and turns all sound controls to it. What you changed by hand before is replaced.", [k["name"] for k in KITS]),
        Float("ring", "Length", "How long all drums ring. Short is tight and dry, long is loose and heavy.", 25, 400, 100, "%", curve=2.3),
        Float("snap", "Snap", "How much of the stick is heard at the start of each hit.", 0, 100, 50, "%"),
        Float("material", "Material", "What the drums are made of. 0 is a pure electronic tone, 50 a real skin with overtones, 100 bends into metal.", 0, 100, 30, "%"),
        Float("tone", "Tone", "Tilts the whole kit. Below 0 is darker and warmer, above 0 brighter.", -100, 100, 0, "%"),
        Float("drive", "Drive", "Pushes the kit into soft clipping. It gets denser and dirtier, and the peaks get lower.", 0, 30, 6, "dB"),
        Float("room", "Room", "A small room around the kit. At 0 it costs nothing.", 0, 100, 16, "%"),
        Choice("drum", "Drum", "Whole Kit puts every drum on its own key. The others play one drum on all keys, for a pad of a Drum Rack.", DRUMS),
        Float("level", "Output", "Output level, after everything else. The kit can never pass full scale.", -30, 0, -5, "dB"),
        Float("touch", "Velocity", "How much a soft hit is quieter. A soft hit is always duller too. At 0 all hits are equally loud.", 0, 100, 75, "%"),
        Float("human", "Human", "Small differences from hit to hit in pitch, length, colour and level, as a drummer makes them.", 0, 100, 30, "%"),
        Float("press", "Pressure", "How much a finger that leans on a pad changes the drum while it rings. Below 0, pitch goes down instead of up.", -100, 100, 50, "%", short="Press"),
        Choice("press_to", "Press To", "What pressure does. Auto: the kick rings on, the snare rolls, toms, rim and percussion rise, hats open, cymbals swell, clap and shaker go on. Swell keeps any drum sounding, Damp stops it.", ("Auto", "Pitch", "Damp", "Swell", "Ring"), short="Press To"),
        Float("move", "Slide", "How much sliding along a pad changes the drum. Below 0 it works the other way round.", -100, 100, 40, "%"),
        Choice("move_to", "Slide To", "What sliding does. Place goes from the middle of a drum to its edge. Length and Pitch count from where the finger landed.", ("Place", "Length", "Pitch"), short="Slide To"),
        *SHAPE, *TUNE, *LENGTH, *LEVEL,
        Float("size", "Room Size", "From a cupboard to a hall.", 0, 100, 35, "%", short="Size"),
        Float("width", "Width", "How far the drums of the whole kit stand apart, from left to right.", 0, 100, 60, "%"),
        Float("open_ring", "Open Hat Length", "How long the open hat rings, on top of Length and Hats Length.", 25, 400, 100, "%", curve=2.3, short="Open Len"),
        Choice("keys", "Keys", "With a single drum: Tuned plays it as a melody around C3, Fixed gives the same pitch on every key.", ("Tuned", "Fixed")),
    ],
    groups=[
        Group("Drums", [i for _, ids in TABLE for i in ids]),
        Group("Sound", ["tune", "ring", "open_ring", "snap", "material", "tone", "drive", "kit"]),
        Group("Play", ["touch", "human", "press", "move", "press_to", "move_to", "drum", "keys"]),
        Group("Room", ["room", "size", "width", "level"]),
    ],
    macros=["kit", "tune", "ring", "snap", "material", "tone", "drive", "room"],
    banks=[("Play", ["drum", "level", "touch", "human", "press", "press_to", "move", "move_to"]), *TABLE, ("Space", ["size", "width", "open_ring", "keys"])],
    dsp="voice.genexpr", script="kit.js", hero="hero.js", voices=1,
)
