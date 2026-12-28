"""usage: compare.py FOLDER_A FOLDER_B    level of each take in both, and how much is left of the difference"""
import sys, numpy as np
from pathlib import Path
a, b = map(Path, sys.argv[1:3]); rows = []
for f in sorted(a.glob("*.f32")):
    x, y = np.fromfile(f, np.float32).astype(float), np.fromfile(b / f.name, np.float32).astype(float)
    db = lambda v: 10 * np.log10(max(1e-20, float(np.mean(v ** 2))))
    rows.append((f.stem, db(x), db(y), db(x - y) - db(x), float(np.abs(x).max()), float(np.abs(y).max())))
rows.sort(key=lambda r: -r[3])
print("furthest apart (difference relative to the sound):")
for r in rows[:int(sys.argv[3]) if len(sys.argv) > 3 else 14]: print(f"  {r[0]:12} {r[1]:7.2f} {r[2]:7.2f} dB  level differs {r[2]-r[1]:+.3f} dB  what is left {r[3]:7.1f} dB")
d = [abs(r[2] - r[1]) for r in rows]
print(f"{len(rows)} plugins; largest difference in level {max(d):.3f} dB; {sum(r[3] < -60 for r in rows)} are the same to -60 dB, {sum(r[3] < -100 for r in rows)} to -100 dB, {sum(r[3] <= -190 for r in rows)} sample for sample")
