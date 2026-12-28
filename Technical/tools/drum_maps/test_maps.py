"""Run python3 -m unittest discover -s Technical/tools/drum_maps."""
import json
import re
import unittest

if __package__:
    from . import build
else:
    import build


def source(name):
    return (build.TECH / name).read_text(encoding='utf-8')


class Maps(unittest.TestCase):
    def setUp(self):
        data = json.loads((build.OUT / 'pads.json').read_text(encoding='utf-8'))
        self.maps = {item['id']: item for item in data['maps']}

    def test_rebuild_matches_disk(self):
        for name, text in build.files().items():
            self.assertEqual((build.OUT / name).read_text(encoding='utf-8'), text)
        self.assertFalse(list(build.OUT.glob('*.adg')))

    def test_reaper_and_cards_match_the_same_80_pads(self):
        self.assertEqual(len(self.maps), 5)
        html = (build.OUT / 'Pad cards.html').read_text(encoding='utf-8')
        self.assertEqual(html.count('class="pad"'), 80)
        for key, data in self.maps.items():
            pads = data['pads']
            self.assertEqual([p['receive'] for p in pads], list(range(36, 52)))
            self.assertEqual(pads[0]['receive_name'], 'C1')
            self.assertEqual(pads[-1]['receive_name'], 'D#2')
            lines = (build.OUT / data['file']).read_text(encoding='utf-8').splitlines()
            self.assertEqual(lines[1:], [f"{p['receive']} {p['label']}" for p in reversed(pads)])
            page = html.split(f'<section id="{key}">')[1].split('</section>')[0]
            self.assertEqual([int(n) for n in re.findall(r'<em>(\d+) ', page)], [*range(48,52), *range(44,48), *range(40,44), *range(36,40)])
            for i, p in enumerate(pads):
                self.assertEqual((p['row_from_bottom'], p['column_from_left']), (i // 4 + 1, i % 4 + 1))
                self.assertIn(p['play'], range(128))
                if key != 'fm':
                    self.assertEqual(p['play'], p['receive'])

    def test_native_kit_and_max_variants(self):
        rust = source('plugins/rudiment/src/recipe.rs')
        groups = {}
        for notes, drum in re.findall(r'([0-9 |]+) => p\(([A-Z]+),', rust):
            for note in notes.split('|'):
                groups[int(note)] = drum
        self.assertEqual([groups[n] for n in range(36,52)],
                         'KICK RIM SNARE CLAP SNARE TOM CLOSED TOM CLOSED TOM OPEN TOM TOM CYMBAL TOM CYMBAL'.split())
        max_map = source('m4l/devices/rudiment_m/voice.genexpr')
        for expected in ['n == 42 || n == 44 || n == 46','n == 40 ? 4','n == 51','n == 49','n == 47 ? 1.5']:
            self.assertIn(expected, max_map)
        for key in ('kit', 'lite', 'fm'):
            self.assertEqual([p['receive'] for p in self.maps[key]['pads'] if p['choke_group']], [42,44,46])
        kit = build.read('m4l/devices/rudiment_m/kits.json')[0]['name']
        self.assertTrue(all(p['settings']=={'Drum':'Whole Kit','Kit':kit} for p in self.maps['lite']['pads']))

    def test_two_skins_and_four_strokes(self):
        rust = source('plugins/palm/src/lib.rs')
        for fragment in ['key % 4 >= 2','(key / 4 + 3) % 4','[BASS, MUTE, CRACK]']:
            self.assertIn(fragment, rust)
        for p in self.maps['hands']['pads']:
            n = p['play']
            label = p['label'].split()
            self.assertEqual(label[0], 'High' if n%4>=2 else 'Low')
            self.assertEqual(label[1], ['touch','bass','mute','slap'][(n//4+3)%4])
            self.assertEqual(p['settings'], {'Layout':'Pads','Stroke':'By touch'})

    def test_slice_region_and_fm_voices(self):
        bank = build.read('native/presets.json')
        sampler = source('native/src/sampler.rs')
        self.assertIn('checked_sub(self.choice(44))?', sampler)
        base = next(p for p in bank['sampler'] if p['name']=='Tin fragments')['values']
        self.assertEqual([base[k] for k in ('mode','recording','cut_by')], [1,6,1])
        for i,p in enumerate(self.maps['slices']['pads']):
            s = p['settings']
            self.assertEqual(p['play'] - s['First pad'], i)
            self.assertEqual((s['Parts'],s['Cut by'],s['Shuffle']), (16,'Equal parts','0%'))
        fm = {p['name']: p['values'] for p in bank['fm-bass-drums']}
        pads = self.maps['fm']['pads']
        self.assertEqual([fm[p['preset']]['type'] for p in pads], [1,2,2,5,2,1,3,1,3,1,3,5,4,4,4,4])
        self.assertEqual(len({(p['preset'],p['play']) for p in pads}),16)
