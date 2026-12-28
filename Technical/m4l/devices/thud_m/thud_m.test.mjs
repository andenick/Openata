import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { compile } from '../../genexpr/genexpr.mjs'
import * as M from '../../genexpr/measure.mjs'
import { Hands, SR, asBefore, apart, load, loudness, top, voiceCode } from '../anvil_m/hands.mjs'

const code = voiceCode('thud_m')
/** A bare sine: nothing but pitch and level, so theory applies. */
const plain = { punch: 0, click: 0, drive: 0, tone: 18000, hold: 400, decay: 4000, keys: 2 }
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
let count = 0
const voiceOf = (p = {}, sr = 48000) => { const d = compile(code, { sr, params: p }); return Object.assign(d, { on: (k, v = 127) => { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d }, off: () => { d.set('velocity', 0); return d }, run: s => d.process([], Math.round(s * sr)) }) }
const hit = (p, { key = 36, vel = 127, s = 1, sr = 48000 } = {}) => voiceOf(p, sr).on(key, vel).run(s)[0]
/** Pitch from rising zero crossings between two times. */
const pitch = (y, a, b, sr = 48000) => { const z = []; for (let i = Math.round(a * sr) + 1; i < b * sr; i++) if (y[i - 1] < 0 && y[i] >= 0) z.push(i - y[i] / (y[i] - y[i - 1])); return (z.length - 1) * sr / (z.at(-1) - z[0]) }
/** Strongest partial that is not a harmonic of f0, in dB below the strongest harmonic. FFT with a 4-term Blackman-Harris window. */
function alias(x, f0, { sr = 48000, from = 0, n = 16384, low = 30, top = 20000 } = {}) {
  const re = new Float64Array(n), im = new Float64Array(n)
  for (let i = 0, j = 0; i < n; i++) { const a = 2 * Math.PI * i / n; re[j] = x[from + i] * (0.35875 - 0.48829 * Math.cos(a) + 0.14128 * Math.cos(2 * a) - 0.01168 * Math.cos(3 * a)); let m = n >> 1; while (m && j & m) { j ^= m; m >>= 1 } j |= m }
  for (let s = 2; s <= n; s *= 2) for (let k = 0; k < s / 2; k++) { const c = Math.cos(-2 * Math.PI * k / s), d = Math.sin(-2 * Math.PI * k / s); for (let i = k; i < n; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } }
  let tone = 0, rest = 0; for (let i = Math.ceil(low * n / sr); i < top * n / sr; i++) { const a = Math.hypot(re[i], im[i]), h = Math.max(1, Math.round(i * sr / n / f0)); if (Math.abs(i - h * f0 * n / sr) <= 6) tone = Math.max(tone, a); else rest = Math.max(rest, a) }
  return M.db(rest / tone)
}
const swap = (a, b, c = code) => { assert.ok(c.includes(a), a); return c.replace(a, b) }
const cents = (a, b) => 1200 * Math.log2(a / b)

