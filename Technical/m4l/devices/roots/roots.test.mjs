import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const script = p => p.find('v8.codebox').find(n => n.box.varname === 'script').script.g
function make(set = {}, { clock = 'max', live } = {}) {
  const p = new Patch('roots', { load: false }), g = script(p)
  Object.defineProperty(g.max, 'time', { get: () => clock === 'max' ? p.clock.now : 5, configurable: true })
  if (live) g.LiveAPI = class { constructor(cb) { this.cb = cb } get id() { return live.ready ? '3' : '0' } set property(k) { live.fire = () => this.cb([k, live[k]]); live.fire() } }
  for (const id of Object.keys(p.params)) p.emit(p.params[id].node, 0, [p.params[id].value])
  for (const [k, v] of Object.entries(set)) p.set(k, v)
  p.clock.advance(400); p.midi.length = 0; p.t0 = p.clock.now
  return p
}
const take = p => { p.clock.advance(0); return p.midi.splice(0).filter(m => m.port === 0).map(m => ({ t: Math.round(m.time - p.t0), p: m.data[0], v: m.data[1] })) }
const ons = l => l.filter(m => m.v > 0), down = (p, l, v = 100) => l.forEach(n => p.note(n, v)), lift = (p, l) => l.forEach(n => p.note(n, 0))
const show = l => l.map(m => `${m.t} ${m.p} ${m.v}`)
function sounding(log, on = new Set(), what = '') {
  for (const m of log) { assert.ok(m.p >= 0 && m.p <= 127 && m.v >= 0 && m.v <= 127, what); assert.equal(on.has(m.p), m.v === 0, `${what}: pitch ${m.p} got ${m.v ? 'a second note-on' : 'a note-off while silent'} at ${m.t}`); m.v ? on.add(m.p) : on.delete(m.p) }
  return on
}
const silent = (log, what) => assert.deepEqual([...sounding(log, new Set(), what)], [], `${what}: stuck`)
const NAMES = ['C', 'Db', 'D', 'Eb', 'E', 'F', 'F#', 'G', 'Ab', 'A', 'Bb', 'B']
/** The bass a chord gets, as a pitch class. */
const bassOf = notes => { const p = make({ bass_low: 24 }); down(p, notes); p.clock.advance(30); const l = ons(take(p)).filter(m => m.p < 36); assert.equal(l.length, 1); return l[0].p % 12 }

