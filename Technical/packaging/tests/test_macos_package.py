"""The macOS package.

Anywhere: lays the package out in a folder that stands for the whole disk and runs its scripts with
stand-ins for Apple's programs. That shows what the scripts do, not whether macOS agrees.
On a Mac with COMMON_TONE_TEST_INSTALL=yes: builds the real package and installs it with `sudo
installer`, unless Common Tone is there already.
"""
import os
import shutil
import subprocess
import sys
import unittest
from pathlib import Path

from common import Case, build, fewer_devices, library_cfg, put, tree

import build as builder
import devices
import standin
from parts import Computer

REAL = sys.platform == "darwin" and os.environ.get("COMMON_TONE_TEST_INSTALL") == "yes"
STUBS = {
    "stat": 'echo "$CT_PERSON"',
    "dscl": '[ -z "$CT_PERSON" ] || echo "NFSHomeDirectory: $CT_HOME"',
    "sudo": 'echo "$2" >>"$CT_LOG"\nshift 2\nexec "$@"',
    "launchctl": 'shift 2\nexec "$@"',
    "osascript": 'cat >/dev/null\n[ -n "$CT_ANSWER" ] || exit 1\n[ "$CT_ANSWER" = - ] || echo "$CT_ANSWER"',
    "id": "echo 501",
    "PlistBuddy": """exec python3 -c 'import plistlib,sys; print(plistlib.load(open(sys.argv[1],"rb"))["CFBundleIdentifier"])' "$3" """,
}


