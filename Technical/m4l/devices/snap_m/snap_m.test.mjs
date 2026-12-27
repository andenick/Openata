import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('snap_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const plain = { attack: 0, sustain: 0, ceiling: 0, focus: 0 }
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { ...plain, ...p } })
const run = (p, x, sr = 48000) => make(p, sr).process([x, x], x.length)[0]
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence, HIT = 24000
/** A tone that starts at 0.5 s and dies away with the time constant `fade` in ms. */
const hit = (hz, amp, fade, sr = 48000, n = sr * 1.5) => Float64Array.from({ length: n }, (_, i) => i < sr / 2 ? 0 : amp * Math.exp(-(i - sr / 2) / sr * 1000 / fade) * Math.sin(2 * Math.PI * hz * (i - sr / 2) / sr))
/** Gain in dB between two times in ms after the hit. */
const gain = (y, x, a, b, sr = 48000) => { const at = t => Math.round(sr / 2 + t * sr / 1000); return M.db(M.rms(y, at(a), at(b)) / M.rms(x, at(a), at(b))) }

test('attack and sustain at 0, or mix 0, is the input, untouched', () => { const x = M.noise(24000, { amp: 0.95 }); for (const p of [{}, { dry_wet: 0, attack: 18, sustain: -18, ceiling: -12 }]) run(p, x).forEach((v, i) => near(v, x[i], 1e-12)) })
test('attack moves the hit by its number of dB, and nothing after it', () => {
  const x = hit(2000, 0.3, 1e6); for (const attack of [-18, -6, 12, 18]) { const y = run({ attack }, x); near(gain(y, x, 3, 8), attack, 0.4, `hit ${attack}`); near(gain(y, x, 120, 400), 0, 0.15, `after ${attack}`) }
})
test('hit length: the lift has halved after the set time', () => {
  // A one-pole envelope is 4 dB under its target after one time constant; the rule (d - 1) / 7 then gives 0.43.
  for (const length of [10, 40, 120]) { const x = hit(4000, 0.3, 1e6), y = run({ attack: 10, hit_ms: length }, x); near(gain(y, x, length - 1, length + 1), 4.3, 1.1, `${length} ms`) }
})
test('the same at any level: -6 and -46 dB give the same gain', () => { const [a, b] = [0.5, 0.005].map(amp => { const x = hit(1500, amp, 90), y = run({ attack: 12, sustain: 9 }, x); return [gain(y, x, 1, 6), gain(y, x, 60, 90), gain(y, x, 150, 200)] }); a.forEach((v, i) => near(v, b[i], 0.4)) })
test('sustain moves the end of a sound by its number of dB, and leaves the hit and steady tones', () => {
  const x = hit(2000, 0.5, 60); for (const sustain of [-18, -8, 12]) { const y = run({ sustain }, x); near(gain(y, x, 1, 10), 0, 0.3, 'the hit'); near(gain(y, x, 180, 220), sustain, 0.8, `the end ${sustain}`) }
  const z = M.sine(300, 72000, { amp: 0.4 }), y = run({ sustain: 18, attack: 18 }, z); near(M.db(M.rms(y, 48000) / M.rms(z, 48000)), 0, 0.1, 'a steady tone')
})
test('tail time sets how long sustain compares', () => { const x = hit(2000, 0.5, 200), at = tail => { const y = run({ sustain: 12, tail }, x); return gain(y, x, 200, 260) }; assert.ok(at(1500) > at(100) + 3, `${at(1500)} ${at(100)}`) })
test('steady bass stays clean', () => { const x = M.sine(50, 96000, { amp: 0.5 }), y = run({ attack: 18, sustain: 18 }, x), t = M.thd(y, 50, { from: 48000 }); console.log(`# distortion of a 50 Hz tone at full settings: ${(100 * t).toFixed(2)} %`); assert.ok(t < 0.01) })
test('focus chooses bass or treble, and a kick does not move the hats', () => {
  // The bass side falls by 6 dB per octave above Split, so a little of 5 kHz still belongs to it.
  const g = (hz, focus) => { const x = hit(hz, 0.4, 1e6); return gain(run({ attack: 12, focus, hit_ms: 60 }, x), x, 5, 25) }
  near(g(60, -100), 12, 1.2); near(g(5000, -100), 0, 0.8); near(g(5000, 100), 12, 0.5); near(g(60, 100), 0, 1.6); near(g(5000, -50), 6, 0.8)
  const hats = M.sine(9000, 72000, { amp: 0.1 }), kick = hit(50, 0.6, 1e6), both = hats.map((v, i) => v + kick[i]), y = run({ attack: 12 }, both); near(M.db(M.tone(y, 9000, { from: 24200, to: 26000 }).amp / M.tone(both, 9000, { from: 24200, to: 26000 }).amp), 0, 1.6)
})
test('listen: hit and body add up to the input', () => {
  const x = M.noise(48000, { amp: 0.5 }).map((v, i) => v * Math.exp(-(i % 12000) / 2000)), a = run({ listen: 1, attack: 12, ceiling: -6 }, x), b = run({ listen: 2, attack: 12, ceiling: -6 }, x); for (let i = 0; i < 48000; i++) near(a[i] + b[i], x[i], 1e-12)
  const z = hit(2000, 0.5, 1e6), h = run({ listen: 1 }, z), r = run({ listen: 2 }, z); assert.ok(gain(h, z, 1, 6) > -0.5); assert.ok(gain(h, z, 200, 400) < -40); assert.ok(gain(r, z, 200, 400) > -0.1)
})
test('clip holds peaks at its level, leaves quieter sound alone, and aliases less than a bare clip', () => {
  const x = M.sine(100, 48000, { amp: 1 }); for (const ceiling of [-3, -12]) { const p = M.db(M.peak(run({ ceiling }, x), 24000)); near(p, ceiling, 0.1) }
  assert.ok(M.peak(run({ ceiling: -12 }, M.noise(24000)), 9600) <= 10 ** (-12 / 20) + 1e-9, 'not one sample of loud noise passes it')
  for (const hz of [100, 5000, 12000]) { const q = M.sine(hz, 24000, { amp: 0.1 }), y = run({ ceiling: -12 }, q); near(M.db(M.tone(y, hz, { from: 12000 }).amp / 0.1), 0, 0.3, `quiet ${hz} Hz`) }
  const z = M.sine(5003, 96000, { amp: 1 }), fold = y => { let a = 0; for (let h = 3; h <= 13; h += 2) { const w = h * 5003 % 48000, f = w > 24000 ? 48000 - w : w; if (h * 5003 > 24000 && f < 16000) a = Math.max(a, M.tone(y, f, { from: 48000 }).amp) } return M.db(a) }
  const ours = fold(run({ ceiling: -9 }, z)), t = 10 ** (-9 / 20), bare = fold(z.map(v => Math.max(-t, Math.min(t, v)))); console.log(`# clip 9 dB into a 5 kHz tone: worst alias ${ours.toFixed(1)} dB, bare clip ${bare.toFixed(1)} dB`); assert.ok(ours < bare - 6)
})
/** Largest step in the output when `change` happens at a crest of a 150 Hz tone, where a jump shows most. Counts the very first sample too. */
const jump = (d, change, ...ins) => { const n = ins[0].length, cut = n / 2 + 80, a = d.process(ins.map(c => c.subarray(0, cut)), cut)[0]; change(); return M.maxStep(M.concat(a, d.process(ins.map(c => c.subarray(cut)), n - cut)[0]), cut) }
test('nothing clicks when a knob jumps', () => { const x = M.sine(150, 48000, { amp: 0.5 }); for (const [k, v] of [['ceiling', -12], ['listen', 1], ['listen', 2], ['split', 3000], ['dry_wet', 0], ['level', -20], ['attack', -18], ['hit_ms', 100]]) { const d = make({ attack: 12 }), s = jump(d, () => d.set(k, v), x, x); assert.ok(s < 0.016, `${k}: ${s}`) } })
test('left and right get the same gain, so the image stays', () => { const x = hit(1000, 0.5, 80), y = hit(1000, 0.1, 80), [l, r] = make({ attack: 12, sustain: -12 }).process([x, y], x.length); for (let i = 24100; i < 60000; i += 37) near(r[i], l[i] * 0.2, 1e-9) })
test('the same gain at 44.1, 48 and 96 kHz', () => { const at = sr => { const x = hit(1000, 0.4, 100, sr), y = run({ attack: 12, sustain: -9 }, x, sr); return [[1, 6], [10, 20], [30, 50], [100, 150]].map(([a, b]) => gain(y, x, a, b, sr)) }, ref = at(48000); for (const sr of [44100, 96000]) at(sr).forEach((v, i) => near(v, ref[i], 0.25, `${sr}`)) })
test('silence stays silent, no DC, no leak between sides', () => { assert.equal(M.peak(run({ attack: 18, sustain: 18 }, S(24000))), 0); const x = M.sine(100, 96000, { amp: 0.6 }); near(M.mean(run({ attack: 12, sustain: 12, ceiling: -6 }, x), 48000), 0, 0.002); assert.equal(M.peak(make({ attack: 18 }).process([x, S(96000)], 96000)[1]), 0) })
test('every extreme stays finite and bounded', () => { const r = M.extremes(p => compile(code, { params: p }), { limit: 80, seconds: 0.15, corners: 12 }); assert.deepEqual(r.fail, []); console.log(`# worst peak ${r.worst.toFixed(1)}, with +18 dB of Attack and +12 dB of Output on full-scale noise`) })
test('a NaN or infinite sample does not outlive itself', () => { for (const bad of [NaN, Infinity]) { const x = M.noise(24000, { amp: 0.3 }), d = make({ attack: 9, sustain: 9, ceiling: -6 }); x[2000] = bad; d.process([x, x], 24000); x[2000] = 0; for (let i = 0; i < 4; i++) d.process([x, x], 24000); const y = d.process([x, x], 24000); assert.ok(M.finite(...y)); assert.ok(M.peak(y[0]) < 1.5) } })
test('the display follows the controls and the meters', () => {
  const p = new Patch('snap_m'); for (const [k, v] of [['attack', -12], ['sustain', 12], ['hit_ms', 80], ['tail', 1500], ['ceiling', -12], ['listen', 1]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  p.set('listen', 0); const x = hit(1000, 0.5, 60).subarray(0, 26000); p.process([x, x]); assert.ok(p.hero.g.M.hit > 0.5, `${p.hero.g.M.hit}`)
})
