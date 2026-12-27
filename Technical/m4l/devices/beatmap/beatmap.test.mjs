import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const make = (set = {}) => { const p = new Patch('beatmap'); for (const [k, v] of Object.entries(set)) p.set(k, v); return p }
const beats = (n, start = 0, more = {}) => ({ clip: { time_selection_start: start, time_selection_end: start + n }, ...more })
const plain = { chaos: 0, fill: 0, swing: 50 }, NOTE = { kick: 36, snare: 38, hat: 42, open: 46 }, DRUMS = Object.keys(NOTE)
const go = (set, context = beats(4)) => make(set).apply([], context)
const end = n => n.start_time + n.duration
const steps = (notes, drum, bar = 0) => notes.filter(n => n.pitch === NOTE[drum] && Math.floor(n.start_time / 4 + 1e-9) === bar).map(n => +((n.start_time - 4 * bar) * 4).toFixed(4))
const legal = (n, a, b, tag) => { const last = {}; for (const x of n) { assert.ok(Number.isInteger(x.pitch) && x.pitch >= 0 && x.pitch <= 127 && x.velocity >= 1 && x.velocity <= 127 && x.duration > 0 && x.start_time >= a - 1e-9 && end(x) <= b + 1e-9, `${tag}: ${JSON.stringify(x)}`); assert.ok(!(last[x.pitch] > x.start_time + 1e-9), `${tag}: ${x.pitch} overlaps itself`); last[x.pitch] = end(x) } }
// One patch for all map positions, to keep the test quick.
const map = make(plain), at = (x, y, more = {}) => { for (const [k, v] of Object.entries({ x, y, kick: 50, snare: 50, hat: 50, open: 50, ...more })) map.set(k, v); return map.apply([], beats(4)) }

