import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const voice = JSON.parse(Object.entries(open('bend_m').files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher
const code = boxes(boxes(voice).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
/** Swap one piece of the voice's code, and insist that it was there. */
const swap = (a, b, c = code) => { assert.ok(c.includes(a), a); return c.replace(a, b) }
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
let count = 0
const voiceOf = (p = {}, sr = 48000, c = code) => { const d = compile(c, { sr, params: p }); return Object.assign(d, { on: (k, v = 100) => { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d }, off: () => { d.set('velocity', 0); return d }, run: s => d.process([], Math.round(s * sr)) }) }
const hz = k => 440 * 2 ** ((k - 69) / 12), cents = (a, b) => 1200 * Math.log2(a / b)
/** Frequency of one partial from its phase advance between two windows: first over 40 ms, which cannot miss a cycle within 12 Hz, then over the whole span. */
const advance = (y, guess, a, n, sr) => { const at = i => M.tone(y, guess, { sr, from: i, to: i + n }).phase; let d = (at(a + n) - at(a)) / (2 * Math.PI) - guess * n / sr; d -= Math.round(d); return guess + d * sr / n }
const pitch = (y, guess, from, to, sr = 48000) => { const a = Math.round(from * sr); return advance(y, advance(y, guess, a, Math.round(0.04 * sr), sr), a, Math.floor((to - from) * sr / 2), sr) }
/** Strongest partial that is not a harmonic of f0, in dB below the strongest harmonic. FFT with a 4-term Blackman-Harris window. */
function alias(x, f0, { sr = 48000, from = 0, n = 16384, low = 30, top = 20000 } = {}) {
  const re = new Float64Array(n), im = new Float64Array(n)
  for (let i = 0, j = 0; i < n; i++) { const a = 2 * Math.PI * i / n; re[j] = x[from + i] * (0.35875 - 0.48829 * Math.cos(a) + 0.14128 * Math.cos(2 * a) - 0.01168 * Math.cos(3 * a)); let m = n >> 1; while (m && j & m) { j ^= m; m >>= 1 } j |= m }
  for (let s = 2; s <= n; s *= 2) for (let k = 0; k < s / 2; k++) { const c = Math.cos(-2 * Math.PI * k / s), d = Math.sin(-2 * Math.PI * k / s); for (let i = k; i < n; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } }
  let tone = 0, rest = 0; for (let i = Math.ceil(low * n / sr); i < top * n / sr; i++) { const a = Math.hypot(re[i], im[i]), h = Math.max(1, Math.round(i * sr / n / f0)); if (Math.abs(i - h * f0 * n / sr) <= 6) tone = Math.max(tone, a); else rest = Math.max(rest, a) }
  return M.db(rest / tone)
}
const plain = { shape_a: 0, shape_b: 0, warp: 0, sweep: 0, balance: 0, detune: 0, ring: 0, interval: 0, attack: 1, sustain: 100, touch: 0, spread: 0 }
/** Amplitudes of harmonics 1 to n of a shape, from the definition of phase distortion by a 4,096-point sum. d is the phase step at twice the rate. */
function theory(shape, m, d, peak, n) {
  const N = 4096, k = Math.min(Math.max(0.5 * (1 - m), 4 * d), 0.5), kp = Math.min(Math.max(k, 6 * d, 0.04), 0.5), y = Array.from({ length: N }, (_, i) => {
    const p = i / N, win = [1 - p, 1 - Math.abs(2 * p - 1), p < 0.5 ? 1 : 2 - 2 * p][shape - 3]
    if (shape > 2) return 1.25 * win * (1 - Math.cos(2 * Math.PI * p * Math.min(1 + m * (peak - 1), 1 / (6 * d))))
    const q = shape === 0 ? (p < k ? 0.5 * p / k : 0.5 + 0.5 * (p - k) / (1 - k)) : shape === 1 ? (p < 0.5 ? Math.min(0.5 * p / k, 0.5) : 0.5 + Math.min(0.5 * (p - 0.5) / k, 0.5)) : Math.min(0.5 * p / kp, 1)
    return -Math.cos(2 * Math.PI * q) * (shape === 1 ? 0.8 : 1)
  })
  return Array.from({ length: n }, (_, h) => { let a = 0, b = 0; for (let i = 0; i < N; i++) { const w = 2 * Math.PI * (h + 1) * i / N; a += y[i] * Math.cos(w); b += y[i] * Math.sin(w) } return 2 / N * Math.hypot(a, b) })
}
const SHAPES = ['Saw', 'Square', 'Pulse', 'Reso Saw', 'Reso Tri', 'Reso Wide']

test('one note at velocity 100 peaks between -18 and -9 dBFS over four octaves, and an eight-note chord does not pass full scale by much', () => {
  const got = [36, 48, 60, 72, 84].map(k => { const p = new Patch('bend_m'); p.note(k, 100); const a = M.db(Math.max(...p.process([], 24000).map(y => M.peak(y)))); assert.ok(a > -18 && a < -9, `key ${k}: ${a}`); return a.toFixed(1) })
  const p = new Patch('bend_m'); for (const k of [36, 48, 55, 60, 64, 67, 72, 76]) p.note(k, 100); const a = M.db(Math.max(...p.process([], 48000).map(y => M.peak(y)))); assert.ok(a < 0.5, `${a}`); console.log(`# default peaks ${got.join(', ')} dBFS, eight keys at velocity 100 ${a.toFixed(1)} dBFS`)
})
test('Bend at 0 is a sine; bent, every shape has the harmonics that its phase curve predicts', () => {
  for (const shape_a of [0, 1, 2]) assert.ok(M.thd(voiceOf({ ...plain, shape_a }).on(57).run(1)[0], 220, { from: 24000 }) < 1e-5, SHAPES[shape_a])
  let worst = 0; for (let s = 0; s < 6; s++) for (const m of [0.5, 0.8, 1]) {
    const y = voiceOf({ ...plain, shape_a: s, warp: 100 * m, peak: 9.5 }).on(57).run(1)[0], want = theory(s, m, 220 / 96000, 9.5, 40), top = Math.max(...want)
    want.forEach((a, h) => { if (a < 0.01 * top || h > 39) return; const e = M.db(M.tone(y, 220 * (h + 1), { from: 24000 }).amp / 0.115 / a); worst = Math.max(worst, Math.abs(e)); near(e, 0, 0.1, `${SHAPES[s]}, bend ${m}, harmonic ${h + 1}`) })
  }
  console.log(`# harmonics to 8.8 kHz within ${worst.toFixed(3)} dB of the phase curves`)
})
test('the Reso shapes ring at Peak when Bend is at 100, and slide there from the first harmonic', () => {
  const top = (s, warp, peak) => { const y = voiceOf({ ...plain, shape_a: s, warp, peak }).on(45).run(1)[0], a = Array.from({ length: 40 }, (_, h) => M.tone(y, 110 * (h + 1), { from: 24000 }).amp); a[0] = 0; return 1 + a.indexOf(Math.max(...a)) }
  for (const s of [3, 4, 5]) { assert.equal(top(s, 100, 12), 12, SHAPES[s]); assert.equal(top(s, 100, 24), 24); assert.equal(top(s, 50, 21), 11) }
})
test('aliasing: the loudest wrong tone at full Bend, against the same formula without its two safeguards', () => {
  const at = (s, k, c = code) => alias(voiceOf({ ...plain, shape_a: s, warp: 100 }, 48000, c).on(k).run(0.6)[0], hz(k), { from: 6000 }), naive = swap('4 * d), 0.5)', '0.01), 0.5)', swap('return 0.5 * (p + q);', 'return newer + 0 * (p + q);', swap('max(6 * d, 0.04)', '0.02')))
  const low = [], high = []; for (let s = 0; s < 6; s++) { const a = at(s, 60), b = at(s, 84); low.push(a); high.push(b); assert.ok(a < -72, `${SHAPES[s]} C3 ${a}`); assert.ok(b < -65, `${SHAPES[s]} C5 ${b}`) }
  const far = [3, 4, 5].map(s => alias(voiceOf({ ...plain, shape_a: s, warp: 100, peak: 32 }).on(96).run(0.6)[0], hz(96), { from: 6000 })); far.forEach(v => assert.ok(v < -58, `Peak 32 at C6: ${v}`))
  const was = at(0, 84, naive); assert.ok(high[0] < was - 20, `${high[0]} against ${was}`); console.log(`# alias at C3: ${low.map(v => v.toFixed(0)).join(', ')} dB; at C5: ${high.map(v => v.toFixed(0)).join(', ')} dB; Reso shapes at C6 with Peak 32: ${far.map(v => v.toFixed(0)).join(', ')} dB; saw at C5 without safeguards ${was.toFixed(0)} dB`)
})
test('the halfband that ends the oversampling: flat to 18 kHz, and tones above 28 kHz are gone by 75 dB', () => {
  const at = f => { const s = k => `sin(twopi * ${f} * (2 * elapsed + ${k}) / (2 * samplerate))`, y = voiceOf(plain, 48000, swap('out2 = nodc(right);', `out2 = half(${s(0)}, ${s(1)});`)).run(0.3)[1]; return M.db(M.rms(y, 4800) * Math.SQRT2) }
  for (const f of [100, 5000, 12000, 18000]) near(at(f), 0, 0.02, `${f} Hz`); for (const f of [28500, 30000, 35000, 45000]) assert.ok(at(f) < -74, `${f} Hz: ${at(f)}`)
})
test('notes are in tune at every sample rate; Interval, Detune and pitch bend move the pitch by what they say', () => {
  let worst = 0; for (const sr of [44100, 48000, 96000]) for (const [k, q, st] of [[36, {}, 0], [69, {}, 0], [60, { bend: 2 }, 2], [60, { balance: 100, interval: 7 }, 7], [60, { balance: 100, detune: 25 }, 0.25], [60, { balance: 100, interval: -24 }, -24]]) { const c = cents(pitch(voiceOf({ ...plain, ...q }, sr).on(k).run(1)[0], hz(k + st), 0.3, 0.9, sr), hz(k + st)); worst = Math.max(worst, Math.abs(c)); near(c, 0, 0.2, JSON.stringify(q)) } console.log(`# largest tuning error ${worst.toFixed(4)} cents`)
})
test('Line Mix holds the power, Ring leaves only the sum and the difference of the lines', () => {
  const f = [hz(57), hz(64)], y = q => voiceOf({ ...plain, interval: 7, ...q }).on(57).run(1.5)[0], amp = (z, h) => M.tone(z, h, { from: 24000 }).amp / 0.115
  for (const balance of [0, 25, 50, 100]) { const z = y({ balance }); near(amp(z, f[0]), Math.cos(balance * Math.PI / 200), 0.003); near(amp(z, f[1]), Math.sin(balance * Math.PI / 200), 0.003) }
  const z = y({ balance: 50, ring: 100 }); near(amp(z, f[1] - f[0]), 0.5, 0.005); near(amp(z, f[0] + f[1]), 0.5, 0.005); assert.ok(amp(z, f[0]) < 0.002 && amp(z, f[1]) < 0.002)
})
test('Env Bend starts each note further bent and falls away over Decay; below 0 it starts rounder', () => {
  const c = swap('out2 = nodc(right);', 'out2 = m;'), run = q => voiceOf({ ...plain, ...q }, 48000, c).on(60).run(1.2)[1]
  for (const [warp, sweep, decay] of [[10, 60, 200], [20, 30, 1000], [70, -50, 500]]) { const y = run({ warp, sweep, decay }), at = Math.round(decay * 48); near(y[240], (warp + sweep * Math.exp(-15 / decay)) / 100, 0.006); near(y[at], (warp + sweep * Math.exp(-3)) / 100, 0.001, `${sweep} after ${decay} ms`) }
})
test('Attack, Decay, Sustain and Release take the time they say', () => {
  const c = swap('out2 = nodc(right);', 'out2 = env;'), run = (q, s) => voiceOf({ ...plain, ...q }, 48000, c).on(60).run(s)[1]
  for (const attack of [1, 50, 1000]) { const y = run({ attack }, 1.1); near(y[Math.round(attack * 24)], 0.5, 0.03, `attack ${attack}`); near(y[Math.round(attack * 48) + 2], 1, 0.001) }
  near(run({ attack: 1, decay: 300, sustain: 40 }, 0.301).at(-1), 0.4 + 0.6 * Math.exp(-3), 0.002); assert.ok(run({ decay: 200, sustain: 0 }, 1).at(-1) < 1e-5)
  for (const fall of [50, 1000]) { const d = voiceOf({ ...plain, fall }, 48000, c); d.on(60).run(0.1); near(M.db(d.off().run(fall / 1000)[1].at(-1)), -60, 0.1) }
})
test('Velocity scales level and Env Bend; at 0 all notes are equal', () => {
  const y = (touch, v, q = {}) => M.rms(voiceOf({ ...plain, touch, ...q }).on(60, v).run(0.3)[0]); near(M.db(y(100, 64) / y(100, 127)), M.db(64 / 127), 0.02); near(y(0, 5, { sweep: 80 }), y(0, 127, { sweep: 80 }), 1e-12)
  const c = swap('out2 = nodc(right);', 'out2 = m;'), m = v => M.peak(voiceOf({ ...plain, touch: 100, sweep: 80 }, 48000, c).on(60, v).run(0.1)[1]); near(m(64) / m(127), 64 / 127, 0.01)
})
test('Width puts line A left and line B right without changing the mono sum', () => {
  const f = [hz(57), hz(64)], y = spread => voiceOf({ ...plain, interval: 7, balance: 50, spread }).on(57).run(1), [l, r] = y(100), amp = (z, h) => M.tone(z, h, { from: 24000 }).amp; assert.ok(amp(l, f[1]) < 1e-3 * amp(l, f[0])); assert.ok(amp(r, f[0]) < 1e-3 * amp(r, f[1]))
  const o = y(0)[0]; let e = 0; o.forEach((v, i) => { e = Math.max(e, Math.abs(v - (l[i] + r[i]) / 2)) }); assert.ok(e < 1e-9, `${e}`)
})
test('in the patch: a held note that has died away gives its voice back, and takes it again when Sustain is turned up', () => {
  const p = new Patch('bend_m'), busy = () => p.poly.voices.filter(v => v.active).length, rest = () => p.poly.voices.filter(v => v.muted).length; p.set('sustain', 0); p.set('decay', 100); p.note(60, 100); p.process([], 4800); assert.equal(busy(), 1)
  p.process([], 96000); assert.equal(busy(), 0); assert.equal(rest(), 8); p.set('sustain', 80); assert.ok(M.peak(p.process([], 48000)[0]) > 0.01); assert.equal(busy(), 1); assert.equal(rest(), 7)
})
test('in the patch: equal notes sound equal, eight voices, release frees them, a ninth note steals, silence before the first note', () => {
  const p = new Patch('bend_m'); assert.equal(p.poly.voices.length, 8); assert.equal(M.peak(p.process([], 4800)[0]), 0); p.set('fall', 100); p.note(60, 100); const a = p.process([], 4800)[0]; p.note(60, 0); p.process([], 24000); p.note(60, 100); const b = p.process([], 4800)[0]; let e = 0; a.forEach((v, i) => { e = Math.max(e, Math.abs(v - b[i])) }); assert.ok(e < 1e-6, `${e}`)
  for (let k = 0; k < 9; k++) p.note(48 + k, 100); p.process([], 4800); assert.equal(p.poly.voices.filter(v => v.active).length, 8); for (const k of [60, ...Array.from({ length: 9 }, (_, i) => 48 + i)]) p.note(k, 0); p.process([], 24000); assert.equal(p.poly.voices.filter(v => v.active).length, 0); assert.ok(M.peak(p.process([], 4800)[0]) < 1e-5)
})
test('no DC, sample rates agree, nothing clicks: not a stolen voice, not a control', () => {
  for (let s = 0; s < 6; s++) near(M.mean(voiceOf({ ...plain, shape_a: s, warp: 77 }).on(57).run(2)[0], 24000, 72000), 0, 0.0002, SHAPES[s])
  // No shape carries an offset, which the envelope would turn into a thump at the start of a note.
  for (let s = 0; s < 6; s++) { const v = M.db(M.tone(voiceOf({ ...plain, shape_a: s, warp: 100 }).on(84).run(0.1)[0], 20, { to: 4800 }).amp); assert.ok(v < -90, `${SHAPES[s]} thump ${v}`) }
  const r = [44100, 48000, 96000].map(sr => M.db(M.rms(voiceOf({}, sr).on(48).run(1)[0]))); near(r[0], r[1], 0.1); near(r[2], r[1], 0.1)
  const base = { ...plain, shape_a: 0, shape_b: 1, warp: 30, balance: 40, attack: 5 }; for (const [k, v] of [['level', -24], ['warp', 90], ['balance', 100], ['ring', 100], ['peak', 30], ['spread', 100], ['sweep', 100], ['detune', 50]]) { let worst = 0; for (const at of [0.5, 0.5011, 0.5023, 0.5034]) { const d = voiceOf(base).on(48), y = d.run(at)[0], a = M.maxStep(y, 14400); d.set(k, v); const b = M.maxStep(M.concat(y.subarray(-1), d.run(0.05)[0])); d.run(0.1); worst = Math.max(worst, b / Math.max(a, M.maxStep(d.run(0.2)[0]))) } assert.ok(worst < 1.5, `${k}: ${worst}`) }
  const d = voiceOf(base).on(48), y = d.run(0.5033)[0], b = M.maxStep(M.concat(y.subarray(-1), d.on(55).run(0.1)[0])); assert.ok(b < 2 * M.maxStep(y, 14400), 'steal')
})
test('every extreme stays finite and bounded', () => {
  const r = M.extremes(p => { const d = compile(code, { params: p }), go = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) d.set('strike', n + 1); return go(x, m) }; return d }, { limit: 5, seconds: 0.2 }); assert.deepEqual(r.fail, []); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)}, with Output at +12 dB`)
})
test('the display follows the controls and draws at every extreme', () => {
  const p = new Patch('bend_m'); assert.match(p.hero.paint(), /Saw \+ Reso Saw/); for (const [k, v] of [['warp', 60], ['shape_a', 2], ['shape_a', 4], ['shape_b', 1], ['peak', 30], ['ring', 80], ['interval', 12], ['balance', 10], ['sweep', -20]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})
