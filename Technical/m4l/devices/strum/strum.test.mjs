import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

// max.time is not in the harness, so it is tied to the simulator's clock here. Other clocks: 'date' leaves max.time out, 'still' never moves.
function make(set = {}, { clock = 'max', tempo = 120 } = {}) {
  const p = new Patch('strum', { tempo }), g = p.find('v8.codebox').find(n => n.box.varname === 'script').script.g
  if (clock === 'date') g.Date = class { getTime() { return 1.8e12 + p.clock.now } }
  else Object.defineProperty(g.max, 'time', { get: () => clock === 'max' ? p.clock.now : 5, configurable: true })
  for (const [k, v] of Object.entries({ loose: 0, fade: 0, curve: 0, ...set })) p.set(k, v)
  p.midi.length = 0; p.t0 = p.clock.now
  return p
}
const chord = (p, pitches, v = 100) => pitches.forEach(n => p.note(n, v))
const take = p => p.midi.splice(0).filter(m => m.port === 0).map(m => ({ t: m.time - p.t0, p: m.data[0], v: m.data[1] }))
const near = (a, b, e = 1e-6) => assert.ok(a.length === b.length && a.every((x, i) => Math.abs(x - b[i]) <= e), `${a} is not ${b}`)
const ons = l => l.filter(m => m.v > 0)
/** Every pitch goes on, off, on, off, and ends off. */
function balanced(log, what = '') {
  const on = {}; let last = 0
  for (const m of log) { assert.ok(m.t >= last && m.p >= 0 && m.p <= 127 && m.v >= 0 && m.v <= 127, what); last = m.t; assert.equal(!!on[m.p], m.v === 0, `${what}: pitch ${m.p} got ${m.v ? 'a second note-on' : 'a note-off while silent'} at ${m.t}`); on[m.p] = m.v > 0 }
  assert.deepEqual(Object.keys(on).filter(k => on[k]), [], `${what}: stuck`)
}
const C = [60, 64, 67, 72]

