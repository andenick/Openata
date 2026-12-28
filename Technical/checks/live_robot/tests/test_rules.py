"""The robot's rules, tried directly inside this program: no sockets, no waiting."""
import os
import sys
import tempfile
import unittest

import helpers  # noqa: F401
import toys
import world as stand

ROBOT = os.path.join(helpers.ROOT, "OpenataTestRobot")


TMP = tempfile.TemporaryDirectory()


def tearDownModule():
    TMP.cleanup()


def source():
    text = ""
    for n in ("commands.py", "robot.py"):
        with open(os.path.join(ROBOT, n), encoding="utf-8") as f:
            text += f.read()
    return text


class Inside:
    def __init__(self, tracks="default", allow="empty", **faults):
        self.dir = tempfile.mkdtemp(dir=TMP.name)
        self.plugins = toys.catalogue()["plugins"]
        self.world = stand.World(os.path.join(self.dir, "Recorded"), self.plugins, toys.Library(), faults, 8000, tracks, racks={"Toy rack": "toy_keys"}, speed=0.05)
        sys.modules["Live"] = stand.fake.as_module()
        for m in [m for m in sys.modules if m.startswith("OpenataTestRobot")]:
            del sys.modules[m]
        sys.path.insert(0, helpers.ROOT)
        from OpenataTestRobot import commands

        self.module, self.c = commands, stand.Instance(self.world)
        self.commands = commands.Commands(self.c, sys.modules["Live"], self.c.log_message)
        self.commands.allow(allow)
        self.world.changes[:] = []

    def do(self, name, /, **args):
        job = self.commands.start(name, args)
        for _ in range(100000):
            try:
                next(job)
            except StopIteration as e:
                return e.value
            self.world.tick()
        raise RuntimeError("never ends")

    def track(self, kind="midi", slug=None):
        t = self.do("new_track", kind=kind, name="x")["track"]
        if slug:
            p = next(p for p in self.plugins if p["slug"] == slug)
            self.do("load", root="plugins", path=["VST3", p["vendor"], p["name"]], track=t)
        return t

    @property
    def song(self):
        return self.world.song


