"""bundle.py with a stand-in for cargo and for Apple's programs: does it put together what the
installers expect? The real build runs in CI."""
import json
import os
import plistlib
import subprocess
import sys
import unittest
from pathlib import Path

from common import PACKAGING, Case, put

import build
from parts import PARTS

CARGO = """#!/usr/bin/env python3
import json, os, sys
from pathlib import Path
a = sys.argv[1:]
open(os.environ["CT_LOG"], "a").write(json.dumps(a) + "\\n")
if a[0] == "metadata":
    print(json.dumps({"packages": [{"name": "ct-suite", "version": "9.8.7"}]}))
elif a[0] == "run":
    print(json.dumps([dict(slug="keel", name="Keel", id="org.common-tone.keel", tagline="x", au_type="aufx", au_subtype="Keel", au_vendor="CTon")]))
else:
    target = a[a.index("--target") + 1] if "--target" in a else ""
    out = Path(os.environ["CARGO_TARGET_DIR"]) / target / "release"
    out.mkdir(parents=True, exist_ok=True)
    for name in ("libcommon_tone.so", "libcommon_tone.dylib", "common-tone", "common-tone-camera", "common-tone-loader"):
        (out / name).write_text(f"{name} {target}")
"""
TOOL = """#!/usr/bin/env python3
import json, os, sys
open(os.environ["CT_LOG"], "a").write(json.dumps([os.path.basename(sys.argv[0]), *sys.argv[1:]]) + "\\n")
if "-output" in sys.argv:
    open(sys.argv[sys.argv.index("-output") + 1], "w").write("both")
"""
RUN = "import platform, runpy, sys; platform.system = lambda: {!r}; sys.argv = sys.argv[1:]; runpy.run_path(sys.argv[0], run_name='__main__')"


@unittest.skipIf(os.name == "nt", "the stand-ins are scripts")
class Bundle(Case):
    def setUp(self):
        self.t = self.temp()
        self.out = self.t / "plugins"
        for name, text in {"cargo": CARGO, "lipo": TOOL, "codesign": TOOL}.items():
            put(self.t / "bin" / name, text).chmod(0o755)

    def bundle(self, system, *args, **env):
        for more in ([], ["--programs"]):
            r = subprocess.run([sys.executable, "-c", RUN.format(system), PACKAGING.parent / "scripts/bundle.py", "--out", self.out, *more, *args], capture_output=True, text=True,
                               env={**os.environ, "PATH": f"{self.t / 'bin'}:{os.environ['PATH']}", "CT_LOG": str(self.t / "log"), "CARGO_TARGET_DIR": str(self.t / "target"), "CLAP_WRAPPER_CPP_DIR": str(self.t), **env})
            self.assertEqual(r.returncode, 0, r.stderr)
        return [json.loads(line) for line in (self.t / "log").read_text().splitlines()]

    def test_linux(self):
        self.bundle("Linux")
        self.assertEqual({p["id"] for p, _ in build.collect("linux", self.out, False)}, {p["id"] for p in PARTS["parts"] if "linux" in p["files"]})

    def test_macos(self):
        two = ["--target", "aarch64-apple-darwin", "--target", "x86_64-apple-darwin"]
        log = self.bundle("Darwin", *two)
        ready = build.collect("macos", self.out, True)
        self.assertEqual({p["id"] for p, _ in ready}, {p["id"] for p in PARTS["parts"] if "macos" in p["files"]} - {"au"})
        for name in ("Camera", "Loader"):
            app = self.out / f"Common Tone {name}.app/Contents"
            info = plistlib.loads((app / "Info.plist").read_bytes())
            self.assertEqual((app / "MacOS" / info["CFBundleExecutable"]).read_text(), "both")
            self.assertEqual((info["CFBundlePackageType"], info["CFBundleShortVersionString"], info["CFBundleName"]), ("APPL", "9.8.7", f"Common Tone {name}"))
            self.assertTrue(info["CFBundleIdentifier"].startswith(tuple(PARTS["identifiers"])), "the uninstaller would not know it as ours")
        self.assertIn("NSCameraUsageDescription", plistlib.loads((self.out / "Common Tone Camera.app/Contents/Info.plist").read_bytes()))
        # Without a certificate: a plain seal.
        seals = [c for c in log if c[0] == "codesign"]
        self.assertEqual(len(seals), 5)
        self.assertTrue(all(c[1:4] == ["--force", "--sign", "-"] and "runtime" not in c for c in seals))

    def test_macos_signed(self):
        seals = [c for c in self.bundle("Darwin", CODESIGN_IDENTITY="ABC") if c[0] == "codesign"]
        self.assertTrue(all(c[1:7] == ["--force", "--sign", "ABC", "--options", "runtime", "--timestamp"] for c in seals), seals)
        camera = next(c for c in seals if c[-1].endswith("Camera.app"))
        needs = plistlib.loads(Path(camera[camera.index("--entitlements") + 1]).read_bytes())
        self.assertTrue(needs["com.apple.security.device.camera"])


if __name__ == "__main__":
    unittest.main()
