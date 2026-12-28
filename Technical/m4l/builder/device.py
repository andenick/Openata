"""Declarative device definitions, and their translation to patcher JSON and .amxd bytes."""
import hashlib
import importlib.util
import json
import re
from dataclasses import dataclass, field
from pathlib import Path

from . import container, layout, theme

HERE = Path(__file__).parent
ROOT = HERE.parent
DEVICES = ROOT / "devices"
FONT = "Ableton Sans Medium"
# unit: (parameter_unitstyle, word used in the parameter's long name, spoken name)
UNITS = {"ms": (2, "ms"), "Hz": (3, "Hz"), "dB": (4, "dB"), "%": (5, "%"), "pan": (6, "Pan"), "st": (7, "st"), "note": (8, "Note")}
IMPLICIT = {"tempo": (120, 20, 999), "pitch": (60, 0, 127), "velocity": (0, 0, 127), "strike": (0, 0, 1e9), "bend": (0, -2, 2)}
CANVAS_TOOL = (152, 147)


@dataclass
class Param:
    """One Live parameter. `id` is the name in GenExpr and in P.<id>; `name` is what people and agents read."""
    id: str
    name: str
    hint: str
    default: float
    lo: float = 0
    hi: float = 1
    unit: str = ""
    curve: float = 1          # exponent: 3 suits frequency, 2 suits time
    short: str = ""           # at most 9 characters, readable on its own, because Push and the Live API show it
    items: tuple = ()
    kind: str = "float"       # float, int, choice, toggle
    small: bool = False       # number box instead of a dial
    hidden: bool = False      # not stored, not automatable (page selectors)
    stored_only: bool = False  # persistent editing state, outside automation and Push

    @property
    def long(self):
        word = UNITS[self.unit][1] if self.unit in UNITS else self.unit
        return self.name if not word or self.name.lower().endswith(word.lower()) else f"{self.name} {word}"

    @property
    def info(self):
        if self.items:
            return f"{self.hint} Choices: {', '.join(self.items)}. Default {self.items[int(self.default)]}."
        u = f" {self.unit}" if self.unit and self.unit != "pan" else ""
        return f"{self.hint} Range {self.lo:g} to {self.hi:g}{u}, default {self.default:g}{u}."


def Float(id, name, hint, lo, hi, default, unit="", **k):
    return Param(id, name, hint, default, lo, hi, unit, **k)


def Int(id, name, hint, lo, hi, default, unit="", **k):
    return Param(id, name, hint, default, lo, hi, unit, kind="int", **k)


def Choice(id, name, hint, items, default=0, **k):
    return Param(id, name, hint, default, 0, len(items) - 1, items=tuple(items), kind="choice", **k)


def preset_menu(file, group, name, what, **k):
    """A menu of the presets of one group, for Device.params. `file` is presets.json, for example Path(__file__).with_name("presets.json")."""
    names = [p["name"] for p in json.loads(Path(file).read_text(encoding="utf-8"))["presets"] if p["group"] == group]
    return Choice(group, name, f"Presets for {what}. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone.", ("-", *names), **k)


def Toggle(id, name, hint, default=0, **k):
    return Param(id, name, hint, default, 0, 1, items=("Off", "On"), kind="toggle", **k)


@dataclass
class Group:
    title: str
    params: list


class Page(Group):
    """A group shown one at a time, chosen with tabs. MIDI tools only."""


