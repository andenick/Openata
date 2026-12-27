// The shared GenExpr library against closed forms.
import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { compile } from './genexpr.mjs'
import * as M from './measure.mjs'

const lib = fs.readFileSync(new URL('../builder/lib.genexpr', import.meta.url), 'utf8')
const go = (body, ins, n = ins[0].length, sr = 48000) => compile(lib + body, { sr, strict: false }).process(ins, n)
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b}`)
const ir = (body, sr) => go(body, [M.impulse(65536)], 65536, sr)[0]

test('lowpass and highpass: 3 dB down at the corner, 6 dB per octave', () => {
  for (const sr of [44100, 96000]) { const l = M.response(ir('out1 = lowpass(in1, 500);', sr), [20, 500, 4000], sr), h = M.response(ir('out1 = highpass(in1, 500);', sr), [500, 62.5], sr); near(l[0], 0, 0.02); near(l[1], -3.01, 0.2); near(l[2], -18.1, 0.6); near(h[0], -3.01, 0.35); near(h[1], -18.1, 0.6) }
})
test('svf equals the bilinear second-order low, band and high pass', () => {
  const sr = 48000, f0 = 2000, q = 2, y = go('l, b, h = svf(in1, 2000, 2);\nout1 = l;\nout2 = b;\nout3 = h;', [M.impulse(65536)]), g = Math.tan(Math.PI * f0 / sr)
  for (const f of [100, 1000, 2000, 5000, 15000]) {
    const w = Math.tan(Math.PI * f / sr) / g, den = Math.hypot(1 - w * w, w / q); near(M.response(y[0], [f])[0], M.db(1 / den), 0.01, `low ${f}`); near(M.response(y[1], [f])[0], M.db(w / den), 0.01, `band ${f}`); near(M.response(y[2], [f])[0], M.db(w * w / den), 0.01, `high ${f}`)
  }
})
test('smooth starts at its input and then covers 63% in the set time', () => { const x = new Float64Array(9600).fill(1).fill(3, 4800), y = go('out1 = smooth(in1, 10);', [x])[0]; near(y[0], 1, 1e-12); near(y[4800 + 479], 1 + 2 * (1 - Math.exp(-1)), 0.003) })
test('follow rises and falls with its own time constants', () => { const x = new Float64Array(48000).fill(1, 0, 24000), y = go('out1 = follow(in1, 10, 100);', [x])[0]; near(y[479], 1 - Math.exp(-1), 0.002); near(y[24000 + 4799] / y[23999], Math.exp(-1), 0.002) })
test('nodc removes an offset and keeps bass', () => { const x = M.sine(50, 96000).map(v => v + 1), y = go('out1 = nodc(in1);', [x])[0]; near(M.mean(y, 48000), 0, 0.001); near(M.tone(y, 50, { from: 48000 }).amp, 1, 0.01) })
test('blend is equal power', () => { const x = [new Float64Array([0, 0.25, 0.5, 1])], a = go('out1 = blend(1, 0, in1);\nout2 = blend(0, 1, in1);', x); a[0].forEach((v, i) => near(v * v + a[1][i] ** 2, 1, 1e-12)) })
test('soften is tanh for slow signals, exact for quiet ones, and never exceeds 1.001', () => {
  const x = M.sine(20, 48000, { amp: 4 }), y = go('out1 = soften(in1);', [x])[0]; for (let i = 1; i < x.length; i += 97) near(y[i], Math.tanh(x[i]), 0.02); assert.ok(M.peak(y) <= 1.001)
  const q = M.sine(9000, 4800, { amp: 0.001 }); go('out1 = soften(in1);', [q])[0].forEach((v, i) => near(v, q[i], 1e-8))
  assert.ok(M.finite(go('out1 = soften(in1);', [M.noise(48000, { amp: 1000 })])[0]))
})
