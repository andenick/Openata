"""Contract and frozen-device negative tests. Run directly or via build.py --test."""
from copy import deepcopy
import json
from pathlib import Path
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
from builder import container, load
from check.validate import parameters, presentation, walk


class StackTests(unittest.TestCase):
    def test_editor_owns_no_controls_and_stays_inside_its_own_view(self):
        doc, raw = load(HERE.name, HERE.parent).build()
        embedded = next(w['box'] for w in doc['patcher']['boxes'] if w['box'].get('varname') == 'editor')
        canvas = next(w['box'] for w in embedded['patcher']['boxes'] if w['box']['maxclass'] == 'v8ui')
        self.assertEqual(canvas['parameter_enable'], 0)
        self.assertEqual(canvas['ignoreclick'], 0)
        self.assertEqual(canvas['presentation_rect'][2:], embedded['patcher']['openrect'][2:])
        files = {f['name']: f['data'].decode() for f in container.unpack(raw)['files'][1:]}
        canvas['parameter_enable'] = 1
        canvas['presentation_rect'][3] += 1
        embedded['numinlets'] += 1
        del files[canvas['filename']]
        bad = []
        walk(doc['patcher'], 'stack', bad, dict(ui=[], param=[], js=[], gen=[]), files)
        for expected in ('cannot own Live parameters', 'leaves the', 'inlets and outlets', 'not inside'):
            self.assertTrue(any(expected in message for message in bad), bad)

    def test_echo_read_outside_else_if(self):
        # Max 9.1.5 can emit an undefined peek temporary for this condition.
        code = load(HERE.name, HERE.parent).genexpr()
        self.assertNotRegex(code, r'else\s+if\s*\([^)]*\bpeek\s*\(')

    def test_gen_clock_inputs(self):
        # On cold load Max 9.1.5 referenced sr and an inlined max temporary
        # before declaring them. Keep clock selection outside nested calls.
        code = load(HERE.name, HERE.parent).genexpr()
        self.assertNotRegex(code, r'(?m)^\s*sr\s*=\s*samplerate')
        self.assertNotRegex(code, r'\bmax\([^;]*\bfollow_live\b')

    def test_pedal_panel_order(self):
        board = load(HERE.name, HERE.parent).patch()
        for _ in range(2):
            boxes = board.root()['patcher']['boxes']
            panels = [b['box']['varname'] for b in boxes if b['box']['maxclass'] == 'panel']
            for letter in 'abcdef':
                self.assertLess(panels.index(letter + '_base'), panels.index(letter + '_paint'))
                self.assertLess(panels.index(letter + '_paint'), panels.index('frame'))

    def test_portable_package_text(self):
        from extras.fx_stack.build import build
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            build(out)
            for name in ('index.json', 'Editable/FX Stack.maxpat'):
                with self.subTest(name=name):
                    raw = (out / name).read_bytes()
                    self.assertEqual(raw.count(b'\r'), 0)
                    self.assertTrue(raw.endswith(b'\n'))
                    json.loads(raw.decode('utf-8'))

    def test_only_stored_order_can_be_unbanked(self):
        d = load(HERE.name, HERE.parent)
        p = d.patch().root()['patcher']
        named = {b['box'].get('varname'): b['box'] for b in p['boxes'] if b['box'].get('parameter_enable')}
        seen = dict(param=list(named.values()))
        bad = []
        parameters(p, seen, bad)
        self.assertEqual(bad, [])
        order = named['order']['saved_attribute_attributes']['valueof']
        for key, damage in [('parameter_invisible', 2), ('parameter_type', 1),
                            ('parameter_mmax', 718), ('parameter_modmode', 3)]:
            original, order[key], bad = order[key], damage, []
            parameters(p, seen, bad)
            self.assertTrue(any('stored-only' in item for item in bad))
            order[key] = original
        # A hidden or stored-only switch cannot exempt an unrelated knob.
        named['a_x']['saved_attribute_attributes']['valueof']['parameter_invisible'] = 1
        p['parameters']['parameterbanks']['1']['parameters'][1] = '-'
        bad = []
        parameters(p, seen, bad)
        self.assertIn("parameter 'A Control 1' is in no Push bank", bad)

    def test_overlapping_face_art_is_refused(self):
        d = load(HERE.name, HERE.parent)
        p = d.patch().root()['patcher']
        ui = [b['box'] for b in p['boxes'] if b['box'].get('presentation')]
        face = next(b for b in ui if b.get('varname') == 'd_face')
        face['presentation_rect'][3] += 10
        bad = []
        presentation(p, dict(ui=ui, js=[]), bad)
        self.assertTrue(any('overlaps' in item for item in bad))

    def test_reject_bad_bank_before_mutating_settings(self):
        d = load(HERE.name, HERE.parent)
        bank = json.loads((HERE.parents[2] / 'stack/catalogue.json').read_text(encoding='utf-8'))
        extra = dict(name='Small echoes', controls=dict(bank['presets'][0]['controls'], order=719))
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'custom.json'
            path.write_text(json.dumps(dict(format=1, presets=[extra])))
            d.add_presets(path)
            previous = deepcopy(d.bank)
            self.assertEqual(d.bank['Small echoes']['order'], 719)
            self.assertEqual(d.bank['Small echoes']['stack_mix'], 1)
            for changed in [dict(a_x=float('nan')), dict(mix=1.1), dict(order=0.5), dict(order=720),
                            dict(a_on=0.1), dict(b_effect=9), dict(output=-37), dict(manual_bpm=120)]:
                invalid = dict(extra, controls=extra['controls'] | changed)
                path.write_text(json.dumps(dict(format=1, presets=[invalid])))
                with self.assertRaises(ValueError):
                    d.add_presets(path)
                self.assertEqual(d.bank, previous)
            for invalid in ['{"presets": [], "presets": []}', '{"format":2,"presets":[]}',
                            json.dumps(dict(format=True, presets=[extra])),
                            json.dumps(dict(format=1, presets=[extra, extra])),
                            json.dumps(dict(format=1, presets=[dict(name="Missing", controls={})]))]:
                path.write_text(invalid)
                with self.assertRaises(ValueError):
                    d.add_presets(path)
                self.assertEqual(d.bank, previous)
            extra['name'] = 'Studio path'
            path.write_text(json.dumps(dict(format=1, presets=[extra])))
            d.add_presets(path)
            self.assertEqual(d.bank['Studio path']['order'], 0)
            self.assertEqual(d.bank['Studio path (imported)']['order'], 719)


if __name__ == '__main__':
    unittest.main()