@dataclass
class Device:
    name: str
    type: str                                 # audio_effect, instrument, midi_effect, midi_generator, midi_transformation
    family: str                               # a key of theme.FAMILIES
    summary: str                              # one sentence, shown by agents and in the catalogue
    params: list
    groups: list
    macros: list                              # exactly 8 parameter ids (fewer if there are fewer): Push bank 1
    banks: list = field(default_factory=list)  # further [(name, [ids])]; made from the groups when empty
    dsp: str = ""                             # GenExpr file. For an instrument this is one voice.
    shared: str = ""                          # instruments: GenExpr file that runs once for all voices. Its out1, out2 ... are in1, in2 ... of every voice. A silent
                                              # voice stands still, so whatever must move alike in all voices (a chorus, a common drift) belongs here
    play: object = None                       # instruments: Play(...), a script that hands out the voices and leads every finger to its note. DEVICE_GUIDE.md, "Notes and fingers"
    bus: str = ""                             # with play: GenExpr file behind the voices, for what all notes share (amplifier, room). in1 and in2 are their sum; out1 and out2 are heard
    presets: str = ""                         # with play: JSON file {"presets": [{"name", "group", "values"}]}. Every group is the id of a menu, made with preset_menu()
    script: str = ""                          # JavaScript file: run() for tools, onNote() for MIDI effects, struck() and moved() for an instrument with play
    hero: str = ""                            # v8ui file: draw(w, h)
    hero_size: int = 168                      # width in an effect, height in a tool
    meters: dict = field(default_factory=dict)  # {name: outlet number from 3 of the gen~ (of the bus in an instrument)}, sent to the hero 30 times a second
    host_meter: bool = False                  # pass Set signature to a transport script
    tempo: bool = False                       # adds Param tempo (BPM) to the DSP
    beat: bool = False                        # adds plugphasor~ as the DSP's in3: a ramp from 0 to 1 every beat
    clock: str = ""                           # MIDI effects: a note value such as "16n" that calls tick(beats)
    raw: bool = False                         # MIDI effects: the script gets every MIDI message through onMidi(status, a, b) and Live treats the device as MPE
    writes: list = field(default_factory=list)  # with raw: parameter ids the script may set with turn(id, value)
    stores: str = ""                          # with raw: name under which Live keeps the script's getvalueof() in the Set
    voices: int = 8
    latency: int = 0                          # samples reported to Live
    engine: str = "v8"                        # "js" for Live 12.0 and 12.1; see DEVICE_GUIDE.md
    canvas: tuple = None                      # tools: width, height
    wiring: object = None                     # function(patch) that adds boxes no other device needs, after the standard wiring. See devices/lens
    opened_in_live: str = ""                  # set only after LIVE_TEST_CHECKLIST.md, e.g. "Live 12.3.2, 2027-01-10"
    folder: Path = None

    # ------------------------------------------------------------------ checks that need no Max
    def __post_init__(self):
        self.by_id = {p.id: p for p in self.params}
        self.tool = self.type in ("midi_generator", "midi_transformation")
        self.canvas = self.canvas or CANVAS_TOOL
        bad = []
        if self.type not in container.KINDS:
            bad.append(f"unknown type {self.type}")
        if self.family not in theme.FAMILIES:
            bad.append(f"unknown family {self.family}")
        if len(self.by_id) != len(self.params) or len({p.long for p in self.params}) != len(self.params):
            bad.append("parameter ids and names must be unique")
        for p in self.params:
            p.short = p.short or p.name
            if not re.fullmatch(r"[a-z][a-z0-9_]*", p.id) or p.id in IMPLICIT:
                bad.append(f"{p.id}: ids are lower_case and must not be {', '.join(IMPLICIT)}")
            if len(p.short) > 9 and not (self.tool or p.items):
                bad.append(f"{p.id}: short name '{p.short}' is longer than 9 characters")
            if len(p.hint) < 15 or not p.hint.endswith("."):
                bad.append(f"{p.id}: the hint must be a full sentence")
            if not p.lo <= p.default <= p.hi or p.lo >= p.hi:
                bad.append(f"{p.id}: default {p.default} is outside {p.lo} to {p.hi}")
            if p.kind == "int" and p.hi - p.lo > 255:
                bad.append(f"{p.id}: Live's integer parameters hold at most 256 steps")
            if p.stored_only and (p.hidden or p.kind != "float"):
                bad.append(f"{p.id}: stored-only state requires a saved float")
        placed = [i for g in self.groups for i in g.params]
        if sorted(placed) != sorted(self.by_id):
            bad.append(f"groups must place every parameter once; difference: {sorted(set(placed) ^ set(self.by_id)) or 'repeats'}")
        if len(self.macros) != min(8, len(self.params)) or set(self.macros) - set(self.by_id):
            bad.append("macros must name 8 parameters (or all of them if there are fewer)")
        if self.meters and (not (self.type == "audio_effect" or self.bus) or not self.hero or min(self.meters.values()) < 3):
            bad.append("meters need an audio effect or an instrument with a bus, a hero, and gen~ outlets from 3 up")
        if self.shared and self.type != "instrument":
            bad.append("shared needs an instrument")
        if self.play and self.type != "instrument" or (self.bus or self.presets) and not self.play:
            bad.append("play needs an instrument; bus and presets need play")
        if self.play and (lost := [p.id for p in self.play.params() if p.id not in self.by_id]):
            bad.append(f"params must contain *PLAY.params(); missing: {', '.join(lost)}")
        if (self.tempo or self.beat) and not self.dsp or self.beat and self.type != "audio_effect":
            bad.append("tempo needs a dsp file; beat needs an audio effect")
        if (self.writes or self.stores) and not self.raw or self.raw and self.type != "midi_effect" or set(self.writes) - set(self.by_id):
            bad.append("raw needs a MIDI effect; writes and stores need raw, and writes must name parameters")
        if bad:
            raise ValueError(f"{self.name}: " + "; ".join(bad))

    @property
    def slug(self):
        return self.folder.name

    @property
    def minimum_live(self):
        return "12.2" if self.engine == "v8" else "12.0"

    def read(self, name):
        return (self.folder / name).read_text(encoding="utf-8").strip() + "\n"

    def all_banks(self):
        rest = self.banks or [(g.title, g.params) for g in self.groups if set(g.params) - set(self.macros)]
        out = [("Main", self.macros)]
        for title, ids in rest:
            for i in range(0, len(ids), 8):
                out.append((title if len(ids) <= 8 else f"{title} {i // 8 + 1}", ids[i:i + 8]))
        if len(out) > 8:
            raise ValueError(f"{self.name}: {len(out)} Push banks, but only 8 are shown")
        return out

    # ------------------------------------------------------------------ sources
    def genexpr(self, file=None):
        """The full GenExpr: used library functions, the device's functions, generated Params, the rest."""
        file = file or self.dsp
        src = self.read(file)
        bare = re.sub(r"//[^\n]*|/\*.*?\*/", "", src, flags=re.S)
        lib = dict((m[1], m[0]) for m in re.finditer(r"^(\w+)\([^)]*\) \{\n.*?^\}\n", (HERE / "lib.genexpr").read_text(), re.S | re.M))
        used = [lib[n] for n in lib if re.search(rf"\b{n}\s*\(", bare) and not re.search(rf"^{n}\s*\([^)]*\)\s*\{{", bare, re.M)]
        params = [f"Param {p.id}({p.default!r}, min={p.lo!r}, max={p.hi!r});" for p in self.params if self.in_dsp(p.id, file)]
        params += [f"Param {n}({d}, min={lo}, max={hi:.0f});" for n, (d, lo, hi) in (IMPLICIT | (self.play.signals() if self.play else {})).items() if self.implicit(n, file) and not re.search(rf"\bParam\s+{n}\b", bare)]
        head = f"// {self.name}, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/{self.slug}/{file}\n"
        block = "\n".join(params) + "\n"
        if "// @params" not in src and re.search(r"^\w+\s*\([^)]*\)\s*\{", bare, re.M):
            raise ValueError(f"{self.name}: {file} defines functions, so mark where Params go with a line '// @params'")
        body = src.replace("// @params\n", block, 1) if "// @params" in src else block + src
        return head + "".join(used) + body

    def beside(self):
        """More files for the output folder that belong to the device but do not go into it: {path: bytes}."""
        return {}

    def in_dsp(self, name, file=None):
        return any(re.search(rf"\b{name}\b", re.sub(r"//[^\n]*|/\*.*?\*/", "", self.read(f), flags=re.S)) for f in ([file] if file else filter(None, (self.dsp, self.shared, self.bus))))

    def implicit(self, n, file=None):
        """Params that need no declaration: Live's tempo, what each voice hears of its note, and what Play sends."""
        every = n == "tempo" and self.tempo or bool(self.play) and n in self.play.goals
        return self.in_dsp(n, file) and (every or n != "tempo" and self.type == "instrument" and file not in filter(None, (self.shared, self.bus)))

    def javascript(self, kind):
        """kind: script, hero, pager. Returns the complete source of one JavaScript object."""
        head = f"// {self.name}, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\n"
        if kind == "pager":
            pages = [[f"{x}{i}" for i in g.params for x in ("", "label_")] for g in self.groups]
            return head + ("inlets = 1; outlets = 0;\nvar PAGES = " + json.dumps(pages) + ";\n"
                           "function page(n) {\n  for (var i = 0; i < PAGES.length; i++) for (var j = 0; j < PAGES[i].length; j++) {\n"
                           "    var o = this.patcher.getnamed(PAGES[i][j]); if (o) o.hidden = i === n ? 0 : 1;\n  }\n}\n")
        head += "var P = " + json.dumps({p.id: p.default for p in self.params}) + ";\n"
        head += 'function param(id, value) { P[id] = value; if (typeof changed === "function") changed(id, value); }\n'
        if kind == "hero":
            f = theme.field(self.family)
            head += "var T = " + json.dumps({k: [round(c / 255, 4) for c in theme.rgb(v)] for k, v in dict(f, ink=theme.INK, paper=theme.PAPER).items()}) + ";\n"
            head += "var NAME = " + json.dumps(self.name) + f", CANVAS = {json.dumps(self.tool)};\n"
            if not self.hero:                              # nothing to draw, but the colours still follow Live
                return head + "inlets = 1; outlets = 1;\n" + (HERE / "theme.js").read_text()
            return head + (HERE / "hero_prelude.js").read_text() + (HERE / "theme.js").read_text() + self.read(self.hero)
        if self.play:
            head = self.played(head.split("\n", 1)[0] + "\n")
        if self.tool:
            head += f"var GENERATOR = {'true' if self.type == 'midi_generator' else 'false'};\n"
        prelude, source = (HERE / ("tool_prelude.js" if self.tool else "voices.js" if self.play else "raw_prelude.js" if self.raw else "midi_prelude.js")).read_text(), self.script_source() if self.script else ""
        if self.clock and "follow_live" in self.by_id:
            prelude = prelude.replace("function power(on) {", "function power(on) {\n  if (!on) cancelLocal();")
            source += f"\nvar localStep = {4 / int(self.clock[:-1])};\n" + (HERE / "host_clock.js").read_text()
        if self.uses_meter():
            source += "\n" + (HERE / "host_meter.js").read_text()
        names = re.findall(r"^function (\w+)", prelude + source, re.M) + [n for m in re.finditer(r"^var ([^\n]*)", prelude + source, re.M) for n in re.findall(r"(?:^|, )(\w+)(?= =|,|;)", re.sub(r"\([^()]*\)|\[[^\]]*\]|\{[^}]*\}|\"[^\"]*\"", "", m[1]))]
        if twice := sorted({n for n in names if names.count(n) > 1}):
            raise ValueError(f"{self.name}: {', '.join(twice)} defined twice; the prelude and the parts of parts.js share one scope with {self.script}")
        return head + prelude + source

    def uses_meter(self):
        return self.host_meter or (self.tool and any(i == "meter" or i.endswith("_meter") for i in self.by_id))

    def played(self, head):
        """What stands above voices.js."""
        flat, presets = lambda x: json.dumps(x, separators=(",", ":")), self.all_presets()
        send, known = self.play.signals(), {f: [i for i in (*self.by_id, *self.play.goals, "tempo", "pitch") if self.in_dsp(i, f)] if f else [] for f in (self.dsp, self.shared, self.bus)}
        silent = [g for g in send if not self.in_dsp(g, self.dsp) and g not in self.play.shared] + [g for g in self.play.shared if g not in known[self.shared] + known[self.bus]]
        if silent:
            raise ValueError(f"{self.name}: Play sends {', '.join(silent)}, but no GenExpr file reads it")
        first = {p.id: p.default for p in self.params} | self.play.fixed() | ({"tempo": 120} if self.tempo else {})
        maps = "".join(f"{n} = {flat(dict.fromkeys(known[f], 1))}, " for n, f in (("VOICE", self.dsp), ("SHARED", self.shared), ("BUS", self.bus)))
        return head + (f"var P = {flat(first)};\nvar {maps}VOICES = {self.voices};\n" + self.play.javascript() +
                       f"var SOUND = {flat(self.sound())}, PRESETS = {flat({g: [[v[i] for i in self.sound()] for _, v in l] for g, l in presets.items()})};\n")

    def sound(self):
        """Ids of the controls that a preset sets: all but the preset menus and the chords, which belong to the player."""
        return [p.id for p in self.params if p.id not in self.preset_groups() and p.id not in ("chord", "spread", "strum")]

    def preset_groups(self):
        return list(dict.fromkeys(p["group"] for p in json.loads(self.read(self.presets))["presets"])) if self.presets else []

    def all_presets(self):
        """{menu: [(name, {id: value})]}, checked, every preset with every control of the sound."""
        out = {p.id: [] for p in self.params if p.id in self.preset_groups()}
        for p in json.loads(self.read(self.presets))["presets"] if self.presets else []:
            full = {i: self.by_id[i].default for i in self.sound()}
            if lost := [k for k in p["values"] if k not in full] + [g for g in [p["group"]] if g not in out]:
                raise ValueError(f"{self.name}: preset {p['name']}: no control {', '.join(lost)}")
            for k, v in p["values"].items():
                q = self.by_id[k]
                full[k] = v = q.items.index(v) if q.items else v
                if not q.lo <= v <= q.hi:
                    raise ValueError(f"{self.name}: preset {p['name']}: {k} = {v} is outside {q.lo} to {q.hi}")
            out[p["group"]].append((p["name"], full))
        for menu, l in out.items():
            if [n for n, _ in l] != list(self.by_id[menu].items[1:]):
                raise ValueError(f"{self.name}: the menu {menu} must be made with preset_menu()")
        return out

    def script_source(self):
        """The device script, after the shared pieces of parts.js that it names in a line "// @use ..."."""
        src, parts = self.read(self.script), {}
        for m in re.finditer(r"^// ==== (\w+)(?:: ([\w ]+))?\n(.*?)(?=^// ==== |\Z)", (HERE / "parts.js").read_text(), re.S | re.M):
            parts[m[1]] = ((m[2] or "").split(), m[3].strip() + "\n")
        wanted = [w for m in re.finditer(r"^// @use ([\w ]+)$", src, re.M) for w in m[1].split()]
        for w in wanted:                                   # grows while it runs
            if w not in parts:
                raise ValueError(f"{self.name}: builder/parts.js has no part '{w}', only {', '.join(parts)}")
            wanted += [n for n in parts[w][0] if n not in wanted]
        return "".join(text for name, (_, text) in parts.items() if name in wanted) + re.sub(r"^// @use .*\n", "", src, flags=re.M)

    # ------------------------------------------------------------------ outputs
    def build(self):
        """Return (patcher document, .amxd bytes). Deterministic: the same sources give the same bytes."""
        patch = Patch(self)
        return patch.doc, container.pack(container.KINDS[self.type], self.name, patch.doc, patch.files)


