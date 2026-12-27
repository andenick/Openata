import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

// max.time is not in the harness, so it is tied to the simulator's clock here. Other clocks: 'date' leaves max.time out, 'still' never moves.
const script = p => p.find('v8.codebox').find(n => n.box.varname === 'script').script.g
function make(set = {}, { clock = 'max', tempo = 120 } = {}) {
  const p = new Patch('hocket', { tempo }), g = script(p)
  if (clock === 'date') g.Date = class { getTime() { return 1.8e12 + p.clock.now } }
  else Object.defineProperty(g.max, 'time', { get: () => clock === 'max' ? p.clock.now : 5, configurable: true })
  for (const [k, v] of Object.entries({ depth: 0, ...set })) p.set(k, v)
  p.midi.length = 0; p.t0 = p.clock.now
  return p
}
const take = p => { p.clock.advance(0); return p.midi.splice(0).filter(m => m.port === 0).map(m => ({ t: m.time - p.t0, p: m.data[0], v: m.data[1] })) }
const ons = l => l.filter(m => m.v > 0)
function balanced(log, what = '') {
  const on = {}
  for (const m of log) { assert.ok(m.p >= 0 && m.p <= 127 && m.v >= 0 && m.v <= 127, what); assert.equal(!!on[m.p], m.v === 0, `${what}: pitch ${m.p} got ${m.v ? 'a second note-on' : 'a note-off while silent'} at ${m.t}`); on[m.p] = m.v > 0 }
  assert.deepEqual(Object.keys(on).filter(k => on[k]), [], `${what}: stuck`)
}
const tap = (p, n, v = 100, ms = 50) => { p.note(n, v); p.clock.advance(ms); p.note(n, 0); p.clock.advance(ms) }
/** The part of each of `count` equal notes, read from the pitch: parts are 12 semitones apart and part 1 is `low`. */
const parts = (set, count, notes = () => [60, 100]) => { const p = make({ spread: 12, ...set }), n = set.parts ?? 3, low = -12 * Math.floor((n - 1) / 2), r = []; for (let i = 0; i < count; i++) { const [q, v] = notes(i); tap(p, q, v); r.push((ons(take(p))[0].p - q - low) / 12 + 1) } return r }

