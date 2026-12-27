import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
const cpu = () => { const c = process.cpuUsage(); return (c.user + c.system) / 1000 }        // ms of work, so that a busy computer does not matter

const N = (pitch, start_time, duration = 0.5, velocity = 90, more = {}) => ({ pitch, start_time, duration, velocity, ...more })
const ids = l => l.map((n, i) => ({ note_id: i + 1, mute: 0, probability: 1, ...n }))
const chord = (t, d, ...p) => p.map(x => N(x, t, d))
const OFF = { treat: 0, overlap: 0, scale: 0, longest: 64, shortest: 0, hands: 0 }
const visit = (set, notes, ctx = {}) => { const p = new Patch('doctor'); for (const [k, v] of Object.entries(set)) p.set(k, v); const out = p.apply(ids(notes), ctx), f = p.hero.g.V.found; return { p, out: [...out].sort((a, b) => a.start_time - b.start_time || a.pitch - b.pitch), f, count: f.slice(0, 5), said: p.hero.paint().replace(/<path[^>]*>/g, '').replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim() } }
const near = (a, b, tol = 1e-9, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b}`)
const scale = (root, ...i) => ({ scale: { scale_mode: 1, root_note: root, scale_intervals: i } }), MAJOR = [0, 2, 4, 5, 7, 9, 11], C = scale(0, ...MAJOR)
const rnd = (s => () => (s = (s * 16807) % 2147483647) / 2147483647)(4242)
const mess = n => Array.from({ length: n }, () => N(24 + Math.floor(rnd() * 80), Math.floor(rnd() * 64) / 8 + (rnd() < 0.3 ? rnd() * 0.05 : 0), rnd() < 0.2 ? rnd() * 0.03 : rnd() < 0.1 ? 9 + rnd() * 20 : rnd() * 1.5, 1 + Math.floor(rnd() * 127)))
const clash = l => { const by = {}; let bad = 0; for (const n of [...l].sort((a, b) => a.start_time - b.start_time)) { const q = by[n.pitch]; if (q && q.start_time + q.duration > n.start_time + 1e-6) bad++; by[n.pitch] = n } return bad }

test('healthy notes come back exactly as they were, and the display says so', () => {
  const x = [0, 2, 4, 5, 7, 9, 11, 12].map((v, i) => N(60 + v, i / 2, 0.45, 70 + i, { release_velocity: 33 })), r = visit({}, x, C)
  assert.deepEqual(r.out.map(n => ({ ...n })), ids(x)); assert.deepEqual(r.count, [0, 0, 0, 0, 0]); assert.match(r.said, /Nothing wrong found In C major/)
})
test('a drum pattern is left alone at the default settings', () => {
  const x = [...Array(16)].flatMap((_, i) => [N(42, i / 4, 0.1), ...(i % 4 ? [] : [N(36, i / 4, 0.1)]), ...(i % 8 === 4 ? [N(38, i / 4, 0.1), N(49, i / 4, 0.1)] : [])]), r = visit({}, x)
  assert.equal(r.f[5], 0); assert.deepEqual(r.out.map(n => n.pitch).sort(), x.map(n => n.pitch).sort())
})
test('overlaps: a note ends where its own pitch starts again; other pitches may ring on', () => {
  const r = visit({ ...OFF, overlap: 1 }, [N(60, 0, 3), N(64, 0.5, 3), N(60, 1, 1), N(60, 2, 1)]); near(r.out[0].duration, 1); near(r.out[1].duration, 3); assert.deepEqual(r.count, [1, 0, 0, 0, 0]); assert.match(r.said, /1 note repaired 1 overlap/)
})
test('a note written twice becomes one, with the longer length and the louder touch', () => {
  const r = visit({ ...OFF, overlap: 1 }, [N(60, 1, 0.5, 40), N(60, 1.01, 0.9, 100)]); assert.equal(r.out.length, 1); near(r.out[0].duration, 0.9); assert.equal(r.out[0].velocity, 100); assert.equal(r.out[0].note_id, 1)
  assert.equal(visit({ ...OFF, overlap: 1 }, [N(38, 1, 0.02), N(38, 1.04, 0.1)]).out.length, 2, 'a flam is not a double')
})
test('Line leaves one chord sounding at a time and keeps chords whole', () => {
  const r = visit({ ...OFF, overlap: 2 }, [...chord(0, 2, 48, 52, 55), N(50, 1, 2), N(52, 1.5, 0.5)]); assert.deepEqual(r.out.map(n => n.duration), [1, 1, 1, 0.5, 0.5]); assert.equal(r.count[0], 4)
})
test('a stuck note is cut to the typical length; long notes among long notes are healthy', () => {
  const line = Array.from({ length: 15 }, (_, i) => N(60 + i % 5, i, 0.5)), r = visit({ ...OFF, longest: 8 }, [...line, N(72, 3, 12.5)]); near(r.out.find(n => n.pitch === 72).duration, 0.5); assert.equal(r.count[1], 1); assert.match(r.said, /1 stuck note/)
  assert.equal(visit({ ...OFF, longest: 8 }, [...chord(0, 16, 48, 55, 64), ...chord(16, 16, 50, 57, 65)]).f[5], 0)
  assert.equal(visit({ ...OFF, longest: 13 }, [...line, N(72, 3, 12.5)]).f[5], 0)
})
test('tiny notes grow to Shortest, but never into the next note or past the end', () => {
  const r = visit({ ...OFF, shortest: 0.25 }, [N(60, 0, 0.01), N(62, 1, 0.01), N(62, 1.1, 0.5), N(64, 3.9, 0.01), N(65, 2, 0.3)]), d = r.out.map(n => n.duration); near(d[0], 0.25); near(d[1], 0.1); near(d[2], 0.5); near(d[3], 0.3); near(d[4], 0.1, 1e-9); assert.equal(r.count[2], 3)
})
test('off scale notes go to the nearest free note inside, ties towards the next note', () => {
  const go = (x, set = {}) => visit({ ...OFF, scale: 1, passing: 0, ...set }, x, C).out.map(n => n.pitch)
  assert.deepEqual(go([N(61, 0), N(72, 1)]), [62, 72]); assert.deepEqual(go([N(61, 0), N(48, 1)]), [60, 48]); assert.deepEqual(go(chord(0, 1, 60, 61, 64, 67)), [60, 62, 64, 67], 'C is taken')
  assert.deepEqual(visit({ ...OFF, scale: 1 }, [N(61, 0)]).out[0].pitch, 61, "nothing happens while Live's scale is off")
  const penta = visit({ ...OFF, scale: 1, passing: 0 }, Array.from({ length: 12 }, (_, i) => N(60 + i, i)), scale(2, 0, 2, 4, 7, 9)).out; for (const n of penta) assert.ok([0, 2, 4, 7, 9].includes((n.pitch - 2 + 12) % 12))
})
test('Keep Passing accepts C D-flat D, but not a leap to the same note or a long one', () => {
  const go = x => visit({ ...OFF, scale: 1, passing: 1 }, x, C).count[4]
  assert.equal(go([N(60, 0), N(61, 0.5), N(62, 1)]), 0); assert.equal(go([N(60, 0), N(61, 0.5), N(67, 1)]), 1); assert.equal(go([N(67, 0), N(61, 0.5), N(62, 1)]), 1); assert.equal(go([N(60, 0), N(61, 0.5, 1), N(62, 1.5)]), 1)
})
test('Guess names the key of progressions and tunes in all 24 keys and moves the one wrong note', () => {
  let right = 0, total = 0
  for (let root = 0; root < 12; root++) for (const minor of [0, 1]) {
    const t = minor ? 3 : 4, deg = minor ? [0, 5, 7, 0] : [0, 5, 7, 0], tri = (d, i) => chord(i, 1, 48 + root + d, 48 + root + d + (d === 7 ? 4 : t), 55 + root + d)
    const r = visit({ ...OFF, scale: 2 }, [...deg.flatMap(tri), N(72 + root + (minor ? 4 : 3), 1.25, 0.25)]), names = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B']
    total++; if (r.f[8] === root && r.f[9] === minor) right++; assert.equal(r.count[4], 1, `${names[root]} ${minor}`); assert.ok(r.said.includes(`Sounds like ${names[root]} ${minor ? 'minor' : 'major'}`) || r.f[8] !== root, r.said)
  }
  assert.equal(right, total)
})
test('chords come within reach by octaves, for one hand and two', () => {
  const span = (p, hands, reach) => { const o = (a, b) => Math.max(0, p[b] - p[a] - reach), n = p.length; let best = o(0, n - 1); if (hands > 1) for (let i = 1; i < n; i++) best = Math.min(best, o(0, i - 1) + o(i, n - 1)); return best }
  const all = (p, k = 0) => k === p.length ? [[]] : [-36, -24, -12, 0, 12, 24, 36].flatMap(s => all(p, k + 1).map(r => [p[k] + s, ...r]))
  let solved = 0, possible = 0, moved = 0, least = 0
  for (let i = 0; i < 60; i++) {
    const hands = 1 + i % 2, set = new Set(); while (set.size < 4) set.add(30 + Math.floor(rnd() * 60)); const p = [...set].sort((a, b) => a - b)
    const r = visit({ ...OFF, hands, reach: 14 }, chord(0, 1, ...p)), q = r.out.map(n => n.pitch), fits = all(p).filter(c => new Set(c).size === 4 && !span([...c].sort((a, b) => a - b), hands, 14))
    if (fits.length) possible++; if (!span(q, hands, 14)) { solved++; moved += r.p.hero.g.V.notes.slice(1).reduce((s, v, k, l) => k % 5 === 3 ? s + Math.abs(v - l[k - 1]) : s, 0); least += Math.min(...fits.map(c => c.reduce((s, v, k) => s + Math.abs(v - p[k]), 0))) }
    assert.deepEqual(q.map(v => v % 12).sort(), p.map(v => v % 12).sort())
  }
  assert.equal(solved, possible, `${solved} of ${possible}`); assert.ok(moved <= least * 1.1, `moved ${moved} semitones, least possible ${least}`)
})
test('a chord that cannot be reached is reported and left as it is', () => { const r = visit({ ...OFF, hands: 1, reach: 12 }, chord(0, 1, 36, 48, 60)); assert.deepEqual(r.out.map(n => n.pitch), [36, 48, 60]); assert.equal(r.count[3], 1); assert.match(r.said, /0 of 3 repaired/) })
test('Report changes nothing, Mute silences exactly the notes that Report counts', () => {
  const x = ids(mess(80)); for (const treat of [1, 2]) { const r = visit({ treat, scale: 2 }, x), by = Object.fromEntries(r.out.map(n => [n.note_id, n])); assert.equal(r.out.length, 80); let muted = 0; for (const n of x) { const { mute, ...a } = by[n.note_id], { mute: _, ...b } = n; assert.deepEqual(a, b); muted += mute } assert.equal(muted, treat === 1 ? r.f[5] : 0); assert.ok(r.f[5] > 5) }
})
test('muted notes are not examined or changed', () => { const r = visit({}, [N(60, 0, 3, 90, { mute: 1 }), N(60, 1, 1)]); near(r.out[0].duration, 3); assert.equal(r.f[5], 0) })
test('a second visit finds nothing left to repair, over 90 random messes', () => {
  for (let i = 0; i < 90; i++) {
    const set = { scale: i % 3, overlap: 1 + i % 2, hands: i % 3, passing: i % 2 }, a = visit(set, mess(40), { ...C, clip: { time_selection_start: 0, time_selection_end: 40 } }), b = visit({ ...set, ...(i % 3 === 2 ? { scale: 0 } : {}) }, a.out, { ...C, clip: { time_selection_start: 0, time_selection_end: 40 } })
    assert.equal(clash(a.out), 0); assert.ok(b.f[5] <= a.f[6] + 0, `visit ${i}: ${b.count} after ${a.count}, ${a.f[6]} left`)
  }
})
test('no notes, one note, 2,000 notes and every control at both ends give legal notes', () => {
  assert.deepEqual(visit({}, []).out, []); assert.equal(visit({ scale: 2 }, [N(60, 0)]).out.length, 1)
  for (const id of Object.keys(new Patch('doctor').params)) if (id !== 'page') for (const v of [-1e9, 1e9]) for (const n of visit({ [id]: v }, mess(60), C).out) assert.ok(n.pitch >= 0 && n.pitch <= 127 && n.duration > 0 && n.velocity >= 1 && n.velocity <= 127 && n.at === undefined && n.gone === undefined)
  const p = new Patch('doctor'), x = ids(Array.from({ length: 2000 }, (_, i) => N(30 + i * 7 % 60, i / 16, 0.3))); const ms = Math.min(...[1, 2, 3].map(() => { const t = cpu(); p.apply(x); return cpu() - t })); assert.ok(ms < 150, `${ms} ms`)
})
test('the display draws in every state and names all five problems in at most four lines that fit', () => {
  assert.match(visit({}, []).said, /Select some notes/); const r = visit({ scale: 1, longest: 1 }, [...mess(200)], C); const text = [...r.p.hero.paint().matchAll(/<text[^>]*font-size="(\d+)"[^>]*>([^<]*)</g)]; assert.ok(text.length <= 4, r.said); for (const [, size, s] of text) { r.p.hero.canvas.fs = +size; assert.ok(r.p.hero.canvas.text_measure(s)[0] <= 134, s) } for (const w of ['overlap', 'stuck', 'tiny', 'wide', 'off scale']) assert.ok(r.said.includes(w), r.said)
})
