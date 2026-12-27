import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const script = p => p.find('v8.codebox').find(n => n.box.varname === 'script').script.g
/** A new device in C major with no bass. A Live Set with observers can be given, because the harness has none. */
function make(set = {}, { clock = 'max', live } = {}) {
  const p = new Patch('onekey', { load: false }), g = script(p)
  Object.defineProperty(g.max, 'time', { get: () => clock === 'max' ? p.clock.now : 5, configurable: true })
  if (live) g.LiveAPI = class { constructor(cb, path) { this.cb = cb; this.path = path } get id() { return live.ready ? '3' : '0' } set property(k) { live.watch.push(() => this.cb([k, ...[].concat(live[k])])); live.watch.at(-1)() } }
  for (const id of Object.keys(p.params)) p.emit(p.params[id].node, 0, [p.params[id].value])
  for (const [k, v] of Object.entries({ bass: 0, top: 0, ...set })) p.set(k, v)
  p.clock.advance(400); p.midi.length = 0
  return p
}
const take = p => { p.clock.advance(0); return p.midi.splice(0).filter(m => m.port === 0).map(m => ({ t: m.time, p: m.data[0], v: m.data[1] })) }
const ons = l => l.filter(m => m.v > 0), up = (a, b) => a - b
const chord = (p, n, v = 100) => { p.note(n, v); const r = ons(take(p)).map(m => m.p).sort(up); p.note(n, 0); take(p); return r }
const name = p => [...p.hero.g.V.name]
function balanced(log, what = '') {
  const on = {}
  for (const m of log) { assert.ok(m.p >= 0 && m.p <= 127 && m.v >= 0 && m.v <= 127, what); assert.equal(!!on[m.p], m.v === 0, `${what}: pitch ${m.p} got ${m.v ? 'a second note-on' : 'a note-off while silent'} at ${m.t}`); on[m.p] = m.v > 0 }
  assert.deepEqual(Object.keys(on).filter(k => on[k]), [], `${what}: stuck`)
}
const moved = (a, b) => a.reduce((s, x, i) => s + Math.abs(x - b[i]), 0), SONG = [60, 57, 65, 55, 64, 57, 62, 55, 60, 65, 71, 64, 57, 62, 55, 60]