test('the root is right for triads and sevenths on every note, in every inversion', () => {
  const kinds = { major: [0, 4, 7], minor: [0, 3, 7], diminished: [0, 3, 6], 'dominant 7': [0, 4, 7, 10], 'major 7': [0, 4, 7, 11], 'added 9': [0, 4, 7, 14], 'dominant 9': [0, 4, 7, 10, 14], fifth: [0, 7], 'major third': [0, 4] }
  let n = 0; for (const [name, k] of Object.entries(kinds)) for (let r = 0; r < 12; r += name === 'major' || name === 'minor' ? 1 : 5) for (let inv = 0; inv < k.length; inv++) { assert.equal(bassOf(k.map((x, i) => 48 + r + x + (i < inv ? 24 : 0))), r, `${NAMES[r]} ${name}, inversion ${inv}`); n++ }
  assert.ok(n > 120, `${n}`)
})
test('chords with two readings follow the lowest note', () => {
  for (const [notes, root] of [[[57, 60, 64, 67], 9], [[60, 64, 67, 69], 0], [[62, 65, 69, 72], 2], [[65, 69, 72, 74], 5], [[59, 62, 65, 69], 11], [[60, 65, 67], 0], [[65, 67, 72], 5], [[60, 64, 68], 0], [[64, 68, 72], 4], [[59, 62, 65, 68], 11], [[60, 63], 0]]) assert.equal(bassOf(notes), root, `${notes}`)
})
test('the chord is never delayed, the bass comes after Wait in the octave from Bass Low, and all end with the keys', () => {
  const p = make({ bass_low: 28, wait: 20 }); down(p, [64, 67, 72], 90); p.clock.advance(100); lift(p, [67, 64, 72])
  assert.deepEqual(show(take(p)), ['0 64 90', '0 67 90', '0 72 90', '20 36 90', '100 67 0', '100 64 0', '100 72 0', '100 36 0'])
  for (const low of [12, 28, 36, 43]) { const q = make({ bass_low: low }); down(q, [59, 62, 67]); q.clock.advance(30); const b = Math.min(...take(q).map(m => m.p)); assert.ok(b >= low && b < low + 12 && b % 12 === 7, `${b}`) }
})
test('Low Note, Root + 5th with an altered fifth, and Bass Level', () => {
  const bass = (set, notes) => { const p = make(set); down(p, notes, 80); p.clock.advance(30); return ons(take(p)).filter(m => m.p < 48).map(m => [m.p, m.v]) }
  assert.deepEqual(bass({ bass: 2 }, [64, 67, 72]), [[28, 80]]); assert.deepEqual(bass({ bass: 3 }, [64, 67, 72]), [[36, 80], [43, 80]]); assert.deepEqual(bass({ bass: 3 }, [59, 62, 65]), [[35, 80], [41, 80]]); assert.deepEqual(bass({ bass_level: 50 }, [60, 64, 67]), [[36, 40]])
})
test('neutral settings pass everything through unchanged', () => { const p = make({ bass: 0 }); down(p, [60, 64], 77); p.clock.advance(50); lift(p, [60, 64]); assert.deepEqual(show(take(p)), ['0 60 77', '0 64 77', '50 60 0', '50 64 0']) })
test('Hold keeps a chord until the next one, and lets you add notes while a key is down', () => {
  const p = make({ latch: 1 }), on = new Set(); down(p, [60, 64, 67]); p.clock.advance(300); lift(p, [60, 64, 67]); p.clock.advance(5000); sounding(take(p), on); assert.deepEqual([...on].sort(), [36, 60, 64, 67])
  down(p, [57]); p.clock.advance(200); p.note(60, 90); p.note(64, 90); p.clock.advance(200); lift(p, [57, 60, 64]); sounding(take(p), on); assert.deepEqual([...on].sort(), [33, 57, 60, 64]); p.set('latch', 0); sounding(take(p), on); assert.equal(on.size, 0)
})
test('Hold with overlapping chords changes the chord instead of piling it up', () => {
  const p = make({ latch: 1, bass: 0 }), on = new Set(); down(p, [60, 64, 67]); p.clock.advance(500); down(p, [62, 65, 69]); p.clock.advance(40); lift(p, [60, 64, 67]); p.clock.advance(300); lift(p, [62, 65, 69]); sounding(take(p), on); assert.deepEqual([...on].sort(), [62, 65, 69])
  const q = make({ latch: 1, bass: 0 }), of = new Set(); q.note(60, 90); q.clock.advance(15); q.note(64, 90); q.clock.advance(15); q.note(67, 90); q.clock.advance(40); lift(q, [60, 64, 67]); sounding(take(q), of); assert.equal(of.size, 3)        // a short chord stays whole
})
test('Add switches single notes, and the bass follows', () => {
  const p = make({ latch: 2 }), on = new Set(), tap = n => { p.note(n, 100); p.clock.advance(50); p.note(n, 0); p.clock.advance(50); sounding(take(p), on); return [...on].sort().join() }
  assert.equal(tap(60), '36,60'); assert.equal(tap(64), '36,60,64'); assert.equal(tap(57), '33,57,60,64'); assert.equal(tap(57), '36,60,64'); tap(60); assert.equal(tap(64), '')
})
test('turning Latch off keeps what the fingers still hold', () => { const p = make({ latch: 1, bass: 0 }), on = new Set(); down(p, [60, 64, 67]); lift(p, [60, 64]); p.set('latch', 0); sounding(take(p), on); assert.deepEqual([...on], [67]); lift(p, [67]); sounding(take(p), on); assert.equal(on.size, 0) })
test('a held chord ends when Live stops, unless Stop With Live is off or Live never ran', () => {
  for (const [stop, ran, left] of [[1, true, 0], [0, true, 4], [1, false, 4]]) for (const tempo of [30, 120]) {
    const p = make({ latch: 1, stop, drone: 0 }), on = new Set(); p.tempo = tempo; if (ran) p.play(0, 1, 0.25); down(p, [60, 64, 67]); lift(p, [60, 64, 67]); if (ran) p.play(1, 9, 0.25); else p.clock.advance(3000)
    sounding(take(p), on); assert.equal(on.size, 4, 'still held while Live plays'); p.clock.advance(2500); sounding(take(p), on); assert.equal(on.size, left, `${stop} ${ran} ${tempo}`)
  }
})
test('Restrike off lets the bass ring while the root stays', () => {
  for (const again of [0, 1]) { const p = make({ again }); down(p, [60, 64, 67]); p.clock.advance(100); p.note(71, 90); p.clock.advance(100); assert.equal(ons(take(p)).filter(m => m.p === 36).length, 1 + again); p.note(57, 90); p.clock.advance(100); lift(p, [57, 60, 64, 67, 71]); p.clock.advance(100) }
})
test('the drone stays through chord changes and short gaps, then ends after Linger', () => {
  const p = make({ drone: 3, bass: 0, drone_low: 36, linger: 500, drone_level: 50, drone_key: 3 }); down(p, [62, 65, 69]); let l = take(p); assert.deepEqual(l.filter(m => m.p < 50).map(m => [m.p, m.v]), [[38, 64], [45, 64]])
  p.clock.advance(300); lift(p, [62, 65, 69]); p.clock.advance(400); down(p, [60, 64, 67]); p.clock.advance(3000); lift(p, [60, 64, 67]); l = [...l, ...take(p)]; assert.equal(l.filter(m => m.p < 50).length, 2); p.clock.advance(499); assert.equal(take(p).length, 0); p.clock.advance(2); l = [...l, ...take(p)]; silent(l, 'drone')
})
test("Drone Key Live follows the Set, also while it sounds and when Live answers late", () => {
  const live = { ready: false, root_note: 9 }, p = make({ drone: 1, bass: 0, linger: 0 }, { live }), on = new Set(), low = () => { sounding(take(p), on); return [...on].filter(x => x < 50) }
  down(p, [60]); assert.deepEqual(low(), [36]); live.ready = true; p.clock.advance(1200); assert.deepEqual(low(), [45]); live.root_note = 2; live.fire(); assert.deepEqual(low(), [38]); p.set('drone_key', 6); assert.deepEqual(low(), [41]); live.root_note = 4; live.fire(); assert.deepEqual(low(), [41]); lift(p, [60]); assert.deepEqual(low(), [])
})
test('bass, drone and chord may meet on one pitch: it sounds until the last of them ends', () => {
  const p = make({ drone: 1, drone_low: 36, drone_key: 1, bass_low: 36, linger: 1000 }), on = new Set(); down(p, [36, 40, 43]); p.clock.advance(100); lift(p, [36]); sounding(take(p), on); assert.ok(on.has(36)); lift(p, [40, 43]); sounding(take(p), on); assert.deepEqual([...on], [36]); p.clock.advance(1100); sounding(take(p), on); assert.equal(on.size, 0)
})
test('copies that play Chord, Bass and Drone add up to All', () => {
  const go = part => { const p = make({ part, drone: 3, latch: 1 }); for (const c of [[60, 64, 67], [57, 60, 64], [62, 65, 69]]) { down(p, c); p.clock.advance(200); lift(p, c); p.clock.advance(200) } p.set('latch', 0); p.clock.advance(5000); const l = take(p); silent(l, `part ${part}`); return ons(l).map(m => `${m.t} ${m.p} ${m.v}`) }
  const single = [1, 2, 3].map(go); assert.deepEqual(single.flat().sort(), go(0).sort()); assert.deepEqual(single.map(l => l.length), [9, 3, 2])
})
test('turning Play to one part ends the others at once', () => {
  for (const [part, left] of [[1, [60, 64, 67]], [2, [36]], [3, [50]]]) { const p = make({ drone: 1, drone_low: 48, drone_key: 3 }), on = new Set(); down(p, [60, 64, 67]); p.clock.advance(100); sounding(take(p), on); assert.equal(on.size, 5); p.set('part', part); sounding(take(p), on); assert.deepEqual([...on].sort(), left); lift(p, [60, 64, 67]); p.clock.advance(2000); sounding(take(p), on); assert.equal(on.size, 0) }
})
test('every parameter at both ends, in every latch mode, gives legal notes and can be ended', () => {
  for (const id of Object.keys(make().params)) for (const v of [-1e9, 1e9]) for (const latch of [0, 1, 2]) {
    const p = make({ latch, drone: 3, bass: 3, [id]: v }); p.play(0, 1, 0.25); for (const c of [[0, 4, 7], [120, 124, 127], [60, 64, 67]]) { down(p, c); p.play(1, 1.5, 0.25); lift(p, c); p.clock.advance(20) } p.set('latch', 0); p.clock.advance(9000); const l = take(p); silent(l, `${id} ${v} ${latch}`); assert.ok(ons(l).length, `${id} ${v}`)
  }
})
const dice = seed => () => (seed = seed * 16807 % 2147483647) / 2147483647
for (const clock of ['max', 'still']) test(`no order of events leaves a note on once Latch is off (clock: ${clock})`, () => {
  let notes = 0
  for (let run = 1; run <= 80; run++) {
    const r = dice(run * 7919), p = make({}, { clock }), ids = Object.keys(p.params), held = new Set(); let beat = 0
    for (let i = 0; i < 100; i++) {
      const x = r(), n = 40 + Math.floor(r() * 24)
      if (x < 0.4) { p.note(n, 1 + Math.floor(r() * 126)); held.add(n) } else if (x < 0.65) { const k = [...held][Math.floor(r() * held.size)] ?? n; p.note(k, 0); held.delete(k) }
      else if (x < 0.85) { const id = ids[Math.floor(r() * ids.length)], s = p.params[id].spec, hi = s.parameter_mmax ?? 127, lo = s.parameter_mmin ?? 0; p.set(id, lo + r() * (hi - lo)) }
      else if (x < 0.92) { p.beats = beat += 0.25; p.emit(p.metro, 0, ['bang']) } else p.clock.advance(r() * 300)
    }
    if (run % 2) { p.set('latch', 0); for (const n of held) p.note(n, 0) } else { for (const n of held) p.note(n, 0); p.set('latch', 0) }
    p.clock.advance(20000); const l = take(p); silent(l, `run ${run}`); notes += ons(l).length; assert.deepEqual(p.errors(), [])
  }
  assert.ok(notes > 1500, `${notes}`)
})
test('2,000 notes work; deleting the device ends a held chord; the display draws every state', () => {
  const p = make({ latch: 1, drone: 3 }); for (let i = 0; i < 2000; i++) { p.note(36 + i * 5 % 48, 90); p.clock.advance(5); if (i % 3) p.note(36 + i * 5 % 48, 0) } script(p).notifydeleted(); silent(take(p), 'deleted')
  for (const bass of [0, 1, 2, 3]) for (const drone of [0, 3]) { const q = make({ bass, drone }); assert.match(q.hero.paint(), /Root/); down(q, [40, 99]); q.clock.advance(50); q.hero.paint(); lift(q, [40, 99]); q.hero.paint() }
})
