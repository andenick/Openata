import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('clearing_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const plain = { dry_wet: 100, duck: 0, pre_delay: 0, damping: 0, low_cut: 20, motion: 0 }
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { ...plain, ...p } })
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence
/** Two passes of a constant-peak band-pass, one octave wide. */
function band(x, hz, sr) {
  for (let pass = 0; pass < 2; pass++) {
    const w = 2 * Math.PI * hz / sr, al = Math.sin(w) / 3, c = Math.cos(w), y = new Float64Array(x.length); let x1 = 0, x2 = 0, y1 = 0, y2 = 0
    for (let i = 0; i < x.length; i++) { const v = (al * x[i] - al * x2 + 2 * c * y1 - (1 - al) * y2) / (1 + al); x2 = x1; x1 = x[i]; y2 = y1; y1 = v; y[i] = v }
    x = y
  }
  return x
}
/** Decay time in seconds: line through -5 to -35 dB of the backward integral. */
function t60(ir, sr) {
  let e = 0; const c = new Float64Array(ir.length); for (let i = ir.length - 1; i >= 0; i--) { e += ir[i] ** 2; c[i] = e }
  const at = d => c.findIndex(v => v < e * 10 ** (d / 10)); return (at(-35) - at(-5)) / sr * 2
}
const tailOf = (p, sr = 48000, s = 6) => { const n = Math.round(sr * s); return make(p, sr).process([M.impulse(n), S(n)], n)[0] }

