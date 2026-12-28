import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { compile } from '../../genexpr/genexpr.mjs'
import * as M from '../../genexpr/measure.mjs'
import { Hands, SR, asBefore, apart, busCode, equal, load, loudness, top, voiceCode } from './hands.mjs'

const code = voiceCode('anvil_m')
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
let count = 0
/** Equal to the last bit. Not deepEqual: on two long signals that differ it runs out of memory while it writes the difference. */
const same = (a, b, m = 'the signals differ') => assert.ok(a.length === b.length && a.every((v, i) => v === b[i]), m)
/** Largest step in y, the one from the end of x into y included: a change falls exactly on that seam. */
const seam = (x, y) => Math.max(M.maxStep(y), Math.abs(y[0] - x.at(-1)))
const voiceOf = (p = {}, sr = 48000) => { const d = compile(code, { sr, params: p }); return Object.assign(d, { on: (k, v = 127) => { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d }, off: () => { d.set('velocity', 0); return d }, run: s => d.process([], Math.round(s * sr)) }) }
/** One clean hit, both sides added up: every partial at its full level. */
const hit = (p, { key = 60, vel = 127, s = 1, sr = 48000 } = {}) => { const [l, r] = voiceOf({ grit: 0, ...p }, sr).on(key, vel).run(s); return l.map((v, i) => (v + r[i]) / 2) }
const cents = (a, b) => 1200 * Math.log2(a / b), C3 = 440 * 2 ** (-9 / 12)
/** Exact frequency near a guess: the phase it gains between two windows. */
const exact = (y, hz, sr = 48000, from = 0.05, gap = 0.02, len = 0.4) => { const a = M.tone(y, hz, { sr, from: Math.round(from * sr), to: Math.round((from + len) * sr) }), g = Math.round(gap * sr), b = M.tone(y, hz, { sr, from: Math.round(from * sr) + g, to: Math.round((from + len) * sr) + g }); let d = b.phase - a.phase - 2 * Math.PI * hz * g / sr; d -= 2 * Math.PI * Math.round(d / 2 / Math.PI); return hz + d * sr / g / 2 / Math.PI }
const amp = (y, hz, from = 0, to = 0.5) => M.tone(y, hz, { from: Math.round(from * 48000), to: Math.round(to * 48000) }).amp
/** Zeros of J_n by its integral, and roots of cos cosh = 1: found here, not copied from the device. */
const J = (n, x) => { let s = 0; for (let i = 0; i < 400; i++) { const t = Math.PI * (i + 0.5) / 400; s += Math.cos(n * t - x * Math.sin(t)) } return s / 400 }
const roots = (f, a, b, step) => { const r = []; for (let x = a; x < b; x += step) if (f(x) * f(x + step) < 0) { let l = x, h = x + step; for (let i = 0; i < 60; i++) { const m = (l + h) / 2; f(l) * f(m) <= 0 ? h = m : l = m } r.push(l) } return r }
const skin = Array.from({ length: 9 }, (_, n) => roots(x => J(n, x), 1 + n * 0.9, 12, 0.05)).flat().sort((a, b) => a - b).slice(0, 16), beam = roots(x => Math.cos(x) - 1 / Math.cosh(x), 3, 56, 0.05)
const THEORY = { String: [0, k => k * Math.sqrt((1 + 0.0002 * k * k) / 1.0002)], Marimba: [25, k => k === 1 ? 1 : k === 2 ? 4 : 10 * (beam[k - 1] / beam[2]) ** 2], Bar: [50, k => (beam[k - 1] / beam[0]) ** 2], Bell: [75, k => [1, 1.183, 1.506, 2, 2.514, 2.662, 3.011, 4.166, 5.433, 6.796, 8.215][k - 1]], Drumhead: [100, k => skin[k - 1] / skin[0]] }
const ring = { decay: 20, material: 100, hard: 100, place: 7 }

