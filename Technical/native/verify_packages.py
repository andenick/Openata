"""Install the two finished packages side by side in temporary plug-in folders."""
from pathlib import Path
import subprocess
import sys
import tempfile


def verify(suite, stack):
    with tempfile.TemporaryDirectory(prefix="Openata test ") as directory:
        root = Path(directory)
        vst, clap = root / "VST3", root / "CLAP"

        def run(product, action):
            subprocess.run(
                [sys.executable, product / "install.py", action, "--vst3-dir", vst, "--clap-dir", clap],
                check=True,
            )

        run(suite, "install")
        run(stack, "install")
        for name in ("Openata", "Openata FX Stack"):
            if not (vst / (name + ".vst3")).is_dir() or not (clap / (name + ".clap")).exists():
                raise ValueError(f"Missing installed plug-in for {name}")
        run(suite, "verify")
        run(stack, "verify")
        run(stack, "remove")
        run(suite, "verify")
        run(suite, "remove")
        if any(vst.iterdir()) or any(clap.iterdir()):
            raise ValueError("Files left in temporary plug-in folders")


if __name__ == "__main__":
    verify(*map(Path, sys.argv[1:]))
