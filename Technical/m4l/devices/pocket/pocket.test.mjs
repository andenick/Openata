import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const line = (n = 16, step = 0.25, pitch = 60) => Array.from({ length: n }, (_, i) => ({ note_id: i + 1, pitch, start_time: i * step, duration: step * 0.8, velocity: 90, mute: 0, probability: 1, velocity_deviation: 0, release_velocity: 64 }))
const chord = () => [64, 60, 67].map((pitch, i) => ({ note_id: i + 1, pitch, start_time: 1, duration: 1, velocity: 90 }))
const still = o => { const p = new Patch('pocket'); for (const [k, v] of Object.entries({ swing: 50, lean: 0, loose: 0, accent: 0, touch: 0, strum: 0, length: 100, ...o })) p.set(k, v); return p }
const near = (a, b, tol = 1e-9, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b}`)
const byId = l => [...l].sort((a, b) => a.note_id - b.note_id)

test('everything at rest returns the notes unchanged, with their ids and expression', () => {
  const x = line(), y = byId(still().apply(x)); y.forEach((n, i) => { near(n.start_time, x[i].start_time); near(n.duration, x[i].duration); assert.equal(n.velocity, 90); assert.equal(n.note_id, i + 1); assert.equal(n.release_velocity, 64) })
})
test('swing 66.7 puts the off-beat on the triplet, 75 on the dotted note', () => {
  const at = (s, g = 0, step = 0.25) => byId(still({ swing: s, pair: g }).apply(line(16, step)))[1].start_time
  near(at(66.6667), 1 / 3, 1e-5); near(at(75), 0.375); near(at(66.6667, 1, 0.5), 2 / 3, 1e-5)
})
test('swing keeps on-beats in place and never changes the order', () => {
  const y = byId(still({ swing: 75 }).apply(line(32, 0.125))); y.forEach((n, i) => { if (i % 4 === 0) near(n.start_time, i * 0.125); if (i) assert.ok(n.start_time > y[i - 1].start_time) })
})
test('lean shifts by a share of a sixteenth and stops at the selection start', () => {
  near(byId(still({ lean: 40 }).apply(line()))[4].start_time, 1.1); const y = byId(still({ lean: -40 }).apply(line())); near(y[4].start_time, 0.9); near(y[0].start_time, 0)
})
test('loose has the stated size, stays centred, and drifts rather than jumps', () => {
  const n = 2000, y = byId(still({ loose: 100 }).apply(line(n, 1))), e = y.map((v, i) => v.start_time - i).slice(1), mean = e.reduce((a, b) => a + b) / e.length, sd = Math.sqrt(e.reduce((a, b) => a + (b - mean) ** 2, 0) / e.length)
  near(mean, 0, 0.006); near(sd, 0.04, 0.008); const r = e.slice(1).reduce((a, v, i) => a + (v - mean) * (e[i] - mean), 0) / e.length / sd ** 2; assert.ok(r > 0.6 && r < 0.85, `neighbour correlation ${r}`)
  assert.ok(Math.max(...e.map(Math.abs)) <= 0.1 + 1e-9)
})
test('chords stay together under loose, and strum spreads them in pitch order', () => {
  const t = l => Object.fromEntries(l.map(n => [n.pitch, n.start_time])); let c = t(still({ loose: 100 }).apply(chord())); near(c[60], c[64]); near(c[60], c[67])
  c = t(still({ strum: 50 }).apply(chord())); near(c[60], 1); near(c[64], 1.03); near(c[67], 1.06); c = t(still({ strum: -50 }).apply(chord())); near(c[67], 1); near(c[60], 1.06)
})
test('accent raises beats above the notes between them', () => { const y = byId(still({ accent: 100 }).apply(line())).map(n => n.velocity); assert.ok(y[0] > y[4] && y[4] > y[2] && y[2] > y[1]); near(y[0], 117) })
test('repeated notes never overlap, at any length', () => {
  for (const seed of [1, 2, 3]) { const y = still({ length: 200, loose: 100, lean: 50, swing: 75, seed }).apply(line(64)).sort((a, b) => a.start_time - b.start_time); y.forEach((n, i) => { if (y[i + 1]) assert.ok(n.start_time + n.duration <= y[i + 1].start_time + 0.0040, `note ${i}`) }) }
})
test('the same seed gives the same performance; the input is not changed', () => {
  const x = line(), copy = JSON.stringify(x), go = seed => JSON.stringify(still({ loose: 80, touch: 80, seed }).apply(x)); assert.equal(go(3), go(3)); assert.notEqual(go(3), go(4)); assert.equal(JSON.stringify(x), copy)
})
test('no notes, one note and extreme settings all give a valid reply', () => {
  assert.deepEqual(still().apply([]), []); const ids = Object.keys(new Patch('pocket').params).filter(k => k !== 'page')
  for (const id of ids) for (const v of [-1e9, 1e9]) { const y = still({ [id]: v }).apply(line()); assert.equal(y.length, 16); for (const n of y) assert.ok(n.velocity >= 1 && n.velocity <= 127 && n.duration > 0 && n.start_time >= 0) }
})
// Processor time, not clock time, so a busy machine cannot fail it. Measured: about 27 ms.
test('2,000 notes take under 80 ms of processor time', () => { const p = still({ loose: 50 }), x = line(2000, 0.05), t = process.cpuUsage(); p.apply(x); const u = process.cpuUsage(t), ms = (u.user + u.system) / 1000; assert.ok(ms < 80, `${ms} ms`) })
test('the display gets the written and played times', () => { const p = still({ swing: 75 }), empty = p.hero.paint(); p.apply(line(8)); assert.equal(p.hero.g.V.notes.length, 24); assert.ok(p.hero.paint().length > 100 && empty.length > 100) })
