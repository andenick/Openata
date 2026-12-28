"""Independent checks on the committed Live files. No build or manifest needed."""

import gzip
import json
import struct
import unittest
import uuid
import xml.etree.ElementTree as ET
from collections import Counter

from generate import GROUP, MACROS, OUT, PLAN, RANGE, read


class TestLibrary(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.doc = json.loads(PLAN.read_text())
        cls.tools = {t["tool"]: t for t in cls.doc["tools"]}
        locked = json.loads((PLAN.parents[1] / "native/ids.lock").read_text())
        cls.locked = {t["id"]: t["slots"] for t in locked["tools"]}
        cls.files = {path.stem: ET.fromstring(gzip.decompress(path.read_bytes()))
                     for path in OUT.rglob("*.adg")}

    @staticmethod
    def state(vst):
        return json.loads(bytes.fromhex(vst.findtext("ProcessorState")))

    def test_inventory(self):
        plain = {t["name"] for t in self.tools.values()
                 if t["kind"] == "instrument" or t["tool"] in self.doc["start_here"]}
        named = {r["name"] for r in self.doc["racks"] + self.doc["chain_racks"]}
        self.assertEqual(plain | named, set(self.files))
        self.assertEqual(Counter(p.parent.name for p in OUT.rglob("*.adg")),
                         {"1 Start here": 16, "2 Instruments": 16, "3 Sounds": 77, "4 Chains": 16})

    def test_structure_and_recall(self):
        for name, root in self.files.items():
            with self.subTest(rack=name):
                self.assertEqual(root.tag, "Ableton")
                self.assertEqual(len(root.findall("GroupDevicePreset/BranchPresets/*")), 1)
                branch = root.find("GroupDevicePreset/BranchPresets/*")
                self.assertEqual(read(branch, "Name"), name)
                self.assertEqual(read(branch, "MixerPreset/AbletonDevicePreset/Device/"
                                      "AudioBranchMixerDevice/Volume/Manual"), "1")
                group = root.find(GROUP)
                for order, vst in enumerate(branch.find("DevicePresets")):
                    self.assertEqual(int(vst.attrib["Id"]), order)
                    state = self.state(vst)
                    tool = self.tools[state["plugin"]]
                    plays = tool["kind"] == "instrument"
                    self.assertEqual(group.tag, "InstrumentGroupDevice" if plays else "AudioEffectGroupDevice")
                    self.assertEqual(int(read(group, "NumVisibleMacroControls")), 16 if plays else 8)
                    self.assertEqual(int(read(vst, "MpeEnabled")), int(plays))
                    if plays:
                        self.assertEqual(read(vst, "MpeSettings/FirstNoteChannel"), "1")
                        self.assertEqual(read(vst, "MpeSettings/LastNoteChannel"), "15")
                    self.assertEqual(int(read(vst, "DeviceType")), 1 if plays else 2)
                    parts = [int(read(vst, f"Uid/Fields.{i}")) for i in range(4)]
                    self.assertEqual(struct.pack(">4i", *parts), uuid.uuid5(uuid.NAMESPACE_DNS, tool["id"]).bytes)
                    seen = set()
                    for visual, row in enumerate(vst.find("ParameterSettings")):
                        self.assertEqual(read(row, "VisualIndex"), str(visual))
                        index = int(read(row, "Index"))
                        self.assertNotIn(index, seen)
                        seen.add(index)
                        slot = self.locked[tool["id"]][index]
                        self.assertNotEqual(slot["number"], 990)
                        self.assertEqual(int(read(row, "ParameterId")), slot["number"])
                        macro = int(read(row, "MacroControlIndex"))
                        x = float(read(group, f"MacroControls.{macro}/Manual"))
                        self.assertEqual(x, float(read(group, f"MacroDefaults.{macro}")))
                        lo, hi = [float(read(row, RANGE + k)) for k in ("Min", "Max")]
                        self.assertNotEqual(lo, hi)
                        self.assertAlmostEqual(lo + x / 127 * (hi - lo), state["positions"][index], places=6)

    def test_named_modes_and_sounds(self):
        for r in self.doc["racks"]:
            root = self.files[r["name"]]
            tool = self.tools[r["tool"]]
            vst = root.find(".//Vst3Preset")
            state = self.state(vst)
            group = root.find(GROUP)
            self.assertEqual(state["plugin"], r["tool"])
            if "mode" in r:
                mode = int(state["params"]["mode"])
                self.assertEqual(tool["modes"][mode]["mode"], r["mode"])
            if "start_from" in r:
                self.assertIn(r["start_from"], read(group, "Annotation"))
            by_macro = {int(read(row, "MacroControlIndex")): int(read(row, "Index"))
                        for row in vst.find("ParameterSettings")}
            for i, (label, key) in enumerate(r["macros"].items()):
                self.assertEqual(read(group, f"MacroDisplayNames.{i}"), label)
                slot = tool["slots"][by_macro[i]]
                self.assertEqual(slot["to"][r["mode"]] if "mode" in r else slot["id"], key)
                if r.get("mode") in slot.get("reversed", []):
                    row = next(m for m in vst.find("ParameterSettings") if int(read(m, "Index")) == by_macro[i])
                    self.assertEqual((read(row, RANGE + "Min"), read(row, RANGE + "Max")), ("1", "0"))

    def test_touch_is_a_separate_page(self):
        for name, root in self.files.items():
            if root.find(GROUP).tag != "InstrumentGroupDevice":
                continue
            targets = {int(read(row, "MacroControlIndex")): int(read(row, "Index"))
                       for row in root.findall(".//PluginParameterSettings")}
            self.assertEqual(set(targets), set(range(16)))
            page = [targets[i] for i in range(8, 16)]
            if name in ("Step Synth", "Groovebox (Openata)"):
                self.assertEqual(page, [12, 13, 14, 15, 8, 9, 10, 11])
            else:
                self.assertEqual(page, list(range(16, 24)))

    def test_chains_use_multiple_devices_and_the_planned_modes(self):
        for row in self.doc["chain_racks"]:
            root = self.files[row["name"]]
            used, devices = set(), set()
            for i, (vst, wanted) in enumerate(zip(root.findall(".//Vst3Preset"), row["tools"], strict=True)):
                state = self.state(vst)
                slug, _, mode = wanted.partition("/")
                self.assertEqual(state["plugin"], slug)
                if mode:
                    self.assertEqual(self.tools[slug]["modes"][int(state["params"]["mode"])]["mode"], mode)
                for mapping in vst.find("ParameterSettings"):
                    macro = int(read(mapping, "MacroControlIndex"))
                    self.assertEqual(read(root.find(GROUP), f"MacroDisplayNames.{macro}"), MACROS[macro])
                    devices.add(i)
                    used.add(macro)
            self.assertGreaterEqual(len(devices), 3)
            if row["kind"] == "film":
                self.assertEqual(used, set(range(8)))


if __name__ == "__main__":
    unittest.main()
