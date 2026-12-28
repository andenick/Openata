#!/usr/bin/env python3
"""Install what bundle.py built, check an installation, or remove it.

usage: install.py [install] [--dry-run] [--parts vst3,clap,...] [--live-library DIR] [--programs DIR]
       install.py doctor [--json]      look at everything and say what is wrong and how to fix it
       install.py remove [--dry-run] [--parts vst3,clap,...]   take away what install.py put there

This is for people who build Common Tone themselves. Everybody else uses the setup program, the
package or the archive from the release page; `doctor` works for those too.

Plugins go to your own plugin folders, so no administrator rights are needed. Windows is the
exception: Live looks in one folder only, and that belongs to the administrator. What goes where
is written in Technical/packaging/parts.json. Only Common Tone's own files are replaced or removed.
What was put where is written down, with checksums, in Common Tone's settings folder. Removing goes
by that list, so it leaves alone what a setup program or somebody else put there.
"""
import argparse
import hashlib
import json
import os
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "Technical/packaging"))
import devices  # noqa: E402
import parts  # noqa: E402
from doctor import NEXT, Doctor  # noqa: E402
from parts import NAME, PARTS, SYSTEM, Computer  # noqa: E402

DEVICES = ROOT / "Outputs/max_for_live"
RECORD = "put there by install.py.json"


def checksum(path):
    """Of a file, or of a folder with everything in it."""
    if path.is_file():
        return devices.checksum(path)
    lines = [f"{f.relative_to(path).as_posix()} {f.readlink() if f.is_symlink() else devices.checksum(f)}" for f in path.rglob("*") if f.is_symlink() or f.is_file()]
    return hashlib.sha256("\n".join(sorted(lines)).encode()).hexdigest()


