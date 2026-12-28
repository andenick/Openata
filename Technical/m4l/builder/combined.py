"""Build both original algorithms into one device with private parameters and displays."""
import json
from dataclasses import replace
from textwrap import indent

from . import Choice, Device, Group, Page, container
from .device import Patch

MODES = {
    ('onekey', 'roots'): ('One Key', 'Roots'),
    ('acidline', 'walker'): ('Steps', 'Walk'),
    ('mutate', 'learner'): ('Mutate', 'Learn'),
}
HINTS = {
    'onekey': 'One Key builds chords from single keys. Roots adds bass, drone and latch to played chords. Switching modes releases held notes.',
    'acidline': 'Steps adds accents and slides. Walk follows chord changes and leads into the next root.',
    'mutate': 'Mutate edits a phrase around fixed points. Learn studies the selected notes and limits how much it copies.',
}


class TwoModes(Device):
    def __init__(self, name, first, second):
        self.sources = (first, second)
        self.names = MODES[first.slug, second.slug]
        hint = HINTS[first.slug] + ' Each mode remembers its own settings.'
        params = [Choice('mode', 'Mode', hint, self.names)]
        groups, banks, timing = [], [], []
        macros = ['mode']
        for prefix, title, d in zip(('a_', 'b_'), self.names, self.sources):
            if d.type != first.type or d.engine != 'v8' or d.raw or d.play or d.wiring:
                raise ValueError(f'{d.name} now needs separate wiring')
            # Append new timing controls after BOTH modes. Inserting the first
            # mode's meter here would shift the second mode's automation slots.
            for p in d.params:
                target = timing if p.id == 'meter' else params
                target.append(replace(p, id=prefix+p.id, name=title+' '+p.name))
            for group in d.groups:
                label = group.title if d.tool else title+' '+group.title
                groups.append(type(group)(label, [prefix+i for i in group.params]))
            ordered = [prefix+i for i in d.macros] + [prefix+i for i in d.by_id if i not in d.macros and i != 'meter']
            if d is first:
                macros += ordered[:7]
            banks.append((title, [i for i in ordered if i not in macros]))
        if timing:
            params.extend(timing)
            banks.append(('Timing', [p.id for p in timing]))
        if first.tool:
            if len(first.groups) != len(second.groups) or not all(isinstance(g, Page) for g in groups):
                raise ValueError('The two modes need matching page counts')
            groups.append(Page('Mode', ['mode']))
        else:
            if first.clock or not second.clock:
                raise ValueError('Review clock routing before changing the Chords engines')
            groups.insert(0, Group('Keyboard', ['mode']))
        super().__init__(name=name, type=first.type, family=first.family,
                         summary=hint,
                         params=params, groups=groups, macros=macros, banks=banks,
                         script='combined.js', hero='combined-display.js', folder=first.folder,
                         clock=first.clock or second.clock)

    def script_source(self):
        # Child functions can share names with each other. P, timers, history and the display
        # channel all belong to one closure. Global helpers come from the standard prelude.
        src = ''
        for prefix, d in zip(('a', 'b'), self.sources):
            values = json.dumps({p.id:p.default for p in d.params})
            src += f'var engine_{prefix} = (function () {{\n  var P = {values};\n'
            src += f'  function show(name, list) {{ outlet(1, ["show", "{prefix}_" + name].concat(list)); }}\n'
            src += f'  // Source: devices/{d.slug}/{d.script}\n' + indent(d.script_source(), '  ')
            if self.tool:
                src += '  return { set: function (k, v) { P[k] = v; }, play: function (notes, ctx) { return run(notes, ctx, P); } };\n'
            else:
                stop = 'stop([]);' if d.slug == 'onekey' else 'endAll(CHORD); endAll(BASS); endAll(DRONE);'
                src += '  return { set: function (k, v) { P[k] = v; changed(k, v); }, note: onNote, reset: forget,\n'
                if d.clock:
                    src += '    clock: tick, halt: stopped,\n'
                src += '    release: function () { '+stop+' forget(); } };\n'
            src += '})();\n'
        routes = {prefix+'_'+p.id: [i,p.id] for i,(prefix,d) in enumerate(zip(('a','b'), self.sources)) for p in d.params}
        src += "var paired = "+json.dumps(routes)+";\n"
        src += '''var activeMode = 0;
function changed(id, value) {
  if (id === "mode") {
    if (value !== activeMode) {
      var old = activeMode ? engine_b : engine_a;
      if (old.release) old.release();
      activeMode = value;
    }
  } else {
    var route = paired[id];
    (route[0] ? engine_b : engine_a).set(route[1], value);
  }
}
'''
        if self.tool:
            return src + 'function run(notes, ctx, P) { return (P.mode ? engine_b : engine_a).play(notes, ctx); }\n'
        return src + '''function onNote(key, velocity) { (activeMode ? engine_b : engine_a).note(key, velocity); }
function forget() { engine_a.reset(); engine_b.reset(); }
function tick(beats) { if (activeMode) engine_b.clock(beats); }
function stopped() { if (activeMode) engine_b.halt(); }
'''

    def read(self, name):
        if name != self.hero:
            return super().read(name)
        src = ''
        for prefix, d in zip(('a', 'b'), self.sources):
            src += f'function view_{prefix}(P, V, w, h) {{\n' + indent(d.read(d.hero), '  ') + '  draw(w, h);\n}\n'
        return src + '''function draw(w, h) {
  var prefix = P.mode ? "b_" : "a_";
  function part(obj) {
    var result = {}, k;
    for (k in obj) if (k.slice(0, 2) === prefix) result[k.slice(2)] = obj[k];
    return result;
  }
  (P.mode ? view_b : view_a)(part(P), part(V), w, h);
}
'''

    def javascript(self, kind):
        if kind != 'pager':
            return super().javascript(kind)
        pages = [[prefix+i for i in g.params for prefix in ('', 'label_')] for g in self.groups[:-1]]
        return 'inlets = 1; outlets = 0;\nvar PAGES = '+json.dumps(pages)+''';
var mode = 0, current = 0;
function param(id, value) { mode = value; page.call(this, current); }
function page(value) {
  current = value;
  var visible = current + mode * PAGES.length / 2;
  for (var i = 0; i < PAGES.length; i++) for (var j = 0; j < PAGES[i].length; j++) {
    var control = this.patcher.getnamed(PAGES[i][j]);
    if (control) control.hidden = i === visible ? 0 : 1;
  }
}
'''

    def build(self):
        patch = PairedPatch(self)
        return patch.doc, container.pack(container.KINDS[self.type], self.name, patch.doc, patch.files)


