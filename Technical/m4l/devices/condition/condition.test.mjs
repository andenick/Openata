import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Stage, notes, storm } from '../deja/stage.mjs'
import { Patch } from '../../js_harness/patch.mjs'

const plain = { chance: 100, safe: 127, other: 0, cycle: 1, roll: 0, shape: 0 }
const make = (set = {}, o) => { const s = new Stage('condition', o); for (const [k, v] of Object.entries(set)) s.set(k, v); return s }
/** n notes, one every `step` beats, each `len` beats long. */
const hits = (n, { pitch = 42, velocity = 90, step = 0.25, len = 0.1, from = 0 } = {}) => Array.from({ length: n }, (_, i) => [[from + i * step, pitch, velocity], [from + i * step + len, pitch, 0]]).flat()
const play = (s, to, events, from = 0) => { const zero = s.p.clock.now; s.raw(); s.run(from, to, events).still(3000); return notes(s.raw(zero)) }
const at = (list, step = 125) => list.map(n => Math.round(n.t / step)), near = (a, b, e, m) => assert.ok(Math.abs(a - b) <= e, `${m ?? ''} ${a}, expected ${b}`)
const text = l => l.map(n => `${Math.round(n.t)}:${n.pitch}:${n.velocity}`).join(' ')

test('neutral settings pass every note with its time, length and velocity', () => {
  const s = make(plain), z = s.p.clock.now, ev = [[0, 60, 100], [0, 64, 1], [0.3, 60, 0], [0.31, 60, 127], [1, 64, 0], [1.7, 60, 0]]; s.raw(); s.run(0, 2, ev); assert.deepEqual(s.raw(z).map(x => [+x[0].toFixed(3), x[1], x[2]]), ev.map(([b, p, v]) => [+(b * 500).toFixed(3), p, v]))
})
test('the defaults vary a hat line: most notes play, some are ghosts, some roll, none is lost', () => {
  const n = play(make(), 8, hits(32)), starts = new Set(at(n)); for (let i = 0; i < 32; i++) assert.ok(starts.has(i)); assert.ok(n.length > 36 && n.length < 70, `${n.length}`); const g = n.filter(x => x.velocity === 30).length; assert.ok(g >= 4 && g <= 12, `${g} ghosts`)
})
test('Chance plays the stated share, spares loud notes, and each pitch decides for itself', () => {
  for (const chance of [0, 25, 60, 100]) near(play(make({ ...plain, chance }), 250, hits(1000)).length / 1000, chance / 100, 0.04)
  assert.equal(play(make({ ...plain, chance: 0, safe: 100 }), 20, [...hits(40, { velocity: 100 }), ...hits(40, { pitch: 50, velocity: 99 })]).length, 40)
  const n = play(make({ ...plain, chance: 50 }), 64, [...hits(256), ...hits(256, { pitch: 38 })]), a = at(n.filter(x => x.pitch === 42)), b = new Set(at(n.filter(x => x.pitch === 38))); near(a.filter(x => b.has(x)).length / 256, 0.25, 0.08, 'both')
})
test('the same Seed repeats at each start of Live, another differs', () => {
  const s = make({ chance: 50, roll: 40 }), a = text(play(s, 8, hits(32))); assert.equal(text(play(s, 8, hits(32))), a); s.set('seed', 2); assert.notEqual(text(play(s, 8, hits(32))), a)
  const c = make({ chance: 50, roll: 40 }); c.still(900, [[0, 42, 90], [50, 42, 0], [200, 42, 90], [250, 42, 0], [400, 42, 90], [450, 42, 0]]); assert.equal(text(play(c, 8, hits(32)).filter(n => n.t > 120)), a.split(' ').filter(x => parseInt(x) > 120).join(' '))   // playing before Play changes at most the first note
  const b = make({ chance: 50, roll: 40 }, { first: 'tick' }); assert.equal(text(play(b, 8, hits(32))), a)             // even if the first tick comes before the first note
})
test('Cycle counts notes per pitch: turn, except, and turns past the end', () => {
  const go = set => at(play(make({ ...plain, ...set }), 4, hits(16)))
  assert.deepEqual(go({ cycle: 4, turn: 1 }), [0, 4, 8, 12]); assert.deepEqual(go({ cycle: 4, turn: 3 }), [2, 6, 10, 14]); assert.deepEqual(go({ cycle: 3, turn: 5 }), [1, 4, 7, 10, 13]); assert.deepEqual(go({ cycle: 4, turn: 4, flip: 1 }), [0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14])
})
test('Cycle by beats follows the song position, in either order of tick and note, and a little early still counts', () => {
  for (const first of ['keys', 'tick']) {
    const s = make({ ...plain, cycle: 2, turn: 2, count: 1 }, { first }); assert.deepEqual(at(play(s, 16, hits(16, { step: 1 })), 500), [4, 5, 6, 7, 12, 13, 14, 15], first)
    assert.deepEqual(at(play(s, 24, hits(8, { step: 1, from: 16 }), 16), 500), [4, 5, 6, 7])                          // starting at bar 5, turn 1
    assert.equal(play(s, 6, [[3.97, 42, 90], [4.2, 42, 0]]).length, 1); assert.equal(play(s, 6, [[3.9, 42, 90], [4.2, 42, 0]]).length, 0)
  }
  const s = make({ ...plain, cycle: 8, turn: 5, count: 3 }), z = s.p.clock.now; s.still(500, [[0, 42, 90], [100, 42, 0]]); assert.equal(notes(s.raw(z)).length, 1)     // stopped: beats do not count
})
test('a roll divides its length evenly to the hundredth of a ms, at any tempo', () => {
  const spans = [0.125, 0.25, 1 / 3, 0.5, 1]
  for (const tempo of [60, 137]) for (let span = 0; span < 5; span++) for (const h of [2, 3, 8]) {
    const n = play(make({ ...plain, roll: 100, hits: h, span }, { tempo }), 2, [[0.5, 42, 90], [0.51, 42, 0]]), gap = spans[span] * 60000 / tempo / h; assert.equal(n.length, h)
    n.forEach((x, i) => { near(x.t - n[0].t, i * gap, 0.01); near(x.end - x.t, 0.6 * gap, 0.01) })
  }
})
test('the last hit of a roll lasts as long as the key, and Roll Chance is a share', () => {
  const n = play(make({ ...plain, roll: 100, hits: 4 }), 5, [[0, 60, 90], [3, 60, 0]]); near(n.at(-1).end, 1500, 0.01); near(play(make({ ...plain, roll: 30, hits: 2, span: 0 }), 250, hits(1000)).length / 1000, 1.3, 0.045)
})
test('Roll Shape fades or builds, 0 is flat', () => {
  const go = shape => play(make({ ...plain, roll: 100, hits: 5, shape }), 1, [[0, 60, 100], [0.1, 60, 0]]).map(n => n.velocity)
  assert.deepEqual(go(0), [100, 100, 100, 100, 100]); assert.deepEqual(go(-100), [100, 80, 60, 40, 20]); assert.deepEqual(go(100), [20, 40, 60, 80, 100]); assert.deepEqual(go(-50), [100, 90, 80, 70, 60])
})
test('Skipped: silence, ghost, octaves; an octave outside MIDI stays where it is', () => {
  const go = (other, pitch = 60) => play(make({ ...plain, chance: 0, other }), 1, [[0, pitch, 90], [0.5, pitch, 0]]).map(n => [n.pitch, n.velocity, Math.round(n.end)])
  assert.deepEqual([0, 1, 2, 3].map(o => go(o)), [[], [[60, 30, 250]], [[72, 90, 250]], [[48, 90, 250]]]); assert.deepEqual([go(2, 120), go(3, 5)], [[[120, 90, 250]], [[5, 90, 250]]])
})
test('Fill plays and rolls everything; the range leaves other notes alone', () => {
  assert.equal(play(make({ ...plain, chance: 0, cycle: 8, fill: 1, hits: 4 }), 4, hits(16)).length, 64)
  const n = play(make({ ...plain, chance: 0, low: 40, high: 42 }), 2, [36, 40, 42, 43].flatMap(pitch => hits(8, { pitch }))); assert.deepEqual([...new Set(n.map(x => x.pitch))], [36, 43]); assert.equal(n.length, 16)
})
test('rolls longer than the gap to the next note never pile up on one pitch', () => {
  for (const len of [0.05, 0.24, 0.25]) { const s = make({ ...plain, roll: 100, hits: 7, span: 4 }), n = play(s, 4, hits(16, { len })); assert.ok(n.length > 60); assert.deepEqual(s.errors(), []) }                // notes() fails on a start over a sounding note
})
test('two keys on one pitch: letting go of the older one does not cut the newer note', () => {
  const n = play(make({ ...plain, chance: 0, safe: 100, other: 2 }), 5, [[0, 60, 90], [1, 72, 127], [2, 60, 0], [3, 72, 0]]); assert.deepEqual(n.map(x => [x.pitch, x.velocity, Math.round(x.end)]), [[72, 90, 500], [72, 127, 1500]])
})
test('controls that move while a key is down change nothing about that note', () => {
  const s = make({ ...plain, chance: 0, other: 2 }), n = play(s, 3, [[0, 60, 90], [0.5, () => s.set('other', 3).set('chance', 100).set('low', 100)], [1, 60, 0]]); assert.deepEqual(n.map(x => [x.pitch, Math.round(x.end)]), [[72, 500]])
})
test('Stop in the middle of a roll lets it finish and leaves nothing hanging', () => {
  const s = make({ ...plain, roll: 100, hits: 8, span: 4 }), z = s.p.clock.now; s.raw(); s.run(0, 0.3, [[0, 60, 90]]); s.p.note(60, 0); s.still(2000); const n = notes(s.raw(z)); assert.equal(n.length, 8); assert.ok(n.at(-1).end < 501)
})
test('without the Live API and scheduler time: tempo falls back, nothing sticks', () => {
  assert.equal(play(make({ ...plain, roll: 100 }, { live: 'nothing' }), 1, hits(2)).length, 6)
  const s = make({ ...plain, roll: 100, hits: 2, span: 4 }, { live: false, tempo: 90 }), n = play(s, 4, [[2, 60, 90], [2.1, 60, 0]]); near(n[1].t - n[0].t, 60000 / 90 / 2, 0.01)
})
test('every parameter at both ends and 2,000 notes: legal output, nothing stuck', () => {
  for (const id of Object.keys(new Patch('condition').params)) for (const v of [-1e9, 1e9]) for (const pitch of [0, 127]) play(make({ [id]: v }), 4, [...hits(8, { pitch }), ...hits(8, { velocity: 127 })])
  play(make({ roll: 100, span: 4 }), 52, [...hits(1000, { step: 0.05, len: 0.04 }), ...hits(1000, { pitch: 43, step: 0.05, len: 0.05 })])
})
test('150 storms of keys, controls, starts, stops, jumps and tempo changes: starts and ends of a pitch always alternate', () => {
  const params = Object.keys(new Patch('condition').params); let total = 0
  for (let i = 0; i < 150; i++) { const s = storm('condition', i, { params, keys: [40, 48] }); total += notes(s.raw()).length; assert.deepEqual(s.errors(), []) }
  assert.ok(total > 5000, `${total}`)
})
test('the display foretells the next notes exactly', () => {
  const s = make({ chance: 50, roll: 40, hits: 3, other: 0 }); play(s, 1, hits(1)); const told = s.p.hero.g.V.ahead.filter((_, i) => i % 2 === 0), n = play(s, 4, hits(12)), starts = new Set(n.map(x => x.t / 125).filter(x => Math.abs(x - Math.round(x)) < 1e-4).map(Math.round))
  assert.deepEqual(told, Array.from({ length: 12 }, (_, i) => +starts.has(i))); assert.match(s.p.hero.paint(), /next 12 notes/)
})
