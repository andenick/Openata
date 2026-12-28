#!/usr/bin/env python3
"""Build five portable note maps and a guide from the instrument definitions."""
import argparse
import json
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
TECH = HERE.parents[1]
OUT = TECH.parent / 'Outputs/Openata Drum Maps'
PITCH = 'C C# D D# E F F# G G# A A# B'.split()


def read(path):
    return json.loads((TECH / path).read_text(encoding='utf-8'))


def pitch(note):
    return f'{PITCH[note % 12]}{note // 12 - 2}'


KIT = [
    'Kick', 'Rim', 'Snare', 'Clap',
    'Tight snare', 'Tom 1', 'Closed hat', 'Tom 2',
    'Pedal hat', 'Tom 3', 'Open hat', 'Tom 4',
    'Tom 5', 'Crash', 'Tom 6', 'Ride',
]
# Play pitches are independent of incoming pad numbers. Each FM chain has
# one preset instance. Shorter variants retain the original timbre.
FM = [
    ('Kick', 'Rubber mallet', 31, None),
    ('Rim', 'Dry rim', 59, None),
    ('Snare', 'Loose wire', 50, None),
    ('Zap', 'Loose spring', 54, None),
    ('Snare high', 'Loose wire', 55, 180),
    ('Tom low', 'Knock and ring', 38, 480),
    ('Closed hat', 'Folded foil', 67, None),
    ('Tom mid', 'Knock and ring', 43, 390),
    ('Pedal hat', 'Folded foil', 62, 70),
    ('Tom high', 'Knock and ring', 48, 330),
    ('Open hat', 'Open bronze', 67, None),
    ('Zap high', 'Loose spring', 66, 230),
    ('Metal low', 'Iron tongue', 50, 700),
    ('Metal long', 'Iron tongue', 64, None),
    ('Metal high', 'Iron tongue', 72, 460),
    ('Metal ride', 'Iron tongue', 57, 1100),
]


def pad(index, label, play=None, choke=None, preset=None, **settings):
    receive = index + 36
    play = receive if play is None else play
    return {'row_from_bottom': index // 4 + 1, 'column_from_left': index % 4 + 1,
            'receive': receive, 'receive_name': pitch(receive), 'label': label,
            'play': play, 'play_name': pitch(play), 'choke_group': choke,
            'preset': preset, 'settings': settings}