class PairedPatch(Patch):
    def present(self):
        super().present()
        boxes = [b['box'] for b in self.boxes]
        named = {b.get('varname'): b for b in boxes}
        if not self.d.tool:
            # Use the full two-column card for the mode menu.
            named['mode']['presentation_rect'][2] = 96
            named['label_mode']['presentation_rect'][2] = 98
            return
        # Keep the mode menu visible on every page beside a single row of numbered tabs.
        tab, mode = named['page'], named['mode']
        x,y,w,h = tab['presentation_rect']
        mode.update(hidden=0, presentation_rect=[x,y,62,h])
        named['label_mode']['presentation'] = 0
        tab['presentation_rect'] = [x+66,y,w-66,h]
        count = len(self.d.sources[0].groups)
        labels = [str(i+1) for i in range(count)]
        hint = 'Choose a page of controls in the selected mode. ' + ' '.join(
            title+' pages in order are '+', '.join(g.title for g in d.groups)+'.'
            for title,d in zip(self.d.names,self.d.sources))
        tab['annotation'] = hint
        tab['saved_attribute_attributes']['valueof'].update(parameter_enum=labels, parameter_mmax=count-1, parameter_info=hint)
        message = next(b for b in boxes if b.get('text') == 'prepend param mode')
        self.line(message['id'], 0, named['pager']['id'])
