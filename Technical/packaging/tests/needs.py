#!/usr/bin/env python3
"""Looks into finished plugins and programs: do they need anything that a computer may not have?

usage: needs.py FOLDER

Windows  Microsoft's C++ runtime must be inside, because not every PC has it.
Linux    no newer C library than that of Ubuntu 22.04.
macOS    only libraries that come with macOS, and no newer macOS than 11.
"""
import re
import struct
import subprocess
import sys
from pathlib import Path

NEWEST_GLIBC = (2, 35)
OLDEST_MACOS = (11, 0)


def windows(data):
    """The names in a PE file's import tables, the ordinary and the delayed one."""
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    sections, extra = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    top = pe + 24
    tables = top + (112 if struct.unpack_from("<H", data, top)[0] == 0x20B else 96)
    rows = [struct.unpack_from("<4I", data, top + extra + 40 * n + 8) for n in range(sections)]

    def at(address):
        return next(address - virtual + raw for size, virtual, raw_size, raw in rows if virtual <= address < virtual + max(size, raw_size))

    names = set()
    for table, width, field in ((1, 20, 12), (13, 32, 4)):
        start = struct.unpack_from("<I", data, tables + 8 * table)[0]
        while start:
            name = struct.unpack_from("<I", data, at(start) + field)[0]
            if not name:
                break
            names.add(data[at(name):data.index(b"\0", at(name))].decode("ascii").lower())
            start += width
    return [f"needs {n}, which not every PC has" for n in sorted(names) if re.match(r"vcruntime|msvcp|vcomp|concrt|lib(gcc|stdc|winpthread)", n)]


def output(*cmd):
    return subprocess.run([str(c) for c in cmd], check=True, capture_output=True, text=True).stdout


def linux(file):
    versions = {tuple(map(int, v.split("."))) for v in re.findall(r"GLIBC_([\d.]+)", output("objdump", "-T", file))}
    newest = max(versions, default=(0,))
    return [f"needs glibc {'.'.join(map(str, newest))}"] if newest > NEWEST_GLIBC else []


def macos(file):
    libraries = [l.split()[0] for l in output("otool", "-L", file).splitlines() if l.startswith("\t")]
    # A library names itself first, with the folder it was built in.
    bad = [f"needs {l}" for l in libraries if not l.startswith(("/usr/lib/", "/System/")) and "common_tone" not in l]
    versions = {tuple(map(int, v.split("."))) for v in re.findall(r"minos ([\d.]+)", output("vtool", "-show-build", file))}
    return bad + [f"needs macOS {'.'.join(map(str, v))}" for v in versions if v > OLDEST_MACOS]


def look(file):
    start = file.read_bytes()[:4]
    if start[:2] == b"MZ":
        return windows(file.read_bytes())
    if start == b"\x7fELF":
        return linux(file)
    if start in (b"\xca\xfe\xba\xbe", b"\xcf\xfa\xed\xfe"):
        return macos(file)
    return None


def main():
    bad = seen = 0
    for f in sorted(Path(sys.argv[1]).rglob("*")):
        found = look(f) if f.is_file() else None
        if found is not None:
            seen += 1
            bad += bool(found)
            print(f"{'BAD' if found else 'ok '}  {f}  {'; '.join(found)}")
    sys.exit("Nothing to look at." if not seen else 1 if bad else 0)


if __name__ == "__main__":
    main()
