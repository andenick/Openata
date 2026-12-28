"""Portable chain, cross-host identity and existing-file safety checks."""
import copy
import csv
import json
from pathlib import Path
import tempfile
import unittest

import stack as s


class StackTests(unittest.TestCase):
    def setUp(self):
        self.doc = s.portable(s.CAT["presets"][2]["state"], "Taps")

    def test_factory(self):
        s.generate(s.OUT, True)
        self.assertEqual(len(s.CAT["presets"]), 7)
        with (s.ROOT / "Technical/stack/design/controls.csv").open(encoding="utf-8") as source:
            for i, (spec, slot) in enumerate(zip(csv.DictReader(source), s.SLOTS, strict=True)):
                self.assertEqual(int(spec["id"]), slot["number"])
                self.assertEqual(int(spec["automatable"]), slot["automatable"])
                want = slot["default"] if slot["steps"] else s.position(slot, slot["default"])
                self.assertAlmostEqual(float(spec["clap_default"]), want, places=6)
        for preset in s.CAT["presets"]:
            name, native = preset["name"], preset["state"]
            path = s.OUT / "Racks" / f"FX Stack - {name}.adg"
            states = s.inspect(path.read_bytes(), s.rack(path, name, native), s.TOOLS)
            self.assertEqual(states, [native])
            self.assertEqual(s.decode(json.loads((s.OUT / "Presets" / (name + ".json")).read_text()))["params"],
                             native["params"])

    def test_all_orders_preserve_letters(self):
        expected = self.doc["slots"]
        self.assertEqual((s.ORDERS[6], s.ORDERS[120]), ("ABDCEF", "BACDEF"))
        self.assertEqual(len(set(s.ORDERS)), 720)
        for i, order in enumerate(s.ORDERS):
            self.doc["order"] = order
            native = s.decode(self.doc)
            self.assertEqual(native["params"]["order"], i)
            self.assertEqual(native["positions"][8], i / 719)
            self.assertEqual(s.portable(native, "Taps"), self.doc)
            self.assertEqual(self.doc["slots"], expected)

    def test_damage_rejected(self):
        bad = [dict(self.doc, **{k: v}) for k, v in (
            ("order", "ABDCEE"), ("format", 2), ("output_db", 6.01), ("mix", True),
            ("mix", float("nan")), ("name", "../file"), ("unknown", 1), ("slots", {}))]
        for key, value in [("effect", 2), ("on", 1), ("wet", -0.01), ("x", 1.001), ("y", float("inf"))]:
            doc = copy.deepcopy(self.doc)
            doc["slots"]["B"][key] = value
            bad.append(doc)
        for doc in bad:
            with self.assertRaises(ValueError):
                s.decode(doc)
        native = s.decode(self.doc)
        native["params"]["order"] = 0.5
        with self.assertRaises(ValueError):
            s.portable(native, "Bad")
        native = s.decode(self.doc)
        native["positions"][0] = 1
        with self.assertRaises(ValueError):
            s.portable(native, "Bad")
        with self.assertRaises(ValueError):
            json.loads('{"slots":{"A":0,"A":1}}', object_pairs_hook=s.unique)

    def test_conversions_and_no_overwrites(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            s.generate(root, False)
            path = root / "Presets" / "Two clocks.json"
            native, portable, max_bank, rack = (root / k for k in ("Taps.json", "out.json", "bank.json", "Taps.adg"))
            s.convert(path, native, "native")
            s.convert(native, portable, "portable")
            self.assertEqual(json.loads(portable.read_bytes()), self.doc)
            s.convert(portable, max_bank, "max")
            self.assertEqual(json.loads(max_bank.read_bytes())["presets"][0]["controls"], s.decode(self.doc)["params"])
            s.convert(native, rack, "rack")
            with self.assertRaises(FileExistsError):
                s.convert(portable, rack, "rack")
            path.write_bytes(b"edited")
            with self.assertRaises(ValueError):
                s.generate(root, False)
            self.assertEqual(path.read_bytes(), b"edited")

    def test_sixteen_controls_do_not_imply_instrument(self):
        native = s.decode(self.doc)
        item = s.rack(Path("Sixteen.adg"), "Sixteen", native)
        item.controls.extend([None] * 8)
        data = s.encode(item, s.TOOLS)
        s.inspect(data, item, s.TOOLS)
        item.instrument = True
        with self.assertRaises((ValueError, AssertionError, SystemExit)):
            s.inspect(data, item, s.TOOLS)


if __name__ == "__main__":
    unittest.main()
