import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('ebb').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const plain = { sync: 0, wobble: 0, duck: 0, drive: 0, bounce: 0, low_cut: 20, high_cut: 20000, dry_wet: 100, feedback: 0 }
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { ...plain, ...p } })
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const at = y => { let k = 0; y.forEach((v, i) => { if (Math.abs(v) > Math.abs(y[k])) k = i }); return k }
const S = M.silence

test('the frozen Gen code avoids the delay compile failure and ambiguous out name', () => {
  // The offline model accepts both constructs even when the host fails.
  const dsp = code.replace(/\/\/[^\n]*/g, '')
  assert.doesNotMatch(dsp, /\bDelay\s+\w+\s*\(/)
  assert.doesNotMatch(dsp, /\bout\b/)
})
test('fully wet echoes stay separate and equally loud on both sides across the ring wrap', () => {
  const sr = 44100, n = 6000, delay = 100.5, offset = 217
  const left = M.impulse(n, 0.1), right = S(n)
  right[offset] = 0.1
  const effect = () => make({ time: delay, level: -6 }, sr)
  const first = effect().process([left, right])
  const wrapped = effect(), pad = S(5 * sr - 96)
  wrapped.process([pad, pad])
  const [l, r] = wrapped.process([left, right])
  near(at(l), delay * sr / 1000, 1)
  assert.equal(at(r), at(l) + offset)
  assert.ok(M.peak(l) > 0.02 && M.peak(r) > 0.02)
  for (let i = 0; i < n; i++) {
    near(l[i], first[0][i], 1e-10)
    near(r[i], first[1][i], 1e-10)
    near(r[i], i < offset ? 0 : l[i - offset], 1e-10)
  }
})
test('mix 0 is the input, untouched', () => {
  const x = M.noise(9600, { amp: 0.5 }), y = make({ dry_wet: 0, feedback: 60, drive: 80 }).process([x, x], 9600)
  y.slice(0, 2).forEach(c => c.forEach((v, i) => near(v, x[i], 1e-12)))
})
test('the echo lands at the set time, at every sample rate', () => {
  for (const sr of [44100, 48000, 96000]) { const n = sr, y = make({ time: 250 }, sr).process([M.impulse(n, 0.1), S(n)], n)[0]; near(at(y) / sr * 1000, 250, 0.05, `${sr}`) }
})
test('sync follows Live through the whole patch, and Free ignores tempo', () => {
  const p = new Patch('ebb', { tempo: 120 }), first = () => { const n = 72000; p.process([S(48000 * 10), S(48000 * 10)]); const y = p.process([M.impulse(n, 0.1), M.impulse(n, 0.1)])[0]; return at(y) / 48 }
  for (const [k, v] of Object.entries(plain)) p.set(k, v)
  p.set('Sync', 6); near(first(), 250, 1, '1/8 at 120'); p.set('Sync', 7); near(first(), 375, 1, 'dotted 1/8')
  p.setTempo(60); near(first(), 750, 1, 'dotted 1/8 at 60'); p.set('Sync', 0); p.set('Delay Time ms', 100); near(first(), 100, 1, 'free')
})
test('each repeat is the feedback times the one before', () => {
  const n = 96000, y = make({ time: 200, feedback: 50, high_cut: 20000 }).process([M.concat(M.sine(1000, 4800, { amp: 0.01 }), S(n - 4800)), S(n)], n)[0]
  const e = k => M.rms(y, 9600 * k + 500, 9600 * k + 4300); near(e(2) / e(1), 0.5, 0.01); near(e(4) / e(3), 0.5, 0.01)
})
test('cuts are 3 dB down at their frequency', () => {
  const ir = p => make({ time: 100, ...p }).process([M.impulse(48000, 0.01), S(48000)], 48000)[0].map(v => v * 100)
  near(M.response(ir({ low_cut: 500 }), [500])[0], -3, 0.4); near(M.response(ir({ high_cut: 2000 }), [2000])[0], -3, 0.6); near(M.response(ir({}), [1000])[0], 0, 0.1)
})
test('bounce 100 alternates left and right', () => {
  const n = 48000, [l, r] = make({ time: 100, feedback: 80, bounce: 100 }).process([M.impulse(n, 0.2), M.impulse(n, 0.2)], n), e = (y, k) => M.peak(y, 4800 * k - 50, 4800 * k + 300)
  assert.ok(e(l, 1) > 100 * e(r, 1)); assert.ok(e(r, 2) > 100 * e(l, 2)); assert.ok(e(l, 3) > 100 * e(r, 3))
})
test('ducking lowers the echoes by the set amount while the input is loud, and they recover', () => {
  const sr = 48000, loud = M.sine(1000, sr * 2, { amp: 0.7 }), x = M.concat(loud, S(sr * 2)), level = duck => { const y = make({ time: 300, feedback: 90, duck, recover: 200 }).process([x, x], x.length)[0]; return [M.rms(y, sr * 1.5, sr * 1.9), M.rms(y, sr * 3.4, sr * 3.8)] }
  const [a, b] = level(0), [c, d] = level(12); near(M.db(a / c), 12, 0.3, 'while playing'); near(M.db(b / d), 0, 0.1, 'after')
})
test('drive adds harmonics but little aliasing, and keeps the level of a -12 dB tone', () => {
  const n = 96000, run = (drive, hz, amp) => make({ time: 50, drive }).process([M.sine(hz, n, { amp }), S(n)], n)[0]
  assert.ok(M.thd(run(0, 1000, 0.25), 1000, { from: 48000 }) < 0.01); assert.ok(M.thd(run(100, 1000, 0.25), 1000, { from: 48000 }) > 0.05)
  near(M.db(M.rms(run(100, 1000, 0.25), 48000) / M.rms(run(0, 1000, 0.25), 48000)), 0, 1.5)
  // 7 kHz at full drive: its 5th harmonic, 35 kHz, folds to 13 kHz. The same curve without antialiasing is the reference.
  const naive = compile('out1 = tanh(6 * in1 + 0.25);').process([M.sine(7000, n, { amp: 0.7 })], n)[0], y = run(100, 7000, 0.7), fold = x => M.db(M.tone(x, 13000, { from: 48000 }).amp / M.tone(x, 7000, { from: 48000 }).amp)
  assert.ok(fold(y) < fold(naive) - 4, `${fold(y)} against ${fold(naive)}`)
})
test('no DC builds up, even with full drive and feedback', () => { const n = 480000, y = make({ drive: 100, feedback: 100, time: 60 }).process([M.concat(M.noise(48000, { amp: 0.5 }), S(n - 48000)), S(n)], n)[0]; near(M.mean(y, n - 48000), 0, 0.01) })
test('feedback above 100 grows to a steady level and stays there', () => {
  const n = 48000 * 20, y = make({ feedback: 110, time: 120, high_cut: 6000 }).process([M.impulse(n, 0.5), S(n)], n)[0]
  const a = M.rms(y, n - 96000, n - 48000), b = M.rms(y, n - 48000); assert.ok(a > 0.02 && a < 2, `level ${a}`); near(M.db(a / b), 0, 1)
})
test('the tail dies away at normal settings', () => { const n = 48000 * 12, y = make({ feedback: 45, time: 380 }).process([M.impulse(n), S(n)], n)[0]; const t = M.tail(y); assert.ok(t > 1 && t < 5, `${t} s`); assert.ok(M.peak(y, n - 4800) < 1e-6) })
test('moving Delay Time glides instead of clicking', () => {
  const d = make({ time: 100 }), x = M.sine(200, 24000, { amp: 0.5 }), was = d.process([x, x], 24000)[0]; d.set('time', 402.5); const step = M.seam(was, d.process([x, x], 24000)[0])
  assert.ok(step < 0.06, `largest step ${step}`)
})
test('every extreme stays finite and bounded', () => { const r = M.extremes(p => compile(code, { params: p }), { limit: 30 }); assert.deepEqual(r.fail, []); assert.ok(r.worst < 20, `worst ${r.worst}`) })
test('a NaN or infinite sample at the input does not outlive itself', () => {
  for (const bad of [NaN, Infinity]) { const x = M.noise(48000, { amp: 0.3 }), d = make({ feedback: 90, duck: 12, dry_wet: 50 }); x[100] = bad; d.process([x, x], 48000); const y = d.process([x.fill(0.1), x], 48000); assert.ok(M.finite(y[0], y[1]), `after ${bad}`) }
})
test('the display follows the controls and the meters', () => {
  const p = new Patch('ebb'); const a = p.hero.paint(); p.set('feedback', 90); assert.notEqual(p.hero.paint(), a)
  p.process([M.sine(500, 48000, { amp: 0.9 }), M.sine(500, 48000, { amp: 0.9 })]); assert.ok(p.hero.g.M.duck > 7, 'ducking meter'); assert.match(p.hero.paint(), /ducking 9 dB/)
})
