import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { compile } from '../../genexpr/genexpr.mjs'
import * as M from '../../genexpr/measure.mjs'
import { Hands, SR, asBefore, apart, load, loudness, top, voiceCode } from '../anvil_m/hands.mjs'
import { panel, perform, lufs, rule } from '../anvil_m/gestures.mjs'

const code = voiceCode('nettle_m')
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
  const got = [24, 36, 48, 60, 72].map(k => { const [l, r] = new Hands('nettle_m').down(k, 100).run(0.5), a = M.db(M.peak(l)); assert.ok(a > -18 && a < -9, `key ${k}: ${a}`); assert.deepEqual(l, r); return a.toFixed(1) }); console.log(`# default peaks ${got.join(', ')} dBFS`)
})
test('notes are in tune at every sample rate, with Tune and pitch bend', () => {
  let worst = 0; for (const sr of [44100, 48000, 96000]) for (const [k, tune, bend] of [[36, 0, 0], [69, 0, 0], [48, -12, 0], [48, 0, 2]]) { const f = hz(k + tune + bend), c = cents(pitch(voiceOf({ ...still, cutoff: 2000, tune, bend }, sr).on(k).run(1), f, 0.3, 0.9, sr), f); worst = Math.max(worst, Math.abs(c)); near(c, 0, 0.5, `${k} ${tune} ${bend} at ${sr}`) }
  console.log(`# largest tuning error ${worst.toFixed(4)} cents`)
})
test('saw and square have the harmonics of theory', () => {
  // Ladder and clipper bypassed, so this is the oscillator and the decimator.
  const open = swap('y = half(', 'y = 0 * half(').replace('out1 = ceiling(nodc(y) * 0.35', 'out1 = 0 * y + half(osc(t1, d, w), osc(t2, d, w)) + 0 * ceiling(nodc(y) * 0.35'), f = 220.7, y = wave => voiceOf({ ...still, form: wave }, 48000, open).on(57, 100).run(0.6), f0 = hz(57)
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
  const linear = swap('u = tanh((x - k * rest) / (1 + k * b4 * b3 * b2 * b1));', 'u = (x - k * rest) / (1 + k * b4 * b3 * b2 * b1);').replace('top > 0.89 ?', 'top > 1000000 ?'); let worst = 0
  for (const [cutoff, resonance] of [[300, 0], [300, 60], [1500, 90], [5000, 50]]) {
    const run = c => voiceOf({ ...still, cutoff, resonance }, 48000, c).on(45).run(1.5), y = run(linear), dry = run(swap('return y4, 2 * y1 - s1', 'return x, 2 * y1 - s1').replace('top > 0.89 ?', 'top > 1000000 ?')), k = 17.4 * resonance / 100, f0 = hz(45), at = (z, n) => M.db(M.tone(z, n * f0, { from: 24000 }).amp), rel = n => at(y, n) - at(dry, n)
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
  const a = y(0), b = voiceOf({ drive: 0 }, 48000, swap('y = half(even * clipper(q1, f1, c1, cf), even * clipper(q2, f2, q1, f1));', 'y = half(even * q1, even * q2);')).on(36).run(0.5); near(M.db(M.rms(a.map((v, i) => v - b[i])) / M.rms(a)), -40, 15); console.log(`# peak from ${Math.min(...peaks).toFixed(1)} to ${Math.max(...peaks).toFixed(1)} dBFS over the whole Drive range`)
})
test('aliasing: the loudest wrong tone, against the same voice with a plain saw and no oversampling of the step', () => {
  const p = { cutoff: 6000, env_mod: 60, decay: 3000, resonance: 0, drive: 0 }, at = (k, q = {}, c = code) => alias(voiceOf({ ...p, ...q }, 48000, c).on(k).run(0.5), hz(k), { from: 4800 }), plain = swap('- 2 * residue((t < 0.5 ? t : t - 1) / d)', '')
  const saw = [36, 60, 84].map(k => at(k)), was = [36, 60, 84].map(k => at(k, {}, plain)), hot = [36, 60].map(k => at(k, { resonance: 80, drive: 36 }))
  saw.forEach((v, i) => { assert.ok(v < [-85, -80, -70][i], `${v}`); assert.ok(v < was[i] - 25, `${v} against ${was[i]}`) }); hot.forEach((v, i) => assert.ok(v < [-75, -62][i], `${v}`))
  console.log(`# alias at C1, C3, C5, filter open: ${saw.map(v => v.toFixed(0)).join(', ')} dB (plain saw ${was.map(v => v.toFixed(0)).join(', ')}); full Drive and Resonance 80 at C1, C3: ${hot.map(v => v.toFixed(0)).join(', ')} dB`)
})
test('Release is the time to fade, the voice frees itself, and a silent device is silent', () => {
  const y = (() => { const d = voiceOf({ ...still, cutoff: 3000, fall: 200, resonance: 0 }); d.on(60).run(0.3); return d.off().run(0.4) })(); near(M.db(M.rms(y, 9120, 10080) / M.rms(y, 0, 480)), -60 * 0.975, 2.5)
  const p = new Hands('nettle_m'); assert.equal(p.poly.voices.length, 1); assert.equal(M.peak(p.process([], 4800)[0]), 0); p.down(40); p.process([], 4800); assert.ok(p.poly.voices[0].active); p.up(40); p.process([], 24000); assert.equal(p.poly.voices[0].active, false); assert.ok(M.peak(p.process([], 4800)[0]) < 1e-5)
})
test('a line through the patch: a soft note slides, an early release of the old key does not cut the new one', () => {
  const p = new Hands('nettle_m', { slide_by: 1 }); p.down(36); p.process([], 9600); p.down(43); p.process([], 2400); p.up(36); const y = p.process([], 24000)[0]; assert.ok(M.rms(y, 12000) > 0.01); near(cents(pitch(y, hz(43), 0.2, 0.48), hz(43)), 0, 3)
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
  const p = new Hands('nettle_m'); assert.match(p.hero.paint(), /1.6 kHz/); for (const [k, v] of [['cutoff', 1000], ['resonance', 20], ['env_mod', 90], ['accent', 0], ['slide_by', 1]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})

// ---- keys, fingers and the whole device
const presets = JSON.parse(fs.readFileSync(new URL('./presets.json', import.meta.url))).presets, menus = ['electronic', 'hiphop', 'ambient', 'songs', 'bands'], place = p => presets.filter(x => x.group === p.group).indexOf(p) + 1

test('1, 4, 8, 16 and 24 keys, each with its own pressure, slide and bend: only the finger on the key that sounds is heard', () => {
  const rows = []; for (const n of [1, 4, 8, 16, 24]) { const { b, right, wrong, amounts, sounding } = apart('nettle_m', n, {}); assert.equal(wrong, 0, `${n} keys`); assert.equal(sounding, 1); const m = amounts[b.script.channelOf[0]], v = b.voices[0]; near(v.told.open_up, m.press / 127 * 0.5, 1e-9); near(v.told.whistle, (m.slide - 40) / 127, 1e-9); near(v.told.bend, m.bend, 0.004); rows.push(`${n}: ${right}`) }
  console.log(`# the voice compared sample for sample after each finger's move, as it should be: ${rows.join(', ')}`)
})

/** Where the pitch is, in semitones from C1, `at` seconds into the last run. */
const where = (y, near_, at = 0.1, len = 0.12) => 12 * Math.log2(pitch(y, hz(near_), at, at + len) / hz(36)) + 36
const bare = { ...still, cutoff: 2500, resonance: 10 }, clean = { ...bare, press_amt: 0, slide_amt: 0 }

test('Priority: last, lowest or highest key; a key let go hands the note back to one that is still down', () => {
  // Keys go down 48, 43, 55 and up again in the order 55, 43. What must sound after each step:
  const want = { Last: [48, 43, 55, 43, 48], Low: [48, 43, 43, 43, 48], High: [48, 48, 55, 48, 48] }; let worst = 0
  for (const [priority, keys] of Object.entries(want)) for (const slide_by of ['Overlap', 'Never', 'Soft Notes']) {
    const d = new Hands('nettle_m', { ...clean, priority, slide_by, glide: 20 }), steps = [() => d.down(48), () => d.down(43), () => d.down(55), () => d.up(55), () => d.up(43)]
    steps.forEach((go, i) => { go(); const y = d.run(0.35)[0], c = 100 * (where(y, keys[i]) - keys[i]); worst = Math.max(worst, Math.abs(c)); near(c, 0, 2, `${priority}, ${slide_by}, step ${i + 1}`) })
    d.up(48).run(1); assert.equal(d.playing, 0)
  }
  console.log(`# 45 steps of three priorities and three ways to slide end on the right key, within ${worst.toFixed(2)} cents`)
})
test('the way back slides in Slide Time and does not strike again; with Never it jumps; the finger of the key that sounds again counts', () => {
  const back = by => { const d = new Hands('nettle_m', { ...clean, slide_by: by, glide: 100 }); d.down(36).run(0.2); d.down(48).run(0.5); d.up(48); return d.run(0.6)[0] }
  const slow = back('Overlap'), fast = back('Never'), mid = y => { const z = []; for (let i = Math.round(0.03 * SR) + 1; i < 0.075 * SR; i++) if (y[i - 1] < 0 && y[i] >= 0) z.push(i - y[i] / (y[i] - y[i - 1])); return 12 * Math.log2((z.length - 1) * SR / (z.at(-1) - z[0]) / hz(36)) + 36 }
  assert.ok(mid(slow) > 37 && mid(slow) < 42, `on the way after 50 ms: ${mid(slow)}`); near(mid(fast), 36, 0.1); near(where(slow, 36, 0.35), 36, 0.05)
  const env = swap('out2 = out1;', 'out2 = env;'), d = voiceOf({ ...bare, slide_by: 1 }, 48000, env); d.on(36).process([], 9600); d.on(48).process([], 9600); d.set('pitch', 36); assert.ok(M.peak(d.process([], 4800)[1]) < 0.95, 'the filter envelope goes on')
  const q = new Hands('nettle_m', { slide_by: 'Overlap' }); q.down(36, 100, 1).press(90, 1); q.down(48, 100, 2).press(10, 2); near(q.voices[0].told.open_up, 10 / 127 * 0.5, 1e-9); q.up(48, 2); near(q.voices[0].told.open_up, 90 / 127 * 0.5, 1e-9); q.press(20, 2); near(q.voices[0].told.open_up, 90 / 127 * 0.5, 1e-9, 'the other finger is off')
})
test('a pitch that arrives a moment before its strike does not spoil a hit or a slide', () => {
  const go = (ahead, by) => { const d = voiceOf({ ...bare, slide_by: by, glide: 100 }); d.on(36); d.run(0.2); if (ahead) { d.set('pitch', 48); d.run(64 / SR) } d.on(48); return d.run(0.2) }, a = go(true, 0), b = go(false, 0); near(M.db(M.rms(a) / M.rms(b)), 0, 0.1); near(cents(pitch(a, hz(48), 0.05, 0.19), hz(48)), 0, 1)
  for (const by of [0, 1, 2, 3]) { const still_ = ahead => { const d = voiceOf({ ...bare, slide_by: by }); d.on(36); d.run(0.2); if (ahead) d.set('pitch', 48); return d.run(64 / SR) }, x = still_(true), y = still_(false); assert.ok(x.every((v, i) => v === y[i]), `Slide By ${by}: the old note stays as it is until the blow`) }
})
test('what the finger does is heard: Cutoff, Reso, Drive, Decay, Shake, and bends that are exact', () => {
  const tone = (to, amt, x, p = {}) => { const d = new Hands('nettle_m', { env_mod: 0, accent: 0, cutoff: 300, ...p, press_to: to, press_amt: amt }); d.press(x, 1).down(36, 100, 1).run(0.15); return d.run(0.5)[0] }
  const c = [-100, 0, 50, 100].map(a => M.db(M.tone(tone('Cutoff', a, 127, { resonance: 0, drive: 0 }), 15 * hz(36)).amp)); assert.ok(c[0] < c[1] - 15 && c[2] > c[1] + 15 && c[3] > c[2] + 3, c.join(' '))
  const corner = voiceOf({ ...still, cutoff: 300 }, 48000, swap('out2 = out1;', 'out2 = f;')); corner.set('open_up', 0.5); corner.on(36); near(corner.process([], 9600)[1][9000], 1200, 1, 'half a finger is two octaves')
  const whistle = x => { const y = tone('Reso', 100, x, { resonance: 40, cutoff: 5 * hz(36), drive: 0 }); return M.db(M.tone(y, 5 * hz(36)).amp / M.tone(y, hz(36)).amp) }; assert.ok(whistle(127) > whistle(0) + 8, `${whistle(127)} ${whistle(0)}`)
  const [soft, loud] = [0, 127].map(x => tone('Drive', 100, x, { resonance: 0, drive: 0 })), ninth = y => M.db(M.tone(y, 9 * hz(36)).amp); assert.ok(ninth(loud) > ninth(soft) + 6, `${ninth(soft)} ${ninth(loud)}`); near(M.db(M.rms(loud) / M.rms(soft)), 0, 3, 'dirt, not loudness')
  const closes = x => { const d = new Hands('nettle_m', { env_mod: 100, accent: 0, cutoff: 100, resonance: 0, drive: 0, decay: 100, press_to: 'Decay', press_amt: 100 }); d.press(x, 1).down(36, 100, 1).run(0.2); return M.db(M.tone(d.run(0.1)[0], 5 * hz(36)).amp) }; assert.ok(closes(127) > closes(0) + 15, `${closes(127)} ${closes(0)}`)
  // Vibrato of 0.6 semitones each way, 5.5 times a second: measure the pitch in 20 ms windows of a high note.
  const v = tone('Shake', 100, 127, { ...clean, tune: 24 }), st = Array.from({ length: 22 }, (_, i) => 12 * Math.log2(pitch(v, hz(60), i * 0.02 + 0.01, i * 0.02 + 0.03) / hz(60))); near(Math.max(...st), 0.6, 0.06); near(Math.min(...st), -0.6, 0.06)
  let worst = 0; for (const s of [-12, -0.37, 5, 7.5]) { const d = new Hands('nettle_m', clean); d.down(48, 100, 1).run(0.1); d.bend(s, 1).run(0.1); const e = cents(pitch(d.run(0.4)[0], hz(48 + s), 0, 0.4), hz(48 + s)); worst = Math.max(worst, Math.abs(e)); near(e, 0, 0.6, `bend ${s}`) } const w = new Hands('nettle_m', clean); w.down(48, 100, 1).bend(-2).run(0.1); near(cents(pitch(w.run(0.4)[0], hz(46), 0, 0.4), hz(46)), 0, 0.6, 'strip')
  console.log(`# harmonic 15 of C1 at -100, 0, 50, 100 % of pressure to Cutoff: ${c.map(x => x.toFixed(0)).join(', ')} dB; harmonic 9 at Drive 0 and 24 under the finger ${ninth(soft).toFixed(0)}, ${ninth(loud).toFixed(0)} dB; vibrato ${Math.min(...st).toFixed(2)} to ${Math.max(...st).toFixed(2)} semitones; bends within ${worst.toFixed(2)} cents`)
})
test('no gesture clicks, however suddenly it comes, and neither does the way back to a held key', () => {
  const rows = []; for (const goal of ['Cutoff', 'Reso', 'Drive', 'Decay', 'Shake', 'Pitch']) { let worst = 0; for (const at of [0.3, 0.3037, 0.3076, 0.3115]) { const d = new Hands('nettle_m', { ...still, cutoff: 400, resonance: 40, press_to: goal, press_amt: goal === 'Pitch' ? 17 : 50 }); d.down(36, 100, 1).run(at); const y = d.run(0.1)[0]; d.press(127, 1); const z = d.run(0.005)[0]; d.run(0.1); worst = Math.max(worst, M.seam(y, z) / Math.max(M.maxStep(y), M.maxStep(d.run(0.1)[0]))) } rows.push(`${goal} ${worst.toFixed(2)}`); assert.ok(worst < 1.3, `${goal}: ${worst}`) }
  for (const by of ['Overlap', 'Never']) { const d = new Hands('nettle_m', { ...still, cutoff: 400, resonance: 0, slide_by: by }); d.down(36).run(0.2); d.down(41).run(0.3); const y = d.run(0.1)[0]; d.up(41); assert.ok(M.seam(y, d.run(0.02)[0]) < 1.2 * M.maxStep(y), by) }
  console.log(`# largest step in the first 5 ms against the steepest step before or after: ${rows.join(', ')}`)
})
test('nothing leaves above -1 dBFS, and below that the ceiling changes nothing', () => {
  const plain = swap('top > 0.89 ?', 'top > 1000000 ?'), tops = []; for (const p of [{ level: 12 }, { level: 12, drive: 36, resonance: 100 }, { level: 12, drive: 0, resonance: 95, form: 100, cutoff: 200, accent: 100 }]) { const d = new Hands('nettle_m', p); for (const k of [36, 41, 48]) { d.down(k, 127, 1).press(127, 1).slide(127, 1); tops.push(top(d.run(0.3))) } } assert.ok(Math.max(...tops) <= 0.8901, tops.join(' '))
  const a = voiceOf({ level: 0 }).on(36, 127).run(0.5), b = voiceOf({ level: 0 }, 48000, plain).on(36, 127).run(0.5); assert.ok(a.every((v, i) => v === b[i])); const c = M.peak(voiceOf({ level: 12, drive: 0, resonance: 95, accent: 100 }, 48000, plain).on(36, 127).run(0.5)); console.log(`# highest peak ${M.db(Math.max(...tops)).toFixed(2)} dBFS; without the ceiling ${M.db(c).toFixed(1)}`)
})

test('every preset comes from its menu, sounds, is as loud as the others within 3 dB, stays below full scale and has no offset', () => {
  assert.ok(presets.length >= 25); assert.equal(new Set(presets.map(p => p.name)).size, presets.length); const rows = []; let high = 0
  for (const p of [null, ...presets]) {
    const d = new Hands('nettle_m'); if (p) { d.set(p.group, place(p)); for (const [k, v] of Object.entries(p.values)) { const c = d.params[k]; assert.equal(c.value, c.spec.parameter_enum ? c.spec.parameter_enum.indexOf(v) : v, `${p.name}: ${k}`) } d.run(0.1) }
    const out = [[], []], add = y => { out[0].push(y[0]); out[1].push(y[1]) }; for (const [k, s] of [[36, 0.22], [36, 0.22], [48, 0.22], [39, 0.22], [36, 0.22], [43, 0.22], [36, 0.22], [46, 0.4]]) { d.down(k, 92); add(d.run(s)); d.up(k); add(d.run(s / 4)) }
    const y = out.map(a => M.concat(...a)); assert.ok(M.finite(...y)); rows.push([p?.name ?? 'as it opens', loudness(y)]); assert.ok(Math.abs(M.mean(y[0])) < 0.05 * M.rms(y[0]) + 1e-4, `${rows.at(-1)[0]}: offset ${M.mean(y[0]) / M.rms(y[0])}`)
    d.press(127); for (const k of [36, 48, 60]) { d.down(k, 127); high = Math.max(high, top(d.run(0.15))) }
  }
  const l = rows.map(r => r[1]); assert.ok(Math.max(...l) - Math.min(...l) < 3, rows.map(r => `${r[0]} ${r[1].toFixed(1)}`).join(', ')); assert.ok(high <= 0.8901, `${high}`); for (const g of menus) assert.ok(presets.filter(p => p.group === g).length >= 5, g)
  console.log(`# ${presets.length} presets, loudest 400 ms ${Math.min(...l).toFixed(1)} to ${Math.max(...l).toFixed(1)} LUFS; hard keys, fully pressed, peak at ${M.db(high).toFixed(2)} dBFS`)
})

test('load: slow functions run only while something moves, and silence costs nothing', () => {
  const show = ([a, b]) => `${a.toFixed(0)} + ${b.toFixed(1)}`, open = load(code), moving = load(code, { shake: 1, open_up: 0.5 }), late = load(code, { decay: 40 }, { from: 1, to: 1.5 }); for (const [x, slow] of [[open, 11.8], [moving, 12.8], [late, 11.8]]) assert.ok(x[0] < 560 && x[1] < slow, show(x))
  const d = new Hands('nettle_m'); d.ran = 0; d.run(1); assert.equal(d.ran, 0, 'silent and asleep'); d.down(36).run(0.3); assert.equal(d.playing, 1); d.up(36).run(1.2); d.ran = 0; assert.equal(top(d.run(1)), 0); assert.equal(d.ran, 0); console.log(`# simple + slow operations a sample: as it opens ${show(open)}; with vibrato ${show(moving)}. Asleep: nothing runs`)
})
test('the display shows the key that sounds and what its finger does to the filter', () => { const d = new Hands('nettle_m'); d.down(36, 100, 1); const a = d.hero.paint(); assert.match(a, /C1/); d.run(0.05); d.press(127, 1); const b = d.hero.paint(); assert.notEqual(a, b); assert.match(b, /6\.3 kHz/) })
test('a note without gestures sounds as it did before the fingers came', () => { console.log(`# four settings at 48 points each: at most ${asBefore('nettle_m', code).toFixed(0)} dB below the peak apart`) })
test('a finger that stops within 33 ms of the last picture is still shown', () => { const d = new Hands('nettle_m'); d.down(48, 100, 1).run(0.05); d.press(60, 1); const a = d.hero.paint(); d.press(127, 1); assert.equal(d.hero.paint(), a, 'not at once'); d.run(0.05); const b = d.hero.paint(); assert.notEqual(b, a); d.run(0.2); assert.equal(d.hero.paint(), b) })
test('a new note takes its finger as it is, whatever the last finger did; one that slides goes on gliding', () => {
  const moved = { bend: 12, open_up: 0.5, whistle: 0.4, push_in: 0.5, linger: 0.5 }
  for (const [probe, at] of [['hz', d => hz(43)], ['f', d => 300], ['r', d => 0.2], ['force', d => 6]]) {
    const d = voiceOf({ ...still, cutoff: 300, resonance: 20, drive: 6, slide_by: 3 }, 48000, swap('out2 = out1;', `out2 = ${probe};`)); for (const [k, v] of Object.entries(moved)) d.set(k, v); d.on(36); d.run(0.2); const was = d.process([], 64)[1][63]
    for (const k of Object.keys(moved)) d.set(k, 0); d.on(43); const now = d.process([], 64)[1]; near(now[0], at(), 0.001 * at(), `${probe} at the blow`); assert.ok(Math.abs(was - at()) > 0.1 * at(), probe)
  }
  const d = voiceOf({ ...still, slide_by: 1, glide: 5 }, 48000, swap('out2 = out1;', 'out2 = hz;')); d.set('bend', 12); d.on(36); d.run(0.2); d.set('bend', 0); d.on(36); const y = d.process([], 4800)[1]; assert.ok(y[0] > 1.9 * hz(36)); near(y[4799], hz(36), 0.01)
})
test('Decay, Slide Time and Release count while a note sounds', () => {
  const env = v => { const d = voiceOf({ decay: 3000, accent: 0 }, 48000, swap('out2 = out1;', 'out2 = env;')); d.on(36); d.run(0.1); d.set('decay', v); return d.process([], 9600)[1][9599] }; near(env(3000), Math.exp(-3 * 0.3 / 3), 0.002); near(env(300), Math.exp(-3 * 0.1 / 3 - 3 * 0.2 / 0.3), 0.002)
  const bye = v => { const d = voiceOf({ ...bare, fall: 5 }); d.on(36); d.run(0.2); d.set('fall', v); d.run(0.05); d.off(); const y = d.run(0.1); return M.db(M.rms(y, 3600, 4800) / M.rms(y, 0, 1200)) }; assert.ok(bye(5) < -20 && bye(1000) > -7, `${bye(5)} ${bye(1000)}`)
  const slide = v => { const d = voiceOf({ ...bare, slide_by: 1, glide: 5 }, 48000, swap('out2 = out1;', 'out2 = hz;')); d.on(36); d.run(0.1); d.set('glide', v); d.run(0.05); d.on(48); return d.process([], 4800)[1][2400] }; assert.ok(slide(5) > 1.99 * hz(36) && slide(500) < 1.3 * hz(36))
})

// ---- every gesture is heard, in every preset
test('pressure, slide and wheel change the sound by 3 dB of colour or more, as it opens and in every preset, and are no volume controls', () => {
  const { faults, lines } = rule('nettle_m', { how: () => ({ keys: [36], seconds: 1.6 }) }); assert.deepEqual(faults, []); assert.equal(lines.length, presets.length + 1); console.log(`# dB of colour / LU: ${lines[0]}`)
})
test('Drive under a finger adds dirt and no loudness, whatever Drive is; at 0 the finger changes nothing at all', () => {
  const rows = []; for (const drive of [0, 8, 20]) { const at = move => { const y = perform('nettle_m', { set: { drive, wheel_amt: 100 }, keys: [36], move }); return lufs(y, 0.6, 1.6) }, d = at('wheel') - at(); rows.push(d.toFixed(1)); assert.ok(Math.abs(d) < 3, `Drive ${drive}: ${d} LU`) }
  const a = voiceOf({ push_in: 0 }).on(36).run(0.2), b = voiceOf({}, 48000, swap('if (force != own) {', 'if (0) {')).on(36).run(0.2); assert.ok(a.every((v, i) => v === b[i])); console.log(`# 24 dB of Drive on the wheel: ${rows.join(', ')} LU at Drive 0, 8, 20`)
})
test('Reso goes all the way from any Resonance: up to the whistle, down to no ring and half an octave darker', () => {
  const probe = (at, resonance, x) => { const d = voiceOf({ ...still, resonance, cutoff: 400 }, 48000, swap('out2 = out1;', `out2 = ${at};`)); d.set('whistle', x); d.on(36); return d.process([], 4800)[1][4799] }
  for (const resonance of [0, 40, 76, 95]) { near(probe('r', resonance, 1), 1, 1e-9); near(probe('r', resonance, -1), 0, 1e-9); near(probe('r', resonance, 0), resonance / 100, 1e-9); assert.ok(probe('r', resonance, 0.5) > resonance / 100 + 0.74 * (1 - resonance / 100)) }
  near(probe('f', 50, -1) / probe('f', 50, 0), Math.SQRT1_2, 1e-6); near(probe('f', 50, 1), 400, 1e-6)
})
test('the display shows every finger and every goal: press, slide, side, strip, wheel; bend, Drive, Decay, Shake', () => {
  const show = (set, go) => { const d = new Hands('nettle_m', set); d.slide(64, 1).down(36, 100, 1).run(0.1); const a = d.hero.paint(); go(d); d.run(0.1); const b = d.hero.paint(); assert.notEqual(a, b, JSON.stringify(set)); return b }, off = { press_to: 'Off', slide_to: 'Off', side_to: 'Off', strip_to: 'Off', wheel_to: 'Off' }
  // The five scales move even when a finger is led nowhere, so that a wrong setting is seen.
  for (const go of [d => d.press(90, 1), d => d.slide(120, 1), d => d.bend(1, 1), d => d.bend(1), d => d.cc(1, 90)]) show(off, go)
  assert.match(show({}, d => d.bend(0.5, 1)), /C#1 -50 ct|C1 \+50 ct/); assert.match(show({ press_to: 'Pitch', press_amt: 100 }, d => d.press(127, 1)), /C2/); assert.match(show({}, d => d.cc(1, 127)), /drive 22 dB/)
  assert.match(show({ press_to: 'Decay', press_amt: 100 }, d => d.press(127, 1)), /closes in 3\.4 s/); assert.match(show({ press_to: 'Shake', press_amt: 100 }, d => d.press(127, 1)), /shake 100 %/)
})
test('the preset menus read in the order of the bank on Push, no two controls share a short name, and the device takes MPE', () => {
  const { seen, bank, twice, mpe } = panel('nettle_m'); assert.deepEqual(seen, bank); assert.deepEqual(twice, []); assert.equal(mpe, 1)
})
test('a key that goes down and up in the same instant sounds, as loud as it was struck', () => {
  const go = (v, gap) => { const d = new Hands('nettle_m', { accent: 100 }); d.down(36, v); const first = gap ? top(d.run(gap)) : 0; d.up(36); return M.db(Math.max(first, top(d.run(0.3)))) }
  const none = go(100, 0), short = go(100, 0.01); assert.ok(none > -26 && Math.abs(none - short) < 3, `${none} against ${short}`); assert.ok(go(127, 0) > none + 1, 'and accents'); const d = new Hands('nettle_m'); d.down(36).up(36).run(1); assert.equal(d.playing, 0, 'and ends')
})
test('accents that climb and the ceiling that lets go take the same time at every sample rate', () => {
  const probe = swap('out2 = out1;', 'out2 = f;'), climb = [44100, 48000, 96000].map(sr => { const d = voiceOf({ accent: 100 }, sr, probe), n = Math.round(0.06 * sr); let f; for (let i = 0; i < 2; i++) { d.on(36, 127); f = d.process([], n)[1]; d.off(); d.process([], n) } return M.peak(f) }); near(climb[0] / climb[1], 1, 0.005); near(climb[2] / climb[1], 1, 0.005)
  const back = [44100, 48000, 96000].map(sr => { const d = voiceOf({ level: 12, drive: 36, decay: 3000 }, sr).on(36, 127); d.run(0.3); d.set('level', -12); d.run(0.03); return M.db(M.rms(d.run(0.04))) }); near(back[0], back[1], 0.3); near(back[2], back[1], 0.3)
})
