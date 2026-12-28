"""Looks at an installation and says in plain words what is wrong and what to do about it.

Only looks: it changes nothing and sends nothing anywhere. `install.py doctor` prints the result,
`install.py doctor --json` gives it to other programs as a list of
{"level": "ok" | "note" | "problem", "part": id, "what": sentence, "fix": sentence or ""}.
"""
import hashlib
import os
import platform
import subprocess
import sys
from pathlib import Path

import devices
from parts import NAME, SYSTEM, part

THREE_STEPS = "In Live: Settings > Plug-Ins, switch on the VST3 system folders, then click Rescan."
NEXT = {"linux": "Let your music program look for new plugins."}.get(SYSTEM, THREE_STEPS)
AGAIN = f"Install {NAME} again."

# Tried in a second Python, because a library that cannot be loaded may take the program down with it.
LOAD = "import ctypes, sys\ntry:\n ctypes.CDLL(sys.argv[1])\nexcept OSError as e:\n print(getattr(e, 'winerror', None) or 0, e); sys.exit(3)"


class Doctor:
    def __init__(self, computer, source=None):
        """`source` is the folder with the Max devices of this version, one folder per kind."""
        self.pc, self.source, self.found = computer, source, []
        self.here = computer.system == SYSTEM and not computer.root

    def say(self, level, ident, what, fix=""):
        self.found.append({"level": level, "part": ident, "what": what, "fix": fix})

    def examine(self):
        for p in self.pc.parts("plugin"):
            self.plugin(p)
        self.same_build()
        for p in self.pc.parts("program"):
            self.program(p)
        if self.pc.parts("devices"):
            self.max_devices()
            self.live()
        self.own_folder()
        return self.found

    # ------------------------------------------------------------------------ plugins

    def plugin(self, p):
        ident, title = p["id"], p["title"]
        places = {s: self.pc.copies(p, s) for s in ("me", "everyone")}
        every = places["me"] + places["everyone"]
        if ident == "vst3":
            self.wrong_vst3_folders(p, places)
        if not every:
            where = self.pc.folder(p, self.pc.scope(p, "installer"))
            if ident == "vst3":
                self.say("problem", ident, f"The VST3 plugins are not installed. They belong in {where}.", AGAIN)
            else:
                self.say("note", ident, f"{title}: not installed. {p['note']}.")
            return
        broken = [f for f in every if not self.library(f)]
        for f in broken:
            self.say("problem", ident, f"{f} is incomplete: the plugin library for this computer is missing in it.", AGAIN)
        if places["me"] and places["everyone"] and places["everyone"][0] not in broken:  # An incomplete copy is no reason to delete the other.
            self.two_copies(p, places)
        elif not broken:
            many = f"{len(every)} files" if len(every) > 1 else every[0].name
            self.say("ok", ident, f"{title}: {many} in {every[0].parent}.")
        if self.here:
            for f in every[:3]:
                if f not in broken:
                    self.loads(ident, f)
                    self.held_back(ident, f)

    def wrong_vst3_folders(self, p, places):
        if self.pc.system != "windows":
            return
        if places["me"] and not places["everyone"]:
            self.say("problem", "vst3", f"The VST3 plugins are in {self.pc.folder(p, 'me')}. Live does not look there.",
                     f"Move CommonTone.vst3 to {self.pc.folder(p, 'everyone')}.")
        old = Path(str(self.pc.named["CommonProgramFiles"]).replace("Program Files", "Program Files (x86)")) / "VST3/CommonTone.vst3"
        if "(x86)" in str(old) and old.exists():
            self.say("problem", "vst3", f"There is a copy in the folder for old 32-bit plugins: {old}.", "Delete that copy.")

    def two_copies(self, p, places):
        """Programs take the person's own copy first and never look at the other."""
        mine, all_ = places["me"][0], places["everyone"][0]
        if self.pc.system == "windows" and p["id"] == "vst3":
            used, hidden, why = all_, mine, "Live uses the first and other programs may use the second"
        else:
            used, hidden, why = mine, all_, "Music programs use the first and ignore the second"
        # Where the installer uses the person's own folder, the other copy is the one too many.
        other = f"Remove {all_} in the way it was installed, for example with your system's program for software." if self.pc.scope(p, "installer") == "me" else None
        if checksum(self.library(mine)) == checksum(self.library(all_)):
            self.say("note", p["id"], f"{p['title']} are there twice, both the same: {used} and {hidden}.", other or f"Delete {mine}, so that the next update is not hidden by it.")
        else:
            self.say("problem", p["id"], f"There are two different versions: {used} and {hidden}. {why}.", other or f"Delete {mine}, then install the version you want again.")

    def library(self, f):
        """The file with the program code inside a plugin."""
        if f.is_file():
            return f
        inside = {"windows": "x86_64-win/*.vst3", "linux": f"{platform.machine().lower()}-linux/*.so", "macos": "MacOS/*"}[self.pc.system]
        return next((x for x in sorted((f / "Contents").glob(inside)) if x.is_file()), None)

    def same_build(self):
        first = {}
        for ident in ("vst3", "clap"):
            p = part(ident)
            copies = [f for s in ("me", "everyone") for f in self.pc.copies(p, s)]
            first[ident] = self.library(copies[0]) if copies else None
        if self.pc.system != "macos" and all(first.values()) and checksum(first["vst3"]) != checksum(first["clap"]):
            self.say("note", "clap", "The CLAP and the VST3 plugins are from different versions.", AGAIN)

    def loads(self, ident, f):
        try:
            r = subprocess.run([sys.executable, "-c", LOAD, str(self.library(f))], capture_output=True, text=True, timeout=60)
        except subprocess.TimeoutExpired:
            r = subprocess.CompletedProcess([], 1, "0 no answer after 60 seconds")
        if r.returncode == 0:
            return self.say("ok", ident, f"This computer can load {f.name}.")
        number, _, text = r.stdout.strip().partition(" ")
        what, fix = {
            "4551": ("Windows' Smart App Control blocks it, because this version is not signed yet",
                     "Leave Smart App Control on. Wait for a signed version, or ask on the project page how far it is."),
            "126": ("something it needs is missing on this computer", f"{AGAIN} If that does not help, please report it: a plugin must not need anything else."),
            "193": ("it is for another kind of processor than this Python", "If Live shows the plugins, all is well. Otherwise download the version for your computer."),
            "5": ("Windows refuses access to it", "Look in Windows Security > Protection history. Report a false alarm to the project; do not make an exception."),
        }.get(number, (text or f"loading stopped with code {r.returncode}", f"{AGAIN} If that does not help, please report this message."))
        self.say("problem", ident, f"{f.name} cannot be loaded: {what}.", fix)

    def held_back(self, ident, f):
        if self.pc.system != "macos":
            return
        if subprocess.run(["xattr", "-p", "com.apple.quarantine", str(f)], capture_output=True).returncode == 0:
            self.say("problem", ident, f"macOS still treats {f.name} as a download and may keep it from loading.",
                     "Install with the .pkg file instead of copying by hand. If macOS stops the package: System Settings > Privacy & Security, near the bottom, Open Anyway.")
        r = subprocess.run(["codesign", "--verify", "--deep", str(f)], capture_output=True, text=True)
        if r.returncode:
            self.say("problem", ident, f"{f.name} is damaged: its seal does not match its contents.", AGAIN)

    # ------------------------------------------------------------------------ programs

    def program(self, p):
        copies = [f for s in ("me", "everyone") for f in self.pc.copies(p, s)]
        if not copies:
            return self.say("note", p["id"], f"{p['title']}: not installed. {p['note']}.")
        self.say("ok", p["id"], f"{p['title']}: {copies[0]}.")
        if p["id"] == "agent" and self.here:
            try:
                r = subprocess.run([str(copies[0]), "--version"], capture_output=True, text=True, timeout=30)
                if r.returncode:
                    raise OSError((r.stderr or r.stdout).strip()[:200] or f"code {r.returncode}")
            except (OSError, subprocess.TimeoutExpired) as e:
                self.say("problem", "agent", f"{copies[0].name} does not start: {e}.", AGAIN)

    # ------------------------------------------------------------------------ Max for Live and Live

    def max_devices(self):
        libraries = self.pc.libraries()
        usable = [(f, how) for f, how in libraries if f.is_dir()]
        for f, how in libraries:
            if not f.is_dir():
                self.say("note", "m4l", f"A User Library is not reachable: {f} ({how}).", "If it is on another drive, connect the drive and look again.")
        if not usable:
            return self.say("note", "m4l", "No Ableton User Library was found, so there is no place for the Max for Live devices.",
                            "In Live: Settings > Library shows where it is. Give that folder to the installer.")
        if len(usable) > 1:
            self.say("note", "m4l", "There are several User Libraries: " + "; ".join(f"{f} ({how})" for f, how in usable) + ".",
                     "Live's Settings > Library shows which one it uses.")
        with_ours = [f for f, _ in usable if devices.read(f)[0]]
        if not with_ours:
            return self.say("note", "m4l", f"The Max for Live devices are not in your User Library, {usable[0][0]}.",
                            "Install them if you have Live Suite or Max for Live.")
        for f in with_ours:
            self.one_library(f)

    def one_library(self, library):
        if not self.source:
            listed, _ = devices.read(library)
            missing = [place for place in listed if not (library / place).exists()]
            state = {"missing": missing, "older": [], "changed": [], "same": listed}
        else:
            state = devices.compare(library, devices.built(self.source))
        if state["missing"] or state["older"]:
            count = " and ".join(f"{len(state[k])} {word}" for k, word in (("missing", "missing"), ("older", "from an older version")) if state[k])
            self.say("problem", "m4l", f"Max for Live devices in {library}: {count}.", "Install the Max for Live devices again.")
        else:
            self.say("ok", "m4l", f"{len(state['same']) + len(state['changed'])} Max for Live devices in {library}.")
        if state["changed"]:
            self.say("note", "m4l", f"You changed these devices, and updates will keep your versions: {', '.join(sorted(state['changed']))}.")

    def live(self):
        settings = self.pc.live_settings()
        if not settings:
            return self.say("note", "live", "Ableton Live has not been started on this computer yet, or it is not installed.")
        newest = settings[0]
        self.say("ok", "live", f"{newest.name} has been used on this computer.")
        plugins = [f for s in ("me", "everyone") for f in self.pc.copies(part("vst3"), s)]
        log = next((f for f in (newest / "Preferences/PluginScanner.txt", newest / "PluginScanner.txt") if f.is_file()), None)
        if not plugins:
            return
        if not log:
            return self.say("note", "live", f"{newest.name} has not looked for plugins yet.", THREE_STEPS)
        if log.stat().st_mtime < self.library_time(plugins[0]):
            return self.say("note", "live", f"{newest.name} last looked for plugins before this version was installed.", THREE_STEPS)
        if "commontone" in log.read_text(encoding="utf-8", errors="replace").lower():
            self.say("ok", "live", f"{newest.name} found {NAME} when it last looked for plugins, as far as its log shows.")
        else:
            self.say("problem", "live", f"{newest.name} looked for plugins but its log does not mention {NAME}.", THREE_STEPS)

    def library_time(self, f):
        lib = self.library(f)
        return max(lib.stat().st_mtime, lib.stat().st_ctime) if lib else 0

    def own_folder(self):
        from parts import PARTS

        f = self.pc.path(PARTS["kept"][self.pc.system])
        if f.is_dir() and not os.access(f, os.W_OK):
            self.say("problem", "settings", f"{NAME} cannot write to its own folder, {f}. Presets and settings would be lost.",
                     "Make yourself the owner of that folder.")


def checksum(f):
    return hashlib.sha256(f.read_bytes()).hexdigest() if f else None