test('mix 0 is the input, untouched', () => {
  const x = M.noise(9600, { amp: 0.5 }), y = make({ dry_wet: 0, duck: 12 }).process([x, x], 9600)
  y.slice(0, 2).forEach(c => c.forEach((v, i) => near(v, x[i], 1e-12)))
})
test('Decay is the time to fall 60 dB, at every sample rate', () => {
  for (const [sr, decay] of [[44100, 2], [48000, 0.8], [48000, 2], [48000, 5], [96000, 2]]) near(t60(band(tailOf({ decay }, sr, decay * 1.5 + 1), 1000, sr), sr) / decay, 1, 0.05, `${decay} s at ${sr}`)
})
test('Size does not change the decay time, but spaces the reflections as designed', () => {
  for (const size of [0, 55, 100]) near(t60(band(tailOf({ decay: 2, size }), 1000, 48000), 48000), 2, 0.12, `size ${size}`)
  // Sound on the left reaches the right after one left and one right line: 19.1 + 21.7 ms, times 0.35 * 7.4^size.
  for (const size of [0, 55, 100]) { const y = make({ size }).process([M.impulse(9600), S(9600)], 9600)[1]; near(y.findIndex(v => Math.abs(v) > 1e-9) / 48, (19.1 + 21.7) * 0.35 * 7.4 ** (size / 100), 0.1, `size ${size}`) }
})
test('Damping shortens the treble by the designed amount and leaves the low mids', () => {
  const sr = 48000, decay = 3, damping = 50, lines = [19.1, 21.7, 24.3, 27.1, 30.7, 34.3, 38.9, 43.1].map(v => Math.round(v * sr / 1000 * 0.35 * 7.4 ** 0.55))
  const theory = hz => { const c = 1 - Math.exp(-2 * Math.PI * 3600 / sr), w = 2 * Math.PI * hz / sr; return lines.map(m => {
    const g = 10 ** (-3 * m / sr / decay), r = 10 ** (-3 * m / sr / decay * (4 - 1)), d = [1 - (1 - c) * Math.cos(w), (1 - c) * Math.sin(w)], q = d[0] ** 2 + d[1] ** 2, lp = [c * d[0] / q, -c * d[1] / q]
    return -60 * m / sr / M.db(g * Math.hypot(r + (1 - r) * lp[0], (1 - r) * lp[1])) }).reduce((a, b) => a + b) / 8 }
  const ir = tailOf({ decay, damping })
  for (const hz of [250, 1000, 4000, 12000]) near(t60(band(ir, hz, sr), sr) / theory(hz), 1, 0.08, `${hz} Hz, theory ${theory(hz).toFixed(2)} s`)
  assert.ok(theory(12000) < 0.4 * decay && theory(250) > 0.95 * decay)
})
test('Low Cut is 3 dB down at its frequency, 6 dB an octave', () => {
  const full = tailOf({}, 48000, 4), theory = (hz, fc) => { const a = Math.exp(-2 * Math.PI * fc / 48000), w = 2 * Math.PI * hz / 48000; return M.db(a * 2 * Math.sin(w / 2) / Math.hypot(1 - a * Math.cos(w), a * Math.sin(w))) }
  for (const fc of [200, 400]) { const cut = tailOf({ low_cut: fc }, 48000, 4); near(theory(fc, fc), -3, 0.3); for (const hz of [fc / 4, fc, 4000]) near(M.response(cut, [hz])[0] - M.response(full, [hz])[0], theory(hz, fc) - theory(hz, 20), 0.05, `${hz} Hz`) }
})
test('Pre-Delay moves the start of the reverb by its time', () => {
  const first = p => make(p).process([M.impulse(24000), S(24000)], 24000)[0].findIndex(v => Math.abs(v) > 1e-4); near((first({ pre_delay: 100 }) - first({ pre_delay: 20 })) / 48, 80, 0.05)
})
test('Freeze holds the tail: under 0.05 dB in 12 seconds, 0.3 dB with Motion, and lets no new sound in', () => {
  for (const motion of [0, 100]) {
    const sr = 48000, d = make({ motion, decay: 3, damping: 60 }); d.process([M.noise(sr, { amp: 0.3 }), M.noise(sr, { amp: 0.3, seed: 2 })]); d.set('freeze', 1); d.process([S(sr), S(sr)])
    const power = () => { const y = d.process([S(3 * sr), S(3 * sr)]); return M.rms(y[0]) ** 2 + M.rms(y[1]) ** 2 }, a = power(); let b; for (let i = 0; i < 3; i++) b = power()
    assert.ok(a > 1e-5); near(5 * Math.log10(b / a), 0, motion ? 0.3 : 0.05, `motion ${motion}`)
    const quiet = d.process([S(sr), S(sr)])[0], e = make({ motion }); e.set('freeze', 1); e.process([S(sr), S(sr)]); assert.ok(M.peak(e.process([M.noise(sr), M.noise(sr)])[0]) < 1e-9, 'door closed'); assert.ok(M.rms(quiet) > 1e-3)
    d.set('freeze', 0); d.process([S(sr * 5), S(sr * 5)]); assert.ok(M.rms(d.process([S(sr / 2), S(sr / 2)])[0]) < 1e-4, 'lets go')
  }
})
test('entering Freeze keeps the level', () => {
  const sr = 48000, x = [M.noise(3 * sr, { amp: 0.3 }), M.noise(3 * sr, { amp: 0.3, seed: 5 })], d = make({ decay: 4 }), y = d.process(x); d.set('freeze', 1); d.process([S(sr / 4), S(sr / 4)]); near(M.db(M.rms(d.process([S(sr), S(sr)])[0]) / M.rms(y[0], 2 * sr)), 0, 2)
})
test('Motion changes the tail without shifting pitch', () => {
  const n = 96000 * 2, run = motion => { const d = make({ motion, decay: 20, freeze: 0 }); d.process([M.sine(440, 48000, { amp: 0.3 }), S(48000)]); return d.process([S(n), S(n)])[0] }, a = run(0), b = run(100)
  const spread = y => { const c = M.tone(y, 440).amp; return M.db(Math.max(M.tone(y, 445).amp, M.tone(y, 435).amp) / c) }
  assert.ok(M.rms(a.map((v, i) => v - b[i])) > 0.3 * M.rms(a)); assert.ok(spread(b) < -20, `energy 5 Hz away ${spread(b)}`)
})
test('ducking lowers the reverb by the set amount while the input is loud, and Recover brings it back', () => {
  const sr = 48000, x = M.concat(M.sine(1000, sr * 2, { amp: 0.7 }), S(sr * 2)), run = p => make({ decay: 6, ...p }).process([x, x])[0], a = run({}), c = run({ duck: 12, recover: 200 })
  near(M.db(M.rms(a, sr * 1.5, sr * 1.9) / M.rms(c, sr * 1.5, sr * 1.9)), 12, 0.1, 'while playing'); near(M.db(M.rms(a, sr * 3.5, sr * 3.9) / M.rms(c, sr * 3.5, sr * 3.9)), 0, 0.1, 'after')
  // The detector falls 30 dB in Recover, from full ducking at -15 dB to none at -45 dB. The tone peaks at -3.1 dB.
  const back = recover => { const y = run({ duck: 12, recover }); let i = sr * 2; while (Math.abs(M.db(M.rms(a, i, i + 480) / M.rms(y, i, i + 480))) > 0.5) i += 48; return (i - sr * 2) / 48 }
  for (const recover of [300, 900]) near(back(recover), recover * (45 - 3.1 - 30 * 0.5 / 12) / 30, 25)
})
test('Decay is not a volume control', () => {
  const n = 48000 * 6, level = decay => M.db(M.rms(make({ decay }).process([M.noise(n, { amp: 0.2 }), M.noise(n, { amp: 0.2, seed: 8 })])[0], n - 96000)), a = level(1), b = level(10); assert.ok(b > a && b - a < 6, `${a} ${b}`)
})
test('Width 0 is mono, 100 leaves the sides unrelated', () => {
  const x = [M.noise(96000), M.noise(96000, { seed: 6 })], corr = ([l, r]) => { let s = 0; for (let i = 24000; i < 96000; i++) s += l[i] * r[i]; return s / 72000 / M.rms(l, 24000) / M.rms(r, 24000) }
  near(corr(make({ width: 0 }).process(x)), 1, 1e-9); near(corr(make({}).process(x)), 0, 0.3); const one = M.noise(96000); near(corr(make({}).process([one, one])), 0, 0.3, 'mono input')
})
test('the tail is dense and does not ring on one pitch', () => {
  const sr = 48000, y = make({ motion: 40, damping: 45, decay: 2.8 }).process([M.impulse(sr * 2), S(sr * 2)])[0], r = a => { const s = M.rms(y, a, a + 960); let c = 0; for (let i = a; i < a + 960; i++) c += Math.abs(y[i]) > s; return c / 960 / 0.3173 }
  assert.ok(r(4800) > 0.85 && r(9600) > 0.85, `echo density ${r(4800)} ${r(9600)}`)
})
test('no DC', () => { const x = new Float64Array(480000).fill(0.5), y = make({ low_cut: 180, decay: 10 }).process([x, x])[0]; near(M.mean(y, 432000), 0, 1e-3) })
test('jumps of any control do not click', () => {
  // The jump comes at the crest of the wave, where a click would be largest.
  const wave = M.sine(200, 48060, { amp: 0.3 }), x = wave.subarray(0, 24060), z = wave.subarray(24060), base = { ...plain, decay: 3, dry_wet: 50, duck: 6 }
  const quiet = make(base); quiet.process([x, x]); const ref = M.maxStep(quiet.process([z, z])[0])
  for (const [k, v] of [['decay', 0.3], ['size', 60], ['pre_delay', 60], ['damping', 100], ['low_cut', 900], ['motion', 100], ['duck', 36], ['freeze', 1], ['width', 0], ['dry_wet', 100], ['level', -12]]) { const d = make(base), last = d.process([x, x])[0][24059]; d.set(k, v); const before = d.process([z, z])[0], s = Math.max(M.maxStep(before), Math.abs(before[0] - last)); assert.ok(s < ref * 1.5 + 0.01, `${k}: ${s} against ${ref}`) }
})
test('every extreme stays finite and bounded', () => { const r = M.extremes(p => compile(code, { params: p }), { limit: 12, seconds: 0.25, corners: 16 }); assert.deepEqual(r.fail, []); assert.ok(r.worst < 12, `worst ${r.worst}`) })
test('the tail ends', () => { const y = tailOf({ decay: 2 }, 48000, 10); assert.ok(M.peak(y, 9 * 48000) < 1e-9); near(M.tail(y), 1.6, 0.7) })
test('a NaN or infinite sample at the input does not outlive itself', () => {
  for (const bad of [NaN, Infinity]) { const x = M.noise(4800, { amp: 0.3 }), d = make({ duck: 12, dry_wet: 50 }); x[100] = bad; d.process([x, x]); const y = d.process([x.fill(0.1), x]); assert.ok(M.finite(y[0], y[1]), `after ${bad}`) }
})
test('the whole patch: controls reach the sound, meters reach the display', () => {
  const p = new Patch('clearing_m'), x = M.sine(500, 48000, { amp: 0.9 }), a = p.hero.paint(); p.set('Decay s', 9); assert.notEqual(p.hero.paint(), a); assert.match(p.hero.paint(), /9\.0 s/)
  p.process([x, x]); near(p.hero.g.M.duck, 10, 0.1); assert.ok(p.hero.g.M.level > 0.02); assert.match(p.hero.paint(), /ducking 10 dB/)
  p.set('Freeze', 1); p.process([S(24000), S(24000)]); const y = p.process([S(48000), S(48000)])[0]; assert.ok(M.rms(y) > 1e-3); assert.match(p.hero.paint(), /held/)
})
