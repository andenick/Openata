"""The list of API calls against the robot's code, the stand-in, and Live's own lists."""
import ast
import inspect
import os
import unittest

import helpers
import api_table
import world as stand

fake = stand.fake
GROUPS = {"Application": [fake.ApplicationObject], "Browser": [fake.Browser], "BrowserItem": [fake.BrowserItem], "Song": [fake.Song], "Song.View": [fake.SongView], "Track": [fake.Track], "RoutingType": [fake.RoutingType], "RoutingChannel": [fake.RoutingChannel], "MixerDevice": [fake.MixerDevice], "ClipSlot": [fake.ClipSlot], "Clip": [fake.Clip], "Envelope": [fake.Envelope], "Device": [fake.Device], "PluginDevice": [fake.PluginDevice], "RackDevice": [fake.RackDevice], "Chain": [fake.Chain], "DeviceParameter": [fake.DeviceParameter]}
KINDS = {"PluginDevice", "RackDevice", "MaxDevice", "Limiter"}  # all of them are a Device


def names_of(cls):
    """Public names of a class of the stand-in, those set in __init__ included."""
    out = {n for n in dir(cls) if not n.startswith("_")}
    for c in cls.__mro__:
        if c is not object:
            for n in ast.walk(ast.parse(inspect.getsource(c))):
                if isinstance(n, ast.Attribute) and isinstance(n.ctx, ast.Store) and isinstance(n.value, ast.Name) and n.value.id == "self" and not n.attr.startswith("_"):
                    out.add(n.attr)
    return out | {"_live_ptr"} | ({"plugins", "max_for_live", "user_library", "instruments", "audio_effects", "midi_effects", "current_project"} if cls is fake.Browser else set())


class Table(unittest.TestCase):
    table = api_table.members()

    def used(self):
        """Attribute names and words in the robot's code that are names of Live's objects."""
        known = set().union(*(names_of(c) for cs in GROUPS.values() for c in cs))
        found = set()
        for n in ("commands.py", "robot.py"):
            with open(os.path.join(helpers.ROOT, "OpenataTestRobot", n), encoding="utf-8") as f:
                for x in ast.walk(ast.parse(f.read())):
                    if isinstance(x, ast.Attribute):
                        found.add(x.attr)
                    elif isinstance(x, ast.Constant) and isinstance(x.value, str):
                        found.add(x.value)
        return found & known

    def test_every_call_in_the_code_is_in_the_table(self):
        self.assertEqual(self.used() - {n for _, n in self.table}, set())

    def test_nothing_in_the_table_is_unused(self):
        self.assertEqual({n for _, n in self.table} - self.used(), set())

    def test_the_stand_in_has_all_of_it(self):
        for g, n in self.table:
            self.assertTrue(any(n in names_of(c) for c in GROUPS[g]), "%s.%s" % (g, n))

    def test_what_was_really_called_is_in_the_table(self):
        with helpers.StandIn(racks={"Toy rack": "toy_keys"}) as w:
            w.start()
            s = w.session()
            import checks

            checks.find(s)
            checks.load(s)
            checks.racks(s)
            checks.effects(s)
        got = set()
        for t in filter(None, w.trace):
            g, n = t.rstrip("=").rsplit(".", 1)
            got.add((g, n))
        self.assertGreater(len(got), 90)
        self.assertEqual({x for x in got if x not in self.table and not (x[0] in KINDS and ("Device", x[1]) in self.table)}, set())

    def test_read_me_shows_the_table(self):
        with open(os.path.join(helpers.ROOT, "README.md"), encoding="utf-8") as f:
            self.assertIn(api_table.markdown(), f.read())

    @unittest.skipUnless(os.environ.get("LIVE_STUBS"), "LIVE_STUBS names no folder")
    def test_live_itself_lists_what_we_marked_as_read(self):
        folder, classes = os.environ["LIVE_STUBS"], {}

        def collect(body, prefix):
            for c in body:
                if isinstance(c, ast.ClassDef):
                    settable = {f.name for f in c.body if isinstance(f, ast.FunctionDef) and any("setter" in ast.unparse(d) for d in f.decorator_list)}
                    here = {f.name for f in c.body if isinstance(f, ast.FunctionDef)}
                    classes[prefix + c.name] = (here, settable, [ast.unparse(b).split(".")[-1] for b in c.bases])
                    collect(c.body, prefix + c.name + ".")

        for n in os.listdir(folder):
            if n.endswith(".pyi"):
                with open(os.path.join(folder, n), encoding="utf-8") as f:
                    collect(ast.parse(f.read()).body, "")

        def all_of(name, k):
            here = classes.get(name)
            return set() if here is None else set(here[k]).union(*(all_of(b, k) for b in here[2]))

        for (g, n), (tag, _) in self.table.items():
            if tag == api_table.READ:
                self.assertIn(n, all_of(g, 0), "%s.%s" % (g, n))
        # What the stand-in lets the robot set must be settable in Live, too.
        for g, cs in GROUPS.items():
            for c in cs:
                for n in c._settable:
                    self.assertIn(n, all_of(g, 1), "%s.%s =" % (g, n))


if __name__ == "__main__":
    unittest.main()
