import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const make = (set = {}) => { const p = new Patch('acidline'); for (const [k, v] of Object.entries(set)) p.set(k, v); return p }
const bars = (n, start = 0, more = {}) => ({ clip: { time_selection_start: start, time_selection_end: start + n * 4 }, ...more })
const line = (set, context = bars(1)) => make(set).apply([], context)
const end = n => n.start_time + n.duration
const slides = n => n.filter((x, i) => n[i + 1] && end(x) > n[i + 1].start_time + 1e-9)
const key = n => `${n.start_time}:${n.pitch}`, hard = n => n.filter(x => x.velocity > 100)
const SEEDS = Array.from({ length: 40 }, (_, i) => i + 1)
const legal = (n, a, b, tag) => {
  n.forEach((x, i) => {
    assert.ok(Number.isInteger(x.pitch) && x.pitch >= 0 && x.pitch <= 127 && x.velocity >= 1 && x.velocity <= 127 && x.duration > 0 && x.start_time >= a - 1e-9 && end(x) <= b + 1e-9, `${tag}: ${JSON.stringify(x)}`)
    for (let j = i + 1; j < n.length && n[j].start_time < end(x) - 1e-9; j++) { assert.notEqual(n[j].pitch, x.pitch, `${tag}: pitch overlaps itself`); assert.equal(j, i + 1, `${tag}: three notes at once`); assert.ok(end(x) < end(n[j]), `${tag}: a slide outlives its target`) }
  })
}

