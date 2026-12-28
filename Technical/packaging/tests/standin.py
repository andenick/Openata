"""Small stand-ins for what bundle.py builds, so that installers can be tested without a long build.

usage: standin.py SYSTEM FOLDER [text]     the text goes into every file, to tell two versions apart
"""
import plistlib
import sys
from pathlib import Path


def make(system, folder, text="1"):
    folder.mkdir(parents=True, exist_ok=True)
    code = f"stand-in library {text}\n".encode() * 50

    def write(path, data):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        path.chmod(0o755)

    def mac(name, ident, program):
        write(folder / name / "Contents/MacOS" / program, code + name.encode())
        (folder / name / "Contents/Info.plist").write_bytes(plistlib.dumps(
            {"CFBundleIdentifier": ident, "CFBundleExecutable": program, "CFBundlePackageType": "BNDL", "CFBundleShortVersionString": "0.1.0", "CFBundleVersion": "0.1.0"}))

    if system == "macos":
        mac("CommonTone.vst3", "org.common-tone.suite.vst3", "CommonTone")
        mac("CommonTone.clap", "org.common-tone.suite.clap", "CommonTone")
        mac("CommonTone_Keel.component", "org.common-tone.keel.component", "CommonTone_Keel")
        mac("CommonTone_Thud.component", "org.common-tone.thud.component", "CommonTone_Thud")
        mac("Common Tone Camera.app", "org.commontone.camera", "common-tone-camera")
        mac("Common Tone Loader.app", "org.common-tone.loader", "common-tone-loader")
        write(folder / "common-tone", code)
    else:
        inner = "x86_64-win/CommonTone.vst3" if system == "windows" else "x86_64-linux/CommonTone.so"
        write(folder / "CommonTone.vst3/Contents" / inner, code)
        write(folder / "CommonTone.clap", code)
        for name in ("common-tone", "common-tone-camera", "common-tone-loader"):
            write(folder / (name + (".exe" if system == "windows" else "")), f"#!/bin/sh\necho '{name} {text}'\n".encode())
    return folder


if __name__ == "__main__":
    make(sys.argv[1], Path(sys.argv[2]), *sys.argv[3:4])
