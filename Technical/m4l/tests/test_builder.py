"""Builder, container and validator tests. Run: python3 -m unittest discover -s tests"""
import copy
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from builder import Device, Float, Group, Play, Toggle, container, load, slugs, theme  # noqa: E402
from builder.device import DEVICES  # noqa: E402
from check import validate  # noqa: E402

FIX = HERE / "fixtures"


class Container(unittest.TestCase):
    def test_bytes_follow_the_documented_layout(self):
        b = container.pack(b"aaaa", "X", {"a": 1})
        self.assertEqual(b[:32], b"ampf\4\0\0\0aaaameta\4\0\0\0\0\0\0\0ptch" + (len(b) - 32).to_bytes(4, "little"))
        self.assertTrue(b.endswith(b"\n\0"))
        b = container.pack(b"natt", "X", {"a": 1}, [("f.js", b"TEXT", b"hello")])
        self.assertEqual(b[20:24] + b[32:48], b"\7\0\0\0mx@c" + (16).to_bytes(4, "big") + bytes(4) + b[44:48])
        u = container.unpack(b)
        self.assertEqual([(f["name"], f["type"], f["flag"]) for f in u["files"]], [("X.amxd", b"JSON", 0x11), ("f.js", b"TEXT", 0)])
        self.assertEqual(u["files"][1]["data"], b"hello")

    def test_broken_files_are_refused(self):
        b = container.pack(b"aaaa", "X", {"a": 1}, [("f.js", b"TEXT", b"hello")])
        for broken in (b[:-3], b"RIFF" + b[4:], b[:28] + b"\xff\xff\0\0" + b[32:]):
            self.assertRaises((ValueError, KeyError), container.unpack, broken)


class Identity(unittest.TestCase):
    def test_lite_instruments_follow_the_rebuild_on_push(self):
        plan = json.loads((HERE.parents[1] / "docs/tools.json").read_text(encoding="utf-8"))
        tools = {t["tool"]: t for t in plan["tools"] if t["kind"] == "instrument"}
        # Host slot -> Lite control. Keep a device-specific control where there is no equivalent,
        # e.g. Kit instead of the full Drum Kit's per-pad editing selector.
        local = {
            "synth_lite": dict(wave="wave_1"),
            "bend_m": dict(wave="shape_a", cutoff="warp", resonance="shape_b", filter_env="sweep", release="fall"),
            "nettle_m": dict(wave="form", env="env_mod", slide_time="glide"),
            "hearth_m": dict(low="stops", middle="speed", high="phaser", release="fall", ensemble="depth", space="age"),
            "hollow_m": dict(interval="stack", wildness="cross", feedback="again"),
            "weather_m": dict(colour="tone", space="ring"),
            "anvil_m": dict(material="shape", hardness="hard", brightness="material", hit="place", ring="decay", space="slack"),
            "rudiment_m": dict(pad="kit", length="ring"),
        }
        for entry in plan["devices"]:
            if entry.get("tool") not in tools:
                continue
            slug = entry["from"]
            with self.subTest(slug=slug):
                d = load(slug, DEVICES)
                self.assertEqual(d.name, entry["name"])
                slots = tools[entry["tool"]]["slots"][:8]
                ids = [local.get(slug, {}).get(s["id"], s["id"]) for s in slots]
                banks = d.build()[0]["patcher"]["parameters"]["parameterbanks"]
                self.assertEqual(banks["0"]["parameters"], [d.by_id[i].long for i in ids])
                banked = [n for b in banks.values() for n in b["parameters"] if n != "-"]
                self.assertCountEqual(banked, [p.long for p in d.params])

    def test_colours_come_from_the_plugins_theme(self):
        self.assertEqual(len(theme.FAMILIES), 10)
        for h in [*theme.FAMILIES.values(), theme.INK, theme.PAPER, theme.GROUND, theme.LINE, theme.MUTED]:
            self.assertRegex(h, r"^#[0-9A-F]{6}$")

    def test_text_is_readable_on_every_field(self):
        for f in theme.FAMILIES:
            self.assertGreaterEqual(theme.contrast(theme.INK, theme.field(f)["field"]), 6)
        self.assertGreaterEqual(theme.contrast(theme.MUTED, theme.GROUND), 4.5)


def small(**k):
    base = dict(name="Tiny", type="audio_effect", family="Tone", summary="A test.", params=[Float("cut", "Cut", "Where the filter turns.", 20, 2000, 100, "Hz")], groups=[Group("One", ["cut"])], macros=["cut"], dsp="d.genexpr")
    d = Device(**{**base, **k})
    d.folder = Path(tempfile.mkdtemp())
    (d.folder / "d.genexpr").write_text("out1 = lowpass(in1, cut);\nout2 = lowpass(in2, cut);\n")
    return d


