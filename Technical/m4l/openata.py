#!/usr/bin/env python3
"""Build the additional 45-device Max collection from the 48 original definitions.

python3 Technical/m4l/openata.py --test
"""
import argparse
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

from build import FOLDERS, HERE, describe, locked
from builder import load, slugs
from builder.combined import MODES, TwoModes
from builder.container import unpack
from builder.guarded import guarded
from check import validate

ROOT = HERE.parents[1]
OUT = ROOT / 'Outputs' / 'Openata Max'
LEGACY = ROOT / 'Outputs' / 'max_for_live'


def roster():
    rows = json.loads((HERE.parent/'docs/tools.json').read_text(encoding='utf8'))['devices']
    if sorted(x['from'] for x in rows) != slugs():
        raise ValueError('Device definitions and the rebuild map disagree')
    main = {x['from']:x for x in rows if not x['merge_into']}
    joins = {x['merge_into']:x['from'] for x in rows if x['merge_into']}
    if set(joins.items()) != set(MODES) or len(rows) != 48 or len(main) != 45:
        raise ValueError('Update the mode routing and the coverage tests for the new roster')
    for key in ('host_name','folder'):
        if any(not x[key] or Path(x[key]).name != x[key] for x in main.values()):
            raise ValueError(f'Expected a filename for {key} in tools.json')
        if len({x[key].casefold() for x in main.values()}) != len(main) or any(
                x[key] != main[x['merge_into']][key] for x in rows if x['merge_into']):
            raise ValueError(f'Ambiguous {key} in tools.json')
    for slug,row in main.items():
        d = load(slug)
        sources = [slug]
        if slug in joins:
            sources.append(joins[slug])
            d = TwoModes(row['host_name'], d, load(joins[slug]))
        else:
            d.name = row['host_name']
        d.opened_in_live = ''
        yield row, guarded(d), sources


def build(out):
    entries = []
    patchers = out/'patchers'
    patchers.mkdir(parents=True)
    for row,d,sources in roster():
        doc,data = d.build()
        if d.build()[1] != data:
            raise ValueError(f'{d.name}: builds differ')
        bad, warnings = validate(data, d.type, d.name)
        if bad:
            raise ValueError(f'{d.name}: '+', '.join(bad))
        for warning in warnings:
            print(f'Warning · {d.name} · {warning}')
        file = Path(FOLDERS[d.type]) / (d.name+'.amxd')
        (out/file).parent.mkdir(parents=True, exist_ok=True)
        (out/file).write_bytes(data)
        # Make the editable patch self-contained too. Each external JS, voice or server
        # must be right beside it under exactly the filename the compiled device uses.
        (patchers/(row['folder']+'.maxpat')).write_text(json.dumps(doc,indent='\t',ensure_ascii=False)+'\n',encoding='utf8')
        for obj in unpack(data)['files'][1:]:
            path = patchers/obj['name']
            if path.exists() and path.read_bytes() != obj['data']:
                raise ValueError('Conflicting patcher dependency '+path.name)
            path.write_bytes(obj['data'])
        for name,content in d.beside().items():
            (out/name).parent.mkdir(parents=True,exist_ok=True)
            (out/name).write_bytes(content)
        entry = describe(d, d.slug, file.as_posix())
        entry.update(folder=row['folder'], sources=sources, modes=list(MODES.get(tuple(sources),())))
        entries.append(entry)
    manifest = dict(note='Additional Openata build. Test in Live and on Push before using in a performance.', devices=entries)
    (out/'index.json').write_text(json.dumps(manifest,ensure_ascii=False,indent=1)+'\n',encoding='utf8')
    shutil.copyfile(HERE/'OPENATA_MAX.md',out/'README.md')


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out',type=Path,default=OUT)
    parser.add_argument('--test',action='store_true',help='Compare the merged modes with their original devices')
    args=parser.parse_args()
    out=args.out.resolve()
    if out.is_relative_to(LEGACY.resolve()) or LEGACY.resolve().is_relative_to(out):
        parser.error('Choose a folder separate from Outputs/max_for_live')
    out.mkdir(parents=True,exist_ok=True)
    with locked(out), tempfile.TemporaryDirectory(dir=out) as tmp:
        stage=Path(tmp)
        build(stage)
        if args.test:
            env=dict(os.environ,CT_M4L_OUT=str(stage))
            env.pop('CT_SLUGS',None)
            subprocess.run(['node','--test','--test-isolation=none','--test-reporter=spec',HERE/'openata.test.mjs', HERE/'host_timing.test.mjs',
                            HERE/'js_harness/harness.test.mjs',HERE/'js_harness/theme.test.mjs'],env=env,check=True)
        files = [(path, out/path.relative_to(stage)) for path in stage.rglob('*') if path.is_file()]
        for _,final in files:
            if final.resolve() != final:
                parser.error(f'Refusing to write through a link at {final}')
        for path,final in files:
            final.parent.mkdir(exist_ok=True,parents=True)
            path.replace(final)
    print(f'Built and validated 45 Max devices from 48 sources in {out}')


if __name__ == '__main__':
    main()
