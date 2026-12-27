import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const mod = (a, n) => ((a % n) + n) % n, sum = l => l.reduce((a, b) => a + b, 0), mean = l => sum(l) / l.length
const over = (beats, more = {}, start = 0) => ({ clip: { time_selection_start: start, time_selection_end: start + beats }, ...more })
const scale = (root_note, scale_intervals) => ({ scale: { scale_mode: 1, root_note, scale_intervals } })
const make = o => { const p = new Patch('hook'); for (const [k, v] of Object.entries(o)) p.set(k, v); return p }
/** Runs `count` seeds over four bars and calls f(parts of one bar each, all notes, seed). Times inside a part start at 0. */
const each = (o, f, count = 60, beats = 16, more = {}) => { const p = make(o); for (let s = 1; s <= count; s++) { p.set('seed', s); const n = p.apply([], over(beats, more)); f(cut(n, beats / 4), n, s) } }
const cut = (notes, size) => { const parts = []; for (const n of notes) (parts[Math.floor(n.start_time / size + 1e-6)] ??= []).push([+(n.start_time % size).toFixed(6), +n.duration.toFixed(6), n.pitch, n.velocity]); return Array.from(parts, x => x ?? []) }
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b), pitches = part => part.map(n => n[2]), MAJOR = [0, 2, 4, 5, 7, 9, 11]