test('default hit at velocity 100 peaks between -18 and -9 dBFS on every C, and every Out value', () => {
  for (const k of [24, 36, 60]) { const [l, r] = new Hands('thud_m').down(k, 100).run(1), a = M.db(M.peak(l)); assert.ok(a > -18 && a < -9, `key ${k}: ${a}`); assert.deepEqual(l, r); if (k === 36) console.log(`# default peak ${a.toFixed(1)} dBFS`) }
  near(M.db(M.peak(hit({ level: -12 })) / M.peak(hit({}))), -12, 0.01)
})
test('Tune is the resting pitch, and Keys decides which keys move it, within 2 cents at every sample rate', () => {
  let worst = 0; const check = (p, key, want, sr) => { const c = cents(pitch(hit({ ...plain, ...p }, { key, sr }), 0.05, 0.9, sr), want); worst = Math.max(worst, Math.abs(c)); near(c, 0, 2, JSON.stringify([p, key, sr])) }
  for (const sr of [44100, 48000, 96000]) for (const tune of [30, 49, 120]) check({ tune }, 36, tune, sr)
  for (const [keys, key, st] of [[0, 71, 0], [1, 24, 0], [1, 60, 0], [1, 43, 7], [1, 71, 11], [2, 36, 0], [2, 48, 12], [2, 43, 7], [3, 60, 0], [3, 55, -5]]) check({ keys, tune: 49 }, key, 49 * 2 ** (st / 12))
  console.log(`# largest tuning error ${worst.toFixed(3)} cents`)
})
test('Punch, Sweep and Curve give the pitch fall of the formula', () => {
  // The phase is the integral of the pitch, so the times of the zero crossings prove the whole curve.
  for (const [punch, sweep, curve] of [[24, 100, 50], [48, 60, 0], [36, 200, 100]]) {
    const y = hit({ ...plain, punch, sweep, curve }), k = 0.05 + 0.09 * curve, e = Math.exp(-k), hz = t => 49 * 2 ** (punch * (t < sweep / 1000 ? (Math.exp(-k * t * 1000 / sweep) - e) / (1 - e) : 0) / 12)
    let phase = 0; const want = []; for (let j = 0; j < 8 * 48000 * 0.4; j++) { const q = phase + hz((j + 0.5) / 384000) / 384000; if (Math.floor(q) > Math.floor(phase)) want.push((j + 1) / 8); phase = q }
    const got = []; for (let n = 1; n < 48000 * 0.4; n++) if (y[n - 1] < 0 && y[n] >= 0) got.push(n - y[n] / (y[n] - y[n - 1]))
    assert.equal(got.length, want.length, 'cycles'); got.forEach((g, n) => near((g - want[n]) / 48, 0, 0.1, `cycle ${n}, ms`))
  }
})
test('Hold keeps the level, then Decay is the time to fall by 60 dB', () => {
  const env = (p, t) => { const y = hit({ ...plain, tune: 100, ...p }, { s: 2 }); return M.db(M.peak(y, Math.round((t - 0.01) * 48000), Math.round((t + 0.01) * 48000))) }
  for (const decay of [200, 1000, 3000]) { const a = env({ decay, hold: 0 }, 0.02), b = env({ decay, hold: 0 }, 0.12); near(a - b, 60 * 100 / decay, 0.35, `decay ${decay}`) }
  near(env({ hold: 300 }, 0.28) - env({ hold: 300 }, 0.03), 0, 0.05); assert.ok(env({ hold: 0, decay: 200 }, 0.25) < -65)
})
test('Click adds a tick around Click Tone and nothing else, and 0 removes it', () => {
  const y = (click, snap) => { const a = hit({ ...plain, click, snap }, { s: 0.2 }), b = hit({ ...plain, click: 0 }, { s: 0.2 }); return a.map((v, i) => v - b[i]) }
  assert.equal(M.peak(y(0, 3200)), 0)
  for (const snap of [1000, 3200, 8000]) { const d = y(100, snap), f = Array.from({ length: 60 }, (_, i) => 200 * 1.08 ** i), r = M.response(d, f), top = f[r.indexOf(Math.max(...r))]; near(Math.log2(top / snap), 0, 0.35, `peak at ${top} for ${snap}`); assert.ok(M.peak(d, 4000) < 0.001) }
  near(M.db(M.rms(y(100, 3200)) / M.rms(y(50, 3200))), 6.02, 0.1)
})
test('Drive keeps the peak and adds the harmonics of tanh, with little aliasing', () => {
  const y = drive => hit({ ...plain, drive }, { s: 1 }), base = M.db(M.peak(y(0), 4800, 19000)); let worst = 0
  for (const drive of [6, 12, 20, 30]) { const d = M.db(M.peak(y(drive), 4800, 19000)) - base; if (Math.abs(d) > Math.abs(worst)) worst = d; near(d, 0, 1.5, `drive ${drive}`) }
  assert.ok(M.thd(y(0).subarray(0, 19200), 49, { from: 4800 }) < 0.002)
  const g = 10 ** (12 / 20) - 1, ideal = M.sine(49, 19200).map(v => Math.tanh(v * g)), h3 = (x, a) => M.tone(x, 147, { from: a, to: a + 13714 }).amp / M.tone(x, 49, { from: a, to: a + 13714 }).amp
  near(h3(y(12), 4800), h3(ideal, 4800), 0.003)
  // Everything between the harmonics is alias. The same voice with a plain tanh is the reference.
  const naive = code.replace('(fx - f1) / d', 'tanh(x)'); assert.notEqual(naive, code)
  const fold = (c, f0, keys, key, tune) => { const d = compile(c, { params: { ...plain, drive: 30, keys, tune } }); d.set('pitch', key); d.set('velocity', 127); d.set('strike', 1); return alias(d.process([], 19000)[0], f0, { from: 1500 }) }
  const bass = fold(code, 226.7, 2, 48, 113.35), high = fold(code, 1013.1, 2, 72, 126.6375), was = fold(naive, 1013.1, 2, 72, 126.6375)
  assert.ok(bass < -85, `${bass}`); assert.ok(high < -65, `${high}`); assert.ok(high < was - 10, `${high} against ${was}`)
  console.log(`# peak moves ${worst.toFixed(2)} dB at most over 30 dB of Drive; alias at full Drive: 227 Hz ${bass.toFixed(0)} dB, 1013 Hz ${high.toFixed(0)} dB (plain tanh ${was.toFixed(0)})`)
})
test('the halfband that ends the oversampling: flat to 18 kHz, and tones above 28 kHz are gone by 75 dB', () => {
  const at = f => { const s = k => `sin(twopi * ${f} * (2 * elapsed + ${k}) / (2 * samplerate))`, y = compile(swap('out2 = out1;', `out2 = half(${s(0)}, ${s(1)});`)).process([], 14400)[1]; return M.db(M.rms(y, 4800) * Math.SQRT2) }
  for (const f of [100, 5000, 12000, 18000]) near(at(f), 0, 0.02, `${f} Hz`); for (const f of [28500, 30000, 35000, 45000]) assert.ok(at(f) < -74, `${f} Hz: ${at(f)}`)
})
test('Tone is two first-order low-passes: 6 dB down at its frequency', () => {
  // A pure tone at the corner, against the same tone with the filter open.
  const a = tone => { const y = hit({ ...plain, tune: 100, keys: 3, tone }, { key: 60 + 12, s: 0.4 }); return M.tone(y, 200, { from: 4800 }).amp }
  near(M.db(a(200) / a(18000)), -6.02, 0.2)
})
test('Velocity scales level by the hint, and at 0 every hit is equal', () => {
  const y = (touch, vel) => M.peak(hit({ ...plain, touch }, { vel }), 0, 19000); near(M.db(y(100, 64) / y(100, 127)), M.db(64 / 127), 0.05); near(y(0, 1), y(0, 127), 1e-12); near(M.db(y(50, 64) / y(50, 127)), M.db(1 - 0.5 * (1 - 64 / 127)), 0.05)
  const start = vel => pitch(hit({ ...plain, touch: 100, punch: 48, sweep: 400, curve: 0 }, { vel }), 0, 0.03); assert.ok(start(20) < 0.6 * start(127), 'softer is less punch')
})
test('two hits are identical, whatever came before', () => {
  const d = voiceOf(); const a = d.on(36, 100).run(6)[0]; d.off(); const b = d.on(36, 100).run(6)[0]; let e = 0; for (let i = 0; i < 48000; i++) e = Math.max(e, Math.abs(a[i] - b[i])); assert.ok(e < 1e-7, `${e}`)
})
test('a hit during the tail does not click, and no hit is swallowed', () => {
  const p = { ...plain, tune: 40 }; let worst = 0
  for (const gap of [0.1, 0.1063, 0.1131, 0.12]) { const d = voiceOf(p); d.on(36); const was = d.run(gap)[0], steady = M.maxStep(was, 500); d.off(); worst = Math.max(worst, M.seam(was, d.on(36).run(0.05)[0]) / steady) }
  assert.ok(worst < 12, `step ${worst}`)
  const d = voiceOf({ bind: 1 }), one = M.rms(d.on(36).run(0.1)[0]); d.run(0.4); near(M.rms(d.off().on(36).run(0.1)[0]) / one, 1, 0.05, 'same key with Slide on')
})
test('Slide bends the ringing note to the next key in the Glide time; without it the new key hits', () => {
  const two = (p, legato = true) => { const d = voiceOf({ ...plain, tune: 60, bind: 1, glide: 100, ...p }); d.on(36).run(0.2); if (!legato) { d.off().run(0.05) } d.on(48); return d.run(0.6)[0] }
  const y = two({}); near(cents(pitch(y, 0.25, 0.6), 120), 0, 5, 'arrives'); const mid = pitch(y, 0, 0.04); assert.ok(mid > 65 && mid < 110, `on the way: ${mid}`)
  near(cents(pitch(two({}, false), 0, 0.2), 120), 0, 5, 'a gap makes a new hit'); near(cents(pitch(two({ bind: 0 }), 0, 0.2), 120), 0, 5, 'Slide off')
  const at = two({ hold: 0, decay: 500 }); assert.ok(M.peak(at, 0, 4800) < 0.05 * 0.28 * 2.2, 'a slide does not hit again')
})
test('Stop on Release ends the sound within 40 ms, otherwise it rings on', () => {
  const y = gate => { const d = voiceOf({ ...plain, damp: gate }); d.on(36).run(0.2); return d.off().run(0.2)[0] }; assert.ok(M.peak(y(1), 1920) < 0.28 * 0.002); assert.ok(M.peak(y(0), 1920) > 0.2)
})
test('pitch bend moves the note by its two semitones', () => near(cents(pitch(hit({ ...plain, bend: 2 }), 0.05, 0.9), 49 * 2 ** (2 / 12)), 0, 2))
test('in the patch: one voice, one new hit per note, bend, and the voice frees itself', () => {
  const p = new Hands('thud_m'); assert.equal(p.poly.voices.length, 1); assert.equal(M.peak(p.process([], 4800)[0]), 0)
  for (const [k, v] of Object.entries({ ...plain, decay: 300, hold: 0 })) p.set(k, v)
  p.down(36, 100); let y = p.process([], 24000)[0]; near(cents(pitch(y, 0.01, 0.2), 49), 0, 3); p.up(36); p.process([], 48000); assert.equal(p.poly.voices[0].active, false); assert.ok(M.peak(p.process([], 4800)[0]) < 1e-5)
})
test('no DC, 44.1, 48 and 96 kHz agree, and moving a control makes no click', () => {
  const y = hit({ drive: 24, decay: 3000 }, { s: 3 }); near(M.mean(y, 0, 144000), 0, 0.001)
  const r = [44100, 48000, 96000].map(sr => M.db(M.rms(hit({}, { sr, s: 0.5 })))); near(r[0], r[1], 0.1); near(r[2], r[1], 0.1)
  for (const [k, v] of [['level', -24], ['drive', 30], ['tone', 300], ['tune', 80]]) { const d = voiceOf(plain); d.on(36); const y = d.run(0.2092)[0], a = M.maxStep(y, 500); d.set(k, v); const b = M.maxStep(M.concat(y.subarray(-1), d.run(0.05)[0])); d.run(0.05); const c = M.maxStep(d.run(0.05)[0]); assert.ok(b < 1.3 * Math.max(a, c), `${k}: ${b / Math.max(a, c)}`) }
})
test('every extreme stays finite and bounded', () => {
  const r = M.extremes(p => { const d = compile(code, { params: p }), set = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) { d.set('strike', n + 1) } return set(x, m) }; return d }, { limit: 2, seconds: 0.25 }); assert.deepEqual(r.fail, []); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)}`)
})
test('the display follows the controls', () => { const p = new Hands('thud_m'); const a = p.hero.paint(); assert.match(a, /49.0 Hz/); assert.match(a, /G0/); for (const [k, v] of [['tune', 55], ['sweep', 200], ['curve', 90], ['punch', 0], ['decay', 4000], ['drive', 30], ['hold', 200]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) } for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) } })

// ---- keys, fingers and the whole device
const presets = JSON.parse(fs.readFileSync(new URL('./presets.json', import.meta.url))).presets, menus = ['electronic', 'hiphop', 'ambient', 'songs', 'bands'], place = p => presets.filter(x => x.group === p.group).indexOf(p) + 1

test('1, 4, 8, 16 and 24 keys, each with its own pressure, slide and bend: only the finger on the key that sounds is heard', () => {
  const rows = []; for (const n of [1, 4, 8, 16, 24]) { const { b, right, wrong, amounts, sounding } = apart('thud_m', n, { decay: 4000, hold: 200 }); assert.equal(wrong, 0, `${n} keys`); assert.equal(sounding, 1); const m = amounts[b.script.channelOf[0]], v = b.voices[0]; near(v.told.glow, m.press / 127 * 0.6, 1e-9); near(v.told.push_in, (m.slide - 40) / 127 * 0.6, 1e-9); near(v.told.bend, m.bend, 0.004); rows.push(`${n}: ${right}`) }
  console.log(`# the voice compared sample for sample after each finger's move, as it should be: ${rows.join(', ')}`)
})

