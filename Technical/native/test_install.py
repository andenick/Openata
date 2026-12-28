"""Run with python Technical/native/test_install.py. All installs use temporary folders."""
import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("openata_install", Path(__file__).with_name("install.py"))
installer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(installer)


class Install(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.pkg = self.root / "Distribution"
        self.vst = self.root / "VST 3"
        self.clap = self.root / "CLAP"
        self.binary = Path("Openata.vst3/Contents/test/Openata.so")
        (self.pkg / self.binary).parent.mkdir(parents=True)
        (self.pkg / self.binary).write_bytes(b"v1")
        (self.pkg / "Openata.clap").write_bytes(b"c1")
        package = patch.object(installer, "PACKAGE", self.pkg)
        package.start()
        self.addCleanup(package.stop)

    def execute(self, action):
        with contextlib.redirect_stdout(io.StringIO()):
            installer.run(action, self.vst, self.clap)

    def test_optional_stack_does_not_replace_the_suite(self):
        self.execute("install")
        (self.pkg / "Openata FX Stack.clap").write_bytes(b"stack")
        shutil.copytree(self.pkg / "Openata.vst3", self.pkg / "Openata FX Stack.vst3")
        with patch.object(installer, "PRODUCT", "Openata FX Stack"):
            self.execute("install")
            self.execute("verify")
            self.assertEqual((self.clap / "Openata FX Stack.clap").read_bytes(), b"stack")
            self.execute("remove")
        self.execute("verify")
        self.assertEqual((self.clap / "Openata.clap").read_bytes(), b"c1")

    def test_cli_from_unrelated_directory(self):
        script = shutil.copy2(installer.__file__, self.pkg)
        for action in ("install", "install", "verify", "remove", "remove"):
            subprocess.run([sys.executable, script, action, "--vst3-dir", self.vst,
                            "--clap-dir", self.clap], cwd=self.root, check=True, capture_output=True)
        self.assertEqual(list(self.vst.iterdir()) + list(self.clap.iterdir()), [])
        with self.assertRaises(ValueError):
            self.execute("verify")

    def test_user_paths(self):
        with patch.object(Path, "home", return_value=self.root):
            with patch.object(sys, "platform", "linux"):
                self.assertEqual(installer.defaults(), (self.root / ".vst3", self.root / ".clap"))
            with patch.object(sys, "platform", "darwin"):
                self.assertEqual(installer.defaults()[1], self.root / "Library/Audio/Plug-Ins/CLAP")
            with patch.object(sys, "platform", "win32"), patch.dict(os.environ, LOCALAPPDATA=str(self.root)):
                self.assertEqual(installer.defaults()[0], self.root / "Programs/Common/VST3")

    def test_bundle_update_and_removal_without_source(self):
        clap = self.pkg / "Openata.clap"
        clap.unlink()
        clap.mkdir()
        (clap / "plugin").write_bytes(b"c1")
        self.execute("install")
        (clap / "plugin").write_bytes(b"c2")
        with self.assertRaises(ValueError):
            self.execute("verify")
        self.execute("install")
        self.assertEqual((self.clap / "Openata.clap/plugin").read_bytes(), b"c2")
        shutil.rmtree(self.pkg)
        self.execute("remove")

    def test_manifest_rejects_corrupt_source(self):
        record = {"openata": 1, "files": installer.inventory(self.pkg)}
        (self.pkg / "Openata-files.json").write_text(json.dumps(record))
        (self.pkg / self.binary).write_bytes(b"broken")
        with self.assertRaises(ValueError):
            self.execute("install")
        self.assertFalse(self.vst.exists())

    def test_unowned_conflict_and_edits_preserved(self):
        self.clap.mkdir()
        third_party = self.clap / "Openata.clap"
        third_party.write_bytes(b"mine")
        with self.assertRaises(ValueError):
            self.execute("install")
        self.assertFalse(self.vst.exists())
        self.assertEqual(third_party.read_bytes(), b"mine")
        third_party.unlink()
        self.execute("install")
        extra = self.vst / "Openata.vst3/my preset"
        extra.write_bytes(b"mine")
        for action in ("install", "verify", "remove"):
            with self.assertRaises(ValueError):
                self.execute(action)
            self.assertEqual(extra.read_bytes(), b"mine")
            self.assertEqual(third_party.read_bytes(), b"c1")

    def test_receipt_cannot_redirect_removal(self):
        self.execute("install")
        receipt = self.clap / ".Openata.clap.receipt.json"
        receipt.write_text(json.dumps({"target": str(self.pkg)}))
        with self.assertRaises(ValueError):
            self.execute("remove")
        self.assertTrue((self.pkg / self.binary).is_file())
        self.assertTrue((self.vst / self.binary).is_file())

    def test_links_are_never_followed(self):
        self.execute("install")
        binary = self.vst / self.binary
        binary.unlink()
        try:
            binary.symlink_to(self.pkg / self.binary)
        except OSError:
            self.skipTest("Links unavailable")
        with self.assertRaises(ValueError):
            self.execute("remove")
        self.assertTrue(binary.is_symlink())

    def test_failed_second_update_restores_both_plugins_and_receipts(self):
        self.execute("install")
        previous = installer.inventory(self.vst), installer.inventory(self.clap)
        (self.pkg / self.binary).write_bytes(b"v2")
        (self.pkg / "Openata.clap").write_bytes(b"c2")
        real = installer.move

        def fail(src, dst):
            if src.name == "new" and dst.name == "Openata.clap":
                raise PermissionError("busy")
            real(src, dst)

        with patch.object(installer, "move", fail), self.assertRaises(PermissionError):
            self.execute("install")
        self.assertEqual(previous, (installer.inventory(self.vst), installer.inventory(self.clap)))


if __name__ == "__main__":
    unittest.main()
