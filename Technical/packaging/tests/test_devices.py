"""Max for Live devices in the User Library. The same cases for devices.py and for the macOS
package's devices.sh; test_windows_setup.py has them for the Windows setup."""
import os
import shutil
import subprocess
import sys
import unittest

from common import PACKAGING, PERSON, Case, library_cfg, put, tree

import build
import devices
import standin

WALKER = "MIDI Tools/Max Generators/Common Tone/Walker.amxd"


class Python(Case):
    def setUp(self):
        self.t = self.temp()
        self.library = self.t / "User Library"
        (self.library / "Presets/Audio Effects").mkdir(parents=True)
        self.theirs = [put(self.library / "Presets/Audio Effects/mine.adv"), put(self.library / "Presets/Audio Effects/Max Audio Effect/Common Tone/My own.amxd")]
        self.source = self.version("1")
        self.before = tree(self.library)

    def version(self, text, leave_out=()):
        folder = self.t / f"devices {text}"
        for kind in devices.KINDS:
            put(folder / kind / f"{kind} one.amxd", kind + text)
        put(folder / "MIDI Generators/Walker.amxd", "walker" + text)
        for name in leave_out:
            next(folder.glob(f"*/{name}.amxd")).unlink()
        return folder

    def install(self, folder):
        devices.install(self.library, devices.built(folder), lambda _: None)

    def remove(self):
        devices.remove(self.library, lambda _: None)

    def assert_there(self, folder):
        for place, src in devices.built(folder).items():
            self.assertEqual((self.library / place).read_bytes(), src.read_bytes(), place)
        self.assertEqual(set(devices.read(self.library)[0]), set(devices.built(folder)))

    def test_install_and_remove(self):
        self.install(self.source)
        self.assert_there(self.source)
        self.assertEqual((self.library / devices.RECORD).read_text().splitlines()[0], devices.HEAD)
        self.remove()
        self.assert_same(tree(self.library), self.before)

    def test_again_changes_nothing(self):
        self.install(self.source)
        now = tree(self.library)
        self.install(self.source)
        self.assert_same(tree(self.library), now)

    def test_update(self):
        self.install(self.source)
        newer = self.version("2", ["Instruments one"])
        self.install(newer)
        self.assert_there(newer)
        self.assertFalse((self.library / "Presets/Instruments/Max Instrument/Common Tone/Instruments one.amxd").exists())
        self.remove()
        self.assert_same(tree(self.library), self.before)

    def test_changed_by_the_person(self):
        walker = put(self.library / WALKER, "there before us")
        self.install(self.source)
        kept = walker.with_name("Walker (my version).amxd")
        self.assertEqual((walker.read_text(), kept.read_text()), ("walker1", "there before us"))
        walker.write_text("changed")
        self.install(self.version("2"))
        self.assertEqual(walker.with_name("Walker (my version 2).amxd").read_text(), "changed")
        walker.write_text("changed again")
        self.remove()
        self.assertEqual(sorted(f.name for f in walker.parent.iterdir()), ["Walker (my version 2).amxd", "Walker (my version).amxd", "Walker.amxd"])
        self.assertFalse((self.library / devices.RECORD).exists())
        self.assertTrue(all(f.exists() for f in self.theirs))

    def test_list_cannot_point_elsewhere(self):
        victim = put(self.t / "victim.amxd", "precious")
        inside = put(self.library / "Presets/Audio Effects/other.amxd", "precious")
        (self.library / "Empty").mkdir()
        self.install(self.source)
        sums = devices.checksum(victim)
        with (self.library / devices.RECORD).open("a") as f:
            for place in ("../victim.amxd", str(victim), "Presets/Audio Effects/other.amxd", "Presets/Audio Effects/Max Audio Effect/Common Tone/../../other.amxd",
                          "MIDI Tools/Max Generators/Common Tone/..\\..\\victim.amxd", "MIDI Tools/Max Generators/Common Tone/../../../../victim.amxd"):
                f.write(f"{sums}  {place}\n")
            f.write("# made: Empty\n# made: ..\n# made: \n# made: Presets/..\n")
        self.remove()
        self.assertTrue(victim.exists() and inside.exists() and (self.library / "Empty").exists())

    def test_stopped_half_way(self):
        """What is there already is on the list, nothing half-made stays, and the next try goes on."""
        for step in ("first", "update"):
            with self.subTest(step):
                newer = self.source if step == "first" else self.version("2", ["Instruments one"])
                shut = self.close(self.library / "MIDI Tools/Max Generators/Common Tone")
                self.assertRaises((OSError, subprocess.CalledProcessError), self.install_without_rights, newer)
                shut.chmod(0o755)
                there = {f.relative_to(self.library).as_posix() for f in self.library.rglob("*.amxd")} - {f.relative_to(self.library).as_posix() for f in self.theirs}
                self.assertEqual(set(devices.read(self.library)[0]), there)
                self.assertGreater(len(there), 1)
                self.assertFalse(list(self.library.rglob("*.new")))
                self.install(newer)
                self.assert_there(newer)
        self.remove()
        self.assertEqual({f for f in self.library.rglob("*") if f.is_file()}, set(self.theirs))

    def install_without_rights(self, folder):
        code = "import sys, pathlib; sys.path.insert(0, sys.argv[1]); import devices; devices.install(pathlib.Path(sys.argv[2]), devices.built(pathlib.Path(sys.argv[3])))"
        subprocess.run([*PERSON, sys.executable, "-c", code, PACKAGING, self.library, folder], check=True, capture_output=True)

    def test_list_saved_by_a_windows_editor(self):
        self.install(self.source)
        record = self.library / devices.RECORD
        record.write_bytes(record.read_bytes().replace(b"\n", b"\r\n"))
        self.remove()
        self.assert_same(tree(self.library), self.before)


