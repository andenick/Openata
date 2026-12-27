import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Script, Dict, Clock, Canvas } from './script.mjs'
import { Patch } from './patch.mjs'
import { open, boxes } from './amxd.mjs'
import { check, parse } from '../genexpr/genexpr.mjs'

const box = (id, cls, text, i, o, x, more = {}) => ({ box: { id, maxclass: cls, text, numinlets: i, numoutlets: o, patching_rect: [x, 0, 50, 20], ...more } })
const line = (a, ao, b, bi = 0) => ({ patchline: { source: [a, ao], destination: [b, bi] } })
const tool = (code, extra = [], lines = [line('js', 0, 'out')]) => new Patch({ files: {}, doc: { patcher: { boxes: [box('in', 'newobj', 'live.miditool.in', 1, 2, 0), box('out', 'newobj', 'live.miditool.out', 1, 0, 0), box('m', 'message', 'notes $2', 2, 1, 0), box('js', 'v8.codebox', undefined, 1, 1, 0, { code, varname: 'script' }), ...extra], lines: [line('in', 0, 'm'), line('m', 0, 'js'), ...lines] } } })
const echo = 'function notes(d) { outlet(0, "dictionary", d); }'

test('a reply inside the call chain is accepted', () => assert.equal(tool(echo).apply([{ pitch: 60, start_time: 0, duration: 1 }]).length, 1))
test('a late reply is reported, as Live would', () => { const p = tool('var held, t = new Task(function () { outlet(0, "dictionary", held); }); function notes(d) { held = d; t.schedule(1); }'); assert.throws(() => p.apply(), /did not receive/); p.log = []; p.clock.advance(5); assert.match(p.log[0], /asynchronously/) })
test('no reply, a double reply and a non-dictionary are reported', () => {
  assert.throws(() => tool('function notes() {}').apply(), /did not receive/); assert.throws(() => tool('function notes(d) { outlet(0, "dictionary", d); outlet(0, "dictionary", d); }').apply(), /more than one/); assert.throws(() => tool('function notes() { outlet(0, 1); }').apply(), /not a dictionary/)
})
test('one outlet to several targets fires right to left; trigger fires right to left', () => {
  const got = [], code = n => ({ code: `outlets = 0; function anything(a) { got.push("${n}"); } function msg_int(a) { got.push("${n}"); } function bang() { got.push("${n}"); }`, varname: n })
  const p = new Patch({ files: {}, doc: { patcher: { boxes: [box('s', 'message', '1', 2, 1, 0), box('l', 'v8.codebox', undefined, 1, 0, 10, code('left')), box('r', 'v8.codebox', undefined, 1, 0, 200, code('right')), box('t', 'newobj', 't b i', 1, 2, 100)], lines: [line('s', 0, 'l'), line('s', 0, 'r'), line('s', 0, 't'), line('t', 0, 'l'), line('t', 1, 'r')] } } })
  for (const n of p.nodes.values()) if (n.script) n.script.g.got = got
  p.nodes.get('s').in(['bang'], 0); assert.deepEqual(got, ['right', 'right', 'left', 'left'])
})
test('scripts: undefined, NaN, missing functions and missing outlets are errors', () => {
  const go = (code, m = ['bang']) => () => new Script(code).receive(m)
  assert.throws(go('function bang() { outlet(0, undefined); }'), /only numbers/); assert.throws(go('function bang() { outlet(0, 0 / 0); }'), /not finite/); assert.throws(go('function bang() { outlet(1, 1); }'), /does not exist/); assert.throws(go('', ['foo', 1]), /no function "foo"/)
})
test('Dict, Task and LiveAPI mocks behave as documented', () => {
  const d = new Dict('x'); d.parse('{"a": {"b": 2}}'); assert.equal(d.get('a::b'), 2); assert.equal(new Dict('x').stringify(), '{"a":{"b":2}}')
  const clock = new Clock(), out = [], s = new Script('var n = 0, t = new Task(function () { outlet(0, ++n); }); t.interval = 10; function bang() { t.repeat(3); } function tempo() { outlet(0, new LiveAPI("live_set").get("tempo")); }', (o, a) => out.push(...a), { clock, live: { live_set: { tempo: 93 } } })
  s.receive(['bang']); clock.advance(100); assert.deepEqual(out, [1, 2, 3]); s.receive(['tempo']); assert.equal(out[3], 93)
})
test('drawing with NaN fails', () => assert.throws(() => new Canvas(10, 10).rectangle(0, 0, NaN, 1), /drawing with NaN/))
test('all parameters reach what they control, in every built device', () => {
  for (const { slug } of JSON.parse(process.env.CT_SLUGS ?? '[{"slug":"ebb"},{"slug":"spokes"},{"slug":"pocket"}]')) {
    const p = new Patch(slug), dsp = p.dsp ?? p.poly?.voices[0].dsp, seen = {}
    if (dsp) for (const d of p.poly ? p.poly.voices.map(v => v.dsp) : [dsp]) { const set = d.set; d.set = (n, v) => { seen[n] = v; set(n, v) } }
    for (const [id, q] of Object.entries(p.params)) { const hi = q.spec.parameter_mmax ?? 127; p.set(id, hi); p.clock.advance(50); const js = [...p.nodes.values()].filter(n => n.script?.g.P && id in n.script.g.P && n.script.g.P[id] === hi).length; assert.ok(id === 'page' || seen[id] === hi || js > 0, `${slug}: ${id} reaches nothing`) }
    assert.deepEqual(p.errors(), [])
  }
})
test('checking the shipped GenExpr again from the .amxd finds nothing', () => {
  const g = boxes(open('ebb').doc.patcher).find(b => b.varname === 'dsp'); assert.deepEqual(check(parse(boxes(g.patcher).find(b => b.maxclass === 'codebox').code)).errors, [])
})
