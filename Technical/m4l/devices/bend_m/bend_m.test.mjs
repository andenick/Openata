import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import * as M from '../../genexpr/measure.mjs'

import { operations } from '../tine_m/rig.mjs'
import { MENUS, Rig, SR, TEN, alone, before, below, cents, everySample, gen, hands, hz, loudness, near, presetsOf, pressed, reach, ready, rough, same, top, voiceCode, voiceOf as voiceOf_ } from './rig.mjs'

const code = voiceCode('bend_m'), rig = (p, o) => ready('bend_m', p, o)
/** Swap one piece of the voice's code, and insist that it was there. */
const swap = (a, b, c = code) => { assert.ok(c.includes(a), a); return c.replace(a, b) }
const voiceOf = (p = {}, sr = 48000, c = code) => voiceOf_('bend_m', p, sr, c)
/** Frequency of one partial from its phase advance between two windows: first over 40 ms, which cannot miss a cycle within 12 Hz, then over the whole span.
    A tone elsewhere would pass for this one, a whole turn away, so there has to be one at the guess. */
const advance = (y, guess, a, n, sr) => { const at = i => M.tone(y, guess, { sr, from: i, to: i + n }).phase; let d = (at(a + n) - at(a)) / (2 * Math.PI) - guess * n / sr; d -= Math.round(d); return guess + d * sr / n }
const pitch = (y, guess, from, to, sr = 48000) => { const a = Math.round(from * sr); assert.ok(M.tone(y, guess, { sr, from: a, to: a + Math.round(0.04 * sr) }).amp > 0.1 * M.rms(y, a, a + Math.round(0.04 * sr)), `no tone at ${guess} Hz`); return advance(y, advance(y, guess, a, Math.round(0.04 * sr), sr), a, Math.floor((to - from) * sr / 2), sr) }
/** Strongest partial that is not a harmonic of f0, in dB below the strongest harmonic. FFT with a 4-term Blackman-Harris window. */
function alias(x, f0, { sr = 48000, from = 0, n = 16384, low = 30, top = 20000 } = {}) {
  const re = new Float64Array(n), im = new Float64Array(n)
  for (let i = 0, j = 0; i < n; i++) { const a = 2 * Math.PI * i / n; re[j] = x[from + i] * (0.35875 - 0.48829 * Math.cos(a) + 0.14128 * Math.cos(2 * a) - 0.01168 * Math.cos(3 * a)); let m = n >> 1; while (m && j & m) { j ^= m; m >>= 1 } j |= m }
  for (let s = 2; s <= n; s *= 2) for (let k = 0; k < s / 2; k++) { const c = Math.cos(-2 * Math.PI * k / s), d = Math.sin(-2 * Math.PI * k / s); for (let i = k; i < n; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } }
  let tone = 0, rest = 0; for (let i = Math.ceil(low * n / sr); i < top * n / sr; i++) { const a = Math.hypot(re[i], im[i]), h = Math.max(1, Math.round(i * sr / n / f0)); if (Math.abs(i - h * f0 * n / sr) <= 6) tone = Math.max(tone, a); else rest = Math.max(rest, a) }
  return M.db(rest / tone)
}
const plain = { shape_a: 0, shape_b: 0, warp: 0, sweep: 0, balance: 0, detune: 0, ring: 0, interval: 0, attack: 1, sustain: 100, touch: 0, width: 0 }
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