test('default note at velocity 100 peaks between -18 and -9 dBFS over the keyboard, and so does every object', () => {
  const got = []
  for (const k of [36, 48, 60, 72, 84, 96]) { const a = M.db(top(new Hands('anvil_m').down(k, 100).run(0.2))); got.push(a); assert.ok(a > -18 && a < -9, `key ${k}: ${a}`) }
  for (const shape of [0, 50, 75, 100]) for (const hard of [0, 62, 100]) { const a = M.db(Math.max(...voiceOf({ shape, hard }).on(60, 100).run(0.3).slice(0, 2).map(y => M.peak(y)))); got.push(a); assert.ok(a > -18 && a < -9, `shape ${shape}, mallet ${hard}: ${a}`) }
  console.log(`# default C3 ${got[2].toFixed(1)} dBFS, all ${Math.min(...got).toFixed(1)} to ${Math.max(...got).toFixed(1)}`)
})
test('Shape: the partials of all five objects sit where the theory of each puts them', () => {
  assert.equal(skin.length, 16); assert.equal(beam.length >= 16, true); let worst = 0, n = 0
  for (const [name, [shape, ratio]] of Object.entries(THEORY)) {
    const y = hit({ ...ring, shape }, { key: 48 })
    for (let k = 1; k <= (name === 'Bell' ? 11 : 16); k++) { const f = C3 / 2 * ratio(k); if (f > 14000) break; const c = cents(exact(y, f), f); worst = Math.max(worst, Math.abs(c)); n++; near(c, 0, 3, `${name}, partial ${k}`) }
  }
  console.log(`# ${n} partials, largest error ${worst.toFixed(2)} cents`)
})
test('Between two objects each partial lies at the geometric mean, and moving Shape bends a ringing note there without a click', () => {
  const y = hit({ ...ring, shape: 62.5 }); for (const k of [2, 3, 5]) { const f = C3 * Math.sqrt(THEORY.Bar[1](k) * THEORY.Bell[1](k)); near(cents(exact(y, f), f), 0, 3, `partial ${k}`) }
  const d = voiceOf({ ...ring, grit: 0, shape: 50, width: 0 }).on(60); const old = d.run(0.5)[0], calm = M.maxStep(old, 2000); d.set('shape', 0); const move = seam(old, d.run(0.3)[0]); assert.ok(move < 1.2 * calm, `${move / calm}`)
  const after = d.run(1)[0]; near(cents(exact(after, 2 * C3 * Math.sqrt(1.0008 / 1.0002)), 2 * C3 * Math.sqrt(1.0008 / 1.0002)), 0, 3)
})
test('Decay is the 60 dB time at C3 and goes with the square root of the pitch; Material sets it for the overtones', () => {
  const rate = (y, f, a = 0.1, b = 0.4) => 20 * Math.log10(amp(y, f, a, a + 0.2) / amp(y, f, b, b + 0.2)) / (b - a)
  for (const decay of [1, 3, 12]) near(60 / rate(hit({ decay, shape: 0 }), C3) / decay, 1, 0.02, `decay ${decay}`)
  near(60 / rate(hit({ decay: 3 }, { key: 84 }), 4 * C3), 1.5, 0.03, 'two octaves up'); near(60 / rate(hit({ decay: 3 }, { key: 36 }), C3 / 4), 6, 0.2, 'two octaves down')
  for (const material of [25, 50, 100]) { const y = hit({ decay: 8, material, shape: 0 }), f = 4 * C3 * Math.sqrt(1.0032 / 1.0002); near(rate(y, f, 0, 0.2) / (60 / 8 * 4 ** (2 - material / 50)), 1, 0.05, `material ${material}`) }
})
test('Position follows the mode shape: the middle leaves out every second partial', () => {
  const at = (place, k) => amp(hit({ ...ring, place, shape: 0, hard: 0 }), THEORY.String[1](k) * C3)
  assert.ok(M.db(at(50, 2) / at(50, 1)) < -80)
  for (const [a, b] of [[10, 25], [5, 40]]) for (const k of [2, 3]) near(M.db(at(a, k) / at(a, 1) * at(b, 1) / at(b, k)), M.db(Math.abs(Math.sin(Math.PI * k * a / 100) / Math.sin(Math.PI * a / 100) * Math.sin(Math.PI * b / 100) / Math.sin(Math.PI * k * b / 100))), 0.15, `${a} against ${b}, partial ${k}`)
})
test('Mallet is a contact time: the overtones follow the spectrum of a raised cosine', () => {
  // Spectrum of a raised cosine of length T: sinc(fT) / (1 - (fT)^2). Contact 8 ms at 0, 0.05 ms at 100, velocity 127.
  const W = u => Math.abs(Math.sin(Math.PI * u) / (Math.PI * u) / (1 - u * u)), y = hard => hit({ ...ring, hard, shape: 0 }), hard = y(100)
  for (const h of [40, 60, 80]) { const T = 0.008 * 0.00625 ** (h / 100), soft = y(h), of = k => { const f = THEORY.String[1](k) * C3; return [f, M.db(amp(soft, f) / amp(hard, f))] }, [f1, a1] = of(1); for (const k of [3, 6]) { const [f, a] = of(k); if (f * T > 0.9) continue; near(a - a1, M.db(W(f * T) / W(f1 * T) * W(f1 * 5e-5) / W(f * 5e-5)), 0.3, `mallet ${h}, partial ${k}`) } }
})
test('Rub holds the note while the key is down, equally loud for short and long decays, and stops with the key', () => {
  const level = p => { const d = voiceOf({ rub: 100, ...p }).on(60, 100); d.run(1.5); return M.db(M.rms(d.run(1.5)[0])) }, a = level({ decay: 0.3 }), b = level({ decay: 4 }); near(a, b, 4, 'level'); assert.ok(a > -32 && a < -15, `${a}`)
  const d = voiceOf({ rub: 100, release: 0.5 }).on(60, 100); d.run(2); const held = M.rms(d.run(0.5)[0]); d.off().run(0.6); assert.ok(M.db(M.rms(d.run(0.2)[0]) / held) < -50)
  const none = voiceOf({ rub: 0, decay: 0.3 }).on(60, 100); none.run(1.5); assert.ok(M.db(M.peak(none.run(0.2)[0])) < -90)
  console.log(`# rubbed level ${a.toFixed(1)} and ${b.toFixed(1)} dBFS for decays of 0.3 and 4 s`)
})
test('Slack starts the pitch sharp by its value and lets it settle', () => {
  const crossings = (y, a, b) => { const z = []; for (let i = Math.round(a * 48000) + 1; i < b * 48000; i++) if (y[i - 1] < 0 && y[i] >= 0) z.push(i - y[i] / (y[i] - y[i - 1])); return (z.length - 1) * 48000 / (z.at(-1) - z[0]) }
  const y = hit({ slack: 12, hard: 0, material: 0, decay: 10, shape: 25 }), want = t => 12 * Math.exp(-14 * t); near(cents(crossings(y, 0.01, 0.03), C3) / 100, want(0.02), 0.35); near(cents(crossings(y, 0.1, 0.12), C3) / 100, want(0.11), 0.2); near(cents(crossings(y, 0.8, 1), C3), 0, 3)
})
test('Release is the 60 dB time once the key is up; the tail ends', () => {
  const d = voiceOf({ release: 1, decay: 20, material: 100, grit: 0, shape: 0 }).on(60); d.run(0.5); d.off().run(0.05); const y = d.run(1)[0]; near(20 * Math.log10(amp(y, C3, 0, 0.2) / amp(y, C3, 0.5, 0.7)) / 0.5, 60 + 3, 1.5); d.run(0.6); assert.ok(M.db(M.peak(d.run(0.2)[0])) < -105)
})
test('Velocity scales the level by its square and softens the mallet; at 0 every hit is equal', () => {
  const p = { ...ring, hard: 0, shape: 0 }, a = (touch, vel) => amp(hit({ ...p, touch }, { vel }), C3); near(M.db(a(100, 64) / a(100, 127)), M.db((64 / 127) ** 2), 0.3); near(a(0, 1), a(0, 127), 1e-9)
  const over = vel => { const y = hit({ ...ring, hard: 70, shape: 0, touch: 100 }, { vel }); return M.db(amp(y, 5 * C3 * Math.sqrt(1.005 / 1.0002)) / amp(y, C3)) }; assert.ok(over(127) > over(30) + 6, `${over(127)} ${over(30)}`)
})
test('Tune, pitch bend and the keyboard are exact at 44.1, 48 and 96 kHz, and all three sound the same', () => {
  let worst = 0; for (const sr of [44100, 48000, 96000]) for (const [p, key, st] of [[{}, 60, 0], [{ tune: -12 }, 60, -12], [{ bend: 2 }, 60, 2], [{}, 93, 33]]) { const f = C3 * 2 ** (st / 12), c = cents(exact(hit({ ...ring, ...p }, { key, sr }), f, sr), f); worst = Math.max(worst, Math.abs(c)); near(c, 0, 1, JSON.stringify([p, key, sr])) }
  const r = [44100, 48000, 96000].map(sr => M.db(M.rms(hit({ grit: 15 }, { sr, s: 0.5 })))); near(r[0], r[1], 0.3); near(r[2], r[1], 0.3); console.log(`# tuning within ${worst.toFixed(2)} cents`)
})
test('nothing folds back: the top keys hold no partial below their own pitch', () => {
  for (const shape of [0, 50, 75]) { const y = hit({ ...ring, shape }, { key: 108, s: 0.2 }), own = amp(y, 16 * C3, 0.05, 0.1); for (let f = 100; f < 3950; f += 20) { const a = M.db(amp(y, f, 0.05, 0.1) / own); assert.ok(a < -55, `shape ${shape} at ${f}: ${a}`) } }
})
test('Width moves only the overtones and never changes the mono sum', () => {
  const s = (width, i) => voiceOf({ width }).on(60).run(0.5)[i], sum = w => { const [l, r] = voiceOf({ width: w }).on(60).run(0.5); return l.map((v, i) => v + r[i]) }, a = sum(0), b = sum(100); assert.ok(M.peak(a.map((v, i) => v - b[i])) < 1e-12); same(s(0, 0), s(0, 1)); const y = voiceOf({ width: 100, grit: 0 }).on(60).run(0.5); near(M.db(amp(y[0], C3) / amp(y[1], C3)), 0, 0.05); assert.ok(M.peak(y[0].map((v, i) => v - y[1][i])) > 0.02)
})
test('equal hits are equal, and Noise adds to the attack only', () => {
  const a = hit({ grit: 100 }), c = hit({ grit: 0 }), v = voiceOf({ grit: 100, decay: 0.3, width: 0 }), one = v.on(60).run(1.5)[0], two = v.on(60).run(1.5)[0]; assert.ok(M.peak(one.map((x, i) => x - two[i])) < 1e-6); const hiss = y => { const d = y.map((v, i) => i < 3 ? 0 : v - 3 * y[i - 1] + 3 * y[i - 2] - y[i - 3]); return [M.rms(d, 0, 1000), M.rms(d, 12000, 20000)] }; const [a0, a1] = hiss(a), [c0, c1] = hiss(c); assert.ok(a0 > 1.5 * c0, `${a0 / c0}`); assert.ok(a1 < 3 * c1 + 1e-5)
})
test('a repeated or stolen note does not click, and neither does any control', () => {
  const p = { decay: 8, hard: 20, grit: 0 }; const d = voiceOf(p).on(60); let old = d.run(0.5)[0]; const calm = M.maxStep(old)
  // Two hits may add up, and a higher note is steeper by its pitch. The noise of Rub is steep by itself, so there the steady sound counts too.
  for (const k of [60, 67, 48]) { const y = d.on(k).run(0.1)[0], step = seam(old, y) / calm / Math.max(1, 2 ** ((k - 60) / 12)); old = y; assert.ok(step < 2.3, `key ${k}: ${step}`) }
  for (const [k, v] of [['level', -24], ['width', 100], ['shape', 0], ['decay', 0.05], ['material', 0], ['tune', -12], ['place', 2], ['rub', 100], ['release', 0.03], ['slack', 12], ['bend', 2]]) { for (const at of k === 'level' || k === 'width' ? [0.5, 0.501, 0.502, 0.503] : [0.5]) { const e = voiceOf({ ...p, width: 0, ...(k === 'width' ? { shape: 0, material: 100, touch: 0, hard: 30 } : {}) }).on(60); e.run(at); const x = e.run(0.1)[0]; let a = M.maxStep(x); e.set(k, v); const b = seam(x, e.run(0.03)[0]); if (k === 'rub') { e.run(0.4); a = Math.max(a, M.maxStep(e.run(0.1)[0])) } assert.ok(b < 1.35 * a, `${k}: ${b / a}`) } }
})
test('every extreme stays finite and bounded, without DC', () => {
  // Output at +12 dB is a factor of 4, and here one voice is hit again and again while it rings for 20 s.
  const r = M.extremes(p => { const d = compile(code, { params: p }), run = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) d.set('strike', n + 1); return run(x, m) }; return d }, { limit: 4.5, seconds: 0.15, corners: 16 }); assert.deepEqual(r.fail, []); near(M.mean(hit({}, { s: 2 })), 0, 0.0005); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)}`)
})
test('the display follows the controls', () => {
  const p = new Hands('anvil_m'); assert.match(p.hero.paint(), /Marimba/); for (const [k, v] of [['shape', 90], ['decay', 1], ['material', 10], ['hard', 0], ['place', 50], ['rub', 60], ['slack', 8], ['tune', 5]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) } assert.match(p.hero.paint(), /Bell &gt; Drumhead|Bell > Drumhead/)
  const q = new Hands('anvil_m'); q.press(127, 1).down(64, 100, 1); const held = q.hero.paint(); assert.match(held, /partials of E3/); q.run(0.05); q.slide(127, 1); assert.match(q.hero.paint(), /Bell/, 'the finger moves the object'); q.run(0.05); q.press(0, 1); assert.notEqual(q.hero.paint(), held)
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})

// ---- fingers, chords and the whole device
const presets = JSON.parse(fs.readFileSync(new URL('./presets.json', import.meta.url))).presets, menus = ['electronic', 'hiphop', 'ambient', 'songs', 'bands'], place = p => presets.filter(x => x.group === p.group).indexOf(p) + 1
const said = (d, k) => d.voices[d.script.pitchOf.indexOf(k)].told

test('1, 4, 8, 16 and 24 notes, each with its own pressure, slide and bend: every finger changes its own note and no other', () => {
  const rows = []; for (const n of [1, 4, 8, 16, 24]) { const { b, right, wrong, amounts, sounding } = apart('anvil_m', n, {}); assert.equal(wrong, 0, `${n} notes`); assert.equal(sounding, Math.min(n, 16)); rows.push(`${n}: ${right}`)
    // And by the right amount: press 60 % to Rub, slide 50 % to Shape from where the finger landed, bend in semitones.
    b.voices.forEach((v, i) => { if (b.script.stateOf[i] !== 1) return; const m = amounts[b.script.channelOf[i]]; near(v.told.scrub, m.press / 127 * 0.6, 1e-9, 'Rub'); near(v.told.morph, (m.slide - 40) / 127 * 0.5, 1e-9, 'Shape'); near(v.told.bend, m.bend, 0.004, 'bend') }) }
  console.log(`# voices compared sample for sample after each move, all as they should be: ${rows.join(', ')}`)
})
test('what the finger does is heard: bend is exact in a chord of 16, pressure keeps the note alive, slide moves the partials to another object', () => {
  const d = new Hands('anvil_m', { ...ring, grit: 0, shape: 0, width: 0, slide_amt: 100 }), st = i => -3 + 0.41 * i; let worst = 0
  for (let i = 0; i < 15; i++) d.bend(st(i), 1 + i); for (let i = 0; i < 15; i++) d.down(48 + 2 * i, 100, 1 + i); d.run(0.5)
  for (let i = 0; i < 15; i++) { const v = d.script.pitchOf.indexOf(48 + 2 * i), f = C3 * 2 ** ((2 * i - 12 + st(i)) / 12), c = cents(exact(d.each[v][0], f, SR, 0.02, 0.02, 0.3), f); worst = Math.max(worst, Math.abs(c)); near(c, 0, 1, `note ${i}`) }
  const held = x => { const q = new Hands('anvil_m', { decay: 0.5, release: 0.2 }); q.press(x, 1).down(60, 100, 1).run(2.5); return M.db(M.rms(q.run(0.5)[0])) }, on = held(127), half = held(64), off = held(0); assert.ok(off < -90 && half > off + 40 && on > half + 3, `${off} ${half} ${on}`)
  const q = new Hands('anvil_m', { ...ring, grit: 0, shape: 0, width: 0, slide_amt: 100 }); q.slide(0, 1).down(60, 100, 1).run(0.3); q.slide(95, 1).run(0.1); const y = q.run(0.6)[0], at = 0.748 * 4, want = C3 * THEORY.Bar[1](3) ** (3 - at) * THEORY.Bell[1](3) ** (at - 2); near(cents(exact(y, want, SR, 0.02, 0.02, 0.4), want), 0, 6, 'third partial after a slide of 95 / 127')
  console.log(`# 15 notes bent by -3 to +2.7 semitones, all within ${worst.toFixed(2)} cents; 3 s after a hit with Decay 0.5 s: ${off.toFixed(0)} dBFS let alone, ${half.toFixed(0)} half pressed, ${on.toFixed(0)} pressed`)
})
test('Ring stretches or chokes, Bright opens, strip bends every note, the wheel pulses the whole instrument', () => {
  const fall = (amt, x = 127) => { const q = new Hands('anvil_m', { ...ring, decay: 2, grit: 0, width: 0, press_to: 'Ring', press_amt: amt }); q.press(x, 1).down(60, 100, 1).run(0.1); const y = q.run(0.5)[0]; return M.db(amp(y, C3, 0, 0.1) / amp(y, C3, 0.3, 0.4)) / 0.3 }
  near(fall(100), 30 / 8, 0.3, 'eight times longer'); near(fall(0), 30, 0.5); const choked = (() => { const q = new Hands('anvil_m', { decay: 8, press_to: 'Ring', press_amt: -100 }); q.down(60, 100, 1).run(0.3); q.press(127, 1).run(0.25); return M.db(top(q.run(0.1))) })(); assert.ok(choked < -60, `${choked}`)
  const light = x => { const q = new Hands('anvil_m', { grit: 0, material: 60, hard: 40, press_to: 'Bright', press_amt: 100 }); q.press(x, 1).down(60, 100, 1); const y = q.run(0.5)[0]; return M.db(amp(y, 4 * C3) / amp(y, C3)) }; assert.ok(light(127) > light(0) + 3, `${light(127)} ${light(0)}`)
  const d = new Hands('anvil_m', { ...ring, grit: 0, shape: 0, width: 0 }); for (const k of [48, 55, 64]) d.down(k, 100, 1 + k % 7); d.bend(2, 0).run(0.05); d.run(0.5); for (const k of [48, 55, 64]) { const f = C3 * 2 ** ((k - 58) / 12); near(cents(exact(d.each[d.script.pitchOf.indexOf(k)][0], f, SR, 0.02, 0.02, 0.3), f), 0, 1, `strip, key ${k}`) }
  const q = new Hands('anvil_m', { ...ring, grit: 0, shape: 0, hard: 0, width: 0, speed: 4 }); q.down(60); q.run(0.2); q.cc(1, 127).run(0.3); const y = q.run(1)[0], e = Array.from({ length: 40 }, (_, i) => M.peak(y, i * 1200, i * 1200 + 1200)); near(M.db(Math.min(...e) / Math.max(...e)), M.db(0.15), 1.6, 'depth'); const dips = e.filter((v, i) => i && i < 39 && v < e[i - 1] && v <= e[i + 1] && v < 0.4 * Math.max(...e)).length; assert.equal(dips, 4, 'four pulses a second')
})
test('one key plays a chord, a strum follows, and its finger moves every note of it and no other', () => {
  const d = new Hands('anvil_m', { chord: 'Minor 7', strum: 20 }); d.down(48, 100, 1); d.run(0.1); d.down(72, 100, 2); d.run(0.1); assert.equal(d.playing, 8); d.press(90, 1).bend(1, 1); for (const k of [48, 51, 55, 58]) { near(said(d, k).bend, 1, 0.004); near(said(d, k).scrub, 90 / 127 * 0.6, 1e-9) } for (const k of [72, 75, 79, 82]) { assert.equal(said(d, k).bend ?? 0, 0); assert.equal(said(d, k).scrub ?? 0, 0) }
})
test('more keys than voices: the bass stays, the quietest goes, nothing clicks or hangs', () => {
  const p = { grit: 0, hard: 10, decay: 8, material: 60 }, d = new Hands('anvil_m', p); d.down(36, 90); for (let i = 0; i < 15; i++) d.down(60 + i, i === 7 ? 25 : 100); d.run(0.3); const before = d.run(0.05), calm = M.maxStep(before[0]); d.down(80, 60); const after = d.run(0.05); assert.ok(!d.script.pitchOf.includes(67) && d.script.pitchOf.includes(36), 'the soft one went'); assert.ok(M.seam(before[0], after[0]) < 1.5 * calm, `${M.seam(before[0], after[0]) / calm}`)
  for (let i = 0; i < 40; i++) d.down(40 + i, 90, i % 16); assert.equal(d.script.stateOf.filter(s => s === 1).length, 16); assert.ok(d.script.pitchOf.includes(36)); for (let k = 0; k < 128; k++) for (let c = 0; c < 16; c++) d.up(k, c); assert.ok(d.script.stateOf.every(s => s === 0))
})
test('no gesture clicks, however suddenly it comes', () => {
  const p = { decay: 8, hard: 20, grit: 0, width: 0 }, rows = []
  for (const [goal, x] of [['Rub', 127], ['Shape', 127], ['Ring', 127], ['Bright', 127], ['Pitch', 127]]) { let worst = 0; for (const at of [0.5, 0.5011, 0.5023]) { const d = new Hands('anvil_m', { ...p, press_to: goal, press_amt: goal === 'Pitch' ? 17 : 100 }); d.down(60, 100, 1).run(at); const y = d.run(0.05)[0], calm = M.maxStep(y); d.press(x, 1); const z = d.run(0.004)[0]; worst = Math.max(worst, M.seam(y, z) / calm) } rows.push(`${goal} ${worst.toFixed(2)}`); assert.ok(worst < 1.6, `${goal}: ${worst}`) }
  console.log(`# largest step in the first 4 ms against the steepest step before it: ${rows.join(', ')}`)
})
test('nothing leaves above -1 dBFS: 24 keys at 127, fully pressed, Output at +12 dB; below that the ceiling changes nothing', () => {
  const tops = []; for (const p of [{}, { level: 12 }, { level: 12, shape: 0, hard: 100, rub: 100, material: 100, decay: 20 }, { level: 12, shape: 100, slack: 12, grit: 100, place: 2 }]) { const d = new Hands('anvil_m', p); for (let i = 0; i < 24; i++) d.down(36 + 2 * i, 127, 1 + i % 15); for (let c = 1; c < 16; c++) d.press(127, c).slide(127, c); tops.push(top(d.run(0.5))); assert.ok(tops.at(-1) <= 0.8901, `${tops.at(-1)}`) }
  const d = new Hands('anvil_m'); for (const k of [48, 60, 64]) d.down(k, 90); const y = d.run(0.5); assert.ok(top(y) < 0.89); for (const s of [0, 1]) assert.ok(equal(y[s], d.each.reduce((a, v) => a.map((x, i) => x + v[s][i]), new Float64Array(24000))), 'the sum of the voices, to the last bit')
  console.log(`# highest peaks ${tops.map(x => M.db(x).toFixed(2)).join(', ')} dBFS`)
})
test('every preset comes from its menu, sounds, is as loud as the others within 3 dB, stays below full scale and has no offset', () => {
  assert.ok(presets.length >= 25); assert.equal(new Set(presets.map(p => p.name)).size, presets.length); const rows = []; let high = 0
  for (const p of [null, ...presets]) {
    const d = new Hands('anvil_m'); if (p) { d.set(p.group, place(p)); for (const [k, v] of Object.entries(p.values)) { const c = d.params[k]; assert.equal(c.value, c.spec.parameter_enum ? c.spec.parameter_enum.indexOf(v) : v, `${p.name}: ${k}`) } d.run(0.1) }
    for (const k of [60, 64, 67, 71]) d.down(k, 92); const y = d.run(1); assert.ok(M.finite(...y)); rows.push([p?.name ?? 'as it opens', loudness(y)]); assert.ok(Math.abs(M.mean(y[0])) < 0.02 * M.rms(y[0]) + 1e-4, rows.at(-1)[0])
    d.press(127); for (let k = 40; k < 52; k++) d.down(k, 127); high = Math.max(high, top(d.run(0.25)))
  }
  const l = rows.map(r => r[1]); assert.ok(Math.max(...l) - Math.min(...l) < 3, rows.map(r => `${r[0]} ${r[1].toFixed(1)}`).join(', ')); assert.ok(high <= 0.8901, `${high}`); for (const g of menus) assert.ok(presets.filter(p => p.group === g).length >= 5, g)
  console.log(`# ${presets.length} presets, loudest 400 ms ${Math.min(...l).toFixed(1)} to ${Math.max(...l).toFixed(1)} LUFS; sixteen keys at 127, pressed, peak at ${M.db(high).toFixed(2)} dBFS`)
})
test('load: a voice costs what its partials cost, and silence costs nothing', () => {
  const show = ([a, b]) => `${a.toFixed(0)} + ${b.toFixed(1)}`, open = load(code), high = load(code, { pitch: 96 }), rubbed = load(code, { rub: 100, shape: 0 }), late = load(code, { decay: 1 }, { from: 2, to: 2.5 }), bus = load(busCode('anvil_m'), {}, { input: 0.3, strike: false }), pulsing = load(busCode('anvil_m'), { pulse: 50 }, { input: 0.3, strike: false })
  for (const [x, most] of [[open, 260], [high, 200], [rubbed, 420], [late, 190], [bus, 60], [pulsing, 80]]) assert.ok(x[0] + 10 * x[1] < most, `${show(x)} against ${most}`)
  const d = new Hands('anvil_m', { release: 0.1 }); d.ran = 0; d.run(1); assert.equal(d.ran, 0, 'silent and asleep'); for (const k of [60, 64, 67]) d.down(k); d.run(0.5); assert.equal(d.playing, 3); for (const k of [60, 64, 67]) d.up(k); d.run(1.6); assert.equal(d.playing, 0); d.ran = 0; assert.equal(top(d.run(1)), 0); assert.equal(d.ran, 0)
  console.log(`# simple + slow operations a sample. One voice: as it opens ${show(open)}; three octaves up ${show(high)}; string, rubbed ${show(rubbed)}; Decay 1 s, after 2 s ${show(late)}. Bus ${show(bus)}, with Pulse ${show(pulsing)}. Sixteen as it opens ${show(open.map((x, i) => 16 * x + bus[i]))}. Asleep: 0 voices`)
})
test('a note without gestures sounds as it did before the fingers came', () => { console.log(`# four settings at 48 points each: at most ${asBefore('anvil_m', code).toFixed(0)} dB below the peak apart`) })
test('a new note takes its finger as it is, whatever the last finger on this voice did', () => {
  // The voice first plays a note with a finger far off, falls silent, and then plays one without. A voice that never heard a finger must sound the same.
  const play = was => { const d = voiceOf({ decay: 0.05, release: 0.05, slack: 0, width: 0 }); for (const [k, v] of Object.entries(was)) d.set(k, v); d.on(60); d.run(0.32); d.off(); d.run(3.2); for (const k of Object.keys(was)) d.set(k, 0); d.on(64); return d.run(0.1)[0] }, a = play({ bend: 0 }), b = play({ bend: 7, morph: 0.5, edge: -0.5, glow: -0.5 }), worst = Math.max(...a.map((x, i) => Math.abs(x - b[i]))) / M.peak(a)
  assert.ok(worst < 1e-6, `${worst}`)
})
test('a finger that stops within 33 ms of the last picture is still shown', () => { const d = new Hands('anvil_m'); d.down(48, 100, 1).run(0.05); d.press(60, 1); const a = d.hero.paint(); d.press(127, 1); assert.equal(d.hero.paint(), a, 'not at once'); d.run(0.05); const b = d.hero.paint(); assert.notEqual(b, a); d.run(0.2); assert.equal(d.hero.paint(), b) })
test('partials that rest are not missed: with all of them always at work the sound is the same down to -200 dB', () => {
  const never = ['on2', 'on3', 'on4'].reduce((c, n) => { assert.ok(c.includes(`if (${n}) {`)); return c.replace(`if (${n}) {`, `if (${n} > -1) {`) }, code); let worst = 0, slept = 0
  for (const p of [{ shape: 0, material: 90, decay: 0.8 }, { shape: 75, material: 100, decay: 0.5, grit: 60 }, { shape: 25, decay: 1, rub: 40, release: 0.3 }]) {
    const a = compile(code, { params: p }), b = compile(never, { params: p }), both = (k, v) => { a.set(k, v); b.set(k, v) }
    for (const [i, k] of [48, 72, 60].entries()) { both('pitch', k); both('velocity', 120); both('strike', i + 1); for (const held of [1, 0]) { if (!held) both('velocity', 0); const x = a.process([], 38400)[0], y = b.process([], 38400)[0]; worst = Math.max(worst, ...x.map((v, j) => Math.abs(v - y[j]))) } }
    slept += load(code, p, { from: 0.8, to: 1.2, strike: true })[0] < load(never, p, { from: 0.8, to: 1.2, strike: true })[0] ? 1 : 0
  }
  assert.ok(worst < 1e-10, `${worst}`); assert.ok(slept >= 2, `only ${slept} of 3 saved anything`); console.log(`# three objects, three notes each: ${M.db(worst).toFixed(0)} dBFS apart at most; ${slept} of 3 cost less after 0.8 s`)
})
test('a hard note that has rung away makes room before soft ones that still sound, but not while a finger rubs it', () => {
  const d = new Hands('anvil_m', { decay: 1, touch: 50 }); d.down(36, 100); d.down(60, 127, 1).run(0.9); for (let i = 0; i < 14; i++) d.down(64 + i, 60, 2); d.down(90, 100, 3); assert.ok(!d.script.pitchOf.includes(60) && d.script.pitchOf.includes(36))
  const q = new Hands('anvil_m', { decay: 1, touch: 50 }); q.down(36, 100); q.down(60, 60, 1).press(127, 1); for (let i = 0; i < 14; i++) q.down(64 + i, 100, 2); q.run(0.9); for (let i = 0; i < 6; i++) q.down(90 + i, 100, 3); assert.ok(q.script.pitchOf.includes(60), 'the rubbed note stays')
})
test('the pulse is the same left and right, to the last bit', () => { const d = new Hands('anvil_m', { width: 0, pulse: 80 }); d.down(60); const [l, r] = d.run(0.6); assert.ok(top([l, r]) > 0.01 && equal(l, r)) })