class Patch:
    """Collects boxes and lines. Positions matter: Max sends to several targets from right to left."""

    def __init__(self, d):
        self.d, self.boxes, self.lines, self.files = d, [], [], []
        self.wire()
        self.present()
        self.colours()
        self.doc = self.root()

    def add(self, text, x, y, ins=1, outs=1, types=None, maxclass="newobj", id=None, w=None, h=22, **extra):
        id = id or f"obj-{len(self.boxes) + 1}"
        b = {"id": id, "maxclass": maxclass, "numinlets": ins, "numoutlets": outs}
        if outs:
            b["outlettype"] = types or [""] * outs
        b["patching_rect"] = [x, y, w or max(40, 7 * len(text or "") + 12), h]
        if text is not None:
            b["text"] = text
        self.boxes.append({"box": {**b, **extra}})
        return id

    def line(self, a, ao, b, bi=0):
        self.lines.append({"patchline": {"source": [a, ao], "destination": [b, bi]}})

    def chain(self, *ids):
        for a, b in zip(ids, ids[1:]):
            self.line(a, 0, b, 0)

    def freeze(self, name, suffix, text, cc=b"TEXT"):
        """Add a file to the device. The hash in its name defeats Max's cache of older builds."""
        name = f"ct-{self.d.slug}-{name}-{hashlib.sha256(text.encode()).hexdigest()[:8]}{suffix}"
        self.files.append((name, cc, text.encode()))
        return name

    # ------------------------------------------------------------------ objects with code
    def script(self, kind, x, y, outs):
        code = self.d.javascript(kind)
        name = self.d.stores or ("Last Held Chord" if self.d.play and self.d.play.chord else "")
        if name and kind == "script":                      # Max's Parameter Mode for a script: Live stores getvalueof() and hands it to setvalueof()
            word = {"parameter_enable": 1}
            stored = {"saved_attribute_attributes": {"valueof": {"parameter_invisible": 1, "parameter_longname": name, "parameter_shortname": name, "parameter_type": 3}}}
        else:
            word, stored = {"parameter_enable": 0}, {}
        if self.d.engine == "v8":
            return self.add(None, x, y, 1, outs, maxclass="v8.codebox", w=420, h=120, code=code, filename="none", fontface=0, fontname="<Monospaced>", fontsize=11,
                            saved_object_attributes=word, varname=kind, **stored)
        name = self.freeze(kind, ".js", code)
        return self.add(f"js {name}", x, y, 1, outs, saved_object_attributes={"filename": name, **word}, varname=kind, **stored)

    def gen(self, x, y, code, title, name="dsp"):
        bare = re.sub(r"//[^\n]*", "", code)
        nin, nout = (max([int(n) for n in re.findall(rf"\b{k}(\d+)\b", bare)] or [1]) for k in ("in", "out"))
        boxes, lines = [], []

        def b(id, x, y, w, h, ins, outs, **k):
            boxes.append({"box": {"id": id, "numinlets": ins, "numoutlets": outs, **({"outlettype": [""] * outs} if outs else {}), "patching_rect": [x, y, w, h], **k}})
        for i in range(nin):
            b(f"in-{i + 1}", 20 + 120 * i, 20, 34, 22, 0, 1, maxclass="newobj", text=f"in {i + 1}")
            lines.append({"patchline": {"source": [f"in-{i + 1}", 0], "destination": ["code", i]}})
        b("code", 20, 60, 760, 480, nin, nout, maxclass="codebox", code=code, fontface=0, fontname="<Monospaced>", fontsize=12)
        for i in range(nout):
            b(f"out-{i + 1}", 20 + 120 * i, 560, 38, 22, 1, 0, maxclass="newobj", text=f"out {i + 1}")
            lines.append({"patchline": {"source": ["code", i], "destination": [f"out-{i + 1}", 0]}})
        sub = {"fileversion": 1, "appversion": APP, "classnamespace": "dsp.gen", "rect": [80, 100, 820, 640], "boxes": boxes, "lines": lines}
        return self.add(f"gen~ @title {title}", x, y, nin, nout, ["signal"] * nout, patcher=sub, varname=name)

    # ------------------------------------------------------------------ signal and message wiring
    def wire(self):
        d = self.d
        self.add(f"{d.name}, Common Tone. {d.summary} MIT OR Apache-2.0.", 20, 10, 1, 0, maxclass="comment", w=700, h=20)
        self.device = self.add("live.thisdevice", 20, 40, 1, 3, ["bang", "int", "int"])
        self.add("live.banks", 160, 40)
        self.hero = self.logic = self.dsp = None
        if d.hero:
            name = self.freeze("display", ".js", d.javascript("hero"))
            self.hero = self.add(None, 1000, 700, 1, 1, maxclass="v8ui" if d.engine == "v8" else "jsui", w=200, h=100, border=0, filename=name, ignoreclick=1, parameter_enable=0, varname="display",
                                 **({"embed": 0, "textfile": {"filename": name, "flags": 0, "embed": 0, "autowatch": 1}} if d.engine == "v8" else {}))
        getattr(self, d.type if not d.tool else "midi_tool")()
        if d.wiring:
            d.wiring(self)
        if d.tempo:
            self.tempo()
        if d.uses_meter():
            self.observe_script("signature_numerator", "hostNum", 1170)
            self.observe_script("signature_denominator", "hostDen", 1330)
        for n, port in d.meters.items():
            snap, pre = self.add("snapshot~ 33", 700, 560 + 30 * port, 2, 1, ["float"]), self.add(f"prepend meter {n}", 820, 560 + 30 * port)
            self.line(self.dsp, port - 1, snap)
            self.chain(snap, pre, self.hero)

    def audio_effect(self):
        d = self.d
        plug, out = self.add("plugin~", 20, 420, 2, 2, ["signal"] * 2), self.add("plugout~", 20, 640, 2, 2, ["signal"] * 2)
        self.dsp = self.gen(20, 520, d.genexpr(), d.slug)
        for i in (0, 1):
            self.line(plug, i, self.dsp, i)
            self.line(self.dsp, i, out, i)
        if d.beat:
            self.line(self.add("plugphasor~", 200, 420, 1, 1, ["signal"]), 0, self.dsp, 2)

    def midi_in(self):
        parse = self.add("midiparse", 20, 440, 1, 8, ["", "", "", "int", "int", "", "int", ""], w=160)
        self.line(self.add("midiin", 20, 400, 1, 1, ["int"]), 0, parse)
        return parse

    def raw_midi(self):
        """Every byte goes to the script. It answers through two pipes, for messages of three and of two bytes.
        A pipe fires its outlets right to left at one instant, so a message stays whole."""
        out, pre = self.add("midiout", 20, 720, 1, 0), self.add("prepend midi", 20, 475)
        self.line(self.add("midiin", 20, 400, 1, 1, ["int"]), 0, pre)
        self.logic = self.script("script", 20, 510, 5)
        self.chain(pre, self.logic)
        self.line(self.device, 0, self.logic)
        for port, size in ((0, 3), (1, 2)):
            pipe = self.add("pipe " + "0 " * size + "0.", 20 + 140 * port, 640, size + 1, size)
            self.line(self.logic, port, pipe)
            for i in range(size):
                self.line(pipe, i, out)
        self.line(self.logic, 4, out)                       # past the pipes, for what must leave at once when the device goes
        self.chain(self.leaving(), self.power, self.logic)
        if self.hero:
            self.line(self.logic, 2, self.hero)

    def leaving(self):
        """A trigger that gives 0 when the device is switched off (live.thisdevice's middle outlet, as documented) or freed, and 1 when it is on again.
        self.power turns it into the message "power" for the script."""
        both, off = self.add("t i i", 240, 460, 1, 2, ["int", "int"]), self.add("0", 340, 430, 2, 1, maxclass="message")
        self.power = self.add("prepend power", 300, 490)
        self.line(self.device, 1, both)
        self.chain(self.add("freebang", 340, 400, 1, 1, ["bang"]), off, both)
        return both

    def midi_effect(self):
        if self.d.raw:
            self.raw_midi()
            return self.ticks()
        d, parse = self.d, self.midi_in()
        fmt = self.add("midiformat", 20, 680, 7, 2, ["int", ""], w=160)
        self.line(fmt, 0, self.add("midiout", 20, 720, 1, 0))
        for i in range(1, 7):
            self.line(parse, i, fmt, i)
        self.logic = self.script("script", 20, 510, 2)
        pre, pipe, flush, pack = self.add("prepend note", 20, 475), self.add("pipe 0 0 0.", 20, 585, 3, 2), self.add("flush", 20, 615, 2, 2, ["int", "int"]), self.add("pack 0 0", 20, 645, 2, 1)
        self.chain(parse, pre, self.logic, pipe, flush, pack, fmt)
        self.line(pipe, 1, flush, 1)
        self.line(flush, 1, pack, 1)
        # Off or deleted: first the script falls silent, then what waits in the pipe is dropped, then flush ends what still sounds.
        off, split, clear = self.add("sel 0", 240, 540, 2, 2, ["bang", ""]), self.add("t b b", 240, 565, 1, 2, ["bang", "bang"]), self.add("clear", 140, 560, 2, 1, maxclass="message")
        first = self.leaving()
        self.line(first, 1, self.power)
        self.chain(first, off, split, flush)
        self.line(split, 1, clear)
        self.line(clear, 0, pipe)
        self.chain(self.power, self.logic)
        if self.hero:
            self.line(self.logic, 1, self.hero)
        self.ticks()

    def ticks(self):
        d = self.d
        if d.clock:
            timing = "follow_live" in d.by_id
            if timing:
                self.observe_script("tempo", "hostTempo", 1010)
            metro, clock = self.add(f"metro {d.clock} @quantize {d.clock} @active 1", 480, 400, 2, 1, ["bang"]), self.add("transport", 480, 440, 2, 9, ["int", "int", "float", "float", "float", "", "int", "float", ""], w=160)
            beats, tick = self.add("/ 480.", 560, 475, 2, 1, ["float"]), self.add("prepend hostTick" if timing else "prepend tick", 640, 475)
            self.line(metro, 0, clock)
            self.line(clock, 7, beats)
            self.chain(beats, tick, self.logic)
            word = self.add("prepend hostPlaying" if timing else "prepend playing", 640, 340)
            self.observe("is_playing", word, 640)
            self.line(word, 0, self.logic)

    def instrument_played(self):
        """With play every byte goes to the script (voices.js), and the script alone speaks to poly~ and to the gen~ before and behind it."""
        d = self.d
        voice = self.freeze("voice", ".maxpat", json.dumps(self.voice(), indent="\t", ensure_ascii=False), b"JSON")
        pre = self.add("prepend midi", 20, 475)
        self.logic = self.script("script", 20, 510, 6)
        self.chain(self.add("midiin", 20, 400, 1, 1, ["int"]), pre, self.logic)
        self.line(self.device, 0, self.logic)
        self.chain(self.leaving(), self.power, self.logic)
        self.shared = self.gen(420, 640, d.genexpr(d.shared), f"{d.slug}-shared", "shared") if d.shared else None
        lines = next(b["box"]["numoutlets"] for b in self.boxes if b["box"]["id"] == self.shared) if d.shared else 0
        keys = self.dsp = self.add(f"poly~ {voice} {d.voices}", 20, 690, 1 + lines, 2, ["signal"] * 2)
        self.line(self.logic, 0, keys)
        for i in range(lines):                             # inlet 1 is for messages alone
            self.line(self.shared, i, keys, 1 + i)
        if d.shared:
            self.line(self.logic, 4, self.shared)
        if d.bus:
            self.dsp = self.gen(20, 740, d.genexpr(d.bus), f"{d.slug}-bus", "bus")
            self.line(self.logic, 1, self.dsp)
        out = self.add("plugout~", 20, 790, 2, 2, ["signal"] * 2)
        for i in (0, 1):
            if d.bus:
                self.line(keys, i, self.dsp, i)
            self.line(self.dsp, i, out, i)
        if self.hero:
            self.line(self.logic, 3, self.hero)
        if d.play.chord:                                   # a strummed note waits here, not in the script, whose own timers are not as exact
            pipe = self.add("pipe 0 0.", 240, 640, 2, 1)
            self.line(self.logic, 5, pipe)
            self.chain(pipe, self.add("prepend due", 240, 670), self.logic)

    def instrument(self):
        if self.d.play:
            return self.instrument_played()
        d, parse = self.d, self.midi_in()
        voice = self.freeze("voice", ".maxpat", json.dumps(self.voice(), indent="\t", ensure_ascii=False), b"JSON")
        note = self.add("prepend midinote", 20, 475)
        common = self.gen(420, 475, d.genexpr(d.shared), f"{d.slug}-shared", "shared") if d.shared else None
        lines = next(b["box"]["numoutlets"] for b in self.boxes if b["box"]["id"] == common) if common else 0
        self.dsp = self.add(f"poly~ {voice} {d.voices} @steal 1", 20, 540, 1 + lines, 2, ["signal"] * 2)
        self.shared = common
        for i in range(lines):                             # inlet 1 is for messages alone
            self.line(common, i, self.dsp, 1 + i)
        # Keys that are let go while the device is off are never heard of, so switching it off lets go of all of them.
        off, up = self.add("sel 0", 300, 440, 2, 2, ["bang", ""]), self.add("target 0, param velocity 0", 300, 475, 2, 1, maxclass="message")
        self.line(self.device, 1, off)
        self.chain(off, up, self.dsp)
        out = self.add("plugout~", 20, 640, 2, 2, ["signal"] * 2)
        self.chain(parse, note, self.dsp)
        self.line(self.dsp, 0, out, 0)
        self.line(self.dsp, 1, out, 1)
        if d.in_dsp("bend"):
            expr = self.add("expr ($f1 - 64.) / 32.", 200, 475)
            self.line(parse, 5, expr)
            self.line(expr, 0, self.param_in("bend", 200, 505))

    def param_in(self, name, x, y):
        """A box that turns a number into a gen~ Param message. For an instrument it addresses every voice, each time, so load order cannot matter."""
        d = self.d
        if d.play:                                         # poly~ is told first which voice is meant; a second sender could come in between
            box = self.add(f"prepend param {name}", x, y)
            self.line(box, 0, self.logic)
            return box
        if d.shared and d.in_dsp(name, d.shared):
            box = self.add(f"prepend {name}", x, y)
            self.line(box, 0, self.shared)
            if not d.in_dsp(name, d.dsp):
                return box
            both = self.add("t f f", x, y - 22, 1, 2, ["float", "float"])
            self.line(both, 0, box)
            self.line(both, 1, self.voices_param(name, x + 60, y))
            return both
        if d.type == "instrument":
            return self.voices_param(name, x, y)
        box = self.add(f"prepend {name}", x, y)
        self.line(box, 0, self.dsp)
        return box

    def voices_param(self, name, x, y):
        box = self.add(f"target 0, param {name} $1", x, y, 2, 1, maxclass="message")
        self.line(box, 0, self.dsp)
        return box

    def voice(self):
        """The poly~ voice. in 1 gets a pitch/velocity list from midinote, or \"param <name> <value>\".
        A silent voice costs nothing: "mute 1" to thispoly~ stops its signal processing (a plain 0 only marks it as free; Max reference, thispoly~).
        It is woken by a note, and for 0.6 s by a control, so that the smoothing of that control is over before the next note."""
        outer, d = (self.boxes, self.lines), self.d
        self.boxes, self.lines = [], []
        note = self.add("route param", 20, 40, 2, 2)
        self.line(self.add("in 1", 20, 10, 0, 1), 0, note)
        turned = self.add("t b l", 20, 270, 1, 2, ["bang", ""])
        split, dsp = self.add("unpack 0 0", 20, 60, 1, 2, ["int", "int"]), self.gen(20, 300, d.genexpr(), d.slug)
        self.line(note, 1, split)
        self.line(note, 0, turned)
        self.line(turned, 1, dsp)
        for i in range(max([int(n) for n in re.findall(r"\bin(\d+)\b", re.sub(r"//[^\n]*", "", d.read(d.dsp)))] or [0])):
            self.line(self.add(f"in~ {i + 2}", 100 + 80 * i, 10, 1, 1, ["signal"]), 0, dsp, i)
        for port, name in ((1, "velocity"), (0, "pitch")):
            pre = self.add(f"prepend {name}", 20 + 130 * port, 180)
            self.line(split, port, pre)
            self.line(pre, 0, dsp)
        # strike counts note-ons, so a stolen or repeated note still triggers.
        on = self.add("sel 0", 300, 100, 2, 2, ["bang", ""])
        trig = self.add("t b b", 300, 130, 1, 2, ["bang", "bang"])
        self.line(split, 1, on)
        self.line(on, 1, trig)
        # Awake and busy at a note. While out3 is above -100 dB, the first delay is started again and again. When it ends the voice is free,
        # and half a second later, when filters and delays behind out3 have run empty too, it stops.
        state, start = self.add("thispoly~", 420, 560, 1, 3, ["int"] * 3), self.add("mute 0, 1", 500, 160, 2, 1, maxclass="message")
        alive, keep, stay = self.add("t b b", 420, 390, 1, 2, ["bang", "bang"]), self.add("delay 100", 420, 450, 2, 1, ["bang"]), self.add("stop", 560, 420, 2, 1, maxclass="message")
        over, free, rest, stop = self.add("t b b", 420, 480, 1, 2, ["bang", "bang"]), self.add("0", 500, 510, 2, 1, maxclass="message"), self.add("delay 500", 420, 510, 2, 1, ["bang"]), self.add("mute 1", 420, 535, 2, 1, maxclass="message")
        noted, woken = self.add("t b b", 420, 130, 1, 2, ["bang", "bang"]), self.add("t b b", 20, 500, 1, 2, ["bang", "bang"])
        awake = self.add("mute 0", 120, 530, 2, 1, maxclass="message")
        self.line(trig, 1, noted)
        self.line(noted, 1, start)
        self.line(noted, 0, alive)
        self.line(start, 0, state)
        self.line(alive, 1, stay)
        self.line(stay, 0, rest)
        self.chain(alive, keep, over, rest, stop, state)
        self.line(over, 1, free)
        self.line(free, 0, state)
        self.chain(turned, woken, rest)
        self.line(woken, 1, awake)
        self.line(awake, 0, state)
        if d.in_dsp("strike"):
            count, pre = self.add("counter 1 100000000", 300, 160, 5, 4, ["int", "", "", "int"]), self.add("prepend strike", 300, 200)
            self.line(trig, 0, count)
            self.chain(count, pre, dsp)
        for i in (1, 2):
            self.line(dsp, i - 1, self.add(f"out~ {i}", 20 + 80 * i, 420, 1, 0))
        snap, level, heard = self.add("snapshot~ 20", 300, 330, 2, 1, ["float"]), self.add("> 0.00001", 300, 360, 2, 1, ["int"]), self.add("sel 1", 300, 390, 2, 2, ["bang", ""])
        self.line(dsp, 2, snap)
        self.chain(snap, level, heard, alive)
        # A held note that had died away can come back, for example when Sustain is turned up. Then the voice is busy again.
        self.chain(heard, self.add("1", 340, 420, 2, 1, maxclass="message"), state)
        doc = {"patcher": {"fileversion": 1, "appversion": APP, "classnamespace": "box", "rect": [80, 80, 700, 500], "boxes": self.boxes, "lines": self.lines}}
        self.boxes, self.lines = outer
        return doc

    def midi_tool(self):
        """live.miditool.in -> script -> live.miditool.out, all in one synchronous call chain."""
        self.source, sink = self.add("live.miditool.in", 20, 440, 1, 2), self.add("live.miditool.out", 20, 680, 1, 0)
        self.logic = self.script("script", 20, 510, 2)
        for port, word in ((1, "context"), (0, "notes")):          # context arrives first, because outlets fire right to left
            msg = self.add(f"{word} $2", 20 + 110 * port, 475, 2, 1, maxclass="message")
            self.line(self.source, port, msg)
            self.line(msg, 0, self.logic)
        self.line(self.logic, 0, sink)
        if self.hero:
            self.line(self.logic, 1, self.hero)
        self.again = self.add("qlim 20", 240, 440, 2, 1)
        self.line(self.again, 0, self.source)

    def observe(self, name, target, x):
        """Sends a property of the Set to a box, now and whenever it changes. The same chain appears in Ableton's own devices."""
        path, lp = self.add("path live_set", x, 40, 2, 1, maxclass="message"), self.add("live.path", x, 70, 1, 3)
        t, prop = self.add("t b l", x, 100, 1, 2, ["bang", ""]), self.add(f"property {name}", x, 130, 2, 1, maxclass="message")
        obs = self.add("live.observer", x, 160, 2, 2, saved_object_attributes={"_persistence": 0})
        self.chain(self.device, path, lp, t, prop, obs, target)
        self.line(t, 1, obs, 1)

    def observe_script(self, name, method, x):
        word = self.add("prepend " + method, x, 190)
        self.observe(name, word, x)
        self.line(word, 0, self.logic)

    def tempo(self):
        """Live's tempo as Param tempo."""
        self.observe("tempo", self.param_in("tempo", 420, 190), 420)
        if self.d.in_dsp("live_num"):
            self.observe("signature_numerator", self.param_in("live_num", 1170, 190), 1170)
            self.observe("signature_denominator", self.param_in("live_den", 1330, 190), 1330)

    # ------------------------------------------------------------------ controls
    def present(self):
        d, plan = self.d, layout.plan(self.d)
        self.width, self.height = plan["size"]
        paged = plan["tab"] is not None
        for r, colour in [((0, 0, self.width, self.height), theme.GROUND)] + [(c, theme.RAISED) for c in plan["cards"]]:
            self.add(None, 1400, 40, 1, 0, maxclass="panel", w=80, h=60, angle=270.0, background=1, bgcolor=theme.rgba(colour), ignoreclick=1, mode=0, presentation=1, presentation_rect=list(r), proportion=0.5,
                     rounded=0 if colour == theme.GROUND else 6)
        for text, r, size, page, owner in plan["labels"]:
            self.add(text, 1400, 140, 1, 0, maxclass="live.comment", w=80, h=18, fontname=FONT, fontsize=size, textcolor=theme.rgba(theme.INK if size > 10 else theme.MUTED), textjustification=0, fontface=int(size > 10),
                     presentation=1, presentation_rect=list(r), **({"varname": f"label_{owner}"} if owner else {}), **({"hidden": 1} if page else {}))
        if self.hero:
            next(b["box"] for b in self.boxes if b["box"]["id"] == self.hero).update(presentation=1, presentation_rect=list(plan["hero"]))
        for n, p in enumerate(d.params):
            x, y = 20 + 130 * (n % 9), 200 + 90 * (n // 9)
            rect, page = plan["controls"][p.id]
            ctl = self.control(p, x, y, rect, page)
            to_dsp, to_hero = d.in_dsp(p.id) and not d.play, bool(self.hero)
            if self.logic or to_hero:
                pre = self.add(f"prepend param {p.id}", x, y + 65)
                if d.tool:
                    t = self.add("t b f", x, y + 45, 1, 2, ["bang", "float"])
                    self.line(ctl, 0, t)
                    self.line(t, 1, pre)
                    self.line(t, 0, self.again)
                else:
                    self.line(ctl, 0, pre)
                for target in filter(None, (self.logic, self.hero)):
                    self.line(pre, 0, target)
            if to_dsp:
                self.line(ctl, 0, self.param_in(p.id, x, y + 45))
            if not (to_dsp or self.logic):
                raise ValueError(f"{d.name}: parameter {p.id} is not used by {d.dsp or d.script}")
        if d.writes:
            route = self.add("route " + " ".join(d.writes), 480, 640, len(d.writes) + 1, len(d.writes) + 1)
            self.line(self.logic, 3, route)
            for i, w in enumerate(d.writes):
                put = self.add("prepend set", 480 + 100 * i, 680)
                self.line(route, i, put)
                self.line(put, 0, next(b["box"]["id"] for b in self.boxes if b["box"].get("varname") == w))
        if d.presets:                                      # a preset turns the controls. "set" keeps a control from answering; the script itself tells the sound
            ids, at = [*d.preset_groups(), *d.sound()], {b["box"].get("varname"): b["box"]["id"] for b in self.boxes}
            route = self.add("route " + " ".join(ids), 1000, 800, len(ids) + 1, len(ids) + 1, w=600)
            self.line(self.logic, 2, route)
            for i, name in enumerate(ids):
                put = self.add("prepend set", 1000 + 90 * (i % 9), 830 + 26 * (i // 9))
                self.line(route, i, put)
                self.line(put, 0, at[name])
        if paged:
            p = Param("page", "Page", "Chooses which controls are shown. It does not change the result.", 0, 0, len(d.groups) - 1, items=tuple(g.title for g in d.groups), kind="tab", hidden=True, short="Page")
            tab, pre = self.control(p, 1000, 440, plan["tab"], 0), self.add("prepend page", 1000, 480)
            pager = self.script("pager", 1000, 520, 0)
            self.chain(tab, pre, pager)
            if self.hero:
                self.line(pre, 0, self.hero)
        if d.script or d.play:                             # the author's rule for unused controls, checked on the source text
            src = d.script_source() if d.script else ""
            known = {*d.preset_groups(), *(p.id for p in d.play.params())} if d.play else ()
            for p in d.params:
                if p.id not in known and not d.in_dsp(p.id) and not re.search(rf"\b{p.id}\b", src) and not re.search(rf"P\[.*{re.escape(re.sub(r'_?[a-z0-9]$', '', p.id))}", src):
                    raise ValueError(f"{d.name}: parameter {p.id} is not used by {d.script or d.dsp}")

    def control(self, p, x, y, rect, page):
        field, ink, paper = theme.field(self.d.family), theme.rgba(theme.INK), theme.rgba(theme.PAPER)
        v = {"parameter_longname": p.long, "parameter_shortname": p.short, "parameter_info": p.info, "parameter_annotation_name": p.name, "parameter_initial": [p.default], "parameter_initial_enable": 1, "parameter_linknames": 0}
        look = {"textcolor": ink, "bordercolor": theme.rgba(theme.LINE), "focusbordercolor": ink}
        if p.items:
            v |= {"parameter_type": 2, "parameter_enum": list(p.items), "parameter_mmax": len(p.items) - 1, "parameter_modmode": 0}
        else:
            style = UNITS.get(p.unit, (9 if p.unit else 1 if p.kind == "float" else 0,))[0]
            plain = p.unit == "st" and p.lo >= 0           # Live's own semitone style writes a plus sign, which is wrong for a distance
            style = 9 if plain else style
            v |= {"parameter_type": int(p.kind == "int"), "parameter_unitstyle": style, "parameter_mmin": float(p.lo), "parameter_mmax": float(p.hi), "parameter_modmode": 4 if p.kind == "int" else 3}
            if style == 9:
                v["parameter_units"] = p.unit
            if p.curve != 1:
                v["parameter_exponent"] = float(p.curve)
        if p.hidden:
            v["parameter_invisible"] = 2
        if p.stored_only:
            v.update(parameter_invisible=1, parameter_modmode=0)
        if p.kind == "tab":
            cls, outs, types = "live.tab", 3, ["", "", "float"]
            look |= {"activebgcolor": paper, "activebgoncolor": theme.rgba(field["field"]), "textoncolor": ink, "num_lines_patching": 1, "num_lines_presentation": 1}
            v["parameter_unitstyle"] = 0
        elif p.kind == "toggle":
            cls, outs, types = "live.text", 2, ["", ""]
            look |= {"mode": 1, "text": "Off" if self.d.tool else p.short, "texton": "On" if self.d.tool else p.short, "activebgcolor": paper, "activebgoncolor": theme.rgba(field["field"]), "activetextcolor": ink, "activetextoncolor": ink}
        elif p.kind == "choice":
            cls, outs, types = "live.menu", 3, ["", "", "float"]
            look |= {"activebgcolor": paper, "hltcolor": theme.rgba(field["field"]), "tricolor": ink}
        elif p.small or self.d.tool:
            cls, outs, types = "live.numbox", 2, ["", "float"]
            look |= {"appearance": 3 if p.lo < 0 < p.hi else 2, "activebgcolor": paper, "activeslidercolor": theme.rgba(field["field"])}
        else:
            cls, outs, types = "live.dial", 2, ["", "float"]
            look |= {"activedialcolor": ink, "activefgdialcolor": theme.rgba(theme.LINE), "activeneedlecolor": ink}
        return self.add(look.pop("text", None), x, y, 1, outs, types, maxclass=cls, w=rect[2], h=rect[3], varname=p.id, parameter_enable=1, annotation=p.info, annotation_name=p.name, fontname=FONT, fontsize=10.0,
                        presentation=1, presentation_rect=list(rect), saved_attribute_attributes={"valueof": dict(sorted(v.items()))}, **look, **({"hidden": 1} if page else {}))

    def colours(self):
        """Everything of the window hears of the colours that theme.js works out when Live's theme changes: route -> "textcolor $1 $2 $3 $4" -> the controls."""
        route, sent = self.add("route " + " ".join(theme.ROLES), 1640, 60, len(theme.ROLES) + 1, len(theme.ROLES) + 1), {}
        self.line(self.hero or self.script("hero", 1640, 20, 1), 0, route)
        for b in [b["box"] for b in self.boxes if b["box"].get("presentation")]:
            for attribute, role in theme.follows(b).items():
                if (attribute, role) not in sent:
                    sent[attribute, role] = self.add(f"{attribute} $1 $2 $3 $4", 1640, 100 + 30 * len(sent), 2, 1, maxclass="message")
                    self.line(route, theme.ROLES.index(role), sent[attribute, role])
                self.line(sent[attribute, role], 0, b["id"])

    # ------------------------------------------------------------------ the document
    def root(self):
        d, ids = self.d, {b["box"].get("varname"): b["box"]["id"] for b in self.boxes}
        params = {ids[p.id]: [p.long, p.short, 0] for p in d.params}
        toggles = [p.long for p in d.params if p.kind == "toggle"][:7]
        fill = lambda names: (names + ["-"] * 8)[:8]
        params["parameterbanks"] = {str(i): {"index": i, "name": name, "parameters": fill([d.by_id[x].long for x in ids_]), "buttons": fill(["-"] + toggles if i == 0 else [])}
                                    for i, (name, ids_) in enumerate(d.all_banks())}
        params["inherited_shortname"] = 1
        w, h = self.width, self.height
        return {"patcher": {
            "fileversion": 1, "appversion": APP, "classnamespace": "box", "rect": [100, 100, 1500, 800], "openrect": [0, 0, w, h], "openrectmode": 0, "bglocked": 0, "openinpresentation": 1,
            "default_fontsize": 10, "default_fontface": 0, "default_fontname": FONT, "gridonopen": 1, "gridsize": [8, 8], "gridsnaponopen": 1, "boxanimatetime": 500, "devicewidth": 0 if d.tool else w, "integercoordinates": 1,
            "description": d.summary, "digest": d.summary, "tags": f"Common Tone {d.family}",
            "boxes": self.boxes, "lines": self.lines, "parameters": params, "dependency_cache": [], "latency": d.latency, "is_mpe": int(d.raw or bool(d.play)), "external_mpe_tuning_enabled": 0,
            "minimum_live_version": d.minimum_live, "minimum_max_version": "9" if d.minimum_live == "12.2" else "8.6", "platform_compatibility": 0,
            "project": {"version": 1, "creationdate": container.FIXED_TIME, "modificationdate": container.FIXED_TIME, "viewrect": [0, 0, 300, 500], "autoorganize": 1, "hideprojectwindow": 1,
                        "showdependencies": 1, "autolocalize": 0, "contents": {"patchers": {}}, "layout": {}, "searchpath": {}, "detailsvisible": 0,
                        "amxdtype": int.from_bytes(container.KINDS[d.type], "big"), "readonly": 0, "devpathtype": 0, "devpath": ".", "sortmode": 0, "viewmode": 0, "includepackages": 0},
            "autosave": 0}}


APP = {"major": 9, "minor": 1, "revision": 5, "architecture": "x64", "modernui": 1}


def slugs(folder=DEVICES):
    return sorted(p.parent.name for p in Path(folder).glob("*/device.py"))


def load(slug, folder=DEVICES):
    """Import devices/<slug>/device.py and return its DEVICE."""
    path = Path(folder) / slug / "device.py"
    spec = importlib.util.spec_from_file_location(f"ct_device_{slug.replace('-', '_')}", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.DEVICE.folder = path.parent
    return module.DEVICE