class Definitions(unittest.TestCase):
    def test_mistakes_are_named(self):
        hint = "A long enough hint."
        for change, words in [
            (dict(params=[Float("cut", "Cut", "short", 0, 1, 0)]), "full sentence"), (dict(params=[Float("cut", "Cut", hint, 0, 1, 5)]), "outside"), (dict(params=[Float("Cut", "Cut", hint, 0, 1, 0)], groups=[Group("G", ["Cut"])], macros=["Cut"]), "lower_case"),
            (dict(groups=[]), "groups must place"), (dict(macros=[]), "macros"), (dict(family="Blue"), "family"), (dict(params=[Float("cut", "Cut", hint, 0, 1, 0, short="Much too long")]), "9 characters"), (dict(tempo=True, dsp=""), "tempo"),
        ]:
            self.assertRaisesRegex(ValueError, words, small, **change)
        self.assertRaisesRegex(ValueError, "not used", lambda: small(params=[Float("cut", "Cut", hint, 0, 1, 0), Toggle("idle", "Idle", hint)], groups=[Group("G", ["cut", "idle"])], macros=["cut", "idle"]).build())

    def test_only_used_library_functions_are_copied(self):
        code = small().genexpr()
        self.assertIn("lowpass(x, hz) {", code)
        self.assertNotIn("svf(", code)
        self.assertIn("Param cut(100, min=20, max=2000);", code)

    def test_names_carry_units_and_hints_carry_ranges(self):
        p = small().params[0]
        self.assertEqual((p.long, p.info), ("Cut Hz", "Where the filter turns. Range 20 to 2000 Hz, default 100 Hz."))


class Playing(unittest.TestCase):
    """What Play and the fields around it refuse, and what reaches the voice."""

    def tiny(self, play, voice="out1 = sin(twopi * phasor(mtof(pitch + bend))) * (velocity > 0) * (1 + glow);\nout2 = out1;\nout3 = velocity;\n", **k):
        d = small(type="instrument", dsp="d.genexpr", play=play, **{"params": [Float("cut", "Cut", "Where the filter turns.", 20, 2000, 100, "Hz"), *play.params()], "groups": [Group("One", ["cut"]), *play.groups()], "macros": [p.id for p in play.params()][:7] + ["cut"], **k})
        (d.folder / "d.genexpr").write_text(voice + "out3 = out3 + cut * 0;\n")
        return d

    def test_mistakes_are_named(self):
        for change, words in [(dict(press=("glow", 50)), "no goal 'glow'"), (dict(menus=("thumb",)), "unknown source 'thumb'"), (dict(goals={"a": "Much too long"}), "6 characters"), (dict(shared=("a",)), "in shared"), (dict(mode="solo"), "unknown mode"), (dict(priority="first"), "unknown priority"), (dict(raw={"push": "thumb"}), "unknown source")]:
            self.assertRaisesRegex(ValueError, words, Play, **change)
        glow = Play(goals={"glow": "Glow"}, press=("glow", 50))
        self.assertRaisesRegex(ValueError, "missing: press_to", self.tiny, glow, params=[Float("cut", "Cut", "Where the filter turns.", 20, 2000, 100, "Hz")], groups=[Group("One", ["cut"])], macros=["cut"])
        self.assertRaisesRegex(ValueError, "no GenExpr file reads", lambda: self.tiny(Play(goals={"gleam": "Glow"})).build())
        self.assertRaisesRegex(ValueError, "need play", small, bus="b.genexpr")

    def test_the_voice_gets_what_play_sends(self):
        d = self.tiny(Play(goals={"glow": "Glow"}, press=("glow", 50), chord=True))
        code = d.genexpr()
        self.assertIn("Param glow(0, min=-1, max=1);", code)
        self.assertIn("Param bend(0, min=-96, max=96);", code)
        doc = d.build()[0]["patcher"]
        self.assertEqual(doc["is_mpe"], 1)
        script = next(b["box"] for b in doc["boxes"] if b["box"].get("varname") == "script")
        self.assertEqual(script["saved_object_attributes"]["parameter_enable"], 1)        # Live keeps the last held chord
        self.assertIn('"to":[2,0,1,1,0,0]', script["code"])


class Colours(unittest.TestCase):
    def test_every_colour_of_every_control_follows_the_theme(self):
        """A control whose colour stays light in a dark Live would be missed by eye until somebody opens it there."""
        for slug, folder in (("spokes", DEVICES), ("tine_m", DEVICES), ("bridge", DEVICES), ("fingers", FIX)):
            boxes = [b["box"] for b in load(slug, folder).build()[0]["patcher"]["boxes"]]
            for b in boxes:
                if b.get("presentation") and b["maxclass"] not in ("v8ui", "jsui"):
                    kept = {k for k in b if k.endswith("color")} - set(theme.follows(b)) - ({"bgcolor"} if b["maxclass"] == "panel" else set())
                    self.assertFalse(kept, f"{slug}: {b['maxclass']} keeps {kept}")
                    self.assertLessEqual(set(theme.follows(b).values()), set(theme.ROLES))


