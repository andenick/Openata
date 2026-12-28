"""install.py and its doctor. The doctor can look at a pretended Windows or Mac; install.py itself
only runs here with a home folder of its own, and on Windows it would need the real folders."""
import json
import os
import plistlib
import shutil
import subprocess
import sys
import unittest

from common import PACKAGING, PERSON, Case, library_cfg, put, tree

import build
import devices
import standin
from doctor import Doctor
from parts import SYSTEM, Computer, part

SCRIPT = PACKAGING.parent / "scripts/install.py"


class Pretended(Case):
    """Doctor findings as (level, part), on computers that do not exist."""

    def computer(self, system):
        t = self.temp()
        home = t / "Users/a"
        named = {"Home": home, "Documents": home / "Documents", "AppData": home / "AppData/Roaming", "LocalAppData": home / "AppData/Local",
                 "ProgramFiles": t / "Program Files", "CommonProgramFiles": t / "Program Files/Common Files"}
        return Computer(system, named, t)

    def place(self, pc, scope="everyone", text="1"):
        """Copies the stand-ins to where the installers put them."""
        built = standin.make(pc.system, self.temp(), text)
        for p in pc.parts():
            folder = pc.folder(p, scope)
            if p["kind"] == "devices" or not folder:
                continue
            folder.mkdir(parents=True, exist_ok=True)
            for pattern in p["files"][pc.system]:
                for f in built.glob(pattern):
                    (shutil.copytree if f.is_dir() else shutil.copy2)(f, folder / f.name)

    def problems(self, pc):
        return [(f["part"], f["what"], f["fix"]) for f in Doctor(pc, build.DEVICES).examine() if f["level"] == "problem"]

    def test_all_is_well(self):
        for system in ("windows", "macos"):
            pc = self.computer(system)
            self.place(pc)
            text = str(pc.path("{AppData}/Ableton/Live 12.3/Preferences" if system == "windows" else "{Home}/Library/Preferences/Ableton/Live 12.3"))
            library = pc.root / "Music/User Library"
            library.mkdir(parents=True)
            put(type(library)(text) / "Library.cfg", library_cfg(library.parent))
            devices.install(library, devices.built(build.DEVICES), lambda _: None)
            put(type(library)(text) / "PluginScanner.txt", "... CommonTone.vst3 ...")
            self.assertEqual(self.problems(pc), [], system)

    def test_nothing_installed(self):
        for system in ("windows", "macos", "linux"):
            (one,) = self.problems(self.computer(system))
            self.assertEqual((one[0], one[2]), ("vst3", "Install Common Tone again."))

    def test_wrong_folder_on_windows(self):
        pc = self.computer("windows")
        self.place(pc, "me")
        (one,) = self.problems(pc)
        self.assertIn("Live does not look there", one[1])
        self.assertIn("Program Files/Common Files/VST3", one[2].replace("\\", "/"))

    def test_folder_for_32_bit_plugins(self):
        pc = self.computer("windows")
        self.place(pc)
        put(pc.root / "Program Files (x86)/Common Files/VST3/CommonTone.vst3/x")
        self.assertIn("32-bit", self.problems(pc)[0][1])

    def test_two_versions(self):
        for system in ("windows", "macos"):
            pc = self.computer(system)
            self.place(pc, "everyone", "1")
            self.place(pc, "me", "2")
            found = [p for p in self.problems(pc) if "two different versions" in p[1]]
            self.assertGreaterEqual({p[0] for p in found}, {"vst3", "clap"})
            mine = str(pc.folder(part("vst3"), "me"))
            self.assertIn(mine, next(p for p in found if p[0] == "vst3")[2], "the person's own copy is the one to delete")

    def test_two_copies_and_one_is_incomplete(self):
        for system in ("windows", "macos", "linux"):
            pc = self.computer(system)
            self.place(pc, "everyone", "1")
            self.place(pc, "me", "2")
            shutil.rmtree(pc.folder(part("vst3"), "everyone") / "CommonTone.vst3/Contents")
            fixes = [fix for ident, _, fix in self.problems(pc) if ident == "vst3"]
            self.assertTrue(fixes and not any("Delete" in f for f in fixes), (system, "the whole copy must not be the one to delete"))

    def test_two_versions_on_linux(self):
        """The installer uses the person's own folder there, so the other copy is one too many."""
        pc = self.computer("linux")
        self.place(pc, "me", "1")
        shutil.copytree(standin.make("linux", self.temp(), "2") / "CommonTone.vst3", pc.folder(part("vst3"), "everyone") / "CommonTone.vst3")
        (one,) = [p for p in self.problems(pc) if "two different versions" in p[1]]
        self.assertIn(f"Remove {pc.folder(part('vst3'), 'everyone')}", one[2])

    def test_incomplete(self):
        pc = self.computer("macos")
        self.place(pc)
        shutil.rmtree(pc.folder(part("vst3"), "everyone") / "CommonTone.vst3/Contents/MacOS")
        self.assertIn("incomplete", self.problems(pc)[0][1])

    def test_somebody_elses_bundle(self):
        pc = self.computer("macos")
        put(pc.folder(part("vst3"), "everyone") / "CommonTone.vst3/Contents/Info.plist", plistlib.dumps({"CFBundleIdentifier": "com.someone.else"}))
        self.assertIn("not installed", self.problems(pc)[0][1])

    def test_library_on_a_missing_drive(self):
        pc = self.computer("windows")
        put(pc.path("{AppData}/Ableton/Live 12.3/Preferences/Library.cfg"), library_cfg(pc.root / "unplugged"))
        found = [f for f in Doctor(pc, build.DEVICES).examine() if f["part"] == "m4l"]
        self.assertIn("not reachable", found[0]["what"])
        self.assertFalse((pc.root / "unplugged").exists())

    def test_live_did_not_find_it(self):
        pc = self.computer("windows")
        self.place(pc)
        log = put(pc.path("{AppData}/Ableton/Live 12.3/Preferences/PluginScanner.txt"), "other plugins")
        os.utime(log, (1 << 32, 1 << 32))
        self.assertIn("does not mention", self.problems(pc)[0][1])


