import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('skew_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const plain = { shift: 100, direction: 0, beat: 0, time: 50, sync: 0, feedback: 0, low_cut: 20, high_cut: 18000, sway: 0, duck: 0, dry_wet: 100 }
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { ...plain, ...p } })
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence, SR = 48000
/** Level in dB of `hz` in the output, against a sine of `from` Hz at the input. */
const move = (from, list, p = {}, side = 0, sr = SR) => { const n = 2 * sr, x = M.sine(from, n, { sr, amp: 0.05 }), y = make(p, sr).process([x, x])[side]; return list.map(hz => M.db(M.tone(y, hz, { sr, from: sr }).amp / 0.05)) }

test('mix 0 is the input, untouched', () => { const x = M.noise(9600, { amp: 0.5 }), y = make({ dry_wet: 0, duck: 12, feedback: 80 }).process([x, x], 9600); y.slice(0, 2).forEach(c => c.forEach((v, i) => near(v, x[i], 1e-12))) })
test('Shift moves a tone by its hertz, and the other side stays 55 dB down, at every sample rate', () => {
  for (const [sr, hz, shift] of [[48000, 1000, 100], [44100, 1000, 100], [96000, 1000, 100], [48000, 200, 7], [48000, 5000, 1000]]) {
    const [up, image, kept] = move(hz, [hz + shift, hz - shift, hz], { shift }, 0, sr); near(up, 0, 0.8, `${hz} + ${shift} at ${sr}`); assert.ok(image < -55 && kept < -55, `image ${image}, unshifted ${kept}`)
  }
})
test('Direction: up, down, apart, both', () => {
  const at = (direction, side) => move(1000, [900, 1100], { direction }, side)
  for (const [d, side, way] of [[0, 0, 1], [0, 1, 1], [1, 0, 0], [1, 1, 0], [2, 0, 1], [2, 1, 0]]) { const l = at(d, side); near(l[way], 0, 0.3, `direction ${d} side ${side}`); assert.ok(l[1 - way] < -55) }
  const both = at(3, 0); near(both[0], -3, 0.3); near(both[1], -3, 0.3)
})
test('with Shift at 0 only a delay is left', () => {
  const n = 9600, y = make({ shift: 0, time: 100 }).process([M.impulse(n, 0.1), S(n)], n)[0].map(v => v * 10); for (const f of [100, 440, 2000, 8000]) near(M.response(y, [f])[0], -10 * Math.log10(1 + (20 / f) ** 2), f > 5000 ? 1.2 : 0.15, `${f} Hz`)
})
test('repeats come at the set time, each shifted once more and lower by Feedback', () => {
  for (const sr of [44100, 48000, 96000]) {
    const n = 2 * sr, burst = M.concat(M.sine(1000, 0.1 * sr, { sr, amp: 0.05 }), S(n - 0.1 * sr)), y = make({ time: 300, feedback: 50, shift: 60 }, sr).process([burst, S(n)])[0], start = y.findIndex(v => Math.abs(v) > 0.02); near(start / sr * 1000, 300, 1, `${sr}`)
    for (const k of [1, 2, 3]) { const from = Math.round((0.3 * k + 0.01) * sr), to = from + Math.round(0.08 * sr), best = [0, 1, 2, 3, 4].map(j => M.tone(y, 1000 + 60 * j, { sr, from, to }).amp); assert.equal(best.indexOf(Math.max(...best)), k, `repeat ${k}`); near(M.db(best[k] / 0.05), -6.02 * (k - 1), 0.5, `level of repeat ${k}`) }
  }
})
test('Beat and Sync follow the tempo through the whole patch', () => {
  const p = new Patch('skew_m', { tempo: 120 }); for (const [k, v] of Object.entries(plain)) p.set(k, v)
  // 1/4 at 120 BPM is 2 turns a second, at 60 BPM one. 1/16 at 120 is 8. 4 bars at 120 is 0.125.
  const turns = () => { const x = M.sine(500, SR * 9, { amp: 0.1 }), y = p.process([x, x])[0]; return [0.125, 1, 2, 8].map(f => [f, M.tone(y, 500 + f, { from: SR }).amp]).sort((a, b) => b[1] - a[1])[0][0] }
  p.set('Beat', 5); assert.equal(turns(), 2); p.setTempo(60); assert.equal(turns(), 1); p.setTempo(120); p.set('Beat', 7); assert.equal(turns(), 8); p.set('Beat', 1); assert.equal(turns(), 0.125)
  p.set('Beat', 0); p.set('Shift Hz', 0); p.set('Sync', 9); p.process([S(SR * 2), S(SR * 2)]); const y = p.process([M.impulse(SR, 0.1), M.impulse(SR, 0.1)])[0]; near(y.findIndex(v => Math.abs(v) > 0.02) / 48, 500, 1, '1/4 at 120')
})
test('short times make a comb whose peaks glide', () => {
  // The loop resonates where delay and shift agree. With 5 ms the peaks are 200 Hz apart, and a shift of 2 Hz slides them by one gap in 0.5 s,
  // so a steady tone swells twice a second.
  const n = SR * 4, x = M.sine(1000, n, { amp: 0.02 }), y = make({ time: 5, shift: 2, feedback: 90 }).process([x, x])[0], e = Float64Array.from({ length: 300 }, (_, i) => M.rms(y, SR + i * 480, SR + (i + 1) * 480)), mean = M.mean(e).valueOf(), at = hz => M.tone(e.map(v => v - mean), hz, { sr: 100 }).amp
  assert.ok(at(2) > 3 * at(1.3) && at(2) > 3 * at(3.1) && at(2) > 0.15 * mean, `${at(1.3)} ${at(2)} ${at(3.1)}`)
})
test('cuts are 3 dB down at their frequency', () => { near(move(400, [401], { shift: 1, low_cut: 400 })[0], -3, 0.3); near(move(2000, [2001], { shift: 1, high_cut: 2000 })[0], -3, 0.6) })
test('Sway swells the shift and only then', () => {
  const n = SR * 8, x = M.sine(1000, n, { amp: 0.05 }), run = sway => { const y = make({ sway, shift: 50 }).process([x, x])[0], f = t => { let best = 0, hz = 0; for (let k = 995; k < 1110; k++) { const a = M.tone(y, k, { from: Math.round(t * SR), to: Math.round(t * SR) + 9600 }).amp; if (a > best) { best = a; hz = k } } return hz }; return [f(1.9), f(5.9)] }
  const [a, b] = run(0); near(a, 1050, 1); near(b, 1050, 1); const [c, d] = run(80); near(c, 1090, 2); near(d, 1010, 2)
})
test('ducking lowers the repeats by the set amount while the input is loud', () => {
  const x = M.concat(M.sine(1000, SR, { amp: 0.7 }), S(SR)), run = duck => make({ duck, feedback: 90, time: 200 }).process([x, x])[0], a = run(0), b = run(12); near(M.db(M.rms(a, 0.6 * SR, 0.9 * SR) / M.rms(b, 0.6 * SR, 0.9 * SR)), 12, 0.2); near(M.db(M.rms(a, 1.7 * SR, 1.9 * SR) / M.rms(b, 1.7 * SR, 1.9 * SR)), 0, 0.1)
})
test('Feedback 100 stays bounded for ten seconds of loud input, and quiet input stays clean', () => {
  const n = SR * 10, x = M.noise(n), y = make({ feedback: 100, time: 40, shift: 3 }).process([x, x])[0]; assert.ok(M.peak(y) < 6.5, `${M.peak(y)}`)
  const z = make({ shift: 0 }).process([M.sine(1000, SR, { amp: 0.1 }), S(SR)])[0]; assert.ok(M.thd(z, 1000, { from: SR / 2 }) < 0.002)
})
test('no DC', () => { const n = SR * 4, x = M.noise(n).map(v => 0.3 + 0.2 * v); for (const shift of [0, 5]) near(M.mean(make({ shift, feedback: 90 }).process([x, x])[0], SR * 2, SR * 4), 0, 3e-3) })
test('the tail ends', () => { const n = SR * 10, y = compile(code, {}).process([M.concat(M.noise(SR, { amp: 0.5 }), S(n - SR)), S(n)])[0]; assert.ok(M.peak(y, SR * 9) < 1e-5) })
test('jumps of any control do not click', () => {
  // The jump comes at the crest of the wave, where a click would be largest.
  const n = SR / 2, wave = M.sine(200, 4 * n + 60, { amp: 0.2 }), x = wave.subarray(0, n + 60), [y, z, e] = [1, 2, 3].map(i => wave.subarray(i * n + 60, (i + 1) * n + 60)), base = { ...plain, feedback: 40, shift: 5 }
  for (const [k, v] of [['shift', 60], ['direction', 1], ['direction', 3], ['beat', 4], ['time', 56.7], ['feedback', 95], ['low_cut', 1500], ['high_cut', 600], ['sway', 100], ['duck', 36], ['dry_wet', 0], ['level', -20]]) {
    const d = compile(code, { params: base }); d.process([x, x]); const old = d.process([y, y])[0], ref = M.maxStep(old), now = (d.set(k, v), d.process([z, z])[0]), s = Math.max(M.maxStep(now), Math.abs(now[0] - old.at(-1))), after = M.maxStep(d.process([e, e])[0]); assert.ok(s < 1.6 * Math.max(ref, after), `${k}: ${s} against ${ref} before and ${after} after`)
  }
})
test('every extreme stays finite and bounded', () => { const r = M.extremes(p => compile(code, { params: p }), { limit: 30, seconds: 0.25, corners: 16 }); assert.deepEqual(r.fail, []); assert.ok(r.worst < 30, `worst ${r.worst}`) })
test('a NaN or infinite sample at the input does not outlive itself', () => {
  for (const bad of [NaN, Infinity]) { const x = M.noise(4800, { amp: 0.3 }), d = make({ feedback: 90, duck: 12, dry_wet: 50 }); x[100] = bad; d.process([x, x]); const y = d.process([S(4800).fill(0.1), S(4800)]); assert.ok(M.finite(y[0], y[1]), `after ${bad}`) }
})
test('the display follows the controls and the meters', () => {
  const p = new Patch('skew_m'), a = p.hero.paint(), x = M.sine(500, SR, { amp: 0.9 }); p.set('direction', 0); assert.notEqual(p.hero.paint(), a); p.set('Shift Hz', 80); assert.match(p.hero.paint(), /80 Hz/); p.process([x, x]); near(p.hero.g.M.duck, 6, 0.1); assert.match(p.hero.paint(), /ducking 6 dB/); assert.ok(p.hero.g.M.echo > 0.1)
})
