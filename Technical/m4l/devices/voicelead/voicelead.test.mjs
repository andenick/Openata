import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
const cpu = () => { const c = process.cpuUsage(); return (c.user + c.system) / 1000 }        // ms of work, so that a busy computer does not matter

let id = 1
const chord = (t, d, ...p) => p.map((pitch, i) => ({ note_id: id++, pitch, start_time: t, duration: d, velocity: 80 + i, mute: 0, release_velocity: 40 }))
const song = (chords, d = 1) => chords.flatMap((p, i) => chord(i * d, d, ...p))
const major = r => [r, r + 4, r + 7], minor = r => [r, r + 3, r + 7]
const lead = (notes, set = {}, ctx = {}) => { const p = new Patch('voicelead'); for (const [k, v] of Object.entries(set)) p.set(k, v); const out = p.apply(notes, ctx), at = {}; for (const n of out) (at[n.start_time] ??= []).push(n.pitch); return { p, out, chords: Object.keys(at).map(Number).sort((a, b) => a - b).map(t => at[t].sort((a, b) => a - b)), moved: p.hero.g.V.moved } }
const pcs = l => l.map(v => v % 12).sort((a, b) => a - b).join()
const cost = (a, b) => a.reduce((s, v, i) => s + Math.abs(v - b[i]), 0), sum = (l, loop) => l.slice(1).reduce((s, v, i) => s + cost(l[i], v), loop ? cost(l.at(-1), l[0]) : 0)
const rnd = (s => () => (s = (s * 16807) % 2147483647) / 2147483647)(99)
const pick = n => Math.floor(rnd() * n)
const some = (n, size = 3, lo = 48, room = 12) => Array.from({ length: n }, () => { const s = new Set(); while (s.size < size) s.add(lo + pick(room)); return [...s].sort((a, b) => a - b) })
// Written separately from the device: every voicing of a chord between lo and hi, as all combinations of octaves.
const every = (p, lo, hi, widest = 24, gap = 1) => {
  let sets = [[]]; for (const q of p) { const own = []; for (let v = lo; v <= hi; v++) if (v % 12 === q % 12) own.push(v); sets = sets.flatMap(s => own.map(v => [...s, v])) }
  const seen = new Map(); for (const s of sets) { const v = s.sort((a, b) => a - b); if (v.at(-1) - v[0] <= widest && v.every((q, i) => !i || q - v[i - 1] >= gap)) seen.set(v.join(), v) } return [...seen.values()]
}
const brute = (chords, sets, loop) => { let best = Infinity; const walk = (i, last, s) => { if (s >= best) return; if (i === chords.length) { best = Math.min(best, s + (loop ? cost(last, chords[0]) : 0)); return } for (const v of sets[i]) walk(i + 1, v, s + cost(last, v)) }; walk(1, chords[0], 0); return best }