class Rules(unittest.TestCase):
    def refused(self, i, kind, name, /, **args):
        with self.assertRaises(i.module.Refusal) as e:
            i.do(name, **args)
        self.assertEqual(e.exception.kind, kind)
        return str(e.exception)

    def test_changes_nothing_in_a_set_that_is_not_its_own(self):
        arguments = {"new_track": dict(kind="midi", name="x"), "load": dict(root="plugins", path=[], track=1), "duplicate": dict(track=1, name="x"), "delete_device": dict(track=1, device=0), "delete_track": dict(track=1), "rename_device": dict(track=1, device=0, name="x"), "set": dict(track=1, values=[]), "clip": dict(track=1, notes=[], beats=4), "audio_clip": dict(track=1, file="x"), "copy_clip": dict(track=1, to_track=1), "delete_clip": dict(track=1), "automate": dict(track=1, index=1, steps=[]), "volume": dict(track=1, text_db=0), "tempo": dict(bpm=99), "record": dict(sources=[1], beats=4), "record_hand": dict(track=1, beats=4)}
        for tracks, allow in (("default", "nothing"), ("music", "nothing"), ("music", "empty")):
            i = Inside(tracks, allow)
            for name in sorted(i.module.CHANGES):
                self.refused(i, "not my set", name, **arguments.get(name, {}))
            self.assertEqual((i.world.changes, i.song._undo), ([], []))

    def test_every_command_that_changes_is_on_the_list(self):
        """Reads the source: a command that sets, makes, deletes or plays must stand in CHANGES."""
        import ast
        import inspect

        i = Inside()
        words = {"create_midi_track", "create_audio_track", "delete_track", "delete_device", "delete_clip", "load_item", "insert_device", "duplicate_track", "duplicate_clip_to", "create_clip", "create_audio_clip", "add_new_notes", "fire", "start_playing", "stop_playing", "stop_all_clips", "undo", "insert_step", "set_data"}
        tree = ast.parse(inspect.getsource(i.module))
        methods = {n.name: n for c in tree.body if isinstance(c, ast.ClassDef) and c.name == "Commands" for n in c.body if isinstance(n, ast.FunctionDef)}

        def changes(name, seen):
            if name in seen or name not in methods:
                return False
            seen.add(name)
            for n in ast.walk(methods[name]):
                if isinstance(n, ast.Attribute) and n.attr in words:
                    return True
                if isinstance(n, (ast.Assign, ast.AugAssign)):
                    for t in n.targets if isinstance(n, ast.Assign) else [n.target]:
                        for x in t.elts if isinstance(t, ast.Tuple) else [t]:
                            if isinstance(x, ast.Attribute) and not (isinstance(x.value, ast.Name) and x.value.id == "self"):
                                return True
                if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and isinstance(n.func.value, ast.Name) and n.func.value.id == "self" and changes(n.func.attr, seen):
                    return True
            return False

        for name in methods:
            if name.startswith("do_"):
                self.assertEqual(changes(name, set()), name[3:] in i.module.CHANGES, name)

    def test_there_is_no_way_to_save_or_to_reach_settings(self):
        text = source()
        for word in ("save", "Preferences", "eval(", "exec(", "subprocess", "import threading", "0.0.0.0"):
            code = "\n".join(line.split("#")[0] for line in text.split("\n"))
            code = code.replace('"saved"', "").replace('"save" or', "").replace("command that saves", "")
            self.assertNotIn(word, code)

    def test_owner_may_allow_a_set_with_music_and_it_stays_untouched(self):
        i = Inside("music", "any")
        old = i.song._tracks[0]
        i.track("midi", "toy_keys")
        self.refused(i, "no such track", "delete_track", track=0)
        self.assertEqual(i.do("clean")["deleted"], 1)
        self.assertEqual((i.song._tracks, old.name, old.clip_slots[0].has_clip), ([old], "Verse", True))

    def test_deletes_only_its_own(self):
        i = Inside()
        i.track("midi")
        i.track("audio")
        i.do("clean")
        self.assertEqual([t.name for t in i.song._tracks], ["1-MIDI", "2-MIDI", "3-Audio", "4-Audio"])
        self.assertTrue(all(n.startswith("ROBOT ") for n in i.world.deleted))

    def test_a_renamed_track_belongs_to_the_owner(self):
        i = Inside()
        t = i.track("midi")
        i.song._tracks[-1].name = "My idea"
        self.refused(i, "no such track", "delete_track", track=t)
        i.do("clean")
        self.assertIn("My idea", [t.name for t in i.song._tracks])

    def test_a_track_named_like_ours_but_without_mark_is_not_ours(self):
        i = Inside()
        i.song._tracks[0].name = "ROBOT 7 trap"
        i.do("clean")
        self.assertEqual(len(i.song._tracks), 4)

    def test_last_track_stays(self):
        i = Inside("none")
        t = i.track("midi")
        self.refused(i, "last track", "delete_track", track=t)

    def test_main_track_comes_back_as_it_was(self):
        i = Inside()
        m = i.song.master_track
        old = m.mixer_device.volume._now
        r = i.do("protect", volume_db=-12)
        self.assertTrue(r["limiter"])
        self.assertLess(m.mixer_device.volume._now, old)
        self.assertLessEqual(i.commands._db(r["volume"]), -12)
        i.do("protect", volume_db=-12)
        self.assertEqual(len(m._devices), 1)
        i.do("clean")
        self.assertEqual((m._devices, m.mixer_device.volume._now), ([], old))

    def test_protect_never_turns_up(self):
        i = Inside()
        v = i.song.master_track.mixer_device.volume
        v._now = 0.1
        i.do("protect", volume_db=-12)
        self.assertEqual(v._now, 0.1)

    def test_limiter_in_an_older_live_without_insert_device(self):
        i = Inside(missing_names=["Track.insert_device"])
        i.do("protect")
        self.assertIn("Track.insert_device", i.do("about")["missing_in_this_live"])

    def test_hotswap_is_switched_off_before_loading(self):
        i = Inside()
        i.world.app.browser.hotswap_target = object()
        i.track("midi", "toy_keys")
        self.assertIsNone(i.world.app.browser.hotswap_target)

    def test_instrument_on_an_audio_track_lands_elsewhere_and_is_adopted(self):
        i = Inside()
        t = i.track("audio")
        r = i.do("load", root="plugins", path=["VST3", "Toy Maker", "Toy Keys"], track=t)
        self.assertTrue(r["elsewhere"])
        self.assertNotEqual(r["track"], t)
        i.do("clean")
        self.assertEqual(len(i.song._tracks), 4)

    def test_values_outside_the_range_are_refused(self):
        i = Inside()
        t = i.track("midi", "toy_keys")
        self.refused(i, "error", "set", track=t, values=[[1, 1.5]])
        self.assertEqual(i.do("set", track=t, values=[[1, 0.25]])[0]["text"], "25 %")

    def test_undo_goes_back_no_further_than_its_own_steps(self):
        i = Inside()
        i.song._undo = [list(i.song._tracks)]  # something that the owner did before
        i.track("midi")
        i.track("midi")
        self.assertEqual(i.do("undo", steps=99)["undone"], 2)
        self.assertEqual((len(i.song._tracks), len(i.song._undo), i.song._depth), (4, 1, 0))

    def test_undo_step_is_closed_after_an_error(self):
        i = Inside()
        self.refused(i, "no such track", "clip", track=99, notes=[], beats=4)
        self.assertEqual(i.song._depth, 0)

    def test_dialogs_with_a_choice_are_left_to_the_owner(self):
        i = Inside()
        a = i.world.app
        a.open_dialog_count, a.current_dialog_message, a.current_dialog_button_count = 1, "Save changes?", 3
        self.refused(i, "owner", "dialog", press_ok=True)
        a.current_dialog_button_count = 1
        self.assertTrue(i.do("dialog", press_ok=True)["pressed"])
        self.assertEqual(a.open_dialog_count, 0)

    def test_existing_clips_are_not_replaced(self):
        i = Inside()
        t = i.track("midi")
        i.do("clip", track=t, notes=[[60, 0, 1, 100]], beats=4)
        self.refused(i, "not empty", "clip", track=t, notes=[], beats=4)

    def test_chords_of_1_to_32_notes(self):
        i = Inside()
        t = i.track("midi")
        for s, n in enumerate((1, 10, 16, 32)):
            r = i.do("clip", track=t, slot=s, notes=[[36 + k, 0, 4, 90] for k in range(n)], beats=4)
            self.assertEqual((r["asked"], r["notes"]), (n, n))

    def test_automation(self):
        i = Inside()
        t = i.track("midi", "toy_keys")
        i.do("clip", track=t, notes=[[60, 0, 4, 90]], beats=4)
        r = i.do("automate", track=t, index=1, steps=[[0, 2, 0.1], [2, 2, 0.9]])
        self.assertEqual((r["name"], r["values"], r["state"]), ("Tone", [0.1, 0.9], 1))

    def test_recording_puts_the_song_back(self):
        i = Inside()
        i.song.clip_trigger_quantization, i.song.metronome = 7, True
        t = i.track("midi", "toy_keys")
        i.do("clip", track=t, notes=[[60, 0, 1, 90]], beats=4)
        r = i.do("record", sources=[t], beats=4)["files"][0]
        self.assertTrue(os.path.isfile(r["file"]))
        self.assertEqual((i.song.clip_trigger_quantization, i.song.metronome, i.song.is_playing), (7, True, False))
        self.assertFalse(any(x.arm for x in i.song._tracks))

    def test_recording_without_post_fx_channel_or_attached_object(self):
        i = Inside(missing_names=["RoutingType.attached_object"])
        t = i.track("midi", "toy_keys")
        i.do("clip", track=t, notes=[[60, 0, 1, 90]], beats=4)
        self.assertIn("Post FX", i.do("record", sources=[t], beats=4)["files"][0]["route"])

    def test_resampling(self):
        i = Inside()
        t = i.track("midi", "toy_keys")
        i.do("clip", track=t, notes=[[60, 0, 1, 90]], beats=4)
        self.assertIn("Resampling", i.do("record", sources=[t], beats=4, via="resampling")["files"][0]["route"])

    def test_hand_recording_can_be_copied(self):
        i = Inside()
        t = i.track("midi", "toy_keys")
        i.do("record_hand", track=t, beats=4)
        self.assertEqual(i.world.messages, ["Openata test robot: play now"])
        u = i.track("midi", "toy_organ")
        self.assertTrue(i.do("copy_clip", track=t, to_track=u)["copied"])

    def test_macros_and_devices_inside_a_rack(self):
        i = Inside()
        t = i.track("midi")
        i.do("load", root="user_library", path=["Openata robot test", "Toy rack"], track=t)
        i.do("set", track=t, values=[[1, 127.0]])
        d = i.do("device", track=t, device=[0, 0, 0])
        self.assertEqual((d["parameters"][1]["value"], d["parameters"][1]["enabled"]), (1.0, False))

    def test_unknown_commands_and_arguments(self):
        i = Inside()
        self.refused(i, "unknown", "save_set")
        self.refused(i, "error", "new_track", colour="red")
        self.refused(i, "error", "allow", what="everything")

    def test_paths_stay_where_live_put_them(self):
        i = Inside()
        self.refused(i, "error", "find", root="sounds")


if __name__ == "__main__":
    unittest.main()
