import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Stage, notes, storm, rng } from './stage.mjs'
import { Patch } from '../../js_harness/patch.mjs'

const make = (set = {}, o) => { const s = new Stage('deja', o); for (const [k, v] of Object.entries(set)) s.set(k, v); return s }
const tune = (s, from, to, events, up) => { const zero = s.p.clock.now; s.raw(); s.run(from, to, events); if (up) for (let k = 0; k < 128; k++) s.p.note(k, 0); s.still(3000); return notes(s.raw(zero)) }
const grid = (list, step = 125) => list.map(n => Math.round(n.t / step)), text = l => l.map(n => `${Math.round(n.t)}:${n.pitch}:${n.velocity}`).join(' ')
const every = { density: 100, vary: 0 }, near = (a, b, e, m) => assert.ok(Math.abs(a - b) <= e, `${m ?? ''} ${a}, expected ${b}`)

test('the defaults play at once, in the scale, and most of the loop comes back', () => {
  const n = tune(make(), 0, 32); assert.ok(n.length > 60 && n.length < 128, `${n.length}`); assert.ok(n[0].t < 1)
  assert.ok(n.every(x => [0, 2, 4, 5, 7, 9, 11].includes(x.pitch % 12) && x.pitch >= 48 && x.pitch <= 72)); assert.ok(new Set(n.map(x => x.pitch)).size >= 5)
})
test('every step starts on its exact time, for all rates, with swing, at any tempo', () => {
  const beats = [1, 0.75, 0.5, 1 / 3, 0.25, 1 / 6, 0.125]
  for (const tempo of [60, 120, 173.5]) for (let r = 0; r < 7; r++) for (const swing of [50, 67]) {
    const n = tune(make({ ...every, rate: r, swing, gate: 50 }, { tempo }), 0, 12), size = beats[r] * 60000 / tempo; let worst = 0
    assert.equal(n.length, Math.ceil(12 / beats[r] - 1e-9), `${tempo} ${r}`)
    n.forEach((x, i) => { worst = Math.max(worst, Math.abs(x.t - (i + (i % 2) * (swing - 50) / 50) * size)) }); assert.ok(worst < 0.01, `rate ${r} swing ${swing}: ${worst} ms off`)
    n.forEach(x => near(x.end - x.t, size / 2, 0.02, 'length'))
  }
})
test('Lock 100 repeats exactly, 0 never does, and between them the share is right', () => {
  const home = tune(make({ ...every, lock: 100, pull: 0, spread: 24 }), 0, 2).map(n => n.pitch), same = lock => { const n = tune(make({ ...every, lock, pull: 0, spread: 24 }), 0, 512); let k = 0; for (let i = 8; i < n.length; i++) k += n[i].pitch === home[i % 8]; return k / (n.length - 8) }
  // An unlocked note may match by chance; two draws from the triangle of half width 24 st agree in about 3 % of cases.
  assert.equal(same(100), 1); assert.ok(same(0) < 0.07, `${same(0)}`); near(same(50), 0.515, 0.04); near(same(80), 0.806, 0.03)
})
test('the same settings and place give the same notes; another seed gives others', () => {
  const go = seed => text(tune(make({ seed, lock: 60 }), 16, 32)); assert.equal(go(3), go(3)); assert.notEqual(go(3), go(4))
  const s = make({ lock: 60 }), a = text(tune(s, 4, 12)); tune(s, 0, 7); assert.equal(text(tune(s, 4, 12)), a)          // rewinding too, because Evolve is off
})
test('Evolve: the melody wanders, Lock 100 keeps what is heard, and Seed brings the start back', () => {
  const s = make({ ...every, evolve: 1, lock: 100 }), home = text(tune(s, 0, 2)); s.set('lock', 0); tune(s, 0, 6); const last = tune(s, 6, 8).map(n => n.pitch); s.set('lock', 100)
  assert.deepEqual(tune(s, 0, 4).map(n => n.pitch), [...last, ...last]); assert.notDeepEqual(last, tune(make({ ...every, lock: 100 }), 0, 2).map(n => n.pitch))
  s.set('seed', 1).set('seed', 57); assert.equal(text(tune(s, 0, 2)), home)
})
test('Density adds notes without changing the others, 0 is silent, 100 has no rests', () => {
  let last = new Set(); for (const density of [0, 20, 40, 60, 80, 100]) { const now = new Set(text(tune(make({ density, lock: 0 }), 0, 64)).split(' ').filter(Boolean)); for (const x of last) assert.ok(now.has(x)); near(now.size / 256, density / 100, 0.07); last = now }
  assert.equal(last.size, 256)
})
test('Spread is the furthest distance and Bias moves the mean as the triangle says (mode / 3)', () => {
  for (const bias of [-100, 0, 50, 100]) { const n = tune(make({ ...every, lock: 0, pull: 0, bias, spread: 24, rate: 6 }), 0, 256), x = n.map(v => v.pitch - 60); assert.ok(Math.max(...x.map(Math.abs)) <= 24); near(x.reduce((a, b) => a + b) / x.length, 8 * bias / 100, 0.6, `bias ${bias}`) }
  assert.ok(tune(make({ ...every, lock: 0, spread: 0 }), 0, 8).every(n => n.pitch === 60))
})
test('Scale Pull: 100 stays in Live\'s scale and follows a change, 0 uses all twelve, 50 lies between', () => {
  const outside = (pull, set = [1, 4, 6, 8, 9, 11, 1]) => { const s = make({ ...every, lock: 0, pull, spread: 24 }, { set: { root_note: 9, scale_intervals: [0, 2, 4, 5, 7, 9, 11] } }); const n = tune(s, 0, 128); return n.filter(x => ![9, 11, 1, 2, 4, 6, 8].includes(x.pitch % 12)).length / n.length }
  assert.equal(outside(100), 0); near(outside(0), 5 / 12, 0.06); near(outside(50), 5 / 24, 0.05)
  const s = make({ ...every, lock: 0 }); s.live('scale_intervals', [0, 3, 7]); s.live('root_note', 2); assert.ok(tune(s, 0, 16).every(n => [2, 5, 9].includes(n.pitch % 12)))
  s.set('tones', 4).set('root', 61); assert.ok(tune(s, 0, 16).every(n => [0, 2, 4, 7, 9].includes((n.pitch - 61 + 120) % 12)))
})
test('Rate, Length, Gate and Vary do what they say', () => {
  for (const L of [1, 5, 32]) { const n = tune(make({ ...every, length: L, lock: 100, pull: 0 }), 0, 32); n.forEach((x, i) => assert.equal(x.pitch, n[i % L].pitch)) }
  const v = tune(make({ density: 100, lock: 0, vary: 100, level: 100 }), 0, 64).map(n => n.velocity); assert.ok(Math.min(...v) >= 30 && Math.min(...v) < 34 && Math.max(...v) > 97)
  const n = tune(make({ ...every, spread: 24, gate: 200, lock: 0 }), 0, 8).filter(x => x.t < 3700); n.forEach((x, i) => { const again = n.slice(i + 1).find(y => y.pitch === x.pitch && y.t < x.t + 250.1); if (!again) near(x.end - x.t, 250, 0.1) })
})
test('keys move the centre; While Held is silent without a key', () => {
  const s = make({ ...every, spread: 0, play: 1, tones: 0, pull: 0 }); assert.equal(tune(s, 0, 4).length, 0)
  assert.deepEqual(tune(s, 0, 4, [[1, 62, 90], [2, 65, 90], [3, 65, 0], [3.5, 62, 0]]).map(n => n.pitch), [62, 62, 62, 62, 65, 65, 65, 65, 62, 62])
  s.set('play', 0); assert.equal(tune(s, 0, 1)[0].pitch, 62); s.set('root', 50); assert.equal(tune(s, 0, 1)[0].pitch, 50)
})
test('a key that arrives just before or just after its tick gives the same melody, within 2 ms', () => {
  const go = first => tune(make({ ...every, spread: 0, play: 1, pull: 0 }, { first }), 0, 4, [[0, 50, 90], [1, 50, 0], [1, 55, 90], [2, 55, 0], [2, 57, 90], [3, 57, 0]]).filter(n => n.end - n.t > 3)
  const a = go('keys'), b = go('tick'); assert.deepEqual(b.map(n => n.pitch), a.map(n => n.pitch)); assert.deepEqual(a.map(n => n.pitch), [50, 50, 50, 50, 55, 55, 55, 55, 57, 57, 57, 57]); b.forEach((n, i) => near(n.t, a[i].t, 2))
})
test('Stop ends every note within a quarter of a second, and Play starts again in time', () => {
  const s = make({ ...every, gate: 200, rate: 0 }), z = s.p.clock.now; s.raw(); s.run(0, 3.03).still(2000); const n = notes(s.raw(z)); assert.ok(n.every(x => x.end <= 1515 + 251), `${Math.max(...n.map(x => x.end))}`)
  assert.equal(grid(tune(s, 8, 10), 500).join(), '0,1')
})
test('with Live stopped a held key plays, evenly even if Tasks are late, and letting go ends it', () => {
  const r = rng(5), s = make(every, { lateTask: () => r() * 10 }), z = s.p.clock.now; s.raw(); s.still(2100, [[0, 64, 90], [2000, 64, 0]]); s.still(1000); const n = notes(s.raw(z)); assert.ok(n.length >= 15 && n.length <= 17, `${n.length}`)
  n.forEach((x, i) => near(x.t - n[0].t, i * 125, 0.01)); assert.ok(n[0].t < 40); assert.ok(n.at(-1).t < 2130)
})
test('starting Live under a held key moves over to its clock without doubled or stuck notes', () => {
  const s = make({ ...every, gate: 90 }), z = s.p.clock.now; s.raw(); s.still(730, [[0, 60, 90]]); const t = s.p.clock.now - z; s.run(0, 4).still(700); s.p.note(60, 0); s.still(900); const n = notes(s.raw(z))
  const live = n.filter(x => x.t >= t - 0.01 && x.t < t + 1999); near(live[0].t, t, 32); assert.ok(live.filter(x => Math.abs((x.t - t) / 125 - Math.round((x.t - t) / 125)) < 0.001).length >= 16)
})
test('a loop in the arrangement and a jump leave nothing hanging and lose no step', () => {
  const s = make({ ...every, gate: 150 }), z = s.p.clock.now; s.raw(); for (let i = 0; i < 3; i++) s.run(4, 6); s.run(100, 101).still(900); const n = notes(s.raw(z)); assert.deepEqual(grid(n), Array.from({ length: 28 }, (_, i) => i))
  const long = make({ ...every, gate: 200, rate: 0, spread: 24, pull: 0, lock: 0 }), y = long.p.clock.now; long.raw(); long.run(0, 5).set('density', 0).run(0, 8).still(900); assert.ok(notes(long.raw(y)).every(x => x.end - x.t < 1001))         // 2 beats, across the jump
})
test('a clock whose first tick comes one interval late still plays the first step', () => assert.equal(tune(make(every), 1 / 16, 2).length, 8))
test('tempo comes from Live, or from the clock if Live does not answer', () => {
  const go = live => { const s = make({ ...every, rate: 3 }, { tempo: 90, live }); s.run(0, 1); return tune(s, 1, 5).map(n => n.t) }
  const a = go(true), b = go(false); assert.equal(a.length, 12); a.forEach((t, i) => { near(t, i * 60000 / 90 / 3, 0.01); near(b[i], t, 0.01) })
})
test('without scheduler time and Live API it still plays and ends its notes', () => { const s = make(every, { live: 'nothing' }); assert.equal(tune(s, 0, 4).length, 16) })
test('every parameter at both ends, no notes and 2,000 notes: legal output, nothing stuck', () => {
  for (const id of Object.keys(new Patch('deja').params)) for (const v of [-1e9, 1e9]) tune(make({ [id]: v }), 0, 6, [[1, 0, 1], [1.5, 0, 0], [2, 127, 127], [3, 127, 0]])
  const s = make(); tune(s, 0, 25, Array.from({ length: 2000 }, (_, i) => [i / 80, i * 7 % 128, i % 2 ? 0 : 100]), true); assert.deepEqual(s.errors(), [])
})
test('100 storms of keys, controls, starts, stops, jumps and tempo changes leave no note hanging', () => {
  const params = Object.keys(new Patch('deja').params); let total = 0
  for (let i = 0; i < 100; i++) { const s = storm('deja', i, { params }); total += notes(s.raw(), { over: true }).length; assert.deepEqual(s.errors(), []); s.raw(); s.still(3000); assert.equal(s.raw().filter(x => x[2]).length, 0, `storm ${i} goes on`) }
  assert.ok(total > 2500, `${total}`)
})
test('the display shows the ring, with new notes open and the playing step marked', () => {
  const s = make({ lock: 0 }); s.run(0, 1.9); const v = s.p.hero.g.V.ring; assert.equal(v.length, 17); assert.equal(v[0], 7); assert.ok(v.filter((x, i) => i && i % 2 === 0).every(x => x === 1)); assert.match(s.p.hero.paint(), /Deja/)
})
