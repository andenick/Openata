"""Electric Piano Lite. The voices need two things the builder does not make yet: a gen~ behind poly~ that serves all keys (bus.genexpr), and a script that
gives each note its voice, so that pressure and slide reach that note alone. It therefore brings its own small Patch, like Bridge.
"""
import json
import re
from dataclasses import dataclass

from builder import Choice, Device, Float, Group, Int, container
from builder.device import Patch

GROUPS = [("electronic", "Electronic", "house, techno, broken beats"), ("hiphop", "Hip-Hop", "chords and basses for beats"), ("ambient", "Ambient", "ambient and film"), ("songs", "Songs", "singer and band ballads, soul, pop"), ("bands", "Bands", "funk, rock, reggae, jazz")]


class TinePatch(Patch):
    def instrument(self):
        d = self.d
        voice = self.freeze("voice", ".maxpat", json.dumps(self.voice(), indent="\t", ensure_ascii=False), b"JSON")
        raw = self.add("prepend midi", 20, 475)
        self.logic = self.script("script", 20, 500, 4)
        self.chain(self.add("midiin", 20, 400, 1, 1, ["int"]), raw, self.logic)
        self.line(self.device, 0, self.logic)
        self.chain(self.leaving(), self.power, self.logic)
        keys = self.add(f"poly~ {voice} {d.voices}", 20, 640, 1, 2, ["signal"] * 2)
        self.dsp = self.gen(20, 690, d.genexpr("bus.genexpr"), f"{d.slug}-bus", "bus")
        out = self.add("plugout~", 20, 740, 2, 2, ["signal"] * 2)
        self.line(self.logic, 0, keys)
        self.line(self.logic, 1, self.dsp)
        self.line(self.logic, 3, self.hero)
        for i in (0, 1):
            self.line(keys, i, self.dsp, i)
            self.line(self.dsp, i, out, i)
        for port, name in ((2, "swing"), (3, "size")):
            snap = self.add("snapshot~ 33", 300 + 160 * port, 740, 2, 1, ["float"])
            self.line(self.dsp, port, snap)
            self.chain(snap, self.add(f"prepend meter {name}", 300 + 160 * port, 770), self.hero)

    def present(self):
        super().present()
        # Presets turn the controls. "set" keeps a control from answering; the script itself tells the sound.
        ids = [p.id for p in self.d.params]
        route = self.add("route " + " ".join(ids), 1000, 800, len(ids) + 1, len(ids) + 1, w=600)
        self.line(self.logic, 2, route)
        at = {b["box"].get("varname"): b["box"]["id"] for b in self.boxes}
        for i, name in enumerate(ids):
            put = self.add("prepend set", 1000 + 90 * (i % 9), 830 + 26 * (i // 9))
            self.line(route, i, put)
            self.line(put, 0, at[name])


@dataclass
class Tine(Device):
    def in_dsp(self, name, file=None):
        """Controls reach the sound through the script, never directly: poly~ is told first which voice is meant, and two senders could get mixed up."""
        return False if file is None and name in self.by_id else super().in_dsp(name, file)

    def presets(self):
        """{group: [(name, {id: value})]}, checked, every preset with every control of the sound."""
        menus, out = {g for g, *_ in GROUPS}, {g: [] for g, *_ in GROUPS}
        for p in json.loads(self.read("presets.json"))["presets"]:
            full = {q.id: q.default for q in self.params if q.id not in menus}
            for k, v in p["values"].items():
                q = self.by_id[k]
                v = q.items.index(v) if q.items else v
                if not q.lo <= v <= q.hi:
                    raise ValueError(f"preset {p['name']}: {k} = {v} is outside {q.lo} to {q.hi}")
                full[k] = v
            out[p["group"]].append((p["name"], full))
        return out

    def javascript(self, kind):
        if kind != "script":
            return super().javascript(kind)
        head = super().javascript("pager").split("\n", 1)[0] + "\n"
        presets = self.presets()
        sound = [p.id for p in self.params if p.id not in presets]
        voice, bus = ([i for i in sound if self.in_dsp(i, f)] for f in ("voice.genexpr", "bus.genexpr"))
        script = self.read("logic.js")
        if lost := [i for i in sound if i not in voice + bus and not re.search(rf"\bP\.{i}\b", script)]:
            raise ValueError(f"{self.name}: no code uses {', '.join(lost)}")
        flat = lambda x: json.dumps(x, separators=(",", ":"))
        head += f"var P = {flat({p.id: p.default for p in self.params})};\nvar VOICES = {self.voices}, VOICE = {flat(dict.fromkeys(voice, 1))}, BUS = {flat(dict.fromkeys(bus, 1))};\n"
        head += f"var SOUND = {flat(sound)};\nvar PRESETS = {flat({g: [list(v[i] for i in sound) for _, v in l] for g, l in presets.items()})};\n"
        return head + script

    def build(self):
        patch = TinePatch(self)
        patch.doc["patcher"]["is_mpe"] = 1
        return patch.doc, container.pack(container.KINDS[self.type], self.name, patch.doc, patch.files)


def names(group):
    from pathlib import Path
    return ("-", *(p["name"] for p in json.loads((Path(__file__).parent / "presets.json").read_text(encoding="utf-8"))["presets"] if p["group"] == group))


DEVICE = Tine(
    name="Electric Piano Lite", type="instrument", family="Synth",
    summary="An electric piano from hammer to speaker, struck tine or struck reed, with a pickup you can move. Press a held pad to push that note into a growl.",
    params=[
        *(Choice(g, name, f"Presets for {what}. Choosing one sets every other control; you can change them afterwards. The line at the top leaves the sound alone.", names(g)) for g, name, what in GROUPS),
        Choice("type", "Type", "Tine is a struck steel rod before a magnet: a bell on top, and it barks when hit hard. Reed is a steel tongue beside a charged plate: rounder, shorter, and it growls sooner. Counts from the next note.", ("Tine", "Reed")),
        Float("distance", "Pickup Distance", "Gap between pickup and tine. Close growls early, far is pure and mellow. The level stays about the same.", 0.3, 6, 1.4, "mm", curve=2, short="Distance"),
        Float("offset", "Pickup Offset", "Height of the pickup over the resting tine. At 0 the note sounds an octave up and hollow. Away from 0 it gets rounder.", -3, 3, 0.5, "mm", short="Offset"),
        Float("hardness", "Hardness", "Hammer tip, from soft felt to worn hard rubber. Harder brings out the bell and a clearer attack. Playing harder adds to it.", 0, 100, 45, "%"),
        Float("bell", "Bell", "Level of the chime at the start of each note. At 0 the attack is soft and plain. Reeds have little of it.", 0, 200, 80, "%"),
        Float("decay", "Decay", "How long a held C2 (key 48) rings, to 60 dB down. Higher keys ring shorter, lower ones longer, reeds about half as long.", 300, 40000, 18000, "ms", curve=3),
        Float("fall", "Release", "How long the felt damper takes to stop a note after the key is let go, to 60 dB down.", 30, 8000, 190, "ms", curve=3),
        Float("action", "Key Noise", "Thump of the hammer, and a softer one of the damper when you let go.", 0, 100, 25, "%"),
        Float("touch", "Velocity", "How much playing harder changes level and tone. At 0 every note is alike and hard.", 0, 100, 85, "%"),
        Float("wear", "Wear", "How unevenly the keys are set up. Each key keeps its own small faults in pickup, bell, ring time and level. The pitch stays exact. Counts from the next note.", 0, 100, 35, "%"),
        Int("tune", "Tune", "Transposes the keyboard. -12 is an octave lower. Counts at once, also for notes that ring.", -24, 24, 0, "st"),
        Float("drive", "Drive", "Pushes the preamp. Low settings round off hard chords, high ones growl. One note stays about as loud.", 0, 30, 6, "dB"),
        Float("tone", "Tone", "Tilts the balance around 900 Hz. Below 0 is warm, above 0 is bright.", -100, 100, 0, "%"),
        Float("speaker", "Speaker", "From the direct output at 0 to a small guitar cabinet at 100: no deep bass, more middle, less sizzle.", 0, 100, 40, "%"),
        Float("chorus", "Chorus", "Two slowly moving copies, left and right. Wide and soft. At 0 it is off.", 0, 100, 0, "%"),
        Float("room", "Room", "Amount of a small room around the speaker.", 0, 100, 12, "%"),
        Float("tremolo", "Tremolo", "Depth of the slow pulse. Stereo decides whether it moves from side to side or in level. The mod wheel adds to it.", 0, 100, 25, "%"),
        Float("speed", "Tremolo Rate", "Speed of the pulse. Needs Tremolo above 0.", 0.3, 12, 4.6, "Hz", curve=2, short="Rate"),
        Float("stereo", "Stereo", "Tremolo from side to side at 100, both sides together at 0.", 0, 100, 100, "%"),
        Choice("press_to", "Press To", "What pressing a held pad does to that note. Growl moves the pickup closer and keeps it ringing. Hold never lets it die. Mute chokes it. Swell takes the hammer away and lets pressure bring the note in. Tremolo deepens the pulse of all notes.", ("Growl", "Hold", "Tremolo", "Mute", "Swell")),
        Float("press_amt", "Press Depth", "How strongly pressure acts. Below 0, Growl moves the pickup away and softens the note.", -100, 100, 60, "%", short="Press"),
        Choice("slide_to", "Slide To", "What moving a finger up the pad does, with MPE pads. Offset moves the pickup of that note, Bell brings its chime in, Tremolo deepens the pulse of all notes.", ("Offset", "Bell", "Tremolo")),
        Float("slide_amt", "Slide Depth", "How strongly the position of the finger acts. Below 0 it acts the other way.", -100, 100, 40, "%", short="Slide"),
        Float("level", "Output", "Output level, after everything else. A ceiling behind it keeps every sound below full scale.", -24, 12, 0, "dB"),
    ],
    groups=[Group("Presets", ["songs", "bands", "electronic", "hiphop", "ambient"]), Group("Pickup", ["distance", "offset", "type"]), Group("Hammer", ["hardness", "bell", "action", "wear", "touch"]), Group("Ring", ["decay", "fall", "tune"]), Group("Amp", ["drive", "speaker", "tone", "chorus", "room", "level"]),
            Group("Tremolo", ["tremolo", "speed", "stereo"]), Group("Finger", ["press_amt", "slide_amt", "press_to", "slide_to"])],
    macros=["type", "distance", "hardness", "bell", "drive", "tremolo", "speed", "decay"],
    banks=[("Presets", [g for g, *_ in GROUPS]), ("Touch", ["press_to", "press_amt", "slide_to", "slide_amt", "touch", "fall", "action", "wear"]), ("Sound", ["offset", "tone", "speaker", "chorus", "room", "stereo", "tune", "level"])],
    dsp="voice.genexpr", hero="hero.js", hero_size=236, voices=16,
)