test('a chord is spread evenly over Sweep after Wait, lowest first, whatever order it is played in', () => {
  const p = make({ sweep: 90, wait: 15 }); chord(p, [67, 60, 72, 64]); p.clock.advance(300)
  const l = take(p); assert.deepEqual(l.map(m => m.p), C); near(l.map(m => m.t), [15, 45, 75, 105]); assert.ok(l.every(m => m.v === 100))
})
test('Direction, Swap and Auto', () => {
  const run = way => { const p = make({ way }), r = []; for (let i = 0; i < 3; i++) { chord(p, C); p.clock.advance(300); r.push(ons(take(p))[0].p); C.forEach(n => p.note(n, 0)); p.clock.advance(300); take(p) } return r }
  assert.deepEqual([0, 1, 2, 3].map(run), [[60, 60, 60], [60, 60, 60], [72, 72, 72], [60, 72, 60]])
})
test('Curve bends the middle to x^(2^(-curve/50)) and keeps both ends', () => {
  for (const curve of [-100, -50, 50, 100]) { const p = make({ curve, sweep: 200, wait: 0.001 }); p.set('wait', 10); chord(p, [60, 64, 67]); p.clock.advance(500); near(ons(take(p)).map(m => m.t), [10, 10 + 200 * 0.5 ** 2 ** (-curve / 50), 210], 0.01) }
})
test('Fade lowers one end to 30 % at full and never exceeds the played velocity', () => {
  const v = fade => { const p = make({ fade }); chord(p, [60, 64, 67]); p.clock.advance(500); return take(p).map(m => m.v) }
  assert.deepEqual([v(-100), v(0), v(100)], [[100, 65, 30], [100, 100, 100], [30, 65, 100]])
})
test('neutral settings pass notes through unchanged and at once', () => {
  const p = make({ sweep: 0, wait: 0 }); chord(p, C, 77); p.clock.advance(400); C.forEach(n => p.note(n, 0)); p.clock.advance(1)
  assert.deepEqual(take(p), [...C.map(n => ({ t: 0, p: n, v: 77 })), ...C.map(n => ({ t: 400, p: n, v: 0 }))])
})
test('Wait 0 strums in the order of arrival', () => {
  const p = make({ wait: 0, sweep: 100 }); chord(p, [67, 60, 64]); p.clock.advance(300); const l = take(p); assert.deepEqual(l.map(m => m.p), [67, 60, 64]); near(l.map(m => m.t), [0, 20, 40])
})
test('a chord shorter than Wait or than its strum is still heard, each note as long as it was held', () => {
  const p = make({ sweep: 300 }); chord(p, C); p.clock.advance(8); C.forEach(n => p.note(n, 0)); p.clock.advance(1000)
  const l = take(p); balanced(l); assert.equal(ons(l).length, 4); for (const n of C) { const [a, b] = l.filter(m => m.p === n); assert.ok(Math.abs(b.t - a.t - 8) < 0.01, `${b.t - a.t}`) }
  const q = make({ sweep: 300 }); chord(q, C); q.clock.advance(50); C.forEach(n => q.note(n, 0)); q.clock.advance(1000); const m = take(q); balanced(m); assert.equal(ons(m).length, 4)
})
test('a note that joins a held chord later is its own strum; one that comes just late is not delayed again', () => {
  const p = make(); chord(p, [60, 64]); p.clock.advance(30); p.note(67, 90); p.clock.advance(1); assert.ok(ons(take(p)).some(m => m.p === 67 && m.t === 30)); p.clock.advance(500); p.note(71, 90); p.clock.advance(100); near(ons(take(p)).filter(m => m.p > 64).map(m => m.t), [546], 0.01)
})
test('Keys: chord keys are silent, strum keys play them down and up with their own velocity, and the pads make no sound', () => {
  const p = make({ play: 2, split: 48, sweep: 30, up_notes: 2, up_level: 50 }); chord(p, C, 40); p.clock.advance(200); assert.equal(take(p).length, 0)
  p.note(36, 100); p.clock.advance(200); let l = ons(take(p)); assert.deepEqual(l.map(m => [m.p, m.v]), C.map(n => [n, 100])); near([l[0].t], [200])
  p.note(36, 0); p.note(38, 100); p.clock.advance(200); l = ons(take(p)); assert.deepEqual(l.map(m => [m.p, m.v]), [[72, 50], [67, 50]]); p.clock.advance(100)
  C.forEach(n => p.note(n, 0)); p.note(38, 0); p.clock.advance(300); assert.equal(take(p).filter(m => m.v === 0).length, 4)
})
// ---- rhythm. The simulator's clock ticks every 1/16.
const rhythm = (set, beats = 4, tempo = 120, first = 0) => { const p = make({ play: 1, wait: 0, sweep: 0, up_notes: 8, up_level: 100, ...set }, { tempo }); p.play(-0.25, 0, 0.25); chord(p, C); take(p); const t = p.clock.now; p.play(first, first + beats, 0.25); const all = take(p); return { p, at: [...new Set(ons(all).map(m => +((m.t + p.t0 - t) * tempo / 60000 - 0.001).toFixed(2)))], all } }
test('Strokes are spread evenly over 8 hand movements, Shift turns them, Rate sets the step', () => {
  assert.deepEqual(rhythm({ strokes: 8 }).at, [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5]); assert.deepEqual(rhythm({ strokes: 6 }).at, [0, 1, 1.5, 2, 3, 3.5]); assert.deepEqual(rhythm({ strokes: 4, shift: 1 }).at, [0.5, 1.5, 2.5, 3.5])
  assert.deepEqual(rhythm({ strokes: 8, rate: 2 }, 1).at, [0, 0.25, 0.5, 0.75]); assert.deepEqual(rhythm({ strokes: 1, rate: 0 }, 16).at, [0, 8]); assert.deepEqual(rhythm({ strokes: 1, shift: 3 }).at, [1.5])
  for (let k = 1; k <= 8; k++) for (let s = 0; s < 8; s++) assert.equal(rhythm({ strokes: k, shift: s }).at.length, k)
})
test('the hand goes down on even strokes and up on odd ones, and up strokes reach only the top notes', () => {
  const { all, p } = rhythm({ strokes: 8, sweep: 20, up_notes: 2 }, 1), t = ons(all).map(m => m.p); assert.deepEqual(t, [60, 64, 67, 72, 72, 67]); assert.equal(p.hero.g.V.stroke[0], 1)
})
test('Swing at 67 % puts the up stroke on the triplet, at any tempo', () => {
  for (const tempo of [60, 120, 180]) near(rhythm({ strokes: 8, swing: 66.667 }, 4, tempo).at.slice(2, 6), [1, 1.667, 2, 2.667], 0.006)
})
test('a strum in Pattern fits inside one stroke', () => { const { all, p } = rhythm({ strokes: 8, rate: 2, sweep: 600 }, 2, 120); C.forEach(n => p.note(n, 0)); p.clock.advance(500); balanced([...all, ...take(p)]); const f = ons(all).slice(0, 4).map(m => m.t); assert.ok(f[3] - f[0] <= 0.9 * 125 + 0.01) })
test('Pattern without a running clock strums once, and a stopped clock leaves nothing behind', () => {
  const p = make({ play: 1 }); chord(p, C); p.clock.advance(300); assert.equal(ons(take(p)).length, 4)
  p.play(0, 2, 0.25); C.forEach(n => p.note(n, 0)); p.clock.advance(3000); p.note(60, 0); chord(p, [50, 53]); p.clock.advance(300); assert.equal(ons(take(p)).filter(m => m.p < 60).length, 2)
})
test('a chord change on the beat never strikes the old chord, whichever comes first; a chord just after the beat is not lost', () => {
  for (const early of [true, false]) {
    const p = make({ play: 1, strokes: 8, wait: 15, sweep: 20 }); p.play(0, 0.25, 0.25); chord(p, C); p.play(0.25, 1, 0.25); take(p)
    const swap = () => { C.forEach(n => p.note(n, 0)); chord(p, [62, 65, 69]) }
    if (early) { swap(); p.play(1, 1.25, 0.25) } else { p.beats = 1; p.emit(p.metro, 0, ['bang']); swap(); p.clock.advance(125) }
    assert.deepEqual(ons(take(p)).map(m => m.p), [62, 65, 69])
  }
  const p = make({ play: 1, strokes: 1, wait: 15, sweep: 20 }); p.play(0, 0.25, 0.125); p.clock.advance(0); chord(p, C); p.clock.advance(60); assert.equal(ons(take(p)).length, 0)       // 125 ms late: waits
  const q = make({ play: 1, strokes: 1, wait: 15, sweep: 20 }); q.beats = 0; q.emit(q.metro, 0, ['bang']); q.clock.advance(50); chord(q, C); q.clock.advance(60); assert.equal(ons(take(q)).length, 4)   // 50 ms late: played
})
test('Loose stays small, repeats with its Seed, and differs with another', () => {
  const go = (seed, loose = 100) => { const p = make({ seed, loose, sweep: 90 }); for (let i = 0; i < 4; i++) { chord(p, C); p.clock.advance(400); C.forEach(n => p.note(n, 0)); p.clock.advance(400) } return take(p) }
  assert.deepEqual(go(3), go(3)); assert.notDeepEqual(go(3), go(4))
  const a = ons(go(3)), b = ons(go(3, 0)); a.forEach((m, i) => { assert.equal(m.p, b[i].p); assert.ok(Math.abs(m.t - b[i].t) <= 20 && Math.abs(m.v / b[i].v - 1) <= 0.21, `${m.t} ${b[i].t} ${m.v}`) }); assert.ok(a.some((m, i) => Math.abs(m.t - b[i].t) > 3))
})
test('every parameter at both ends plays the chord with legal notes and releases it', () => {
  for (const id of Object.keys(make().params)) for (const v of [-1e9, 1e9]) for (const play of [0, 1, 2]) {
    const p = make({ play, [id]: v }); p.play(0, 1, 0.25); chord(p, C); p.note(30, 100); p.play(1, 9, 0.25); p.note(30, 0); C.forEach(n => p.note(n, 0)); p.clock.advance(2000); const l = take(p); balanced(l, `${id} ${v}`); assert.ok(ons(l).length || (id === 'split' && play === 2), `${id} ${v} ${play} is silent`)
  }
})
const dice = seed => () => (seed = seed * 16807 % 2147483647) / 2147483647
for (const clock of ['max', 'date', 'still']) test(`no order of events leaves a note on (clock: ${clock})`, () => {
  let notes = 0
  for (let run = 1; run <= 120; run++) {
    const r = dice(run * 7919), p = make({}, { clock }), ids = Object.keys(p.params), down = new Set(); let beat = 0
    for (let i = 0; i < 120; i++) {
      const x = r(), n = 40 + Math.floor(r() * 24)
      if (x < 0.4) { p.note(n, 1 + Math.floor(r() * 126)); down.add(n) } else if (x < 0.65) { const k = [...down][Math.floor(r() * down.size)] ?? n; p.note(k, 0); down.delete(k) }
      else if (x < 0.8) { const id = ids[Math.floor(r() * ids.length)], s = p.params[id].spec, hi = s.parameter_mmax ?? 127, lo = s.parameter_mmin ?? 0; p.set(id, lo + r() * (hi - lo)) }
      else if (x < 0.9) { p.beats = beat += 0.25; p.emit(p.metro, 0, ['bang']) } else p.clock.advance(r() * 300)
    }
    for (const n of down) p.note(n, 0); p.clock.advance(20000); const l = take(p); balanced(l, `run ${run}`); notes += ons(l).length; assert.deepEqual(p.errors(), [])
  }
  assert.ok(notes > 1500, `${notes}`)
})
test('2,000 notes, a repeated note-on, an unknown note-off and a clock set back do no harm', () => {
  const p = make(); for (let i = 0; i < 2000; i++) { p.note(36 + i % 48, 90); p.clock.advance(5); p.note(36 + i % 48, 0) } p.note(60, 90); p.note(60, 80); p.note(61, 0); p.clock.advance(200); p.note(60, 0); p.clock.advance(2000); balanced(take(p))
  let shift = 1e7; const q = make(); Object.defineProperty(q.find('v8.codebox').find(n => n.box.varname === 'script').script.g.max, 'time', { get: () => q.clock.now + shift, configurable: true })
  chord(q, C); q.clock.advance(300); shift = 0; C.forEach(n => q.note(n, 0)); q.clock.advance(300); chord(q, C); q.clock.advance(300); C.forEach(n => q.note(n, 0)); q.clock.advance(300); const l = take(q); balanced(l); assert.equal(ons(l).length, 8)
})
test('deleting the device ends what sounds; the display draws in every mode', () => {
  const p = make({ sweep: 300 }); chord(p, C); p.clock.advance(100); p.find('v8.codebox').find(n => n.box.varname === 'script').script.g.notifydeleted(); p.clock.advance(1000); balanced(take(p))
  for (const play of [0, 1, 2]) for (const way of [0, 2]) { p.set('play', play).set('way', way); assert.match(p.hero.paint(), /Down|Up/) }
})