@unittest.skipUnless(shutil.which("xmllint") and os.name != "nt", "needs xmllint, which every Mac has")
class Scripts(Case):
    def setUp(self):
        self.t = self.temp()
        self.disk, self.home = self.t / "disk", self.t / "disk/Users/a b"
        self.support = self.disk / "Library/Application Support/Common Tone"
        self.apps = self.disk / "Applications/Common Tone"
        for name, text in STUBS.items():
            put(self.t / "bin" / name, f"#!/bin/sh\n{text}\n").chmod(0o755)
        self.library = self.t / "Music/User Library"
        (self.library / "Presets").mkdir(parents=True)
        put(self.home / "Library/Preferences/Ableton/Live 12.4.16/Library.cfg", library_cfg(self.library.parent))
        self.theirs = [put(self.disk / "Library/Audio/Plug-Ins/VST3/Other.vst3/x"), put(self.disk / "Library/Audio/Plug-Ins/Components/CommonTone_Fake.component/Contents/Info.plist", self.plist("com.someone.else"))]
        for d in ("Library/Audio/Plug-Ins/CLAP", "Applications", "Library/Application Support", "usr/local/bin"):
            (self.disk / d).mkdir(parents=True, exist_ok=True)
        self.before = tree(self.disk, self.library)

    @staticmethod
    def plist(ident):
        import plistlib

        return plistlib.dumps({"CFBundleIdentifier": ident})

    def env(self, **more):
        return {"PATH": f"{self.t}/bin:/usr/bin:/bin", "CT_PERSON": "a", "CT_HOME": str(self.home), "CT_LOG": str(self.t / "log"), "CT_ANSWER": "",
                "COMMON_TONE_SUPPORT": str(self.support), "COMMON_TONE_BIN": str(self.disk / "usr/local/bin"), "COMMON_TONE_ROOT": str(self.disk), **more}

    def install(self, text="1", **env):
        """What Apple's Installer does: copies each package to its place, then runs its script.
        Version 3 has one Max for Live device and one Audio Unit less."""
        out = self.t / f"out{text}"
        if not out.exists():
            built = standin.make("macos", self.t / f"built{text}", text)
            if text == "3":
                shutil.rmtree(built / "CommonTone_Keel.component")
            build("macos", built, out, "--stage-only", devices=fewer_devices(self.t / "fewer", "MIDI Generators/Walker.amxd") if text == "3" else None)
        work, said = out / "work-macos", ""
        ready = builder.collect("macos", self.t / f"built{text}", False)
        places = {"support": self.support, "base": self.apps, **{p["id"]: self.disk / p["folders"]["macos"]["everyone"].lstrip("/") for p, _ in ready}}
        for ident, place in places.items():
            shutil.copytree(work / ident / "root", place, dirs_exist_ok=True, symlinks=True)
            after = work / ident / "scripts/postinstall"
            if after.exists():
                r = subprocess.run([after, "x.pkg", place, self.disk, self.disk], capture_output=True, text=True, env=self.env(**env), stdin=subprocess.DEVNULL)
                self.assertEqual((r.returncode, r.stderr), (0, ""), ident)
                said += r.stdout
        return said

    def uninstall(self):
        r = subprocess.run(["sh", self.support / "uninstall.sh", "--yes"], capture_output=True, text=True, env=self.env())
        self.assertEqual((r.returncode, r.stderr), (0, ""))
        return r.stdout

    def assert_devices(self, library):
        for place, src in devices.built(builder.DEVICES).items():
            self.assertEqual((library / place).read_bytes(), src.read_bytes())

    def test_silent(self):
        self.install(COMMAND_LINE_INSTALL="1")
        for f in ("Library/Audio/Plug-Ins/VST3/CommonTone.vst3", "Library/Audio/Plug-Ins/CLAP/CommonTone.clap", "Library/Audio/Plug-Ins/Components/CommonTone_Keel.component",
                  "Applications/Common Tone/Common Tone Camera.app", "Applications/Common Tone/Common Tone Loader.app", "Applications/Common Tone/common-tone",
                  "Applications/Common Tone/Read me.txt", "Applications/Common Tone/Uninstall Common Tone.command", "usr/local/bin/common-tone"):
            self.assertTrue((self.disk / f).exists(), f)
        self.assert_devices(self.library)
        self.assertIn("Not ours, so it stays", self.uninstall())
        self.assert_same(tree(self.disk, self.library), self.before)
        self.assertEqual(set((self.t / "log").read_text().split()), {"a"}, "the library must only be touched as its owner")

    def test_update_and_another_library(self):
        self.install(COMMAND_LINE_INSTALL="1")
        other = self.t / "Other library"
        other.mkdir()
        self.install("2", CT_ANSWER=f"{other}/")
        self.assert_devices(other)
        self.assertFalse((self.library / devices.RECORD).exists())
        self.assertIn(b"stand-in library 2", (self.disk / "Library/Audio/Plug-Ins/VST3/CommonTone.vst3/Contents/MacOS/CommonTone").read_bytes())
        self.uninstall()
        self.assertEqual(list(other.iterdir()), [])
        self.assert_same(tree(self.disk, self.library), self.before)

    def test_what_a_new_version_no_longer_has(self):
        self.install(COMMAND_LINE_INSTALL="1")
        gone = [self.disk / "Library/Audio/Plug-Ins/Components/CommonTone_Keel.component", self.apps / "Max for Live/MIDI Generators/Walker.amxd",
                self.library / "MIDI Tools/Max Generators/Common Tone/Walker.amxd"]
        self.assertTrue(all(f.exists() for f in gone))
        self.install("3", COMMAND_LINE_INSTALL="1")
        self.assertEqual([f for f in gone if f.exists()], [])
        self.assertEqual(len(devices.read(self.library)[0]), len(devices.built(builder.DEVICES)) - 1)
        self.uninstall()
        self.assert_same(tree(self.disk, self.library), self.before)

    def test_other_files_in_our_folder_stay(self):
        self.install(COMMAND_LINE_INSTALL="1")
        theirs = [put(self.apps / f, "somebody else's") for f in ("Max for Live/Instruments/mine.amxd", "Licences/mine.txt", "mine.txt")]
        self.assertIn("There are other files in", self.uninstall())
        self.assertEqual({f for f in self.apps.rglob("*") if f.is_file()}, set(theirs))

    def test_the_person_says_no(self):
        for answer in ("", "-"):  # Closed the window; chose "Do not copy them".
            self.assertIn("not copied", self.install(CT_ANSWER=answer))
            self.assertFalse((self.library / devices.RECORD).exists())

    def test_nobody_logged_in(self):
        self.assertIn("Nobody is logged in", self.install(CT_PERSON="root", COMMAND_LINE_INSTALL="1"))
        self.uninstall()
        self.assert_same(tree(self.disk, self.library), self.before)

    def test_old_copies(self):
        mine = self.home / "Library/Audio/Plug-Ins/VST3/CommonTone.vst3"
        theirs = put(self.home / "Library/Audio/Plug-Ins/CLAP/CommonTone.clap/Contents/Info.plist", self.plist("com.someone.else"))
        put(mine / "Contents/Info.plist", self.plist("org.common-tone.suite.vst3"))
        self.assertIn("Older copies hide the new version", self.install(COMMAND_LINE_INSTALL="1"))
        self.assertTrue(mine.exists())
        self.install(CT_ANSWER="-")
        self.assertFalse(mine.exists())
        self.assertTrue(theirs.exists())

    def test_foreign_command_stays(self):
        link = put(self.disk / "usr/local/bin/common-tone", "somebody else's")
        self.install(COMMAND_LINE_INSTALL="1")
        self.uninstall()
        self.assertEqual(link.read_text(), "somebody else's")

    def test_question_before_removing(self):
        self.install(COMMAND_LINE_INSTALL="1")
        now = tree(self.disk)
        r = subprocess.run(["sh", self.support / "uninstall.sh"], input="no\n", capture_output=True, text=True, env=self.env())
        self.assertIn("Nothing was changed", r.stdout)
        self.assert_same(tree(self.disk), now)