test('the four corners are the four styles their names promise', () => {
  const s = at(0, 0), b = at(100, 0), h = at(0, 100), r = at(100, 100)
  assert.deepEqual([steps(s, 'kick'), steps(s, 'snare'), steps(s, 'open')], [[0, 4, 8, 12], [4, 12], [14]]); assert.deepEqual(steps(s, 'hat'), [2, 6, 10])
  assert.ok(steps(b, 'kick').some(k => k % 2) && !steps(b, 'kick').includes(8)); assert.ok([4, 12].every(k => steps(b, 'snare').includes(k)))
  assert.deepEqual(steps(h, 'snare'), [8]); assert.ok(steps(h, 'hat').length >= 10); assert.deepEqual([steps(r, 'kick'), steps(r, 'snare')], [[0, 4, 8, 12], [3, 6, 11, 14]])
})
test('every spot on a 21 x 21 grid is a beat: a kick on the first step, 2 to 4 kicks, 1 to 4 snares, 3 to 11 closed hats', () => {
  for (let x = 0; x <= 100; x += 5) for (let y = 0; y <= 100; y += 5) {
    const n = at(x, y), c = Object.fromEntries(DRUMS.map(d => [d, steps(n, d).length])), tag = `${x}, ${y}: ${JSON.stringify(c)}`
    assert.equal(steps(n, 'kick')[0], 0, tag); assert.ok(c.kick >= 2 && c.kick <= 4 && c.snare >= 1 && c.snare <= 4 && c.hat >= 3 && c.hat <= 11 && c.open === 1, tag)
  }
})
test('X and Y do what they say: with Y low more off-beat to the right, no snare on 2 and 4 at the top', () => {
  const off = n => { const k = n.filter(v => v.pitch === 36 || v.pitch === 38); return k.filter(v => v.start_time % 1).length / k.length }
  assert.ok(off(at(0, 0)) < off(at(100, 0)) && off(at(0, 0)) === 0)
  for (const x of [0, 50, 100]) { assert.ok([4, 12].every(k => steps(at(x, 0), 'snare').includes(k))); assert.ok(![4, 12].every(k => steps(at(x, 100), 'snare').includes(k))) }
})
test('amounts: 0 silences one drum and leaves the others, more only adds, 100 plays the most', () => {
  for (const [x, y] of [[0, 0], [30, 15], [50, 50], [100, 40], [70, 100]]) for (const d of DRUMS) {
    let before = []; for (const a of [0, 20, 40, 50, 60, 80, 100]) { const now = steps(at(x, y, { [d]: a }), d); assert.ok(before.every(k => now.includes(k)), `${d} at ${x}, ${y}, ${a}`); before = now }
    assert.equal(steps(at(x, y, { [d]: 0 }), d).length, 0); assert.ok(before.length >= steps(at(x, y), d).length + 2, `${d} ${x} ${y}: ${before.length}`)
  }
  const a = at(30, 15), b = at(30, 15, { kick: 0 }); assert.deepEqual(steps(a, 'snare'), steps(b, 'snare')); assert.deepEqual(steps(a, 'hat'), steps(b, 'hat'))
})
test('open and closed hats never share a step, and an open hat rings until the next hat, at most a beat', () => {
  for (const open of [50, 100]) { const n = at(30, 15, { open }), hats = n.filter(v => v.pitch >= 42).sort((a, b) => a.start_time - b.start_time); hats.forEach((v, i) => { const next = hats[i + 1]; if (next) { assert.ok(next.start_time > v.start_time); assert.ok(end(v) <= next.start_time); if (v.pitch === 46) assert.ok(Math.abs(v.duration - 0.9 * Math.min(1, next.start_time - v.start_time)) < 1e-9) } }) }
})
test('Chaos 0 repeats every bar; more Chaos changes more, keeps the number of hits, and moves weak hits before strong ones', () => {
  const moved = chaos => { let sum = 0, strong = 0, n = 0; for (let seed = 1; seed <= 25; seed++) { const v = go({ ...plain, chaos, seed }, beats(32)); for (let b = 0; b < 8; b++) { const same = (d, base) => base.filter(k => !steps(v, d, b).includes(k)).length; sum += same('hat', hat); strong += same('kick', [0]); n++; assert.equal(steps(v, 'kick', b).length, kick.length) } } return [sum / n, strong / n] }
  const base = go(plain), hat = steps(base, 'hat'), kick = steps(base, 'kick'), [none, a] = moved(0), [some, b] = moved(15), [much, c] = moved(100)
  assert.equal(none + a, 0); assert.ok(some > 0.1 && some < 1.5 && b < 0.02, `${some} ${b}`); assert.ok(much > 2 * some && c < 0.3, `${much} ${c}`)
})
test('Fill adds snares at the end of bars 4 and 8 only, rising in velocity, with the hats out of the way', () => {
  for (const [fill, most] of [[40, 3], [100, 8]]) {
    const v = go({ ...plain, x: 0, y: 0, fill }, beats(32)); for (let b = 0; b < 8; b++) { const s = steps(v, 'snare', b); if (b % 4 !== 3) assert.deepEqual(s, [4, 12]); else { assert.ok(s.length > 2 && s.length <= 2 + most, String(s)); assert.ok(s.every(k => k === 4 || k >= 8)); const h = steps(v, 'hat', b); assert.ok(s.filter(k => k !== 4 && k !== 12).every(k => !h.includes(k))) } }
  }
  const v = go({ ...plain, x: 0, y: 0, fill: 100 }, beats(16)).filter(n => n.pitch === 38 && n.start_time >= 14 && n.start_time !== 15).map(n => n.velocity); assert.equal(v.length, 7); assert.ok(v.every((x, i) => !i || x > v[i - 1]), String(v))
})
test('Accent 0 plays each drum evenly; the same Accent leaves strong hits at full velocity', () => {
  const flat = at(30, 15, { hat: 100 }); map.set('accent', 0); const even = at(30, 15, { hat: 100 }); map.set('accent', 60)
  assert.deepEqual([...new Set(even.filter(n => n.pitch === 42).map(n => n.velocity))], [96]); const v = flat.filter(n => n.pitch === 42).map(n => n.velocity); assert.equal(Math.max(...v), 96); assert.ok(Math.min(...v) < 60)
})
test('Swing delays every second step by its share, Speed doubles and halves the time', () => {
  const s = go({ ...plain, swing: 67, hat: 100 }).filter(n => n.pitch === 42).map(n => n.start_time % 0.5); assert.ok(s.some(v => v > 0.1)); assert.ok(s.every(v => v < 1e-9 || Math.abs(v - 0.335) < 1e-9))
  const t = (speed, len) => go({ ...plain, speed }, beats(len)).map(n => [n.pitch, n.start_time]), one = t(1, 4); assert.deepEqual(t(0, 8), one.map(([p, a]) => [p, a * 2])); assert.deepEqual(t(2, 2), one.map(([p, a]) => [p, a / 2]))
})
test('a rewritten part of a clip is the same as that part of the whole', () => {
  const short = n => [n.pitch, +n.start_time.toFixed(6), n.velocity].join(':'), all = go({ chaos: 60 }, beats(16)); for (const [a, b] of [[2, 4], [5.25, 9], [12, 16], [13.1, 15.3]]) assert.deepEqual(go({ chaos: 60 }, beats(b - a, a)).map(short), all.filter(n => n.start_time >= a - 1e-9 && n.start_time < b - 1e-9).map(short))
  assert.ok(go({}, beats(8, -8)).length > 10)
})
test('the same seed repeats, another differs, 0 follows Live even with large numbers, a missing context still works', () => {
  const f = (seed, live = 0) => JSON.stringify(go({ seed, chaos: 50 }, beats(16, 0, { seed: live }))); assert.equal(f(5), f(5)); assert.notEqual(f(5), f(6)); assert.equal(f(5, 1), f(5, 2)); assert.notEqual(f(0, 1), f(0, 2)); assert.notEqual(f(0, 2 ** 31 - 1), f(0, 2 ** 31 - 2))
  const n = go({ seed: 0, chaos: 100, fill: 0 }, beats(32, 0, { seed: 2 ** 31 - 1 })); assert.ok(new Set([...Array(8).keys()].map(b => String(steps(n, 'hat', b)))).size > 4)
  assert.ok(make().apply([], { clip: undefined, grid: undefined, scale: undefined, seed: undefined }).length > 8)
})
test('drums sent to one note are not stacked, and every control at both ends gives legal notes', () => {
  legal(go({ note_kick: 60, note_snare: 60, note_hat: 60, note_open: 60, hat: 100 }, beats(16)), 0, 16, 'one note')
  for (const id of Object.keys(map.params)) if (id !== 'page') for (const v of [-1e9, 1e9]) for (const more of [{}, { chaos: 100, fill: 100, swing: 75, kick: 100, snare: 100, hat: 100, open: 100, x: 40, y: 60 }]) legal(go({ ...more, [id]: v }, beats(16.7, 0.3)), 0.3, 17, `${id} ${v}`)
  assert.ok(go({ speed: 2 }, beats(4000)).length < 4096 * 3)
})
test('turning a control rewrites the clip in the same call; the display shows the same bar before and after', () => {
  const p = make(), before = p.hero.paint(); p.apply([]); assert.equal(p.hero.paint(), before, 'the picture before the first Apply is not the default beat')
  p.clock.advance(100); p.replies = []; p.set('y', 100); p.clock.advance(30); assert.ok(p.result().length > 8); assert.notEqual(p.hero.paint(), before)
})
