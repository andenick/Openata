"""Make a portable offline reference and MIDI editor directly from Openata's banks."""
import hashlib
import json
import math
from collections import Counter
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
T = ROOT / 'Technical'


def read(path):
    return json.loads(path.read_text(encoding='utf8'))


BANK = T/'native/presets.json'
LEVELS = T/'native/levels.json'


def measured(rows, bank):
    by_name = {(r['tool'], r['name']): r for r in rows}
    expected = [(slug, p['name']) for slug, items in bank.items() for p in items]
    if len(by_name) != len(rows) or len(rows) != len(expected) or set(by_name) != set(expected):
        raise ValueError('Expected one measurement per new preset')
    for r in rows:
        for test in ('normal', 'strong'):
            for field in ('dbtp', 'lufs'):
                if not math.isfinite(r[test][field]):
                    raise ValueError(f'Invalid reading for {r["name"]}')
    return by_name


def bank_id(bank):
    return hashlib.sha256(json.dumps(bank, sort_keys=True).encode()).hexdigest()


def catalogue():
    tools = read(T/'docs/tools.json')['tools']
    destination = {m['from']: t['name'] for t in tools for m in t['modes'] + t.get('absorbed', []) if m.get('from')}
    presets = []
    for file in sorted((T/'plugins').glob('*/presets.json')):
        plugin = file.parent.name
        def add(name, desc, group, tags, values, movement=None):
            presets.append(dict(plugin=plugin, target=destination[plugin], name=name, desc=desc,
                                group=group, tags=tags, values=values, movement=movement))
        for p in read(file)['presets']:
            add(p['name'], p['desc'], p['group'], p['tags'], p['values'], p.get('movement'))
        for src in sorted((file.parent/'src').rglob('*.rs')):
            text = src.read_text(encoding='utf8')
            # Keep an Essential searchable even if its values use Rust expressions.
            for m in re.finditer(r'Preset\s*\{\s*name:\s*"([^"]+)"', text):
                s = text[m.end():].split('}', 1)[0]
                desc = re.search(r'desc:\s*"([^"]+)"', s)
                values = {k: float(v) for k,v in re.findall(r'\("([^"]+)",\s*(-?\d+(?:\.\d+)?)\)',s)}
                add(m[1], desc[1] if desc else '', 'Essentials', [], values)
    native = read(BANK)
    report = read(LEVELS)
    if report['bank_sha256'] != bank_id(native):
        raise ValueError('Bank changed. Refresh Studio with build.py --measure')
    levels = measured(report['results'], native)
    for slug, bank in native.items():
        target = next(t['name'] for t in tools if t['tool'] == slug)
        for p in bank:
            presets.append(dict(plugin='openata.'+slug, target=target, name=p['name'],
                                desc=p['desc'], group=p['group'], tags=p['tags'],
                                levels=levels[(slug, p['name'])],
                                values=p['values'], movement=p.get('movement')))
    # A renamed preset can still be found by its controls. Never guess between duplicate states.
    def fingerprint(p):
        state = [p['plugin'], p['values'], p['movement']]
        return hashlib.sha256(json.dumps(state, sort_keys=True).encode()).hexdigest()[:24]
    counts = Counter(map(fingerprint, presets))
    for p in presets:
        key = fingerprint(p)
        p['alias'] = key if p['values'] and counts[key] == 1 else None
    rhythms = []
    for file in sorted((T/'data/rhythms').glob('*.json')):
        for r in read(file):
            item = {k:r[k] for k in ('id','name','other_names','family','what_it_is','countries',
                    'people_or_place','care','beats','grouping','tempo','feel','grid','certainty','sacred','sources')}
            item['roles'] = list(dict.fromkeys(p['instrument'] for p in r['parts']))
            item['usable'] = (not r['sacred'] and r['certainty'] not in ('disputed','reconstructed from description')
                              and all(type(g) is int and g>0 for g in r['grouping'])
                              and sum(r['grouping']) == r['beats'] and r['grid'] % r['beats'] == 0)
            rhythms.append(item)
    if len({r['id'] for r in rhythms}) != len(rhythms):
        raise ValueError('Duplicate rhythm id')
    return dict(presets=presets, rhythms=rhythms, words={t['name']: t.get('search', []) for t in tools})


def page(data):
    js = json.dumps(data, ensure_ascii=False, separators=(',',':')).replace('<', r'\u003c')
    text = (HERE/'index.html').read_text(encoding='utf8')
    for key, value in [('STYLE', 'studio.css'), ('MIDI', 'midi.js'), ('STUDY', 'study.js'), ('APP', 'studio.js'), ('LIBRARY', 'library.js')]:
        text = text.replace(f'<!--{key}-->', (HERE/value).read_text(encoding='utf8'))
    return text.replace('<!--CATALOGUE-->', js)


if __name__ == '__main__':
    if sys.argv[1:] == ['--measure']:
        import subprocess
        raw = subprocess.check_output(['cargo', 'run', '--locked', '-p', 'openata',
                                       '--example', 'levels'], cwd=ROOT)
        rows = json.loads(raw)
        bank = read(BANK)
        measured(rows, bank)
        LEVELS.write_text(json.dumps(dict(bank_sha256=bank_id(bank), results=rows),
                                     ensure_ascii=False, indent=2) + '\n', encoding='utf8')
        sys.argv.pop()
    items = catalogue()
    out = Path(sys.argv[1]) if len(sys.argv)>1 else ROOT/'Outputs/Openata Studio.html'
    out.write_text(page(items), encoding='utf8')
    print(out, len(items['presets']), 'presets,', len(items['rhythms']), 'rhythms,',
          sum(x['usable'] for x in items['rhythms']), 'with usable grouping')
