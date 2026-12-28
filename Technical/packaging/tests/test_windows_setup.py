"""The Windows setup program: installs, updates and removes stand-in plugins, and looks at every file.

Runs on Windows, or anywhere under Wine. It really installs, so it asks for a go-ahead:

  Windows, as administrator:  set COMMON_TONE_TEST_INSTALL=yes
  Wine:                       COMMON_TONE_WINE=<script that starts a program under Wine>
                              COMMON_TONE_WINE_DRIVE=<its drive C, for instance ~/.wine/drive_c>
It refuses to start where Live or Common Tone is already installed.
Then: python -m unittest discover -s Technical/packaging/tests
"""
import contextlib
import os
import shutil
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

import common
from common import Case, fewer_devices, library_cfg, put, tree

import build
import devices
import standin

WINE, DRIVE = os.environ.get("COMMON_TONE_WINE"), os.environ.get("COMMON_TONE_WINE_DRIVE")
READY = bool(WINE and DRIVE) or (os.name == "nt" and os.environ.get("COMMON_TONE_TEST_INSTALL") == "yes")
C = Path(DRIVE) if DRIVE else Path("C:/")
FILES = C / "Program Files"
VST3 = FILES / "Common Files/VST3/CommonTone.vst3/Contents/x86_64-win/CommonTone.vst3"
CLAP = FILES / "Common Files/CLAP/CommonTone.clap"
APP = FILES / "Common Tone"
MENU = C / "ProgramData/Microsoft/Windows/Start Menu/Programs/Common Tone"
WALKER = "MIDI Generators/Walker.amxd"
QUIET = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]


def start(*cmd, **how):
    return subprocess.Popen([*([WINE] if WINE else []), *map(str, cmd)], **how)


def windows_path(path):
    return "C:\\" + str(path.relative_to(C)).replace("/", "\\") if DRIVE else str(path)


