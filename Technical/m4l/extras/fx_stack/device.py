"""FX Stack. One Live parameter per letter and role, independent of signal order."""
import json
import math
from pathlib import Path

from builder import Choice, Device, Float, Group, Int, Toggle
from builder import container, host, theme
from builder.device import APP, FONT, Patch

HERE = Path(__file__).resolve().parent
CATALOGUE = HERE.parents[2] / 'stack/catalogue.json'
LETTERS = 'abcdef'
EFFECTS = ('Drive', 'Low pass', 'Chorus', 'Echo', 'Room', 'Pulse', 'Width', 'Compressor', 'Crush')
COLOURS = ('#FF973F', '#B0BF73', '#286292', '#165F55', '#EFDFBE', '#F9CD49', '#764E8A', '#424C54', '#A83A35')
LIGHT = '#FCFAF3'
DARK = '#101719'
FACE = [DARK if theme.contrast(c, DARK) > theme.contrast(c, LIGHT) else LIGHT for c in COLOURS]
CLOCK = ('follow_live', 'manual_bpm', 'manual_num', 'manual_den')
PITCH, MARGIN, MASTER = 157, 5, 190
STRIP = MARGIN + 6 * PITCH


def read_bank(data):
    """Validate the whole bank before embedding it. Never execute native host state."""
    if (data['format'], data['id'], tuple(data['effects'])) != (1, 'org.openata.fx-stack', EFFECTS):
        raise ValueError('Incompatible FX Stack catalogue')
    fields = [c + '_mix' for c in LETTERS] + ['mix', 'output', 'order']
    fields.extend(c + '_' + k for c in LETTERS for k in ('effect', 'on', 'x', 'y'))
    ids = {}
    for i, (field, slot) in enumerate(zip(fields, data['slots'], strict=True)):
        if (slot['id'], slot['number'], slot['automatable']) != (field, 1000 + i * 10, field != 'order'):
            raise ValueError('Incompatible FX Stack parameter ' + field)
        ids['stack_mix' if field == 'mix' else field] = slot['number']
    bank = {}
    for p in data['presets']:
        name, values = p['name'], p['controls']
        if (not isinstance(name, str) or not name.strip() or not name.isprintable()
                or name in bank or not isinstance(values, dict) or set(values) != set(fields)):
            raise ValueError(f'Invalid FX Stack preset {name!r}')
        row = {}
        for key, slot in zip(ids, data['slots'], strict=True):
            v = values[slot['id']]
            if type(v) not in (float, int) or not math.isfinite(v) or not slot['min'] <= v <= slot['max'] or (slot['steps'] and v != int(v)):
                raise ValueError(f'{name}: invalid {key}')
            row[key] = int(v) if slot['steps'] else v
        bank[name] = row
    return bank, ids


PRESETS, IDS = read_bank(json.loads(CATALOGUE.read_text(encoding='utf-8')))
DEFAULT = PRESETS['Studio path']
MAIN = [c + '_mix' for c in LETTERS] + ['stack_mix', 'output']
ROLES = (
    'Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits',
    'Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold',
)


def unit(key, name, short, hint):
    return Float(key, name, hint, 0., 1., DEFAULT[key], short=short)


params = [unit(c + '_mix', 'Wet ' + c.upper(), 'Wet ' + c.upper(),
               'Blend this pedal with its input. At zero, echoes continue running silently.') for c in LETTERS]
params.extend([
    unit('stack_mix', 'Stack mix', 'Stack mix', 'Blend all six pedals with the untouched signal. At zero, hear the original signal.'),
    Float('output', 'Output', 'Trim both channels after the blend. Peaks can exceed full scale.', -36, 6, DEFAULT['output'], 'dB'),
    Float('order', 'Signal order', 'The arrows change this saved order. Automation follows each letter.', 0, 719, DEFAULT['order'],
          short='Order', small=True, stored_only=True),
])
banks, groups = [], []
for c in LETTERS:
    cap = c.upper()
    params.extend([
        Choice(c + '_effect', cap + ' Effect', 'Change this processor and clear its tail. Control automation keeps the same letter and knob.',
               EFFECTS, DEFAULT[c + '_effect']),
        Toggle(c + '_on', cap + ' On', 'Switch off to clear this pedal and bypass it. Wet zero preserves the tail.', DEFAULT[c + '_on']),
    ])
    for i, suffix in enumerate(('_x', '_y')):
        params.append(unit(c + suffix, f'{cap} Control {i + 1}', f'{cap} Ctrl {i + 1}',
                           f'In effect menu order, turn up {ROLES[i]}. Changing effect reuses this position.'))
    ids = [c + '_' + k for k in ('effect', 'x', 'y', 'mix', 'on')]
    banks.append((cap, ids))
    groups.append(Group(cap, ids))
