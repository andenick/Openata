import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const make = (set = {}) => { const p = new Patch('automaton'); for (const [k, v] of Object.entries(set)) p.set(k, v); return p }
const beats = (n, start = 0, more = {}) => ({ clip: { time_selection_start: start, time_selection_end: start + n }, ...more })
const go = (set, context = beats(8)) => make(set).apply([], context)
const end = n => n.start_time + n.duration, key = n => [n.pitch, +n.start_time.toFixed(6), +n.duration.toFixed(6), n.velocity].join(':')
// One voice read as Rhythm without Hold writes one note per living cell, so the notes are the cells.
const cells = (set, rows = 16) => {
  const width = set.cells ?? 32, out = Array.from({ length: rows }, () => Array(width).fill(0))
  for (const n of go({ cells: 32, rows, step: 3, read: 1, voices: 1, hold: 0, ...set }, beats(width * rows / 4))) { const t = Math.round(n.start_time * 4); out[Math.floor(t / width)][t % width] = 1 }
  return out
}
const follows = (rule, a) => a.map((c, i) => (rule >> (a.at(i - 1) * 4 + c * 2 + a[(i + 1) % a.length])) & 1)
const legal = (n, a, b, tag) => { const last = {}; for (const x of n) { assert.ok(Number.isInteger(x.pitch) && x.pitch >= 0 && x.pitch <= 127 && x.velocity >= 1 && x.velocity <= 127 && x.duration > 0 && x.start_time >= a - 1e-9 && end(x) <= b + 1e-9, `${tag}: ${JSON.stringify(x)}`); assert.ok(!(last[x.pitch] > x.start_time + 1e-9), `${tag}: ${x.pitch} overlaps itself`); last[x.pitch] = end(x) } }
const loudest = n => Math.max(...n.map(x => n.filter(y => y.start_time <= x.start_time + 1e-9 && end(y) > x.start_time + 1e-9).length))

