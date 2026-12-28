"""Max for Live devices in the person's Ableton User Library.

The library belongs to the person, so every file we put there is written down, with a checksum, in
"Common Tone files.txt" at the top of the library. Updating and removing go by that list only:

* A device that is as we left it may be replaced or deleted.
* A device that the person changed, or that was there before, is theirs. An update renames it to
  "Ebb (my version).amxd" and puts the new one in its place. Removing leaves it where it is.

The Windows setup (windows/CommonTone.iss) and the macOS package (macos/devices.sh) follow the same
rules and use the same list; tests/ checks all three against the same cases.
"""
import hashlib
import os
import shutil

from parts import PARTS

KINDS = PARTS["devices"]["kinds"]
SUB = PARTS["devices"]["subfolder"]
RECORD = PARTS["devices"]["record"]
HEAD = "# Common Tone put these Max for Live devices here. It needs this list to update and remove them."
MADE = "# made: "


def checksum(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def built(folder):
    """The devices to install, as {place in the library: file}. `folder` holds one folder per kind."""
    return {f"{place}/{SUB}/{f.name}": f for kind, place in KINDS.items() for f in sorted((folder / kind).glob("*.amxd"))}


def ours(place):
    """Whether a line of the list names a file that we could have written. The list is an ordinary
    text file that anyone can edit, so it must not be able to point anywhere else."""
    folder, _, name = place.rpartition("/")
    return folder in {f"{k}/{SUB}" for k in KINDS.values()} and name.endswith(".amxd") and not set(name) & set('\\:*?"<>|')


def read(library):
    """The list: {place: checksum} and the folders that did not exist before us."""
    try:
        lines = (library / RECORD).read_text(encoding="utf-8-sig").splitlines()
    except (OSError, UnicodeDecodeError):
        return {}, []
    files = {l[66:]: l[:64].lower() for l in lines if l[64:66] == "  " and ours(l[66:])}
    above = {"/".join(k.split("/")[:n]) for k in KINDS.values() for n in range(1, k.count("/") + 2)}
    return files, [l[len(MADE):] for l in lines if l.startswith(MADE) and l[len(MADE):] in above]


def write(library, files, made):
    lines = [HEAD, *(MADE + m for m in made), *(f"{s}  {p}" for p, s in sorted(files.items()))]
    fresh = library / (RECORD + ".new")
    fresh.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    os.replace(fresh, library / RECORD)


def spare_name(path):
    for n in range(1, 1000):
        other = path.with_name(f"{path.stem} (my version{'' if n == 1 else f' {n}'}){path.suffix}")
        if not other.exists():
            return other
    raise FileExistsError(path)


def install(library, devices, say=print):
    """Puts the devices into the library. Returns how many are there afterwards."""
    old, made = read(library)
    files = dict(old)
    try:
        for place, src in devices.items():
            dst, new = library / place, checksum(src)
            if dst.exists():
                now = checksum(dst)
                if now != new and now != old.get(place):
                    kept = spare_name(dst)
                    os.replace(dst, kept)
                    say(f"You had changed {dst.name}. Your version is now called {kept.name}, in the same folder.")
            # Which of Live's own folders were missing, so that removing can take them away again.
            parent = place.rsplit("/", 2)[0]
            for n in range(1, parent.count("/") + 2):
                step = "/".join(parent.split("/")[:n])
                if not (library / step).exists():
                    made.append(step)
            dst.parent.mkdir(parents=True, exist_ok=True)
            fresh = dst.with_name(dst.name + ".new")
            try:
                shutil.copyfile(src, fresh)
                os.replace(fresh, dst)
            except OSError:
                fresh.unlink(missing_ok=True)
                raise
            files[place] = new
        # Devices that this version no longer has.
        for place in set(old) - set(devices):
            forget(library, place, old[place], say)
            del files[place]
    finally:
        write(library, files, made)
    return len(devices)


def forget(library, place, was, say):
    """Deletes one device of ours unless the person changed it. Returns whether it is gone."""
    f = library / place
    if not f.exists():
        return True
    if checksum(f) != was:
        say(f"You had changed {f.name}, so it stays: {f}")
        return False
    f.unlink()
    return True


def remove(library, say=print):
    """Takes away what the list names. Returns how many devices were removed."""
    files, made = read(library)
    gone = sum(forget(library, place, was, say) for place, was in files.items())
    for folder in [f"{k}/{SUB}" for k in KINDS.values()] + sorted(made, key=len, reverse=True):
        try:
            (library / folder).rmdir()  # Refuses if there is anything in it.
        except OSError:
            pass
    (library / RECORD).unlink(missing_ok=True)
    return gone


def compare(library, devices):
    """For the doctor: the devices by state: 'same', 'older', 'changed' by the person, 'missing'."""
    old, _ = read(library)
    state = {"same": [], "older": [], "changed": [], "missing": []}
    for place, src in devices.items():
        dst = library / place
        now = checksum(dst) if dst.exists() else None
        key = "missing" if now is None else "same" if now == checksum(src) else "older" if now == old.get(place) else "changed"
        state[key].append(dst.stem)
    return state
