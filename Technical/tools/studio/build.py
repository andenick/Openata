"""Make a portable offline reference and velocity editor directly from Openata's banks."""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
T = ROOT / 'Technical'


def read(path):
    return json.loads(path.read_text(encoding='utf8'))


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
    return dict(presets=presets, rhythms=rhythms)


def page(data):
    js = json.dumps(data, ensure_ascii=False, separators=(',',':')).replace('<', r'\u003c')
    text = (HERE/'index.html').read_text(encoding='utf8')
    for key, value in [('STYLE', 'studio.css'), ('MIDI', 'midi.js'), ('APP', 'studio.js')]:
        text = text.replace(f'<!--{key}-->', (HERE/value).read_text(encoding='utf8'))
    return text.replace('<!--CATALOGUE-->', js)


if __name__ == '__main__':
    items = catalogue()
    out = Path(sys.argv[1]) if len(sys.argv)>1 else ROOT/'Outputs/Openata Studio.html'
    out.write_text(page(items), encoding='utf8')
    print(out, len(items['presets']), 'presets,', len(items['rhythms']), 'rhythms,',
          sum(x['usable'] for x in items['rhythms']), 'with usable grouping')