test('C F and G C move the textbook 3 semitones, C A minor 2, C E 2, F G 6', () => {
  for (const [a, b, n] of [[major(60), major(65), 3], [major(67), major(60), 3], [major(60), minor(57), 2], [major(65), major(67), 6], [major(60), major(64), 2], [major(60), minor(64), 1]]) { const r = lead(song([a, b]), { loop: 0 }); assert.equal(sum(r.chords, 0), n, `${a} to ${b}: ${r.chords[1]}`); assert.equal(r.moved[2], n); assert.equal(r.moved[1], cost(a, b)) }
})
test('the total is the true minimum: 80 random progressions against every possible path', () => {
  for (let i = 0; i < 80; i++) {
    const loop = i % 2, n = 3 + i % 3, x = some(n, 3 + (i % 10 === 0)), sets = x.map(p => every(p, 40, 72)), r = lead(song(x), { loop, low: 40, high: 72 }), best = brute(x, sets, loop)
    assert.equal(sum(r.chords, loop), best, `run ${i}: ${JSON.stringify(x)} became ${JSON.stringify(r.chords)}`); assert.equal(r.moved[2], best)
  }
})
test('looking at the whole progression beats going chord by chord', () => {
  let whole = 0, steps = 0
  for (let i = 0; i < 20; i++) { const x = some(8), sets = x.map(p => every(p, 36, 84)); let at = x[0], s = 0; for (const set of sets.slice(1)) { const v = set.reduce((a, b) => cost(at, b) < cost(at, a) ? b : a); s += cost(at, v); at = v } s += cost(at, x[0]); const w = sum(lead(song(x)).chords, 1); assert.ok(w <= s); whole += w; steps += s }
  assert.ok(whole < 0.95 * steps, `whole ${whole}, chord by chord ${steps}`)
})
test('chords of different size: the reported total is the smallest alignment, over 20 progressions', () => {
  const align = (a, b) => { if (a.length === b.length) return cost(a, b); const t = a.map(() => []); a.forEach((v, i) => b.forEach((w, j) => { t[i][j] = Math.abs(v - w) + (i || j ? Math.min(t[i - 1]?.[j] ?? 1e9, t[i][j - 1] ?? 1e9, t[i - 1]?.[j - 1] ?? 1e9) : 0) })); return t.at(-1).at(-1) }
  for (let i = 0; i < 20; i++) {
    const x = Array.from({ length: 5 }, () => some(1, 3 + pick(4), 48, 18)[0]), S = x.map(p => every(p, 36, 78)), r = lead(song(x), { low: 36, high: 78, bass: 3 }); let at = [[x[0], 0]]
    for (const set of S.slice(1)) at = set.map(v => [v, Math.min(...at.map(([u, s]) => s + align(u, v)))])
    const best = Math.min(...at.map(([v, s]) => s + align(v, x[0]))), got = r.chords.reduce((s, c, k) => s + align(c, r.chords[(k + 1) % 5]), 0); assert.equal(r.moved[2], best); assert.equal(got, best)
  }
})
test('every note keeps its letter, its time, its touch and its id; the first chord stays', () => {
  const x = song(some(8, 4)), r = lead(x), by = new Map(x.map(n => [n.note_id, n])); assert.equal(r.out.length, x.length); assert.deepEqual(r.chords[0], x.slice(0, 4).map(n => n.pitch).sort((a, b) => a - b))
  for (const n of r.out) { const o = by.get(n.note_id); assert.equal(n.pitch % 12, o.pitch % 12); assert.equal(n.start_time, o.start_time); assert.equal(n.velocity, o.velocity); assert.equal(n.release_velocity, 40); assert.ok(n.duration <= o.duration) }
})
test('a progression that is already smooth does not change', () => { const x = song([[60, 64, 67], [60, 65, 69], [59, 62, 67], [60, 64, 67]]); assert.deepEqual(lead(x).out.map(n => n.pitch), x.map(n => n.pitch)) })
test('single notes, pairs and muted chords pass untouched', () => { const x = [...chord(0, 1, 60), ...chord(1, 1, 40, 90), ...chord(2, 1, 60, 64, 67).map(n => ({ ...n, mute: 1 })), ...chord(3, 1, 72, 76, 79)]; assert.deepEqual(lead(x).out.sort((a, b) => a.note_id - b.note_id).map(n => ({ ...n })), x) })
test('Bass: Stay keeps the note, Same keeps the letter lowest, Free inverts, Auto stays only for a low bass', () => {
  const x = [major(60), major(65), major(67)], wide = x.map(p => [p[0] - 24, ...p])
  assert.deepEqual(lead(song(x), { bass: 1 }).chords.map(c => c[0]), [60, 65, 67]); assert.deepEqual(lead(song(x), { bass: 2 }).chords.map(c => c[0] % 12), [0, 5, 7]); assert.notDeepEqual(lead(song(x), { bass: 3 }).chords.map(c => c[0] % 12), [0, 5, 7])
  assert.deepEqual(lead(song(x)).chords, lead(song(x), { bass: 3 }).chords); assert.deepEqual(lead(song(wide)).chords.map(c => c[0]), [36, 41, 43]); assert.deepEqual(lead(song(wide)).chords.map(c => c.slice(1)), lead(song(x)).chords)
})
test('Keep Top keeps the tune', () => { const x = some(8, 4, 55, 20); assert.deepEqual(lead(song(x), { top: 1 }).chords.map(c => c.at(-1)), x.map(c => c.at(-1))) })
test('Smallest Gap, Widest Chord, Low and High are kept', () => {
  for (let i = 0; i < 12; i++) { const x = some(5, 4), g = 2 + i % 4, r = lead(song(x), { gap: g, widest: 23, low: 45, high: 80, bass: 3 }); for (const [k, c] of r.chords.entries()) { assert.ok(c[0] >= 45 && c.at(-1) <= 80); if (every(x[k], 45, 80, 23, g).length) assert.ok(c.at(-1) - c[0] <= 23 && c.every((v, j) => !j || v - c[j - 1] >= g), `${c}`) } }
  const tight = lead(song(some(6, 4)), { widest: 11, bass: 3 }); for (const c of tight.chords) assert.ok(c.at(-1) - c[0] <= 11)
})
test('Voices sets the number of notes, keeps bass and third, drops the fifth first', () => {
  const x = [[48, 52, 55, 58], [53, 57, 60, 64]]; for (const [i, n] of [[1, 3], [2, 4], [3, 5], [4, 6]]) for (const [k, c] of lead(song(x), { voices: i }).chords.entries()) { assert.equal(c.length, n); assert.equal(new Set(c).size, n); for (const v of c) assert.ok(x[k].some(w => w % 12 === v % 12)); if (n >= 4) assert.equal(new Set(c.map(v => v % 12)).size, 4) }
  assert.equal(pcs(lead(song(x), { voices: 1 }).chords[0]), '0,4,10'); const r = lead(song([major(60), major(65)]), { voices: 3 }); assert.equal(new Set(r.out.map(n => n.note_id).filter(Boolean)).size, 6, 'new voices have no borrowed id')
})
test('Avoid finds a way without parallel fifths and octaves wherever there is one', () => {
  const bad = (a, b) => { let k = 0; for (let i = 0; i < a.length; i++) for (let j = i + 1; j < a.length; j++) if (a[i] !== b[i] && b[i] - a[i] === b[j] - a[j] && [0, 7].includes((a[j] - a[i]) % 12)) k++; return k }, all = l => l.slice(1).reduce((s, v, i) => s + bad(l[i], v), 0)
  let allowed = 0; for (let i = 0; i < 40; i++) { const x = Array.from({ length: 4 }, () => (rnd() < 0.5 ? major : minor)(48 + pick(12))), free = lead(song(x), { loop: 0, low: 40, high: 72 }), kept = lead(song(x), { loop: 0, low: 40, high: 72, parallels: 1 }); allowed += all(free.chords); assert.equal(all(kept.chords), 0, JSON.stringify(x))
    let best = Infinity; const S = x.map(p => every(p, 40, 72)), walk = (k, last, s) => { if (s >= best) return; if (k === 4) { best = s; return } for (const v of S[k]) if (!bad(last, v)) walk(k + 1, v, s + cost(last, v)) }; walk(1, x[0], 0); assert.equal(sum(kept.chords, 0), best, 'least movement without parallels') }
  assert.ok(allowed > 5, `${allowed} parallels when allowed`)
})
test('Loop closes a drifting cycle', () => { const x = [...Array(12)].map((_, i) => major(48 + i * 5 % 12)); const open = lead(song(x), { loop: 0 }).chords, shut = lead(song(x)).chords; assert.ok(cost(shut.at(-1), shut[0]) <= cost(open.at(-1), open[0])); assert.ok(sum(shut, 1) <= sum(open, 1)); assert.ok(sum(open, 0) <= sum(shut, 0)) })
test('strummed chords stay strummed, and a held note never runs into the same pitch', () => {
  const x = [...chord(0, 3, 60, 64, 67), ...chord(1, 3, 65, 69, 72), ...chord(2, 1, 67, 71, 74)].map((n, i) => ({ ...n, start_time: n.start_time + (i % 3) * 0.02 })), r = lead(x).out.sort((a, b) => a.start_time - b.start_time); assert.equal(r.length, 9); assert.deepEqual(r.map(n => n.start_time), x.map(n => n.start_time)); for (const a of r) for (const b of r) if (a !== b && a.pitch === b.pitch && b.start_time > a.start_time) assert.ok(a.start_time + a.duration <= b.start_time + 1e-9)
})
test('no notes, one chord, big chords and every control at both ends give legal notes', () => {
  assert.deepEqual(lead([]).out, []); assert.deepEqual(lead(song([major(60)])).chords, [major(60)]); assert.equal(lead(song([[...Array(14)].map((_, i) => 40 + i * 2), major(60)])).out.length, 17)
  for (const k of Object.keys(new Patch('voicelead').params)) if (k !== 'page') for (const v of [-1e9, 1e9]) { const o = lead(song(some(6, 4, 30, 40)), { [k]: v }); assert.ok(o.out.length >= 18); for (const n of o.out) assert.ok(n.pitch >= 0 && n.pitch <= 127 && n.duration > 0); for (const c of o.chords) assert.equal(new Set(c).size, c.length) }
  const r = lead(song(some(4, 4)), { low: 84, high: 48 }); assert.equal(r.out.length, 16)
})
test('eight chords and 2,000 notes answer in time', () => {
  const time = (x, n) => { const p = new Patch('voicelead'); return Math.min(...[1, 2, 3].map(() => { const t = cpu(); p.apply(x, { clip: { time_selection_start: 0, time_selection_end: n } }); return cpu() - t })) }
  const a = time(song(some(8, 5)), 8), b = time(song(some(500, 4)), 500); assert.ok(a < 300, `${a} ms`); assert.ok(b < 3000, `${b} ms`)
})
test('the display draws threads for every chord and says what was gained', () => {
  const r = lead(song([major(60), major(65), major(67), major(60)])); assert.match(r.p.hero.paint(), new RegExp(`>${r.moved[2]} semitones, was ${r.moved[1]}<`)); assert.equal((r.p.hero.paint().match(/stroke-width="1.4"/g)).length, 9); assert.match(new Patch('voicelead').hero.paint(), /Select some chords/); assert.match(lead(chord(0, 1, 60)).p.hero.paint(), /Needs chords of 3 notes/); lead(song(some(40, 6))).p.hero.paint()
})