test('rule 90 from one cell is Pascal\'s triangle modulo 2 (closed form)', () => {
  const rows = cells({ rule: 90, start: 0 }), odd = (n, k) => k >= 0 && k <= n && (n & k) === k
  rows.forEach((r, n) => r.forEach((c, i) => { const d = i - 16 + n; assert.equal(c, +(d % 2 === 0 && odd(n, d / 2)), `row ${n}, cell ${i}`) }))
})
test('the middle of rule 30 is the published sequence 1101110011000101', () => assert.equal(cells({ rule: 30, start: 0 }).map(r => r[16]).join(''), '1101110011000101'))
test('all 256 rules obey their number, and start anew exactly when the row died or stood still for four rows', () => {
  let fresh = 0
  for (let rule = 0; rule < 256; rule++) {
    const rows = cells({ rule, start: 2, cells: 8 }, 24); let still = 1
    for (let r = 1; r < rows.length; r++) {
      const want = follows(rule, rows[r - 1]), same = want.join() === rows[r - 1].join(); still = same ? still + 1 : 1
      if (!want.includes(1) || still > 4) { assert.equal(rows[r].filter(Boolean).length, 4, `rule ${rule} row ${r}: a new row has half its cells`); still = 1; fresh++ } else assert.deepEqual(rows[r], want, `rule ${rule} row ${r}`)
    }
  }
  assert.ok(fresh > 200)
})
test('no rule leaves the clip empty, at any Start', () => { const p = make(); for (const start of [0, 1, 2, 3]) { p.set('start', start); for (let rule = 0; rule < 256; rule++) { p.set('rule', rule); assert.ok(p.apply([], beats(8)).length >= 1, `rule ${rule}, start ${start}`) } } })
test('Start sets how many cells live: one in the middle, a quarter, half, three quarters', () => {
  assert.deepEqual(cells({ start: 0 })[0].indexOf(1), 16); for (const [start, n] of [[0, 1], [1, 8], [2, 16], [3, 24]]) for (const seed of [1, 2, 3]) assert.equal(cells({ start, seed })[0].filter(Boolean).length, n)
})
test('as Notes: a note starts when a cell is born and lasts until it dies', () => {
  // Rule 204 changes nothing, so its first row is one chord for four steps, then a new one comes.
  const n = go({ rule: 204, start: 1, cells: 8, voices: 8, gate: 100 }, beats(4)); assert.deepEqual(n.map(x => [x.start_time, x.duration]), [[0, 2], [0, 2], [2, 2], [2, 2]])
  // With every voice free, held notes cover exactly the living cells: the same steps as with Hold off.
  for (const seed of [1, 2, 3, 4, 5]) { const cover = hold => go({ seed, hold, voices: 8, cells: 8, gate: 100, rows: 64 }, beats(16)).flatMap(x => Array.from({ length: Math.round(x.duration / 0.5) }, (_, i) => `${x.pitch}@${x.start_time + i / 2}`)).sort(); assert.deepEqual(cover(1), cover(0)) }
})
test('pitches: cells climb the scale by Leap, in the key of the Set, folded down below 128', () => {
  const live = { scale: { scale_mode: 1, root_note: 9, scale_name: 'Minor', scale_intervals: [0, 2, 3, 5, 7, 8, 10] } }, all = (set, c = {}) => [...new Set(go({ rule: 0, start: 3, voices: 8, rows: 64, ...set }, beats(32, 0, c)).map(x => x.pitch))].sort((a, b) => a - b)
  assert.deepEqual(all({ cells: 8 }, live), [45, 48, 52, 55, 59, 62, 65, 69]); assert.deepEqual(all({ cells: 5, leap: 1 }), [48, 51, 53, 55, 58]); assert.deepEqual(all({ cells: 4, leap: 1, scale: 6, root: 36 }, live), [36, 37, 38, 39])
  assert.deepEqual(all({ cells: 8, leap: 5, scale: 6, root: 96 }), [96, 101, 106, 111, 116, 119, 121, 126]); assert.ok(all({ cells: 32, leap: 7, root: 96 }).every(p => p <= 127 && [0, 3, 5, 7, 10].includes(p % 12)))
})
test('Voices is never exceeded and is reached', () => { for (const voices of [1, 2, 3, 8]) { let most = 0; for (let seed = 1; seed <= 30; seed++) { const n = go({ voices, seed, cells: 16, start: 3 }, beats(16)); assert.ok(loudest(n) <= voices); most = Math.max(most, loudest(n)) } assert.equal(most, voices) } })
test('as Rhythm: each voice passes its row to the voice below after every round', () => {
  const n = go({ read: 1, cells: 16, step: 3, voices: 3, hold: 0, scale: 6, leap: 1, root: 36 }, beats(16)), row = (p, bar) => n.filter(x => x.pitch === p && Math.floor(x.start_time / 4) === bar).map(x => x.start_time % 4)
  for (const bar of [0, 1, 2]) for (const p of [37, 38]) assert.deepEqual(row(p, bar), row(p - 1, bar + 1)); assert.ok(row(37, 0).length && String(row(37, 0)) !== String(row(36, 0)))
})
test('Loop repeats the notes exactly after that many rows', () => {
  for (const rows of [5, 16]) for (let seed = 1; seed <= 20; seed++) { const n = go({ rows, seed, accent: 0 }, beats(rows)), part = i => n.filter(x => Math.floor(x.start_time / (rows / 2) + 1e-9) === i).map(x => key({ ...x, start_time: x.start_time - i * rows / 2 })); assert.deepEqual(part(0), part(1)) }
})
test('Noise: 0 obeys the rule, 100 is a coin toss, 20 flips a tenth of the cells', () => {
  const broken = noise => { let bad = 0, all = 0; for (let seed = 1; seed <= 20; seed++) { const r = cells({ rule: 30, start: 2, noise, seed }, 24); for (let i = 1; i < 24; i++) follows(30, r[i - 1]).forEach((c, k) => { all++; bad += c !== r[i][k] }) } return bad / all }
  assert.equal(broken(0), 0); assert.ok(Math.abs(broken(20) - 0.1) < 0.01, broken(20)); assert.ok(Math.abs(broken(100) - 0.5) < 0.02, broken(100))
})
test('Gate is a share of the sounding time; Accent lifts the beat by its share of 30 and lowers the rest', () => {
  const a = go({ gate: 100 }), b = go({ gate: 50 }); a.forEach((x, i) => assert.ok(Math.abs(x.duration / 2 - b[i].duration) < 1e-9))
  for (const x of go({ accent: 100, level: 80, step: 3, rule: 0 })) assert.equal(x.velocity, x.start_time % 1 === 0 ? 110 : x.start_time % 0.5 === 0 ? 74 : 59)
  assert.ok(go({ accent: 0 }).every(x => x.velocity === 85))
})
test('the default writes chords of up to three notes from the first beat, in one bar and in four', () => { for (let seed = 1; seed <= 30; seed++) { const n = go({ seed }, beats(16)); assert.equal(n[0].start_time, 0); assert.ok(n.length >= 20 && n.length <= 60, `seed ${seed}: ${n.length}`); assert.ok(new Set(n.map(x => x.pitch)).size >= 5); assert.ok(go({ seed }, beats(4)).length >= 5) } })
test('the same seed repeats, another differs, 0 follows Live, a missing context still works', () => {
  const f = (seed, live = 0) => JSON.stringify(go({ seed }, beats(8, 0, { seed: live }))); assert.equal(f(5), f(5)); assert.notEqual(f(5), f(6)); assert.equal(f(5, 1), f(5, 2)); assert.notEqual(f(0, 1), f(0, 2)); assert.ok(make().apply([], { clip: undefined, grid: undefined, scale: undefined, seed: undefined }).length > 4)
})
test('every control at both ends, in both readings, gives legal notes', () => {
  for (const id of Object.keys(new Patch('automaton').params)) if (id !== 'page') for (const v of [-1e9, 1e9]) for (const more of [{}, { read: 1 }, { cells: 32, leap: 7, voices: 8, root: 90, noise: 50 }, { read: 1, rows: 1, hold: 0, step: 2 }]) legal(go({ ...more, [id]: v }, { clip: { time_selection_start: 0.3, time_selection_end: 7.1 } }), 0.3, 7.1, `${id} ${v} ${JSON.stringify(more)}`)
  assert.ok(go({ step: 1, voices: 8, cells: 32, start: 3, hold: 0 }, beats(1000)).length <= 2048 * 8)
})
test('turning a control rewrites the clip in the same call; the display shows the same cells before and after', () => {
  const p = make(), before = p.hero.paint(); p.apply([]); assert.equal(p.hero.paint(), before, 'the picture before the first Apply is not the default pattern')
  p.clock.advance(100); p.replies = []; p.set('rule', 30); p.clock.advance(30); assert.ok(p.result().length > 4); assert.notEqual(p.hero.paint(), before)
})