class Validator(unittest.TestCase):
    """Every kind of damage must be found, or the validator proves nothing."""

    def damage(self, change, words, slug="ebb", folder=DEVICES, code=None):
        d = load(slug, folder)
        u = container.unpack(d.build()[1])
        doc = copy.deepcopy(u["doc"])
        change(doc["patcher"])
        bad, _ = validate(container.pack(u["kind"], d.name, doc, [(f["name"], f["type"], f["data"] if code is None else code, f["flag"]) for f in u["files"][1:]]), d.type, d.name)
        self.assertTrue(any(re.search(words, b) for b in bad), f"{words} not in {bad}")

    def test_damage(self):
        box = lambda p, v: next(b["box"] for b in p["boxes"] if b["box"].get("varname") == v)
        val = lambda p, v: box(p, v)["saved_attribute_attributes"]["valueof"]
        gen = lambda p: next(b["box"] for b in box(p, "dsp")["patcher"]["boxes"] if b["box"]["maxclass"] == "codebox")
        for change, words in [
            (lambda p: p["lines"][0]["patchline"]["source"].__setitem__(0, "obj-999"), "missing box"), (lambda p: p["lines"][0]["patchline"]["destination"].__setitem__(1, 9), "out of range"),
            (lambda p: p["boxes"][3]["box"].__setitem__("id", "obj-1"), "used twice"), (lambda p: val(p, "drive").__setitem__("parameter_longname", "Wobble %"), "used twice"),
            (lambda p: p["parameters"]["parameterbanks"]["0"]["parameters"].__setitem__(0, "Nothing"), "not a parameter"), (lambda p: box(p, "drive").__setitem__("presentation_rect", [10, 150, 46, 48]), "leaves"),
            (lambda p: box(p, "drive").__setitem__("presentation_rect", box(p, "low_cut")["presentation_rect"]), "overlaps"), (lambda p: box(p, "drive").pop("annotation"), "no info text"),
            (lambda p: gen(p).__setitem__("code", gen(p)["code"] + "\nout1 = nope(1);"), "unknown function"), (lambda p: gen(p).__setitem__("code", gen(p)["code"].replace("out4 =", "out5 =")), "code uses"),
            (lambda p: p["project"].__setitem__("amxdtype", 0), "amxdtype"), (lambda p: p.pop("parameters"), "root key"), (lambda p: p["boxes"][1]["box"].__setitem__("text", "live.nothing x"), "unknown object"),
            (lambda p: val(p, "sync")["parameter_enum"].pop(), "items but maximum"), (lambda p: box(p, "display").__setitem__("filename", "gone.js"), "not inside"),
            (lambda p: p.__setitem__("description", "/Users/someone/x"), "absolute path"), (lambda p: box(p, "dsp").__setitem__("numoutlets", 2), "inlets and outlets"),
        ]:
            with self.subTest(words):
                self.damage(change, words)
        node = lambda p: next(b["box"] for b in p["boxes"] if b["box"].get("text", "").startswith("node.script"))
        self.damage(lambda p: node(p).__setitem__("text", "node.script gone.js"), "is wrong", "bridge")
        self.damage(lambda p: node(p)["saved_object_attributes"].__setitem__("autostart", 1), "start by itself", "bridge")
        self.damage(lambda p: None, "do not travel", "bridge", code=b"require('express');")
        self.damage(lambda p: None, "Function statements", code=b"inlets = 1; outlets = 0; function (")
        self.damage(lambda p: None, "Math.random", code=b"inlets = 1; outlets = 0; var a = Math.random();")
        self.damage(lambda p: None, "newer than the js engine", "late", FIX, b"inlets = 1; outlets = 2; const a = 1;")


class Paths(unittest.TestCase):
    def test_every_device_type_builds_validates_and_runs(self):
        """Fixtures cover the instrument, the MIDI effect and the js engine, which no reference device uses."""
        with tempfile.TemporaryDirectory() as tmp:
            r = subprocess.run([sys.executable, HERE.parent / "build.py", "--from", FIX, "--out", tmp, "--no-png"], capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            names = [e["slug"] for e in json.loads((Path(tmp) / "index.json").read_text())["devices"]]
            self.assertEqual(names, slugs(FIX))
            r = subprocess.run(["node", "--test", FIX / "fixtures.test.mjs", FIX / "voices.test.mjs", HERE.parent / "js_harness" / "theme.test.mjs"], env={**os.environ, "CT_M4L_OUT": tmp, "CT_SLUGS": json.dumps([dict(slug=n) for n in names])}, capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stdout[-3000:])


if __name__ == "__main__":
    unittest.main()
