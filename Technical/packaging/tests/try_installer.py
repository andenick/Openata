#!/usr/bin/env python3
"""Tries a finished installer on this computer: installs silently, checks every file, lets the
validators load the plugins from where they were installed, installs once more over it, removes it,
and compares with the time before. For CI, with the real plugins inside.

usage: try_installer.py INSTALLER [--tools DIR]        DIR holds clap-validator and pluginval

An existing Common Tone would be replaced and removed. So this wants COMMON_TONE_TEST_INSTALL=yes,
except on Linux, where it works in a home folder of its own.
"""
import argparse
import os
import plistlib
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
from pathlib import Path

from common import library_cfg, put

import build
import devices
from doctor import Doctor
from parts import SYSTEM, Computer, part


def check(what, good, detail=""):
    print(f"{'ok      ' if good else 'FAILED  '}{what}", flush=True)
    if not good:
        sys.exit(f"{what}: {detail}")


def run(*cmd, want=0, quiet=False):
    print("$", *cmd, flush=True)
    r = subprocess.run([str(c) for c in cmd], stdout=subprocess.PIPE if quiet else None, text=True)
    check(f"{Path(str(cmd[0])).name} ends with {want}", r.returncode == want, r.returncode)
    return r.stdout


class Installer:
    def __init__(self, file, temp):
        self.file, self.temp, self.pc = file, temp, Computer()
        self.library = temp / "User Library"
        if SYSTEM != "linux":
            # A pretended Live, newer than any real one, so that the devices have somewhere to go.
            self.live = self.pc.path({"windows": "{AppData}/Ableton/Live 99.0/Preferences", "macos": "{Home}/Library/Preferences/Ableton/Live 99.0"}[SYSTEM])
            self.library.mkdir()
            put(self.live / "Library.cfg", library_cfg(str(temp).replace("\\", "/") + "/"))

    def install(self, want=0):
        if SYSTEM == "windows":
            run(self.file, "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", f"/LOG={self.temp / 'setup.log'}", want=want)
        elif SYSTEM == "macos":
            # Audio Units are not ticked by default.
            choices = put(self.temp / "choices.plist", plistlib.dumps([{"choiceIdentifier": "au", "choiceAttribute": "selected", "attributeSetting": 1}]))
            run("sudo", "installer", "-pkg", self.file, "-target", "/", "-applyChoiceChangesXML", choices)
        else:
            if not (self.temp / "unpacked").exists():
                with tarfile.open(self.file) as tar:
                    tar.extractall(self.temp / "unpacked", filter="data")
            run(next((self.temp / "unpacked").iterdir()) / "install.sh", "--yes")

    def remove(self, want=0):
        if SYSTEM == "windows":
            folder = self.pc.folder(part("agent"), "everyone")
            run(folder / "unins000.exe", "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", want=want)
            for _ in range(100 if want == 0 else 0):  # Its last act, deleting itself, comes after the end.
                if not folder.exists():
                    break
                time.sleep(0.1)
        elif SYSTEM == "macos":
            run("sudo", "sh", "/Library/Application Support/Common Tone/uninstall.sh", "--yes")
        else:
            run("sh", Path.home() / ".local/share/common-tone/install.sh", "--remove", "--yes")

    def everything(self):
        """Names, sizes and dates of all there is where we could have put something."""
        places = {self.pc.folder(p, s) for p in self.pc.parts() for s in ("me", "everyone")} - {None}
        # Folders that belong to the system: look at them, but not into everything they hold.
        names = {str(f) for d in places | {d.parent for d in places} if d.is_dir() for f in d.iterdir()}
        # A new Mac has no folder for CLAP plugins yet. It belongs to all makers, so it stays, but empty.
        names -= {str(d) for d in places if d.is_dir() and d.name != "Common Tone" and not any(d.iterdir())}
        ours = [f for d in places if d.is_dir() for f in d.glob("[Cc]ommon*")] + [d for d in places if d.name == "Common Tone" and d.is_dir()]
        ours += [self.library] if self.library.is_dir() else []
        if SYSTEM == "linux":
            ours.append(Path.home())
        return names | {(str(f), f.stat().st_size, f.stat().st_mtime) for d in ours for f in [d, *d.rglob("*")] if f.is_file()}


def validate(pc, tools):
    """Both validators load the plugins from where they were installed. The long tests ran before."""
    clap, vst3 = (pc.copies(part(i), pc.scope(part(i), "installer"))[0] for i in ("clap", "vst3"))
    run(next(tools.glob("clap-validator*")), "validate", "--only-failed", "--include", "^(scan|create|descriptor|features|process-audio)", clap)
    pluginval = {"windows": tools / "pluginval.exe", "macos": tools / "pluginval.app/Contents/MacOS/pluginval", "linux": tools / "pluginval"}[SYSTEM]
    run(pluginval, "--strictness-level", "1", "--skip-gui-tests", "--validate-in-process" if SYSTEM == "linux" else "--validate", vst3)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("installer", type=Path)
    a.add_argument("--tools", type=Path)
    o = a.parse_args()
    if SYSTEM != "linux" and os.environ.get("COMMON_TONE_TEST_INSTALL") != "yes":
        sys.exit("This replaces and removes an existing Common Tone. Set COMMON_TONE_TEST_INSTALL=yes if that is fine.")
    temp = Path(tempfile.mkdtemp(prefix="ct-try-")).resolve()
    if SYSTEM == "linux":
        (temp / "home").mkdir()
        os.environ["HOME"] = str(temp / "home")
    it = Installer(o.installer.resolve(), temp)
    pc = it.pc
    try:
        before = it.everything()
        already = [f for p in pc.parts() for s in ("me", "everyone") for f in pc.copies(p, s)]
        check("nothing of Common Tone is here yet", not already, already)

        it.install()
        for p in pc.parts():
            check(f"{p['title']} is in {pc.folder(p, pc.scope(p, 'installer'))}", pc.copies(p, pc.scope(p, "installer")))
        if SYSTEM != "linux":
            state = devices.compare(it.library, devices.built(build.DEVICES))
            check("all Max for Live devices are in the User Library", not (state["missing"] or state["older"] or state["changed"]), state)
        found = Doctor(pc, build.DEVICES).examine()
        for f in found:
            print(f"        {f['level']}: {f['what']}")
        check("the doctor finds no problem", not [f for f in found if f["level"] == "problem"])
        check("the doctor could load the plugins", sum("can load" in f["what"] for f in found) >= 2)
        if o.tools:
            validate(pc, o.tools.resolve())

        def copies():
            return [f for p in pc.parts() for s in ("me", "everyone") for f in pc.copies(p, s)]

        now = copies()
        it.install()
        check("installing again leaves the same files", copies() == now, copies())
        if SYSTEM == "windows":
            now = it.everything()
            with open(Doctor(pc).library(pc.copies(part("vst3"), "everyone")[0]), "rb"):
                it.install(want=7)
                it.remove(want=1)
            check("while a program uses the plugins, nothing changes", it.everything() == now, it.everything() ^ now)

        it.remove()
        left = it.everything() ^ before
        check("removing leaves nothing behind and takes nothing else away", not left, left)
    finally:
        if SYSTEM != "linux":
            shutil.rmtree(it.live.parent if SYSTEM == "windows" else it.live, ignore_errors=True)
        shutil.rmtree(temp, ignore_errors=True)
    print("All is well.")


if __name__ == "__main__":
    main()
