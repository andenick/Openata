#!/usr/bin/env python3
"""Install Openata for this user. Close the DAW first, then rescan its plug-ins.

Run python install.py install, verify or remove from the unpacked distribution.
Repeat any custom folder options on each command. Keep the hidden receipt files
beside the plug-ins. Edited or unrecognised installations are left alone.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import sys
import tempfile

PACKAGE = Path(__file__).resolve().parent
# Set by the packager, never inferred from a path supplied by the manifest.
PRODUCT = "Openata"


def defaults():
    home = Path.home()
    if sys.platform.startswith("linux"):
        return home / ".vst3", home / ".clap"
    if sys.platform == "darwin":
        parent = home / "Library/Audio/Plug-Ins"
    elif sys.platform == "win32":
        parent = Path(os.environ.get("LOCALAPPDATA", home / "AppData/Local")) / "Programs/Common"
    else:
        raise ValueError("Supported systems are Linux, macOS and Windows.")
    return parent / "VST3", parent / "CLAP"


def ordinary(path):
    info = path.lstat()
    if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT:
        raise ValueError(f"Refusing a link or junction at {path}")
    if not (stat.S_ISDIR(info.st_mode) or stat.S_ISREG(info.st_mode)):
        raise ValueError(f"Unexpected file type at {path}")
    return stat.S_ISDIR(info.st_mode)


def inventory(path):
    """Match the nested SHA-256 inventory in Openata-files.json."""
    if ordinary(path):
        return {child.name: inventory(child) for child in path.iterdir()}
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def receipt(target, tree):
    # Compare the complete record. Never use paths from a receipt for file operations.
    return json.dumps({"openata": 1, "target": str(target), "files": tree}, sort_keys=True) + "\n"


def installed(target, record):
    if not os.path.lexists(target) and not os.path.lexists(record):
        return None
    if os.path.lexists(target) and os.path.lexists(record) and not ordinary(record):
        tree = inventory(target)
        if record.read_text(encoding="utf-8") == receipt(target, tree):
            return tree
    raise ValueError(f"Keeping {target} and its receipt. Files are edited, missing or unrecognised.")


def move(src, dst):
    if os.path.lexists(dst):
        raise ValueError(f"Another file appeared at {dst}. Keeping it.")
    src.rename(dst)


def run(action, vst3, clap):
    targets = []
    for folder, ext in ((vst3, "vst3"), (clap, "clap")):
        folder = folder.expanduser()
        if os.path.lexists(folder) and not ordinary(folder):
            raise ValueError(f"Expected a directory at {folder}")
        targets.append(folder.resolve() / (PRODUCT + "." + ext))
    for target in targets:
        source = PACKAGE / target.name
        if (source == target or source in target.parents or target in PACKAGE.parents or
                any(target in other.parents or source in other.parents for other in targets)):
            raise ValueError("Choose separate plug-in folders outside the source bundles.")

    manifest = PACKAGE / "Openata-files.json"
    expected = None
    if action != "remove" and os.path.lexists(manifest):
        if ordinary(manifest):
            raise ValueError(f"Expected a file at {manifest}")
        data = json.loads(manifest.read_text(encoding="utf-8"))
        if not isinstance(data, dict) or data.get("openata") != 1 or not isinstance(data.get("files"), dict):
            raise ValueError(f"Invalid package inventory at {manifest}")
        expected = data["files"]

    # Check both formats before touching either one.
    changes = []
    for target in targets:
        record = target.with_name("." + target.name + ".receipt.json")
        old = installed(target, record)
        new = None
        if action != "remove":
            new = inventory(PACKAGE / target.name)
            if not new or (expected is not None and expected.get(target.name) != new):
                raise ValueError(f"Damaged package. Check {target.name} before installing.")
        if old != new:
            if action == "verify":
                raise ValueError(f"Missing or different version at {target}")
            changes.append((target, record, old, new))

    # Stage each replacement on its own filesystem. Journal successful renames so
    # failure on the second format restores the first, including both receipts.
    scratch, journal = [], []

    def rename(src, dst):
        move(src, dst)
        journal.append((dst, src))

    try:
        for target, record, old, new in changes:
            target.parent.mkdir(parents=True, exist_ok=True)
            temp = Path(tempfile.mkdtemp(prefix=".openata-", dir=target.parent))
            scratch.append(temp)
            if new is not None:
                copy = shutil.copytree if isinstance(new, dict) else shutil.copy2
                copy(PACKAGE / target.name, temp / "new")
                if inventory(temp / "new") != new:
                    raise ValueError(f"Copy failed verification for {target}")
                (temp / "receipt").write_text(receipt(target, new), encoding="utf-8")
            if installed(target, record) != old:
                raise ValueError(f"Installation changed at {target}")
            if old is not None:
                rename(target, temp / "old")
                rename(record, temp / "old-receipt")
            if new is not None:
                rename(temp / "new", target)
                rename(temp / "receipt", record)
        for target, record, _, new in changes:
            if installed(target, record) != new:
                raise ValueError(f"Final verification failed at {target}")
    except BaseException:
        try:
            for src, dst in reversed(journal):
                move(src, dst)
        except BaseException as err:
            # Never discard the only remaining copies if rollback itself fails.
            recovery = ", ".join(map(str, scratch))
            scratch.clear()
            raise ValueError(f"Rollback blocked. Recovery files kept in {recovery}") from err
        raise
    finally:
        for temp in scratch:
            shutil.rmtree(temp)
    for target in targets:
        print(f"{action} OK  {target}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("action", choices=("install", "verify", "remove"))
    vst3, clap = defaults()
    parser.add_argument("--vst3-dir", type=Path, default=vst3, help=f"VST3 folder (default {vst3})")
    parser.add_argument("--clap-dir", type=Path, default=clap, help=f"CLAP folder (default {clap})")
    args = parser.parse_args()
    try:
        run(args.action, args.vst3_dir, args.clap_dir)
    except (OSError, ValueError) as err:
        parser.exit(1, f"Openata: {err}\n")


if __name__ == "__main__":
    main()
