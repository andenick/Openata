import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('keepsake_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const plain = { age: 0, wobble: 0, drive: 0, crush: 0, dust: 0, crackle: 0, space: 0 }
const make = (p = {}, sr = 48000, seed = 1) => compile(code, { sr, seed, params: { ...plain, ...p } })
const run = (p, x, sr = 48000, seed = 1) => make(p, sr, seed).process([x, x], x.length)[0]
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence

test('all knobs at 0, or mix 0, is the input, 2 samples late as reported', () => {
  const x = M.noise(24000, { amp: 0.5 })
  for (const p of [{}, { dry_wet: 0, age: 80, wobble: 60, crush: 50, dust: 80, crackle: 90, space: 70, drive: 50 }]) run(p, x).forEach((v, i) => near(v, i < 2 ? 0 : x[i - 2], 1e-12))
  assert.equal(open('keepsake_m').doc.patcher.latency, 2)
})
test('wobble bends the pitch by 45 cents x (knob)^1.5 on the slow turn', () => {
  const sr = 12000, turns = 14, n = Math.round(turns / 0.55 * sr), hz = 500
  for (const wobble of [30, 100]) {
    const y = run({ wobble }, M.sine(hz, n + sr * 2, { sr, amp: 0.5 }), sr).subarray(sr * 2)
    // Pitch from the phase against a steady 500 Hz, one value every 5 periods.
    const step = sr / hz * 5, ph = []; for (let i = 0; i + step <= n; i += step) ph.push(M.tone(y.subarray(i, i + step), hz, { sr }).phase + 2 * Math.PI * hz * i / sr)
    const cents = []; for (let i = 1; i < ph.length; i++) { let d = ph[i] - ph[i - 1]; d -= 2 * Math.PI * Math.round(d / 2 / Math.PI); cents.push(1200 * Math.log2(1 + d / (2 * Math.PI * hz * step / sr))) }
    near(M.tone(Float64Array.from(cents), 0.55, { sr: sr / step }).amp, 45 * (wobble / 100) ** 1.5, 45 * (wobble / 100) ** 1.5 * 0.12, `wobble ${wobble}`)
  }
})
test('age closes in from both sides: 20 x 20^a Hz and 20000 x 0.14^a Hz', () => {
  for (const age of [30, 60, 100]) { const a = age / 100, ir = run({ age }, M.impulse(48000, 0.5)).map(v => v * 2), r = M.response(ir, [20 * 20 ** a, 1000, 20000 * 0.14 ** a]); near(r[0] - r[1], -3, 0.8, `low ${age}`); near(r[2] - r[1], -3, 0.8, `high ${age}`) }
})
test('age brings dropouts only when it is high', () => {
  const low = age => { const x = M.sine(800, 48000 * 5, { amp: 0.4 }), y = run({ age }, x), w = []; for (let i = 24000; i < y.length; i += 2400) w.push(M.rms(y, i, i + 2400)); w.sort((a, b) => a - b); return M.db(w[0] / w[w.length >> 1]) }
  assert.ok(low(15) > -0.3, `${low(15)}`); assert.ok(low(100) < -2, `${low(100)}`)
})
test('drive adds harmonics and keeps the level of a -12 dB tone', () => {
  const x = M.sine(300, 48000, { amp: 0.25 }), y = d => run({ drive: d }, x); assert.ok(M.thd(y(0), 300, { from: 24000 }) < 1e-6); assert.ok(M.thd(y(30), 300, { from: 24000 }) > 0.01); assert.ok(M.thd(y(100), 300, { from: 24000 }) > 0.12)
  for (const d of [30, 60, 100]) near(M.db(M.rms(y(d), 24000) / M.rms(x, 24000)), 0, 2, `drive ${d}`)
})
test('crush holds at 40000 x 0.0875^c Hz and rounds to 2^(13 - 10c) steps', () => {
  for (const crush of [50, 100]) {
    const c = crush / 100, y = run({ crush }, M.sine(110, 48000, { amp: 0.9 })); let changes = 0; for (let i = 1; i < y.length; i++) changes += y[i] !== y[i - 1]
    assert.ok(changes <= 40000 * 0.0875 ** c + 2); assert.ok(changes > 40000 * 0.0875 ** c * (crush < 100 ? 0.9 : 0.4), `${changes}`)
    const s = 2 ** (13 - 10 * c); for (let i = 4800; i < 9600; i++) { const u = Math.log(1 + 63 * Math.abs(y[i])) / Math.log(64) * s; near(u, Math.round(u), 1e-6) }
  }
})
test('hiss and crackle grow with their knobs, and stop when the music stops', () => {
  const x = M.concat(M.sine(50, 96000, { amp: 0.05 }), S(144000)), over = (p) => { const y = run(p, x), z = M.concat(y); let l = 0; for (let i = 0; i < z.length; i++) { const d = z[i] - (i > 1 ? x[i - 2] : 0); z[i] = d } return [M.db(M.rms(z, 24000, 96000)), M.peak(z, 230000)] }
  const h = [20, 40, 80].map(dust => over({ dust })); near(h[1][0] - h[0][0], 12, 0.3, 'twice the knob, four times the hiss'); near(h[2][0] - h[1][0], 12, 0.3)
  assert.ok(h[2][1] < 1e-4 && h[2][0] > -50, `${h[2]}`); assert.ok(over({ crackle: 80 })[0] > over({ crackle: 25 })[0] + 8); assert.ok(over({ crackle: 100 })[1] < 1e-3)
  assert.ok(M.rms(run({ dust: 80, quiet: 0 }, S(48000)), 24000) > 1e-3, 'Noise Gate off: it always runs')
})
test('crackle is as dense and as loud at every sample rate', () => {
  const at = sr => { let e = 0; for (const seed of [1, 2, 3]) e += M.rms(run({ crackle: 100, quiet: 0 }, S(sr * 3), sr, seed)) ** 2; return 10 * Math.log10(e) }
  near(at(96000), at(44100), 3)
})
test('space rings for about 0.9 s and then ends', () => {
  const y = run({ space: 100 }, M.impulse(48000 * 4, 1)); y[2] = 0; const e = (a, b) => M.db(M.rms(y, a, b)); near((e(4800, 9600) - e(24000, 28800)) / 0.4 * 0.9, 60, 18, 'dB per 0.9 s'); assert.ok(M.peak(y, 48000 * 3) < 1e-6)
})
test('tone tilts the worn sound', () => { const r = t => M.response(run({ tone: t }, M.impulse(24000)), [60, 15000]), a = r(100), b = r(-100); near(a[1] - a[0], 12, 1); near(b[1] - b[0], -12, 1.6) })
/** Largest step in the output when `change` happens at a crest of a 200 Hz tone, where a jump shows most. Counts the very first sample too. */
const jump = (d, change, ...ins) => { const n = ins[0].length, cut = n / 2 + 60, a = d.process(ins.map(c => c.subarray(0, cut)), cut)[0]; change(); return M.maxStep(M.concat(a, d.process(ins.map(c => c.subarray(cut)), n - cut)[0]), cut) }
test('no knob clicks when it jumps', () => {
  const x = M.sine(200, 48000, { amp: 0.4 }); for (const [k, v, most] of [['wobble', 100, 0.03], ['drive', 100, 0.05], ['age', 90, 0.03], ['space', 100, 0.04], ['tone', 100, 0.04], ['level', -20, 0.03], ['dry_wet', 0, 0.03]]) { const d = make({}), s = jump(d, () => d.set(k, v), x, x); assert.ok(s < most, `${k}: ${s}`) }
})
test('no DC, and left and right stay apart without Space', () => {
  near(M.mean(run({ drive: 100, crush: 40, age: 50 }, M.sine(100, 96000, { amp: 0.6 })), 48000), 0, 0.004); assert.equal(M.peak(make({ drive: 60, wobble: 50, crush: 30 }).process([M.noise(9600, { amp: 0.5 }), S(9600)], 9600)[1], 2400), 0)
})
test('the same sound at 44.1, 48 and 96 kHz', () => {
  const at = sr => { const y = run({ age: 50, drive: 60, tone: 30 }, M.sine(300, sr, { sr, amp: 0.4 }), sr, 1); return [1, 2, 3].map(h => M.db(M.tone(y, 300 * h, { sr, from: sr / 2 }).amp)) }
  const ref = at(48000); for (const sr of [44100, 96000]) at(sr).forEach((v, i) => near(v, ref[i], 0.6, `${sr}`))
})
test('every extreme stays finite and bounded', () => { const r = M.extremes(p => compile(code, { params: p }), { limit: 40, seconds: 0.25, corners: 12 }); assert.deepEqual(r.fail, []); console.log(`# worst peak ${r.worst.toFixed(1)}`) })
test('a NaN or infinite sample does not outlive itself', () => {
  for (const bad of [NaN, Infinity]) { const x = M.noise(24000, { amp: 0.3 }), p = { age: 50, wobble: 50, drive: 50, crush: 30, space: 60, dust: 30 }, d = make(p); x[100] = bad; d.process([x, x], 24000); x[100] = 0; d.process([x, x], 24000); d.process([x, x], 24000); const y = d.process([x, x], 24000); assert.ok(M.finite(...y)); assert.ok(M.peak(y[0]) < 1.5) }
})
test('the display follows the controls', () => { const p = new Patch('keepsake_m'); for (const [k, v] of [['age', 90], ['wobble', 90], ['drive', 90], ['crush', 70], ['dust', 90], ['crackle', 90], ['space', 90]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) } })
