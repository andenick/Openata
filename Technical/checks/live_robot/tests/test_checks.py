"""The checks a to h from end to end, against the stand-in, with and without faults."""
import json
import os
import shutil
import threading
import time
import unittest

import helpers
import checks
import run
from client import RobotError


def verdicts(r):
    return {k: v["verdict"] for k, v in r.data["items"].items()}


def notes(r, key):
    return "; ".join(r.data["items"][key]["notes"])


class StackMapping(unittest.TestCase):
    def test_wet_and_mix_are_aliases_only_on_the_corresponding_letter(self):
        name = "FX Stack - Two clocks.adg"
        for i, c in enumerate("ABCDEF", 1):
            self.assertEqual(checks._macro_target(name, i, "Wet " + c), "Mix " + c)
            self.assertEqual(checks._macro_target("Other", i, "Wet " + c), "Wet " + c)
        self.assertIsNone(checks._macro_target(name, 4, "Wet C"))
        self.assertEqual(checks._macro_target(name, 7, "Stack mix"), "Stack mix")
        self.assertEqual(checks._macro_target(name, 8, "Output"), "Output")


class Healthy(unittest.TestCase):
    """Nothing is wrong: every check has to say so, and leaves the Set as it was."""

    @classmethod
    def setUpClass(cls):
        cls.max = {"devices": [{"slug": s, "name": n, "type": t, "parameters": [{"name": "Amount", "min": 0, "max": 100}]} for s, n, t in (("grid", "Grid", "midi_effect"), ("pluck", "Pluck", "instrument"), ("wash", "Wash", "audio_effect"), ("bars", "Bars", "midi_generator"))]}
        cls.w = helpers.StandIn(racks={"Toy rack": "toy_keys"})
        path = os.path.join(cls.w.dir, "max.json")
        helpers.write_json(path, cls.max)
        cls.w.options["max_index"] = path
        cls.w.start()
        cls.s = cls.w.session(extra={"max_index": path, "buffer": 64})
        checks.find(cls.s)

    @classmethod
    def tearDownClass(cls):
        cls.w.end()
        assert not [t for t in cls.w.trace if t.startswith("Preferences")]

    def tearDown(self):
        c = self.s.client.wait(5, lambda t: None, 0.05)
        names = c.do("about")["tracks"]
        self.assertEqual([t["number"] for t in names], [0, 0, 0, 0], "tracks were left behind")

    def test_a_names(self):
        r = checks.find(self.s)
        self.assertEqual(set(verdicts(r).values()), {"pass"})
        self.assertEqual(len(r.data["items"]), 6)

    def test_b_loading(self):
        r = checks.load(self.s)
        self.assertEqual(r.count(), {"pass": 5}, r.table())
        self.assertEqual(r.data["items"]["toy_ahead"]["numbers"]["latency"], 512)

    def test_b_saved_set(self):
        checks.keep_prepare(self.s)
        r = checks.keep_compare(self.s)
        self.assertEqual(r.count(), {"pass": 5}, r.table())
        c = self.s.client
        t = helpers.read_json(os.path.join(self.w.work, "saved_state.json"))["toy_keys"]["track"]
        c.do("set", track=t, values=[[2, 0.123]])
        r = checks.keep_compare(self.s)
        self.assertEqual(verdicts(r)["toy_keys"], "fail")
        c.do("clean")

    def test_c_instruments(self):
        r = checks.instruments(self.s)
        self.assertEqual(r.count(), {"pass": 2}, r.table())

    def test_d_effects(self):
        r = checks.effects(self.s)
        self.assertEqual(r.count(), {"pass": 3}, r.table())
        self.assertEqual({v["numbers"]["late_samples"] for v in r.data["items"].values()}, {0})

    def test_e_racks(self):
        r = checks.racks(self.s)
        self.assertEqual(r.count(), {"pass": 1}, r.table())
        self.assertEqual(r.data["items"]["Openata robot test/Toy rack"]["numbers"]["macros_right"], 8)

    def test_f_max_devices(self):
        r = checks.max_devices(self.s)
        self.assertEqual(verdicts(r), {"grid": "pass", "pluck": "pass", "wash": "pass", "bars": "look"}, r.table())

    def test_g_automation(self):
        self.s.only = ("toy_keys",)
        try:
            r = checks.automation(self.s)
        finally:
            self.s.only = ()
        self.assertEqual(r.count(), {"pass": 1}, r.table())

    def test_g_many(self):
        self.s.only = ("toy_keys",)
        try:
            r = checks.many(self.s)
        finally:
            self.s.only = ()
        self.assertEqual(r.count(), {"pass": 3}, r.table())

    def test_h_gap(self):
        r = checks.gap(self.s)
        n = r.data["items"]["toy_drive: Oversampling"]["numbers"]
        self.assertEqual((n["delay_low"], n["delay_high"], n["holes"]), (64, 96, 2))
        self.assertAlmostEqual(n["longest_hole_ms"], 12, delta=1)

    def test_h_watch_hand_and_listening(self):
        checks.watch(self.s, "toy_keys", 0.2, "turn Tone")
        checks.hand(self.s, "toy_keys", 4)  # without a Rack it first asks for MPE
        self.assertIn("Enable MPE Mode", self.w.lines[-1])
        checks.hand(self.s, "toy_keys", 4)
        t = helpers.read_json(os.path.join(self.w.work, "hand.json"))["track"]
        self.s.do("delete_clip", track=t)
        self.s.do("clip", track=t, notes=[[60, 0, 4, 100]], beats=4)
        checks.hand_all(self.s)
        helpers.write_json(os.path.join(self.w.dir, "listening.json"), {"sounds": [{"plugin": "toy_keys", "phrase": p, "ask": "?"} for p in ("chords", "bass", "line", "drums")] + [{"plugin": "not_there", "phrase": "bass", "ask": "?"}, {"plugin": "toy_organ", "effect": "toy_echo", "phrase": "line", "ask": "?"}]})
        checks.listen(self.s)
        checks.listen(self.s, "6")
        self.assertTrue(self.s.do("about")["playing"])
        self.s.do("clean")