@unittest.skipIf(SYSTEM == "windows", "install.py on Windows writes to the real Program Files")
class Script(Case):
    def setUp(self):
        self.t = self.temp()
        self.home = self.t / "home"
        self.home.mkdir()
        self.library = self.t / "User Library"
        self.library.mkdir()
        self.built = standin.make(SYSTEM, self.t / "built")

    def run_it(self, *args, code=0, before=()):
        r = subprocess.run([*before, sys.executable, SCRIPT, *args], capture_output=True, text=True, env={**os.environ, "HOME": str(self.home)}, stdin=subprocess.DEVNULL)
        self.assertEqual(r.returncode, code, r.stdout + r.stderr)
        return r.stdout + r.stderr

    def test_install_update_remove(self):
        options = ["--from", self.built, "--live-library", self.library]
        self.run_it("--dry-run", *options)
        self.assertEqual([*self.home.iterdir(), *self.library.iterdir()], [])
        said = self.run_it(*options)
        agent = Computer(SYSTEM, {"Home": self.home}).folder(part("agent"), "me") / "common-tone"
        self.assertIn(f"{agent} mcp", said)
        self.assertEqual(len(devices.read(self.library)[0]), len(devices.built(build.DEVICES)))
        standin.make(SYSTEM, self.built, "2")
        self.run_it(*options)
        self.assertIn(b"2", agent.read_bytes())
        self.assertFalse([f for f in tree(self.home) if f.endswith((".new", ".old"))])
        self.run_it("remove", "--live-library", self.library)
        self.assertEqual([f for f in self.home.rglob("*") if f.is_file()], [])
        self.assertEqual(list(self.library.iterdir()), [])

    def test_parts(self):
        self.run_it("--from", self.built, "--parts", "clap,agent")
        names = {f.name for f in self.home.rglob("*") if f.is_file()}
        self.assertIn("common-tone", names)
        self.assertNotIn("CommonTone.so", names)
        self.assertIn("Unknown part vst2", self.run_it("--parts", "vst2", code=1))

    def plugin(self, ident):
        p, pc = part(ident), Computer(SYSTEM, {"Home": self.home})
        return pc.folder(p, "me") / p["files"][SYSTEM][0]

    def test_remove_some_parts(self):
        self.run_it("--from", self.built)
        self.run_it("remove", "--parts", "clap")
        self.assertFalse(self.plugin("clap").exists())
        self.assertTrue(self.plugin("vst3").exists() and self.plugin("agent").exists())
        self.run_it("remove")
        self.assertEqual([f for f in self.home.rglob("*") if f.is_file()], [])

    def test_what_others_put_there_stays(self):
        theirs = put(self.plugin("agent"), "somebody else's")
        by_setup = put(self.plugin("clap") / "x" if SYSTEM == "macos" else self.plugin("clap"), "from the setup program")
        self.assertIn("Stays, because install.py did not put it there", self.run_it("remove"))
        self.assertTrue(theirs.exists() and by_setup.exists())
        said = self.run_it("--from", self.built)
        aside = theirs.with_name(f"{theirs.name}.before-common-tone")
        self.assertIn(f"now called {aside.name},", said)
        self.assertNotIn("now called", self.run_it("--from", standin.make(SYSTEM, self.t / "newer", "2")))
        # A list that somebody changed cannot name other files, and a file that changed since is not ours any more.
        record = next(self.home.rglob("put there by install.py.json"))
        precious = put(self.t / "precious.txt", "precious")
        record.write_text(json.dumps({**json.loads(record.read_text()), str(precious): devices.checksum(precious)}))
        put(self.plugin("camera") / "x" if SYSTEM == "macos" else self.plugin("camera"), "another version")
        self.run_it("remove")
        self.assertEqual((aside.read_text(), precious.read_text()), ("somebody else's", "precious"))
        self.assertTrue(self.plugin("camera").exists() and not theirs.exists())

    def test_folder_without_write_access(self):
        shut = self.close(self.plugin("clap").parent)
        before = tree(self.home)
        said = self.run_it("--from", self.built, code=1, before=PERSON)
        self.assertIn(f"You may not write to {shut}. Nothing was changed.", said)
        self.assert_same(tree(self.home), before)
        self.run_it("--from", self.built, "--parts", "vst3, agent", before=PERSON)
        self.assertTrue(self.plugin("vst3").exists())

    def test_doctor(self):
        found = json.loads(self.run_it("doctor", "--json", code=1))
        self.assertEqual({tuple(sorted(f)) for f in found}, {("fix", "level", "part", "what")})
        self.run_it("--from", self.built)
        said = self.run_it("doctor", code=1)
        self.assertIn("cannot be loaded", said)  # A stand-in is no library.
        self.assertIn("Do this:", said)

    def test_nothing_built(self):
        self.assertIn("bundle.py first", self.run_it("--from", self.t / "empty", code=1))


if __name__ == "__main__":
    unittest.main()
