import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('steps_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const plain = { tempo: 120, depth: 100, filter: 0, sides: 0, glide: 0, hold: 100, pan_late: 0 }
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { ...plain, ...p } })
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence, ones = (n, a = 1) => new Float64Array(n).fill(a), DRAWN = [100, 20, 60, 0, 100, 20, 0, 70, 0, 40, 100, 0, 80, 20, 60, 30].map(v => v / 100)
/** Live's beat ramp as documented: 0 to 1 every beat, from song position `from`. */
const ramp = (n, { bpm = 120, sr = 48000, from = 0 } = {}) => Float64Array.from({ length: n }, (_, i) => { const b = from + i * bpm / 60 / sr; return b - Math.floor(b) })
// With a constant input and no filter or pan, the output is the volume itself. A 1/16 at 120 is 6000 samples.
const lane = (p, steps = 32, sr = 48000) => { const n = steps * sr / 8; return make(p, sr).process([ones(n), ones(n), ramp(n, { sr })], n) }
const middles = (y, len = 6000, at = 0.6) => Array.from({ length: Math.floor(y.length / len) }, (_, k) => y[Math.floor((k + at) * len)])

test('mix 0, and volume, filter and pan at 0, are the input, untouched', () => {
  const x = M.noise(24000, { amp: 0.5 })
  for (const p of [{ dry_wet: 0, filter: 80, sides: 60 }, { depth: 0 }]) make(p).process([x, x, ramp(24000)], 24000).slice(0, 2).forEach(c => c.forEach((v, i) => near(v, x[i], 1e-12)))
})
test('the drawn steps come out in order, twice in two bars', () => { middles(lane({})[0]).forEach((v, k) => near(v, DRAWN[k % 16], 1e-6, `step ${k + 1}`)) })
test('volume sets how far a low step goes down', () => { middles(lane({ depth: 60 })[0], 6000).forEach((v, k) => near(v, 1 - 0.6 * (1 - DRAWN[k % 16]), 1e-6)) })
test('rate gives the note length at the tempo, and steps sets the length of the pattern', () => {
  const beats = [0.125, 1 / 6, 0.25, 1 / 3, 0.5, 1]
  beats.forEach((b, rate) => { const y = lane({ note: rate, count: 5 }, 64)[0], m = middles(y, b * 24000); m.forEach((v, k) => near(v, DRAWN[k % 5], 1e-6, `rate ${rate}, step ${k}`)) })
})
test('each ready-made pattern follows its rule', () => {
  const want = { 1: i => i % 2 ? 0.1 : 1, 4: i => i * 5 % 16 < 5 ? 1 : 0.12, 5: i => 1 - i % 4 * 0.3, 6: i => i % 8 / 7, 7: i => 0.5 - 0.5 * Math.cos(Math.PI * i / 8) }
  for (const [pattern, f] of Object.entries(want)) middles(lane({ pattern }, 16)[0]).forEach((v, i) => near(v, f(i), 1e-6, `pattern ${pattern}, step ${i}`))
  assert.deepEqual(middles(lane({ pattern: 3 }, 16)[0]).map(v => v > 0.9 ? 'x' : '-').join(''), 'x--x--x-x--x--x-'); assert.equal(middles(lane({ pattern: 2 }, 16)[0]).map(v => v > 0.9 ? 'x' : '-').join(''), '--x---x---x---x-')
})
test('random: the same seed gives the same steps, another seed gives others, spread from 0 to 1', () => {
  const at = seed => middles(lane({ pattern: 8, seed }, 16)[0]), a = at(3); assert.deepEqual(a, at(3)); assert.notDeepEqual(a, at(4))
  const all = [1, 2, 3, 4, 5, 6].flatMap(at); near(all.reduce((x, y) => x + y) / all.length, 0.5, 0.1); assert.ok(Math.min(...all) < 0.1 && Math.max(...all) > 0.9)
})
test('smooth makes a straight line of the set length', () => {
  const y = lane({ glide: 50 }, 16)[0]; for (const [at, want] of [[0.125, 0.8], [0.25, 0.6], [0.375, 0.4], [0.6, 0.2]]) near(y[6000 + at * 6000 + 96], want, 0.004, `at ${at} of step 2`)
})
test('length closes the volume, swing delays every second step', () => {
  const y = lane({ hold: 40, s2: 100 }, 16)[0]; near(y[6000 + 2200], 1, 0.001); near(y[6000 + 2900], 0, 0.001)
  const v = lane({ swing: 67, hold: 50, s2: 100 }, 16)[0]; near(v[8040 + 1700], 1, 0.001, 'the short step still sounds'); near(v[8040 + 2700], 0, 0.001, 'and closes half way through its own length')
  const z = lane({ pattern: 1, swing: 67 }, 16)[0]; for (const k of [0, 3]) { const pair = z.subarray(k * 12000, (k + 1) * 12000); let e = 0; while (e < 12000 && (e < 200 || pair[e] > 0.55)) e++; near(e / 12000, 0.67, 0.012, 'the first step of the pair lasts 67 %') }
})
test('the filter closes to Low Point on a step at 0, with -3 dB there at resonance 0', () => {
  const at = (hz, filter) => { const x = M.sine(hz, 24000, { amp: 0.5 }), y = make({ depth: 0, filter, reso: 7.05 / 100, cutoff: 400, s1: 0, note: 5 }).process([x, x, ramp(24000)], 24000)[0]; return M.db(M.tone(y, hz, { from: 12000, to: 22000 }).amp / 0.5) }
  near(at(400, 100), -2, 1.2); near(at(1600, 100), -24, 1.5); near(at(100, 100), 0, 0.5)
  // Half the knob closes half the way, in octaves: to sqrt(20000 x 400) = 2828 Hz.
  near(at(4 * 2828, 50), -27, 3); near(at(400, 50), 0, 0.2)
})
test('pan is equal power and follows the lane, late by the set number of steps', () => {
  const [l, r] = lane({ depth: 0, sides: 100, pan_late: 3 }, 16), a = middles(l), b = middles(r)
  a.forEach((v, k) => { const h = DRAWN[(k + 13) % 16]; near(v * v + b[k] ** 2, 2, 1e-6); near(Math.atan2(b[k], v) / (Math.PI / 2), h, 1e-4, `step ${k + 1}`) })
})
test('shift moves the pattern, and the filter lane can run late', () => {
  middles(lane({ shift: 2 }, 16)[0]).forEach((v, k) => near(v, DRAWN[(k + 14) % 16], 1e-6)); middles(lane({ shift: -1 }, 16)[0]).forEach((v, k) => near(v, DRAWN[(k + 1) % 16], 1e-6))
  const x = M.sine(9000, 96000), step = late => { const y = make({ depth: 0, filter: 100, filter_late: late }).process([x, x, ramp(96000)], 96000)[0]; return Array.from({ length: 16 }, (_, k) => M.rms(y, k * 6000 + 3000, k * 6000 + 5900)) }, a = step(0), b = step(5)
  b.forEach((v, k) => near(M.db(v / a[(k + 11) % 16]), 0, 0.5))
})
test('it locks to Live after free running, starts at step 1 where playback starts, and runs on without the ramp', () => {
  const d = make(), n = 96000; d.process([ones(31000), ones(31000), S(31000)], 31000); const y = d.process([ones(n), ones(n), ramp(n)], n); middles(y[0]).forEach((v, k) => near(v, DRAWN[k], 1e-6)); assert.equal(y[3][n - 1], 1)
  d.process([ones(30000), ones(30000), ramp(30000)], 30000); d.process([ones(9000), ones(9000), ones(9000, 0.25)], 9000); middles(d.process([ones(n), ones(n), ramp(n)], n)[0]).forEach((v, k) => near(v, DRAWN[k], 1e-6, `after a stop, step ${k + 1}`))
  const free = make({ tempo: 90 }).process([ones(n), ones(n), S(n)], n); middles(free[0], 8000).forEach((v, k) => near(v, DRAWN[k], 1e-3)); assert.equal(free[3][n - 1], 0)
  const t = make({ clock: 1 }).process([ones(n), ones(n), ramp(n, { from: 0.4 })], n)[0]; middles(t).forEach((v, k) => near(v, DRAWN[k], 1e-3))
})
test('odd pattern lengths run on over long times', () => {
  // The wrap of the clock is a multiple of every pattern length at every rate.
  for (const perBeat of [8, 6, 4, 3, 2, 1]) for (let n = 2; n <= 16; n++) assert.equal(720720 * perBeat % n, 0); assert.match(code, /720720/)
})
/** Largest step in the output when `change` happens at a crest of a 150 Hz tone, where a jump shows most. Counts the very first sample too. */
const jump = (d, change, ...ins) => { const n = ins[0].length, cut = n / 2 + 80, a = d.process(ins.map(c => c.subarray(0, cut)), cut)[0]; change(); return M.maxStep(M.concat(a, d.process(ins.map(c => c.subarray(cut)), n - cut)[0]), cut) }
test('hard steps do not click, nor do jumps of the knobs', () => {
  const x = M.sine(150, 48000, { amp: 0.5 }), y = make({ pattern: 1 }).process([x, x, ramp(48000)], 48000)[0]; assert.ok(M.maxStep(y) < 0.02, `${M.maxStep(y)}`)
  for (const [k, v] of [['pattern', 7], ['filter', 100], ['sides', 100], ['s1', 0], ['shift', 3], ['cutoff', 3000], ['level', -20], ['dry_wet', 0]]) { const d = make({ depth: 50, filter: 30 }), s = jump(d, () => d.set(k, v), x, x, ramp(48000)); assert.ok(s < 0.03, `${k} ${s}`) }
})
test('the same steps at 44.1, 48 and 96 kHz', () => { const at = sr => middles(lane({ glide: 60, hold: 80 }, 16, sr)[0], sr / 8, 0.31), ref = at(48000); for (const sr of [44100, 96000]) at(sr).forEach((v, i) => near(v, ref[i], 0.003, `${sr}`)) })
test('every extreme stays finite and bounded, with the ramp still or moving', () => {
  const r = M.extremes(p => compile(code, { params: p }), { limit: 24, seconds: 0.1, corners: 10 }); assert.deepEqual(r.fail, []); console.log(`# worst peak ${r.worst.toFixed(1)}`)
  const d = make({ filter: 100, reso: 100, sides: 100, glide: 0 }), x = M.noise(48000), y = d.process([x, x, ramp(48000, { bpm: 900 })], 48000); assert.ok(M.finite(...y) && M.peak(y[0]) < 12)
})
test('silence stays silent, no DC, and a bad sample does not outlive itself', () => {
  assert.equal(M.peak(make({ filter: 60 }).process([S(24000), S(24000), ramp(24000)], 24000)[0]), 0)
  const x = M.sine(200, 96000, { amp: 0.5 }); near(M.mean(make({ filter: 60, glide: 50 }).process([x, x, ramp(96000)], 96000)[0]), 0, 0.003)
  for (const bad of [NaN, Infinity]) for (const port of [0, 2]) { const d = make({ filter: 60, sides: 50 }), ins = [M.noise(24000, { amp: 0.3 }), M.noise(24000, { amp: 0.3 }), ramp(24000)]; ins[port][50] = bad; d.process(ins, 24000); ins[port][50] = 0; const y = d.process(ins, 24000); assert.ok(M.finite(...y)); assert.ok(M.peak(y[0]) < 1.5) }
})
test('the display draws the same steps that the DSP plays, and marks the running one', () => {
  const p = new Patch('steps_m'); for (let k = 0; k <= 8; k++) { p.set('pattern', k); const y = middles(lane({ pattern: k }, 16)[0]); y.forEach((v, i) => near(p.hero.g.height(i), v, 1e-6, `pattern ${k}, step ${i + 1}`)) }
  const a = p.hero.paint(); assert.match(a, /at Live/); p.process([ones(48000), ones(48000), ramp(48000)]); const b = p.hero.paint(); assert.notEqual(a, b); assert.match(b, /on Live/)
})
