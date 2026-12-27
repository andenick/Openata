import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Stage, notes, storm } from '../deja/stage.mjs'
import { Patch } from '../../js_harness/patch.mjs'

const make = (set = {}, o) => { const s = new Stage('echoes', o); for (const [k, v] of Object.entries(set)) s.set(k, v); return s }
/** Keys at [ms, pitch, velocity] with Live stopped, then silence. */
const play = (s, events, wait = 30000) => { const zero = s.p.clock.now; s.raw(); s.still(events.at(-1)[0] + wait, events); return notes(s.raw(zero)) }
const one = (pitch = 60, velocity = 100, len = 100) => [[0, pitch, velocity], [len, pitch, 0]]
const near = (a, b, e, m) => assert.ok(Math.abs(a - b) <= e, `${m ?? ''} ${a}, expected ${b}`), pitches = l => l.map(n => n.pitch), text = l => l.map(n => `${Math.round(n.t)}:${n.pitch}:${n.velocity}`).join(' ')
const even = { step: 0, feedback: 100 }

test('the defaults turn one note into a figure in the scale that rises and comes back', () => {
  const n = play(make(), one()); assert.deepEqual(pitches(n), [60, 64, 67, 71, 67, 64]); assert.deepEqual(n.map(x => x.velocity), [100, 80, 64, 51, 41, 33]); n.forEach((x, i) => near(x.t, i * 375, 0.01))
})
test('no echoes: every note passes with its time, length and velocity', () => {
  const ev = [[0, 60, 100], [0, 64, 1], [130, 60, 0], [140, 60, 127], [500, 64, 0], [700, 60, 0]]; for (const set of [{ repeats: 0 }, { chance: 0 }]) { const s = make(set), z = s.p.clock.now; s.raw(); s.still(900, ev); assert.deepEqual(s.raw(z), ev) }
})
test('Time: every note value at any tempo, and Free, to a hundredth of a ms', () => {
  const beats = [0, 0.125, 1 / 6, 0.25, 1 / 3, 0.5, 2 / 3, 0.75, 1, 1.5, 2]
  for (const tempo of [60, 120, 173.5]) for (let t = 0; t < 11; t++) { const n = play(make({ ...even, time: t, free: 333, repeats: 6 }, { tempo }), one(60, 100, 20)), gap = t ? beats[t] * 60000 / tempo : 333; assert.equal(n.length, 7); n.forEach((x, i) => near(x.t, i * gap, 0.01)) }
})
test('a tempo change in Live moves the next echoes', () => { const s = make({ ...even, time: 8, repeats: 1 }); s.live('tempo', 60); near(play(s, one())[1].t, 1000, 0.01) })
test('Bounce is a geometric series: each gap is 0.6 of the last at -100, 1 / 0.6 at 100', () => {
  for (const [bounce, q] of [[-100, 0.6], [-50, 0.6 ** 0.5], [100, 1 / 0.6]]) { const n = play(make({ ...even, time: 8, repeats: 5, bounce }), one(60, 100, 10)); assert.equal(n.length, 6); for (let i = 2; i < 6; i++) near((n[i].t - n[i - 1].t) / (n[i - 1].t - n[i - 2].t), q, 1e-6) }
  const n = play(make({ ...even, time: 8, repeats: 16, bounce: -100 }), one(60, 100, 5)); assert.ok(n.length > 7 && n.length < 12); assert.ok(n.at(-1).t - n.at(-2).t >= 12); assert.ok(play(make({ ...even, time: 10, repeats: 16, bounce: 100 }), one()).at(-1).t <= 20000)
})
test('pitch: scale steps in the scale of the Set, semitones, down, and Turn After', () => {
  const go = (set, scale) => pitches(play(make({ repeats: 8, turn: 16, ...set }, scale && { set: scale }), one())).slice(1), a = { root_note: 9, scale_intervals: [0, 3, 5, 7, 10] }
  assert.deepEqual(go({ step: 1 }), [62, 64, 65, 67, 69, 71, 72, 74]); assert.deepEqual(go({ step: 1 }, a), [62, 64, 67, 69, 72, 74, 76, 79]); assert.deepEqual(go({ step: -1 }), [59, 57, 55, 53, 52, 50, 48, 47])
  assert.deepEqual(go({ step: 7, unit: 1 }).slice(0, 4), [67, 74, 81, 88]); assert.deepEqual(go({ step: 1, unit: 1, turn: 2 }), [61, 62, 61, 60, 61, 62, 61, 60]); assert.deepEqual(go({ step: 0 }), Array(8).fill(60))
  assert.deepEqual(pitches(play(make({ step: 1, turn: 16, repeats: 3 }), one(61))), [61, 62, 64, 65])                               // from outside the scale
  assert.deepEqual(pitches(play(make({ step: 12, unit: 1, turn: 16, repeats: 9 }), one(100))), [100, 112, 124])                      // no notes above MIDI
})
test('velocity: Feedback multiplies, Accent Every restores, fading below 1 ends the trail', () => {
  const v = set => play(make({ step: 0, repeats: 6, ...set }), one()).map(n => n.velocity); assert.deepEqual(v({ feedback: 50 }), [100, 50, 25, 13, 6, 3, 2]); assert.deepEqual(v({ feedback: 50, accent: 3 }), [100, 50, 25, 100, 6, 3, 100]); assert.deepEqual(v({ feedback: 120 }), [100, 120, 127, 127, 127, 127, 127])
  assert.equal(play(make({ step: 0, repeats: 16, feedback: 10 }), one()).length, 3)
})
test('Chance is a share and repeats from the Seed at each start of Live', () => {
  const s = make({ ...even, chance: 40, repeats: 10, time: 1 }), many = Array.from({ length: 200 }, (_, i) => [[i * 1000, 60, 90], [i * 1000 + 10, 60, 0]]).flat(); near((play(s, many).length - 200) / 2000, 0.4, 0.035)
  const go = (s, first) => { const z = s.p.clock.now; s.raw(); s.run(0, 4, [0, 1, 2, 3].flatMap(b => [[b, 60, 90], [b + 0.1, 60, 0]])).still(4000); return text(notes(s.raw(z))) }
  const late = x => x.split(' ').filter(y => parseInt(y) > 999).join(' '), dirty = go(s), a = go(s); assert.equal(go(s), a); assert.equal(late(dirty), late(a))   // playing before Play changes at most the first note
  s.set('seed', 2); assert.notEqual(go(s), a); assert.equal(go(make({ ...even, chance: 40, repeats: 10, time: 1 }, { first: 'tick' })), a)
})
test('Echo Length: as played, or a share of the gap', () => {
  const len = (length, key) => play(make({ step: 1, turn: 16, repeats: 3, length }), one(60, 100, key)).slice(1).map(n => Math.round(n.end - n.t)); assert.deepEqual(len(0, 200), [199, 199, 199]); assert.deepEqual(len(0, 1500), [1499, 1499, 1499]); assert.deepEqual([1, 2, 3].map(l => len(l, 1500)[0]), [93, 187, 374])
})
test('Dry off leaves only the echoes', () => assert.deepEqual(pitches(play(make({ dry: 0 }), one())), [64, 67, 71, 67, 64]))
test('echoes of a held note at its own pitch strike it again and ring until the last one ends', () => {
  const n = play(make({ ...even, repeats: 3 }), one(60, 100, 2000)); assert.equal(n.length, 4); n.slice(0, 3).forEach((x, i) => near(x.end, n[i + 1].t - 1, 0.02)); near(n[3].end, 3 * 375 + 1999, 0.01)
})
test('repeated notes that meet their own echoes: one echo per moment, no gaps, starts and ends alternate', () => {
  const keys = Array.from({ length: 16 }, (_, i) => [[i * 250, 42, 90], [i * 250 + 250, 42, 0]]).flat().sort((a, b) => a[0] - b[0] || a[2] - b[2]), go = dry => play(make({ ...even, time: 5, repeats: 4, dry }), keys)
  assert.deepEqual(go(0).map(x => Math.round(x.t / 250)), Array.from({ length: 19 }, (_, i) => i + 1)); const n = go(1); assert.equal(n.filter(x => x.end - x.t > 1).length, 20)
  assert.equal(n.length, 35)                                       // 15 played notes fall on an echo planned before; the played one follows within the same ms and wins
  assert.ok(n.filter(x => x.end - x.t <= 1).every(x => x.end - x.t < 0.02))
})
test('controls that move under a held key: every echo still ends', () => {
  const s = make({ repeats: 8 }); const n = play(s, [[0, 60, 100], [100, () => s.set('time', 1).set('repeats', 0).set('step', -5).set('length', 2)], [900, 60, 0]].map(x => x)); assert.equal(n.length, 9); assert.ok(n.slice(1).every(x => x.end - x.t > 1 && x.end <= x.t + 900))
})
test('Stop: the trail rings out and nothing hangs', () => { const s = make({ time: 8 }), z = s.p.clock.now; s.raw(); s.run(0, 1.2, [[1, 60, 90]]); s.p.note(60, 0); s.still(6000); const n = notes(s.raw(z)); assert.equal(n.length, 6); near(n.at(-1).t, 3000, 0.01) })
test('without the Live API the clock gives the tempo; without scheduler time it still works', () => {
  const s = make({ ...even, repeats: 1, time: 8 }, { live: false, tempo: 90 }); s.run(0, 4); near(play(s, one())[1].t, 60000 / 90, 0.01); assert.equal(play(make({}, { live: 'nothing' }), one()).length, 6)
})
test('every parameter at both ends, 128 keys and 2,000 notes: legal output, nothing stuck', () => {
  for (const id of Object.keys(new Patch('echoes').params)) for (const v of [-1e9, 1e9]) for (const p of [0, 60, 127]) play(make({ [id]: v, repeats: id === 'repeats' ? v : 16 }), one(p))
  play(make(), [...Array.from({ length: 128 }, (_, i) => [0, i, 100]), ...Array.from({ length: 128 }, (_, i) => [50, i, 0])]); play(make({ repeats: 3 }), Array.from({ length: 2000 }, (_, i) => [i * 11, 40 + (i >> 1) * 7 % 40, i % 2 ? 0 : 100]))
})
test('100 storms of keys, controls, starts, stops, jumps and tempo changes: starts and ends of a pitch always alternate', () => {
  const params = Object.keys(new Patch('echoes').params); let total = 0
  for (let i = 0; i < 100; i++) { const s = storm('echoes', i, { params, keys: [55, 67] }); s.still(20000); total += notes(s.raw()).length; assert.deepEqual(s.errors(), []) }
  assert.ok(total > 8000, `${total}`)
})
test('the display shows the trail that is played', () => {
  const s = make({ chance: 60, repeats: 8 }), n = play(s, one(62)).slice(1), t = [...s.p.hero.g.V.trail]; assert.equal(t[0], 62); assert.equal((t.length - 1) / 3, n.length); n.forEach((x, i) => { near(x.t, t[1 + 3 * i], 0.01); assert.equal(x.pitch - 62, t[2 + 3 * i]) }); assert.match(s.p.hero.paint(), /Ripple/); s.set('repeats', 0); assert.match(s.p.hero.paint(), /no echoes/)
})