const bare = { ...plain, tune: 50 }, deep = { ...bare, press_amt: 0, slide_amt: 0 }, at = k => 50 * 2 ** ((k - 36) / 12)
test('Slide off: every key hits, whatever is held, and only its own release stops it', () => {
  const d = new Hands('thud_m', { ...deep, decay: 1000, hold: 0, damp: 'On' }); d.down(36).run(0.3); d.down(48); const y = d.run(0.1)[0]; near(cents(pitch(y, 0, 0.1), 100), 0, 5); near(M.db(M.peak(y) / M.peak(new Hands('thud_m', { ...deep, decay: 1000, hold: 0 }).down(48).run(0.1)[0])), 0, 0.2, 'a full hit')
  d.up(36); assert.ok(M.peak(d.run(0.1)[0]) > 0.05, 'the other key does not stop it'); d.up(48).run(0.05); assert.ok(M.peak(d.run(0.05)[0]) < 1e-3, 'its own does')
})
test('Slide on: Priority says which key sounds, and a key let go bends back to one that is still down', () => {
  const want = { Last: [40, 36, 45, 36, 40], Low: [40, 36, 36, 36, 40], High: [40, 40, 45, 40, 40] }; let worst = 0
  for (const [priority, keys] of Object.entries(want)) { const d = new Hands('thud_m', { ...deep, bind: 'On', glide: 20, priority }), steps = [() => d.down(40), () => d.down(36), () => d.down(45), () => d.up(45), () => d.up(36)]
    steps.forEach((go, i) => { go(); d.run(0.06); const c = cents(pitch(d.run(0.18)[0], 0, 0.18), at(keys[i])); worst = Math.max(worst, Math.abs(c)); near(c, 0, 5, `${priority}, step ${i + 1}`) }) }
  // The way back takes the Glide time and is no new hit.
  const d = new Hands('thud_m', { ...deep, bind: 'On', glide: 100, hold: 0, decay: 1500 }); d.down(36).run(0.2); d.down(48).run(0.4); const y = d.run(0.05)[0]; d.up(48); const z = d.run(0.4)[0]; assert.ok(M.peak(z) < 1.02 * M.peak(y)); const mid = pitch(z, 0.01, 0.06); assert.ok(mid > 58 && mid < 95, `on the way: ${mid}`); near(cents(pitch(z, 0.25, 0.4), 50), 0, 8)
  // Stop on Release ends it when the last key goes, and not before.
  const q = new Hands('thud_m', { ...deep, bind: 'On', damp: 'On' }); q.down(36).run(0.1); q.down(43).run(0.1); q.up(43).run(0.1); assert.ok(M.peak(q.run(0.1)[0]) > 0.1); q.up(36).run(0.05); assert.ok(M.peak(q.run(0.05)[0]) < 1e-3)
  console.log(`# 15 steps of three priorities end on the right key, within ${worst.toFixed(2)} cents`)
})
test('turning Slide on or off while keys are down leaves nothing hanging, also when a Set or a preset does it', () => {
  for (const [a, b] of [['On', 'Off'], ['Off', 'On']]) { const d = new Hands('thud_m', { ...deep, bind: a, damp: 'On' }); d.down(36).down(40).run(0.05); d.set('bind', b === 'On' ? 1 : 0); d.run(0.1); assert.ok(M.peak(d.run(0.05)[0]) < 1e-3, 'let go'); d.up(40).up(36); assert.ok(d.script.stateOf.every(s => s === 0)); assert.equal(d.script.mode_, b === 'On' ? 1 : 0); d.down(38).run(0.05); assert.ok(M.peak(d.run(0.05)[0]) > 0.1) }
  const d = new Hands('thud_m'), boom = presets.find(p => p.values.bind === 'On'); d.set(boom.group, place(boom)); assert.equal(d.script.mode_, 1); const off = presets.find(p => p.group === boom.group && !p.values.bind); d.set(off.group, place(off)); assert.equal(d.script.mode_, 0)
})
test('Ring: pressure makes the sound fall up to 8 times slower, below 0 faster; Decay and Hold may be turned while it rings', () => {
  const fall = (amt, x = 127) => { const d = new Hands('thud_m', { ...deep, tune: 100, hold: 0, decay: 1000, press_to: 'Ring', press_amt: amt }); d.press(x, 1).down(36, 127, 1).run(0.02); const y = d.run(0.5)[0], a = t => M.db(M.peak(y, Math.round(t * SR), Math.round((t + 0.02) * SR))); return (a(0.02) - a(0.42)) / 0.4 }
  const got = [fall(100), fall(33), fall(0), fall(-33)]; [7.5, 30.2, 60, 119].forEach((w, i) => near(got[i], w, 0.05 * w, `${i}`))
  // The finger comes in the middle of the note: from there on, and with no jump.
  const d = new Hands('thud_m', { ...deep, tune: 100, hold: 0, decay: 1000, press_to: 'Ring', press_amt: 100 }); d.down(36, 127, 1).run(0.3); const y = d.run(0.02)[0]; d.press(127, 1); const z = d.run(0.02)[0]; near(M.db(M.peak(z) / M.peak(y)), -0.6, 0.6)
  for (const [k, v] of [['decay', 4000], ['decay', 150], ['hold', 400]]) { const e = new Hands('thud_m', { ...deep, tune: 100, hold: 0, decay: 1000 }); e.down(36).run(0.3); const a = e.run(0.02)[0]; e.set(k, v); const b = e.run(0.01)[0]; assert.ok(M.seam(a, b) < 1.1 * M.maxStep(a), `${k}: ${M.seam(a, b) / M.maxStep(a)}`); assert.ok(M.peak(b) < 1.02 * M.peak(a), `${k} makes it louder`) }
  console.log(`# dB a second with Decay 1 s and full pressure at 100, 33, 0, -33 %: ${got.map(x => x.toFixed(1)).join(', ')}`)
})
test('Drive, Tone and Shake follow the finger, bends are exact', () => {
  const y = (to, amt, x, p = {}) => { const d = new Hands('thud_m', { ...deep, tune: 100, press_to: to, press_amt: amt, ...p }); d.press(x, 1).down(36, 127, 1).run(0.1); return d.run(0.4)[0] }, third = z => M.db(M.tone(z, 300).amp / M.tone(z, 100).amp)
  const a = third(y('Drive', 100, 0)), b = third(y('Drive', 100, 127)); assert.ok(a < -45 && b > -25, `${a} ${b}`); near(M.db(M.peak(y('Drive', 100, 127)) / M.peak(y('Drive', 100, 0))), 0, 1.5, 'the peak stays'); const dull = third(y('Tone', -100, 127, { drive: 24, tone: 2000 })) - third(y('Tone', -100, 0, { drive: 24, tone: 2000 })); assert.ok(dull < -6, `${dull}`)
  const v = y('Shake', 100, 127, { tune: 130, keys: 2 }), st = Array.from({ length: 18 }, (_, i) => 12 * Math.log2(pitch(v, i * 0.02, i * 0.02 + 0.035) / 130)); near(Math.max(...st), 0.6, 0.1); near(Math.min(...st), -0.6, 0.1)
  let worst = 0; for (const s of [-7, -0.37, 5, 12]) { const d = new Hands('thud_m', deep); d.down(36, 100, 1).run(0.05); d.bend(s, 1).run(0.05); const e = cents(pitch(d.run(0.25)[0], 0, 0.25), 50 * 2 ** (s / 12)); worst = Math.max(worst, Math.abs(e)); near(e, 0, 1, `bend ${s}`) } console.log(`# third harmonic ${a.toFixed(0)} dB at rest, ${b.toFixed(0)} dB pressed into Drive; vibrato ${Math.min(...st).toFixed(2)} to ${Math.max(...st).toFixed(2)} semitones; bends within ${worst.toFixed(2)} cents`)
})
test('no gesture clicks, however suddenly it comes, and neither does the way back to a held key', () => {
  const rows = []; for (const goal of ['Ring', 'Drive', 'Tone', 'Shake', 'Pitch']) { let worst = 0; for (const t of [0.2, 0.2037, 0.2076, 0.2115]) { const d = new Hands('thud_m', { ...plain, press_to: goal, press_amt: goal === 'Pitch' ? 17 : goal === 'Tone' ? -100 : 50 }); d.down(36, 127, 1).run(t); const y = d.run(0.05)[0]; d.press(127, 1); const z = d.run(0.005)[0]; d.run(0.05); worst = Math.max(worst, M.seam(y, z) / Math.max(M.maxStep(y), M.maxStep(d.run(0.05)[0]))) } rows.push(`${goal} ${worst.toFixed(2)}`); assert.ok(worst < 1.2, `${goal}: ${worst}`) }
  console.log(`# largest step in the first 5 ms against the steepest step before or after: ${rows.join(', ')}`)
})
test('a pitch that arrives a moment before its strike does not spoil a slide', () => {
  const d = voiceOf({ ...bare, bind: 1, glide: 100, hold: 0, decay: 500 }); d.on(36); d.run(0.2); d.set('pitch', 48); d.run(64 / SR); d.on(48); const y = d.run(0.05)[0]; assert.ok(M.peak(y) < 0.05, `no new hit: ${M.peak(y)}`)
})
test('nothing leaves above -1 dBFS, and below that the ceiling changes nothing', () => {
  const open = swap('top > 0.89 ?', 'top > 1000000 ?'), tops = []; for (const p of [{ level: 12 }, { level: 12, drive: 30, click: 100, tone: 18000 }, { level: 12, drive: 0, click: 100, snap: 12000, tone: 18000, touch: 0 }]) { const d = new Hands('thud_m', p); for (const k of [36, 41, 47]) { d.down(k, 127, 1).press(127, 1).slide(127, 1); tops.push(top(d.run(0.2))) } } assert.ok(Math.max(...tops) <= 0.8901, tops.join(' '))
  const a = voiceOf({}).on(36, 127).run(0.5)[0], c = compile(open); c.set('pitch', 36); c.set('velocity', 127); c.set('strike', 1); const b = c.process([], 24000)[0]; assert.ok(a.every((v, i) => v === b[i])); console.log(`# highest peak ${M.db(Math.max(...tops)).toFixed(2)} dBFS`)
})

