import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const note = (start_time, pitch, velocity = 100, duration = 0.25) => ({ pitch, start_time, duration, velocity, mute: 0, probability: 1, velocity_deviation: 0, release_velocity: 64 })
const number = l => l.map((n, i) => ({ ...n, note_id: i + 1 }))
// Kick, snare on 2 and 4, eighth-note hats, and a kick on step 11 of every bar. `late` pushes the off-beat sixteenths.
const beat = (bars = 4, late = 0) => number(Array.from({ length: bars }, (_, b) => [0, 1, 2, 3].flatMap(k => [note(b * 4 + k, k % 2 ? 38 : 36, 110), note(b * 4 + k, 42, 80), note(b * 4 + k + 0.5, 42, 60)]).concat(note(b * 4 + 2.75 + late, 36, 90))).flat())
const clip = e => ({ clip: { time_selection_start: 0, time_selection_end: e } })
const patch = new Patch('ghost'), initial = Object.entries(patch.params).map(([k, p]) => [k, p.value])
const go = (x, o = {}, c = {}) => { for (const [k, v] of [...initial, ...Object.entries(o)]) patch.set(k, v); return patch.apply(x, { ...clip(Math.max(4, Math.ceil(Math.max(0, ...x.map(n => n.start_time)) / 4) * 4)), ...c }) }
const added = l => l.filter(n => !n.note_id).sort((a, b) => a.start_time - b.start_time), quiet = { flams: 0, roll: 0 }, only = { ghosts: 0, flams: 0 }
const near = (a, b, tol = 1e-9, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b}`)
const SEEDS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 40, 90, 127], round = v => Math.round(v * 1e6) / 1e6
const clash = l => { const last = {}; return [...l].sort((a, b) => a.start_time - b.start_time).some(n => { const c = last[n.pitch] > n.start_time + 1e-6; last[n.pitch] = n.start_time + n.duration; return c }) }

test('everything at 0 returns the notes unchanged', () => assert.deepEqual(go(beat(), only), beat()))
test('written notes are never moved, removed or made louder', () => {
  for (const seed of SEEDS) { const y = go(beat(), { ghosts: 100, flams: 100, roll: 2, seed }).filter(n => n.note_id); assert.deepEqual(y.map(({ duration, ...n }) => n), beat().map(({ duration, ...n }) => n)) }
})
test('Ghosts is the share of free steps, and turning it up only adds', () => {
  let last = []
  for (const ghosts of [0, 25, 50, 75, 100]) { const t = added(go(beat(), { ...quiet, ghosts })).map(n => n.start_time); assert.equal(t.length, 4 * Math.round(ghosts / 100 * 14)); assert.ok(last.every(v => t.includes(v))); last = t }
  assert.equal(new Set(last.map(t => t * 4 % 16)).size, 14); assert.ok(!last.some(t => t % 4 === 1 || t % 4 === 3))
})
test('ghosts sit on weak sixteenths, beside the snare and away from the kick', () => {
  const at = {}; let all = 0; for (let seed = 1; seed <= 127; seed++) for (const n of added(go(beat(1), { ...quiet, seed }))) { at[n.start_time] = (at[n.start_time] ?? 0) + 1; all++ }
  const share = f => Object.entries(at).filter(([t]) => f(+t)).reduce((s, [, n]) => s + n, 0) / all
  assert.ok(share(t => t % 0.5 === 0.25) > 0.9, `weak sixteenths ${share(t => t % 0.5 === 0.25)}`); assert.ok(share(t => t % 1 === 0) < 0.01); assert.ok((at[2.75] ?? 0) < 0.1 * at[1.75], 'the kick on 2.75 keeps its room'); assert.ok(at[1.25] > at[0.25] * 1.5 && Object.keys(at).length >= 5, JSON.stringify(at))
})
test('a hat that plays all the time does not push ghosts away', () => {
  const x = beat(1).concat(number(Array.from({ length: 8 }, (_, i) => note(i * 0.5 + 0.25, 42, 50))).map(n => ({ ...n, note_id: n.note_id + 100 })))
  assert.deepEqual(added(go(x, quiet)).map(n => n.start_time), added(go(beat(1), quiet)).map(n => n.start_time))
})
test('Level is the ghost velocity compared with the main hits, and always below them', () => {
  for (const level of [10, 35, 80]) { const v = SEEDS.flatMap(seed => added(go(beat(), { ...quiet, ghosts: 60, level, seed })).map(n => n.velocity)), mean = v.reduce((a, b) => a + b) / v.length; near(mean / 110, level / 100, 0.03 * level / 35 + 0.005); assert.ok(Math.max(...v) < 110 && new Set(v.map(Math.round)).size > 2) }
})
test('Vary 0 repeats the bar, 100 makes bars differ', () => {
  const bars = vary => { const y = added(go(beat(8), { ...quiet, vary })); return new Set(Array.from({ length: 8 }, (_, b) => y.filter(n => Math.floor(n.start_time / 4) === b).map(n => `${n.start_time - b * 4}:${n.velocity.toFixed(3)}`).join())).size }
  assert.equal(bars(0), 1); assert.equal(bars(100), 8)
})
test('ghosts swing with the clip, in sixteenth swing and in triplet time', () => {
  for (const late of [0.03, 0.08]) { const y = added(go(beat(4, late), { ...quiet, ghosts: 100 })); assert.equal(y.length, 56); for (const n of y) { const s = Math.round(n.start_time * 4), odd = s % 2; near(n.start_time - s / 4, odd ? late : 0, 1e-9) } }
  const shuffle = number([0, 1, 2, 3].flatMap(k => [note(k, k % 2 ? 38 : 36, 110), note(k, 42), note(k + 2 / 3, 42)])), y = added(go(shuffle, { ...quiet, ghosts: 100 }))
  assert.equal(y.length, 10); for (const n of y) near(n.start_time * 3, Math.round(n.start_time * 3), 1e-6)
})
test('Flams picks the loudest hits first and puts one grace note at the set gap', () => {
  const x = beat(); x.filter(n => n.pitch === 38).forEach((n, i) => { n.velocity = i % 2 ? 120 : 90 })
  const y = added(go(x, { ghosts: 0, flams: 50, gap: 20, level: 40, vary: 0 })); assert.deepEqual(y.map(n => round(n.start_time + 0.05)), [3, 7, 11, 15]); for (const n of y) { near(n.velocity, 48); assert.ok(n.start_time + n.duration <= Math.ceil(n.start_time)) }
  assert.equal(added(go(x, { ghosts: 0, flams: 100 })).length, 8); near(3 - added(go(x, { ghosts: 0, flams: 100, gap: 50 }))[1].start_time, 0.125)
})
test('a roll has the set length, speed and place, and rises', () => {
  for (const [roll, len] of [[1, 0.5], [2, 1], [3, 2], [4, 4]]) for (const [speed, by] of [[0, 0.25], [1, 1 / 6], [2, 0.125], [3, 1 / 12]]) {
    const y = added(go(beat(8), { ...only, roll, speed, every: 2 })), first = y.filter(n => n.start_time < 16)
    const want = Array.from({ length: Math.round(len / by) }, (_, i) => 16 - len + i * by).filter(t => Math.abs(t - 13) > 0.01 && Math.abs(t - 15) > 0.01)      // the snare itself plays on 13 and 15
    assert.deepEqual(first.map(n => round(n.start_time)), want.map(round)); assert.deepEqual(y.slice(first.length).map(n => round(n.start_time - 16)), want.map(round))
    assert.ok(first.every((n, i) => !i || n.velocity > first[i - 1].velocity)); near(first.at(-1).velocity, 110 * (0.35 + 0.65 * 0.95), 1e-6); assert.ok(first[0].velocity < 80)
  }
})
test('a roll clears the ghosts from its bar, also when the clip swings', () => {
  const y = added(go(beat(4, 0.08), { ghosts: 100, flams: 0, roll: 4, speed: 0 })).filter(n => n.start_time >= 12); assert.equal(y.length, 14); assert.ok(y.every(n => n.start_time * 4 % 1 === 0))
})
test('a selection shorter than the phrase still gets its roll at the end', () => near(added(go(beat(2), { ...only, roll: 2, every: 3 })).at(-1).start_time, 7.875))
test('without the chosen drum, the one on beats 2 and 4 is used', () => {
  const x = beat().map(n => ({ ...n, pitch: n.pitch === 38 ? 40 : n.pitch })); assert.ok(added(go(x)).every(n => n.pitch === 40)); assert.ok(added(go(beat(), { pad: 36 })).every(n => n.pitch === 36))
  assert.ok(added(go(beat().filter(n => n.pitch === 38), { pad: 50 })).length > 4, 'only the snare selected')
})
test('ghosts that are already there are respected: no flam on them, no note on top', () => {
  const x = [...beat(1), { ...note(1.75, 38, 30), note_id: 99 }], y = added(go(x, { ghosts: 100, flams: 100 })); assert.ok(!y.some(n => Math.abs(n.start_time - 1.75) < 0.1)); near(added(go(x, quiet))[0].velocity / 110, 0.35, 0.06)
})
test('defaults add a few ghosts per bar and at least one flam to a plain beat', () => { for (const seed of SEEDS) for (const bars of [1, 2, 4]) { const y = added(go(beat(bars), { seed })), n = y.filter(v => v.duration > 0.1).length / bars; assert.ok(n >= 3 && n <= 5 && y.length / bars > n, `${n} ghosts a bar`) } })
test('the same Seed repeats, others differ, 0 follows Live, the input is not touched', () => {
  const x = beat(), before = JSON.stringify(x), s = (seed, c) => JSON.stringify(go(x, { seed }, c)); assert.equal(s(3), s(3)); assert.ok(new Set(SEEDS.map(v => s(v))).size === SEEDS.length); assert.equal(s(0, { seed: 9 }), s(9)); assert.equal(JSON.stringify(x), before)
})
test('muted notes stay, are not counted as hits and are not covered', () => { const x = beat(1); x.push({ ...note(1.75, 38), note_id: 77, mute: 1 }); const y = go(x, { ghosts: 100 }); assert.ok(y.some(n => n.note_id === 77 && n.mute === 1)); assert.ok(!clash(y)); const z = go(x, { ghosts: 0, flams: 100 }); assert.deepEqual(added(z).map(n => Math.ceil(n.start_time)), [1, 3]) })
test('a hit at the very start gets no flam, because it would fall outside the selection', () => { for (const n of added(go([note(0, 38), note(1, 38)].map((n, i) => ({ ...n, note_id: i + 1 })), { ghosts: 0, flams: 100 }))) assert.ok(n.start_time > 0.8) })
test('no pitch runs into itself, and nothing leaves the selection, at any setting', () => {
  assert.deepEqual(go([]), []); assert.ok(go([note(0, 60)]).length >= 1)
  const long = beat(2).map(n => ({ ...n, duration: n.pitch === 38 ? 2 : 0.25 })), late = beat(2, 0.08)
  for (const id of Object.keys(patch.params).filter(k => k !== 'page')) for (const v of [-1e9, 1e9]) for (const roll of [0, 4]) for (const x of [long, late]) for (const seed of [1, 2, 3]) {
    const y = go(x, { ghosts: 80, flams: 100, roll, seed, [id]: v }); assert.ok(!clash(y), `${id} ${v}`); for (const n of y) assert.ok(n.velocity >= 1 && n.velocity <= 127 && n.duration > 0.003 && n.start_time >= 0 && n.start_time < 8 && !('kind' in n))
  }
})
test('2,000 notes take well under 150 ms of processor time', () => { const x = beat(134).slice(0, 2000); go(x); const t = process.cpuUsage(), n = 5; for (let i = 0; i < n; i++) go(x, { ghosts: 100, roll: 4 }); const u = process.cpuUsage(t), ms = (u.user + u.system) / 1000 / n; assert.ok(ms < 150, `${ms} ms`) })
test('the display shows the drum and the counts', () => { go(beat(2), {}); const s = patch.hero.paint(); assert.ok(s.includes('D1') && s.includes('8 ghosts, 1 flam')); go(beat(134)); assert.ok(patch.hero.g.V.hits.length <= 720); assert.ok(new Patch('ghost').hero.paint().length > 100) })
