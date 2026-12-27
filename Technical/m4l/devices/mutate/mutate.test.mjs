import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const note = (start_time, duration, pitch, velocity = 90, i = 0) => ({ note_id: i + 1, pitch, start_time, duration, velocity, mute: 0, probability: 1, velocity_deviation: 0, release_velocity: 64 })
const rnd = s => () => (s = (s * 16807) % 2147483647) / 2147483647
// A wandering line in A minor, one note every `gap` beats, without repeated notes.
const wander = (n, gap = 0.5, s = 7) => { const r = rnd(s), scale = [57, 59, 60, 62, 64, 65, 67, 69, 71, 72]; let k = 4; return Array.from({ length: n }, (_, i) => { do { var d = Math.floor(r() * 5) - 2 } while (!d || k + d < 0 || k + d > 9); k += d; return note(i * gap, gap * 0.9, scale[k], 90, i) }) }
const chords = () => [57, 53, 48, 55].flatMap((r, i) => [0, r === 57 ? 3 : 4, 7].map((d, k) => note(i * 4, 4, r + d, 90, i * 3 + k)))
const clip = e => ({ clip: { time_selection_start: 0, time_selection_end: e } }), minor = { scale_mode: 1, root_note: 9, scale_name: 'Minor', scale_intervals: [0, 2, 3, 5, 7, 8, 10] }
const patch = new Patch('mutate'), initial = Object.entries(patch.params).map(([k, p]) => [k, p.value]), tool = o => { for (const [k, v] of [...initial, ...Object.entries(o)]) patch.set(k, v); return patch }
const go = (x, o = {}, c = {}) => tool(o).apply(x, { ...clip(Math.ceil(Math.max(4, ...x.map(n => n.start_time + n.duration)))), ...c }).sort((a, b) => a.start_time - b.start_time || a.pitch - b.pitch)
const ids = l => Object.fromEntries(l.filter(n => n.note_id).map(n => [n.note_id, n]))
const SEEDS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 40, 90, 127], overlap = l => { const s = [...l].sort((a, b) => a.start_time - b.start_time); return s.some((n, i) => s[i + 1] && n.start_time + n.duration > s[i + 1].start_time + 1e-6) }
const clash = l => { const last = {}; return [...l].sort((a, b) => a.start_time - b.start_time).some(n => { const c = last[n.pitch] > n.start_time + 1e-6; last[n.pitch] = n.start_time + n.duration; return c }) }