@unittest.skipUnless(READY, "needs Windows with COMMON_TONE_TEST_INSTALL=yes, or Wine")
class Setup(Case):
    @classmethod
    def setUpClass(cls):
        cls.appdata = Path(os.environ["APPDATA"]) if os.name == "nt" else next((C / "users").glob("[!P]*")) / "AppData/Roaming"
        # The tests make and delete these folders. On a computer where somebody makes music they are real.
        real = [f for f in (cls.appdata / "Ableton", cls.appdata / "Common Tone", APP, VST3, CLAP) if f.exists()]
        if real:
            raise unittest.SkipTest(f"Live or Common Tone is on this computer, so nothing is touched: {real[0]}")
        cls.temp = Path(tempfile.mkdtemp(prefix="ct-setup-"))
        cls.setups, cls.sources = {}, {}
        for text in ("1", "2", "3"):
            cls.sources[text] = standin.make("windows", cls.temp / f"plugins {text}", text)
            out = cls.temp / f"out{text}"
            # The third version has one device less.
            common.build("windows", cls.sources[text], out, devices=fewer_devices(cls.temp / "devices", WALKER) if text == "3" else None)
            cls.setups[text] = next(out.glob("*-Setup.exe"))

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.temp, ignore_errors=True)

    def setUp(self):
        self.uninstall()
        # A pretended Live, whose User Library has been moved. The newest version by number counts.
        appdata = self.appdata
        self.person = appdata.parents[1]
        self.ableton = appdata / "Ableton"
        self.play = C / "ct test Müsik & Co"
        for f in (self.ableton, self.play):
            shutil.rmtree(f, ignore_errors=True)
        self.library = self.play / "User Library"
        (self.library / "Presets/Audio Effects").mkdir(parents=True)
        self.live("Live 12.4.9", self.play / "old")
        self.live("Live 12.4.16", self.play)
        # Things that belong to somebody else and must survive everything.
        self.decoys = [FILES / "Common Files/VST3/Other.vst3/Contents/x86_64-win/Other.vst3", FILES / "Common Files/CLAP/Other.clap",
                       self.library / "Presets/Audio Effects/Max Audio Effect/Common Tone/My own.amxd", self.library / "Presets/Audio Effects/mine.adv",
                       appdata / "Common Tone/Presets/mine.json"]
        for f in self.decoys:
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_text("somebody else's")
        self.addCleanup(self.clean)
        self.before = self.everything()

    def clean(self):
        self.uninstall()
        for f in (self.ableton, self.play, self.person / "AppData/Roaming/Common Tone", self.decoys[0].parents[2]):
            shutil.rmtree(f, ignore_errors=True)
        self.decoys[1].unlink(missing_ok=True)

    def everything(self):
        """Our folders with all contents, and the names of what is next to them."""
        beside = {f"{f} (name)": True for d in (FILES, FILES / "Common Files", MENU.parent, self.person / "AppData/Roaming") for f in d.iterdir()}
        return beside | tree(APP, *(f.parent for f in (CLAP, self.decoys[0].parents[2])), self.play, MENU, *(self.person / "AppData" / f for f in ("Roaming/Ableton", "Roaming/Common Tone", "Local/Programs/Common")))

    def live(self, name, where):
        cfg = self.ableton / name / "Preferences/Library.cfg"
        cfg.parent.mkdir(parents=True, exist_ok=True)
        cfg.write_text(library_cfg(windows_path(where).replace("\\", "/") + "/"), encoding="utf-8")

    def install(self, text="1", *options):
        log = self.temp / "setup.log"
        log.unlink(missing_ok=True)
        code = start(self.setups[text], *QUIET, f"/LOG={build.win(log)}", *options).wait(timeout=300)
        self.log = log.read_text(encoding="utf-8-sig", errors="replace") if log.exists() else ""
        return code

    def uninstall(self, app=APP):
        """Runs the removal program, which goes on in a copy of itself, and waits for the end."""
        exe = app / "unins000.exe"
        if not exe.exists():
            return None
        code = start(exe, *QUIET).wait(timeout=300)
        for _ in range(100):
            if code or not exe.exists():
                break
            time.sleep(0.1)
        time.sleep(0.5)  # Its folder goes a moment after it.
        return code

    @contextlib.contextmanager
    def held(self, f):
        """Keeps a file open, as Live does. Not for places with "&" or "ü": cmd trips over them."""
        holder = C / "ct-hold.bat"
        holder.write_text(f'@ping -n 60 127.0.0.1 < "{windows_path(f)}"\n')
        user = start("cmd", "/c", windows_path(holder), stdout=subprocess.DEVNULL)
        time.sleep(2)
        try:
            yield
        finally:
            start("taskkill", "/f", *(["/im", "ping.exe"] if WINE else ["/t", "/pid", user.pid]), stdout=subprocess.DEVNULL).wait()
            user.wait(timeout=30)
            holder.unlink()

    def assert_installed(self, text, library):
        source = self.sources[text]
        self.assertEqual(VST3.read_bytes(), (source / "CommonTone.vst3/Contents/x86_64-win/CommonTone.vst3").read_bytes())
        self.assertEqual(CLAP.read_bytes(), (source / "CommonTone.clap").read_bytes())
        for name in ("common-tone.exe", "common-tone-camera.exe", "common-tone-loader.exe"):
            self.assertEqual((APP / name).read_bytes(), (source / name).read_bytes(), name)
        for name in ("common-tone-live-mcp.js", "Read me.txt", "Licences/MIT.txt", "Max for Live/MIDI Generators/Walker.amxd"):
            self.assertTrue((APP / name).is_file(), name)
        for name in ("Common Tone Loader", "Common Tone Camera", "Common Tone command line", "Common Tone, read me"):
            self.assertTrue((MENU / f"{name}.lnk").is_file(), name)
        for place, src in devices.built(build.DEVICES).items():
            self.assertEqual((library / place).read_bytes(), src.read_bytes(), place)

    def assert_decoys(self):
        for f in self.decoys:
            self.assertEqual(f.read_text(), "somebody else's", f)

    def test_install_and_remove(self):
        self.assertEqual(self.install(), 0, "exit code")
        self.assert_installed("1", self.library)
        self.assert_decoys()
        self.assertEqual(self.uninstall(), 0)
        self.assert_same(self.everything(), self.before)

    def test_update_keeps_what_the_person_changed(self):
        self.install()
        changed = self.library / "MIDI Tools/Max Generators/Common Tone/Walker.amxd"
        changed.write_text("my Walker")
        self.assertEqual(self.install("2"), 0)
        self.assert_installed("2", self.library)
        kept = changed.with_name("Walker (my version).amxd")
        self.assertEqual(kept.read_text(), "my Walker")
        changed.write_text("mine again")
        self.assertEqual(self.uninstall(), 0)
        self.assertEqual((changed.read_text(), kept.read_text()), ("mine again", "my Walker"))
        left = set(self.everything()) - set(self.before)
        self.assertEqual({Path(f).name for f in left if not f.endswith(" (name)")}, {"MIDI Tools", "Max Generators", "Common Tone", changed.name, kept.name})
        self.assert_decoys()

    def test_file_in_use(self):
        self.install()
        now = self.everything()
        for f in (VST3, CLAP, APP / "common-tone-camera.exe"):
            with self.subTest(f.name), self.held(f):
                self.assertEqual(self.install("2"), 7)
                self.assertIn(f"file: {f.name}", self.log)
                self.assertNotEqual(self.uninstall(), 0)
                self.assert_same(self.everything(), now)
        self.assertEqual(self.install("2"), 0)

    def test_taking_away_parts(self):
        self.install()
        self.assertEqual(self.install("2", "/COMPONENTS=vst3"), 0)
        self.assertTrue(VST3.exists())
        self.assertEqual([f for f in (CLAP, APP / "Max for Live", APP / "common-tone.exe", APP / "common-tone-loader.exe", MENU / "Common Tone Camera.lnk") if f.exists()], [])
        self.assertFalse((self.library / devices.RECORD).exists())
        self.assert_decoys()
        self.uninstall()
        self.assert_same(self.everything(), self.before)

    def test_device_in_use(self):
        """The rest is installed, nothing half-made stays, and the device is still known as ours."""
        library = C / "ct-plain/User Library"
        library.mkdir(parents=True)
        self.addCleanup(shutil.rmtree, library.parent)
        self.assertEqual(self.install("1", f"/USERLIBRARY={windows_path(library)}"), 0)
        walker = library / "MIDI Tools/Max Generators/Common Tone/Walker.amxd"
        with self.held(walker):
            self.assertEqual(self.install("3"), 0)
            self.assertIn("Could not delete", self.log)
            self.assertEqual(self.uninstall(), 0)
        self.assertEqual({f.name for f in library.rglob("*") if f.is_file()}, {walker.name, devices.RECORD})
        self.assertEqual(self.install("3", f"/USERLIBRARY={windows_path(library)}"), 0)
        self.assertFalse(walker.exists())

    def test_device_that_a_new_version_no_longer_has(self):
        self.install()
        walker = self.library / "MIDI Tools/Max Generators/Common Tone/Walker.amxd"
        self.assertTrue(walker.exists() and (APP / "Max for Live" / WALKER).exists())
        self.assertEqual(self.install("3"), 0)
        self.assertFalse(walker.exists() or (APP / "Max for Live" / WALKER).exists())
        self.assertEqual(len(devices.read(self.library)[0]), len(devices.built(build.DEVICES)) - 1)
        self.uninstall()
        self.assert_same(self.everything(), self.before)

    def test_programs_into_a_folder_of_the_person(self):
        music = self.play / "Music"
        theirs = [put(music / f, "somebody else's") for f in ("Read me.txt", "Max for Live/mine.amxd", "Max for Live/Instruments/my synth.amxd")]
        self.assertEqual(self.install("1", f"/DIR={windows_path(music)}"), 0)
        app = music / "Common Tone"
        self.assertTrue((app / "common-tone.exe").exists())
        # A device of the person's right next to ours is neither installed nor deleted.
        theirs.append(put(app / "Max for Live/Instruments/another.amxd", "somebody else's"))
        self.assertEqual(self.install("2"), 0)
        self.assertEqual(self.install("2", "/COMPONENTS=vst3"), 0)
        self.assertFalse((app / "Max for Live" / WALKER).exists())
        self.assertEqual(self.uninstall(app), 0)
        for f in theirs:
            self.assertEqual(f.read_text(), "somebody else's", f)
        self.assertEqual({f for f in music.rglob("*") if f.is_file()}, set(theirs))
        self.assert_decoys()

    def test_library_away_during_an_update(self):
        """A drive was not connected, so the devices went to another library. Both are cleaned up."""
        self.install()
        away, other = self.play / "away", self.play / "old/User Library"
        other.mkdir(parents=True)
        self.library.rename(away)
        self.assertEqual(self.install("2"), 0)
        self.assertIn("of last time cannot be reached", self.log)
        self.assert_installed("2", other)
        away.rename(self.library)
        self.assertEqual(self.uninstall(), 0)
        self.assertFalse((self.library / devices.RECORD).exists() or list(other.iterdir()))
        self.assert_decoys()

    def test_first_install_with_few_parts_touches_nothing_else(self):
        theirs = CLAP.with_name("CommonTone.clap")
        theirs.write_text("put here by hand")
        self.addCleanup(theirs.unlink, missing_ok=True)
        self.assertEqual(self.install("1", "/COMPONENTS=vst3"), 0)
        self.assertEqual(theirs.read_text(), "put here by hand")

    def test_without_live(self):
        shutil.rmtree(self.ableton)
        self.assertEqual(self.install(), 0)
        self.assertTrue(VST3.exists())
        self.assertFalse((APP / "Max for Live").exists())

    def test_given_library(self):
        other = self.play / "Another"
        other.mkdir()
        self.assertEqual(self.install("1", f"/USERLIBRARY={windows_path(other)}"), 0)
        self.assert_installed("1", other)
        # Choosing another library moves the devices.
        self.assertEqual(self.install("2", f"/USERLIBRARY={windows_path(self.library)}"), 0)
        self.assert_installed("2", self.library)
        self.assertEqual(list(other.iterdir()), [])

    def test_given_library_that_does_not_exist(self):
        self.assertEqual(self.install("1", r"/USERLIBRARY=C:\nowhere"), 7)
        self.assert_same(self.everything(), self.before)

    def test_library_moved_before_removal(self):
        self.install()
        moved = self.play / "moved"
        moved.mkdir()
        self.library.rename(moved / "User Library")
        self.live("Live 12.4.16", moved)
        self.assertEqual(self.uninstall(), 0)
        self.assertFalse((moved / "User Library" / devices.RECORD).exists())
        self.assertFalse((moved / "User Library/MIDI Tools").exists())

    def test_list_cannot_point_elsewhere(self):
        self.install()
        victim = self.play / "victim.amxd"
        victim.write_text("precious")
        listing = self.library / devices.RECORD
        lines = [f"{devices.checksum(victim)}  {p}" for p in ("../victim.amxd", "MIDI Tools/Max Generators/Common Tone/../../../../victim.amxd",
                 "MIDI Tools/Max Generators/Common Tone/..\\..\\..\\..\\victim.amxd", windows_path(victim))]
        with listing.open("a", encoding="utf-8") as f:
            f.write("\n".join(lines) + "\n# made: ..\n# made: Presets/../..\n")
        self.uninstall()
        self.assertEqual(victim.read_text(), "precious")

    def test_older_copy_is_reported_not_deleted_silently(self):
        old = self.person / "AppData/Local/Programs/Common/CLAP/CommonTone.clap"
        old.parent.mkdir(parents=True, exist_ok=True)
        old.write_text("older")
        self.addCleanup(shutil.rmtree, old.parents[1])
        self.assertEqual(self.install(), 0)
        self.assertIn("may hide the new version", self.log)
        self.assertEqual(old.read_text(), "older")

    @unittest.skipIf(os.name == "nt", "Windows does not let anyone invent a person")
    def test_another_person_is_logged_in(self):
        """An administrator typed the password: the library is that of the person at the desk."""
        shutil.rmtree(self.ableton)
        desk, sid = self.play / "desk", "S-1-5-21-1111111111-222222222-333333333-1009"
        library = desk / "Documents/Ableton/User Library"
        library.mkdir(parents=True)

        def reg(*a):
            start("reg", *a, stdout=subprocess.DEVNULL).wait()

        profiles = rf"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList\{sid}"
        reg("add", profiles, "/v", "ProfileImagePath", "/t", "REG_EXPAND_SZ", "/d", windows_path(desk).replace("C:", "%SystemDrive%"), "/f")
        reg("add", rf"HKU\{sid}\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders", "/v", "Personal", "/t", "REG_EXPAND_SZ", "/d", r"%USERPROFILE%\Documents", "/f")
        self.addCleanup(reg, "delete", profiles, "/f")
        self.addCleanup(reg, "delete", rf"HKU\{sid}", "/f")
        self.assertEqual(self.install(), 0)
        self.assert_installed("1", library)


if __name__ == "__main__":
    unittest.main()