class Record:
    """What this script put where, as {place: checksum}. A file counts as ours if it has one of our
    names and one of these checksums, so nobody can point the list at anything else."""

    def __init__(self, computer):
        self.file = computer.path(PARTS["kept"][computer.system]) / RECORD
        try:
            known = json.loads(self.file.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            known = {}
        self.known = {k: v for k, v in known.items() if isinstance(v, str)} if isinstance(known, dict) else {}

    def has(self, path):
        return bool(self.known) and checksum(path) in self.known.values()

    def write(self):
        if self.known:
            self.file.parent.mkdir(parents=True, exist_ok=True)
            new = self.file.with_name(self.file.name + ".new")
            new.write_text(json.dumps(self.known, indent=1, ensure_ascii=False), encoding="utf-8")
            os.replace(new, self.file)
        elif self.file.exists():
            self.file.unlink()
            if not any(self.file.parent.iterdir()):
                self.file.parent.rmdir()


def held(path):
    """A file that a running program keeps for itself. Only Windows does that; the others let go of
    the old file and the program goes on with it until it is restarted."""
    if SYSTEM != "windows":
        return None
    for f in [path] if path.is_file() else path.rglob("*") if path.is_dir() else []:
        if f.is_file():
            try:
                with open(f, "r+b"):
                    pass
            except PermissionError:
                return f
    return None


def swap_in(src, dst):
    """Puts a file or folder in its place in one step, so that a program never sees half of it."""
    dst.parent.mkdir(parents=True, exist_ok=True)
    new, old = dst.with_name(f".{dst.name}.new"), dst.with_name(f".{dst.name}.old")
    for left in (new, old):
        delete(left)
    shutil.copytree(src, new, symlinks=True) if src.is_dir() else shutil.copy2(src, new)
    if dst.exists() or dst.is_symlink():
        os.replace(dst, old)
    os.replace(new, dst)
    delete(old)


def delete(path):
    if path.is_dir() and not path.is_symlink():
        shutil.rmtree(path)
    else:
        path.unlink(missing_ok=True)


def keep_theirs(p, dst, new, record):
    """Folders for programs are shared, and names are not protected. What is not ours moves aside."""
    if not dst.exists() and not dst.is_symlink():
        return
    if parts.ours(dst) and (p["kind"] == "plugin" or dst.parent.name == NAME or record.has(dst) or checksum(dst) == new):
        return
    aside = next(f for n in range(1, 1000) if not os.path.lexists(f := dst.with_name(f"{dst.name}.before-common-tone{'' if n == 1 else f'-{n}'}")))
    os.replace(dst, aside)
    print(f"There was another {dst.name} already. It is now called {aside.name}, in the same folder.")


def closed(folder):
    """The folder in the way, if something cannot be put into `folder`, which may not exist yet."""
    while not folder.exists() and folder != folder.parent:
        folder = folder.parent
    try:
        tempfile.TemporaryFile(dir=folder).close()
    except OSError:
        return folder
    return None


def stop(text):
    raise SystemExit(text)


def refused(folder, computer, so_far="Nothing was changed."):
    if computer.system == "windows":
        stop(f"Windows does not allow writing to {folder}. {so_far}\nOpen the Terminal with a right-click and \"Run as administrator\", then try again.")
    stop(f"You may not write to {folder}. {so_far}\nMake yourself the owner of that folder, or leave this part out with --parts, then try again.")


def pick_library(computer, given):
    if given:
        return given if given.is_dir() else stop(f"There is no folder {given}. In Live, Settings > Library shows where your User Library is.")
    found = computer.libraries()
    usable = [(f, how) for f, how in found if f.is_dir()]
    for f, how in found:
        print(f"User Library: {f} ({how}{'' if f.is_dir() else ', but not reachable now'})")
    if len(usable) > 1:
        print(f"Using the first one that can be reached. Another: --live-library \"{usable[1][0]}\"")
    if not usable:
        print("No Ableton User Library found, so the Max for Live devices are left out.\n"
              "If you use Live: Settings > Library shows the folder. Give it as --live-library \"folder\".")
    return usable[0][0] if usable else None


def wanted(computer, names):
    known = [p["id"] for p in computer.parts()] + ["m4l"]
    names = [n.strip() for n in names.split(",") if n.strip()] if names else known
    if set(names) - set(known):
        stop(f"Unknown part {', '.join(sorted(set(names) - set(known)))}. There are: {', '.join(dict.fromkeys(known))}.")
    return names


def plan(computer, o):
    """What to copy where, as (part, source, destination)."""
    names, jobs = wanted(computer, o.parts), []
    for p in computer.parts():
        if p["id"] not in names or p["kind"] == "devices":
            continue
        folder = o.programs if o.programs and p["kind"] == "program" else computer.folder(p, computer.scope(p, "script"))
        for pattern in p["files"][computer.system]:
            for src in sorted([*o.source.glob(pattern), *(DEVICES / "agent").glob(pattern)])[: None if "*" in pattern else 1]:
                jobs.append((p, src, folder / src.name))
    # The agent's helper for Max for Live is always in the repository and useless on its own.
    main = {p["id"] for p, src, _ in jobs if src.parent == o.source}
    return [j for j in jobs if j[0]["id"] in main]


def install(computer, o):
    jobs = plan(computer, o)
    built = devices.built(DEVICES) if "m4l" in wanted(computer, o.parts) and (computer.parts("devices") or o.live_library) else {}
    if not jobs:
        print(f"No plugins in {o.source}. Run Technical/scripts/bundle.py first.")
        if not built or not o.live_library:
            stop("Nothing installed.")
    library = pick_library(computer, o.live_library) if built else None
    busy = next(filter(None, (held(dst) for _, _, dst in jobs)), None)
    if busy and not o.dry_run:
        stop(f"{busy} is in use, or you may not write to it. Nothing was changed.\n"
             "Close Live and every other program that uses Common Tone and try again. If none is open: "
             "open the Terminal with a right-click and \"Run as administrator\".")
    shut = next(filter(None, (closed(f) for f in dict.fromkeys(dst.parent for _, _, dst in jobs))), None) if not o.dry_run else None
    if shut:
        refused(shut, computer)
    record = Record(computer)
    for p, src, dst in jobs:
        print(f"{p['title']}: {src.name} -> {dst.parent}")
        if not o.dry_run:
            new = checksum(src)
            keep_theirs(p, dst, new, record)
            swap_in(src, dst)
            record.known[str(dst)] = new
            record.write()  # Every time, so that the list is right even if the next one fails.
    if library:
        print(f"Max for Live devices: {len(built)} -> {library}")
        if not o.dry_run:
            devices.install(library, built)
    if o.dry_run:
        return print("Nothing was changed, because of --dry-run.")
    for p, _, dst in jobs:
        for scope in ("me", "everyone"):
            for other in computer.copies(p, scope) if p["kind"] == "plugin" else []:
                if other.name == dst.name and other != dst:
                    print(f"Attention: there is another copy, {other}. Delete the one you do not want, or they hide each other.")
    print(f"Done. {NEXT}")
    agent = next((dst for p, _, dst in jobs if p["id"] == "agent"), None)
    if agent:
        print(f"To connect an agent, give it this command: {agent.absolute()} mcp\nSee Technical/docs/AGENTS_GUIDE.md.")


def remove(computer, o):
    """Removes what install.py put there. The installers bring their own way to remove."""
    names, record, gone, others = wanted(computer, o.parts), Record(computer), [], []
    for p in computer.parts():
        if p["id"] not in names or p["kind"] == "devices":
            continue
        folders = {o.programs if o.programs and p["kind"] == "program" else computer.folder(p, computer.scope(p, "script")), *(Path(f).parent for f in record.known)}
        for f in sorted(f for d in folders for f in computer.copies_in(p, d)):
            (gone if record.has(f) else others).append(f)
    busy = next(filter(None, map(held, gone)), None)
    if busy and not o.dry_run:
        stop(f"{busy} is in use, or you may not delete it. Nothing was changed. Close Live and other programs that use Common Tone and try again.")
    for f in gone:
        print(f"Removing {f}")
        if not o.dry_run:
            delete(f)
            record.known.pop(str(f), None)
            record.write()
    if not o.dry_run and not o.parts:  # What is no longer there at all.
        record.known = {k: v for k, v in record.known.items() if Path(k).exists()}
        record.write()
    for f in others:
        print(f"Stays, because install.py did not put it there: {f}")
    libraries = [o.live_library] if o.live_library else [f for f, _ in computer.libraries() if f.is_dir()]
    for library in libraries if "m4l" in names else []:
        listed, _ = devices.read(library)
        if listed:
            print(f"Removing {len(listed)} Max for Live devices from {library}")
            if not o.dry_run:
                devices.remove(library)
            gone.append(library)
    print("Nothing was removed." if not gone else "Nothing was changed, because of --dry-run." if o.dry_run else
          "Done. Your own presets and settings stay. Live Sets that use Common Tone will show gaps until you install it again.")


def doctor(computer, o):
    found = Doctor(computer, DEVICES if DEVICES.is_dir() else None).examine()
    problems = [f for f in found if f["level"] == "problem"]
    if o.json:
        print(json.dumps(found, indent=1, ensure_ascii=False))
    else:
        for f in found:
            print(f"{dict(ok='  ok     ', note='  note   ', problem='PROBLEM  ')[f['level']]}{f['what']}")
            if f["fix"]:
                print(f"         {'Do this: ' if f['level'] == 'problem' else ''}{f['fix']}")
        print(f"\n{'Nothing is wrong.' if not problems else 'One problem.' if len(problems) == 1 else f'{len(problems)} problems.'}")
    sys.exit(1 if problems else 0)


def main():
    for stream in (sys.stdout, sys.stderr):  # Folder names may hold letters the Windows console lacks.
        stream.reconfigure(errors="replace")
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, usage=argparse.SUPPRESS)
    a.add_argument("action", nargs="?", choices=["install", "doctor", "remove"], default="install")
    a.add_argument("--dry-run", action="store_true", help="only say what would happen")
    a.add_argument("--parts", default="", help="some of: vst3, clap, au, m4l, loader, camera, agent")
    a.add_argument("--live-library", type=Path, help="your Ableton User Library, if it is not found by itself")
    a.add_argument("--programs", type=Path, help="another folder for the programs")
    a.add_argument("--from", dest="source", type=Path, default=ROOT / "Outputs/plugins", help="where bundle.py put its results")
    a.add_argument("--json", action="store_true", help="doctor: for other programs")
    o = a.parse_args()
    computer = Computer()
    try:
        {"install": install, "remove": remove, "doctor": doctor}[o.action](computer, o)
    except OSError as e:
        where = Path(e.filename or "")
        so_far = "What was done before that is written down, and doing it again goes on from there."
        if isinstance(e, PermissionError):
            refused(where if where.is_dir() else where.parent, computer, so_far)
        stop(f"{e.strerror or e}: {where}. {so_far}")


if __name__ == "__main__":
    main()
