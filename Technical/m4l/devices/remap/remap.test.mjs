import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
const cpu = () => { const c = process.cpuUsage(); return (c.user + c.system) / 1000 }        // ms of work, so that a busy computer does not matter

const note = (pitch, start_time, duration = 0.5, more = {}) => ({ pitch, start_time, duration, velocity: 90, mute: 0, ...more })
const line = (l, step = 0.5) => l.map((p, i) => ({ note_id: i + 1, ...note(p, i * step, step) }))
const go = (notes, set = {}, ctx = {}) => { const p = new Patch('remap'); for (const [k, v] of Object.entries(set)) p.set(k, v); const out = p.apply(notes, ctx); return { p, out, pitches: [...out].sort((a, b) => a.start_time - b.start_time || a.pitch - b.pitch).map(n => n.pitch), keys: p.hero.g.V.keys } }
const items = id => new Patch('remap').params[id].spec.parameter_enum
const FROM = items('from_scale'), TO = items('to_scale'), from = s => FROM.indexOf(s), to = s => TO.indexOf(s), ROOT = items('from_root')
const S = { Major: [0, 2, 4, 5, 7, 9, 11], Minor: [0, 2, 3, 5, 7, 8, 10], Dorian: [0, 2, 3, 5, 7, 9, 10], Phrygian: [0, 1, 3, 5, 7, 8, 10], Lydian: [0, 2, 4, 6, 7, 9, 11], Mixolydian: [0, 2, 4, 5, 7, 9, 10], Locrian: [0, 1, 3, 5, 6, 8, 10], 'Harm. Minor': [0, 2, 3, 5, 7, 8, 11], 'Mel. Minor': [0, 2, 3, 5, 7, 9, 11], 'Major Penta': [0, 2, 4, 7, 9], 'Minor Penta': [0, 3, 5, 7, 10], Blues: [0, 3, 5, 6, 7, 10], 'Whole Tone': [0, 2, 4, 6, 8, 10], Diminished: [0, 2, 3, 5, 6, 8, 9, 11] }
const run = (scale, root = 60, octaves = 1) => [...Array(octaves)].flatMap((_, o) => S[scale].map(v => root + v + 12 * o)).concat(root + 12 * octaves)
const every = Array.from({ length: 37 }, (_, i) => 42 + i)
const live = (root, ...i) => ({ scale: { scale_mode: 1, root_note: root, scale_intervals: i } })