test('Distance 0 returns every field unchanged, whatever the rest says', () => {
  for (const x of [wander(32), chords()]) assert.deepEqual(go(x, { distance: 0, rhythm: 100, touch: 100, anchor: 0, build: 100 }), x.sort((a, b) => a.start_time - b.start_time || a.pitch - b.pitch))
})
test('Distance is the exact share of free notes that change', () => {
  const x = wander(64), free = 64 - 8
  for (const d of [1, 20, 25, 50, 75, 100]) { const y = ids(go(x, { distance: d, rhythm: 0, touch: 0, notes: 2, contour: 0 })); assert.equal(x.filter(n => y[n.note_id].pitch !== n.pitch).length, Math.round(d / 100 * free)) }
})
test('more Distance keeps the changes already made', () => {
  const x = wander(64)
  for (const seed of SEEDS) {
    const at = d => ids(go(x, { distance: d, rhythm: 40, seed })), a = at(30), b = at(60); let kept = 0
    for (const n of x) if (!a[n.note_id] || a[n.note_id].velocity !== 90) { kept++; assert.equal(b[n.note_id]?.pitch, a[n.note_id]?.pitch); assert.equal(b[n.note_id]?.start_time, a[n.note_id]?.start_time); assert.equal(b[n.note_id]?.velocity, a[n.note_id]?.velocity) }
    assert.ok(kept >= 15)
  }
})
test('anchors keep pitch, time, length and velocity at every setting', () => {
  for (const [anchor, every] of [[1, 4], [2, 2], [3, 1]]) for (const seed of SEEDS) for (const density of [-100, 0, 100]) {
    const x = wander(64), y = ids(go(x, { anchor, seed, density, distance: 100, rhythm: 70, touch: 100, reach: 7, contour: 0 }))
    for (const n of x) if (n.start_time % every === 0) assert.deepEqual(y[n.note_id], n)
  }
  assert.notDeepEqual(ids(go(wander(64), { anchor: 0, distance: 100, touch: 100 }))[1], wander(64)[0])
})
test('Keep Shape holds every rise and fall; without it some turn round', () => {
  const x = wander(64), turned = contour => SEEDS.map(seed => { const y = go(x, { contour, seed, distance: 100, rhythm: 0, reach: 7, anchor: 0 }); return y.filter((n, i) => i && Math.sign(n.pitch - y[i - 1].pitch) !== Math.sign(x[i].pitch - x[i - 1].pitch)).length })
  assert.ok(turned(1).every(v => v === 0)); assert.ok(turned(0).every(v => v > 5), `${turned(0)}`)
})
test('pitches move no further than Pitch Reach and stay on the chosen notes', () => {
  const x = wander(64), scale = [...Array(128).keys()].filter(p => minor.scale_intervals.includes((p + 3) % 12)), own = new Set(x.map(n => n.pitch))
  for (const reach of [1, 2, 5]) for (const seed of SEEDS) {
    const o = { reach, seed, distance: 100, rhythm: 0, contour: 0 }, far = y => Math.max(...x.map(n => Math.abs(scale.indexOf(ids(y)[n.note_id].pitch) - scale.indexOf(n.pitch))))
    const y = go(x, o, { scale: minor }); assert.ok(y.every(n => scale.includes(n.pitch))); assert.equal(far(y), reach)
    assert.ok(go(x, { ...o, notes: 1 }).every(n => own.has(n.pitch))); assert.ok(go(x, o).every(n => scale.includes(n.pitch)), 'scale off: note names of the clip')
    assert.ok(go(x, { ...o, notes: 2 }).some(n => !scale.includes(n.pitch)))
  }
})
test('Rhythm is the share of changes that hit rhythm, and Density decides which kind', () => {
  const x = wander(1000, 1), shape = o => { const y = ids(go(x, { distance: 60, touch: 0, contour: 0, ...o })), all = go(x, { distance: 60, touch: 0, contour: 0, ...o }); return { pitch: x.filter(n => y[n.note_id] && y[n.note_id].pitch !== n.pitch).length, time: x.filter(n => !y[n.note_id] || y[n.note_id].start_time !== n.start_time).length, count: all.length, changed: 450 } }
  for (const rhythm of [20, 50, 80]) { const s = shape({ rhythm }); assert.ok(Math.abs(1 - s.pitch / s.changed - rhythm / 100) < 0.06, `${rhythm}: ${JSON.stringify(s)}`) }
  const more = shape({ rhythm: 100, density: 100 }), less = shape({ rhythm: 100, density: -100 }), even = shape({ rhythm: 100 })
  assert.equal(more.count, 1450); assert.equal(more.time, 0); assert.equal(less.count, 550); assert.ok(Math.abs(even.count - 1000) < 40 && even.time > 200, JSON.stringify(even))
  assert.equal(shape({ rhythm: 0 }).time, 0); assert.equal(shape({ rhythm: 50, reach: 0 }).pitch, 0)
})
test('Touch changes only the changed notes, by at most half its value', () => {
  const x = wander(64), y = go(x, { rhythm: 0, reach: 0, touch: 60, distance: 50 }), d = y.map(n => Math.abs(n.velocity - 90)).filter(Boolean)
  assert.equal(d.length, 28); assert.ok(Math.max(...d) <= 30 && Math.min(...d) >= 12); assert.ok(y.some(n => n.velocity > 90) && y.some(n => n.velocity < 90))
})
test('Build gathers the changes at the end', () => {
  const x = wander(256), where = build => { const y = ids(go(x, { build, distance: 25, rhythm: 0, reach: 0, touch: 50 })), t = x.filter(n => y[n.note_id].velocity !== 90).map(n => n.start_time / 128); return t.reduce((a, b) => a + b) / t.length }
  assert.ok(Math.abs(where(0) - 0.5) < 0.08, where(0)); assert.ok(where(50) > 0.6, where(50)); assert.ok(where(100) > 0.8, where(100))
})
test('a line without overlaps stays one, and no pitch ever runs into itself', () => {
  for (const seed of SEEDS) for (const density of [-100, -30, 0, 60, 100]) for (const gap of [0.25, 0.5, 1]) {
    const x = wander(48, gap).map(n => ({ ...n, duration: gap })), y = go(x, { seed, density, distance: 100, rhythm: 80, anchor: seed % 4, contour: seed % 2 }); assert.ok(!overlap(y), `seed ${seed} density ${density} gap ${gap}`)
    assert.ok(!clash(go(chords(), { seed, density, distance: 100, rhythm: 60, anchor: 0, reach: 7 }))); assert.ok(y.every(n => n.start_time >= 0 && n.start_time + n.duration <= 48 * gap + 1e-6))
  }
})
test('rhythm changes stay on the grid and keep a played offset', () => {
  const x = wander(32, 0.5).map(n => ({ ...n, start_time: n.start_time + (n.start_time ? 0.02 : 0) })), y = go(x, { distance: 100, rhythm: 100, seed: 5 })
  assert.ok(y.slice(1).every(n => Math.abs((n.start_time - 0.02) * 4 % 1) < 1e-6 || Math.abs((n.start_time - 0.02) * 4 % 1 - 1) < 1e-6 || n.duration <= 0.25)); assert.ok(y.length !== 32 || y.some((n, i) => n.start_time !== x[i].start_time))
})
test('chords move together, never cross, and keep one anchor when all sit on bars', () => {
  for (const seed of SEEDS) { const y = go(chords(), { seed, distance: 100, rhythm: 0, reach: 3 }); for (let i = 0; i < 12; i += 3) { const c = y.slice(i, i + 3); assert.ok(c.every(n => n.start_time === i / 3 * 4) && c[0].pitch < c[1].pitch && c[1].pitch < c[2].pitch) } assert.deepEqual(y.slice(0, 3), chords().slice(0, 3)); assert.ok(y.some((n, i) => n.pitch !== chords()[i].pitch)) }
})
test('the defaults change a little of everything we would throw at them, and leave most of it', () => {
  const drums = Array.from({ length: 16 }, (_, i) => note(i * 0.25, 0.2, i % 8 === 4 ? 38 : i % 8 === 0 ? 36 : 42, 90, i)), one = Array.from({ length: 16 }, (_, i) => note(i * 0.5, 0.25, 36, 90, i))
  for (const x of [wander(8), wander(32, 0.25), chords(), drums, one]) for (const seed of SEEDS) { const y = go(x, { seed }), k = x.filter(n => y.some(m => m.pitch === n.pitch && m.start_time === n.start_time && m.velocity === n.velocity)).length / x.length; assert.ok(k >= 0.5 && k < 1, `kept ${k}`) }
})
test('the same Seed repeats, others differ, 0 follows Live, and the input is not touched', () => {
  const x = wander(32), before = JSON.stringify(x), s = (seed, c) => JSON.stringify(go(x, { seed }, c)); assert.equal(s(3), s(3)); assert.equal(new Set(SEEDS.map(v => s(v))).size, SEEDS.length); assert.equal(s(0, { seed: 9 }), s(9)); assert.equal(JSON.stringify(x), before)
})
test('muted notes come back as they were; expression fields and ids survive', () => {
  const x = wander(16); x[5].mute = 1; x[6].probability = 0.5; for (const seed of SEEDS) { const y = go(x, { distance: 100, seed, rhythm: 0 }); assert.deepEqual(ids(y)[6], x[5]); assert.equal(ids(y)[7].probability, 0.5); assert.equal(new Set(y.map(n => n.note_id)).size, 16) }
})
test('no notes, one note, any setting at both ends: a valid reply', () => {
  assert.deepEqual(go([]), []); assert.equal(go([note(0, 1, 60)], { distance: 100, anchor: 0, rhythm: 100, density: -100 }).length, 1)
  for (const id of Object.keys(new Patch('mutate').params).filter(k => k !== 'page')) for (const v of [-1e9, 1e9]) for (const x of [wander(24), chords(), [note(0, 4, 0), note(1, 1, 127)]]) { const y = go(x, { distance: 100, [id]: v }); assert.ok(y.length > 0 && !clash(y)); for (const n of y) assert.ok(n.velocity >= 1 && n.velocity <= 127 && n.duration > 0.01 && n.start_time >= 0 && n.pitch >= 0 && n.pitch <= 127 && Number.isInteger(n.pitch)) }
})
test('a held note keeps its length, because no changed note lands on its pitch', () => {
  const x = [note(0, 8, 60), ...wander(15).map((n, i) => ({ ...n, start_time: 0.5 + i * 0.5, note_id: i + 2, pitch: n.pitch === 60 ? 62 : n.pitch }))]
  for (const seed of SEEDS) { const y = ids(go(x, { seed, distance: 100, reach: 4, contour: 0 })); assert.deepEqual(y[1], x[0]) }
})
test('2,000 notes take well under 150 ms of processor time', () => { const p = tool({ distance: 100, rhythm: 50 }), x = wander(2000, 0.25); p.apply(x, clip(500)); const t = process.cpuUsage(), n = 5; for (let i = 0; i < n; i++) p.apply(x, clip(500)); const u = process.cpuUsage(t), ms = (u.user + u.system) / 1000 / n; assert.ok(ms < 150, `${ms} ms`) })
test('the display shows what changed', () => {
  const p = tool({}), empty = new Patch('mutate').hero.paint(); p.apply(wander(16), clip(8)); const [span, done, free] = p.hero.g.V.info; assert.deepEqual([span, done, free], [8, 5, 14]); assert.ok(p.hero.g.V.notes.filter((v, i) => i % 4 === 3 && v >= 2).length >= 3); assert.ok(p.hero.paint().includes('Changed 5 of 14') && empty.length > 100)
  p.apply(wander(2000), clip(1000)); assert.ok(p.hero.g.V.notes.length <= 480); p.hero.paint()
})
