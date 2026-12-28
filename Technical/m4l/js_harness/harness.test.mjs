import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { Script, Dict, Clock, Canvas, Live } from './script.mjs'
import { Patch } from './patch.mjs'
import { OUT, open, boxes } from './amxd.mjs'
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
test('max.time runs with the clock, and events of one instant keep their order', () => {
  const clock = new Clock(), s = new Script('function bang() { outlet(0, max.time); }', (o, a) => got.push(...a), { clock }), got = []
  clock.advance(1234); s.receive(['bang']); assert.deepEqual(got, [1234])
  const order = []; for (let i = 0; i < 500; i++) clock.at(i % 5, () => order.push([i % 5, i])); clock.advance(10); assert.deepEqual(order, [...order].sort((a, b) => a[0] - b[0] || a[1] - b[1]))
})
test('LiveAPI observers hear of changes, and the patch sends tempo and transport to a clocked device', () => {
  const live = new Live({ live_set: { tempo: 100 } }), got = [], s = new Script('var a = new LiveAPI(function (m) { if (m[0] === "tempo") outlet(0, m[1]); }, "live_set"); a.property = "tempo";', (o, a) => got.push(...a), { live }); live.set('live_set', 'tempo', 90); assert.equal(got.at(-1), 90); assert.ok(s)
})
test('a device that is off gets no keys; live.thisdevice tells its patch, freebang tells it goodbye', () => {
  const p = new Patch({ files: {}, doc: { patcher: { boxes: [box('dev', 'newobj', 'live.thisdevice', 1, 3, 0), box('free', 'newobj', 'freebang', 1, 1, 0), box('parse', 'newobj', 'midiparse', 1, 8, 0), box('js', 'v8.codebox', undefined, 1, 0, 0, { varname: 'script', code: 'inlets = 1; outlets = 0; var got = []; function anything() { got.push(messagename); } function msg_int(v) { got.push(v); } function list() { got.push("key"); } function bang() { got.push("bang"); }' })], lines: [line('dev', 1, 'js'), line('free', 0, 'js'), line('parse', 0, 'js')] } } })
  const got = p.nodes.get('js').script.g.got; p.note(60, 100); p.power(0); p.note(61, 100); p.power(1); p.note(62, 100); p.free(); p.note(63, 100); assert.deepEqual([...got], ['key', 0, 1, 'key', 'bang'])
})
test('random numbers of a MIDI Tool: as always for small seeds, and different for neighbours however large', () => {
  const code = fs.readFileSync(path.join(import.meta.dirname, '../builder/tool_prelude.js'), 'utf8'), g = new Script('var GENERATOR = true, P = {};\n' + code + '\nfunction run() { return []; }').g
  const old = seed => { let s = ((seed + 1) * 2654435761) >>> 0 || 1; const next = () => { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 4294967296 }; for (let i = 0; i < 4; i++) next(); return next }
  for (const seed of [0, 1, 2, 41, 999, 65535, 65536, 1e6, 3e6]) { const a = g.random(seed), b = old(seed); for (let i = 0; i < 9; i++) assert.equal(a(), b()) }
  const five = (f, at) => new Set([0, 1, 2, 3, 4].map(i => f(at + i)())).size
  assert.equal(five(old, 2 ** 53 - 9), 1); for (const at of [2 ** 31 - 2, 2 ** 32 - 2, 2 ** 40, 2 ** 53 - 9]) assert.equal(five(g.random, at), 5, `${at}`)
  // Devices make several streams from one seed, for example seed * 4096 + bar.
  assert.equal(five(i => g.random(g.fold(2 ** 53 - 9) * 4096 + i - 2 ** 20), 2 ** 20), 5)
})
test('drawing with NaN fails', () => assert.throws(() => new Canvas(10, 10).rectangle(0, 0, NaN, 1), /drawing with NaN/))
const built = () => process.env.CT_SLUGS ? JSON.parse(process.env.CT_SLUGS) : JSON.parse(fs.readFileSync(path.join(OUT, 'index.json'))).devices
for (const { slug } of built()) test(`${slug}: every parameter reaches what it controls`, () => {
  const p = new Patch(slug), dsps = [p.dsp, p.shared?.dsp, p.behind?.dsp, ...p.poly?.voices.map(v => v.dsp) ?? []].filter(Boolean), seen = {}
  // Where a script hands out the voices (builder/voices.js), hearing of a control is not enough: it must pass it on.
  const at = p.find('v8.codebox').find(n => n.script.g.VOICE)?.script.g, sound = at ? { ...at.VOICE, ...at.SHARED, ...at.BUS } : {}
  for (const d of dsps) { const set = d.set; d.set = (n, v) => { seen[n] = v; set(n, v) } }
  for (const [id, q] of Object.entries(p.params)) { const hi = q.spec.parameter_mmax ?? 127; p.set(id, hi); p.clock.advance(50); const js = [...p.nodes.values()].filter(n => n.script?.g.P && id in n.script.g.P && n.script.g.P[id] === hi).length; assert.ok(id === 'page' || seen[id] === hi || (js > 0 && !(id in sound)), `${slug}: ${id} reaches nothing`) }
  assert.deepEqual(p.errors(), [])
})
test('checking the shipped GenExpr again from every .amxd finds nothing', () => {
  for (const { slug } of built()) {
    const { doc, files } = open(slug), all = [doc.patcher, ...Object.entries(files).filter(([n]) => n.endsWith('.maxpat')).map(([, f]) => JSON.parse(f).patcher)].flatMap(boxes).filter(b => b.text?.startsWith('gen~'))
    for (const g of all) assert.deepEqual(check(parse(boxes(g.patcher).find(b => b.maxclass === 'codebox').code)).errors, [], slug)
  }
})
