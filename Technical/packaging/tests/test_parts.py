"""parts.json, and how it is read. The folders are written out again here on purpose: a slip in
parts.json would otherwise go into every installer unnoticed."""
import os
import re
import unittest
from unittest import mock

from common import PACKAGING, Case, library_cfg, put

import build
import devices
import standin
from parts import PARTS, Computer, live_version

WINDOWS = {"Home": "C:/Users/a", "Documents": "D:/Docs", "AppData": "C:/Users/a/AppData/Roaming", "LocalAppData": "C:/Users/a/AppData/Local",
           "ProgramFiles": "C:/Program Files", "CommonProgramFiles": "C:/Program Files/Common Files"}
FOLDERS = {
    ("windows", "installer"): {
        "vst3": "C:/Program Files/Common Files/VST3", "clap": "C:/Program Files/Common Files/CLAP", "m4l": "C:/Program Files/Common Tone",
        "loader": "C:/Program Files/Common Tone", "camera": "C:/Program Files/Common Tone", "agent": "C:/Program Files/Common Tone"},
    ("windows", "script"): {
        "vst3": "C:/Program Files/Common Files/VST3", "clap": "C:/Program Files/Common Files/CLAP", "m4l": "None",
        "loader": "C:/Users/a/AppData/Local/Programs/Common Tone", "camera": "C:/Users/a/AppData/Local/Programs/Common Tone", "agent": "C:/Users/a/AppData/Local/Programs/Common Tone"},
    ("macos", "installer"): {
        "vst3": "/Library/Audio/Plug-Ins/VST3", "clap": "/Library/Audio/Plug-Ins/CLAP", "au": "/Library/Audio/Plug-Ins/Components", "m4l": "/Applications/Common Tone",
        "loader": "/Applications/Common Tone", "camera": "/Applications/Common Tone", "agent": "/Applications/Common Tone"},
    ("macos", "script"): {
        "vst3": "/Users/a/Library/Audio/Plug-Ins/VST3", "clap": "/Users/a/Library/Audio/Plug-Ins/CLAP", "au": "/Users/a/Library/Audio/Plug-Ins/Components", "m4l": "None",
        "loader": "/Users/a/Applications/Common Tone", "camera": "/Users/a/Applications/Common Tone", "agent": "/Users/a/.local/bin"},
    ("linux", "installer"): {"vst3": "/home/a/.vst3", "clap": "/home/a/.clap", "loader": "/home/a/.local/bin", "camera": "/home/a/.local/bin", "agent": "/home/a/.local/bin"},
}


