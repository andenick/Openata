"""What the tests share."""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
PACKAGING = HERE.parent
ROOT = PACKAGING.parents[1]
sys.path[:0] = [str(HERE), str(PACKAGING)]

LIBRARY_CFG = """<?xml version="1.0" encoding="UTF-8"?>
<Ableton MajorVersion="5" MinorVersion="12.0"><ContentLibrary><UserLibrary><LibraryProject>
<ProjectName Value="{name}" /><DisplayName Value="x" /><ProjectPath Value="{path}" />
</LibraryProject></UserLibrary></ContentLibrary></Ableton>
"""


def library_cfg(path, name="User Library"):
    esc = lambda t: str(t).replace("&", "&amp;").replace('"', "&quot;")
    return LIBRARY_CFG.format(path=esc(path), name=esc(name))


def put(path, text="x"):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(text if isinstance(text, bytes) else text.encode())
    return path


def tree(*folders):
    """Every file and folder with its contents, to prove what changed."""
    return {str(f): f.readlink() if f.is_symlink() else f.read_bytes() if f.is_file() else None
            for top in folders if top.exists() for f in [top, *top.rglob("*")]}


def build(system, plugins, out, *options, devices=None):
    """Runs build.py. `devices` is a folder of Max for Live devices to take instead of the real ones."""
    code = "import sys, pathlib; sys.path.insert(0, sys.argv.pop(1)); import build; build.DEVICES = pathlib.Path(sys.argv.pop(1) or build.DEVICES); build.main()"
    subprocess.run([sys.executable, "-c", code, PACKAGING, devices or "", system, "--plugins", plugins, "--out", out, *options], check=True, stdout=subprocess.DEVNULL)


def fewer_devices(folder, *leave_out):
    """The devices of a later version that no longer has some, given as kind/name."""
    for f in ROOT.glob("Outputs/max_for_live/*/*.amxd"):
        if f.relative_to(f.parents[1]).as_posix() not in leave_out:
            put(folder / f.parent.name / f.name, f.read_bytes())
    put(folder / "agent/common-tone-live-mcp.js")
    return folder


# The administrator may write everywhere, so the tests take that power away where they have it.
PERSON = ["setpriv", "--bounding-set=-all", "--inh-caps=-all"] if hasattr(os, "getuid") and os.getuid() == 0 else []


class Case(unittest.TestCase):
    maxDiff = 2000

    def temp(self):
        t = tempfile.TemporaryDirectory(prefix="ct test Müsik & Co ")
        self.addCleanup(t.cleanup)
        return Path(t.name).resolve()

    def close(self, folder):
        """Nobody but the administrator may write to this folder until the test is over."""
        if os.name == "nt":
            self.skipTest("Windows has other rules for folders")
        folder.mkdir(parents=True, exist_ok=True)
        folder.chmod(0o555)
        self.addCleanup(lambda: folder.exists() and folder.chmod(0o755))
        return folder

    def assert_same(self, now, before):
        """Says which files differ, not what is in them."""
        self.assertEqual({f for f in {*now, *before} if now.get(f, "missing") != before.get(f, "missing")}, set())
