import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const N = l => l.map(([start_time, duration, pitch, velocity = 90], i) => ({ note_id: i + 1, pitch, start_time, duration, velocity, mute: 0, probability: 1, velocity_deviation: 0, release_velocity: 64 }))
const eight = N([[0, 0.5, 60, 110], [0.5, 0.5, 63], [1, 1, 67], [2, 0.5, 65, 100], [2.5, 0.5, 63], [3, 0.5, 62], [3.5, 0.25, 58], [3.75, 0.25, 60, 70]])
const riff = N([[0, 0.5, 57], [0.5, 0.5, 60], [1, 0.5, 62], [1.5, 1, 64], [2.5, 0.5, 62], [3, 0.5, 60], [3.5, 0.5, 55], [4, 0.5, 57], [4.5, 0.5, 60], [5, 0.5, 62], [5.5, 1, 67], [6.5, 0.5, 64], [7, 1, 62]])
const beat = N([0, 1, 2, 3, 4, 5, 6, 7].flatMap(b => [[b, 0.25, b % 2 ? 38 : 36, 110], [b, 0.25, 42], [b + 0.5, 0.25, 42, 60]]).concat([[2.75, 0.25, 36], [6.75, 0.25, 36]]))
const chords = N([[0, 57], [4, 53], [8, 48], [12, 55]].flatMap(([t, r]) => [[t, 4, r], [t, 4, r + (r === 57 ? 3 : 4)], [t, 4, r + 7]]))
const seeded = s => () => (s = (s * 16807) % 2147483647) / 2147483647
const wander = (n, gap = 0.5) => { const r = seeded(7), scale = [57, 59, 60, 62, 64, 65, 67, 69, 71, 72]; let k = 4; return N(Array.from({ length: n }, (_, i) => { k = Math.max(0, Math.min(9, k + Math.floor(r() * 5) - 2)); return [i * gap, gap, scale[k]] })) }
const clip = e => ({ clip: { time_selection_start: 0, time_selection_end: e } }), SEEDS = Array.from({ length: 40 }, (_, i) => i + 1)
const patch = new Patch('learner'), initial = Object.entries(patch.params).map(([k, p]) => [k, p.value])
const go = (x, end, o = {}, c = {}) => { for (const [k, v] of [...initial, ...Object.entries(o)]) patch.set(k, v); return patch.apply(x, { ...clip(end), ...c }).sort((a, b) => a.start_time - b.start_time || a.pitch - b.pitch) }
const near = (a, b, tol = 1e-9, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b}`), mean = l => l.reduce((a, b) => a + b, 0) / l.length
const events = x => { const m = new Map(); for (const n of [...x].sort((a, b) => a.start_time - b.start_time || a.pitch - b.pitch)) { const t = Math.round(n.start_time * 24); m.set(t, [...(m.get(t) ?? []), n.pitch]) } return [...m].map(([t, p]) => ({ t, k: p.join() })) }
// Independent of the device: every stretch of the output that also stands in the clip, same pitches and same rhythm.
function copied(x, y, atLeast) {
  const a = events(x), b = events(y), hit = new Set(); let longest = 0
  for (let i = 0; i < b.length; i++) for (let j = 0; j < a.length; j++) { let k = 0; while (i + k < b.length && j + k < a.length && a[j + k].k === b[i + k].k && a[j + k].t - a[j].t === b[i + k].t - b[i].t) k++; longest = Math.max(longest, k); if (k >= atLeast) for (let q = 0; q < k; q++) hit.add(i + q) }
  return { longest, share: hit.size / b.length, same: b.filter(e => a.some(f => f.t === e.t && f.k === e.k)).length / b.length }
}
const clash = l => { const last = {}; return [...l].sort((a, b) => a.start_time - b.start_time).some(n => { const c = last[n.pitch] > n.start_time + 1e-6; last[n.pitch] = n.start_time + n.duration; return c }) }
const moves = x => new Set(events(x).slice(1).map((e, i) => `${events(x)[i].k}>${e.k}`)), known = (x, y) => { const m = moves(x), e = events(y); return mean(e.slice(1).map((v, i) => +m.has(`${e[i].k}>${v.k}`))) }

test('no run of notes longer than Copy Limit matches the clip, for any clip, seed or setting', () => {
  for (const [x, end] of [[eight, 4], [eight, 16], [riff, 8], [wander(64), 32], [beat, 8], [chords, 16]]) for (const copies of [2, 3, 4, 6]) for (const seed of SEEDS.slice(0, 15)) for (const o of [{}, { novelty: 0, memory: 6, link: 100 }, { phrase: 2, density: 60 }]) {
    const c = copied(x, go(x, end, { copies, seed, ...o }), 1); assert.ok(c.longest <= copies, `limit ${copies}, longest ${c.longest}, seed ${seed}`)
  }
})
test('a run that goes over the end of the loop and back to its start counts as a copy too', () => {
  const twice = (x, len) => x.concat(x.map(n => ({ ...n, start_time: n.start_time + len })))
  for (const [x, len] of [[eight, 4], [riff, 8]]) for (const seed of SEEDS) assert.ok(copied(twice(x, len), go(x, 32, { seed, novelty: 0 }), 1).longest <= 4)
})
test('how much is a copy, at the defaults and without the limit', () => {
  const say = [], all = (x, end, o) => { const c = SEEDS.map(seed => copied(x, go(x, end, { seed, ...o }), 4)); return [mean(c.map(v => v.share)), mean(c.map(v => v.same))] }
  for (const [name, x, end] of [['8 notes', eight, 4], ['13 notes', riff, 8], ['64 notes', wander(64), 32]]) {
    const [run, same] = all(x, end, {}), [open] = all(x, end, { copies: 16, novelty: 0, memory: 6, link: 100 }); say.push(`${name}: ${(run * 100).toFixed(0)}% in copied runs of 4, ${(same * 100).toFixed(0)}% same note in the same place, ${(open * 100).toFixed(0)}% in runs of 4 with the limit and Novelty out of the way`)
    assert.ok(run < 0.6 && same < 0.5, say.at(-1)); assert.ok(open > 0.7, say.at(-1))
  }
  console.log(say.join('\n'))
})
test('eight notes are enough: many different answers, never the clip itself', () => {
  const clipIs = JSON.stringify(events(eight)), out = SEEDS.map(seed => JSON.stringify(events(go(eight, 4, { seed })))); assert.ok(new Set(out).size >= 34, `${new Set(out).size} of 40`); assert.ok(!out.includes(clipIs))
  for (const seed of SEEDS) assert.ok(go(eight, 4, { seed }).length >= 4)
})
test('it is learned: moves from the clip are far more common than by chance, and Novelty lowers them', () => {
  const at = novelty => mean(SEEDS.map(seed => known(riff, go(riff, 8, { novelty, seed, ending: 0, copies: 16 })))), l = [0, 40, 100].map(at), chance = moves(riff).size / 36
  assert.ok(l[0] > l[1] + 0.05 && l[1] > l[2] + 0.1, l.join()); assert.ok(l[0] > 0.8 && l[1] > chance * 2 && chance < 0.36, `${l} chance ${chance}`)
})
test('Memory: a clip where only two notes back tell the next one', () => {
  // C D E, G D B: after D comes E or B, and only the note before D says which.
  const r = seeded(3), x = N(Array.from({ length: 40 }, () => r() < 0.5 ? [60, 62, 64] : [67, 62, 71]).flat().map((p, i) => [i * 0.5, 0.5, p])), right = memory => mean(SEEDS.slice(0, 10).map(seed => { const p = go(x, 60, { memory, seed, novelty: 0, copies: 16, link: 0, phrase: 0, ending: 0 }).map(n => n.pitch), l = []; for (let i = 2; i < p.length; i++) if (p[i - 1] === 62 && (p[i] === 64 || p[i] === 71)) l.push(+((p[i - 2] === 60) === (p[i] === 64))); return mean(l) }))
  const one = right(1), two = right(2); assert.ok(one < 0.65 && two > 0.9, `${one} ${two}`)
})
test('Link ties pitches to their place in the bar', () => {
  // A low note opens every bar. Of the bars written, how many open with it, and how many low notes stand elsewhere?
  const x = N(Array.from({ length: 32 }, (_, i) => [i * 0.5, 0.5, i % 8 === 0 ? 48 : 60 + [0, 2, 3, 5, 7, 8, 10][(i * 5) % 7]])), low = link => { let on = 0, off = 0; for (let seed = 1; seed <= 100; seed++) for (const n of go(x, 16, { link, seed, phrase: 0, ending: 0 })) if (n.pitch === 48) n.start_time % 4 === 0 ? on++ : off++; return [on / 400, off / 100] }
  const [a, b] = [low(0), low(100)]; assert.ok(b[0] > 2 * a[0] && b[1] < 0.75 * a[1], `${a} ${b}`)
})
test('rhythm keeps to the clip: only its steps, on its places in the beat', () => {
  for (const seed of SEEDS) { const y = go(eight, 16, { seed, phrase: 0 }), gaps = new Set([0.25, 0.5, 1]); for (let i = 1; i < y.length; i++) { const g = y[i].start_time - y[i - 1].start_time; assert.ok(gaps.has(g) || Math.log2(g) % 1 === 0, `${g}`) } }
  const off = mean(SEEDS.map(seed => mean(go(eight, 16, { seed }).map(n => +![0, 0.5, 0.75].includes(n.start_time % 1))))); assert.ok(off < 0.04, `${off}`)
})
test('Density gives more or fewer notes', () => { const n = density => mean(SEEDS.map(seed => go(riff, 16, { density, seed }).length)); const [a, b, c] = [-100, 0, 100].map(n); assert.ok(a < b - 1 && b < c - 1, `${a} ${b} ${c}`) })
test('Phrase: every second bar starts like the bar before it', () => {
  const same = phrase => mean(SEEDS.map(seed => { const y = events(go(wander(32), 16, { seed, phrase, copies: 6, ending: 0 })), first = y.filter(e => e.t < 48), again = y.filter(e => e.t >= 96 && e.t < 144); return mean(first.map(e => +again.some(f => f.t === e.t + 96 && f.k === e.k))) }))
  const moved = SEEDS.every(seed => { const at = s => events(patch.apply(wander(32).map(n => ({ ...n, start_time: n.start_time + s })), { clip: { time_selection_start: s, time_selection_end: s + 16 } })).map(e => `${e.t - s * 24} ${e.k}`).join(); go([], 4, { seed }); return at(0) === at(4) }); assert.ok(moved, 'phrases count from the start of the selection')
  const on = same(1), off = same(0); assert.ok(on > 0.9 && off < 0.4, `${on} ${off}`)
})
test('Home ends on the root of the scale, or on the likely home note of the clip; chords end on their first chord', () => {
  const ends = (o, c) => mean(SEEDS.map(seed => +(go(eight, 8, { seed, ...o }, c).at(-1).pitch % 12 === 0))), scale = { scale: { scale_mode: 1, root_note: 0, scale_name: 'Minor', scale_intervals: [0, 2, 3, 5, 7, 8, 10] } }
  assert.equal(ends({}, scale), 1); assert.ok(ends({ ending: 0 }, scale) < 0.5); assert.equal(ends({}), 1); assert.equal(go(N([[0, 1, 60], [1, 1.5, 62], [2.5, 1.5, 64]]), 8, { copies: 6 }).at(-1).pitch, 60, 'a first note weighs more than a longer one'); assert.ok(SEEDS.every(seed => go(riff, 8, { seed }).at(-1).pitch % 12 === 2)); for (const seed of SEEDS) assert.deepEqual(go(chords, 16, { seed }).slice(-3).map(n => n.pitch), [57, 60, 64])
  assert.ok(SEEDS.some(seed => go(beat, 8, { seed }).at(-1).pitch === 42 && events(go(beat, 8, { seed })).at(-1).k === '42'), 'a drum loop is not closed with its first hit')
})
test('pitches stay on the scale and inside the range; chords and drums use only what they heard', () => {
  const minor = { scale: { scale_mode: 1, root_note: 0, scale_name: 'Minor', scale_intervals: [0, 2, 3, 5, 7, 8, 10] } }; let fresh = 0
  for (const seed of SEEDS) for (const range of [0, 5]) { const y = go(eight, 8, { seed, range, novelty: 100, ending: 0 }, minor); assert.ok(y.every(n => [0, 2, 3, 5, 7, 8, 10].includes(n.pitch % 12) && n.pitch >= 58 - range && n.pitch <= 67 + range)); fresh += y.filter(n => !eight.some(m => m.pitch === n.pitch)).length; assert.ok(go(eight, 8, { seed, range }).every(n => eight.some(m => m.pitch % 12 === n.pitch % 12))) }
  assert.ok(fresh > 20); for (const x of [chords, beat]) { const own = new Set(events(x).map(e => e.k)); for (const seed of SEEDS) assert.ok(events(go(x, 16, { seed, novelty: 100 }, minor)).every(e => own.has(e.k))) }
})
test('Keep leaves the first part untouched, ids included, and writes the rest', () => {
  for (const seed of SEEDS) { const y = go(riff, 8, { keep: 50, seed }); assert.deepEqual(y.filter(n => n.start_time < 4), riff.filter(n => n.start_time < 4)); assert.ok(y.filter(n => n.start_time >= 4).length >= 3 && y.filter(n => n.start_time >= 4).every(n => n.note_id === undefined)) }
  assert.deepEqual(go(riff, 8, { keep: 100 }), riff)
})
test('a longer selection is filled to its end', () => { for (const seed of SEEDS) { const y = go(eight, 32, { seed }); assert.ok(y.at(-1).start_time >= 30 && y.every(n => n.start_time + n.duration <= 32 + 1e-9)); for (let b = 0; b < 8; b++) assert.ok(y.some(n => n.start_time >= b * 4 && n.start_time < b * 4 + 4)) } })
test('a line stays a line, played timing comes back, and velocities are those of the clip', () => {
  const late = riff.map((n, i) => ({ ...n, start_time: n.start_time + (n.start_time % 1 === 0.5 ? 0.03 : 0), velocity: n.start_time % 1 ? 60 : 100 }))
  for (const seed of SEEDS) { const y = go(late, 8, { seed }); for (let i = 1; i < y.length; i++) assert.ok(y[i - 1].start_time + y[i - 1].duration <= y[i].start_time + 1e-6, 'overlap'); assert.ok(y.every(n => n.velocity === 60 || n.velocity === 100)); const off = y.filter(n => Math.abs(n.start_time % 1 - 0.53) < 1e-6).length, straight = y.filter(n => n.start_time % 1 === 0.5).length; assert.equal(straight, 0); assert.ok(off > 0) }
})
test('chords and drums keep their lengths', () => {
  for (const seed of SEEDS) { assert.ok(go(chords, 16, { seed }).every(n => n.duration === 4)); assert.ok(go(beat, 8, { seed }).every(n => n.duration >= 0.25)); assert.ok(go(eight, 4, { seed, ending: 0 }).slice(0, -1).every(n => n.duration >= 0.25)) }
  const pad = N([[0, 6, 40], [0, 1, 60], [1, 1, 62], [2, 1, 64], [3, 1, 65], [4, 1, 67], [6, 2, 43], [6, 1, 62], [7, 1, 60]]); assert.ok(SEEDS.some(seed => go(pad, 16, { seed }).some(n => n.duration > 3)), 'held notes under a line may last')
})
test('the same Seed repeats, 0 follows Live, the input is not touched, muted notes stay', () => {
  const before = JSON.stringify(riff), s = (seed, c) => JSON.stringify(go(riff, 8, { seed }, c)); assert.equal(s(3), s(3)); assert.notEqual(s(3), s(4)); assert.equal(s(0, { seed: 9 }), s(9)); assert.equal(JSON.stringify(riff), before)
  const x = riff.concat({ ...riff[0], note_id: 99, pitch: 30, mute: 1 }); assert.ok(go(x, 8).some(n => n.note_id === 99 && n.pitch === 30 && n.start_time === 0)); assert.equal(go(x, 8).filter(n => n.pitch === 30).length, 1)
})
test('no notes, one, two, one pitch, one place, and every setting at both ends: a legal reply', () => {
  assert.deepEqual(go([], 4), []); assert.deepEqual(go(N([[0, 1, 60]]), 4), N([[0, 1, 60]])); const hat = N(Array.from({ length: 16 }, (_, i) => [i * 0.25, 0.2, 42]))
  assert.ok(go(N([[0, 1, 60], [1, 1, 64]]), 4).length > 0); assert.deepEqual(go(N([[1, 1, 60], [1, 1, 64]]), 4).length, 2); assert.ok(go(hat, 4).length > 4 && copied(hat, go(hat, 4), 1).longest <= 4)
  for (const id of Object.keys(patch.params).filter(k => k !== 'page')) for (const v of [-1e9, 1e9]) for (const seed of [1, 2, 3, 4]) for (const x of [eight, chords, beat, hat, N([[0, 9, 0], [0.4, 0.01, 127], [0.7, 1, 64]])]) {
    const y = go(x, 16, { seed, [id]: v }); assert.ok(y.length > 0 && !clash(y), id); for (const n of y) assert.ok(n.velocity >= 1 && n.velocity <= 127 && n.duration > 0.003 && n.start_time >= 0 && n.start_time < 16 && Number.isInteger(n.pitch) && n.pitch >= 0 && n.pitch <= 127, `${id} ${JSON.stringify(n)}`)
  }
})
test('a selection that starts later stays there', () => { const x = riff.map(n => ({ ...n, start_time: n.start_time + 8 })), y = patch.apply(x, { clip: { time_selection_start: 8, time_selection_end: 16 } }); assert.ok(y.length > 5 && y.every(n => n.start_time >= 8 && n.start_time < 16)) })
test('2,000 notes take under 250 ms of processor time', () => { const x = wander(2000, 0.25); go(x, 500); const t = process.cpuUsage(), n = 3; for (let i = 0; i < n; i++) go(x, 500, { seed: i + 1, memory: 6 }); const u = process.cpuUsage(t), ms = (u.user + u.system) / 1000 / n; console.log(`2,000 notes: ${ms.toFixed(0)} ms`); assert.ok(ms < 250, `${ms} ms`) })
test('the display tells the longest copy', () => { const y = go(riff, 8, { seed: 2 }), c = copied(riff, y, 1).longest; assert.ok(patch.hero.paint().includes(`Longest copy: ${c} of ${y.length} notes`)); go(wander(2000, 0.25), 500); assert.ok(patch.hero.g.V.wrote.length <= 181); go([], 4); assert.ok(patch.hero.paint().length > 100 && new Patch('learner').hero.paint().length > 100) })
