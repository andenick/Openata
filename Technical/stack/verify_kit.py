"""Read-only file verification for an extracted Openata Live test kit."""
import hashlib
from pathlib import Path

if __name__ == "__main__":
    root = Path(__file__).resolve().parent
    manifest = (root / "SHA256SUMS").read_text(encoding="utf-8").splitlines()
    failures = []
    for row in manifest:
        digest, name = row.split("  ", 1)
        file = (root / name).resolve()
        if not file.is_relative_to(root) or not file.is_file() or hashlib.sha256(file.read_bytes()).hexdigest() != digest:
            failures.append(name)
    if failures or not manifest:
        raise SystemExit("Missing or changed kit files\n" + "\n".join(failures))
    print(f"{len(manifest)} kit files verified. Session.csv is editable.")
