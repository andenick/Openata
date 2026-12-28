import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('spiral_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const plain = { sync: 0, motion: 2, sweep: 0, feedback: 0, spread: 0, centre: 1000, notches: 2, dry_wet: 100, env: 0 }
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { ...plain, ...p } })
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence
/** Impulse response after the start-up fade. Standing still, the device is linear. */
const ir = (p, sr = 48000, side = 0) => { const x = S(sr / 2); x[1000] = 1; return make(p, sr).process([x, x], x.length)[side].subarray(1000) }
/** Lowest point of the response near hz, to a hundredth of a semitone. */
const dip = (r, hz, sr = 48000) => { let best = hz, low = 1e9; for (let span = 0.12, k = 0; k < 6; k++, span /= 6) { const f = Array.from({ length: 13 }, (_, i) => best * (1 + span * (i - 6) / 6)), g = M.response(r, f, sr); g.forEach((v, i) => { if (v < low) { low = v; best = f[i] } }) } return [best, low] }

test('mix 0 is the input, untouched, in every motion', () => { const x = M.noise(24000, { amp: 0.5 }); for (const motion of [0, 1, 2]) make({ motion, dry_wet: 0, feedback: 80, sweep: 2 }).process([x, x], 24000).slice(0, 2).forEach(c => c.forEach((v, i) => near(v, x[i], 1e-12))) })
test('each notch sits at centre x tan((2m + 1) pi / 4n), and is over 40 dB deep, at any feedback', () => {
  // n notches are 2n stages; stage phase is -2 atan(f / centre). The frequency axis is warped by the bilinear transform, so theory is too.
  const warp = (f, sr) => sr / Math.PI * Math.atan(f * Math.tan(Math.PI * 1000 / sr))
  for (const sr of [44100, 48000, 96000]) for (const [notches, feedback] of [[1, 0], [2, 0], [2, 80], [4, -80]]) { const r = ir({ notches, feedback }, sr); for (let m = 0; m < notches; m++) { const want = warp(Math.tan((2 * m + 1) * Math.PI / 4 / notches), sr); if (want > 15000) continue; const [f, g] = dip(r, want, sr); near(f / want, 1, 0.003, `${sr}, ${notches} notches, number ${m}`); assert.ok(g < -40, `${g} dB`) } }
})
test('feedback raises the peaks to 2 / (1 - fb), scaled by sqrt((1 - fb) / 2)', () => { for (const feedback of [0, 50, 90, -60]) { const fb = feedback / 100; near(M.response(ir({ feedback }), [1000])[0], M.db(2 / (1 - fb) * Math.sqrt((1 - fb) / 2)), 0.05, `${feedback}`) } })
test('a broad sound keeps its level at any feedback', () => { const x = M.noise(96000, { amp: 0.3 }); for (const motion of [0, 1]) for (const feedback of [-90, 0, 90]) near(M.db(M.rms(make({ motion, feedback, pace: 1, notches: 6 }).process([x, x], 96000)[0], 9600) / M.rms(x, 9600)), 0, 0.8) })
test('Rise climbs and Fall sinks without end: each second the notches move on by Rate places', () => {
  // The phase of the chain at a moment, read from a tone at the centre: it must grow or fall evenly, turn after turn.
  for (const [motion, sign] of [[0, 1], [1, -1]]) {
    const rate = 2, n = 48000 * 2, x = M.sine(1000, n, { amp: 0.2 }), y = make({ motion, pace: rate }).process([x, x], n)[0]
    const level = k => M.db(M.rms(y, 9600 + k * 480, 9600 + k * 480 + 480) / 0.2 * Math.SQRT2); const deep = []; for (let k = 1; k < 179; k++) if (level(k) < level(k - 1) && level(k) <= level(k + 1) && level(k) < -10) deep.push(k)
    assert.equal(deep.length, 4, 'two notches a second pass 1 kHz'); for (let i = 1; i < 4; i++) near(deep[i] - deep[i - 1], 50, 1.1)
    // Which way: a tone just above is met later when rising.
    const at = hz => { const z = M.sine(hz, n, { amp: 0.2 }), w = make({ motion, pace: rate }).process([z, z], n)[0]; let b = 0, v = 9; for (let k = 0; k < 50; k++) { const l = M.rms(w, 24000 + k * 480, 24480 + k * 480); if (l < v) { v = l; b = k } } return b }
    let d = at(1250) - at(1000); d -= 50 * Math.round(d / 50); assert.ok(d * sign > 2, `${motion}: ${d}`)
  }
})
test('the pair stays a quarter turn apart: no trace of the opposite rotation above -50 dB', () => {
  for (const sr of [44100, 48000, 96000]) for (const hz of [60, 1000, 12000]) { const n = sr * 2, x = M.sine(hz, n, { sr, amp: 0.5 }), y = make({ motion: 0, pace: 8, notches: 1 }, sr).process([x, x], n)[0], at = f => M.tone(y, f, { sr, from: sr }).amp; assert.ok(M.db(at(hz + 8) / at(hz - 8)) < -50 || M.db(at(hz - 8) / at(hz + 8)) < -50, `${sr}, ${hz} Hz`) }
})
test('sweep moves the notches by the set octaves', () => {
  // One notch at the centre: a tone 1 octave above meets it twice per turn if Sweep is 1.5, never if it is 0.5.
  const n = 96000, x = M.sine(2000, n, { amp: 0.2 }), low = sweep => { const y = make({ sweep, notches: 1, pace: 1 }).process([x, x], n)[0]; let c = 0, was = 0; for (let k = 0; k < 200; k++) { const now = M.rms(y, k * 480, k * 480 + 480) < 0.03; c += now && !was; was = now } return c }
  assert.equal(low(1.5), 4); assert.equal(low(0.5), 0)
})
test('sync follows the tempo through the whole patch', () => {
  const p = new Patch('spiral_m', { tempo: 120 }); p.set('sync', 2); const speed = () => { p.process([S(24000), S(24000)]); const a = p.dsp.process([S(1), S(1)], 1)[2][0], b = p.dsp.process([S(4800), S(4800)], 4800)[2][4799]; return ((b - a) % 1 + 1) % 1 * 10 }
  near(speed(), 1, 0.01, '1/2 at 120 is one turn a second'); p.setTempo(60); near(speed(), 0.5, 0.01); p.set('sync', 0); p.set('Rate Hz', 3); near(speed(), 3, 0.01)
})
test('spread turns the right side ahead, 100 % is half a turn', () => {
  const x = M.sine(1000, 96000, { amp: 0.2 }), [l, r] = make({ motion: 0, pace: 1, spread: 100 }).process([x, x], 96000), at = y => { let b = 0, v = 9; for (let k = 0; k < 100; k++) { const a = M.rms(y, 48000 + k * 480, 48480 + k * 480); if (a < v) { v = a; b = k } } return b }
  near(Math.abs(at(l) - at(r)), 50, 1.5); const [a, b] = make({ motion: 0, spread: 0 }).process([x, x], 96000); a.forEach((v, i) => assert.ok(v === b[i]))
})
test('Follow moves the centre with the level: three octaves at full level', () => { const x = M.sine(2000, 24000), d = make({ env: 100, centre: 500 }); near(d.process([x, x], 24000)[3][23999] - Math.log2(500), 3, 0.1); near(make({ env: -50, centre: 2000 }).process([x, x], 24000)[3][23999] - Math.log2(2000), -1.5, 0.05) })
/** Largest step in the output when `change` happens. Tried a quarter period of 200 Hz apart, because the all-passes move the crest. Counts the very first sample too. */
const jump = (fresh, change, ...ins) => Math.max(...[0, 60].map(late => { const d = fresh(), n = ins[0].length, cut = n / 2 + late, a = d.process(ins.map(c => c.subarray(0, cut)), cut)[0]; change(d); return M.maxStep(M.concat(a, d.process(ins.map(c => c.subarray(cut)), n - cut)[0]), cut) }))
test('changing Motion, Notches or a knob does not click', () => {
  const x = M.sine(200, 24000, { amp: 0.4 }); for (const [k, v] of [['motion', 0], ['notches', 11], ['notches', 1], ['centre', 4000], ['feedback', 85], ['dry_wet', 0], ['spread', 100], ['sweep', 3], ['level', -20]]) { const s = jump(() => make({ notches: 5, feedback: 30 }), d => d.set(k, v), x, x); assert.ok(s < 0.045, `${k}: ${s}`) }
})
test('every extreme stays finite and bounded', () => { const r = M.extremes(p => compile(code, { params: p }), { limit: 24, seconds: 0.1, corners: 10 }); assert.deepEqual(r.fail, []); console.log(`# worst peak ${r.worst.toFixed(1)}`) })
test('the tail ends, no DC appears, sides do not leak', () => {
  const y = make({ motion: 0, feedback: 90, notches: 12 }).process([M.concat(M.noise(24000), S(72000)), S(96000)], 96000); assert.ok(M.peak(y[0], 72000) < 1e-5, `${M.peak(y[0], 72000)}`); assert.equal(M.peak(y[1]), 0)
  const x = M.sine(100, 96000, { amp: 0.6 }); near(M.mean(make({ motion: 0, feedback: 60 }).process([x, x], 96000)[0], 48000), 0, 0.002)
})
test('a NaN or infinite sample does not outlive itself', () => { for (const bad of [NaN, Infinity]) { const x = M.noise(24000, { amp: 0.3 }), d = make({ motion: 0, feedback: 90, env: 80 }); x[2000] = bad; d.process([x, x], 24000); x[2000] = 0; d.process([x, x], 24000); const y = d.process([x, x], 24000); assert.ok(M.finite(...y)); assert.ok(M.peak(y[0]) < 3) } })
test('the display draws the response that is measured', () => {
  const p = new Patch('spiral_m'); for (const [k, v] of Object.entries(plain)) p.set(k, v); p.set('feedback', 60); p.set('notches', 3); const f = [100, 300, 700, 1300, 2500, 6000], r = M.response(ir({ feedback: 60, notches: 3 }), f)
  f.forEach((hz, i) => near(M.db(p.hero.g.gain(hz, 0)), r[i], hz > 5000 ? 1 : 0.3, `${hz} Hz`)); const a = p.hero.paint(); p.set('motion', 0); assert.notEqual(p.hero.paint(), a)
})