test('a key without a gesture sounds as it did before every finger had a voice of its own', () => {
  const e = before('bend_m'); console.log(`# largest difference to the old device in ${e.length} phrases, 20 samples each: ${Math.max(...e).toExponential(1)}`)
})
test('one note at velocity 100 peaks between -18 and -9 dBFS over four octaves, and an eight-note chord stays below full scale', () => {
  const got = [36, 48, 60, 72, 84].map(k => { const p = new Patch('bend_m'); p.send(0x90, k, 100); const a = M.db(Math.max(...p.process([], 24000).map(y => M.peak(y)))); assert.ok(a > -18 && a < -9, `key ${k}: ${a}`); return a.toFixed(1) })
  const p = new Patch('bend_m'); for (const k of [36, 48, 55, 60, 64, 67, 72, 76]) p.send(0x90, k, 100); const a = M.db(Math.max(...p.process([], 48000).map(y => M.peak(y)))); below(a, -0.17); console.log(`# default peaks ${got.join(', ')} dBFS, eight keys at velocity 100 ${a.toFixed(1)} dBFS`)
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
  const f = [hz(57), hz(64)], y = width => voiceOf({ ...plain, interval: 7, balance: 50, width }).on(57).run(1), [l, r] = y(100), amp = (z, h) => M.tone(z, h, { from: 24000 }).amp; assert.ok(amp(l, f[1]) < 1e-3 * amp(l, f[0])); assert.ok(amp(r, f[0]) < 1e-3 * amp(r, f[1]))
  const o = y(0)[0]; let e = 0; o.forEach((v, i) => { e = Math.max(e, Math.abs(v - (l[i] + r[i]) / 2)) }); assert.ok(e < 1e-9, `${e}`)
})
test('in the patch: a held note that has died away gives its voice back, and takes it again when Sustain is turned up', () => {
  const d = rig({ sustain: 0, decay: 100 }), busy = () => d.poly.voices.filter(v => v.active).length; d.down(60); d.run(0.1); assert.equal(busy(), 1)
  d.run(2); assert.equal(busy(), 0); assert.equal(d.playing, 0); d.set('sustain', 80); assert.ok(M.peak(d.run(1)[0]) > 0.01); assert.equal(busy(), 1); assert.equal(d.playing, 1)
})
test('in the patch: equal notes sound equal, sixteen voices, the seventeenth note takes one, but never the lowest, release frees them', () => {
  const d = rig({ fall: 100 }); assert.equal(d.poly.voices.length, 16); assert.equal(top(d.run(0.1)), 0); d.down(60); const a = d.run(0.1)[0]; d.up(60); d.run(1); d.down(60); const again = d.run(0.1)[0]; below(M.peak(a.map((v, i) => v - again[i])), 1e-6); d.up(60)
  for (let k = 0; k < 17; k++) { d.down(48 + k); d.run(0.002) } d.run(0.1); assert.equal(d.playing, 16); assert.ok(d.keys.some(v => v.pitch === 48) && d.keys.some(v => v.pitch === 64)); for (let k = 0; k < 17; k++) d.up(48 + k); d.run(1); assert.equal(d.playing, 0); assert.equal(top(d.run(0.1)), 0)
})
test('no DC, sample rates agree, nothing clicks: not a stolen voice, not a control', () => {
  for (let s = 0; s < 6; s++) near(M.mean(voiceOf({ ...plain, shape_a: s, warp: 77 }).on(57).run(2)[0], 24000, 72000), 0, 0.0002, SHAPES[s])
  // No shape carries an offset, which the envelope would turn into a thump at the start of a note.
  for (let s = 0; s < 6; s++) { const v = M.db(M.tone(voiceOf({ ...plain, shape_a: s, warp: 100 }).on(84).run(0.1)[0], 20, { to: 4800 }).amp); assert.ok(v < -90, `${SHAPES[s]} thump ${v}`) }
  const r = [44100, 48000, 96000].map(sr => M.db(M.rms(voiceOf({}, sr).on(48).run(1)[0]))); near(r[0], r[1], 0.1); near(r[2], r[1], 0.1)
  const base = { ...plain, shape_a: 0, shape_b: 1, warp: 30, balance: 40, attack: 5 }; for (const [k, v] of [['level', -24], ['warp', 90], ['balance', 100], ['ring', 100], ['peak', 30], ['width', 100], ['sweep', 100], ['detune', 50]]) { let worst = 0; for (const at of [0.5, 0.5011, 0.5023, 0.5034]) { const d = voiceOf(base).on(48), y = d.run(at)[0], a = M.maxStep(y, 14400); d.set(k, v); const b = M.maxStep(M.concat(y.subarray(-1), d.run(0.05)[0])); d.run(0.1); worst = Math.max(worst, b / Math.max(a, M.maxStep(d.run(0.2)[0]))) } assert.ok(worst < 1.5, `${k}: ${worst}`) }
  const d = voiceOf(base).on(48), y = d.run(0.5033)[0], b = M.maxStep(M.concat(y.subarray(-1), d.on(55).run(0.1)[0])); assert.ok(b < 2 * M.maxStep(y, 14400), 'steal')
})
test('every extreme stays finite and bounded', () => {
  const r = M.extremes(p => { const d = compile(code, { params: p }), go = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) d.set('strike', n + 1); return go(x, m) }; return d }, { limit: 5, seconds: 0.2 }); assert.deepEqual(r.fail, []); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)}, with Output at +12 dB`)
})
test('the display follows the controls and draws at every extreme', () => {
  const p = new Patch('bend_m'); assert.match(p.hero.paint(), /Saw \+ Reso Saw/); for (const [k, v] of [['warp', 60], ['shape_a', 2], ['shape_a', 4], ['shape_b', 1], ['peak', 30], ['ring', 80], ['interval', 12], ['balance', 10], ['sweep', -20]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})

const FINGER = k => ({ bright: 0.6 * k.press / 127, whistle: (k.slide - 40) / 127, bend: k.bend, chime: 0, lean: 0, swell: 0, shake: 0 })
test('1, 4, 8, 16 and 24 notes, each with its own pressure, slide and bend: every finger changes its own note and not one sample of another', () => {
  const rows = []; for (const n of [1, 4, 8, 16, 24]) { const r = alone('bend_m', n, {}, FINGER); below(r.peak, 0.98); assert.ok(r.least > 0.01, `${n}: a finger did nothing`); rows.push(`${n}: ${r.sounding} sound, peak ${M.db(r.peak).toFixed(1)} dBFS`) }
  console.log('#', rows.join('; '))
})
test('pressure bends the wave, slide moves the ringing peak by two octaves, side bends, the strip bends all, the wheel shakes', () => {
  const upper = (act, p = {}) => { const d = rig({ sweep: 0, sustain: 100, ...p }); d.down(45, 100, 1).down(64, 100, 2); act(d); d.run(0.2); d.run(0.5, true); return d.keys.map(k => d.each[k.i][0]) }
  const rich = (y, k) => M.db(Math.hypot(...[2, 3, 4, 5, 6, 7, 8, 9, 10].map(n => M.tone(y, n * hz(k)).amp)) / M.tone(y, hz(k)).amp), none = upper(() => {}), hard = upper(d => d.press(127, 1)), half = upper(d => d.press(64, 1))
  assert.ok(rich(hard[0], 45) > rich(half[0], 45) + 1 && rich(half[0], 45) > rich(none[0], 45) + 1, 'pressure'); same(hard[1], none[1], 'the other note'); const all = upper(d => d.press(127)); assert.ok(rich(all[1], 64) > rich(none[1], 64) + 2, 'channel 1 speaks for all')
  // The strongest harmonic of a resonant line at full Bend is its Peak.
  const peak = act => { const y = upper(d => act(d), { shape_a: 3, balance: 0, warp: 100, peak: 8, detune: 0 })[0], a = Array.from({ length: 40 }, (_, h) => M.tone(y, 110 * (h + 1)).amp); a[0] = 0; return 1 + a.indexOf(Math.max(...a)) }
  assert.equal(peak(() => {}), 8); assert.equal(peak(d => d.cc(74, 127, 1)), 32); assert.equal(peak(d => d.cc(74, 64, 1)), Math.round(8 * 4 ** (64 / 127))); const landed = rig({ shape_a: 3, balance: 0, warp: 100 }); landed.cc(74, 100, 1); landed.down(45, 100, 1); assert.equal(landed.keys[0].told.whistle ?? 0, 0, 'where the finger lands is the middle')
  const tune = act => upper(act, { balance: 0, warp: 10 }).map((y, i) => 12 * Math.log2(pitch(y, hz([45, 64][i]) * 2 ** (goal[i] / 12), 0, 0.5) / hz([45, 64][i]))); let goal = [7, 0]; tune(d => d.bend(7, 1)).forEach((x, i) => near(x, goal[i], 0.01, 'side')); goal = [-2, -2]; tune(d => d.bend(-2)).forEach((x, i) => near(x, goal[i], 0.01, 'strip'))
})
test('every goal of the menus does what it says: Ring, Mix, Level, Shake, Pitch, and Off does nothing', () => {
  const go = (goal, amt, p = {}, x = 127) => { const d = rig({ sweep: 0, sustain: 100, detune: 0, interval: 7, warp: 0, shape_b: 0, touch: 0, width: 0, press_to: goal, press_amt: amt, ...p }); d.press(x); d.down(57); d.run(0.2); return d.run(1)[0] }, amp = (y, f) => M.tone(y, f).amp / 0.115, [a, b] = [hz(57), hz(64)]
  same(go(0, 100), go(0, 0), 'Off'); near(amp(go(4, 100), a + b), 0.5 * 1.65, 0.01, 'Ring'); near(amp(go(5, 55), b), 1, 0.01, 'Mix up'); near(amp(go(5, -45), a), 1, 0.01, 'Mix down'); near(M.db(M.rms(go(6, 100)) / M.rms(go(6, 0))), 6.02, 0.05, 'Level doubles')
  below(M.peak(go(6, -100)), 1e-6, 'Level down to nothing'); below(M.peak(go(6, 100, { rest: 0 }, 0)), 1e-6, 'Rest Level 0 is silent'); near(M.db(M.rms(go(6, 100, { rest: 0 }, 127)) / M.rms(go(6, 0))), 0, 0.05, 'and full when pressed'); assert.ok(amp(go(1, 100, { balance: 0 }), 2 * a) > 0.9, 'Pitch, an octave')
  // Shake: the swing of the pitch, from the phase of a sine read in short windows.
  const y = go(7, 100, { balance: 0 }), f = []; for (let i = 0; i + 1920 <= y.length; i += 480) { const p = M.tone(y, a, { from: i, to: i + 1440 }).phase, q = M.tone(y, a, { from: i + 480, to: i + 1920 }).phase; let d = (q - p) / 2 / Math.PI - a * 0.01; d -= Math.round(d); f.push(cents(a + d * 100, a)) }
  const swing = (Math.max(...f) - Math.min(...f)) / 2; assert.ok(swing > 45 && swing < 62, `Shake ${swing} cents`); let turns = 0; for (let i = 1; i < f.length; i++) if (f[i - 1] < 0 && f[i] >= 0) turns++; near(turns, 5.6, 1); console.log(`# full Shake swings ${swing.toFixed(0)} cents to each side`)
})
test('the vibrato of every note begins at rest and rises first, whenever it is struck', () => {
  const p = { warp: 0, sweep: 0, balance: 0, detune: 0, sustain: 100 }, span = { from: 4056, to: 4536 }, go = (wait, shake) => { const d = voiceOf({ ...p, shake }); d.run(wait); d.on(57); return M.tone(d.run(0.1)[0], hz(57), span).phase / (2 * Math.PI) }
  // Half a swing upwards: the note gains the area under it.
  for (const wait of [0, 0.03, 0.07, 0.11]) { const d = go(wait, 1) - go(wait, 0); near(d - Math.round(d - 0.45), hz(57) * 0.6 * Math.LN2 / 12 / (Math.PI * 5.6), 0.05, `after ${wait} s`) }
})
test('one key plays a chord, a strum follows, and the finger on the key moves every note of it and no other', () => {
  const d = rig({ chord: 4 }), told = () => d.keys.map(v => [v.pitch, +(v.told.bright ?? 0).toFixed(3)])
  d.down(48, 90, 1).down(60, 90, 2).press(127, 2); assert.deepEqual(told(), [[48, 0], [52, 0], [55, 0], [60, 0.6], [64, 0.6], [67, 0.6]]); d.up(60, 2).up(48, 1); assert.deepEqual(told(), [])
  d.set('strum', 100); d.down(48); d.run(0.05); assert.equal(told().length, 1); d.run(0.2); assert.equal(told().length, 3); d.up(48); d.set('songs', 2); assert.equal(d.params.chord.value, 4, 'a preset leaves the chord to the player')
})
test('Voices: Mono strikes again, Legato slides without a blow, and Glide is the time of the slide', () => {
  const play = (mode, glide) => { const d = rig({ mode, glide, sweep: 0, warp: 0, balance: 0, sustain: 40, decay: 60 }); d.down(48); d.run(0.5); const a = M.rms(d.run(0.05)[0]); d.down(60); const s = d.run(0.02)[0], b = M.rms(s); d.run(0.5); const y = d.run(0.4)[0]; assert.equal(d.playing, 1); near(cents(pitch(y, hz(60), 0, 0.4), hz(60)), 0, 0.5); d.up(60); d.run(0.6); near(cents(pitch(d.run(0.4)[0], hz(48), 0, 0.4), hz(48)), 0, 0.5, 'back to the key still held'); return M.db(b / a) }
  assert.ok(play(1, 0) > 5, 'Mono strikes'); near(play(2, 0), 0, 1, 'Legato does not')
  for (const mode of [1, 2]) { const d = rig({ mode, glide: 2000, sweep: 0, warp: 0, balance: 0, sustain: 100 }); d.down(48); d.run(0.3); d.down(60); d.run(2 / 3 - 0.05); const y = d.run(0.1)[0], up = []; for (let i = 1; i < y.length; i++) if (y[i - 1] < 0 && y[i] >= 0) up.push(i - y[i] / (y[i] - y[i - 1])); const f = SR * (up.length - 1) / (up.at(-1) - up[0]); near(12 * Math.log2(f / hz(48)), 12 * (1 - Math.exp(-1)), 0.5, 'a third of Glide') }
})
test('every preset is reached from its menu, sounds, stays within 3 dB of the others and below full scale with ten hard notes and all fingers down', () => {
  const all = presetsOf('bend_m'), rows = [], tops = []; assert.ok(all.length >= 25); assert.equal(new Set(all.map(p => p.name)).size, all.length); for (const g of MENUS) assert.ok(all.filter(p => p.group === g).length >= 5, g)
  for (const p of [null, ...all]) {
    const d = rig(), alone_ = ['Mono', 'Legato'].includes(p?.values.mode); if (p) d.set(p.group, p.place); d.run(0.2)
    if (p) for (const [k, v] of Object.entries(p.values)) { const c = d.params[k]; assert.equal(c.value, c.spec.parameter_enum ? c.spec.parameter_enum.indexOf(v) : v, `${p.name}: ${k}`) }
    if (p?.values.rest !== undefined) d.press(90); for (const k of alone_ ? [p.group === 'songs' || /Lead|Lip|Thin/.test(p.name) ? 60 : 36] : [60, 64, 67, 71]) d.down(k, 92)
    const y = d.run(0.8); let l = -99; for (let i = 0; i + 19200 <= y[0].length; i += 9600) l = Math.max(l, loudness(y.map(c => c.subarray(i, i + 19200)))); rows.push([p?.name ?? 'as it opens', l, alone_])
    d.press(127).cc(74, 127).cc(1, 127); for (const k of TEN) d.down(k, 127); const z = d.run(0.4); assert.ok(M.finite(...z)); tops.push(M.db(top(z))); below(tops.at(-1), -0.17, rows.at(-1)[0]); assert.deepEqual(d.errors(), [])
  }
  const l = rows.map(r => r[1]); below(Math.max(...l) - Math.min(...l), 5); for (const one of [true, false]) { const x = rows.filter(r => r[2] === one).map(r => r[1]); below(Math.max(...x) - Math.min(...x), 3, one ? 'one voice' : 'chords') }
  console.log(`# ${all.length} presets, loudest 0.4 s at ${Math.min(...l).toFixed(1)} to ${Math.max(...l).toFixed(1)} LUFS; ten notes at 127 with all fingers down peak at up to ${Math.max(...tops).toFixed(2)} dBFS`)
})
test('a full press never makes a chord quieter, as it opens and in every preset', () => {
  const all = pressed('bend_m', 0.5); for (const [name, x] of all) assert.ok(x > -1, `${name}: ${x} LU`); console.log(`# a full press adds ${all[0][1].toFixed(1)} LU as it opens, ${Math.min(...all.map(x => x[1])).toFixed(1)} at least, ${Math.max(...all.map(x => x[1]).filter(isFinite)).toFixed(1)} at most`)
})
test('no knob position passes full scale or gets stuck: 30 random settings, mostly at their ends, 24 notes at 127, all fingers down', () => {
  let s = 7; const rnd = () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296; let most = 0
  for (let i = 0; i < 30; i++) {
    const set = {}, spec = new Rig('bend_m').params; for (const [id, c] of Object.entries(spec)) if (!MENUS.includes(id)) { const lo = c.spec.parameter_mmin ?? 0, hi = c.spec.parameter_enum ? c.spec.parameter_enum.length - 1 : c.spec.parameter_mmax; set[id] = rnd() < 0.4 ? lo : rnd() < 0.7 ? hi : lo + (hi - lo) * rnd(); if (c.spec.parameter_enum || c.spec.parameter_type === 1) set[id] = Math.round(set[id]) }
    const d = rig({ ...set, fall: 60 }); d.press(127).cc(74, rnd() < 0.5 ? 127 : 0).cc(1, 127).bend(rnd() < 0.5 ? 2 : -2); for (let k = 0; k < 24; k++) d.down(24 + 4 * k, 127); const y = d.run(0.3); assert.ok(M.finite(...y)); most = Math.max(most, top(y)); d.cc(120, 0); d.run(1.4); assert.equal(d.playing, 0, `setting ${i}`); assert.equal(top(d.run(0.05)), 0); assert.deepEqual(d.errors(), [])
  }
  below(most, 0.98); console.log(`# highest peak ${M.db(most).toFixed(2)} dBFS`)
})
test('a finger arrives in time: bend within 5 ms, everything else within 15 ms, and letting go fast or slowly changes nothing', () => {
  const r = reach('bend_m', { warp: 0, sweep: 0, balance: 0, detune: 0, sustain: 100 }, 6); near(r.bend, 5, 1, 'bend'); near(r.level, 12, 3, 'Level'); near(r.last, 2, 0.01); console.log(`# bend arrives after ${r.bend.toFixed(1)} ms, Level after ${r.level.toFixed(0)} ms`)
  const end = v => { const d = rig({ fall: 300 }); d.down(57, 100, 1); d.run(0.1); d.up(57, 1, v); return d.run(0.2)[0] }; same(end(127), end(1), 'release velocity')
})
test('no finger clicks, nor does taking a voice', () => {
  // Round waves, so that a jump has nowhere to hide. Compared with the same sound before and after the move.
  const calm = { warp: 0, sweep: 0, shape_b: 1, interval: 12, detune: 0, sustain: 100, attack: 30, fall: 60 }, rows = {}
  for (const [name, p, act] of [['Bend', {}, d => d.press(127)], ['Ring', { press_to: 4, press_amt: 100 }, d => d.press(127)], ['Mix', { press_to: 5, press_amt: 100 }, d => d.press(127)], ['Level', { press_to: 6, press_amt: 100 }, d => d.press(127)], ['Shake', { press_to: 7, press_amt: 100 }, d => d.press(127)], ['Peak', { shape_a: 3, warp: 40, peak: 6 }, d => d.cc(74, 60)], ['wheel', {}, d => d.cc(1, 127)], ['strip', {}, d => d.bend(2)]]) {
    let worst = 0; for (const at of [0.5, 0.5011, 0.5023]) { const d = rig({ ...calm, ...p }); d.down(48, 110); d.run(at); const x = d.run(0.1)[0]; act(d); const y = d.run(0.1)[0]; d.run(0.2); const z = d.run(0.2)[0]; worst = Math.max(worst, M.seam(x, y) / Math.max(M.maxStep(x), M.maxStep(z))) } rows[name] = worst; below(worst, 1.6, name)
  }
  const d = rig({ ...calm, mode: 1 }); d.down(48, 110); d.run(0.5033); const x = d.run(0.1)[0]; d.down(55, 110); const y = d.run(0.1)[0]; rows['a new key on the same voice'] = M.seam(x, y) / Math.max(M.maxStep(x), M.maxStep(y.subarray(2400))); below(rows['a new key on the same voice'], 1.6)
  console.log('# largest step against the steady sound:', Object.entries(rows).map(([k, v]) => `${k} ${v.toFixed(2)}`).join(', '))
})
test('load: silence is free, a line that nobody hears is not worked out, and sixteen notes cost less than eight did', () => {
  const d = rig(), was = d.ran; assert.equal(d.playing, 0); assert.equal(top(d.run(1)), 0); assert.equal(d.ran, was, 'silent voices cost nothing'); d.down(60).down(64); d.run(0.1); assert.equal(d.playing, 2); d.up(60).up(64); d.run(1.6); assert.equal(d.playing, 0); assert.equal(top(d.run(0.1)), 0); d.press(90).cc(74, 10).cc(1, 99).bend(1); d.run(0.05); assert.equal(d.playing, 0, 'a finger without a note wakes nobody')
  const v = everySample(code, operations, c => /use_a|use_b/.test(c) ? 1 : null), b = everySample(gen('bend_m', 'bus'), operations), one = everySample(code, operations, c => /use_a/.test(c) ? 1 : /use_b/.test(c) ? 0 : null)
  below(v.dear, 1, 'sines, powers and the like for each sample'); below(v.plain, 420); below(one.plain, v.plain - 60); below(16 * v.weighed + b.weighed, 8 * 850, 'the whole chord'); console.log(`# for each sample: voice ${v.plain.toFixed(0)} simple operations, ${v.divide.toFixed(1)} divisions or roots, ${v.dear.toFixed(2)} dear ones; with one line ${one.plain.toFixed(0)}; bus ${b.plain.toFixed(0)}`)
})
test('the display follows the finger on the latest note', () => { const d = rig(), a = d.hero.paint(); d.down(60); d.run(0.1); assert.equal(d.hero.paint(), a, 'a key alone changes nothing'); d.press(127); d.run(0.1); const b = d.hero.paint(); assert.notEqual(b, a); d.cc(74, 127); d.run(0.1); assert.equal(typeof d.hero.paint(), 'string')
  const e = rig(); e.down(48, 100, 1).down(60, 100, 2).press(20, 1).press(127, 2); e.run(0.1); near(e.hero.g.V.finger[0], 0.6, 1e-6, 'the finger on the latest note'); e.press(0, 2); e.run(0.1); near(e.hero.g.V.finger[0], 0, 1e-6) })
