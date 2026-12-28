"""Compile one self-contained importer from the generated Openata Sampler Rack."""
import gzip
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[2] / 'Outputs'
RACK = OUT / 'Openata Racks/2 Instruments/Sampler.adg'
PAGE = OUT / 'Openata Sample Import.html'


def frame():
    xml = gzip.decompress(RACK.read_bytes()).decode('utf8')
    parts = re.split(r'(?<=<ProcessorState>)|(?=</ProcessorState>)', xml)
    if len(parts) != 3:
        raise ValueError('The template must have exactly one processor state')
    head, state, tail = parts
    raw = bytes.fromhex(state)
    obj = json.loads(raw)
    if (obj['format'] != 1 or obj['plugin'] != 'sampler' or obj['params']['recording'] != 0
            or not obj['positions'] or 'embedded_wav' in obj or not raw.endswith(b'}')):
        raise ValueError('Expected the empty Own sound Sampler state')
    # Keep every byte of the saved numbers. JS serialisation could change their spelling.
    prefix = raw[:-1] + b',"embedded_wav":"'
    return dict(head=head, prefix=prefix.hex().upper(), tail=tail)


def page():
    html = (HERE / 'index.html').read_text(encoding='utf8')
    for part in ['sample.js', 'app.js']:
        html = html.replace('<!--' + part + '-->', (HERE / part).read_text(encoding='utf8'))
    return html.replace('<!--FRAME-->', json.dumps(frame(), ensure_ascii=False).replace('<', r'\u003c'))


if __name__ == '__main__':
    PAGE.write_text(page(), encoding='utf8')
    print(PAGE)