class Faulty(unittest.TestCase):
    """Something is wrong: the check has to find it, name it, and go on with the rest."""

    def with_faults(self, faults, *run_, only=()):
        with helpers.StandIn(racks={"Toy rack": "toy_keys"}) as w:
            w.start(**faults)
            s = w.session()
            checks.find(s)
            s.only = only
            return [f(s) for f in run_]

    def test_loading(self):
        with helpers.StandIn() as w:
            w.start(not_listed=["toy_organ"], message=["toy_echo"], wrong_order=["toy_keys"], forgets=["toy_ahead"], wrong_text=["toy_drive"])
            s = w.session()
            a = checks.find(s)
            self.assertEqual((verdicts(a)["toy_organ"], verdicts(a)["toy_keys"]), ("fail", "pass"))
            b = checks.load(s)
        self.assertEqual(verdicts(b), {"toy_keys": "look", "toy_organ": "fail", "toy_echo": "fail", "toy_ahead": "look", "toy_drive": "look"}, b.table())
        for key, word in (("toy_keys", "First eight: Colour, Tone"), ("toy_organ", "does not show it"), ("toy_echo", "could not be opened"), ("toy_ahead", "copy of the track differs"), ("toy_drive", "says '0.250000'")):
            self.assertIn(word, notes(b, key))

    def test_sound(self):
        c, d = self.with_faults(dict(quiet=["toy_keys"], silent=["toy_organ"], late=["toy_ahead"]), checks.instruments, checks.effects)
        self.assertEqual(verdicts(c), {"toy_keys": "look", "toy_organ": "fail"}, c.table())
        self.assertIn("level (dB) 6.0", notes(c, "toy_keys"))
        self.assertEqual(verdicts(d), {"toy_echo": "pass", "toy_ahead": "look", "toy_drive": "pass"}, d.table())
        self.assertIn("512 samples late when recorded from the track, 512 at the Main output", notes(d, "toy_ahead"))

    def test_wrong_macros(self):
        (e,) = self.with_faults(dict(wrong_macros=["Toy rack"]), checks.racks)
        self.assertIn("Tone moves Colour", notes(e, "Openata robot test/Toy rack"))

    def test_live_stops_and_the_check_goes_on(self):
        with helpers.StandIn() as w:
            w.start(crash=["toy_echo"])
            s = w.session()
            checks.find(s)

            def owner():
                w.program.wait()
                w.start()

            hand = threading.Thread(target=owner)
            hand.start()
            r = checks.load(s)
            hand.join()
            self.assertEqual(verdicts(r), {"toy_keys": "pass", "toy_organ": "pass", "toy_echo": "crash", "toy_ahead": "pass", "toy_drive": "pass"}, r.table())
            # The same command again: the one that took Live down is left alone, unless asked for.
            self.assertEqual(r.todo(list(verdicts(r))), [])
            self.assertEqual(r.todo(list(verdicts(r)), ["crash"]), ["toy_echo"])

    def test_our_own_program_is_cut_off(self):
        """What was running when the program ended counts as a crash and is not tried again by itself."""
        with helpers.StandIn() as w:
            r = helpers.run.Results(w.work, "x", "X")
            r.begin("one")
            again = helpers.run.Results(w.work, "x", "X")
            self.assertEqual(verdicts(again), {"one": "crash"})
            self.assertIn("LIVE STOPPED", again.table())

    def test_one_gesture_on_every_instrument(self):
        """With a Rack of ours for one of them. The other is loaded plain, and the table says so."""
        with helpers.StandIn() as w:
            w.start(sounds={"Toy Keys/Bell": "toy_keys"})
            s = w.session()
            checks.find(s)
            checks.hand(s, "toy_keys", 4)
            t = helpers.read_json(os.path.join(w.work, "hand.json"))["track"]
            self.assertTrue(s.do("devices", track=t)[0]["rack"])
            s.do("delete_clip", track=t)
            s.do("clip", track=t, notes=[[60, 0, 4, 100]], beats=4)
            checks.hand_all(s)
            r = helpers.run.Results(w.work, "push_gesture", "")
        self.assertEqual((notes(r, "toy_keys"), notes(r, "toy_organ")), ("The pitch does not move", "The pitch does not move; MPE is off, because no Rack of ours was found for it"))

    def test_time_limit(self):
        with helpers.StandIn() as w:
            w.start()
            s = w.session()
            checks.find(s)
            s.until = time.time() - 1
            self.assertEqual(checks.load(s).data["items"], {})

    def test_other_peoples_set_is_left_alone(self):
        with helpers.StandIn(tracks="music") as w:
            w.start()
            s = w.session()
            checks.find(s)
            with self.assertRaises(RobotError) as e:
                checks.load(s)
            self.assertEqual(e.exception.kind, "not my set")

    def test_another_sample_rate_and_an_older_live(self):
        with helpers.StandIn(rate=22050) as w:
            w.start(missing_names=["Track.get_data", "Track.set_data", "Application.average_process_usage", "Track.performance_impact", "Device.latency_in_samples", "Song.count_in_duration", "Base.Timer"])
            s = w.session(only=("toy_keys",))
            checks.find(s)
            r = checks.instruments(s)
            self.assertEqual(r.count(), {"pass": 1}, r.table())
            self.assertIn("Track.get_data", r.data["about"]["missing_in_this_live"])


