"""The Linux archive: unpacks it and runs install.sh with a home folder of its own."""
import os
import stat
import subprocess
import tarfile
import unittest

from common import PERSON, Case, build, put, tree

import standin

PLACES = {".vst3/CommonTone.vst3/Contents/x86_64-linux/CommonTone.so", ".clap/CommonTone.clap", ".local/bin/common-tone", ".local/bin/common-tone-camera", ".local/bin/common-tone-loader"}


@unittest.skipIf(os.name == "nt", "needs a Unix shell")
class Linux(Case):
    def setUp(self):
        self.t = self.temp()
        self.home = self.t / 'home $HOME "x" %f'
        self.theirs = [put(self.home / ".vst3/Other.vst3/x.so"), put(self.home / ".local/bin/common"), put(self.home / ".config/Common Tone/settings.json")]
        self.before = tree(self.home)

    def unpack(self, text="1"):
        build("linux", standin.make("linux", self.t / f"built {text}", text), self.t / f"out {text}")
        archive = next((self.t / f"out {text}").glob("*.tar.xz"))
        with tarfile.open(archive) as tar:
            self.assertEqual({(i.uid, i.gid, i.uname) for i in tar}, {(0, 0, "")}, "the archive names the person who built it")
            tar.extractall(self.t / f"download {text}", filter="data")
        return next((self.t / f"download {text}").iterdir()) / "install.sh"

    def run_script(self, *command, code=0):
        r = subprocess.run(command, capture_output=True, text=True, stdin=subprocess.DEVNULL, env={"HOME": str(self.home), "PATH": "/usr/bin:/bin"})
        self.assertEqual(r.returncode, code, r.stdout + r.stderr)
        self.assertNotIn("not found", r.stderr)
        return r.stdout + r.stderr

    def files(self):
        return {str(f.relative_to(self.home)) for f in self.home.rglob("*") if f.is_file()} - {str(f.relative_to(self.home)) for f in self.theirs}

    def test_everything(self):
        script = self.unpack()
        self.assertIn("Nobody is here to answer", self.run_script(script, code=1))
        self.run_script(script, "--dry-run")
        self.assert_same(tree(self.home), self.before)
        self.run_script(script, "--yes")
        entries = {f".local/share/applications/org.common-tone.{n}.desktop" for n in ("camera", "loader")}
        self.assertLessEqual(PLACES | entries, self.files())
        self.assertEqual({f for f in self.files() if not f.startswith(".local/share/common-tone/")}, PLACES | entries)
        self.assertTrue((self.home / ".local/bin/common-tone").stat().st_mode & stat.S_IXUSR)
        # Another version over it, with fewer parts.
        newer = self.unpack("2")
        self.run_script(newer, "--yes", "--parts", "vst3,camera")
        self.assertIn(b"stand-in library 2", (self.home / ".vst3/CommonTone.vst3/Contents/x86_64-linux/CommonTone.so").read_bytes())
        self.assertFalse((self.home / ".clap").exists() and list((self.home / ".clap").iterdir()))
        self.assertFalse((self.home / ".local/bin/common-tone").exists())
        # Removes itself without the downloaded folder.
        own = self.home / ".local/share/common-tone/install.sh"
        self.assertIn("can only remove", self.run_script(own, "--yes", code=1))
        self.run_script(own, "--remove", "--dry-run")
        self.assertTrue((self.home / ".local/bin/common-tone-camera").exists())
        self.run_script(own, "--remove", "--yes")
        self.assert_same(tree(self.home), self.before)
        self.assertIn("nothing to remove", self.run_script(script, "--remove", "--yes"))

    def test_unknown_words(self):
        script = self.unpack()
        self.run_script(script, "--parts", "vst3,vst2", "--yes", code=1)
        self.run_script(script, "--fast", code=1)
        self.assert_same(tree(self.home), self.before)

    def test_list_cannot_point_elsewhere(self):
        script = self.unpack()
        self.run_script(script, "--yes")
        victim = put(self.t / "CommonTone.clap", "precious")
        inside = put(self.home / "letter.txt", "precious")
        with (self.home / ".local/share/common-tone/installed.txt").open("a") as f:
            f.write(f"clap\t{victim}\nclap\t../CommonTone.clap\nclap\t.clap/../../CommonTone.clap\nclap\tletter.txt\nclap\t{self.home}\nclap\t.\nclap\t\nclap\t/\n")
        (self.t / "empty").mkdir()
        with (self.home / ".local/share/common-tone/folders.txt").open("a") as f:
            f.write(f"../empty\n{self.t / 'empty'}\n")
        self.run_script(script, "--remove", "--yes")
        self.assertTrue(victim.exists() and inside.exists() and (self.t / "empty").exists() and all(f.exists() for f in self.theirs))

    def test_a_strangers_program_with_our_name_stays(self):
        script = self.unpack()
        theirs = put(self.home / ".local/bin/common-tone", "somebody else's")
        self.assertIn("now called common-tone.before-common-tone,", self.run_script(script, "--yes"))
        self.assertNotIn("now called", self.run_script(self.unpack("2"), "--yes"), "our own older program is not somebody else's")
        self.run_script(script, "--remove", "--yes")
        self.assertFalse(theirs.exists())
        self.assertEqual(theirs.with_name("common-tone.before-common-tone").read_text(), "somebody else's")

    def test_a_space_after_the_comma(self):
        self.run_script(self.unpack(), "--yes", "--parts", "vst3, clap")
        self.assertTrue((self.home / ".clap/CommonTone.clap").exists())

    def test_folder_without_write_access(self):
        script, closed = self.unpack(), self.home / ".clap"
        closed.mkdir()
        before = tree(self.home)
        self.close(closed)
        said = self.run_script(*PERSON, script, "--yes", code=1)
        self.assertIn(f"You may not write to {closed}. Nothing was changed.", said)
        self.assert_same(tree(self.home), before)
        self.run_script(*PERSON, script, "--yes", "--parts", "vst3")
        self.assertTrue((self.home / ".vst3/CommonTone.vst3").exists())

    def test_a_file_where_a_folder_should_be(self):
        script = self.unpack()
        put(self.home / ".clap", "not a folder")
        before = tree(self.home)
        self.assertIn("is in the way", self.run_script(script, "--yes", code=1))
        self.assert_same(tree(self.home), before)

    def test_stopped_half_way(self):
        script = self.unpack()
        next(script.parent.glob("files/common-tone-camera")).unlink()  # As if the disk were full.
        self.assertIn("stopped half-way", self.run_script(script, "--yes", code=1))
        self.assertTrue((self.home / ".vst3/CommonTone.vst3").exists())
        self.run_script(self.home / ".local/share/common-tone/install.sh", "--remove", "--yes")
        self.assert_same(tree(self.home), self.before)

    def test_home_folder_renamed(self):
        self.run_script(self.unpack(), "--yes")
        new = self.t / "new home"
        self.home = self.home.rename(new)
        self.run_script(new / ".local/share/common-tone/install.sh", "--remove", "--yes")
        self.assertEqual(len([f for f in new.rglob("*") if f.is_file()]), len(self.theirs))

    def test_menu_entry_starts_the_program(self):
        script = self.unpack()
        self.run_script(script, "--yes", "--parts", "camera")
        entry = self.home / ".local/share/applications/org.common-tone.camera.desktop"
        line = next(l for l in entry.read_text().splitlines() if l.startswith("Exec="))[5:]
        # Undo the two layers that the format prescribes: first of the file, then of the command.
        text = line.replace("\\\\", "\0").replace("\0", "\\")
        program, i = "", 1
        while text[i] != '"':
            i += text[i] == "\\"
            program += text[i]
            i += 1
        self.assertEqual(program.replace("%%", "%"), str(self.home / ".local/bin/common-tone-camera"))


if __name__ == "__main__":
    unittest.main()