def layouts():
    devices = {t['tool']: t['host_name'] for t in read('docs/tools.json')['tools']}
    devices['rudiment_m'] = 'Drum Kit Lite'
    presets = read('native/presets.json')
    fm = {p['name']: p['values'] for p in presets['fm-bass-drums']}
    names = {p['name']: p for p in presets['sampler']}
    lite = read('m4l/devices/rudiment_m/kits.json')[0]['name']
    maps = []

    def hat(i):
        return 1 if i in (6, 8, 10) else None

    def make(key, title, target, rows, tip):
        maps.append(dict(id=key, title=title, device=devices[target], device_id=target,
                         file=title + '.txt', instructions=tip, pads=rows))

    make('kit', 'Drum Kit', 'drum-kit',
         [pad(i, name, choke=hat(i), Choke='Hats') for i, name in enumerate(KIT)],
         'Start with a fresh Drum Kit. Each tom gets its own pitch. A closed or pedal hat should silence the open hat.')
    hands = []
    for i in range(16):
        high = i % 4 >= 2
        row = ['touch', 'bass', 'mute', 'slap'][i // 4]
        name = f'{"High" if high else "Low"} {row} {"AB"[i % 2]}'
        hands.append(pad(i, name, choke=2 if high else 1, Layout='Pads', Stroke='By touch'))
    make('hands', 'Hand Drums', 'hand-drums', hands,
         'The two left pads in each row play the low skin. The two right pads play the high skin. '
         'A and B duplicate a stroke for alternating hands. Try soft and hard strikes in the bottom row.')
    slices = []
    for i in range(16):
        settings = {'Mode': 'Slices', 'Recording': 'Tin', 'Cut by': 'Equal parts', 'Parts': 16,
                    'First pad': 36, 'Shuffle': '0%', 'Slice plays': 'Itself', 'On release': 'Play on', 'Choke': 'All'}
        slices.append(pad(i, f'Slice {i+1:02}', choke=1, preset=names['Tin fragments']['name'], **settings))
    make('slices', 'Sampler slices', 'sampler', slices,
         'Load Tin fragments, then change Parts from 4 to 16. The built-in Tin recording needs no external file. '
         'Each pad plays one sixteenth of that recording, left to right from the bottom row. '
         'For your own WAV, set OPENATA_SAMPLER_WAV to its absolute path before starting the host, then use Recording = Own sound on each instance. '
         'Use a supported file up to 32 MiB. A bad path can leave Own sound silent.')
    drums = []
    for i, (label, preset, play, length) in enumerate(FM):
        overrides = {'Length': f'{length} ms'} if length else {}
        if fm[preset]['type'] == 0:
            raise ValueError(f'{preset} is a bass sound.')
        drums.append(pad(i, label, play, hat(i), preset, **overrides))
    make('fm', 'FM drums', 'fm-bass-drums', drums,
         'Use one FM Bass & Drums instance per pad. Set Play in the Rack to the listed pitch. '
         'The preset sets the drum type. The shorter variants use the Length knob on the instrument. '
         'Try the three toms, then compare the short and long metal hits.')
    make('lite', 'Drum Kit Lite', 'rudiment_m',
         [pad(i, name, choke=hat(i), Drum='Whole Kit', Kit=lite) for i, name in enumerate(KIT)],
         'Use Outputs/max_for_live/Instruments/Drum Kit Lite.amxd in Live. '
         'Keep Drum on Whole Kit and set Play to the incoming note on every chain. '
         'This preserves the pedal hat, tight snare and six individual toms. Listen for rising pitches from Tom 1 to Tom 6.')
    return maps


GUIDE = """# Openata drum maps

Five 4 × 4 layouts start at MIDI 36 (C1 in Live). Numbering runs left to right, bottom row first.
Open **Pad cards.html** in a browser for five printable layouts. Each text file names the incoming notes for REAPER. The JSON lists the same pads, Play pitches, choke groups and instrument settings.
These are setup guides. The Live Drum Racks still need to be built and saved in Live. Push behavior has not been tested.

## In REAPER

Open a MIDI item in the MIDI editor. Use **File → Note/CC names → Load note/CC names from file** and choose a text file.
Enable note names in the editor. Use MIDI numbers if your octave labels differ.
The files label notes only. Load the instrument separately and apply the settings below.
Drum Kit, Hand Drums and Sampler each work as a single instance with their listed settings.
For FM drums, use separate instances. Filter each to its Receive note and transpose by Play minus Receive.
Drum Kit Lite requires Max for Live. Its text file is useful when editing a clip for export to Live.

## In Ableton Live

1. On an empty MIDI track insert a **Drum Rack**. Turn the track down before auditioning.
2. Put the listed instrument on pad C1. For native instruments use the Openata VST3. Open the chain list and its I/O section.
3. Set **Receive** and **Play** independently. Live often starts Play at C3 (60). Change it to the exact note in the table.
4. Choose the preset, then apply the shared settings and any pad overrides. Duplicate the configured chain to the other pads and rename them.
   Check the Receive, Play and Choke columns again after copying. A dash means no choke group. Matching group numbers let the pads cut each other off.
5. Trigger every pad at low volume. Check the hats, any repeated strokes and the last slice. Save the Rack to your User Library and reopen it on a fresh track.
   Check the same pads on Push with the track armed. To test per-note expression, enable MPE for the native instrument where available.

For a lighter setup, route all notes into a single instance of Drum Kit, Hand Drums, Sampler or Drum Kit Lite.
Keep the listed settings. This shares the instrument's internal voices and choke behavior. Separate pad names and mixer chains require the full setup.
"""


def guide(maps):
    lines = [GUIDE]
    for layout in maps:
        rows = layout['pads']
        common = rows[0]['settings'] if all(p['settings'] == rows[0]['settings'] for p in rows) else {}
        lines += ['', '## ' + layout['title'], '', '**' + layout['device'] + '**', '', layout['instructions'], '']
        if common:
            lines += [' · '.join(f'{k} = {v}' for k, v in common.items()), '']
        lines += ['| Pad | Receive | Play | Choke | Preset | Override |',
                  '|---|---|---|---|---|---|']
        for p in rows:
            overrides = ', '.join(f'{k} = {v}' for k, v in p['settings'].items() if k not in common)
            lines.append(f"| {p['label']} | {p['receive']} {p['receive_name']} | {p['play']} {p['play_name']} | "
                         f"{p['choke_group'] or '–'} | {p['preset'] or 'Default'} | {overrides or '–'} |")
    return '\n'.join(lines) + '\n'


def cards(maps):
    """Show row four at the top and the lowest pad at bottom left."""
    page = ["""<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Openata · Drum maps</title>
<style>
body{margin:0 auto;padding:24px;max-width:840px;font:16px/1.4 system-ui,sans-serif;color:#edf3f0;background:#13191b}
nav{display:flex;flex-wrap:wrap;gap:8px 18px}a{color:#bafa81}h1{letter-spacing:-.03em}
section{padding-top:10px;margin-bottom:40px;break-after:page}section:last-child{break-after:auto}
.grid{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:7px}
.pad{background:#1d292d;border:1px solid #435054;border-radius:8px;padding:12px;overflow-wrap:anywhere}
b,small{display:block}b{margin:5px 0}small,p{color:#bacacb}em{font-style:normal;color:#bafa81;font-weight:650}
@media(max-width:600px){body{font-size:13px;padding:8px}.pad{padding:6px}.grid{gap:3px}small{font-size:11px}}
@media print{body{padding:0;font-size:12pt}nav,h1{display:none}body,.pad,small,p,em{color:black;background:white}}
</style><body><h1>Openata · Drum maps</h1><nav>"""]
    for layout in maps:
        page.append(f'<a href="#{layout["id"]}">{escape(layout["title"])}</a>')
    page.append('</nav>')
    for layout in maps:
        rows = layout['pads']
        common = rows[0]['settings'] if all(p['settings'] == rows[0]['settings'] for p in rows) else {}
        page.append(f'<section id="{layout["id"]}"><h2>{escape(layout["title"])}</h2>')
        page.append(f'<p>{escape(layout["device"])} · Incoming MIDI note in bold · C3 = 60</p>')
        page.append('<div class="grid">')
        for row in range(3, -1, -1):
            for p in rows[row * 4:row * 4 + 4]:
                details = [p['preset']] if p['preset'] else []
                details += [str(v) for k, v in p['settings'].items() if k not in common]
                if p['choke_group']:
                    details.append(f"Choke {p['choke_group']}")
                page.append(f'<div class="pad"><em>{p["receive"]} {p["receive_name"]}</em>'
                            f'<b>{escape(p["label"])}</b><small>Play {p["play"]} {p["play_name"]}</small>'
                            + ''.join(f'<small>{escape(v)}</small>' for v in details) + '</div>')
        page.append('</div>')
        if common:
            page.append('<p>' + escape(' · '.join(f'{k} = {v}' for k, v in common.items())) + '</p>')
        page.append(f'<p>{escape(layout["instructions"])}</p><small>Openata · See README.md for setup in Live and REAPER.</small></section>')
    return '\n'.join(page + ['</body></html>', ''])


def files():
    maps = layouts()
    result = {'Pad cards.html': cards(maps), 'README.md': guide(maps), 'pads.json': json.dumps(
        dict(version=1, middle_c=60, live_middle_c='C3', maps=maps), indent=2, ensure_ascii=False) + '\n'}
    for layout in maps:
        result[layout['file']] = '# MIDI note/CC name map\n' + ''.join(
            f"{p['receive']} {p['label']}\n" for p in reversed(layout['pads']))
    return result


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    for name, content in files().items():
        path = OUT / name
        if args.check:
            if not path.exists() or path.read_text(encoding='utf-8') != content:
                parser.error(f'Rebuild {path}')
        else:
            OUT.mkdir(exist_ok=True, parents=True)
            path.write_text(content, encoding='utf-8')
    print('Checked' if args.check else 'Wrote', OUT)