class Parts(Case):
    def test_folders(self):
        named = {"windows": WINDOWS, "macos": {"Home": "/Users/a"}, "linux": {"Home": "/home/a"}}
        for (system, by), want in FOLDERS.items():
            pc = Computer(system, named[system])
            got = {p["id"]: str(pc.folder(p, pc.scope(p, by))).replace("\\", "/") for p in pc.parts()}
            self.assertEqual(got, want, (system, by))

    def test_texts_fit_every_installer(self):
        for p in PARTS["parts"]:
            for text in (p["title"], p["note"], p.get("menu", {}).get("name", "")):
                self.assertNotRegex(text, r"""["'{}\t\n&|$`\\]""", "this character has a meaning in one of the installers")

    def test_devices_have_a_place(self):
        built = devices.built(build.DEVICES)
        self.assertEqual(len(built), len(list(build.DEVICES.glob("*/*.amxd"))), "a folder of devices is missing in parts.json")
        self.assertTrue(all(devices.ours(p) for p in built))

    def test_generated_scripts_name_every_part(self):
        t = self.temp()
        for system in ("windows", "macos", "linux"):
            ready = build.collect(system, standin.make(system, t / system), False)
            pc = Computer(system)
            self.assertEqual([p["id"] for p, _ in ready], [p["id"] for p in pc.parts()])
            if system == "windows":
                text = build.inno_parts(ready, t)
                for p, files in ready:
                    self.assertIn(f'Name: "{p["id"]}"; Description: "{p["title"]}', text)
                self.assertIn(r"{commoncf64}\VST3\CommonTone.vst3\Contents\x86_64-win\CommonTone.vst3", text)
            else:
                text = build.shell_parts(system, ready)
                rows = [r.split("\t") for r in re.search(r"table='(.*?)'", text, re.S).group(1).split("\n")]
                self.assertEqual({len(r) for r in rows}, {7})
                self.assertTrue(all(all(r) for r in rows), "the shell reads two tabs in a row as one, so no field may be empty")

    def test_a_missing_part_stops_the_build(self):
        t = self.temp()
        plugins = standin.make("linux", t)
        (plugins / "common-tone-loader").unlink()
        with self.assertRaises(SystemExit) as stopped:
            build.collect("linux", plugins, False)
        self.assertIn("Common Tone Loader", str(stopped.exception))
        self.assertNotIn("loader", [p["id"] for p, _ in build.collect("linux", plugins, True)])

    def test_our_inno_setup_comes_before_the_one_on_the_path(self):
        """GitHub's machines have version 6 on the PATH, which cannot read our script."""
        t = self.temp()
        ours = put(t / "tools/inno/tools/ISCC.exe")
        old = put(t / "bin/iscc")
        old.chmod(0o755)
        with mock.patch.object(build, "ROOT", t), mock.patch.dict(os.environ, {"PATH": str(old.parent), "COMMON_TONE_ISCC": ""}):
            self.assertEqual(build.find_iscc(None), str(ours))
            ours.unlink()
            if os.name != "nt":
                self.assertEqual(build.find_iscc(None), str(old))

    def test_windows_setup_has_the_same_words(self):
        """Names that the hand-written half of the Windows setup shares with the rest."""
        text = (PACKAGING / "windows/CommonTone.iss").read_text()
        for define in set(re.findall(r"\{#(\w+)\}", text)) - {"Url", "UninstallerDir"}:
            self.assertRegex(build.inno_parts(build.collect("windows", standin.make("windows", self.temp()), False), self.temp()), rf"#define {define} ")


class Live(Case):
    def test_versions(self):
        names = ["Live 12.4.9", "Live 12.4.16", "Live 12.4.16b3", "Live 9.7", "Live 13.0b12", "Live 12.4", "Live Reports", "Live"]
        got = sorted(filter(live_version, names), key=live_version, reverse=True)
        self.assertEqual(got, ["Live 13.0b12", "Live 12.4.16", "Live 12.4.16b3", "Live 12.4.9", "Live 12.4", "Live 9.7"])

    def test_library(self):
        t = self.temp()
        pc = Computer("macos", {"Home": t}, t)
        prefs = t / "Library/Preferences/Ableton"
        self.assertEqual(pc.libraries(), [])
        put(prefs / "Live 12.4.9/Library.cfg", library_cfg(t / "old"))
        put(prefs / "Live 12.4.16/Library.cfg", library_cfg(f"{t}/new/", "My & Library"))
        put(prefs / "Live 11.0/Library.cfg", "<broken")
        put(prefs / "Live 10.0/Library.cfg", library_cfg("", "User Library"))
        self.assertEqual([str(f) for f, _ in pc.libraries()], [f"{t}/new/My & Library", f"{t}/old/User Library"])
        (t / "Music/Ableton/User Library").mkdir(parents=True)
        self.assertEqual(pc.libraries()[-1], (t / "Music/Ableton/User Library", "the usual place"))

    def test_library_on_windows(self):
        t = self.temp()
        named = {"AppData": t / "Roaming", "Documents": t / "Docs"}
        put(t / "Roaming/Ableton/Live 12.3.1/Preferences/Library.cfg", library_cfg("E:/Musik/"))
        self.assertEqual([str(f).replace("\\", "/") for f, _ in Computer("windows", named, t).libraries()], ["E:/Musik/User Library"])


if __name__ == "__main__":
    unittest.main()
