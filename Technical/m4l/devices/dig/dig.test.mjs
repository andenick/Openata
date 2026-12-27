import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Stage, notes, values, rng, on, off, poly, touch, cc } from './stage.mjs'

const make = (set = {}, o) => new Stage('dig', { tick: 1 / 32, ...o }).sets({ smooth: 0, ...set }), near = (a, b, e, m = '') => assert.ok(Math.abs(a - b) <= e, `${m} ${a}, expected ${b}`)
const MODES = ['roll', 'swell', 'shape', 'spread', 'latch'], RATE = [1, 0.5, 1 / 3, 0.25, 1 / 6, 0.125, 1 / 12]
// The same press in the three forms in which pads send it. MPE pads use a channel of their own.
const FORMS = { poly: { c: 0, press: (p, v) => poly(p, v) }, channel: { c: 0, press: (p, v) => touch(v) }, mpe: { c: 4, press: (p, v) => touch(v, 4) } }
const go = (s, from, to, events, rest = 1500) => { const zero = s.p.clock.now; s.out(); s.run(from, to, events).wait(rest); return s.out(zero) }

test('defaults: a lightly held pad is an ordinary note; pressing it repeats on the 1/16 grid, in all three forms of pressure', () => {
  for (const [name, f] of Object.entries(FORMS)) {
    const s = new Stage('dig', { tick: 1 / 32 }), light = notes(go(s, 0, 2, [[0.1, on(60, 90, f.c)], [0.2, f.press(60, 10)], [1.6, off(60, f.c)]]))
    assert.equal(light.length, 1); assert.equal(light[0].velocity, 90); near(light[0].t, 50, 0.1); near(light[0].end, 800, 0.1); assert.equal(light[0].c, f.c)
    const n = notes(go(s, 0, 4, [[0, on(60, 90, f.c)], [0.6, f.press(60, 63)], [2.4, off(60, f.c)]]))
    assert.deepEqual(n.map(x => Math.round(x.t)), [0, 375, 500, 625, 750, 875, 1000, 1125], name); assert.equal(n[0].velocity, 90); near(n[2].velocity, 25 + 102 * 0.5, 1); assert.ok(n.every(x => x.c === f.c))
  }
})
test('Roll: every Rate falls on the beat at any tempo, straight, in triplets and with swing', () => {
  for (const tempo of [60, 120, 174]) for (let rate = 0; rate < 7; rate++) for (const swing of [50, 67]) {
    const s = make({ rate, swing, double: 0, gate: 50 }, { tempo }), n = notes(go(s, 0, 8, [[0, on(60)], [0, poly(60, 60)], [7.99, off(60)]])), size = RATE[rate], ms = 60000 / tempo
    assert.equal(n.length, Math.round(8 / size), `${tempo} ${rate}`)
    n.slice(1).forEach((x, i) => { const k = i + 1; near(x.t, (k + (k % 2) * (swing - 50) / 50) * size * ms, 0.01, `rate ${rate} note ${k}`); if (k < n.length - 1) near(x.end - x.t, size / 2 * ms, 1.01, 'length') })
  }
})
test('Roll: harder is louder, past Hard Press the speed doubles, without Double it does not, and easing off stops it', () => {
  const run = (raw, set = {}) => notes(go(make({ soft: 16, firm: 116, floor: 27, ...set }), 0, 4, [[0, on(60)], [0, poly(60, raw)], [3.99, off(60)]]))
  assert.equal(run(17)[4].velocity, 28); assert.equal(run(66)[4].velocity, 77); assert.equal(run(127)[4].velocity, 127); assert.equal(run(16).length, 1)
  assert.equal(run(95).length, 16); assert.equal(run(97).length, 32); assert.equal(run(97, { double: 0 }).length, 16); assert.equal(run(97, { hard: 100 }).length, 16)
  const n = notes(go(make(), 0, 4, [[0, on(60)], [0, poly(60, 60)], [1.05, poly(60, 5)], [2.05, poly(60, 60)], [3, off(60)]])); assert.deepEqual(n.map(x => Math.round(x.t / 125)), [0, 1, 2, 3, 4, 5, 9, 10, 11].filter((v, i) => i !== 5), 'stops and starts')
})
test('Roll: a strike close to the beat is not doubled, pads roll together but listen to their own pressure', () => {
  const n = notes(go(make(), 0, 2, [[0.21, on(60)], [0.21, poly(60, 60)], [1.6, off(60)]])); near(n[0].t, 105, 0.1); near(n[1].t, 250, 0.1)
  const two = notes(go(make({ floor: 1 }), 0, 2, [[0, on(60)], [0, on(64)], [0, poly(60, 40)], [0, poly(64, 90)], [1.9, off(60)], [1.9, off(64)]])), of = p => two.filter(x => x.pitch === p)
  assert.equal(of(60).length, 8); assert.equal(of(64).length, 8); assert.ok(of(60)[3].velocity < 40 && of(64)[3].velocity > 90)
})
test('Roll with Live stopped: repeats count from the strike, evenly although Tasks are late, and lifting ends them', () => {
  const r = rng(4), s = make({}, { lateTask: () => r() * 9 }), z = s.p.clock.now; s.send(on(60), poly(60, 60)).wait(1000).send(off(60)).wait(800); const n = notes(s.out(z))
  assert.ok(n.length === 8 || n.length === 9, `${n.length}`); n.slice(1).forEach((x, i) => near(x.t - n[1].t, i * 125, 0.01)); near(n[1].t, 125, 13); assert.ok(n.at(-1).end <= 1015)
})
test('Stop, a loop and a jump leave nothing hanging, and starting Live under a held pad takes over its beat', () => {
  const s = make({ rate: 0, gate: 100 }), z = s.p.clock.now; s.out(); s.send(on(60), poly(60, 60)); s.run(0, 3).run(1, 2.5).run(40, 41.2).wait(3000); s.run(0, 2.02); s.send(off(60)).wait(2000); const list = s.out(z), n = notes(list)
  assert.ok(n.length > 8); assert.ok(n.every(x => x.end - x.t <= 501 || x === n[0]))
  const h = make({ rate: 0, gate: 100 }), y = h.p.clock.now; h.out(); h.send(on(60), poly(60, 60)); h.run(4, 6.1); h.send(poly(60, 0)).wait(2000); const last = notes(h.out(y), { hanging: true }).at(-1); assert.ok(last.end < 1050 + 260, `Live stopped and the finger rests, so the repeat ends: ${last.end}`)
})
test('Swell: a note never starts louder than Soft Velocity, and pressure moves the controller from 0 to full and back', () => {
  const s = make({ mode: 1, floor: 30 }), m = go(s, 0, 2, [[0, on(60, 120)], [0.2, poly(60, 63)], [0.4, poly(60, 127)], [0.6, poly(60, 0)], [1, off(60)], [1.2, on(62, 12)], [1.4, off(62)]]), n = notes(m)
  assert.deepEqual(n.map(x => x.velocity), [30, 12]); assert.deepEqual(values(m, 0xB0, 1), [64, 127, 0]); assert.equal(n.length, 2); assert.equal(values(m, 0xA0).length, 0)
})
test('at CC 7 and 11 the quietest value is Soft Velocity, and leaving the mode opens the loudness again', () => {
  const s = make({ mode: 1, floor: 30, send: 4, cc: 11 }); let m = go(s, 0, 1, [[0, on(60)], [0.2, poly(60, 63)], [0.5, off(60)]]); assert.deepEqual(values(m, 0xB0, 11), [30, 79, 30]); s.set('mode', 0).wait(5); assert.deepEqual(values(s.out(), 0xB0, 11), [127])
})
test('Shape: the curve, Softest, Hardest and Smooth do what they say, and the form of the pressure stays as it came', () => {
  const out = (raw, set) => { const s = make({ mode: 2, soft: 20, firm: 100, ...set }); return values(go(s, 0, 1, [[0, on(60)], [0.1, poly(60, raw)], [0.8, off(60)]]), 0xA0, 60)[0] ?? 0 }
  for (const [raw, v] of [[10, 0], [20, 0], [60, 63.5], [100, 127], [127, 127]]) near(out(raw), v, 0.6); near(out(60, { curve: 50 }), 127 * Math.SQRT1_2, 0.6); near(out(60, { curve: -50 }), 127 / 4, 0.6); near(out(60, { curve: 100 }), 127 * 0.5 ** 0.25, 0.6)
  for (const [name, f] of Object.entries(FORMS)) { const m = go(make({ mode: 2 }), 0, 1, [[0, on(60, 90, f.c)], [0.1, f.press(60, 63)], [0.8, off(60, f.c)]]); assert.deepEqual(values(m, (name === 'poly' ? 0xA0 : 0xD0) | f.c), [64, 0], name) }
  const s = make({ mode: 2, smooth: 200, soft: 0, firm: 127 }), z = s.p.clock.now; s.send(on(60), poly(60, 127)).wait(500); const m = s.out(z).filter(x => x[1] === 0xA0), at = t => m.filter(x => x[0] <= t).at(-1)[3]; near(at(67), 127 * (1 - Math.exp(-1)), 8); near(at(200), 127 * 0.95, 3); assert.equal(m.at(-1)[3], 127); for (let i = 1; i < m.length; i++) assert.ok(m[i][3] > m[i - 1][3])
})
test('Spread: every kind of Send, for the hardest pad, the top one and each on its own', () => {
  const two = set => go(make({ mode: 3, soft: 0, firm: 127, ...set }), 0, 2, [[0, on(60)], [0, on(67)], [0.2, poly(60, 100)], [0.4, poly(67, 50)], [1, off(60)], [1.5, off(67)]])
  assert.deepEqual(values(two({ send: 3, follow: 1 }), 0xB0, 1), [100, 50, 0]); assert.deepEqual(values(two({ send: 3, follow: 2 }), 0xB0, 1), [50, 0]); assert.deepEqual(values(two({ send: 1, follow: 1 }), 0xD0), [100, 50, 0]); assert.deepEqual(values(two({ send: 4, cc: 74, follow: 1 }), 0xB0, 74), [100, 50, 0])
  let m = two({ send: 0, follow: 0 }); assert.deepEqual(values(m, 0xA0, 60), [100, 0]); assert.deepEqual(values(m, 0xA0, 67), [50, 0]); m = two({ send: 0, follow: 2 }); assert.deepEqual(values(m, 0xA0, 60), [])
  for (const set of [{ send: 2 }, { send: 1 }, { send: 3 }, { send: 4, cc: 74 }]) {
    m = two({ ...set, follow: 0 }); const n = notes(m), [a, b] = n.map(x => x.c); assert.ok(a > 0 && b > 0 && a !== b, 'each note has an MPE channel'); const base = set.send > 2 ? 0xB0 : 0xD0; assert.deepEqual(values(m, base | a), [100, 0]); assert.deepEqual(values(m, base | b), [50, 0])
  }
  m = go(make({ mode: 3, send: 2, follow: 0, soft: 0, firm: 127 }), 0, 1, [[0, touch(20, 7)], [0, on(60, 90, 7)], [0.3, touch(90, 7)], [0.8, off(60, 7)]]); assert.equal(notes(m)[0].c, 7); assert.deepEqual(values(m, 0xD7), [20, 90, 0])
})
test('Keep Press also passes the pressure on; changing Send puts the old controller back', () => {
  const m = go(make({ mode: 3, keep: 1, soft: 0, firm: 127 }), 0, 1, [[0, on(60)], [0.2, poly(60, 80)], [0.8, off(60)]]); assert.deepEqual(values(m, 0xA0, 60), [80, 0]); assert.deepEqual(values(m, 0xB0, 1), [80, 0])
  const s = make({ mode: 3, soft: 0, firm: 127 }); s.send(on(60), poly(60, 80)).wait(5); s.set('send', 1).wait(5); const l = s.out(); assert.deepEqual(values(l, 0xB0, 1), [80, 0]); assert.deepEqual(values(l, 0xD0), [80])
})
test('Latch: a hard press holds, striking again frees, Let Go and leaving the mode end everything', () => {
  const s = make({ mode: 4, soft: 0, firm: 100, hard: 80 }), z = s.p.clock.now, count = () => { const l = s.out(z); all.push(...l); const o = new Set(); for (const [, st, p, v] of all) if ((st & 240) === 0x90 && v) o.add(p); else if ((st & 224) === 0x80) o.delete(p); return o.size }, all = []
  s.send(on(60), poly(60, 70), poly(60, 0), off(60)).wait(5); assert.equal(count(), 0, 'not hard enough'); s.send(on(60), poly(60, 85), poly(60, 0), off(60), on(64), poly(64, 100), off(64)).wait(5); assert.equal(count(), 2)
  s.send(on(60), off(60)).wait(5); assert.equal(count(), 1); s.set('let_go', 1).wait(5); assert.equal(count(), 0); s.send(on(60), poly(60, 90), off(60)).wait(5); assert.equal(count(), 1); s.set('mode', 0).wait(5); assert.equal(count(), 0)
  s.set('mode', 4); s.send(on(60, 90, 3), touch(90, 3), off(60, 3), on(60, 90, 5), off(60, 5)).wait(5); assert.equal(count(), 0, 'MPE pads change channel, the pitch counts'); notes(all)
  const q = new Stage('dig', { tick: 1 / 32 }).sets({ mode: 4, smooth: 500 }); q.send(on(60), poly(60, 120)).wait(10); q.send(off(60)).wait(60); assert.equal(notes(q.out(), { hanging: true }).filter(n => n.end === undefined).length, 1, 'a quick hard press counts, whatever Smooth says'); assert.match(q.p.hero.paint(), /1 held/)
})
test('Learn finds the hand from two presses and moves both dials; a Set that was saved with Learn on is left alone', () => {
  const s = make(); s.set('learn', 1); s.send(on(60), poly(60, 30), poly(60, 12), off(60)).wait(50); assert.equal(s.p.params.soft.value, 16); s.send(on(60), poly(60, 95), off(60)).wait(50)
  assert.deepEqual([s.p.params.soft.value, s.p.params.firm.value], [24, 95]); assert.deepEqual([s.g.P.soft, s.g.P.firm], [24, 95]); s.send(on(62), touch(88), off(62)).wait(5); s.set('learn', 0); s.send(on(60), poly(60, 120), off(60)).wait(5); assert.equal(s.p.params.firm.value, 95)
  const old = make({}, { saved: { learn: 1 } }); old.send(on(60), poly(60, 30), off(60), on(60), poly(60, 90), off(60)); assert.equal(old.p.params.firm.value, 110, 'nobody turned Learn on in this session')
  const same = make(); same.set('learn', 1); for (let i = 0; i < 3; i++) same.send(on(60), poly(60, 50 + i), off(60)); assert.equal(same.p.params.firm.value, 110, 'presses that are all alike say nothing')
})
test('everything else passes untouched: bend, controllers, programs, other channels, running status', () => {
  const s = make({ mode: 3 }); s.send([0xE3, 5, 99], cc(74, 33, 3), [0xC0, 7], cc(64, 127), [0xB0, 20, 1], [20, 2], [0xF8], [0xF0, 1, 2, 0xF7]).wait(5)
  assert.deepEqual(s.out().map(m => m.slice(1)), [[0xE3, 5, 99], [0xB3, 74, 33], [0xC0, 7], [0xB0, 64, 127], [0xB0, 20, 1], [0xB0, 20, 2]])
})
test('All Notes Off from Live and deleting the device end every note and every controller', () => {
  for (const end of [s => s.send(cc(123, 0)), s => s.g.notifydeleted()]) for (let mode = 0; mode < 5; mode++) { const s = make({ mode }), z = s.p.clock.now; s.send(on(60), poly(60, 120), on(64), off(60), on(67), poly(67, 90)); s.run(0, 1); end(s); s.wait(500); const l = s.out(z); notes(l); assert.equal(values(l, 0xB0, 1).at(-1) ?? 0, 0) }
})
test('storm: random pads, pressure in all forms, controls, starts, stops and late Tasks leave no note and no pressure behind', () => {
  for (let seed = 1; seed <= 60; seed++) {
    const r = rng(seed * 7919), pick = a => a[Math.floor(r() * a.length)], s = make({}, { tempo: pick([40, 120, 240]), lateTask: () => r() * 15 }), z = s.p.clock.now, down = new Map(), ids = Object.keys(s.p.params)
    const act = () => { const q = r(), c = pick([0, 0, 3, 8]), k = 48 + Math.floor(r() * 8)
      if (q < 0.3) { down.set(c * 128 + k, 1); s.send(on(k, 1 + Math.floor(r() * 126), c)) } else if (q < 0.5 && down.size) { const d = pick([...down.keys()]); down.delete(d); s.send(off(d % 128, d >> 7)) }
      else if (q < 0.8) s.send(r() < 0.5 ? poly(k, Math.floor(r() * 128), c) : touch(Math.floor(r() * 128), c)); else { const id = pick(ids), v = s.p.params[id].spec; s.set(id, (v.parameter_mmin ?? 0) + r() * ((v.parameter_mmax ?? 127) - (v.parameter_mmin ?? 0))) } }
    for (let i = 0; i < 8; i++) if (r() < 0.6) { const a = Math.floor(r() * 64) / 4, len = r() * 5; s.run(a, a + len, Array.from({ length: 16 }, () => [a + r() * len, act])) } else for (let j = 0; j < 8; j++) s.wait(r() * 200) && act()
    for (const d of down.keys()) s.send(off(d % 128, d >> 7)); for (const c of [0, 3, 8]) s.send(touch(0, c)); s.set('smooth', 0); s.set('let_go', 1).set('let_go', 0).wait(9000)
    const l = s.out(z); notes(l); assert.deepEqual(s.errors(), [])
    const lastOf = {}; for (const m of l) if ((m[1] & 240) === 0xD0) lastOf[m[1]] = m[2]; else if ((m[1] & 240) === 0xA0) lastOf[m[1] * 128 + m[2]] = m[3]
    s.set('mode', 2).set('mode', 0).wait(50); for (const m of s.out(z)) if ((m[1] & 240) === 0xD0) lastOf[m[1]] = m[2]; else if ((m[1] & 240) === 0xA0) lastOf[m[1] * 128 + m[2]] = m[3]
    assert.ok(Object.values(lastOf).every(v => v === 0), `seed ${seed}: ${JSON.stringify(lastOf)}`)
  }
})
test('2,000 fast notes work; the display draws in every mode, with and without pads', () => {
  const s = make(), z = s.p.clock.now; for (let i = 0; i < 2000; i++) s.send(on(30 + i % 60), poly(30 + i % 60, i % 128), off(30 + i % 60)); s.wait(500); assert.equal(notes(s.out(z)).length, 2000)
  for (let mode = 0; mode < 5; mode++) { s.set('mode', mode); s.send(on(60), poly(60, 100), on(64, 90, 3), touch(50, 3)).wait(60); assert.match(s.p.hero.paint(), new RegExp(MODES[mode], 'i')); s.set('learn', 1).wait(50); s.p.hero.paint(); s.set('learn', 0); s.send(off(60), off(64, 3)).wait(60); s.p.hero.paint() }
})
