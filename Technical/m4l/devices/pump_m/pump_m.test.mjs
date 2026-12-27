import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('pump_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { tempo: 120, amount: 100, span: 50, shape: 0, ...p } })
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence
/** Live's beat ramp as documented: 0 to 1 every beat, from song position `from`. */
const ramp = (n, { bpm = 120, sr = 48000, from = 0 } = {}) => Float64Array.from({ length: n }, (_, i) => { const b = from + i * bpm / 60 / sr; return b - Math.floor(b) })
const ones = (n, a = 1) => new Float64Array(n).fill(a)
// With a constant input the output is the bass gain itself.
const gain = (d, r, sr = 48000) => { d.process([ones(sr), ones(sr), S(sr)], sr); return d.process([ones(r.length), ones(r.length), r], r.length)[0] }
/** Starts of the dips, in samples: the output falls through one half. */
const dips = (y, at = 0.5) => { const r = []; for (let i = 1; i < y.length; i++) if (y[i] < at && y[i - 1] >= at) r.push(i); return r }

test('amount 0 is the input, untouched', () => {
  const x = M.noise(48000, { amp: 0.5 }), y = make({ amount: 0, highs: 40 }).process([x, x, ramp(48000)], 48000)
  y.slice(0, 2).forEach(c => c.forEach((v, i) => near(v, x[i], 1e-12)))
})
test('the return follows (time / length) ^ 2^(curve / 50)', () => {
  for (const [length, shape, amount] of [[50, 0, 100], [80, 50, 60], [100, -50, 80]]) {
    const y = gain(make({ span: length, shape, amount }), ramp(48000)), beat = 24000
    // The dip is rounded by two glides of 1 ms, so the curve arrives 2 ms late.
    for (const p of [0.1, 0.25, 0.4, 0.7, 0.95]) near(y[beat + Math.round(p * beat) + 96], 1 - amount / 100 * (1 - Math.min(1, p / (length / 100)) ** 2 ** (shape / 50)), 0.012, `length ${length} at ${p}`)
  }
})
test('every rate gives its own number of dips in 8 beats, on the beat grid', () => {
  const n = 48000 * 4, count = [32, 24, 16, 8, 4, 2]
  count.forEach((c, rate) => {
    const y = gain(make({ note: rate, span: 60 }), ramp(n)), d = dips(y); assert.equal(d.length, c, `rate ${rate}`)
    d.forEach((s, k) => near(s / 24000, k * 8 / c, 0.006, `rate ${rate}, dip ${k}, in beats`))
  })
})
test('it locks to Live however far the free clock had run, and wherever playback starts', () => {
  for (const from of [0, 0.4, 7.75]) for (const wait of [1000, 31234]) {
    const d = make(); d.process([ones(wait), ones(wait), S(wait)], wait)
    const y = d.process([ones(96000), ones(96000), ramp(96000, { from })], 96000)[0].subarray(4800)
    for (const s of dips(y)) { const b = from + (s + 4800) / 24000; near(b, Math.round(b), 0.006, `from ${from}`) }
  }
})
test('bars start where playback starts, also after a stop', () => {
  const d = make({ note: 5, span: 20 }), go = (r) => d.process([ones(r.length), ones(r.length), r], r.length)[0]
  go(ramp(60000)); go(ones(30000, 0.5)); const y = go(ramp(48000 * 4)), s = dips(y); near(s[0] / 24000, 0, 0.01); near(s[1] / 24000, 4, 0.01)
})
test('if the beat ramp never moves, Beat still pumps at the tempo, and says so', () => {
  const d = make({ tempo: 90 }), n = 48000 * 4, [y, , , , locked] = d.process([ones(n), ones(n), S(n)], n), s = dips(y)
  near((s[4] - s[1]) / 3 / 48000, 60 / 90, 0.0005); assert.equal(locked[n - 1], 0); assert.equal(d.process([ones(n), ones(n), ramp(n, { bpm: 90 })], n)[4][n - 1], 1)
})
test('Tempo ignores the beat ramp', () => {
  const n = 96000, a = make({ trigger: 1 }).process([ones(n), ones(n), S(n)], n)[0], b = make({ trigger: 1 }).process([ones(n), ones(n), ramp(n, { from: 0.3, bpm: 77 })], n)[0]
  a.forEach((v, i) => assert.ok(v === b[i]))
})
test('Live\'s tempo reaches the DSP through the whole patch', () => {
  const p = new Patch('pump_m', { tempo: 120 }), gap = () => { const s = dips(p.process([ones(192000, 0.1), ones(192000, 0.1)])[0], 0.05); return (s[3] - s[1]) / 2 / 48000 }
  p.set('trigger', 1); p.set('Amount %', 100); near(gap(), 0.5, 0.001); p.setTempo(60); near(gap(), 1, 0.001)
})
test('offset moves the dip both ways, as a part of the cycle', () => {
  for (const offset of [-25, 10, 40]) { const s = dips(gain(make({ offset }), ramp(96000)))[2] / 24000; near(s - Math.floor(s), ((offset / 100) % 1 + 1) % 1, 0.006, `${offset}`) }
})
test('High Duck 0 ducks the bass and leaves the treble', () => {
  // At the bottom of the dip: bass passes only what the 12 dB/octave high-pass lets through, (f/fc)^2 / (1 + (f/fc)^2).
  const at = (hz, highs) => { const x = M.sine(hz, 96000, { amp: 0.5 }), y = make({ highs, split: 200, span: 100, shape: 100 }).process([x, x, ramp(96000)], 96000)[0]; return M.db(M.rms(y, 72600, 76200) / M.rms(x, 72600, 76200)) }
  const hp = r => M.db(r * r / (1 + r * r))
  near(at(40, 0), hp(40 / 200), 1); near(at(80, 0), hp(80 / 200), 0.6); near(at(8000, 0), 0, 0.1); assert.ok(at(8000, 100) < -50)
})
test('Input starts one dip per hit, after the hit, and does not need the clock', () => {
  const sr = 48000, n = sr * 2, x = S(n), hitsAt = [4800, 30000, 62000]
  for (const h of hitsAt) for (let i = 0; i < 9000; i++) x[h + i] += 0.8 * Math.exp(-i / 2500) * Math.sin(2 * Math.PI * 55 * i / sr)
  const pad = M.sine(3000, n, { amp: 0.05 }), y = make({ trigger: 2, span: 60 }).process([x.map((v, i) => v + pad[i]), x.map((v, i) => v + pad[i]), S(n)], n), s = dips(y[3])
  assert.equal(s.length, 3); s.forEach((v, k) => { const ms = (v - hitsAt[k]) / 48; assert.ok(ms > 28 && ms < 45, `dip ${ms} ms after the hit`) })
  const held = M.sine(60, n, { amp: 0.6 }); assert.equal(dips(make({ trigger: 2, span: 20 }).process([held, held, S(n)], n)[3]).length, 1, 'a held bass note is one hit')
  const over = held.map((v, i) => 0.2 * v + x[i]); assert.equal(dips(make({ trigger: 2, span: 20 }).process([over, over, S(n)], n)[3]).length, 4, 'the note, then three kicks above it')
  const soft = make({ trigger: 2, sense: 0 }).process([x, x, S(n)], n)[3]; assert.equal(dips(soft).length, 0, 'nothing below Sensitivity')
  const hats = M.noise(n, { amp: 0.5 }).map((v, i, a) => i % 12000 < 1500 && i > 4 ? v - a[i - 1] : 0); assert.equal(dips(make({ trigger: 2, sense: -24, split: 100 }).process([hats, hats, S(n)], n)[3]).length, 0, 'hats do not trigger')
})
/** Largest step in the output when `change` happens at a crest of a 200 Hz tone, where a jump shows most. Counts the very first sample too. */
const jump = (d, change, ...ins) => { const n = ins[0].length, cut = n / 2 + 60, a = d.process(ins.map(c => c.subarray(0, cut)), cut)[0]; change(); return M.maxStep(M.concat(a, d.process(ins.map(c => c.subarray(cut)), n - cut)[0]), cut) }
test('the dip does not click', () => {
  const x = M.sine(200, 96000, { amp: 0.5 }), y = make({ shape: 100 }).process([x, x, ramp(96000)], 96000)[0]; assert.ok(M.maxStep(y) < 0.025, `largest step ${M.maxStep(y)}`)
  for (const [k, v] of [['amount', 0], ['split', 900], ['offset', 30], ['shape', -100], ['highs', 0], ['level', -20], ['note', 1], ['trigger', 1]]) { const d = make({ amount: 80 }), s = jump(d, () => d.set(k, v), x, x, ramp(96000)); assert.ok(s < 0.03, `${k}: ${s}`) }
})
test('the same dips at 44.1, 48 and 96 kHz', () => {
  const at = sr => { const y = gain(make({ span: 80, shape: 40, amount: 80 }, sr), ramp(sr, { sr }), sr); return [0.02, 0.2, 0.33, 0.49, 0.6].map(t => y[Math.round(t * sr)]) }
  const ref = at(48000); for (const sr of [44100, 96000]) at(sr).forEach((v, i) => near(v, ref[i], 0.002, `${sr}`))
})
test('every extreme stays finite and bounded, with the ramp still or moving', () => {
  const r = M.extremes(p => compile(code, { params: p }), { limit: 8 }); assert.deepEqual(r.fail, []); assert.ok(r.worst < 8, `worst ${r.worst}`)   // +12 dB of Output, times at most 2 when the bass goes and the rest stays
  const q = M.extremes(p => { const d = compile(code, { params: p }); return { ...d, process: (x, n) => d.process([...x, ramp(n)], n) } }, { limit: 8 }); assert.deepEqual(q.fail, [])
})
test('a NaN or infinite sample, in the sound or the ramp, does not outlive itself', () => {
  for (const bad of [NaN, Infinity]) for (const port of [0, 2]) {
    const d = make({ highs: 30 }), ins = [M.noise(48000, { amp: 0.3 }), M.noise(48000, { amp: 0.3 }), ramp(48000)]; ins[port][100] = bad; d.process(ins, 48000); ins[port][100] = 0
    const y = d.process(ins, 48000); assert.ok(M.finite(...y)); assert.ok(M.peak(y[0]) < 1)
  }
})
test('silence stays silent and no DC appears', () => {
  const y = make().process([S(48000), S(48000), ramp(48000)], 48000); assert.equal(M.peak(y[0]), 0)
  const n = 96000, x = M.sine(100, n, { amp: 0.5 }); near(M.mean(make({ amount: 50 }).process([x, x, ramp(n)], n)[0]), 0, 0.005)
})
test('the display follows the controls and the meters', () => {
  const p = new Patch('pump_m'), a = p.hero.paint(); for (const [k, v] of [['amount', 20], ['span', 20], ['shape', -80], ['offset', 30], ['highs', 0]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  p.process([ones(48000), ones(48000), S(48000)]); assert.match(p.hero.paint(), /at Live&#39;s tempo|at Live's tempo/); p.process([ones(48000), ones(48000), ramp(48000)]); assert.match(p.hero.paint(), /on Live/)
})