groups.append(Group('Master', ['stack_mix', 'output', 'order']))


class Stack(Device):
    bank = PRESETS
    literal_delay = False

    def genexpr(self, file=None):
        code = super().genexpr(file)
        if self.literal_delay:
            # Some Gen versions may require literal Data dimensions. This only
            # changes capacity. Timing still comes from the host sample rate.
            source = "Data tape(samplerate * 4 + 2, 12);"
            if code.count(source) != 1:
                raise ValueError("Unexpected tape declaration")
            code = code.replace(source, "Data tape(768002, 12);")
        return code

    def add_presets(self, path):
        def unique(pairs):
            result = dict(pairs)
            if len(pairs) != len(result):
                raise ValueError('Duplicate preset field')
            return result

        data = json.loads(CATALOGUE.read_text(encoding='utf-8'))
        extra = json.loads(Path(path).read_text(encoding='utf-8'), object_pairs_hook=unique)
        if (not isinstance(extra, dict) or set(extra) != {'presets', 'format'}
                or type(extra['format']) is not int or extra['format'] != 1
                or not isinstance(extra['presets'], list) or not extra['presets']):
            raise ValueError('Expected a version 1 bank with named presets')
        # A musician may export an edited factory sound under its original
        # title. Keep both, leaving the factory's index and defaults intact.
        for row in extra['presets']:
            if not isinstance(row, dict) or set(row) != {'name', 'controls'} or not isinstance(row['name'], str):
                raise ValueError('Each imported preset needs a name and controls')
            if row['name'] in PRESETS:
                row['name'] += ' (imported)'
        data['presets'] += extra['presets']
        self.bank, _ = read_bank(data)

    def patch(self):
        return Board(self)

    def build(self):
        patch = self.patch()
        return patch.doc, container.pack(container.KINDS[self.type], self.name, patch.doc, patch.files)

    def javascript(self, kind):
        if kind != 'board':
            return super().javascript(kind)
        return ('var BANK = ' + json.dumps(list(self.bank.values())) + ';\n'
                'var PALETTE = ' + json.dumps([theme.rgba(c) for c in COLOURS]) + ';\n'
                'var INKS = ' + json.dumps([theme.rgba(c) for c in FACE]) + ';\n'
                f'var PITCH = {PITCH};\n' + self.read('board.js'))


DEVICE = Stack(name='Openata FX Stack', type='audio_effect', family='Motion',
               summary='Six stereo pedals in series. Move each letter with its controls and its echoes.',
               params=params, groups=groups, macros=MAIN, banks=banks, dsp='dsp.genexpr', tempo=True, beat=True)
host.timing(DEVICE)
DEVICE.params.extend([
    Int('manual_num', 'Numerator', 'Beats per bar with Follow Live off. Seven and eight make a 7/8 bar.', 1, 99, 4, small=True),
    Int('manual_den', 'Denom', 'Note value of each beat with Follow Live off. Eight means eighth notes.', 1, 64, 4, small=True),
])
DEVICE.groups[-1] = Group('Timing', list(CLOCK))
DEVICE.banks[-1] = ('Timing', list(CLOCK))
DEVICE.__post_init__()
DEVICE.by_id['manual_bpm'].small = True