test('the seven chords of C major, by notes and by name', () => {
  const p = make({ voicing: 2 }), want = { 60: ['Cmaj7', 'I'], 62: ['Dm7', 'ii'], 64: ['Em7', 'iii'], 65: ['Fmaj7', 'IV'], 67: ['G7', 'V'], 69: ['Am7', 'vi'], 71: ['Bm7b5', 'viio'] }
  for (const [k, n] of Object.entries(want)) { chord(p, +k); assert.deepEqual(name(p), n) }
  assert.deepEqual(chord(p, 62), [62, 65, 69, 72]); p.set('notes', 3); assert.deepEqual(chord(p, 71), [71, 74, 77]); assert.deepEqual(name(p), ['Bdim', 'viio']); p.set('notes', 5); assert.deepEqual(chord(p, 60), [60, 64, 67, 71, 74]); assert.equal(name(p)[0], 'Cmaj9')
})
test('Stack: fourths, suspended and sixth chords', () => {
  const p = make({ voicing: 2, notes: 3 }), at = s => { p.set('stack', s); return [chord(p, 60), name(p)[0]] }
  assert.deepEqual(at(1), [[60, 65, 71], 'Cmaj7sus4']); assert.deepEqual(at(2), [[60, 62, 67], 'Csus2']); assert.deepEqual(at(3), [[60, 65, 67], 'Csus4']); p.set('notes', 4); assert.deepEqual(at(4), [[60, 64, 67, 69], 'C6'])
})
test('Smooth keeps the tones of the chord and moves far less than root position', () => {
  for (const notes of [3, 4, 5]) {
    const s = make({ notes }), r = make({ notes, voicing: 2 }), a = SONG.map(n => chord(s, n)), b = SONG.map(n => chord(r, n))
    a.forEach((c, i) => assert.deepEqual([...new Set(c.map(x => x % 12))].sort(up), [...new Set(b[i].map(x => x % 12))].sort(up)))
    const sum = l => l.slice(1).reduce((t, c, i) => t + moved(c, l[i]), 0) / notes / (l.length - 1); assert.ok(sum(a) < 1.9 && sum(a) < sum(b) * 0.35, `${notes} notes: ${sum(a).toFixed(2)} against ${sum(b).toFixed(2)} semitones per voice`)
  }
})
test('no other voicing of the chord is nearer: compared with every one, and with every pairing of voices', () => {
  const p = make({ notes: 4, centre: 62, width: 14 }); let last = chord(p, 60)
  const perms = l => l.length < 2 ? [l] : l.flatMap((x, i) => perms([...l.slice(0, i), ...l.slice(i + 1)]).map(q => [x, ...q])), P4 = perms([0, 1, 2, 3])
  const free = v => { const mean = v.reduce((a, b) => a + b) / 4; return Math.abs(mean - 62) <= 4 && Math.abs(v[3] - v[0] - 14) <= 3 }          // where Centre and Width leave the choice free
  for (const n of SONG.slice(1)) {
    const got = chord(p, n), pcs = got.map(x => x % 12); let least = Infinity
    const go = (i, v) => { if (i === 4) { const s = [...v].sort(up); if (new Set(s).size === 4 && free(s)) for (const q of P4) least = Math.min(least, q.reduce((t, j, k) => t + Math.abs(s[k] - last[j]), 0)); return } for (let x = 36 + (pcs[i] - 36 % 12 + 12) % 12; x < 90; x += 12) go(i + 1, [...v, x]) }
    go(0, []); assert.ok(moved(got, last) <= least + 1e-9, `${last} -> ${got}: ${moved(got, last)}, possible ${least}`); last = got
  }
})
test('Centre moves the chords, Width opens them, and a long song does not drift away', () => {
  const mean = (c, w) => { const p = make({ centre: c, width: w }); let last; for (let i = 0; i < 200; i++) { last = chord(p, SONG[i % 16] + 12 * (i % 3)); const m = last.reduce((a, b) => a + b) / 4; assert.ok(Math.abs(m - c) <= 7, `${m} around ${c}`) } return SONG.map(n => chord(p, n)) }
  mean(48, 14); mean(80, 14); const span = l => l.reduce((s, c) => s + c[3] - c[0], 0) / l.length, close = span(mean(62, 9)), open = span(mean(62, 28)); assert.ok(close < 13 && open > 23, `${close} ${open}`)
})
test('Key on Top: the key is the highest note, the others are right below it', () => { const p = make({ voicing: 1 }); for (const k of SONG) { const c = chord(p, k + 12); assert.equal(c.at(-1), k + 12); assert.ok(c.at(-1) - c[0] < 12); assert.equal(c.length, 4) } })
test('Bass is the root in its octave, Notes counts without it', () => { for (const [i, lo] of [[1, 48], [2, 36], [3, 24]]) { const p = make({ bass: i, centre: 72 }); for (const k of [60, 62, 71]) { const c = chord(p, k); assert.equal(c[0], lo + k % 12); assert.equal(c.length, 5) } } })
test('keys outside the scale play the dominant of the next scale note, or the nearest chord', () => {
  const p = make({ voicing: 2 }); for (const [k, n] of [[61, 'A7'], [63, 'B7'], [66, 'D7'], [68, 'E7'], [70, 'F#7']]) { chord(p, k); assert.equal(name(p)[0], n) }
  const c = chord(p, 61); assert.ok(c.includes(61)); p.set('outside', 1); assert.deepEqual(chord(p, 61), chord(p, 60)); assert.deepEqual(chord(p, 66), chord(p, 65))
})
test('Touch adds one, then two notes to hard hits; Top softens all but the highest', () => {
  const p = make({ notes: 3, touch: 100 }); assert.deepEqual([40, 63, 64, 95, 96, 127].map(v => chord(p, 60, v).length), [3, 3, 4, 4, 5, 5]); p.set('touch', 0); assert.equal(chord(p, 60, 127).length, 3)
  p.set('top', 50); p.note(60, 100); const l = ons(take(p)).sort((a, b) => a.p - b.p); assert.deepEqual(l.map(m => m.v), [70, 70, 100])
})
test('Tie lets shared notes ring between overlapping chords; without it all are struck again', () => {
  for (const tie of [1, 0]) { const p = make({ tie, notes: 3 }); p.note(60, 100); const a = take(p); p.note(57, 100); const b = take(p), shared = a.filter(m => ons([...a.filter(x => 0), ...b]).some(x => x.p === m.p)).length; assert.equal(ons(b).length, tie ? 1 : 3); assert.equal(shared, tie ? 0 : 2); p.note(60, 0); assert.equal(take(p).length, 0); p.note(57, 0); balanced([...a, ...b, ...take(p)]) }
})
test("Scale Live follows the Set's scale and its changes, also when Live answers late; other scales ignore it", () => {
  const live = { ready: false, watch: [], root_note: 2, scale_intervals: [0, 2, 3, 5, 7, 8, 10] }, p = make({ voicing: 2, notes: 3 }, { live })
  assert.deepEqual(chord(p, 60), [60, 64, 67]); live.ready = true; p.clock.advance(1100); assert.deepEqual(chord(p, 62), [62, 65, 69])
  live.root_note = 9; live.scale_intervals = [0, 3, 5, 7, 10]; live.watch.forEach(f => f()); assert.deepEqual(chord(p, 69), [69, 74, 79]); assert.equal(live.watch.length, 2)
  p.set('scale', 1).set('key', 7); assert.deepEqual(chord(p, 62), [62, 66, 69]); assert.deepEqual(p.errors(), [])
})
test('a five-note scale gives six-note chords without a pitch twice, on every key in every voicing', () => {
  const live = { ready: true, watch: [], root_note: 7, scale_intervals: [0, 2, 4, 7, 9] }; for (const voicing of [0, 1, 2]) { const p = make({ voicing, notes: 6 }, { live }); for (let k = 0; k < 128; k++) { p.note(k, 90); const l = take(p); p.note(k, 0); balanced([...l, ...take(p)], `${voicing} ${k}`) } }
})
test('a rest makes the next chord independent of what came before, so a loop repeats', () => { const p = make(), go = () => SONG.map(n => chord(p, n)); const a = go(); p.clock.advance(2100); assert.deepEqual(go(), a); const q = make(); assert.deepEqual(SONG.map(n => chord(q, n)), a) })
test('every parameter at both ends, on every key, gives 1 to 7 legal notes and releases them', () => {
  for (const id of Object.keys(make().params)) for (const v of [-1e9, 1e9]) for (const voicing of [0, 1, 2]) { const p = make({ voicing, bass: 2, [id]: v }); for (let k = 0; k < 128; k += 3) { p.note(k, 100); const l = take(p); p.note(k, 0); const m = [...l, ...take(p)]; balanced(m, `${id} ${v} ${k}`); assert.ok(l.length >= 1 && l.length <= 7) } }
})
const dice = seed => () => (seed = seed * 16807 % 2147483647) / 2147483647
for (const clock of ['max', 'still']) test(`no order of events leaves a note on (clock: ${clock})`, () => {
  let notes = 0
  for (let run = 1; run <= 60; run++) {
    const r = dice(run * 7919), p = make({}, { clock }), ids = Object.keys(p.params), down = new Set()
    for (let i = 0; i < 100; i++) {
      const x = r(), n = 40 + Math.floor(r() * 24)
      if (x < 0.4) { p.note(n, 1 + Math.floor(r() * 126)); down.add(n) } else if (x < 0.65) { const k = [...down][Math.floor(r() * down.size)] ?? n; p.note(k, 0); down.delete(k) }
      else if (x < 0.9) { const id = ids[Math.floor(r() * ids.length)], s = p.params[id].spec, hi = s.parameter_mmax ?? 127, lo = s.parameter_mmin ?? 0; p.set(id, lo + r() * (hi - lo)) } else p.clock.advance(r() * 300)
    }
    for (const n of down) p.note(n, 0); p.clock.advance(1000); const l = take(p); balanced(l, `run ${run}`); notes += ons(l).length; assert.deepEqual(p.errors(), [])
  }
  assert.ok(notes > 1500, `${notes}`)
})
test('2,000 notes are fast enough; deleting the device ends the chord; the display draws all sizes', () => {
  const p = make({ notes: 6, width: 36 }), t = process.cpuUsage(); for (let i = 0; i < 2000; i++) { p.note(36 + i * 5 % 48, 90); if (i % 2) p.note(36 + i * 5 % 48, 0); p.clock.advance(5) } const each = (process.cpuUsage(t).user) / 2e6; assert.ok(each < 3, `${each} ms a chord`); console.log(`largest chord: ${each.toFixed(2)} ms`)
  p.note(60, 90); script(p).notifydeleted(); balanced(take(p)); assert.match(p.hero.paint(), /<path/); for (let i = 2; i < 7; i++) { p.set('notes', i); p.note(60 + i, 90); p.hero.paint() }
})
