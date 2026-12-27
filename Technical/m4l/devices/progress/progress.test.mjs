import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const mod = (a, n) => ((a % n) + n) % n
const scale = (root_note, scale_intervals) => ({ scale: { scale_mode: 1, root_note, scale_intervals } })
const over = (beats, more = {}, start = 0) => ({ clip: { time_selection_start: start, time_selection_end: start + beats }, ...more })
const make = o => { const p = new Patch('progress'); for (const [k, v] of Object.entries(o)) p.set(k, v); return p }
const SEEDS = Array.from({ length: 127 }, (_, i) => i + 1), MAJOR = [0, 2, 4, 5, 7, 9, 11], MINOR = [0, 2, 3, 5, 7, 8, 10]
/** The device's own account of the phrase: [{ f, roman, name }]. */
const path = p => { const v = [...p.hero.g.V.path], out = []; for (let i = 0; i < v.length; i += 3) out.push({ f: 'TPD'[v[i]], roman: v[i + 1], name: v[i + 2] }); return out }
const roman = p => path(p).map(c => c.roman)
/** The notes as chords: one sorted list of pitches per start time. */
const chords = notes => { const m = new Map(); for (const n of notes) m.set(n.start_time, [...(m.get(n.start_time) ?? []), n.pitch].sort((a, b) => a - b)); return [...m].sort((a, b) => a[0] - b[0]).map(x => x[1]) }
const each = (o, f, beats = 16, more = {}, seeds = 127) => { const p = make(o); for (const s of SEEDS.slice(0, seeds)) { p.set('seed', s); f(p.apply([], over(beats, more)), p, s) } }