class Editor(Patch):
    """An embedded presentation window. The outer patch owns all parameters."""
    WIDTH, HEIGHT = 1020, 620

    def wire(self):
        source = self.add(None, 10, 10, 0, 1, maxclass='inlet', index=1)
        self.split = self.add('route front', 10, 46, 2, 2)
        self.chain(source, self.split, self.add('front', 10, 82, 2, 1, maxclass='message'),
                   self.add('thispatcher', 10, 118, 1, 2))
        self.target = self.add(None, 140, 528, 1, 0, maxclass='outlet', index=1)

    def present(self):
        options = dict(effects=EFFECTS, colours=COLOURS, inks=FACE, presets=list(self.d.bank),
                       defaults={p.id: p.default for p in self.d.params})
        source = ('var OPTIONS = ' + json.dumps(options, ensure_ascii=True) + ';\n'
                  + self.d.read('values.js') + '\n' + self.d.read('editor.js'))
        filename = self.freeze('editor', '.js', source)
        canvas = self.add(None, 140, 82, 1, 1, maxclass='v8ui', filename=filename,
                          w=714, h=434, varname='surface', presentation=1, border=0,
                          presentation_rect=[0, 0, self.WIDTH, self.HEIGHT],
                          parameter_enable=0, embed=0, ignoreclick=0,
                          textfile=dict(filename=filename, flags=0, embed=0, autowatch=1))
        self.line(self.split, 1, canvas)
        self.line(canvas, 0, self.target)

    def colours(self):
        pass

    def root(self):
        return {'patcher': dict(fileversion=1, appversion=APP, classnamespace='box',
                                rect=[100, 100, self.WIDTH, self.HEIGHT],
                                openrect=[100, 100, self.WIDTH, self.HEIGHT],
                                openrectmode=0, openinpresentation=1, bglocked=1,
                                toolbarvisible=0, title='Openata FX Stack',
                                boxes=self.boxes, lines=self.lines)}