test('every preset comes from its menu, sounds, is as loud as the others within 3 dB, stays below full scale and has no offset', () => {
  assert.ok(presets.length >= 25); assert.equal(new Set(presets.map(p => p.name)).size, presets.length); const rows = []; let high = 0
  for (const p of [null, ...presets]) {
    const d = new Hands('thud_m'); if (p) { d.set(p.group, place(p)); for (const [k, v] of Object.entries(p.values)) { const c = d.params[k]; assert.equal(c.value, c.spec.parameter_enum ? c.spec.parameter_enum.indexOf(v) : v, `${p.name}: ${k}`) } d.run(0.1) }
    const out = [[], []], add = y => { out[0].push(y[0]); out[1].push(y[1]) }; for (const [k, s] of [[48, 0.45], [48, 0.45], [51, 0.45], [46, 0.45]]) { d.down(k, 92); add(d.run(s)); d.up(k); add(d.run(s / 4)) }
    const y = out.map(a => M.concat(...a)); assert.ok(M.finite(...y)); rows.push([p?.name ?? 'as it opens', loudness(y)]); assert.ok(Math.abs(M.mean(y[0])) < 0.05 * M.rms(y[0]) + 1e-4, `${rows.at(-1)[0]}: offset ${M.mean(y[0]) / M.rms(y[0])}`)
    d.press(127); for (const k of [36, 48, 60]) { d.down(k, 127); high = Math.max(high, top(d.run(0.15))) }
  }
  const l = rows.map(r => r[1]); assert.ok(Math.max(...l) - Math.min(...l) < 3, rows.map(r => `${r[0]} ${r[1].toFixed(1)}`).join(', ')); assert.ok(high <= 0.8901, `${high}`); for (const g of menus) assert.ok(presets.filter(p => p.group === g).length >= 5, g)
  console.log(`# ${presets.length} presets, loudest 400 ms ${Math.min(...l).toFixed(1)} to ${Math.max(...l).toFixed(1)} LUFS; hard keys, fully pressed, peak at ${M.db(high).toFixed(2)} dBFS`)
})

