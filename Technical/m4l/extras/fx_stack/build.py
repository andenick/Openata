"""Build and validate the separate Max FX Stack without touching either standard roster."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from builder import load
from builder.container import unpack
from check import validate

OUTPUT = HERE.parents[3] / 'Outputs/Openata Extras/FX Stack'


def build(out, presets=None, literal_delay=False):
    d = load(HERE.name, HERE.parent)
    if presets:
        d.add_presets(presets)
    d.literal_delay = literal_delay
    doc, raw = d.build()
    bad, warnings = validate(raw, d.type, d.name)
    if bad or raw != d.build()[1]:
        raise ValueError(bad or 'Non-deterministic FX Stack package')
    for warning in warnings:
        print(warning)
    edit = out / 'Editable'
    edit.mkdir(parents=True, exist_ok=True)
    (out / (d.name + '.amxd')).write_bytes(raw)
    # The existing Live test robot checks visible host control names only.
    controls = [{'name': p.long} for p in d.params if not p.hidden and not p.stored_only]
    index = {'devices': [{'name': d.name, 'slug': 'fx-stack', 'type': d.type, 'parameters': controls}]}
    # The package check compares bytes. Keep LF even on Windows.
    for path, data in ((out / 'index.json', index), (edit / 'FX Stack.maxpat', doc)):
        path.write_bytes((json.dumps(data, indent=2, ensure_ascii=False) + '\n').encode('utf-8'))
    for f in unpack(raw)['files'][1:]:
        (edit / f['name']).write_bytes(f['data'])
    shutil.copyfile(HERE / 'README.md', out / 'README.md')
    subprocess.run(['node', HERE / 'preview.mjs', out], check=True)
    return f'{d.name} · {len(d.bank)} presets · {len(raw):,} bytes'


def check(out, presets=None, literal_delay=False):
    with TemporaryDirectory() as work:
        root = Path(work)
        info = build(root, presets, literal_delay)
        for generated in root.rglob('*'):
            if generated.is_file():
                actual = out / generated.relative_to(root)
                if not actual.is_file() or actual.read_bytes() != generated.read_bytes():
                    raise SystemExit(f'Missing or stale file: {actual}')
        # The kit includes every editable script, even an older hash that
        # the current .amxd no longer embeds. Never remove a user's files.
        for asset in (out / 'Editable').glob('ct-fx_stack-*.js'):
            if not (root / 'Editable' / asset.name).is_file():
                raise SystemExit(f'Unexpected editable script: {asset}')
    return info


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--out', type=Path, default=OUTPUT)
    cli.add_argument('--presets', type=Path, help='JSON with additional named complete control sets')
    cli.add_argument('--literal-delay', action='store_true', help='diagnostic build with a constant delay capacity through 192 kHz')
    cli.add_argument('--test', action='store_true')
    cli.add_argument('--check', action='store_true', help='compare to a fresh build without modifying the package')
    opts = cli.parse_args()
    dest = opts.out.resolve()
    if (opts.presets or opts.literal_delay) and dest == OUTPUT.resolve():
        cli.error('Use --out DIR for a custom build so the standard edition remains available.')
    info = (check if opts.check else build)(dest, opts.presets, opts.literal_delay)
    print(f'{info} · {dest}', flush=True)
    if opts.test:
        env = dict(os.environ, FX_STACK_OUT=str(dest))
        subprocess.run([sys.executable, '-B', HERE / 'test_device.py'], check=True)
        subprocess.run(['node', '--test', '--test-isolation=none', *sorted(HERE.glob('*.test.mjs'))], env=env, check=True)
