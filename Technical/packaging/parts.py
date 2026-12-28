"""Reads parts.json: what Common Tone consists of, where it goes, and where the person's Ableton
User Library is. Shared by build.py, install.py, the doctor and the tests.

`Computer` can stand for another computer than this one: tests hand it a system, a set of folders
and a root, so that a pretended Windows or Mac can be checked anywhere.
"""
import json
import os
import platform
import plistlib
import re
import xml.etree.ElementTree as xml
from pathlib import Path

HERE = Path(__file__).resolve().parent
PARTS = json.loads((HERE / "parts.json").read_text(encoding="utf-8"))
NAME = PARTS["name"]
SYSTEM = {"Windows": "windows", "Darwin": "macos"}.get(platform.system(), "linux")
SCOPES = ("everyone", "me")


def part(ident):
    return next(p for p in PARTS["parts"] if p["id"] == ident)


def version():
    """The version in the workspace's Cargo.toml."""
    text = (HERE.parents[1] / "Cargo.toml").read_text(encoding="utf-8")
    return re.search(r'^\[workspace\.package\][^\[]*?^version *= *"([^"]+)"', text, re.M | re.S).group(1)


class Computer:
    def __init__(self, system=SYSTEM, folders=None, root=None):
        self.system = system
        self.root = Path(root) if root else None
        self.named = folders or own_folders(system)

    # ------------------------------------------------------------------------ folders of parts

    def path(self, text):
        """Fills in {Home} and the like. With a root, fixed folders such as /Library are moved below it."""
        full = re.sub(r"\{(\w+)\}", lambda m: str(self.named[m.group(1)]), text)
        return self.root / full.lstrip("/") if self.root and text.startswith("/") else Path(full)

    def parts(self, kind=None):
        """The parts that exist on this system."""
        return [p for p in PARTS["parts"] if self.system in p["files"] and kind in (None, p["kind"])]

    def scope(self, p, by):
        """Whom this part is installed for: 'everyone' or 'me'. `by` is 'installer' or 'script'."""
        return p.get("always", {}).get(self.system) or PARTS["used"][by][self.system]

    def folder(self, p, scope):
        """Where a part goes, or None if there is no such place on this system."""
        text = p["folders"][self.system].get(scope)
        return self.path(text) if text else None

    def copies(self, p, scope):
        """What is there of a part, in one of its two folders."""
        folder = self.folder(p, scope)
        return self.copies_in(p, folder) if folder and folder.is_dir() else []

    def copies_in(self, p, folder):
        # In the order of parts.json: the first file of a program is the one that can be started.
        return [f for pattern in p["files"][self.system] for f in sorted(folder.glob(pattern)) if ours(f)]

    # ------------------------------------------------------------------------ Ableton Live

    def live_settings(self):
        """Live's settings folders, newest version first."""
        text = PARTS["live"]["settings"].get(self.system)
        top = self.path(text) if text else None
        found = [f for f in top.iterdir() if f.is_dir() and live_version(f.name)] if top and top.is_dir() else []
        return sorted(found, key=lambda f: live_version(f.name), reverse=True)

    def libraries(self):
        """Every place that could be the User Library, best first, as (folder, how it was found).

        Live writes the place into Library.cfg. A folder may be missing, for instance when it is on
        a drive that is not connected: the caller has to look, and must not make a new one.
        """
        found = {}
        for settings in self.live_settings():
            for cfg in (settings / "Preferences/Library.cfg", settings / "Library.cfg"):
                library = library_in(cfg)
                if library:
                    found.setdefault(str(library), (library, f"{settings.name} uses it"))
        usual = PARTS["live"]["library"].get(self.system)
        if usual and self.path(usual).is_dir():
            found.setdefault(str(self.path(usual)), (self.path(usual), "the usual place"))
        return list(found.values())


def ours(path):
    """A macOS bundle with a name like ours can still be someone else's. Its identifier tells."""
    try:
        ident = plistlib.loads((path / "Contents/Info.plist").read_bytes()).get("CFBundleIdentifier", "")
    except (OSError, plistlib.InvalidFileException, xml.ParseError, ValueError):
        return True
    return ident.startswith(tuple(PARTS["identifiers"]))


def own_folders(system):
    home = Path.home()
    if system != "windows":
        return {"Home": home}
    env = os.environ
    return {
        "Home": home,
        "Documents": windows_documents() or home / "Documents",
        "AppData": env.get("APPDATA") or home / "AppData/Roaming",
        "LocalAppData": env.get("LOCALAPPDATA") or home / "AppData/Local",
        # A 32-bit Python is shown the folders for 32-bit programs. The W6432 names are the real ones.
        "ProgramFiles": env.get("ProgramW6432") or env.get("ProgramFiles") or "C:/Program Files",
        "CommonProgramFiles": env.get("CommonProgramW6432") or env.get("CommonProgramFiles") or "C:/Program Files/Common Files",
    }


def windows_documents():
    """Asks Windows, because OneDrive and people can move the Documents folder."""
    try:
        import winreg

        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders") as key:
            return Path(os.path.expandvars(winreg.QueryValueEx(key, "Personal")[0]))
    except (ImportError, OSError):
        return None


def live_version(name):
    """'Live 12.4.16' as numbers, so that it sorts after 12.4.9. A beta comes before its release."""
    m = re.fullmatch(r"Live (\d+(?:\.\d+)*)(?: ?b(\d+))?.*", name)
    if not m:
        return None
    numbers = [int(n) for n in m.group(1).split(".")]
    return numbers + [0] * (4 - len(numbers)) + [int(m.group(2)) if m.group(2) else 1 << 30]


def library_in(cfg):
    """The User Library named in one Library.cfg: ProjectPath joined with ProjectName."""
    try:
        project = xml.fromstring(cfg.read_bytes()).find(".//UserLibrary/LibraryProject")
        place, name = (project.find(tag).get("Value") for tag in ("ProjectPath", "ProjectName"))
    except (OSError, xml.ParseError, AttributeError):
        return None
    return Path(place) / name if place and name else None