test('Order deals in turns: up, down, there and back, with runs', () => {
  assert.deepEqual(parts({}, 7), [1, 2, 3, 1, 2, 3, 1]); assert.deepEqual(parts({ turn: 1 }, 7), [3, 2, 1, 3, 2, 1, 3]); assert.deepEqual(parts({ turn: 2, parts: 4 }, 8), [1, 2, 3, 4, 3, 2, 1, 2]); assert.deepEqual(parts({ turn: 2, parts: 2 }, 5), [1, 2, 1, 2, 1])
  assert.deepEqual(parts({ run: 3, parts: 2 }, 8), [1, 1, 1, 2, 2, 2, 1, 1])
})
test('Shuffle gives each part one turn per round, in changing order', () => {
  const l = parts({ turn: 3, parts: 5 }, 100), rounds = Array.from({ length: 20 }, (_, i) => l.slice(5 * i, 5 * i + 5)); for (const r of rounds) assert.deepEqual([...r].sort(), [1, 2, 3, 4, 5]); assert.ok(new Set(rounds.map(String)).size > 12)
})
test('Chance is even at Favour 0 and follows the weights 6^(favour/100) otherwise', () => {
  const N = 3000
  for (const favour of [0, 60, -100]) {
    const l = parts({ rule: 1, parts: 3, favour, restart: 0 }, N), w = [0, 1, 2].map(k => 6 ** (favour / 100 * k)), sum = w.reduce((a, b) => a + b)
    for (const k of [0, 1, 2]) { const got = l.filter(x => x === k + 1).length, q = w[k] / sum; assert.ok(Math.abs(got - N * q) < 4 * Math.sqrt(N * q * (1 - q)), `favour ${favour}, part ${k + 1}: ${got} instead of ${N * q}`) }
  }
})
test('Pitch deals by bands around Middle; Loudness by equal thirds', () => {
  const pitches = [20, 57, 58, 60, 62, 63, 90]; assert.deepEqual(parts({ rule: 2, band: 5, middle: 60 }, 7, i => [pitches[i], 100]), [1, 1, 2, 2, 2, 3, 3])
  const loud = [1, 42, 43, 44, 85, 86, 127]; assert.deepEqual(parts({ rule: 3 }, 7, i => [60, loud[i]]), loud.map(v => Math.floor((v - 1) * 3 / 127) + 1))
})
test('copies set to one part each, together, play exactly what All plays without Spread', () => {
  for (const set of [{}, { rule: 1, favour: 40 }, { turn: 3, double: 40 }, { rule: 2 }, { rule: 3, run: 2 }, { rule: 4, turn: 2 }]) {
    const go = part => { const p = make({ parts: 4, seed: 9, depth: 30, spread: part ? 12 : 0, part, ...set }); p.play(0, 1, 0.25); for (let i = 0; i < 60; i++) { p.note(50 + i * 7 % 24, 40 + i * 31 % 80); p.play(1 + i / 4, 1.25 + i / 4, 0.25); p.note(50 + i * 7 % 24, 0) } p.clock.advance(100); const l = take(p); balanced(l); return l }
    const key = l => ons(l).map(m => `${Math.round(m.t)} ${m.p}`), all = key(go(0)), single = [1, 2, 3, 4].map(k => key(go(k)))
    assert.deepEqual([...new Set(single.flat())].sort(), [...new Set(all)].sort(), JSON.stringify(set)); if (!set.double) assert.equal(single.flat().length, 60); assert.ok(single.filter(l => l.length).length >= 3)
  }
})
test('Double adds the next part as often as it says', () => {
  const p = make({ double: 100, spread: 12 }); p.note(60, 100); assert.deepEqual(ons(take(p)).map(m => m.p), [48, 60]); p.note(60, 0); balanced([{ p: 48, v: 1 }, { p: 60, v: 1 }, ...take(p)])
  const q = make({ double: 30, restart: 0 }); let n = 0; for (let i = 0; i < 1000; i++) { tap(q, 60); n += ons(take(q)).length - 1 } assert.ok(Math.abs(n - 300) < 60, `${n}`)
})
test('Depth lowers the last part to 30 % at 100, or the first at -100', () => {
  const v = depth => { const p = make({ depth }); return [0, 1, 2].map(() => { tap(p, 60); return ons(take(p))[0].v }) }; assert.deepEqual([v(100), v(0), v(-100)], [[100, 65, 30], [100, 100, 100], [30, 65, 100]])
})
test('neutral settings change nothing', () => {
  const p = make({ spread: 0 }); for (const n of [60, 64, 67]) p.note(n, 80); p.clock.advance(200); for (const n of [64, 60, 67]) p.note(n, 0); assert.deepEqual(take(p).map(m => [m.t, m.p, m.v]), [[0, 60, 80], [0, 64, 80], [0, 67, 80], [200, 64, 0], [200, 60, 0], [200, 67, 0]])
})
test('Ring sounds on for its time, but only until the same part plays again', () => {
  const p = make({ ring: 500 }); p.note(60, 100); p.clock.advance(100); p.note(60, 0); p.clock.advance(1000); let l = take(p); balanced(l); assert.equal(l[1].t, 600)
  const q = make({ ring: 2000, parts: 2, spread: 12 }); for (const n of [60, 62, 64]) tap(q, n); l = take(q); assert.deepEqual(l.map(m => [m.t, m.p, m.v]), [[0, 60, 100], [100, 74, 100], [200, 60, 0], [200, 64, 100]]); q.clock.advance(5000); balanced([...l, ...take(q)])
})
test('two keys that meet on one pitch: it sounds until the second is up', () => {
  const p = make({ parts: 2, spread: 12 }); p.note(72, 100); p.note(60, 90); p.note(72, 0); let l = take(p); assert.deepEqual(l.map(m => [m.p, m.v]), [[72, 100], [72, 0], [72, 90]]); p.note(60, 0); balanced([...l, ...take(p)])
})
test('Restart begins again at the bar, also for a note that comes a little before the tick', () => {
  const p = make({ parts: 3, restart: 1, spread: 12 }), at = []; let k = 0
  for (let b = 0; b < 12; b += 1) { p.note(60, 100); p.play(b, b + 1, 0.25); p.note(60, 0); at.push(ons(take(p))[0].p / 12 - 3) }        // the note comes before the tick of its beat
  assert.deepEqual(at.slice(4), [1, 2, 3, 1, 1, 2, 3, 1])
  const q = make({ parts: 3, spread: 12 }); tap(q, 60); tap(q, 60); q.clock.advance(2100); take(q); tap(q, 60); assert.equal(ons(take(q))[0].p, 48)
  const r = make({ parts: 3, spread: 12, restart: 0 }); r.play(0, 1, 0.25); tap(r, 60); r.clock.advance(3000); r.play(5, 5.25, 0.25); take(r); tap(r, 60); assert.equal(ons(take(r))[0].p, 48)
})
test('the first note of a song counts once, before or after the first tick', () => {
  for (const before of [true, false]) { const p = make({ parts: 3, spread: 12 }), at = []; p.clock.advance(3000); const bang = b => { p.beats = b; p.emit(p.metro, 0, ['bang']) }
    for (let i = 0; i < 4; i++) { if (!before) bang(i / 4); p.note(60, 100); if (before) bang(i / 4); p.clock.advance(125); p.note(60, 0); at.push(ons(take(p))[0].p / 12 - 3) } assert.deepEqual(at, [1, 2, 3, 1], `${before}`) }
})
test('Step follows the place in the bar, not the number of notes', () => {
  const p = make({ rule: 4, parts: 4, spread: 12, turn: 0 }), got = []
  for (let i = 0; i < 32; i++) { p.beats = i / 4; p.emit(p.metro, 0, ['bang']); if (i % 3 === 0) { p.note(60, 100); got.push([i, ons(take(p))[0].p / 12 - 3]) } p.clock.advance(125); p.note(60, 0); take(p) }
  for (const [i, part] of got) assert.equal(part, i % 4 + 1, `step ${i}`)
})
test('the same Seed deals the same way, another one does not', () => { const go = seed => parts({ rule: 1, seed, parts: 6 }, 40).join(); assert.equal(go(5), go(5)); assert.notEqual(go(5), go(6)) })
test('every parameter at both ends gives legal notes and releases them', () => {
  for (const id of Object.keys(make().params)) for (const v of [-1e9, 1e9]) for (const rule of [0, 1, 2, 3, 4]) {
    const p = make({ rule, [id]: v }); p.play(0, 1, 0.25); for (const n of [0, 5, 60, 64, 120, 127]) p.note(n, 100); p.play(1, 2, 0.25); for (const n of [0, 5, 60, 64, 120, 127]) p.note(n, 0); p.clock.advance(5000); const l = take(p); balanced(l, `${id} ${v}`); assert.ok(ons(l).length || id === 'part', `${id} ${v}`)
  }
})
const dice = seed => () => (seed = seed * 16807 % 2147483647) / 2147483647
for (const clock of ['max', 'date', 'still']) test(`no order of events leaves a note on (clock: ${clock})`, () => {
  let notes = 0
  for (let run = 1; run <= 100; run++) {
    const r = dice(run * 7919), p = make({}, { clock }), ids = Object.keys(p.params), down = new Set(); let beat = 0
    for (let i = 0; i < 120; i++) {
      const x = r(), n = 40 + Math.floor(r() * 24)
      if (x < 0.4) { p.note(n, 1 + Math.floor(r() * 126)); down.add(n) } else if (x < 0.65) { const k = [...down][Math.floor(r() * down.size)] ?? n; p.note(k, 0); down.delete(k) }
      else if (x < 0.8) { const id = ids[Math.floor(r() * ids.length)], s = p.params[id].spec, hi = s.parameter_mmax ?? 127, lo = s.parameter_mmin ?? 0; p.set(id, lo + r() * (hi - lo)) }
      else if (x < 0.9) { p.beats = beat += 0.25; p.emit(p.metro, 0, ['bang']) } else p.clock.advance(r() * 300)
    }
    for (const n of down) p.note(n, 0); p.clock.advance(300000); const l = take(p); balanced(l, `run ${run}`); notes += ons(l).length; assert.deepEqual(p.errors(), [])
  }
  assert.ok(notes > 2000, `${notes}`)
})
test('2,000 notes work, deleting the device ends what sounds, the display draws every state', () => {
  const p = make({ double: 50, ring: 300 }); for (let i = 0; i < 2000; i++) tap(p, 36 + i % 48, 90, 2); p.note(60, 0); p.clock.advance(1000); balanced(take(p))
  p.note(60, 90); tap(p, 64); script(p).notifydeleted(); const l = take(p); balanced(l); assert.ok(ons(l).length >= 2)
  const q = make(); for (const n of [2, 6]) for (const part of [0, 1, 6]) for (const turn of [0, 1, 2, 3]) { q.set('parts', n).set('part', part).set('turn', turn); assert.match(q.hero.paint(), /part/i) } p.set('parts', 2); p.hero.paint()
})