/** Reads a numeral back into semitones above the key note, without the device's code. */
const NUM = ['i', 'ii', 'iii', 'iv', 'v', 'vi', 'vii']
function read(text, minor) {
  const [head, target] = text.split('/'), m = /^([b#]?)([iv]+|[IV]+)(.*)$/.exec(head), at = NUM.indexOf(m[2].toLowerCase()), upper = m[2] === m[2].toUpperCase()
  const tail = m[3], q = upper ? [0, 4, 7] : /^[°ø]/.test(tail) ? [0, 3, 6] : [0, 3, 7]
  let r = (minor ? MINOR : MAJOR)[at] + (m[1] === 'b' ? -1 : m[1] === '#' ? 1 : 0)
  if (minor && at === 6 && tail[0] === '°') r = 11
  if (target) r = read(target, minor).root + 7
  const sev = !/[79]/.test(tail) ? [] : tail[0] === '°' ? [9] : tail[0] === 'M' ? [11] : [10], nine = /9/.test(tail) ? [14] : []
  return { root: mod(r, 12), pcs: [...new Set([...q, ...sev, ...nine].map(x => mod(x + r, 12)))].sort((a, b) => a - b) }
}

test('the numerals and names on the display are the chords in the clip, in every key, mode and chord size', () => {
  for (const minor of [0, 1]) for (const size of [0, 1, 2]) for (const key of [1, 4, 10]) each({ mode: 1 + minor, size, key, borrow: 40, tension: 80, chords: 7, cadence: 2 }, (notes, p, s) => {
    const list = chords(notes); assert.equal(list.length, 7)
    path(p).forEach((c, i) => {
      const want = read(c.roman, !!minor), pcs = [...new Set(list[i].map(x => mod(x - key + 1, 12)))].sort((a, b) => a - b)
      assert.deepEqual(pcs, want.pcs, `seed ${s} ${c.roman}: ${pcs}`); assert.equal(mod(list[i][0] - key + 1, 12), want.root, `${c.roman} has its root in the bass`)
      const letter = mod({ C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 }[c.name[0]] + (c.name[1] === 'b' ? -1 : c.name[1] === '#' ? 1 : 0), 12); assert.equal(letter, mod(want.root + key - 1, 12), `${c.roman} is called ${c.name}`)
    })
  }, 28, {}, 30)
})
test('every phrase opens at home and closes with the chosen cadence', () => {
  const end = [/V$/, /IV$/, /(V|vii°) I$/, /IV I$/, /(V|vii°) vi$/]
  for (let cadence = 0; cadence < 5; cadence++) for (const n of [2, 3, 4, 5, 6, 8]) each({ cadence, chords: n, tension: 45 }, (_, p, s) => {
    const r = roman(p); assert.equal(r.length, n); assert.match(r.join(' '), end[cadence], `seed ${s}: ${r}`); if (n > 3) assert.equal(r[0], 'I')
    if (n >= 6) assert.equal(r[Math.floor(n / 2) - 1], 'V', `the first half stays open: ${r}`)
  }, 16, {}, 40)
})
test('functions follow one another as harmony books say: a dominant never falls back to a predominant', () => {
  let moves = 0
  each({ chords: 8, cadence: 2, tension: 50, borrow: 20 }, (_, p, s) => { const f = path(p).map(c => c.f).join(''); moves += 7; assert.ok(!f.includes('DP'), `seed ${s}: ${f}`); assert.match(f, /D.?T$/) })
  assert.equal(moves, 889)
})
test('vii° goes home', () => {
  let seen = 0; for (const mode of [1, 2]) for (const cadence of [0, 1]) each({ chords: 5, tension: 50, cadence, mode }, (_, p) => { const r = roman(p); r.forEach((c, i) => { if (c === 'vii°') { seen++; assert.match(r[i + 1], /^i$/i, r.join(' ')) } }) }); assert.ok(seen > 5, `only ${seen}`)
})
test('names are spelled by their degree', () => {
  const names = o => { const s = {}; each(o, (_, p) => path(p).forEach(c => { s[c.roman] = c.name })); return s }
  let n = names({ key: 10, mode: 2, tension: 50, chords: 5, cadence: 1 }); assert.equal(n['vii°'], 'G#°'); assert.equal(n.VI, 'F'); assert.equal(n.V, 'E')
  n = names({ key: 5, mode: 1, tension: 100, chords: 5, cadence: 4 }); assert.equal(n['V/vi'], 'G#'); assert.equal(n['V/V'], 'F#'); assert.equal(n.vi, 'C#m'); n = names({ key: 2, mode: 1, tension: 100, borrow: 30, chords: 5 }); assert.equal(n['V/V'], 'Eb'); assert.equal(n.iv, 'Gbm')
})
test('Tension: 0 is I, IV and V only, 50 stays in the key, 100 leans on applied dominants', () => {
  const seen = t => { const s = {}; let all = 0; each({ tension: t, chords: 8, cadence: 2 }, (_, p) => roman(p).forEach(c => { s[c] = (s[c] ?? 0) + 1; all++ })); return { s, applied: Object.entries(s).filter(([k]) => k.includes('/')).reduce((a, [, v]) => a + v, 0) / all } }
  assert.deepEqual(Object.keys(seen(0).s).sort(), ['I', 'IV', 'V']); const half = seen(50); assert.equal(half.applied, 0); assert.deepEqual(Object.keys(half.s).sort(), ['I', 'IV', 'V', 'ii', 'iii', 'vi', 'vii°'])
  const full = seen(100).applied, some = seen(75).applied; assert.ok(some > 0.05 && full > 1.4 * some, `${some} at 75, ${full} at 100`)
  each({ tension: 100, chords: 8, cadence: 2 }, (_, p) => { const r = roman(p); r.forEach((c, i) => { if (c.includes('/')) assert.equal(c.split('/')[1], r[i + 1], `an applied dominant leads to its target: ${r}`) }) })
})
test('Borrowing: 0 keeps every note in the scale, more brings in more chords of the other mode', () => {
  const outside = (o, set) => { let n = 0, all = 0; each({ tension: 50, chords: 8, ...o }, notes => notes.forEach(x => { all++; if (!set.includes(mod(x.pitch, 12))) n++ })); return n / all }
  assert.equal(outside({ borrow: 0, mode: 1, size: 2 }, MAJOR), 0); assert.equal(outside({ borrow: 0, mode: 2, size: 2, leading: 0 }, MINOR), 0); assert.equal(outside({ borrow: 0, mode: 2, size: 2 }, [...MINOR, 11]), 0)
  const at = [0, 25, 50, 100].map(borrow => outside({ borrow, mode: 1 }, MAJOR)); at.forEach((v, i) => { if (i) assert.ok(v > at[i - 1] + 0.01, `${at}`) }); assert.ok(at[3] > 0.15)
})
test('Leading Note decides between V and v in a minor key', () => {
  each({ mode: 2, leading: 1 }, (_, p) => assert.equal(roman(p).at(-1), 'V')); each({ mode: 2, leading: 0 }, (_, p) => assert.equal(roman(p).at(-1), 'v'))
})
test('Live\'s scale sets the key: D Dorian, G Mixolydian, E Phrygian and A minor pentatonic stay inside their notes', () => {
  const inside = (root, iv, allow = iv) => each({ leading: 0, tension: 50, size: 1, chords: 8, cadence: 1 }, (notes, p, s) => { for (const n of notes) assert.ok(allow.includes(mod(n.pitch - root, 12)), `seed ${s}: ${roman(p)}`); assert.equal(mod(Math.min(...notes.filter(n => n.start_time === 0).map(n => n.pitch)), 12), root) }, 32, scale(root, iv), 40)
  inside(2, [0, 2, 3, 5, 7, 9, 10]); inside(7, [0, 2, 4, 5, 7, 9, 10]); inside(4, [0, 1, 3, 5, 7, 8, 10]); inside(9, [0, 3, 5, 7, 10], MINOR)
})
test('any scale at all gives a phrase', () => { for (const iv of [[0], [], [0, 6], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], [0, 1, 3, 5, 6, 8, 10], [0, 2, 3, 5, 7, 8, 11], [0, 2, 4, 6, 7, 9, 11], [0, 2, 4, 6, 8, 10]]) for (const cadence of [0, 1, 2, 3, 4]) each({ chords: 8, size: 2, cadence, leading: 0, borrow: 30 }, n => assert.ok(n.length >= 24), 32, scale(5, iv), 12) })

/** Upper voices, moved between neighbouring chords, in semitones per voice. */
const travel = o => { let sum = 0, n = 0; each({ chords: 8, bass: 0, ...o }, notes => { const l = chords(notes); l.slice(1).forEach((v, i) => v.forEach((x, k) => { sum += Math.abs(x - l[i][k]); n++ })) }, 32, {}, 40); return sum / n }
test('voice leading: Close moves each voice less than half as far as Parallel', () => {
  for (const size of [0, 1, 2]) { const [close, open, parallel] = [0, 1, 2].map(voicing => travel({ voicing, size })); assert.ok(close < 2 && open < 2.4, `size ${size}: ${close}, ${open}`); assert.ok(close < 0.55 * parallel, `size ${size}: ${close} against ${parallel}`) }
})
test('Parallel keeps one shape; Open is wider than Close; the voices stay near the centre', () => {
  each({ voicing: 2, tension: 0, bass: 0 }, notes => { for (const c of chords(notes)) assert.deepEqual(c.map(x => x - c[0]), [0, 4, 7]) })
  const span = voicing => { let s = 0, n = 0; each({ voicing, bass: 0, size: 1 }, notes => chords(notes).forEach(c => { s += c.at(-1) - c[0]; n++ })); return s / n }; assert.ok(span(0) <= 12 && span(1) > span(0) + 3, `${span(0)} ${span(1)}`)
  for (const centre of [48, 62, 84]) for (const voicing of [0, 1, 2]) each({ centre, voicing, chords: 8, bass: 0 }, notes => chords(notes).forEach(c => { const m = c.reduce((a, b) => a + b) / c.length; assert.ok(Math.abs(m - centre) <= 9, `centre ${centre}, voicing ${voicing}: ${m}`) }), 16, {}, 30)
})
test('the bass is the root, low, and off when switched off', () => {
  each({}, notes => { for (const c of chords(notes)) assert.ok(c[0] >= 28 && c[0] <= 47 && c[1] - c[0] >= 5, `${c}`) }); each({ bass: 0 }, notes => assert.ok(notes.every(n => n.pitch > 50)))
})
test('Fit spreads one phrase over the selection on whole beats; fixed lengths repeat it and always reach the cadence', () => {
  const at = (o, beats, start) => [...new Set(make(o).apply([], over(beats, {}, start)).map(n => n.start_time))]
  assert.deepEqual(at({}, 16), [0, 4, 8, 12]); assert.deepEqual(at({}, 4, 6), [6, 7, 8, 9]); assert.deepEqual(at({ chords: 3 }, 16), [0, 5, 11]); assert.deepEqual(at({ chords: 8 }, 4), [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5])
  assert.equal(at({ pace: 1 }, 16).length, 8); assert.equal(at({ pace: 3 }, 32).length, 4)
  const roots = make({ pace: 2 }).apply([], over(40)).filter(n => n.pitch < 48).map(n => mod(n.pitch, 12)); assert.deepEqual(roots.slice(0, 4), roots.slice(4, 8)); assert.equal(roots.length, 10); assert.equal(roots[9], 7)
})
test('rhythms fall where the hint says', () => {
  const upper = (o, beats = 16) => { const n = make(o).apply([], over(beats)).filter(n => n.pitch > 50); return [...new Set(n.map(x => x.start_time))].filter(t => t < 4) }
  assert.deepEqual(upper({ rhythm: 0 }), [0]); assert.deepEqual(upper({ rhythm: 1 }), [0, 1, 2, 3]); assert.deepEqual(upper({ rhythm: 2 }), [0.5, 1.5, 2.5, 3.5]); assert.deepEqual(upper({ rhythm: 3 }), [0, 1.5]); assert.deepEqual(upper({ rhythm: 4 }), [0, 3.5]); assert.deepEqual(upper({ rhythm: 5 }), [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5])
  const n = make({ rhythm: 5, bass: 0 }).apply([], over(16)); assert.equal(new Set(n.map(x => x.start_time)).size, n.length)
})
test('Gate sets the length and Velocity the top voice', () => {
  const n = make({ gate: 50, level: 80 }).apply([], over(16)), first = n.filter(x => x.start_time === 0).sort((a, b) => a.pitch - b.pitch); assert.ok(first.every(x => x.duration === 2)); assert.deepEqual(first.map(x => x.velocity), [78, 70, 70, 80])
})
test('the same seed repeats, 0 follows Live, and neighbouring seeds usually differ', () => {
  const go = (seed, live = 0) => JSON.stringify(make({ seed }).apply([], over(16, { seed: live }))); assert.equal(go(5), go(5)); assert.equal(go(5, 1), go(5, 2)); assert.notEqual(go(0, 1), go(0, 2))
  let last, same = 0; const kinds = new Set(); each({}, (_, p) => { const r = roman(p).join(' '); kinds.add(r); if (r === last) same++; last = r }); assert.ok(same / 126 < 0.1, `${same} of 126 turns change nothing`); assert.ok(kinds.size >= 8, `${kinds.size} phrases`)
})
test('every parameter at both ends, with every rhythm, gives notes Live accepts, inside the selection and without overlaps', () => {
  const check = (notes, why, end = 16) => { assert.ok(notes.length > 0, why); const by = {}; for (const n of notes) { assert.ok(n.pitch >= 0 && n.pitch <= 127 && n.velocity >= 1 && n.velocity <= 127 && n.duration > 0 && n.start_time >= 0 && n.start_time + n.duration <= end + 1e-9, `${why} ${JSON.stringify(n)}`); (by[n.pitch] ??= []).push(n) }
    for (const l of Object.values(by)) l.sort((a, b) => a.start_time - b.start_time).forEach((n, i) => { if (i) assert.ok(l[i - 1].start_time + l[i - 1].duration <= n.start_time + 1e-9, `${why}: pitch ${n.pitch} overlaps`) }) }
  const ids = Object.keys(new Patch('progress').params).filter(k => k !== 'page')
  for (const id of ids) for (const v of [-1e9, 1e9]) for (let rhythm = 0; rhythm < 6; rhythm++) check(make({ rhythm, [id]: v }).apply([], over(16)), `${id} ${v} rhythm ${rhythm}`)
  for (let rhythm = 0; rhythm < 6; rhythm++) for (const beats of [0.25, 1, 3, 7]) for (const voicing of [0, 1, 2]) check(make({ rhythm, voicing, chords: 8, size: 2, centre: 48 }).apply([], over(beats)), `${beats} beats`, beats)
})
test('voices never stack on the bass when the two meet', () => {
  let met = 0; for (const voicing of [0, 1, 2]) each({ voicing, rhythm: 1, centre: 48, size: 2, chords: 8, tension: 60 }, notes => { const by = {}; for (const n of notes) (by[n.pitch] ??= []).push(n); for (const l of Object.values(by)) l.sort((a, b) => a.start_time - b.start_time).forEach((n, i) => { if (!i) return; const gap = n.start_time - l[i - 1].start_time - l[i - 1].duration; assert.ok(gap >= -1e-9, `pitch ${n.pitch} overlaps`); if (gap < 1e-9) met++ }) }); assert.ok(met > 0, 'the case came up')
})
test('notes already in the clip are left alone, a missing context works, and a very long selection is quick', () => {
  const x = Array.from({ length: 2000 }, (_, i) => ({ note_id: i + 1, pitch: 60, start_time: i, duration: 1, velocity: 100 })), p = make({ pace: 1 }), t = process.cpuUsage(), n = p.apply(x, over(2000)), ms = process.cpuUsage(t).user / 1000; assert.ok(ms < 600, `${ms} ms`); assert.equal(chords(n).length, 1000); assert.ok(n.every(y => y.note_id === undefined))
  assert.ok(p.apply([], { clip: undefined, grid: undefined, scale: undefined, seed: undefined }).length >= 4)
})
test('before the first notes the display shows the default phrase, and it paints every state', () => {
  const p = new Patch('progress'), blank = p.hero.paint(); p.apply([], over(16)); assert.equal(p.hero.paint(), blank)
  for (const chords of [2, 5, 8]) for (const size of [0, 2]) for (const page of [0, 1]) { p.set('chords', chords).set('size', size).set('page', page).set('tension', 100).set('borrow', 50); p.clock.advance(50); assert.ok((p.hero.paint().match(/<text/g) ?? []).length === chords + 3) }
})
