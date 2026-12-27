#!/usr/bin/env python3
"""Build, validate, preview and test the Max for Live devices.

  python3 build.py                build, validate and preview every device
  python3 build.py ebb spokes     only these
  python3 build.py --test         also run every test
  python3 build.py --out DIR      write somewhere else
"""
import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from builder import load, slugs  # noqa: E402
from builder.container import KINDS  # noqa: E402
from builder.device import DEVICES  # noqa: E402
from check import validate  # noqa: E402

FOLDERS = dict(zip(KINDS, ("Audio Effects", "Instruments", "MIDI Effects", "MIDI Transformations", "MIDI Generators")))


def one(slug, out, folder):
    """Build and validate one device. Returns its index entry, problems and warnings."""
    try:
        d = load(slug, folder)
        doc, data = d.build()
        if d.build()[1] != data:
            return None, [f"{slug}: two builds differ"], []
        bad, warn = validate(data, d.type, d.name)
    except Exception as e:                                       # a broken definition must not stop the others
        return None, [f"{slug}: {type(e).__name__}: {e}"], []
    file = Path(FOLDERS[d.type]) / f"{d.name}.amxd"
    if not bad:
        for path, content in ((out / file, data), (out / "patchers" / f"{slug}.maxpat", (json.dumps(doc, indent="\t", ensure_ascii=False) + "\n").encode())):
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
    entry = dict(slug=slug, name=d.name, type=d.type, family=d.family, summary=d.summary, file=str(file), minimum_live=d.minimum_live, opened_in_live=d.opened_in_live or False,
                 parameters=[dict(id=p.id, name=p.long, short=p.short, hint=p.info, kind=p.kind, min=p.lo, max=p.hi, default=p.default, unit=p.unit, **({"items": list(p.items)} if p.items else {})) for p in d.params],
                 push_banks=[dict(name=n, parameters=[d.by_id[i].long for i in ids]) for n, ids in d.all_banks()])
    return entry, [f"{slug}: {b}" for b in bad], [f"{slug}: {w}" for w in warn]


def picture(previews):
    """One PNG of all previews, if Chrome is here. SVG files are written either way."""
    chrome = next(filter(None, map(shutil.which, ("google-chrome", "chromium", "chromium-browser"))), None)
    svgs = sorted(previews.glob("*.svg"))
    if not chrome or not svgs:
        return
    heights = [float(s.read_text().split('height="')[1].split('"')[0]) for s in svgs]
    with tempfile.TemporaryDirectory() as tmp:
        page = Path(tmp) / "sheet.html"
        page.write_text('<meta charset="utf-8"><body style="margin:16px;background:#fff">' + "".join(f'<div style="margin-bottom:16px">{s.read_text()}</div>' for s in svgs))
        subprocess.run([chrome, "--headless=new", "--no-sandbox", "--disable-gpu", "--no-first-run", "--disable-background-networking", "--disable-component-update", "--host-resolver-rules=MAP * ~NOTFOUND", "--hide-scrollbars", f"--user-data-dir={tmp}/profile", "--force-device-scale-factor=2",
                        f"--window-size=960,{int(sum(heights) + 20 * len(heights) + 40)}", f"--screenshot={previews / 'all.png'}", page.as_uri()], capture_output=True, timeout=60)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("devices", nargs="*")
    a.add_argument("--test", action="store_true")
    a.add_argument("--out", type=Path, default=HERE.parent.parent / "Outputs" / "max_for_live")
    a.add_argument("--from", dest="folder", type=Path, default=DEVICES, help=argparse.SUPPRESS)
    a = a.parse_args()
    start, names = time.time(), a.devices or slugs(a.folder)
    out = a.out.resolve()
    with ProcessPoolExecutor() as pool:
        results = list(pool.map(one, names, [out] * len(names), [a.folder] * len(names)))
    bad = [b for _, problems, _ in results for b in problems]
    for w in (w for *_, warnings in results for w in warnings):
        print("warning:", w)
    good = [e for e, problems, _ in results if e and not problems]
    index = out / "index.json"
    old = json.loads(index.read_text())["devices"] if index.exists() and a.devices else []
    entries = sorted([e for e in old if e["slug"] not in names] + good, key=lambda e: e["slug"])
    out.mkdir(parents=True, exist_ok=True)
    index.write_text(json.dumps(dict(note="Built from Technical/m4l. opened_in_live comes from device.py, where a person sets it after LIVE_TEST_CHECKLIST.md.", devices=entries), indent=1, ensure_ascii=False) + "\n")
    env = dict(os.environ, CT_M4L_OUT=str(out))
    if good:
        r = subprocess.run(["node", HERE / "preview" / "render.mjs", out / "previews", *[e["slug"] for e in good]], env=env, capture_output=True, text=True)
        if r.returncode:
            bad.append("preview: " + r.stderr.strip()[-600:])
        else:
            picture(out / "previews")
    if a.test and not bad:
        tests = [*sorted(HERE.glob("genexpr/*.test.mjs")), *sorted(HERE.glob("js_harness/*.test.mjs")), *[t for n in names for t in sorted((a.folder / n).glob("*.test.mjs"))]]
        jobs = [subprocess.Popen(["node", "--test", "--test-reporter=dot", *tests], env=env), subprocess.Popen([sys.executable, "-m", "unittest", "discover", "-s", "tests"], cwd=HERE, env=env)]
        if any([j.wait() for j in jobs]):
            bad.append("tests failed")
    for b in bad:
        print("PROBLEM", b)
    print(f"{len(good)} of {len(names)} devices built and valid in {time.time() - start:.1f} s -> {out}")
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