test('load: slow functions run only while something moves, and silence costs nothing', () => {
  const show = ([a, b]) => `${a.toFixed(0)} + ${b.toFixed(1)}`, hit = load(code, {}, { from: 0, to: 0.06 }), tail = load(code, {}, { from: 0.1, to: 0.4 }); assert.ok(hit[0] < 320 && hit[1] < 14.9, show(hit)); assert.ok(tail[0] < 260 && tail[1] < 9.6, show(tail))
  const d = new Hands('thud_m', { decay: 200 }); d.ran = 0; d.run(1); assert.equal(d.ran, 0, 'silent and asleep'); d.down(36).run(0.2); assert.equal(d.playing, 1); d.up(36).run(1.4); d.ran = 0; assert.equal(top(d.run(1)), 0); assert.equal(d.ran, 0); console.log(`# simple + slow operations a sample: the first 60 ms ${show(hit)}; after that ${show(tail)}. Asleep: nothing runs`)
})
test('the display shows the note and what its finger does', () => { const d = new Hands('thud_m', { keys: 'C1' }); d.down(38, 100, 1); const a = d.hero.paint(); assert.match(a, /55\.0 Hz/); assert.match(a, /Kick/); d.run(0.05); d.press(127, 1); const b = d.hero.paint(); assert.match(b, /Bass/); assert.notEqual(a, b) })
test('a note without gestures sounds as it did before the fingers came', () => { console.log(`# four settings at 48 points each: at most ${asBefore('thud_m', code).toFixed(0)} dB below the peak apart`) })
test('a finger that stops within 33 ms of the last picture is still shown', () => { const d = new Hands('thud_m'); d.down(48, 100, 1).run(0.05); d.press(60, 1); const a = d.hero.paint(); d.press(127, 1); assert.equal(d.hero.paint(), a, 'not at once'); d.run(0.05); const b = d.hero.paint(); assert.notEqual(b, a); d.run(0.2); assert.equal(d.hero.paint(), b) })
test('a new hit takes its finger as it is, whatever the last finger did', () => {
  const play = was => { const d = voiceOf({ ...bare, decay: 60, hold: 0 }); for (const [k, v] of Object.entries(was)) d.set(k, v); d.on(36); d.run(0.8); for (const k of Object.keys(was)) d.set(k, 0); d.on(40); return d.run(0.2)[0] }, a = play({ bend: 0 }), b = play({ bend: 7, push_in: 0.5, air: -0.5, glow: -0.5 })
  const worst = Math.max(...a.map((x, i) => Math.abs(x - b[i]))) / M.peak(a); assert.ok(worst < 1e-6, `${worst}`)
})
