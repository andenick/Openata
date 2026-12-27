import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const mod = (a, n) => ((a % n) + n) % n, mean = l => l.reduce((a, b) => a + b, 0) / l.length, MAJOR = [0, 2, 4, 5, 7, 9, 11]
const over = (beats, more = {}, start = 0) => ({ clip: { time_selection_start: start, time_selection_end: start + beats }, ...more })
const scale = (root_note, scale_intervals) => ({ scale: { scale_mode: 1, root_note, scale_intervals } })
const make = o => { const p = new Patch('walker'); for (const [k, v] of Object.entries({ skips: 0, ...o })) p.set(k, v); return p }
const each = (o, f, count = 40, beats = 16, more = {}, notes = []) => { const p = make(o); for (let s = 1; s <= count; s++) { p.set('seed', s); f(p.apply(notes, over(beats, more)), p, s) } }
const names = p => [...p.hero.g.V.chords].slice(1).filter((_, i) => i % 2 === 0), at = p => [...p.hero.g.V.chords].slice(1).filter((_, i) => i % 2)
const block = (pitches, start, len) => pitches.map(pitch => ({ pitch, start_time: start, duration: len, velocity: 90 }))
const PC = { C: 0, 'C#': 1, Db: 1, D: 2, 'D#': 3, Eb: 3, E: 4, F: 5, 'F#': 6, Gb: 6, G: 7, 'G#': 8, Ab: 8, A: 9, 'A#': 10, Bb: 10, B: 11 }, pcOf = name => PC[/^[A-G][b#]?/.exec(name)[0]]

test('every change gets its root on the beat, for all changes and seeds', () => {
  const want = [[0, 9, 2, 7], [2, 7, 0, 0], [0, 7, 9, 5], [0, 10, 8, 7], [0, 5, 11, 4, 9, 2, 7, 0], [0, 0, 0, 0, 5, 5, 0, 0, 7, 5, 0, 7], [0]]
  want.forEach((roots, changes) => each({ changes, pace: 2 }, n => { assert.equal(n.length, 48); for (let bar = 0; bar < 12; bar++) assert.equal(mod(n[4 * bar].pitch, 12), roots[bar % roots.length], `changes ${changes} bar ${bar}`) }, 8, 48))
})
test('the note before a change leads: a step away, seldom a fifth, and the last note leads back to the first', () => {
  const by = []; each({}, n => { for (let k = 3; k < 16; k += 4) by.push(Math.abs(n[(k + 1) % 16].pitch - n[k].pitch)) }, 127)
  const near = by.filter(d => d === 1 || d === 2).length / by.length; assert.ok(near > 0.9, `${near} by step`); assert.ok(by.every(d => [1, 2, 5, 7].includes(d)), `${[...new Set(by)]}`)
})
test('Chromatic: 0 stays in the scale, more leads in from outside it', () => {
  const outside = chromatic => { let n = 0, all = 0; each({ chromatic }, l => { for (let k = 3; k < 16; k += 4) { all++; if (!MAJOR.includes(mod(l[k].pitch, 12))) n++ } }, 60); return n / all }
  each({ chromatic: 0 }, n => assert.ok(n.every(x => MAJOR.includes(mod(x.pitch, 12)))), 127); const v = [0, 50, 100].map(outside); assert.equal(v[0], 0); assert.ok(v[1] > 0.2 && v[1] < 0.8 && v[2] > 0.95, `${v}`)
})
test('Leaps: 0 walks by step, 100 jumps', () => {
  const size = leaps => { const d = []; each({ leaps }, n => { for (let k = 0; k < 16; k++) if (k % 4 < 2) d.push(Math.abs(n[k + 1].pitch - n[k].pitch)) }); return [d.filter(x => x > 2).length / d.length, d.filter(x => x === 0).length] }
  const v = [0, 30, 100].map(leaps => size(leaps)); assert.ok(v[0][0] < 0.12 && v[1][0] > v[0][0] && v[2][0] > 0.6, `${v}`); assert.equal(v[0][1] + v[1][1] + v[2][1], 0, 'no note is repeated on the way')
})
test('strong beats hold chord notes much more often than weak ones', () => {
  const set = { 0: [0, 4, 7, 11], 1: [9, 0, 4, 7], 2: [2, 5, 9, 0], 3: [7, 11, 2, 5] }, share = beat => { const l = []; each({ leaps: 0 }, n => { for (let bar = 0; bar < 4; bar++) l.push(+set[bar].includes(mod(n[4 * bar + beat].pitch, 12))) }, 127); return mean(l) }
  const [two, three] = [share(1), share(2)]; assert.ok(three > 0.75 && three > 2 * two, `beat 2: ${two}, beat 3: ${three}`)
})
test('the line stays between Lowest and Highest Note, and always has an octave', () => {
  for (const [low, high] of [[28, 52], [40, 45], [33, 57], [72, 96], [12, 24], [60, 30]]) each({ low, high, leaps: 100 }, n => n.forEach(x => assert.ok(x.pitch >= low && x.pitch <= Math.max(high, low + 12), `${x.pitch} outside ${low} to ${high}`)), 15)
})

test('selected chords are read: blocks, inversions with bass, sevenths, strums and broken chords', () => {
  const read = (notes, beats = 16, o = {}, more = {}) => { const p = make(o); const n = p.apply(notes, over(beats, more)); assert.equal(p.hero.g.V.chords[0], 1); return { names: names(p), at: at(p), n } }
  let r = read([...block([62, 65, 69], 0, 4), ...block([55, 59, 62], 4, 4), ...block([60, 64, 67], 8, 8)]); assert.deepEqual(r.names, ['Dm', 'G', 'C']); assert.deepEqual(r.at, [0, 4, 8]); assert.deepEqual([0, 4, 8].map(k => mod(r.n[k].pitch, 12)), [2, 7, 0])
  r = read([...block([33, 60, 64, 67], 0, 4), ...block([29, 60, 64, 69], 4, 2), ...block([31, 59, 65, 74], 6, 2), ...block([48, 64, 67, 71], 8, 8)]); assert.deepEqual(r.names, ['Am', 'F', 'G', 'C']); assert.deepEqual(r.at, [0, 4, 6, 8])
  r = read([...block([64, 67, 72], 0, 4), ...block([65, 69, 74], 4, 4), ...block([59, 62, 67], 8, 4), ...block([60, 64, 69], 12, 4)]); assert.deepEqual(r.names, ['C', 'Dm', 'G', 'Am'], 'inversions')
  r = read([60, 64, 67, 72, 67, 64, 60, 64, 57, 60, 64, 69, 64, 60, 57, 60].flatMap((x, i) => block([x], i / 2, 0.45)), 8); assert.deepEqual(r.names, ['C', 'Am'], 'broken chords'); assert.deepEqual(r.at, [0, 4])
  r = read([...[60, 64, 67].flatMap((x, i) => block([x], 0.05 * i, 4 - 0.05 * i)), ...[53, 57, 60].flatMap((x, i) => block([x], 4 + 0.05 * i, 3.9))], 8); assert.deepEqual(r.names, ['C', 'F'], 'strummed')
  r = read([...block([48, 60, 64, 67], 0, 3.5), ...block([41, 60, 65, 69], 3.5, 4), ...block([43, 59, 62, 67], 7.5, 4.5)], 12); assert.deepEqual(r.names, ['C', 'F', 'G'], 'chords that arrive an eighth early'); assert.deepEqual(r.at, [0, 4, 8])
  r = read([[60, 64, 67], [60, 64, 69], [62, 65, 69], [62, 67, 71]].flatMap((c, i) => block(c, i ? 4 * i - 0.5 : 0, i ? 3.8 : 3.325))); assert.deepEqual(r.names, ['C', 'Am', 'Dm', 'G']); assert.deepEqual(r.at, [0, 4, 8, 12], 'early triads without a bass still change on the bar')
  r = read([...block([64, 67, 69, 72], 0, 4), ...block([60, 62, 65, 69], 4, 4), ...block([59, 62, 65, 67], 8, 4), ...block([59, 60, 64, 67], 12, 4)]); assert.deepEqual(r.names, ['Am', 'Dm', 'G', 'C'], 'inverted sevenths without a bass')
  r = read([...block([36], 0, 4), ...block([41], 4, 4), ...block([43], 8, 8)]); assert.deepEqual(r.names.map(pcOf), [0, 5, 7], 'single held roots')
  r = read([...block([45, 52], 0, 8), ...block([41, 48], 8, 8)], 16, {}, scale(9, [0, 2, 3, 5, 7, 8, 10])); assert.deepEqual(r.names, ['Am', 'F'], 'fifths take their third from the scale')
})
const progressions = (early, bass, rounds = 40) => {
  let seed = 7; const rnd = n => { seed = (seed * 48271) % 2147483647; return seed % n }; let right = 0, all = 0
  const shape = [[0, 4, 7], [0, 3, 7], [0, 3, 7], [0, 4, 7], [0, 4, 7, 10], [0, 3, 7, 10], [0, 3, 6, 10]], p = make({})
  for (let round = 0; round < rounds; round++) {
    const key = rnd(12), notes = [], truth = []
    for (let bar = 0; bar < 4; bar++) { const d = rnd(6), root = key + rnd(12) * (bar % 2) + MAJOR[d], inv = rnd(3), v = shape[d].slice(0, bass ? 4 : 3).map((x, i) => 48 + root % 12 + x + (i < inv ? 12 : 0)), start = Math.max(0, bar * 4 - early); notes.push(...block(bass ? [...v, 24 + root % 12] : v, start, bar * 4 + 4 - early - start)); for (let b = 0; b < 4; b++) truth.push(root % 12) }
    p.apply(notes, over(16, scale(key, MAJOR))); const t = [...p.hero.g.V.chords].slice(1); let now
    for (let b = 0; b < 16; b++) { const k = t.indexOf(b); if (k > 0) now = pcOf(t[k - 1]); all++; if (now === truth[b]) right++ }
  }
  return right / all
}
test('random progressions, half of their chords from outside the key, are read right, also without a bass and when they arrive an eighth early', () => {
  const v = [progressions(0, true), progressions(0.5, true), progressions(0, false), progressions(0.5, false)]; assert.ok(v[0] >= 0.98 && v[1] >= 0.98 && v[2] >= 0.95 && v[3] >= 0.95, `${v}`)
})
test('reading its own line back finds the same roots nearly every time', () => {
  let same = 0, all = 0; each({}, (n, p, s) => { const q = make({ seed: s }); const m = q.apply(n.map(x => ({ ...x })), over(16)); for (let k = 0; k < 16; k += 4) { all++; const near = m.find(x => Math.abs(x.start_time - n[k].start_time) < 0.01); if (near && mod(near.pitch - n[k].pitch, 12) === 0) same++ } }, 60); assert.ok(same / all > 0.75, `${same} of ${all}`)
})
test('no notes, muted notes and Changes all use the device\'s own changes', () => {
  const chord = block([61, 65, 68], 0, 16), own = p => p.hero.g.V.chords[0] === 0 && names(p).join(' ') === 'C Am Dm G', p = make({})
  p.apply([], over(16)); assert.ok(own(p)); p.apply(chord.map(n => ({ ...n, mute: 1 })), over(16)); assert.ok(own(p)); p.apply(chord.map(n => ({ ...n, start_time: 40 })), over(16)); assert.ok(own(p)); p.apply(chord, over(16)); assert.ok(!own(p)); p.set('source', 1); p.apply(chord, over(16)); assert.ok(own(p))
})
test('the changes follow key and scale, with a major V in minor', () => {
  const list = (o, more) => { const p = make({ pace: 1, ...o }); p.apply([], over(16, more)); return names(p).slice(0, 4).join(' ') }, minor = scale(9, [0, 2, 3, 5, 7, 8, 10])
  assert.equal(list({}, minor), 'Am F B° E'); assert.equal(list({ changes: 3 }), 'Cm Bb Ab G'); assert.equal(list({ key: 3 }), 'D Bm Em A'); assert.equal(list({ changes: 5, key: 11, pace: 3 }), 'Bb Bb'); assert.equal(list({}, scale(0, [0, 3, 5, 7, 10])), 'Cm Ab D° G')
})
test('Chord Length: Fit takes a bar, or half a bar when time is short', () => {
  const t = (o, beats) => { const p = make(o); p.apply([], over(beats)); return at(p) }; assert.deepEqual(t({}, 16), [0, 4, 8, 12]); assert.deepEqual(t({}, 8), [0, 2, 4, 6]); assert.deepEqual(t({}, 4), [0, 2]); assert.deepEqual(t({ pace: 3 }, 16), [0, 8]); assert.deepEqual(t({ pace: 1 }, 6), [0, 2, 4])
})
test('Swing moves only notes between the beats', () => {
  const t = swing => make({ step: 2, swing }).apply([], over(4)).map(n => +n.start_time.toFixed(4)); assert.deepEqual(t(50), [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5]); assert.deepEqual(t(75), [0, 0.75, 1, 1.75, 2, 2.75, 3, 3.75]); assert.deepEqual(make({ swing: 75 }).apply([], over(4)).map(n => n.start_time), [0, 1, 2, 3])
})
test('Skips adds soft notes between the steps, about as often as it says', () => {
  for (const [skips, lo, hi] of [[0, 0, 0], [25, 0.18, 0.32], [100, 1, 1]]) { let extra = 0, all = 0; each({ skips, swing: 66, accent: 0 }, n => { const off = n.filter(x => x.start_time % 1); extra += off.length; all += 16; for (const x of off) { assert.equal(+(x.start_time % 1).toFixed(6), 0.66); assert.equal(x.velocity, 57) } }); assert.ok(extra / all >= lo && extra / all <= hi, `${skips}: ${extra / all}`) }
})
test('Gate, Velocity and Backbeat', () => {
  const n = make({ gate: 50, accent: 100, level: 80 }).apply([], over(16)); assert.ok(n.every(x => Math.abs(x.duration - 0.5) < 1e-9)); assert.deepEqual(n.slice(0, 4).map(x => x.velocity), [68, 92, 68, 92]); assert.ok(make({ accent: 0, level: 80 }).apply([], over(16)).every(x => x.velocity === 80))
})
test('the same seed repeats, 0 follows Live, and neighbouring seeds differ', () => {
  const go = (seed, live = 0) => JSON.stringify(make({ seed }).apply([], over(16, { seed: live }))); assert.equal(go(5), go(5)); assert.equal(go(5, 1), go(5, 2)); assert.notEqual(go(0, 1), go(0, 2))
  let last, twins = 0; each({}, n => { const v = JSON.stringify(n); if (v === last) twins++; last = v }, 127); assert.ok(twins <= 3, `${twins} of 126 turns change nothing`)
})
test('every parameter at both ends, odd lengths and odd scales give one voice of legal notes inside the selection', () => {
  const check = (notes, why, end = 16) => { assert.ok(notes.length > 0, why); notes.forEach((n, i) => { assert.ok(n.pitch >= 0 && n.pitch <= 127 && n.velocity >= 1 && n.velocity <= 127 && n.duration > 0 && n.start_time >= 0 && n.start_time + n.duration <= end + 1e-9, `${why} ${JSON.stringify(n)}`); if (i) assert.ok(notes[i - 1].start_time + notes[i - 1].duration <= n.start_time + 1e-9, `${why}: two notes at once`) }) }
  const ids = Object.keys(new Patch('walker').params).filter(k => k !== 'page')
  for (const id of ids) for (const v of [-1e9, 1e9]) for (let step = 0; step < 3; step++) check(make({ step, skips: 100, gate: 100, [id]: v }).apply([], over(16)), `${id} ${v} step ${step}`)
  for (const beats of [0.1, 0.25, 1, 2.5, 3, 7, 13]) for (let step = 0; step < 3; step++) for (const pace of [0, 3]) { check(make({ step, pace, skips: 100, gate: 100 }).apply([], over(beats)), `${beats} beats step ${step}`, beats); check(make({ step, skips: 100, gate: 100 }).apply(block([60, 64, 67], 0, beats), over(beats)), `read ${beats} beats step ${step}`, beats) }
  for (const iv of [[0], [], [0, 6], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], [0, 1, 3, 5, 6, 8, 10]]) for (let changes = 0; changes < 7; changes++) check(make({ changes }).apply([], over(16, scale(3, iv))), `scale ${iv}`)
  const late = make({}).apply([], over(16, {}, 5.5)); assert.equal(late[0].start_time, 5.5); assert.ok(late.every(x => x.start_time + x.duration <= 21.5 + 1e-9))
})
test('2,000 selected notes and a missing context work, quickly', () => {
  const x = Array.from({ length: 500 }, (_, i) => block([48 + 5 * i % 12, 60 + i % 5, 64, 67 + i % 3], i, 0.9)).flat().map((n, i) => ({ ...n, note_id: i + 1 })), p = make({}), t = process.cpuUsage(), n = p.apply(x, over(500)), ms = process.cpuUsage(t).user / 1000; assert.ok(ms < 700, `${ms} ms`); assert.equal(n.length, 500); assert.ok(n.every(y => y.note_id === undefined))
  assert.ok(make({}).apply([], { clip: undefined, grid: undefined, scale: undefined, seed: undefined }).length >= 4)
})
test('before the first notes the display shows the default line, and it underlines chords read from the clip', () => {
  const p = new Patch('walker'), blank = p.hero.paint(); p.apply([], over(16)); assert.equal(p.hero.paint(), blank); assert.equal((blank.match(/<text/g) ?? []).length, 4)
  const bars = () => (p.hero.paint().match(/h[\d.]+v1.5/g) ?? []).length; assert.equal(bars(), 0); p.apply(block([60, 64, 67], 0, 16), over(16)); assert.equal(bars(), 1)
})
