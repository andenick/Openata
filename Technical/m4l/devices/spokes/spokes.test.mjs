import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

const only = (p, l) => { for (const k of 'abcd') if (k !== l) p.set(`hits_${k}`, 0); return p }
const context = (start = 0, end = 4, more = {}) => ({ clip: { time_selection_start: start, time_selection_end: end }, ...more })
const steps = (notes, step = 0.25) => notes.map(n => n.start_time / step).map(v => +v.toFixed(6))
const lane = (steps_a, hits_a, turn_a = 0) => { const p = only(new Patch('spokes'), 'a'); p.set('steps_a', steps_a).set('hits_a', hits_a).set('turn_a', turn_a); return p }

test('the known Euclidean patterns', () => {
  assert.deepEqual(steps(lane(8, 3).apply([], context(0, 2))), [0, 3, 6])
  assert.deepEqual(steps(lane(8, 4).apply([], context(0, 2))), [0, 2, 4, 6])
  assert.deepEqual(steps(lane(8, 3, 1).apply([], context(0, 2))), [1, 4, 7])
})
test('every steps and hits pair gives that many hits with gaps that differ by at most one step', () => {
  const p = lane(1, 1).set('gate', 5)
  for (let s = 1; s <= 32; s++) for (let h = 1; h <= s; h += 3) {
    p.set('steps_a', s).set('hits_a', h); const at = steps(p.apply([], context(0, s * 0.25)))
    assert.equal(at.length, h, `${h} of ${s}`); const gaps = at.map((v, i) => (at[i + 1] ?? at[0] + s) - v); assert.ok(Math.max(...gaps) - Math.min(...gaps) <= 1, `${h} of ${s}: ${gaps}`)
  }
})
test('lanes of different length drift, and hits above steps fill the wheel', () => {
  assert.deepEqual(steps(lane(3, 1).apply([], context(0, 2.5))), [0, 3, 6, 9]); assert.equal(lane(4, 32).apply([], context(0, 1)).length, 4)
})
test('notes stay inside the selection and start where it starts', () => {
  const p = new Patch('spokes'); p.set('gate', 200); const n = p.apply([], context(5.5, 9))
  assert.ok(n.length > 10); assert.equal(n[0].start_time, 5.5); assert.ok(n.every(x => x.start_time >= 5.5 && x.start_time + x.duration <= 9 + 1e-9))
})
test('Grid uses the clip grid; the menu overrides it', () => {
  const p = lane(4, 4), at = i => { p.set('step', i); return steps(p.apply([], context(0, 2, { grid: { interval: 0.5, enabled: 1 } })), 1) }
  assert.deepEqual(at(0), [0, 0.5, 1, 1.5]); assert.deepEqual(at(6), [0, 1]); assert.equal(at(2).length, 12)
})
test('the same seed repeats, another seed differs, 0 follows Live', () => {
  const p = new Patch('spokes'), go = (seed, live = 0) => { p.set('vary', 100).set('seed', seed); return JSON.stringify(p.apply([], context(0, 4, { seed: live }))) }
  assert.equal(go(5), go(5)); assert.notEqual(go(5), go(6)); assert.equal(go(5, 1), go(5, 2)); assert.notEqual(go(0, 1), go(0, 2))
})
test('one pitch never sounds twice at once, even when lanes share it', () => {
  const p = new Patch('spokes'); for (const k of 'abcd') p.set(`pitch_${k}`, 36); p.set('gate', 200)
  const n = p.apply([]); n.forEach((x, i) => { const y = n[i + 1]; if (y) assert.ok(x.start_time + x.duration <= y.start_time + 1e-9 && y.start_time > x.start_time) })
})
test('every parameter at both ends gives notes Live accepts', () => {
  const p = new Patch('spokes')
  for (const id of Object.keys(p.params)) if (id !== 'page') for (const v of [-1e9, 1e9]) {
    const q = new Patch('spokes'); q.set(id, v)
    for (const n of q.apply([])) assert.ok(n.pitch >= 0 && n.pitch <= 127 && n.velocity >= 1 && n.velocity <= 127 && n.duration > 0 && Number.isFinite(n.start_time), `${id} ${v}`)
  }
})
test('turning a control rewrites the clip at once, and a missing context still works', () => {
  const p = lane(16, 4); assert.equal(p.apply([]).length, 4); p.clock.advance(100); p.replies = []; p.set('hits_a', 8); p.clock.advance(30); assert.equal(p.result().length, 8)
  assert.equal(p.apply([], { clip: undefined, grid: undefined, scale: undefined, seed: undefined }).length, 8)
})
test('a fast knob turn is limited to one rewrite per 20 ms, and the last value wins', () => {
  const p = lane(32, 1); p.apply([]); p.clock.advance(100); p.replies = []; for (let i = 1; i <= 32; i++) p.set('hits_a', i); p.clock.advance(50); assert.equal(p.replies.length, 2); assert.equal(p.result().length, 16)
})
test('page tabs show one lane at a time', () => {
  const p = new Patch('spokes'), on = v => [...p.nodes.values()].find(n => n.box.varname === v).box.hidden ? 0 : 1
  p.set('page', 2); assert.deepEqual(['steps_a', 'steps_c', 'label_steps_c', 'seed'].map(on), [0, 1, 1, 0]); p.set('page', 4); assert.deepEqual(['steps_c', 'seed'].map(on), [0, 1])
})