@unittest.skipUnless(shutil.which("xmllint") and os.name != "nt", "needs xmllint, which every Mac has")
class Shell(Python):
    def setUp(self):
        super().setUp()
        self.tool = self.t / "tool/devices.sh"
        put(self.tool, (PACKAGING / "macos/devices.sh").read_bytes())
        put(self.tool.with_name("parts.sh"), build.shell_parts("macos", build.collect("macos", standin.make("macos", self.t / "built"), False)))

    def run_tool(self, *args, **env):
        return subprocess.run(["sh", self.tool, *args], check=True, capture_output=True, text=True, env={**os.environ, **env}).stdout

    def install(self, folder):
        self.run_tool("install", self.library, folder)

    def install_without_rights(self, folder):
        subprocess.run([*PERSON, "sh", self.tool, "install", self.library, folder], check=True, capture_output=True)

    def remove(self):
        self.run_tool("remove", self.library)

    def test_find(self):
        from parts import Computer

        prefs = self.t / "Library/Preferences/Ableton"
        for name in ("Live 12.4.9", "Live 12.4.16b2", "Live 12.4.16", "Live 9.7.7", "Live 13.0b1", "Live Reports"):
            where = self.t / name.replace(" ", "")
            (where / "User Library").mkdir(parents=True)
            put(prefs / name / "Library.cfg", library_cfg(f"{where}/"))
        put(prefs / "Live 14.0/Library.cfg", library_cfg("/not/connected"))
        put(prefs / "Live 8.0/Library.cfg", "<broken")
        (self.t / "Music/Ableton/User Library").mkdir(parents=True)
        want = [f"{f}\t{how}" for f, how in Computer("macos", {"Home": self.t}, self.t).libraries() if f.is_dir()]
        self.assertEqual(self.run_tool("find", HOME=str(self.t)).splitlines(), want)
        self.assertEqual(len(want), 6)

    def test_find_nothing(self):
        self.assertEqual(self.run_tool("find", HOME=str(self.t)), "")


if __name__ == "__main__":
    unittest.main()