test('at the default a C major tune turns C minor and a minor tune turns major', () => {
  const ode = [64, 64, 65, 67, 69, 71, 72, 65, 64, 62, 60, 60, 62, 64, 64, 62, 62, 60], sad = ode.map(v => ({ 64: 63, 69: 68, 71: 70 })[v] ?? v)
  assert.deepEqual(go(line(ode)).pitches, sad); assert.deepEqual(go(line(ode)).keys.slice(0, 4), [0, 0, 0, 1]); assert.deepEqual(go(line(sad)).pitches, ode)
  assert.deepEqual(go(line([57, 60, 64, 62, 59, 56, 57])).pitches, [57, 61, 64, 62, 59, 56, 57], 'the raised seventh of A minor stays a leading note')
})
test('the scale tables are the textbook ones, each scale onto each other of the same size, degree by degree', () => {
  for (const a in S) for (const b in S) if (S[a].length === S[b].length) assert.deepEqual(go(line(run(a)), { from_scale: from(a), to_scale: to(b) }).pitches, run(b), `${a} to ${b}`)
})
test('the same scale and root change no note, inside or outside the scale', () => { for (const a in S) for (const rule of [0, 1]) assert.deepEqual(go(line(every), { from_scale: from(a), to_scale: to(a), rule }).pitches, every, a) })
test('there and back again gives the tune that was, in every key', () => {
  for (let r = 0; r < 12; r++) for (const [a, b] of [['Major', 'Phrygian'], ['Dorian', 'Harm. Minor'], ['Major Penta', 'Minor Penta']]) {
    const x = run(a, 48 + r, 2), y = go(line(x), { from_scale: from(a), from_root: r, to_scale: to(b), to_root: 1 + (r + 5) % 12 }); assert.deepEqual(y.pitches.map(v => (v - 5 - r + 120) % 12), run(b, 0, 2).map(v => v % 12)); assert.deepEqual(go(line(y.pitches), { from_scale: from(b), from_root: (r + 5) % 12, to_scale: to(a), to_root: 1 + r }).pitches, x)
  }
})
const shared = new Patch('remap')
test('the tune never turns around: higher notes stay higher or equal, for all pairs, rules and ways to treat outside notes', () => {
  for (const a in S) for (const b in S) for (const rule of [0, 1]) for (const between of [0, 1]) { for (const [k, v] of Object.entries({ from_scale: from(a), to_scale: to(b), rule, between })) shared.set(k, v); const y = [...shared.apply(line(every))].sort((p, q) => p.start_time - q.start_time).map(n => n.pitch); y.forEach((v, i) => assert.ok(!i || v >= y[i - 1], `${a} to ${b}: ${y}`)); if (between) for (const v of y) assert.ok(S[b].includes(v % 12), `${a} to ${b}`) }
})
test('different sizes: Degree keeps root and fifth, Step keeps a run a run', () => {
  assert.deepEqual(go(line(run('Major Penta')), { from_scale: from('Major Penta'), to_scale: to('Minor') }).pitches, [60, 62, 63, 67, 68, 72]); assert.deepEqual(go(line(run('Major')), { from_scale: from('Major'), to_scale: to('Minor Penta') }).pitches, [60, 63, 63, 65, 67, 70, 70, 72])
  assert.deepEqual(go(line(run('Major')), { from_scale: from('Major'), to_scale: to('Minor Penta'), rule: 1 }).pitches, [60, 63, 65, 67, 70, 72, 75, 77]); assert.deepEqual(go(line(run('Major Penta')), { from_scale: from('Major Penta'), to_scale: to('Major'), rule: 1 }).pitches, [60, 62, 64, 65, 67, 69])
})
test('fewer to more degrees: no other rising choice moves the notes less', () => {
  for (const a in S) for (const b in S) if (S[a].length < S[b].length) { const y = go(line(S[a].map(v => 60 + v)), { from_scale: from(a), to_scale: to(b) }).pitches.map(v => v - 60), cost = l => l.reduce((s, v, i) => s + Math.abs(v - S[a][i]), 0); let best = Infinity; const pick = (k, l) => { if (l.length === S[a].length) { best = Math.min(best, cost(l)); return } for (let j = k; j < S[b].length; j++) pick(j + 1, [...l, S[b][j]]) }; pick(1, [0]); assert.equal(cost(y), best, `${a} to ${b}`); assert.equal(new Set(y).size, y.length) }
})
test('outside notes: Follow stays between its neighbours, Snap takes the nearer, Mute silences', () => {
  const x = line([60, 61, 62, 66, 67, 68, 69]), set = { from_scale: from('Major'), to_scale: to('Minor') }
  assert.deepEqual(go(x, set).pitches, [60, 61, 62, 66, 67, 67, 68]); assert.deepEqual(go(x, { ...set, between: 1 }).pitches, [60, 60, 62, 65, 67, 67, 68]); const m = go(x, { ...set, between: 2 }); assert.deepEqual(m.out.filter(n => n.mute).map(n => n.pitch), [61, 66, 68])
  const wide = { from_scale: from('Harm. Minor'), to_scale: to('Major') }; assert.deepEqual(go(line([68, 69, 70, 71]), wide).pitches, [69, 70, 70, 71], 'three semitones squeezed into two'); assert.deepEqual(go(line([68, 69, 70, 71]), { ...wide, between: 1 }).pitches, [69, 69, 71, 71])
})
test('Direction and To Root: every root change lands on the root, by at most six semitones, or up, or down', () => {
  for (let r = 1; r < 12; r++) for (const way of [0, 1, 2]) { const y = go(line([60, 64, 67]), { from_scale: from('Major'), to_scale: to('Major'), to_root: r + 1, way }).pitches, d = y[0] - 60; assert.deepEqual(y, [60 + d, 64 + d, 67 + d]); assert.equal((d + 12) % 12, r); assert.ok([Math.abs(d) <= 6, d > 0, d < 0][way], `${r} ${way} ${d}`) }
  assert.deepEqual(go(line([60, 64, 67]), { from_scale: from('Major'), to_scale: to('Major'), way: 2 }).pitches, [60, 64, 67], 'no root change, no move')
})
test('Live as target follows the clip; while its scale is off nothing changes and the display says so', () => {
  const x = line([60, 62, 64, 65, 67, 69, 71]); assert.deepEqual(go(x, { to_scale: 1 }, live(2, 0, 1, 4, 5, 7, 8, 11)).pitches, [62, 63, 66, 67, 69, 70, 73]); const off = go(x, { to_scale: 1 }); assert.deepEqual(off.pitches, [60, 62, 64, 65, 67, 69, 71]); assert.match(off.p.hero.paint(), /scale is off/); assert.deepEqual(go(x, { from_scale: 1, to_scale: to('Minor') }, live(0, ...S.Major)).pitches, run('Minor').slice(0, 7))
})
test('Leave First keeps the opening beats', () => assert.deepEqual(go(line([60, 64, 67, 64, 60, 64, 67, 64]), { leave: 2 }).pitches, [60, 64, 67, 64, 60, 63, 67, 63]))
test('Guess names the key of a cadence in all 24 keys', () => {
  for (let r = 0; r < 12; r++) for (const m of [0, 1]) { const tri = (d, i, major) => [0, major ? 4 : 3, 7].map(v => note(48 + r + d + v, i, 1)), x = [tri(0, 0, !m), tri(5, 1, !m), tri(7, 2, true), tri(0, 3, !m)].flat(); const k = go(x).keys; assert.deepEqual([k[0], k[1]], [r, m], `${ROOT[r]} ${m}`) }
})
test('Guess finds the tonic of eleven traditional tunes', () => {
  // semitones above the tonic, and beats
  const tunes = { 'Ode to Joy': [0, '4 1 4 1 5 1 7 1 7 1 5 1 4 1 2 1 0 1 0 1 2 1 4 1 4 1.5 2 .5 2 2 4 1 4 1 5 1 7 1 7 1 5 1 4 1 2 1 0 1 0 1 2 1 4 1 2 1.5 0 .5 0 2'], Twinkle: [0, '0 1 0 1 7 1 7 1 9 1 9 1 7 2 5 1 5 1 4 1 4 1 2 1 2 1 0 2'], 'Frere Jacques': [0, '0 1 2 1 4 1 0 1 0 1 2 1 4 1 0 1 4 1 5 1 7 2 4 1 5 1 7 2'], Saints: [0, '0 1 4 1 5 1 7 5 0 1 4 1 5 1 7 5 0 1 4 1 5 1 7 2 4 2 0 2 4 2 2 4'], 'Amazing Grace': [0, '-5 1 0 2 4 .5 0 .5 4 2 2 1 0 2 -3 1 -5 2 -5 1 0 2 4 .5 0 .5 4 2 2 1 7 5'], 'Auld Lang Syne': [0, '-5 1 0 1.5 0 .5 0 1 4 1 2 1.5 0 .5 2 1 4 1 0 1.5 0 .5 4 1 7 1 9 3'], 'God Rest Ye': [1, '0 1 0 1 7 1 7 1 5 1 3 1 2 1 0 1 -2 1 0 1 2 1 3 1 5 1 7 3'], Greensleeves: [1, '0 1 3 2 5 1 7 1.5 8 .5 7 1 5 2 2 1 -2 1.5 0 .5 2 1 3 2 0 1 0 1.5 -1 .5 0 1 2 2 -1 1 -5 2'], 'Volga Boatmen': [1, '3 1 0 1 5 1 0 2 3 1 0 1 5 1 0 2'], Korobeiniki: [1, '7 2 2 1 3 1 5 2 3 1 2 1 0 2 0 1 3 1 7 2 5 1 3 1 2 3 3 1 5 2 7 2 3 2 0 2 0 2'], 'a minor scale': [1, '0 1 2 1 3 1 5 1 7 1 8 1 7 1 5 1 3 1 2 1 0 2'] }
  for (const [name, [m, s]] of Object.entries(tunes)) { const v = s.split(' ').map(Number); let t = 0; const x = []; for (let i = 0; i < v.length; i += 2) { x.push(note(64 + v[i], t, v[i + 1])); t += v[i + 1] } assert.deepEqual(go(x).keys.slice(0, 2), [4, m], name) }
})
test('Guess: the same seven notes are C major if they end on C and A minor if they end on A', () => { assert.deepEqual(go(line([64, 65, 67, 62, 71, 69, 60])).keys.slice(0, 2), [0, 0]); assert.deepEqual(go(line([64, 65, 67, 62, 71, 60, 69])).keys.slice(0, 2), [9, 1]) })
test('at the ends of the keyboard notes fold by octaves and keep their letter', () => { const y = go(line([0, 1, 126, 127]), { from_scale: from('Major'), to_scale: to('Major'), to_root: 7 }).pitches, z = go(line([0, 1, 126, 127]), { from_scale: from('Major'), to_scale: to('Major'), to_root: 8 }).pitches; assert.deepEqual(y, [6, 7, 120, 121]); assert.deepEqual(z, [7, 8, 121, 122]) })
test('chord notes that merge leave one note, with the longer length; the same pitch never overlaps itself', () => {
  const y = go([note(62, 0, 1), note(64, 0, 2, { velocity: 60 }), note(64, 1.5, 1), note(64, 4, 1)], { from_scale: from('Major'), to_scale: to('Minor Penta') }).out; assert.deepEqual(y.map(n => [n.pitch, n.duration]), [[63, 1.5], [63, 1], [63, 1]])
})
test('muted notes, ids and touch pass; the input is not changed', () => { const x = line([60, 64, 67, 71]); x[1].mute = 1; const copy = JSON.stringify(x), y = go(x, { from_scale: from('Major') }).out; assert.equal(JSON.stringify(x), copy); assert.deepEqual(y.map(n => n.pitch), [60, 64, 67, 70]); assert.deepEqual(y.map(n => [n.note_id, n.velocity]), [[1, 90], [2, 90], [3, 90], [4, 90]]) })
test('no notes, one note, 2,000 notes, the whole keyboard and every control at both ends give legal notes', () => {
  assert.deepEqual(go([]).out, []); assert.equal(go(line([60])).out.length, 1); const all = line(Array.from({ length: 128 }, (_, i) => i), 0.25)
  for (const id of Object.keys(new Patch('remap').params)) if (id !== 'page') for (const v of [-1e9, 1e9]) { const y = go(all, { from_scale: 2, to_scale: 11, [id]: v }); assert.equal(y.out.length, 128); for (const n of y.out) assert.ok(n.pitch >= 0 && n.pitch <= 127 && n.duration > 0) }
  const p = new Patch('remap'), x = line(Array.from({ length: 2000 }, (_, i) => 40 + i * 7 % 40), 0.05), ms = Math.min(...[1, 2, 3].map(() => { const t = cpu(); p.apply(x); return cpu() - t })); assert.ok(ms < 300, `${ms} ms`)
})
test('the display names both scales and their notes, and its letters never touch', () => {
  assert.match(new Patch('remap').hero.paint(), /Major to Minor/)
  for (const a in S) for (const b in S) { const r = go(line([61, 65, 68]), { from_scale: from(a), from_root: 1, to_scale: to(b), to_root: 7 }), svg = r.p.hero.paint(), t = [...svg.matchAll(/<text x="([\d.-]+)" y="([\d.]+)"[^>]*>([^<]*)</g)].map(m => [+m[1], +m[2], m[3]]); assert.equal(t.at(-1)[2], `${a} to ${b}`); assert.ok(r.p.hero.canvas.text_measure(t.at(-1)[2])[0] < 136)
    for (const y of new Set(t.map(q => q[1]))) { const row = t.filter(q => q[1] === y).sort((p, q) => p[0] - q[0]); row.forEach((q, i) => { const w = r.p.hero.canvas.text_measure(q[2])[0]; assert.ok(q[0] > 0 && q[0] + w < 144, `${a} ${b} ${q}`); if (row[i + 1]) assert.ok(q[0] + w <= row[i + 1][0] - 1.6, `${a} to ${b}: ${q[2]} touches ${row[i + 1][2]}`) }) } }
})
