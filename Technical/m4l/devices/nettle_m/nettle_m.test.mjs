import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const voice = JSON.parse(Object.entries(open('nettle_m').files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher
const code = boxes(boxes(voice).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
/** Swap one piece of the voice's code, and insist that it was there. */
const swap = (a, b, c = code) => { assert.ok(c.includes(a), a); return c.replace(a, b) }
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
let count = 0
const voiceOf = (p = {}, sr = 48000, c = code) => { const d = compile(c, { sr, params: p }); return Object.assign(d, { on: (k, v = 100) => { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d }, off: () => { d.set('velocity', 0); return d }, run: s => d.process([], Math.round(s * sr))[0] }) }
const hz = k => 440 * 2 ** ((k - 69) / 12), cents = (a, b) => 1200 * Math.log2(a / b)
/** Strongest partial that is not a harmonic of f0, in dB below the strongest harmonic. FFT with a 4-term Blackman-Harris window. */
function alias(x, f0, { sr = 48000, from = 0, n = 16384, low = 30, top = 20000 } = {}) {
  const re = new Float64Array(n), im = new Float64Array(n)
  for (let i = 0, j = 0; i < n; i++) { const a = 2 * Math.PI * i / n; re[j] = x[from + i] * (0.35875 - 0.48829 * Math.cos(a) + 0.14128 * Math.cos(2 * a) - 0.01168 * Math.cos(3 * a)); let m = n >> 1; while (m && j & m) { j ^= m; m >>= 1 } j |= m }
  for (let s = 2; s <= n; s *= 2) for (let k = 0; k < s / 2; k++) { const c = Math.cos(-2 * Math.PI * k / s), d = Math.sin(-2 * Math.PI * k / s); for (let i = k; i < n; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } }
  let tone = 0, rest = 0; for (let i = Math.ceil(low * n / sr); i < top * n / sr; i++) { const a = Math.hypot(re[i], im[i]), h = Math.max(1, Math.round(i * sr / n / f0)); if (Math.abs(i - h * f0 * n / sr) <= 6) tone = Math.max(tone, a); else rest = Math.max(rest, a) }
  return M.db(rest / tone)
}
/** Pitch of a periodic signal: the phase advance of its first harmonic between two windows. */
const pitch = (y, guess, from, to, sr = 48000) => { const n = Math.floor((to - from) * sr / 2), a = Math.round(from * sr), p = M.tone(y, guess, { sr, from: a, to: a + n }).phase, q = M.tone(y, guess, { sr, from: a + n, to: a + 2 * n }).phase; let d = (q - p) / (2 * Math.PI) - guess * n / sr; d -= Math.round(d); return guess + d * sr / n }
/** Brightness: the centre of the squared spectrum, from the slope of the signal, in Hz. */
const bright = y => { let s = 0; for (let i = 1; i < y.length; i++) s += (y[i] - y[i - 1]) ** 2; return Math.sqrt(s / y.length) / M.rms(y) * 48000 / 2 / Math.PI }
const still = { env_mod: 0, accent: 0, drive: 0, decay: 3000 }
/** The diode ladder from its own equation: H = 2 / (a^4 - 4a^2 + 2 + 2k), a = 2 + jw, w = sqrt(2) f / fc, prewarped for the trapezoidal rule at 96 kHz. */
const theory = (f, fc, k) => { const T = x => Math.tan(Math.PI * x / 96000), v = Math.SQRT2 * T(f) / T(fc), re = 4 - v * v, im = 4 * v, r = re * re - im * im - 4 * re + 2 + 2 * k, i = 2 * re * im - 4 * im; return M.db(2 / Math.hypot(r, i)) }

test('default note at velocity 100 peaks between -18 and -9 dBFS over four octaves, in mono', () => {
  const got = [24, 36, 48, 60, 72].map(k => { const p = new Patch('nettle_m'); p.note(k, 100); const [l, r] = p.process([], 24000), a = M.db(M.peak(l)); assert.ok(a > -18 && a < -9, `key ${k}: ${a}`); assert.deepEqual(l, r); return a.toFixed(1) }); console.log(`# default peaks ${got.join(', ')} dBFS`)
})
test('notes are in tune at every sample rate, with Tune and pitch bend', () => {
  let worst = 0; for (const sr of [44100, 48000, 96000]) for (const [k, tune, bend] of [[36, 0, 0], [69, 0, 0], [48, -12, 0], [48, 0, 2]]) { const f = hz(k + tune + bend), c = cents(pitch(voiceOf({ ...still, cutoff: 2000, tune, bend }, sr).on(k).run(1), f, 0.3, 0.9, sr), f); worst = Math.max(worst, Math.abs(c)); near(c, 0, 0.5, `${k} ${tune} ${bend} at ${sr}`) }
  console.log(`# largest tuning error ${worst.toFixed(4)} cents`)
})
test('saw and square have the harmonics of theory', () => {
  // Ladder and clipper bypassed, so this is the oscillator and the decimator.
  const open = swap('y = half(', 'y = 0 * half(').replace('out1 = nodc(y) * 0.35', 'out1 = 0 * y + half(osc(t1, d, w), osc(t2, d, w))'), f = 220.7, y = wave => voiceOf({ ...still, form: wave }, 48000, open).on(57, 100).run(0.6), f0 = hz(57)
  const s = y(0), q = y(100); let worst = 0
  for (let n = 1; n * f0 < 12000; n++) { const e = M.db(M.tone(s, n * f0, { from: 4800 }).amp) - M.db(2 / Math.PI / n); worst = Math.max(worst, Math.abs(e)); near(e, 0, 1.2, `saw harmonic ${n}`) }
  for (let n = 1; n < 20; n++) { const a = M.tone(q, n * f0, { from: 4800 }).amp; n % 2 ? near(M.db(a) - M.db(4 / Math.PI / n * 0.65), 0, 0.3, `square harmonic ${n}`) : assert.ok(a < 1e-4, `even ${n}`) }
  console.log(`# saw harmonics to 12 kHz within ${worst.toFixed(2)} dB of 1/n`)
})
test('the halfband that ends the oversampling: flat to 20 kHz, and tones above 28 kHz are gone by 95 dB', () => {
  const at = f => { const s = k => `sin(twopi * ${f} * (2 * elapsed + ${k}) / fast)`, y = voiceOf(still, 48000, swap('out2 = out1;', `out2 = half(${s(0)}, ${s(1)});`)).process([], 14400)[1]; return M.db(M.rms(y, 4800) * Math.SQRT2) }
  for (const f of [100, 5000, 12000, 19900]) near(at(f), 0, 0.02, `${f} Hz`); for (const f of [28500, 30000, 35000, 45000]) assert.ok(at(f) < -95, `${f} Hz: ${at(f)}`)
})
test('the filter without its saturation is the diode ladder of theory', () => {
  const linear = swap('u = tanh((x - k * rest) / (1 + k * b4 * b3 * b2 * b1));', 'u = (x - k * rest) / (1 + k * b4 * b3 * b2 * b1);'); let worst = 0
  for (const [cutoff, resonance] of [[300, 0], [300, 60], [1500, 90], [5000, 50]]) {
    const run = c => voiceOf({ ...still, cutoff, resonance }, 48000, c).on(45).run(1.5), y = run(linear), dry = run(swap('return y4, 2 * y1 - s1', 'return x, 2 * y1 - s1')), k = 17.4 * resonance / 100, f0 = hz(45), at = (z, n) => M.db(M.tone(z, n * f0, { from: 24000 }).amp), rel = n => at(y, n) - at(dry, n)
    for (const n of [1, 2, 3, 5, 9, 14, 20, 40]) { const want = theory(n * f0, cutoff, k); if (want < -70) continue; worst = Math.max(worst, Math.abs(rel(n) - want)); near(rel(n), want, 0.1, `cutoff ${cutoff}, resonance ${resonance}, ${n * f0} Hz`) }
  }
  near(theory(8000, 500, 0) - theory(4000, 500, 0), -23, 1.5, 'steep: four poles'); console.log(`# largest deviation from the ladder equation ${worst.toFixed(3)} dB`)
})
test('at Resonance 100 the filter whistles by itself at Cutoff', () => {
  // Oscillator muted after a start, so only the loop is left.
  const mute = swap('feed = 0.7 *', 'feed = (elapsed < 2000) * 0.7 *'); let worst = 0
  for (const cutoff of [200, 1000, 5000]) { const y = voiceOf({ ...still, cutoff, resonance: 100 }, 48000, mute).on(36).run(3), a = M.rms(y, 96000, 110000), b = M.rms(y, 130000); near(M.db(a / b), 0, 0.5, 'steady'); assert.ok(a > 0.001, `level ${a}`); const f = pitch(y, cutoff, 2.5, 2.52); const c = cents(f, cutoff); worst = Math.max(worst, Math.abs(c)); near(c, 0, 20, `${cutoff}`) }
  const y = voiceOf({ ...still, cutoff: 1000, resonance: 90 }, 48000, mute).on(36).run(3); assert.ok(M.peak(y, 130000) < 1e-4, 'at 90 it dies away'); console.log(`# whistle within ${worst.toFixed(1)} cents of Cutoff`)
})
test('Env Mod opens the filter by up to 5 octaves and Decay is the time to close to 5 percent', () => {
  const probe = swap('out2 = out1;', 'out2 = f;'), run = p => { const d = voiceOf({ ...still, cutoff: 100, ...p }, 48000, probe); d.on(36); return d.process([], 96000)[1] }
  near(Math.log2(M.peak(run({ env_mod: 100 })) / 100), 5, 0.05); near(Math.log2(M.peak(run({ env_mod: 40 })) / 100), 2, 0.03)
  for (const decay of [100, 500, 1500]) { const f = run({ env_mod: 100, decay }); near(Math.log2(f[Math.round(decay * 48)] / 100), 5 * Math.exp(-3), 0.02, `decay ${decay}`) }
  assert.ok(bright(voiceOf({ env_mod: 100 }).on(36).run(0.1)) > 2 * bright(voiceOf({ env_mod: 0 }).on(36).run(0.1)))
})
test('hard notes accent: louder, brighter, shorter, and a row of them climbs. Velocity up to 100 changes nothing', () => {
  const y = (v, p = {}) => voiceOf(p).on(36, v).run(0.1); near(M.rms(y(60)), M.rms(y(100)), 1e-12)
  const louder = M.db(M.peak(y(127)) / M.peak(y(100))); assert.ok(louder > 2.5 && louder < 7, `${louder}`); assert.ok(bright(y(127).subarray(0, 1920)) > 1.2 * bright(y(100).subarray(0, 1920)), `${bright(y(127).subarray(0, 1920))} against ${bright(y(100).subarray(0, 1920))}`); near(M.rms(y(127, { accent: 0 })), M.rms(y(100, { accent: 0 })), 1e-12); assert.ok(M.rms(y(110)) > M.rms(y(100)) && M.rms(y(110)) < M.rms(y(127)))
  const probe = swap('out2 = out1;', 'out2 = f;'), d = voiceOf({ accent: 100 }, 48000, probe), top = []; for (let i = 0; i < 4; i++) { d.on(36, 127); const f = d.process([], 2880)[1]; d.off(); d.process([], 2880); top.push(M.peak(f)) }
  assert.ok(top[1] > 1.1 * top[0] && top[2] > top[1] && top[3] >= top[2], top.join()); assert.ok(top[3] < 1.1 * top[2], 'and settles'); console.log(`# an accent is ${louder.toFixed(1)} dB louder; filter peaks of four accents in a row: ${top.map(Math.round).join(', ')} Hz`)
})
test('Slide By: soft, overlapping, both, never. A slide takes Slide Time and does not restart the filter', () => {
  const probe = swap('out2 = out1;', 'out2 = hz;'), go = (slide_by, vel, gap) => { const d = voiceOf({ slide_by, glide: 100 }, 48000, probe); d.on(36, 100); d.process([], 9600); if (gap) { d.off(); d.process([], 2400) } d.on(48, vel); return d.process([], 9600)[1] }, slides = y => y[10] < 70
  for (const [by, vel, gap, want] of [[0, 40, 0, true], [0, 49, 0, true], [0, 50, 0, false], [0, 40, 1, false], [1, 100, 0, true], [1, 40, 1, false], [2, 100, 0, true], [2, 40, 0, true], [3, 40, 0, false], [3, 100, 0, false]]) assert.equal(slides(go(by, vel, gap)), want, `mode ${by}, velocity ${vel}, gap ${gap}`)
  const y = go(0, 40, 0); near(12 * Math.log2(y[4800] / hz(36)), 12 * (1 - Math.exp(-3)), 0.05, 'after Slide Time'); assert.ok(cents(y.at(-1), hz(48)) > -5)
  const env = vel => { const d = voiceOf({ decay: 200, env_mod: 100 }, 48000, swap('out2 = out1;', 'out2 = env;')); d.on(36, 100); d.process([], 9600); d.on(48, vel); return d.process([], 480)[1][5] }; near(env(40), Math.exp(-3), 0.005); near(env(90), 1, 0.01)
})
test('Drive adds harmonics, keeps every peak below -9 dBFS, and at 0 the ladder passes unchanged', () => {
  const y = drive => voiceOf({ drive }).on(36).run(0.5), peaks = [0, 6, 12, 24, 36].map(d => M.db(M.peak(y(d)))); assert.ok(Math.max(...peaks) < -9 && Math.min(...peaks) > -18, peaks.join()); assert.ok(bright(y(36)) > 1.5 * bright(y(0)))
  const a = y(0), b = voiceOf({ drive: 0 }, 48000, swap('y = half(n * clipper(q1, f1, c1, cf), n * clipper(q2, f2, q1, f1));', 'y = half(n * q1, n * q2);')).on(36).run(0.5); near(M.db(M.rms(a.map((v, i) => v - b[i])) / M.rms(a)), -40, 15); console.log(`# peak from ${Math.min(...peaks).toFixed(1)} to ${Math.max(...peaks).toFixed(1)} dBFS over the whole Drive range`)
})
test('aliasing: the loudest wrong tone, against the same voice with a plain saw and no oversampling of the step', () => {
  const p = { cutoff: 6000, env_mod: 60, decay: 3000, resonance: 0, drive: 0 }, at = (k, q = {}, c = code) => alias(voiceOf({ ...p, ...q }, 48000, c).on(k).run(0.5), hz(k), { from: 4800 }), plain = swap('- 2 * residue((t < 0.5 ? t : t - 1) / d)', '')
  const saw = [36, 60, 84].map(k => at(k)), was = [36, 60, 84].map(k => at(k, {}, plain)), hot = [36, 60].map(k => at(k, { resonance: 80, drive: 36 }))
  saw.forEach((v, i) => { assert.ok(v < [-85, -80, -70][i], `${v}`); assert.ok(v < was[i] - 25, `${v} against ${was[i]}`) }); hot.forEach((v, i) => assert.ok(v < [-75, -62][i], `${v}`))
  console.log(`# alias at C1, C3, C5, filter open: ${saw.map(v => v.toFixed(0)).join(', ')} dB (plain saw ${was.map(v => v.toFixed(0)).join(', ')}); full Drive and Resonance 80 at C1, C3: ${hot.map(v => v.toFixed(0)).join(', ')} dB`)
})
test('Release is the time to fade, the voice frees itself, and a silent device is silent', () => {
  const y = (() => { const d = voiceOf({ ...still, cutoff: 3000, fall: 200, resonance: 0 }); d.on(60).run(0.3); return d.off().run(0.4) })(); near(M.db(M.rms(y, 9120, 10080) / M.rms(y, 0, 480)), -60 * 0.975, 2.5)
  const p = new Patch('nettle_m'); assert.equal(p.poly.voices.length, 1); assert.equal(M.peak(p.process([], 4800)[0]), 0); p.note(40, 100); p.process([], 4800); assert.ok(p.poly.voices[0].active); p.note(40, 0); p.process([], 24000); assert.equal(p.poly.voices[0].active, false); assert.ok(M.peak(p.process([], 4800)[0]) < 1e-5)
})
test('a line through the patch: a soft note slides, an early release of the old key does not cut the new one', () => {
  const p = new Patch('nettle_m'); p.set('Slide By', 1); p.note(36, 100); p.process([], 9600); p.note(43, 100); p.process([], 2400); p.note(36, 0); const y = p.process([], 24000)[0]; assert.ok(M.rms(y, 12000) > 0.01); near(cents(pitch(y, hz(43), 0.2, 0.48), hz(43)), 0, 3)
})
test('no DC, sample rates agree, controls move without clicks', () => {
  for (const wave of [0, 50, 100]) near(M.mean(voiceOf({ form: wave, drive: 24 }).on(45).run(1.1), 4800, 4800 + 48000), 0, 0.002, `wave ${wave}`)
  const r = [44100, 48000, 96000].map(sr => M.db(M.rms(voiceOf({}, sr).on(36).run(0.4)))); near(r[0], r[1], 0.15); near(r[2], r[1], 0.15)
  for (const [k, v] of [['level', -24], ['form', 100], ['cutoff', 3000], ['resonance', 0], ['drive', 0], ['drive', 36], ['accent', 100]]) { let worst = 0; for (const at of [0.3, 0.3037, 0.3076, 0.3115]) { const d = voiceOf({ ...still, cutoff: 400, resonance: 40 }); d.on(36); d.run(at); const y = d.run(0.1), a = M.maxStep(y); d.set(k, v); const b = M.maxStep(M.concat(y.subarray(-1), d.run(0.04))); d.run(0.1); const c = M.maxStep(d.run(0.1)); worst = Math.max(worst, b / Math.max(a, c)) } assert.ok(worst < 1.5, `${k}: ${worst}`) }
})
test('every extreme stays finite and bounded', () => {
  const r = M.extremes(p => { const d = compile(code, { params: p }), go = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) d.set('strike', n + 1); return go(x, m) }; return d }, { limit: 2.5, seconds: 0.25 }); assert.deepEqual(r.fail, []); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)}`)
})
test('the display follows the controls and draws at every extreme', () => {
  const p = new Patch('nettle_m'); assert.match(p.hero.paint(), /1.6 kHz/); for (const [k, v] of [['cutoff', 1000], ['resonance', 20], ['env_mod', 90], ['accent', 0], ['slide_by', 1]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})