test('the same letter is the same music, in every form and for every seed', () => {
  const letters = ['ABAC', 'AAAB', 'AABA', 'ABAB']
  letters.forEach((form, f) => each({ form: f }, (parts, _, s) => {
    for (let i = 0; i < 4; i++) for (let j = 0; j < i; j++) { const twin = form[i] === form[j] && !(form === 'AABA' && i === 3); assert.equal(same(parts[i], parts[j]), twin, `${form} seed ${s}: parts ${j} and ${i}`) }
    if (form === 'AABA') { const a = parts[0], z = parts[3]; assert.deepEqual(z.map(n => n[0]), a.map(n => n[0])); assert.ok(pitches(z).slice(0, -2).every((x, i) => x === pitches(a)[i])) }
  }))
})
test('the question ends open and the answer ends at home', () => {
  each({}, (parts, _, s) => {
    const ask = mod(parts[1].at(-1)[2], 12), answer = mod(parts[3].at(-1)[2], 12); assert.ok([2, 7, 11].includes(ask), `seed ${s} asks on ${ask}`); assert.equal(answer, 0, `seed ${s}`)
    assert.deepEqual(parts[1].map(n => n[0]), parts[3].map(n => n[0]), 'the answer keeps the rhythm of the question'); const q = pitches(parts[1]), a = pitches(parts[3]); assert.ok(q.slice(0, -2).every((x, i) => x === a[i]), 'and its opening')
  }, 127)
  for (const range of [1, 2, 3]) for (const centre of [36, 61, 65, 71, 96]) each({ range, centre }, (_, n) => assert.equal(mod(n.at(-1).pitch, 12), 0, `a range of ${range} around ${centre} still reaches home`), 8)
  for (const [ending, pcs] of [[1, [4]], [2, [7]]]) each({ ending }, parts => assert.ok(pcs.includes(mod(parts[3].at(-1)[2], 12))))
  for (const form of [0, 1, 2, 3]) for (const unit of [0, 1, 2, 3]) for (const beats of [4, 12, 16, 20, 40]) each({ form, unit }, (_, n, s) => assert.equal(mod(n.at(-1).pitch, 12), 0, `form ${form}, unit ${unit}, ${beats} beats, seed ${s}`), 6, beats)
})
test('the last note is reached by step', () => { each({ leaps: 100, range: 14 }, parts => { for (const p of [parts[1], parts[3]]) if (p.length > 2) assert.ok(Math.abs(p.at(-1)[2] - p.at(-2)[2]) <= 4, `${pitches(p)}`) }) })
test('Contrast: at 0 B is A with another ending, and the distance grows with the control', () => {
  each({ contrast: 0, space: 0, offbeat: 70 }, (parts, _, s) => { const [a, b] = parts, n = b.length; assert.deepEqual(b.map(x => x[0]), a.map(x => x[0]).slice(0, n), `seed ${s}`); assert.deepEqual(pitches(b).slice(0, n - 2), pitches(a).slice(0, n - 2)) })
  const far = contrast => { const d = []; each({ contrast, space: 0 }, ([a, b]) => { const B = new Map(b.map(n => [n[0], n[2]])); d.push(mean(a.map(n => B.has(n[0]) ? Math.min(4, Math.abs(B.get(n[0]) - n[2])) : 4))) }, 127); return mean(d) }
  const d = [0, 35, 70, 100].map(far); d.forEach((v, i) => { if (i) assert.ok(v > d[i - 1] + 0.1, `${d}`) })
})
test('Notes sets how many places are filled', () => {
  for (const [density, step, count] of [[50, 1, 4], [100, 1, 8], [25, 3, 4], [50, 2, 6], [5, 1, 1]]) each({ density, step }, (parts, _, s) => assert.equal(parts[0].length, count, `${density} % seed ${s}`), 20)
})
test('Contour: each shape has the direction its name says', () => {
  const third = contour => { const t = [[], [], []]; each({ contour, density: 100, range: 7, leaps: 50 }, parts => { const p = pitches(parts[0]); t[0].push(mean(p.slice(0, 2))); t[1].push(mean(p.slice(3, 5))); t[2].push(mean(p.slice(6))) }, 127); return t.map(mean) }
  let [a, b, c] = third(0); assert.ok(b > a + 2 && b > c + 2, `arch ${[a, b, c]}`);[a, b, c] = third(1); assert.ok(b < a - 2 && b < c - 2, `valley ${[a, b, c]}`);[a, b, c] = third(2); assert.ok(a + 1.5 < b && b + 1.5 < c, `rise ${[a, b, c]}`);[a, b, c] = third(3); assert.ok(a - 1.5 > b && b - 1.5 > c, `fall ${[a, b, c]}`)
  const quarter = []; each({ contour: 4, density: 100, range: 7, leaps: 50 }, parts => { const p = pitches(parts[0]); quarter.push(p[2] - p[6]) }, 127); assert.ok(mean(quarter) > 2, `wave ${mean(quarter)}`)
})
test('Range is never exceeded and sits around the centre', () => {
  for (const [range, semis] of [[1, 2], [3, 6], [7, 12], [14, 24]]) for (const centre of [48, 69, 90]) { let lo = 999, hi = 0; each({ range, centre, leaps: 100 }, (_, n) => n.forEach(x => { lo = Math.min(lo, x.pitch); hi = Math.max(hi, x.pitch) }), 40); assert.ok(hi - lo <= semis + 1 && lo <= centre + 1 && hi >= centre - 7, `range ${range} at ${centre}: ${lo} to ${hi}`) }
})
test('Leaps: 0 is mostly steps, 100 jumps, and a jump usually turns back', () => {
  const moves = leaps => { const m = []; let jumps = 0, back = 0; each({ leaps, density: 100, range: 10, step: 3 }, parts => { const p = pitches(parts[0]).map(x => MAJOR.indexOf(mod(x, 12)) + 7 * Math.floor(x / 12)), d = p.slice(1).map((x, i) => x - p[i]); m.push(...d.map(Math.abs)); d.forEach((x, i) => { if (i && Math.abs(d[i - 1]) > 2 && x) { jumps++; if (x * d[i - 1] < 0) back++ } }) }); return [mean(m), m.filter(x => x > 2).length / m.length, back / jumps] }
  const [size, share] = moves(0), [big, wide, back] = moves(100); assert.ok(size < 1.1 && share < 0.02, `${size}, ${share}`); assert.ok(big > 1.6 * size && wide > 0.2, `${big}, ${wide}`); assert.ok(back > 0.75, `${back} of jumps turn back`)
})
test('Offbeat moves notes from the beats to the places between them', () => {
  const on = offbeat => { let n = 0, all = 0; each({ offbeat }, parts => parts[0].forEach(x => { all++; if (x[0] % 1 === 0) n++ })); return n / all }; const v = [0, 50, 100].map(on); assert.ok(v[0] > 0.75 && v[2] < 0.35 && v[1] < v[0] && v[1] > v[2], `${v}`)
})
test('Space is the silence after question and answer, and the ending falls on a beat', () => {
  for (const space of [0, 25, 50, 75]) each({ space }, (parts, _, s) => { for (const k of [1, 3]) { const [t, d] = parts[k].at(-1); assert.ok(4 - t - d >= 4 * space / 100 - 1e-6, `${space} % seed ${s}: ends ${t + d}`); assert.equal(t % 1, 0) } })
  each({ space: 25 }, parts => assert.equal(parts[3].at(-1)[0] + parts[3].at(-1)[1], 3))
})
test('Fit makes four parts, or two when there are fewer than two bars; fixed lengths repeat the phrase', () => {
  const letters = (o, beats) => { const p = make(o); p.apply([], over(beats)); return [...p.hero.g.V.line].filter(x => typeof x === 'string').join('') }
  assert.equal(letters({}, 16), 'ABAC'); assert.equal(letters({}, 8), 'ABAC'); assert.equal(letters({}, 4), 'AC'); assert.equal(letters({ form: 1 }, 4), 'AB'); assert.equal(letters({ unit: 2 }, 12), 'ABC'); assert.equal(letters({ unit: 2 }, 4), 'C')
  const n = make({ unit: 2 }).apply([], over(32)), half = n.filter(x => x.start_time < 16), rest = n.filter(x => x.start_time >= 16); assert.deepEqual(rest.map(x => [x.start_time - 16, x.pitch, x.velocity]), half.map(x => [x.start_time, x.pitch, x.velocity]))
  const late = make({}).apply([], over(16, {}, 5.5)); assert.deepEqual(late.map(x => [x.start_time - 5.5, x.pitch]), make({}).apply([], over(16)).map(x => [x.start_time, x.pitch]))
})
test('Vary: 0 returns exactly, more changes more, and first and last note stay', () => {
  const moved = vary => { let n = 0, all = 0; each({ vary, form: 1, density: 100 }, parts => { for (const k of [1, 2]) { const a = pitches(parts[0]), b = pitches(parts[k]); assert.equal(a[0], b[0]); assert.equal(a.at(-1), b.at(-1)); a.forEach((x, i) => { all++; if (x !== b[i]) n++; assert.ok(Math.abs(x - b[i]) <= 2) }) } }); return n / all }
  const v = [0, 40, 100].map(moved); assert.equal(v[0], 0); assert.ok(v[1] > 0.1 && v[2] > 1.7 * v[1], `${v}`)
})
test('Gate, Accent and Velocity', () => {
  const p = make({ density: 100, gate: 50, accent: 0, level: 77 }).apply([], over(16)); assert.equal(p[0].duration, 0.25); assert.ok(p.every(n => n.velocity === 77))
  const q = make({ density: 100, accent: 100 }).apply([], over(16)); assert.equal(q[0].velocity - q[1].velocity, 26); assert.ok(q[2].velocity > q[1].velocity)
})
test('every note is in the chosen scale, and the home note follows the key', () => {
  const D = [0, 2, 3, 5, 7, 9, 10]; each({ range: 14, leaps: 100, vary: 100 }, (_, n) => { assert.ok(n.every(x => D.includes(mod(x.pitch - 2, 12)))); assert.equal(mod(n.at(-1).pitch, 12), 2) }, 30, 16, scale(2, D))
  for (const [mode, set] of [[1, MAJOR], [2, [0, 2, 3, 5, 7, 8, 10]], [3, [0, 2, 4, 7, 9]], [4, [0, 3, 5, 7, 10]]]) each({ mode, key: 6, range: 14, leaps: 100 }, (_, n) => { assert.ok(n.every(x => set.includes(mod(x.pitch - 5, 12)))); assert.equal(mod(n.at(-1).pitch, 12), 5) }, 30)
})
test('the same seed repeats, 0 follows Live, and neighbouring seeds differ', () => {
  const go = (seed, live = 0) => JSON.stringify(make({ seed }).apply([], over(16, { seed: live }))); assert.equal(go(5), go(5)); assert.equal(go(5, 1), go(5, 2)); assert.notEqual(go(0, 1), go(0, 2))
  let last, twins = 0; const all = new Set(); each({}, parts => { const v = JSON.stringify(parts); if (v === last) twins++; all.add(v); last = v }, 127); assert.equal(twins, 0); assert.ok(all.size > 115, `${all.size}`)
})
test('every parameter at both ends, odd lengths and odd scales give one voice of legal notes inside the selection', () => {
  const check = (notes, why, end = 16) => { assert.ok(notes.length > 0, why); notes.forEach((n, i) => { assert.ok(n.pitch >= 0 && n.pitch <= 127 && n.velocity >= 1 && n.velocity <= 127 && n.duration > 0 && n.start_time >= 0 && n.start_time + n.duration <= end + 1e-9, `${why} ${JSON.stringify(n)}`); if (i) assert.ok(notes[i - 1].start_time + notes[i - 1].duration <= n.start_time + 1e-9, `${why}: two notes at once`) }) }
  const ids = Object.keys(new Patch('hook').params).filter(k => k !== 'page')
  for (const id of ids) for (const v of [-1e9, 1e9]) for (let unit = 0; unit < 4; unit++) check(make({ unit, [id]: v }).apply([], over(16)), `${id} ${v} unit ${unit}`)
  for (const beats of [0.1, 0.25, 1, 3, 7, 13]) for (let step = 0; step < 4; step++) for (const density of [5, 100]) check(make({ step, density, space: 75, form: step }).apply([], over(beats)), `${beats} beats step ${step}`, beats)
  for (const iv of [[0], [], [0, 6], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], [1, 2]]) for (const range of [1, 14]) check(make({ range }).apply([], over(16, scale(3, iv))), `scale ${iv}`)
})
test('notes already in the clip are left alone, a missing context works, and a long selection is quick', () => {
  const x = Array.from({ length: 2000 }, (_, i) => ({ note_id: i + 1, pitch: 60, start_time: i, duration: 1, velocity: 100 })), p = make({ unit: 1 }), t = process.cpuUsage(), n = p.apply(x, over(2000)), ms = process.cpuUsage(t).user / 1000; assert.ok(ms < 600, `${ms} ms`); assert.ok(n.length > 1500 && n.every(y => y.note_id === undefined))
  assert.ok(p.apply([], { clip: undefined, grid: undefined, scale: undefined, seed: undefined }).length >= 4)
})
test('before the first notes the display shows the default melody; it marks one ring per question and a dot at home', () => {
  const p = new Patch('hook'), blank = p.hero.paint(), first = [...p.hero.g.FIRST]; p.apply([], over(16)); [...p.hero.g.V.line].forEach((x, i, l) => { assert.equal(l.length, first.length); assert.ok(x === first[i] || Math.abs(x - first[i]) < 0.001, `${x} is drawn as ${first[i]}`) }); assert.equal((blank.match(/<text/g) ?? []).length, 4)
  const flags = [...p.hero.g.V.line].filter((x, i, l) => typeof x === 'number'), marks = flags.filter((_, i) => i % 4 === 3); assert.equal(marks.filter(x => x === 1).length, 1); assert.equal(marks.filter(x => x === 2).length, 1); assert.equal(marks.at(-1), 2)
})