class Commands(unittest.TestCase):
    """What the person at the keyboard types."""

    def setUp(self):
        self.w = helpers.StandIn()
        self.addCleanup(self.w.end)

    def test_install_and_uninstall(self):
        lib = os.path.join(self.w.dir, "Other Library")
        racks = os.path.join(self.w.dir, "racks", "inner")
        os.makedirs(lib)
        os.makedirs(racks)
        with open(os.path.join(racks, "a.adg"), "w") as f:
            f.write("x")
        work = os.path.join(self.w.dir, "work2")
        os.makedirs(work)
        with open(os.path.join(lib, "mine.txt"), "w") as f:
            f.write("keep")
        for _ in range(2):  # the second time replaces its own files
            run.install(work, lib, os.path.dirname(racks), say=lambda t: None)
        robot = os.path.join(lib, "Remote Scripts", "OpenataTestRobot")
        self.assertEqual(sorted(os.listdir(robot)), ["__init__.py", "commands.py", "robot.py", "work_folder.txt"])
        self.assertTrue(os.path.isfile(os.path.join(lib, run.RACKS, "inner", "a.adg")))
        os.makedirs(os.path.join(robot, "__pycache__"))
        run.uninstall(work, say=lambda t: None)
        self.assertEqual(sorted(os.listdir(lib)), ["Remote Scripts", "mine.txt"])
        self.assertEqual(os.listdir(os.path.join(lib, "Remote Scripts")), [])

    def test_install_leaves_other_scripts_alone(self):
        lib = os.path.join(self.w.dir, "Other Library")
        robot = os.path.join(lib, "Remote Scripts", "OpenataTestRobot")
        os.makedirs(robot)
        with open(os.path.join(robot, "__init__.py"), "w") as f:
            f.write("# somebody else's")
        with self.assertRaises(SystemExit):
            run.install(os.path.join(self.w.dir, "work"), lib, say=lambda t: None)
        self.assertEqual(os.listdir(robot), ["__init__.py"])

    def test_command_line(self):
        devices = os.path.join(self.w.dir, "max.json")
        helpers.write_json(devices, {"devices": [{"slug": "pluck", "name": "Pluck", "type": "instrument", "parameters": []}]})
        self.w.options["max_index"] = devices
        self.w.start()
        s = self.w.session()
        out = lambda *a: run.main(["--work", self.w.work, "--empty-tracks-ok", *a], s)
        import contextlib
        import io

        text = io.StringIO()
        with contextlib.redirect_stdout(text):
            out("prepare", "toy_keys", "--rate", "16000")
            out("a")
            out("b", "toy_keys")
            out("b", "toy_keys", "toy_organ")
            for c in ("about", "protect", "undo", "clean", "stop"):
                out(c)
            s._list = None
            out("f", "pluck", "--max-index", devices)
            out("answer", "ears", "1 Tine", "change", "too", "bright")
            out("status")
        t = text.getvalue()
        self.assertIn("a person must look", t)
        with open(os.path.join(self.w.work, "results", "ears.md"), encoding="utf-8") as f:
            self.assertIn("change too bright", f.read())
        self.assertEqual(set(helpers.read_json(os.path.join(self.w.work, "results", "b_load.json"))["items"]), {"toy_keys", "toy_organ"})
        for wrong in (("answer", "x", "y", "maybe"), ("dance",), ("install",), ("f",)):
            with self.assertRaises(SystemExit):
                out(*wrong)


if __name__ == "__main__":
    unittest.main()