test('the default line: 12 of 16 steps, starts at home, has slides, accents and an octave', () => {
  const n = line({}); assert.equal(n.length, 12); assert.equal(n[0].pitch, 36); assert.equal(n[0].start_time, 0)
  assert.ok(slides(n).length >= 2); assert.equal(hard(n).length, 4); assert.ok(n.some(x => x.pitch === 48)); assert.ok(new Set(n.map(x => x.pitch)).size >= 4)
})
test('every seed gives a riff: at most four pitch classes, home the most common, legal notes', () => {
  for (const seed of SEEDS) {
    const n = line({ seed }), count = {}; for (const x of n) count[x.pitch % 12] = (count[x.pitch % 12] ?? 0) + 1
    assert.ok(Object.keys(count).length <= 4, `seed ${seed}`); assert.equal(Math.max(...Object.values(count)), count[0], `seed ${seed}: ${JSON.stringify(count)}`); assert.ok(slides(n).length >= 1, `seed ${seed} has no slide`); legal(n, 0, 4, `seed ${seed}`)
    legal(line({ seed, slide: 100, density: 100, vary: 60, turn: 5, jumps: 0 }, bars(4)), 0, 16, `seed ${seed}, joins between repeats`)
  }
})
test('Density gives exactly that share of steps and never moves or repitches a note already there', () => {
  for (const seed of SEEDS) { let before = new Set(); for (const d of [0, 25, 50, 75, 100]) { const now = line({ seed, density: d }); assert.equal(now.length, Math.max(1, Math.round(16 * d / 100))); const keys = new Set(now.map(key)); for (const k of before) assert.ok(keys.has(k), `seed ${seed}, ${d}: lost ${k}`); before = keys } }
})
test('Slide: 0 never overlaps, 100 joins every neighbour of another pitch, and between them it only adds', () => {
  for (const seed of SEEDS) {
    assert.equal(slides(line({ seed, slide: 0, gate: 100 })).length, 0); let before = new Set()
    for (const s of [0, 20, 50, 80, 100]) { const now = new Set(slides(line({ seed, slide: s })).map(key)); for (const k of before) assert.ok(now.has(k)); before = now }
    const n = line({ seed, slide: 100 }), should = n.filter((x, i) => n[i + 1] && n[i + 1].pitch !== x.pitch && n[i + 1].start_time - x.start_time < 0.51); assert.deepEqual([...before], should.map(key), `seed ${seed}`)
  }
})
test('a slide overlaps its target by a fifth of a step', () => { const n = line({ slide: 100, density: 100 }); let seen = 0; n.forEach((x, i) => { const y = n[i + 1]; if (y && end(x) > y.start_time + 1e-9) { seen++; assert.ok(Math.abs(end(x) - y.start_time - 0.05) < 1e-9, end(x) - y.start_time) } }); assert.ok(seen > 8) })
test('Accent is an exact share, 45 above Velocity, and prefers notes that are slid into or follow a gap', () => {
  let led = 0, ledHard = 0, plain = 0, plainHard = 0
  for (const seed of SEEDS) {
    for (const a of [0, 30, 100]) assert.equal(hard(line({ seed, accent: a })).length, Math.round(12 * a / 100))
    const n = line({ seed, accent: 40 }), s = new Set(slides(n)); n.forEach((x, i) => { if (!i) return; const lead = s.has(n[i - 1]) || x.start_time - n[i - 1].start_time > 0.26, h = x.velocity > 100; if (lead) { led++; ledHard += h } else { plain++; plainHard += h } })
  }
  assert.deepEqual([...new Set(line({ accent: 50, level: 60 }).map(x => x.velocity))].sort(), [105, 60]); assert.ok(ledHard / led > 1.4 * plainHard / plain, `${ledHard / led} against ${plainHard / plain}`)
})
test('Colour 0 is one note; Jumps moves only by octaves', () => {
  for (const seed of SEEDS) {
    assert.deepEqual([...new Set(line({ seed, colour: 0, jumps: 0 }).map(x => x.pitch))], [36]); const flat = line({ seed, jumps: 0 }), wide = line({ seed, jumps: 100 })
    assert.ok(flat.every(x => x.pitch >= 24 + 8 && x.pitch < 48)); flat.forEach((x, i) => assert.equal(Math.abs(x.pitch - wide[i].pitch), i ? 12 : 0))
  }
})
test("Live's scale decides notes and key; a scale of our own keeps to Root", () => {
  const live = { scale: { scale_mode: 1, root_note: 5, scale_name: 'Major', scale_intervals: [0, 2, 4, 5, 7, 9, 11] } }
  for (const seed of SEEDS) {
    const n = line({ seed, colour: 100 }, bars(1, 0, live)); assert.equal(n[0].pitch, 41); assert.ok(n.every(x => [0, 2, 4, 5, 7, 9, 11].includes((x.pitch - 5 + 120) % 12)))
    const own = line({ seed, colour: 100, scale: 2, root: 38 }, bars(1, 0, live)); assert.equal(own[0].pitch, 38); assert.ok(own.every(x => [0, 1, 3, 5, 7, 8, 10].includes((x.pitch - 38 + 120) % 12)))
  }
  for (let r = 0; r < 12; r++) { const h = line({ root: 40 }, bars(1, 0, { scale: { ...live.scale, root_note: r } }))[0].pitch; assert.equal(h % 12, r); assert.ok(Math.abs(h - 40) <= 6) }
  assert.ok(line({ colour: 100 }, bars(1, 0, { scale: { scale_mode: 1, root_note: 0, scale_intervals: [0] } })).every(x => x.pitch % 12 === 0))
})
test('Vary: bars run A B A C, 0 repeats exactly, and changes stay within the share', () => {
  const bar = (n, b) => n.filter(x => Math.floor(x.start_time / 4 + 1e-9) === b).map(x => `${+(x.start_time - 4 * b).toFixed(6)}:${x.pitch}`)
  for (const seed of SEEDS) {
    const same = line({ seed, vary: 0 }, bars(4)), n = line({ seed }, bars(4)); assert.deepEqual(bar(same, 0), bar(same, 1)); assert.deepEqual(bar(n, 0), bar(n, 2)); assert.equal(n.length, 48)
  }
  const n = line({ vary: 50 }, bars(4)); assert.notDeepEqual(bar(n, 0), bar(n, 1)); assert.notDeepEqual(bar(n, 1), bar(n, 3))
})
test('Steps drifts against the bar, Turn moves it, Swing delays every second step by the stated share', () => {
  const a = line({ steps: 12, vary: 0 }, bars(3)); assert.equal(a.length, 36); assert.deepEqual(a.slice(0, 9).map(x => +(x.start_time + 3).toFixed(6) + ':' + x.pitch), a.slice(9, 18).map(key))
  const t = line({ turn: 3, slide: 0 }), u = line({ slide: 0 }); assert.deepEqual(t.map(x => ((x.start_time * 4 - 3 + 16) % 16) + ':' + x.pitch).sort(), u.map(x => x.start_time * 4 + ':' + x.pitch).sort())
  const s = line({ swing: 67, density: 100 }).map(x => x.start_time); s.forEach((v, k) => assert.ok(Math.abs(v - (k % 2 ? (k - 1) / 4 + 0.5 * 0.67 : k / 4)) < 1e-9))
})
test('notes start with the selection, Grid follows the clip, Gate is a share of the step', () => {
  const n = line({ gate: 40, slide: 0, density: 100 }, { clip: { time_selection_start: 5.5, time_selection_end: 9 } }); assert.equal(n[0].start_time, 5.5); assert.equal(n.length, 14); assert.ok(n.every(x => Math.abs(x.duration - 0.1) < 1e-9)); legal(n, 5.5, 9, 'part')
  assert.equal(line({ step: 0, density: 100 }, bars(1, 0, { grid: { interval: 0.5, enabled: 1 } })).length, 8)
})
test('the same seed repeats, another differs, 0 follows Live, a missing context still works', () => {
  const go = (seed, live = 0) => JSON.stringify(line({ seed }, bars(1, 0, { seed: live })))
  assert.equal(go(5), go(5)); assert.equal(new Set(SEEDS.map(s => go(s))).size, SEEDS.length); assert.equal(go(5, 1), go(5, 2)); assert.notEqual(go(0, 1), go(0, 2)); assert.equal(make().apply([], { clip: undefined, grid: undefined, scale: undefined, seed: undefined }).length, 12)
})
test('every control at both ends, alone and with others at their ends, gives legal lines', () => {
  const ids = Object.keys(new Patch('acidline').params).filter(i => i !== 'page')
  for (const id of ids) for (const v of [-1e9, 1e9]) for (const more of [{}, { slide: 100, density: 100, gate: 5 }, { slide: 100, density: 60, swing: 75, steps: 7, jumps: 100, colour: 100 }]) legal(line({ ...more, [id]: v }, { clip: { time_selection_start: 0.3, time_selection_end: 7.1 } }), 0.3, 7.1, `${id} ${v}`)
})
test('a very long selection stops at 4096 steps and a very short one gives one note', () => { assert.equal(line({ density: 100, step: 1 }, bars(400)).length, 4096); assert.equal(line({}, { clip: { time_selection_start: 0, time_selection_end: 0.1 } }).length, 1) })
test('turning a control rewrites the clip in the same call; the display shows the same line before and after', () => {
  const p = make(), before = p.hero.paint(); p.apply([]); assert.equal(p.hero.paint(), before, 'the picture before the first Apply is not the default line')
  p.clock.advance(100); p.replies = []; p.set('density', 100); p.clock.advance(30); assert.equal(p.result().length, 16); assert.notEqual(p.hero.paint(), before)
})