@unittest.skipUnless(REAL, "needs a Mac with COMMON_TONE_TEST_INSTALL=yes")
class Real(Case):
    def everything(self):
        pc = Computer()
        return sorted(str(f) for p in pc.parts() if p["kind"] != "devices" for f in pc.copies(p, "everyone"))

    def test_install_update_remove(self):
        t = self.temp()
        self.assertEqual(self.everything(), [], "Common Tone is on this Mac already, so nothing is touched")
        library = Path.home() / "Library/Preferences/Ableton/Live 99.0/Library.cfg"
        put(library, library_cfg(t))
        self.addCleanup(shutil.rmtree, library.parent)
        (t / "User Library").mkdir()
        for text in ("1", "2"):
            plugins = Path(os.environ["COMMON_TONE_TEST_PLUGINS"]) if os.environ.get("COMMON_TONE_TEST_PLUGINS") else standin.make("macos", t / f"built{text}", text)
            build("macos", plugins, t / "out", "--allow-missing")
            package = next((t / "out").glob("*.pkg"))
            subprocess.run(["sudo", "installer", "-pkg", package, "-target", "/", "-verboseR"], check=True)
            here = self.everything()
            for name in ("CommonTone.vst3", "CommonTone.clap", "common-tone"):
                self.assertTrue(any(f.endswith("/" + name) for f in here), (name, here))
            self.assertFalse(any(f.endswith(".component") for f in here), "Audio Units are only installed when chosen")
            self.assertEqual(devices.checksum(Path("/Library/Audio/Plug-Ins/VST3/CommonTone.vst3/Contents/MacOS/CommonTone")), devices.checksum(plugins / "CommonTone.vst3/Contents/MacOS/CommonTone"))
            self.assertEqual(len(devices.read(t / "User Library")[0]), len(devices.built(builder.DEVICES)))
        subprocess.run(["sudo", "sh", "/Library/Application Support/Common Tone/uninstall.sh", "--yes"], check=True)
        self.assertEqual(self.everything(), [])
        for f in ("/Applications/Common Tone", "/Library/Application Support/Common Tone", "/usr/local/bin/common-tone"):
            self.assertFalse(os.path.lexists(f), f)
        self.assertEqual(list((t / "User Library").iterdir()), [])
        self.assertNotIn("org.common-tone.pkg", subprocess.run(["pkgutil", "--pkgs"], capture_output=True, text=True).stdout)


if __name__ == "__main__":
    unittest.main()