class Board(Patch):
    """Only the presentation rectangles move. The control and audio wiring stays fixed."""
    def audio_effect(self):
        super().audio_effect()
        self.logic = self.script('board', 2020, 420, 5)
        self.line(self.device, 0, self.logic)
        # 0 silently writes controls, 1 updates their Gen parameters, 2 and 3 paint.
        self.line(self.logic, 1, self.dsp)
        self.events = self.add("prepend param", 2020, 360)
        self.line(self.events, 0, self.logic)

    def tempo(self):
        # Use builder/device.py's live.path + observer chains. Only tempo
        # and meter need UI updates. Transport tracking stays on the DSP side.
        for i, (prop, param) in enumerate([
            ('tempo', 'tempo'), ('signature_numerator', 'live_num'),
            ('signature_denominator', 'live_den'), ('current_song_time', 'live_beat'),
            ('is_playing', 'live_playing'),
        ]):
            x = 380 + i * 200
            send = self.param_in(param, x, 190)
            self.observe(prop, send, x)
            if i < 3:
                self.line(send, 0, self.events)

    def colours(self):
        # Fixed enamel panels need matching ink on both light and dark hosts.
        pass

    def root(self):
        doc = super().root()
        # Max draws the first background panel in front. Reverse just the
        # panels so the frame sits behind the pedals and control order stays put.
        boxes = doc['patcher']['boxes']
        panels = [b for b in boxes if b['box']['maxclass'] == 'panel']
        doc['patcher']['boxes'] = [
            panels.pop() if b['box']['maxclass'] == 'panel' else b for b in boxes
        ]
        banks = doc['patcher']['parameters']['parameterbanks']
        banks['0']['buttons'] = ['-', *[self.d.by_id[c + '_on'].long for c in LETTERS], '-']
        return doc

    def present(self):
        d = self.d
        self.width, self.height = STRIP + MASTER, 169
        names = [*IDS, 'factory']
        returns = self.add('route ' + ' '.join(names), 1620, 620, len(names) + 1, len(names) + 1, w=790)
        self.line(self.logic, 0, returns)
        shapes = self.add('route a b c d e f master', 1900, 850, 8, 8)
        skins = self.add('route a b c d e f', 2200, 850, 7, 7)
        self.line(self.logic, 2, shapes)
        self.line(self.logic, 3, skins)
        grey, white, mint, stroke = [theme.rgba(c) for c in ('#1D2526', LIGHT, '#A2F4CD', '#889A99')]
        style = dict(textcolor=white, bordercolor=stroke, focusbordercolor=mint)
        button = dict(**style, activebgcolor=grey, activebgoncolor=mint,
                      activetextcolor=white, activetextoncolor=grey)
        self.box_by_name = {}

        def panel(name, rect, colour, radius=4):
            return self.add(None, 2550, 25 * len(self.boxes) % 800, 1, 0, maxclass='panel',
                            presentation_rect=rect, presentation=1, background=1, ignoreclick=1,
                            rounded=radius, mode=0, bgcolor=theme.rgba(colour), varname=name)

        def caption(name, label, rect, colour=LIGHT):
            return self.add(label, 2640, 25 * len(self.boxes) % 800, 1, 0, maxclass='live.comment',
                            presentation_rect=rect, presentation=1, varname=name, fontname=FONT,
                            fontsize=11., fontface=1, textcolor=theme.rgba(colour), textjustification=0)

        def knob(key, rect, param=None):
            p = param or d.by_id[key]
            i = len(self.box_by_name)
            x, y = 260 + 145 * (i % 9), 250 + 102 * (i // 9)
            obj = self.control(p, x, y, rect, 0)
            self.box_by_name[key] = obj
            b = self.boxes[-1]['box']
            b.update(style)
            if p.kind == 'toggle':
                b.update(button)
                b['text'], b['texton'] = ('LOCAL', 'LIVE') if key == 'follow_live' else ('OFF', 'ON')
            elif p.kind == 'choice':
                b.update(activebgcolor=grey, hltcolor=mint, tricolor=white)
            elif p.small:
                b.update(activebgcolor=grey, activeslidercolor=theme.rgba('#39524C'))
            else:
                b.update(activedialcolor=white, activefgdialcolor=stroke, activeneedlecolor=mint)
                if key[:1] in LETTERS and key[1:] in ('_x', '_y', '_mix'):
                    # pedal.js shows role and physical value. Keep the original
                    # Live parameter names and normalized automation underneath.
                    b.update(showname=0, shownumber=0)
            if key == 'order':
                b['presentation'] = 0
            if key == 'factory':
                self.chain(obj, self.add('prepend recall', x, y + 52), self.logic)
            else:
                if not d.in_dsp(key):
                    raise ValueError(f'Control {key} cannot reach the FX Stack DSP')
                send = self.param_in(key, x, y + 52)
                self.line(obj, 0, send)
                self.line(send, 0, self.events)
            if key in names:
                j = names.index(key)
                put = self.add('prepend set', 1620 + 98 * (j % 9), 664 + 28 * (j // 9))
                self.line(returns, j, put)
                self.line(put, 0, obj)

        def illustration(file, i, name, rect):
            view = self.add(None, 330 + 160 * i, 1010, 1, 0, maxclass='v8ui', filename=file,
                            varname=name, presentation=1, presentation_rect=rect, border=0, ignoreclick=1,
                            parameter_enable=0, embed=0, textfile=dict(filename=file, flags=0, embed=0, autowatch=1))
            self.line(shapes, i, view)
            return view

        panel('frame', [0, 0, self.width, self.height], '#101519')
        face_file = self.freeze('pedal', '.js', d.read('values.js') + '\n' + d.read('pedal.js'))
        for i, c in enumerate(LETTERS):
            x = MARGIN + PITCH * i
            kind = DEFAULT[c + '_effect']
            top = panel(c + '_paint', [x, 5, 153, 159], COLOURS[kind], 6)
            panel(c + '_base', [x + 4, 84, 145, 76], '#1D2526')
            label = caption(c + '_letter', c.upper(), [x + 8, 9, 16, 19], FACE[kind])
            swatch = self.add('route tint ink', 1540 + 160 * i, 910, 3, 3)
            self.line(skins, i, swatch)
            for j, (message, obj) in enumerate((('bgfillcolor', top), ('textcolor', label))):
                put = self.add('prepend ' + message, 1540 + 160 * i, 950 + 30 * j)
                self.line(swatch, j, put)
                self.line(put, 0, obj)
            knob(c + '_effect', [x + 26, 9, 121, 19])
            face = illustration(face_file, i, c + '_face', [x + 4, 29, 145, 54])
            snap, pre = self.add('snapshot~ 33', 330 + i * 160, 940, 2, 1, ['float']), self.add('prepend peak', 330 + i * 160, 970)
            self.line(self.dsp, i + 2, snap)
            self.chain(snap, pre, face)
            for j, field in enumerate(('_x', '_y', '_mix')):
                knob(c + field, [x + 5 + 48 * j, 86, 47, 48])
            knob(c + '_on', [x + 52, 137, 49, 20])
            for dx, action, step in [(6, 'Earlier', -1), (103, 'Later', 1)]:
                # Momentary and unbound. Loading a Set cannot replay an arrow.
                action_id = self.add(action, 330 + 160 * i, 1100 + step * 50, 1, 2, ['bang', ''],
                                     maxclass='live.text', texton=action, fontname=FONT, fontsize=10.,
                                     parameter_enable=0, mode=0, presentation=1, presentation_rect=[x + dx, 137, 44, 20],
                                     varname=c + '_' + action.lower(), annotation=f'Move {c.upper()} one step {action.lower()}.',
                                     **button)
                self.chain(action_id, self.add(f'prepend move {c} {step}', 330 + i * 160, 1130 + step * 50), self.logic)
        x = STRIP
        panel('master_base', [x, 5, MASTER - 5, 159], '#1D2526')
        illustration(self.freeze('path', '.js', d.read('path.js')), 6, 'path', [x + 6, 9, 173, 20])
        knob('factory', [x + 6, 31, 173, 18],
             Choice('factory', 'Factory', 'Apply a starting sound. The clock stays as it is. Choosing a sound replaces all six pedal settings.',
                    ('Load a preset', *self.d.bank), short='Preset', hidden=True))
        knob('stack_mix', [x + 6, 51, 59, 48])
        knob('output', [x + 68, 51, 56, 48])
        knob('follow_live', [x + 127, 64, 52, 21])
        caption('clock_title', 'Clock', [x + 127, 50, 52, 13])
        for key, dx, label, width in [('manual_bpm', 6, 'Local BPM', 73), ('manual_num', 82, 'Beats', 47), ('manual_den', 132, 'Unit', 47)]:
            caption(key + '_label', label, [x + dx, 102, width, 13])
            knob(key, [x + dx, 116, width, 19])
        expand = self.add('Expand', 1950, 1510, 1, 2, ['bang', ''], maxclass='live.text',
                          texton='Expand', fontname=FONT, fontsize=12., fontface=1,
                          parameter_enable=0, mode=0, presentation=1,
                          presentation_rect=[x + 6, 139, 123, 20], varname='expand',
                          annotation='Open a larger editor for this FX Stack.', **button)
        # Reserve [1082, 140, 46, 17] for the optional Push display build.
        knob('order', [0, 0, 64, 19])
        objects = [b['box'] for b in self.boxes]
        rects = {b['varname']: b['presentation_rect'] for b in objects if b.get('presentation')
                 and b.get('varname', '')[:2] in {c + '_' for c in LETTERS}}
        program = next(b for b in objects if b['id'] == self.logic)
        program['code'] = 'var RECTS = ' + json.dumps(rects) + ';\n' + program['code']
        self.editor(expand)

    def editor(self, expand):
        # Append wiring after the last real control to keep all original IDs.
        view = Editor(self.d)
        self.files.extend(view.files)
        embedded = self.add('p FX_Stack', 2130, 1540, 1, 1, patcher=view.doc['patcher'],
                            varname='editor')
        self.chain(expand, self.add('expand', 1950, 1540, 2, 1, maxclass='message'), self.logic)
        self.line(self.logic, 4, embedded)
        # User edits go through the ordinary Live knobs. The board's return
        # path only updates the display and cannot replay a gesture.
        keys = [k for k in self.box_by_name if k != 'order']
        send = self.add('route move ' + ' '.join(keys), 2130, 1580, len(keys) + 2, len(keys) + 2, w=980)
        self.chain(embedded, send, self.add('prepend move', 2130, 1620), self.logic)
        for i, key in enumerate(keys, 1):
            self.line(send, i, self.box_by_name[key])
