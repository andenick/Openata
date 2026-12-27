import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Stage, notes, storm, rng } from '../deja/stage.mjs'
import { Patch } from '../../js_harness/patch.mjs'

const make = (set = {}, o) => { const s = new Stage('patternarp', o); for (const [k, v] of Object.entries(set)) k === 'steps' ? v.forEach((x, i) => s.set(`step_${'abcdefghijklmnop'[i]}`, x)) : s.set(k, v); return s }
const CHORD = [64, 60, 67], down = (at = 0, chord = CHORD, v = 80) => chord.map(p => [at, p, v]), up = (at, chord = CHORD) => chord.map(p => [at, p, 0])
const play = (s, from, to, events = [...down(from), ...up(to)]) => { const zero = s.p.clock.now; s.raw(); s.run(from, to, events).still(3000); return notes(s.raw(zero)) }
const pitches = l => l.map(n => n.pitch), at = (l, step = 125) => l.map(n => Math.round(n.t / step)), near = (a, b, e, m) => assert.ok(Math.abs(a - b) <= e, `${m ?? ''} ${a}, expected ${b}`)
const flat = { accent: 0 }

test('the default pattern over a triad', () => { const n = play(make(flat), 0, 4); assert.deepEqual(pitches(n), [60, 67, 64, 72, 60, 67, 76, 60, 67, 64, 72, 60, 67, 76]); assert.deepEqual(at(n), [0, 1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14]) })
test('steps pick notes from the lowest whatever the order of keys; larger numbers go up in octaves; 0 rests; 9 is the chord', () => {
  const go = (steps, chord) => { const s = make({ ...flat, length: steps.length, steps }); const n = play(s, 0, steps.length / 4, [...down(0, chord), ...up(steps.length / 4, chord)]); return n.map(x => [Math.round(x.t / 125), x.pitch]) }
  assert.deepEqual(go([1, 2, 3, 4, 5, 6, 7, 8], [67, 60, 64]).map(x => x[1]), [60, 64, 67, 72, 76, 79, 84, 88]); assert.deepEqual(go([1, 2, 3, 4], [50]).map(x => x[1]), [50, 62, 74, 86]); assert.deepEqual(go([0, 9, 0, 1], [60, 64]), [[1, 60], [1, 64], [3, 60]])
  assert.deepEqual(go([8, 8], [120, 127]).map(x => x[1]), [127, 127])                                                                       // past the top of MIDI: down by octaves
})
test('every step starts on its exact time, for all rates, with swing, at any tempo', () => {
  const beats = [1, 0.75, 0.5, 1 / 3, 0.25, 1 / 6, 0.125]
  for (const tempo of [60, 120, 173.5]) for (let r = 0; r < 7; r++) for (const swing of [50, 67]) {
    const n = play(make({ ...flat, steps: [1, 2, 3, 4, 5, 6, 7, 8], rate: r, swing, gate: 40 }, { tempo }), 0, 12), size = beats[r] * 60000 / tempo; assert.equal(n.length, Math.ceil(12 / beats[r] - 1e-9))
    n.forEach((x, i) => { near(x.t, (i + (i % 2) * (swing - 50) / 50) * size, 0.01, `rate ${r}`); near(x.end - x.t, 0.4 * size, 0.01, 'length') })
  }
})
test('Length, Shift and Octaves', () => {
  const steps = [1, 2, 3, 4, 5, 6, 7, 8]; assert.deepEqual(pitches(play(make({ ...flat, steps, length: 3 }), 0, 2)), [60, 64, 67, 60, 64, 67, 60, 64]); assert.deepEqual(pitches(play(make({ ...flat, steps, length: 3, shift: 4 }), 0, 1)), [64, 67, 60, 64])
  assert.deepEqual(pitches(play(make({ ...flat, steps, length: 2, octaves: 3 }), 0, 2)), [60, 64, 72, 76, 84, 88, 60, 64])
})
test('polymeter: accents keep their own length against the pattern, and Amount scales both ways', () => {
  const n = play(make({ steps: Array(16).fill(1), length: 5, accent_len: 3, accent: 100 }), 0, 8); n.forEach((x, i) => assert.equal(x.velocity, i % 3 ? 40 : 127)); assert.equal(n.length, 32)
  assert.ok(play(make({ accent: 0 }), 0, 4).every(x => x.velocity === 80)); assert.ok(play(make({ accent_len: 0, accent: 100 }), 0, 4).every(x => x.velocity === 80)); assert.ok(play(make({ accent_len: 1, accent: 50 }), 0, 4).every(x => x.velocity === 104))
})
test('the pattern keeps its place in the song, unless Restart is on', () => {
  const steps = [1, 2, 3, 4, 5], ev = [...down(1.4), ...up(3)], go = restart => pitches(play(make({ ...flat, steps, length: 5, restart }), 1, 3, ev))
  assert.deepEqual(go(0), [64, 67, 72, 76, 60, 64]); assert.deepEqual(go(1), [60, 64, 67, 72, 76, 60])                                          // step 6 of the song is step 2 of five
  const s = make({ ...flat, steps, length: 5, restart: 1 }); assert.deepEqual(pitches(play(s, 2, 4, [...down(2), ...up(2.99), ...down(3), ...up(4)])), [60, 64, 67, 72, 60, 64, 67, 72])
})
test('Latch goes on after release, takes a new chord whole, and ends when switched off', () => {
  const s = make({ ...flat, steps: [1, 2, 3], length: 3, latch: 1 }), n = play(s, 0, 4.5, [...down(0), ...up(0.2), ...down(1.5, [72, 76, 79]), ...up(1.6, [72, 76, 79]), [3, () => s.set('latch', 0)]])
  assert.deepEqual(pitches(n), [60, 64, 67, 60, 64, 67, 72, 76, 79, 72, 76, 79])
})
test('with Latch on, Stop is silent, and Play picks the chord up again', () => {
  const s = make({ ...flat, latch: 1 }), z = s.p.clock.now; s.raw(); s.run(0, 1, [...down(0), ...up(0.5)]).still(3000); const n = notes(s.raw(z)); assert.equal(n.length, 4); assert.ok(n.every(x => x.end < 751)); assert.deepEqual(pitches(play(s, 0, 1, [])), [60, 67, 64, 72])
})
test('a chord change on the beat plays the new chord, whether keys or clock come first', () => {
  const B = [62, 65, 69], ev = [...down(0), ...up(1), ...down(1, B), ...up(2, B)], go = (first, restart) => play(make({ ...flat, steps: [1, 2, 3, 4], length: 4, restart }, { first, lateTask: () => 1 }), 0, 3, ev).filter(n => n.end - n.t > 4)
  for (const restart of [0, 1]) { const a = go('keys', restart), b = go('tick', restart); assert.deepEqual(pitches(a), [60, 64, 67, 72, 62, 65, 69, 74]); assert.deepEqual(pitches(b), pitches(a)); b.forEach((n, i) => near(n.t, a[i].t, 3)) }
})
test('a chord played by hand just after the beat still gets its first step', () => {
  const n = play(make(flat), 0, 1, [[0.03, 60, 80], [0.035, 64, 80], [0.04, 67, 80], ...up(1)]); assert.equal(n[0].pitch, 60); assert.ok(n[0].t < 20); assert.equal(n.length, 4); assert.equal(play(make(flat), 0, 1, [...down(0.2), ...up(1)]).length, 3)
})
test('with Live stopped the arpeggio runs from its first step, evenly though Tasks are late, and ends with the keys', () => {
  const r = rng(9), s = make(flat, { lateTask: () => r() * 10 }), z = s.p.clock.now; s.raw(); s.still(1000, [[0, 60, 80], [4, 64, 80], [7, 67, 80], [990, 60, 0], [992, 64, 0], [995, 67, 0]]).still(1000); const n = notes(s.raw(z))
  assert.deepEqual(pitches(n).slice(0, 7), [60, 67, 64, 72, 60, 67, 76]); n.forEach((x, i) => near(x.t - n[0].t, (i > 6 ? i + 1 : i) * 125, 0.01)); assert.ok(n[0].t < 40 && n.at(-1).t < 1040)
})
test('Play pressed under held keys: over to Live\'s clock, nothing doubled, nothing stuck', () => {
  const s = make({ ...flat, gate: 100, restart: 1 }), z = s.p.clock.now; s.raw(); s.still(810, down().map(([, p, v]) => [0, p, v])); const t = s.p.clock.now - z; s.run(0, 2, up(2)).still(500); const n = notes(s.raw(z)).filter(x => x.t > t - 0.01 && Math.abs((x.t - t) / 125 - Math.round((x.t - t) / 125)) < 1e-4); assert.deepEqual(pitches(n), [60, 67, 64, 72, 60, 67, 76])
})
test('handing over between the two clocks at any moment never ends a note before it starts', () => {
  for (let t = 300; t < 420; t += 2.5) { const s = make({ ...flat, gate: 15, rate: 5, steps: [1, 2, 3, 4, 5, 6, 7, 8] }); s.raw(); s.still(t, [[0, 60, 80]]).run(0, 0.5).still(400); s.p.note(60, 0); s.still(900); notes(s.raw(), { over: true }) }
})
test('with Restart, Play begins at the first step wherever the song is', () => {
  const s = make({ ...flat, latch: 1, restart: 1 }); play(s, 0, 1, [...down(0), ...up(0.5)]); assert.deepEqual(pitches(play(s, 5, 6, [])), [60, 67, 64, 72])
})
test('Stop under held keys lets the arpeggio run on by itself, and it ends with the keys', () => {
  const s = make(flat), z = s.p.clock.now; s.raw(); s.run(0, 1, down()).still(2000); for (const p of CHORD) s.p.note(p, 0); s.still(1000); const n = notes(s.raw(z)); assert.ok(n.length > 14 && n.length < 20, `${n.length}`); assert.ok(n.at(-1).t < 2560)
})
test('Chance is a share, and the same Seed leaves out the same steps', () => {
  const go = (chance, seed = 1) => at(play(make({ ...flat, steps: Array(16).fill(1), chance, seed }), 0, 128)); near(go(50).length / 512, 0.5, 0.06); near(go(80).length / 512, 0.8, 0.05); assert.equal(go(0).length, 0); assert.deepEqual(go(50), go(50)); assert.notDeepEqual(go(50), go(50, 2))
})
test('loops, jumps and long gates: no step lost, no pitch doubled, legato runs into the next note', () => {
  const s = make({ ...flat, gate: 150, steps: [1, 2, 3, 4], length: 4 }), z = s.p.clock.now; s.raw(); s.run(0, 4, down()); s.run(2, 4); s.run(33, 34, up(34)); s.still(900); const n = notes(s.raw(z)); assert.deepEqual(at(n), Array.from({ length: 28 }, (_, i) => i)); n.slice(0, 20).forEach(x => near(x.end - x.t, 187.5, 0.01))
})
test('the first tick one interval late, a missing Live API, and a missing scheduler time are survived', () => {
  assert.equal(play(make(flat), 1 / 16, 1, [...down(1 / 16), ...up(1)]).length, 4); assert.equal(play(make(flat, { live: 'nothing' }), 0, 2).length, 7)
  const s = make({ ...flat, steps: Array(16).fill(1), rate: 3 }, { live: false, tempo: 90 }); s.run(0, 1); play(s, 1, 4).forEach((x, i) => near(x.t, i * 60000 / 90 / 3, 0.01))
})
test('every parameter at both ends, no keys, 128 keys and 2,000 notes: legal output, nothing stuck', () => {
  for (const id of Object.keys(new Patch('patternarp').params)) for (const v of [-1e9, 1e9]) { const s = make({ [id]: v }); play(s, 0, 4, [...down(0, [0, 1, 126, 127]), ...up(4, [0, 1, 126, 127])]); s.set('latch', 0); s.still(9000); s.raw() }
  assert.equal(play(make(), 0, 4, []).length, 0); const all = Array.from({ length: 128 }, (_, i) => i); assert.equal(play(make({ ...flat, steps: [9], length: 1 }), 0, 1, [...down(0, all), ...up(1, all)]).length, 512)
  play(make(), 0, 26, Array.from({ length: 2000 }, (_, i) => [i / 80, 40 + (i >> 1) * 7 % 40, i % 2 ? 0 : 100]))
})
test('100 storms of keys, controls, starts, stops, jumps and tempo changes leave no note hanging', () => {
  const params = Object.keys(new Patch('patternarp').params).filter(x => x !== 'latch'); let total = 0
  for (let i = 0; i < 100; i++) { const s = storm('patternarp', i, { params: i % 3 ? params : [...params, 'latch', 'latch', 'latch'] }); s.set('latch', 0); s.still(25000); total += notes(s.raw(), { over: true }).length; assert.deepEqual(s.errors(), []); s.still(3000); assert.equal(s.raw().filter(x => x[2]).length, 0, `storm ${i} goes on`) }
  assert.ok(total > 1500, `${total}`)
})
test('the display follows the pattern and shows how far the accents have drifted', () => {
  const s = make(); s.run(0, 2.9, down()); assert.deepEqual([...s.p.hero.g.V.now], [3, 2, 3]); assert.match(s.p.hero.paint(), /8 : 3/); s.set('step_a', 9).set('length', 1); s.p.hero.paint()
})
