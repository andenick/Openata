import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { compile } from '../../genexpr/genexpr.mjs'
import * as M from '../../genexpr/measure.mjs'
import { Hands, SR, asBefore, apart, busCode, equal, load, loudness, top, voiceCode } from '../anvil_m/hands.mjs'

const code = voiceCode('weather_m')
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
let count = 0
/** Equal to the last bit. Not deepEqual: on two long signals that differ it runs out of memory while it writes the difference. */
const same = (a, b, m = 'the signals differ') => assert.ok(a.length === b.length && a.every((v, i) => v === b[i]), m)
/** Largest step in y, the one from the end of x into y included: a change falls exactly on that seam. */
const seam = (x, y) => Math.max(M.maxStep(y), Math.abs(y[0] - x.at(-1)))
const voiceOf = (p = {}, sr = 48000) => { const d = compile(code, { sr, params: p }); return Object.assign(d, { on: (k, v = 127) => { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d }, off: () => { d.set('velocity', 0); return d }, run: s => d.process([], Math.round(s * sr)) }) }
const C3 = 440 * 2 ** (-9 / 12), calm = { wind: 0, rain: 100, splash: 0, tone: 16000, width: 0 }, air = { wind: 100, rain: 0, tone: 16000, gusts: 0, attack: 0.005 }
/** The generator of Park and Miller in whole numbers, and the drops it must give: times in s, octaves above the key, force, place. */
const roll = s => Number(BigInt(s) * 16807n % 2147483647n), unit = s => s / 2147483647
function drops({ key = 60, seed = 1, density, scatter = 3, focus = 0, seconds }) {
  let s = roll(1 + seed * 7919 + key * 104729), t = 0; const list = []
  while (t < seconds) { s = roll(s); const gap = -Math.log(unit(s)) / density; s = roll(s); const u = list.length ? unit(s) * scatter : 0, half = Math.round(u * 2) / 2, lattice = Math.min(Math.floor(half) + (half % 1 ? Math.log2(1.5) : 0), scatter); s = roll(s); const place = list.length ? 2 * unit(s) - 1 : 0; s = roll(s); list.push({ t, oct: u + (lattice - u) * focus / 100, place, force: list.length ? 0.12 + 0.88 * unit(s) ** 2.5 : 1 }); t += gap }
  return list
}
/** The first seed whose second drop stays away for that many seconds. */
const alone = (seconds, key = 60) => { let seed = 1; while (drops({ key, seed, density: 0.3, seconds: 60 })[1].t < seconds) seed++; return seed }
/** The drops played by decaying sines, through the same one-pole filter as Tone. */
function play(list, { ring, density, seconds, tone = 16000, hz = C3, rise = 0 }) {
  const n = Math.round(seconds * 48000), y = new Float64Array(n), r = Math.exp(-6907.755 / (ring * 48000)), even = 1 / Math.sqrt(1 + density * ring / 7000)
  for (const d of list) { const at = Math.ceil(d.t * 48000 - 1e-6), w = 2 * Math.PI * hz * 2 ** d.oct / 48000; for (let i = at, g = d.force * even, k = 0; i < n && g > 1e-6; i++, k++, g *= r) y[i] += g * Math.sin(w * k) }
  let l = 0; const c = 1 - Math.exp(-2 * Math.PI * tone / 48000); return y.map(v => l += c * (v - l))
}
/** Share of the power within a band. */
function share(y, lo, hi, n = 16384) {
  let inside = 0, all = 0
  for (let from = 0; from + n <= y.length; from += n) { const re = new Float64Array(n), im = new Float64Array(n); for (let i = 0; i < n; i++) re[i] = y[from + i] * (0.5 - 0.5 * Math.cos(2 * Math.PI * i / n)); for (let i = 1, j = 0; i < n; i++) { let m = n >> 1; for (; j & m; m >>= 1) j ^= m; j ^= m; if (i < j) [re[i], re[j]] = [re[j], re[i]] } for (let s = 2; s <= n; s *= 2) for (let k = 0; k < s / 2; k++) { const c = Math.cos(-2 * Math.PI * k / s), d = Math.sin(-2 * Math.PI * k / s); for (let i = k; i < n; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } } for (let i = 1; i < n / 2; i++) { const p = re[i] ** 2 + im[i] ** 2, f = i * 48000 / n; all += p; if (f >= lo && f <= hi) inside += p } }
  return inside / all
}
/** Finds the one factor between two signals, returns it and what is left over in dB. */
const fit = (y, model) => { let a = 0, b = 0; for (let i = 0; i < y.length; i++) { a += y[i] * model[i]; b += model[i] ** 2 } const g = a / b; return [g, M.db(M.rms(y.map((v, i) => v - g * model[i])) / M.rms(y))] }

test('one key at velocity 100 peaks between -18 and -9 dBFS over the keyboard', () => {
  const got = []; for (const [k, p] of [[60, {}], [36, {}], [48, {}], [72, {}], [84, {}], [60, { focus: 0 }], [60, { focus: 100 }], [60, { density: 100 }], [60, { rain: 0 }]]) { const a = M.db(Math.max(...voiceOf(p).on(k, 100).run(5).slice(0, 2).map(y => M.peak(y)))); got.push(a); assert.ok(a > -18 && a < -9, `key ${k} ${JSON.stringify(p)}: ${a}`) } console.log(`# default C3 ${got[0].toFixed(1)} dBFS, all ${Math.min(...got).toFixed(1)} to ${Math.max(...got).toFixed(1)}`)
})
test('Rain is exactly the drops that theory asks for: time, pitch, loudness and ring of each', () => {
  let worst = -999; for (const [density, ring, scatter, focus, seed] of [[3, 200, 3, 0, 1], [5, 60, 5, 100, 2], [2, 700, 2, 50, 9]]) { const seconds = 3, list = drops({ density, scatter, focus, seconds, seed }), y = voiceOf({ ...calm, density, ring, scatter, focus, seed }).on(60).run(seconds)[0], m = play(list, { ring, density, seconds }), [g, left] = fit(y.subarray(2400), m.subarray(2400)); worst = Math.max(worst, left); near(g, 0.23, 0.002, 'level'); assert.ok(left < -28, `density ${density}, ring ${ring}: ${left}`) } console.log(`# three rains equal their model, ${worst.toFixed(0)} dB left over at most`)
})
test('Density is the mean number of drops a second, with exponential gaps; Focus puts them on octaves and fifths', () => {
  // The drops are proved above to be these. Here are their statistics.
  const d = drops({ density: 9, seconds: 300, focus: 100 }), gaps = d.slice(1).map((x, i) => x.t - d[i].t), mean = M.mean(gaps), dev = Math.sqrt(M.mean(gaps.map(g => (g - mean) ** 2))); near(d.length / 300, 9, 0.6); near(dev / mean, 1, 0.08); assert.ok(d.every(x => [0, Math.log2(1.5), 1].some(k => Math.abs(x.oct - Math.floor(x.oct) - k) < 1e-9)))
  // In the sound: count hits by their first sample, a kink that nothing else makes.
  const y = voiceOf({ ...calm, density: 40, ring: 5, scatter: 0 }).on(60).run(6)[0], want = drops({ density: 40, scatter: 0, seconds: 6 }).length; let n = 0, quiet = 99; for (let i = 2; i < y.length; i++) { quiet++; if (Math.abs(y[i] - 2 * y[i - 1] + y[i - 2]) > 0.0007 && quiet > 24) { n++; quiet = 0 } } near(n / want, 1, 0.12, `${n} heard of ${want}`)
})
test('every key starts with a drop at its own pitch, and Ring is its 60 dB time', () => {
  for (const [key, ring] of [[60, 500], [72, 2000]]) { const f = C3 * 2 ** ((key - 60) / 12), y = voiceOf({ ...calm, density: 0.3, ring, seed: alone(ring * 6e-4, key) }).on(key).run(ring / 1000 * 0.6)[0], n = Math.round(ring * 4.8), a = i => M.tone(y, f, { from: i * n + 480, to: (i + 1) * n + 480 }).amp; near(M.db(a(0) / a(4)), 24, 0.3); const p = M.tone(y, f, { from: 480, to: 480 + 4800 }).phase, q = M.tone(y, f, { from: 960, to: 960 + 4800 }).phase; let d = q - p - 2 * Math.PI * f / 100; d -= 2 * Math.PI * Math.round(d / 2 / Math.PI); near(1200 * Math.log2(1 + d * 100 / 2 / Math.PI / f), 0, 2, 'cents') }
})
test('the loudness stays about the same from 3 to 400 drops a second', () => {
  const l = [3, 10, 40, 150, 400].map(density => M.db(M.rms(voiceOf({ ...calm, density, ring: 700 }).on(60).run(6)[0]))); assert.ok(Math.max(...l) - Math.min(...l) < 6, l.map(x => x.toFixed(1)).join(' ')); console.log(`# rain level at 3, 10, 40, 150, 400 drops a second: ${l.map(x => x.toFixed(1)).join(', ')} dBFS`)
})
test('Rise lets a drop climb by its semitones over the ring time, Splash adds noise to it', () => {
  const crossings = (y, a, b) => { const z = []; for (let i = Math.round(a * 48000) + 1; i < b * 48000; i++) if (y[i - 1] < 0 && y[i] >= 0) z.push(i - y[i] / (y[i] - y[i - 1])); return (z.length - 1) * 48000 / (z.at(-1) - z[0]) }
  const y = voiceOf({ ...calm, density: 0.3, ring: 800, rise: 12, seed: alone(0.7) }).on(60).run(0.7)[0]; for (const t of [0.1, 0.3, 0.6]) near(12 * Math.log2(crossings(y, t - 0.03, t + 0.03) / C3), 12 * t / 0.8, 0.4, `after ${t} s`)
  const hiss = splash => share(voiceOf({ ...calm, splash, ring: 100, scatter: 0 }).on(60).run(2)[0], 3000, 15000); assert.ok(hiss(0) < 1e-3 && hiss(100) > 10 * hiss(0) + 0.003, `${hiss(0)} ${hiss(100)}`)
})
test('Focus: free wind is broad, focused wind lies on the key and its harmonics, all equally loud', () => {
  const y = (focus, key = 60) => voiceOf({ ...air, focus }).on(key).run(4)[0].subarray(24000), on = (x, f) => share(x, f * 0.94, f * 1.06), free = on(y(0), C3), tuned = [1, 2, 3].map(h => on(y(100), h * C3)); assert.ok(free < 0.15, `${free}`); assert.ok(tuned[0] > 0.6 && tuned[1] > 0.03, tuned.join(' ')); assert.ok(on(y(100, 67), C3 * 1.5) > 0.6); const l = [0, 50, 100].map(f => M.db(M.rms(y(f)))); assert.ok(Math.max(...l) - Math.min(...l) < 3.5, l.join(' '))
  console.log(`# power within a semitone of the key: Focus 0 ${(100 * free).toFixed(0)} %, Focus 100 ${(100 * tuned[0]).toFixed(0)} %; levels ${l.map(x => x.toFixed(1)).join(', ')} dBFS`)
})
test('Gusts swell the wind, more slowly with a longer Pace, and 0 blows evenly', () => {
  const l = (gusts, pace) => { const y = voiceOf({ ...air, focus: 0, gusts, pace }).on(60).run(10)[0], e = []; for (let i = 24000; i + 9600 <= y.length; i += 9600) e.push(M.db(M.rms(y, i, i + 9600))); return e }, wide = e => Math.max(...e) - Math.min(...e), step = e => M.mean(e.slice(1).map((v, i) => Math.abs(v - e[i])))
  const a = wide(l(0, 1)), b = l(100, 1), c = l(100, 6); assert.ok(a < 5, `${a}`); assert.ok(wide(b) > 10, `${wide(b)}`); assert.ok(step(b) > 1.8 * step(c), `${step(b)} ${step(c)}`); console.log(`# wind level moves ${a.toFixed(1)} dB at Gusts 0 and ${wide(b).toFixed(1)} dB at 100`)
})
test('Tone is a first-order low-pass', () => { const y = tone => share(voiceOf({ ...air, focus: 0, tone }).on(84).run(2)[0], 5000, 20000) * M.rms(voiceOf({ ...air, focus: 0, tone }).on(84).run(2)[0]) ** 2; const f = 10000, H = (f, c) => { const a = 1 - Math.exp(-2 * Math.PI * c / 48000), w = 2 * Math.PI * f / 48000; return a * a / (1 + (1 - a) ** 2 - 2 * (1 - a) * Math.cos(w)) }; const got = 10 * Math.log10(y(1000) / y(16000)), lo = 10 * Math.log10(H(5000, 1000) / H(5000, 16000)), hi = 10 * Math.log10(H(20000, 1000) / H(20000, 16000)); assert.ok(got < lo && got > hi, `${got} between ${hi} and ${lo} at ${f}`) })
test('Attack is for the wind only, Release fades both, Velocity scales by its hint', () => {
  const lone = { ...calm, density: 0.3, ring: 4000, seed: alone(1.5) }, at = (y, t) => M.tone(y, C3, { from: Math.round(t * 48000), to: Math.round((t + 0.05) * 48000) }).amp; near(M.db(at(voiceOf({ ...lone, attack: 10 }).on(60).run(0.3)[0], 0.02) / at(voiceOf({ ...lone, attack: 0.005 }).on(60).run(0.3)[0], 0.02)), 0, 0.01)
  const d = voiceOf({ ...lone, release: 0.5 }).on(60); d.run(0.3); d.off(); const y = d.run(0.6)[0]; near(M.db(at(y, 0.05) / at(y, 0.3)), 30 + 0.25 * 15, 0.5); d.run(0.6); assert.ok(M.peak(d.run(0.1)[0]) < 1e-5)
  const w = voiceOf({ ...air, focus: 0, attack: 2 }).on(60).run(8)[0], full = M.rms(w, 288000, 384000); near(M.rms(w, 86400, 105600) / full, 0.9, 0.12)
  const v = (touch, vel) => at(voiceOf({ ...lone, touch }).on(60, vel).run(0.2)[0], 0.05); near(M.db(v(100, 64) / v(100, 127)), M.db(64 / 127), 0.05); near(v(0, 1), v(0, 127), 1e-9)
})
test('the same key and seed give the same weather, other seeds and keys another', () => {
  const y = (p, k = 60) => voiceOf(p).on(k).run(1.5)[0], a = y({}); same(a, y({})); assert.ok(M.rms(a.map((v, i) => v - y2[i])) > 0.3 * M.rms(a)); const c = drops({ density: 9, seconds: 2, key: 62 }), b = drops({ density: 9, seconds: 2 }); assert.notEqual(b[1].t, c[1].t)
  const d = voiceOf({ release: 0.1 }).on(60), one = d.run(0.5)[0]; d.off().run(2.0004); const two = d.on(60).run(0.5)[0]; assert.ok(M.rms(one.map((v, i) => v - two[i])) < 0.02 * M.rms(one), 'also the second time')
})
const y2 = voiceOf({ seed: 2 }).on(60).run(1.5)[0]
test('44.1, 48 and 96 kHz agree, no DC, Width 0 is mono, pitch bend reaches the wind', () => {
  const r = [44100, 48000, 96000].map(sr => M.db(M.rms(voiceOf({ wind: 0 }, sr).on(60).run(3)[0]))); near(r[0], r[1], 0.3); near(r[2], r[1], 0.3); const w = [44100, 96000].map(sr => M.db(M.rms(voiceOf({ ...air, focus: 50 }, sr).on(60).run(4)[0]))); near(w[0], w[1], 1.5)
  near(M.mean(voiceOf({ density: 400, ring: 3, wind: 0, rain: 100 }).on(84).run(3)[0]), 0, 0.0003); const [a, b] = voiceOf({ width: 0 }).on(60).run(0.5); same(a, b); const [c, d] = voiceOf({ width: 100 }).on(60).run(1); assert.ok(M.rms(c.map((v, i) => v - d[i])) > 0.2 * M.rms(c))
  const x = voiceOf({ ...air, focus: 100, bend: 2 }).on(60).run(3)[0].subarray(24000), f = C3 * 2 ** (1 / 6); assert.ok(share(x, f * 0.95, f * 1.05) > 0.55)
})
test('a drop on a ringing one, a control and a new key do not click', () => {
  const p = { ...calm, scatter: 0, ring: 2000, density: 20 }, first = voiceOf({ ...p, density: 0.3 }).on(60).run(0.1)[0], y = voiceOf(p).on(60).run(4)[0]; assert.ok(M.maxStep(y) / M.peak(y) < 1.3 * M.maxStep(first) / M.peak(first), `${M.maxStep(y) / M.peak(y) / M.maxStep(first) * M.peak(first)}`)
  for (const [k, v] of [['level', -24], ['rain', 0], ['wind', 100], ['tone', 200], ['focus', 0], ['ring', 50], ['width', 100], ['bend', 2]]) for (const at of [0.3, 0.301, 0.302]) { const d = voiceOf({ ...calm, density: 0.3, ring: 3000, seed: alone(1) }).on(60); d.run(at); const x = d.run(0.05)[0], a = M.maxStep(x); d.set(k, v); const b = seam(x, d.run(0.03)[0]); d.run(0.2); const c = M.maxStep(d.run(0.1)[0]); assert.ok(b < 1.4 * Math.max(a, c), `${k}: ${b / Math.max(a, c)}`) }
})
test('every extreme stays finite and bounded', () => {
  // One voice before the ceiling: eight drops of full size with Output at +12 dB make 7.4, and wind comes on top.
  const r = M.extremes(p => { const d = compile(code, { params: { velocity: 127, ...p } }), run = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) d.set('strike', n + 1); return run(x, m) }; return d }, { limit: 10, seconds: 0.15, corners: 16 }); assert.deepEqual(r.fail, []); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)} with Output at +12 dB`)
})
test('the display shows the drops the voice plays, and follows the controls', () => {
  const p = new Hands('weather_m'), circles = s => (s.match(/a[\d.]+ [\d.]+ 0 1 1/g) ?? []).length / 2; p.set('wind', 0); assert.equal(circles(p.hero.paint()), drops({ density: 9, seconds: 4 }).length); p.set('wind', 50)
  for (const [k, v] of [['wind', 90], ['rain', 40], ['focus', 10], ['density', 30], ['ring', 100], ['gusts', 100], ['scatter', 5], ['rise', 12], ['seed', 7]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})

// ---- fingers, chords and the whole device
const presets = JSON.parse(fs.readFileSync(new URL('./presets.json', import.meta.url))).presets, menus = ['electronic', 'hiphop', 'ambient', 'songs', 'bands'], place = p => presets.filter(x => x.group === p.group).indexOf(p) + 1
const said = (d, k) => d.voices[d.script.pitchOf.indexOf(k)].told

test('1, 4, 8, 16 and 24 notes, each with its own pressure, slide and bend: every finger changes its own note and no other', () => {
  const rows = []; for (const n of [1, 4, 8, 16, 24]) { const { b, right, wrong, amounts, sounding } = apart('weather_m', n, {}); assert.equal(wrong, 0, `${n} notes`); assert.equal(sounding, Math.min(n, 16)); rows.push(`${n}: ${right}`)
    // And by the right amount: press 60 % to Wind, slide 80 % to Rain from where the finger landed, bend in semitones.
    b.voices.forEach((v, i) => { if (b.script.stateOf[i] !== 1) return; const m = amounts[b.script.channelOf[i]]; near(v.told.storm, m.press / 127 * 0.6, 1e-9, 'Wind'); near(v.told.pour, (m.slide - 40) / 127 * 0.8, 1e-9, 'Rain'); near(v.told.bend, m.bend, 0.004, 'bend') }) }
  console.log(`# voices compared sample for sample after each move, all as they should be: ${rows.join(', ')}`)
})
test('the finger is heard: pressure raises the wind, slide the number of drops, the wheel frees both, and a bend takes ringing drops along', () => {
  const wind = x => { const d = new Hands('weather_m', { rain: 0, gusts: 0, attack: 0.05, press_amt: 100 }); d.press(x, 1).down(60, 100, 1).run(0.5); return M.db(M.rms(d.run(1.5)[0])) }, w = [0, 64, 127].map(wind); assert.ok(w[1] > w[0] + 5 && w[2] > w[1] + 3, w.join(' '))
  const fall = x => { const d = new Hands('weather_m', { ...calm, wind: 0, density: 10, ring: 5, scatter: 0, slide_amt: 100 }); d.slide(0, 1).down(60, 100, 1).slide(x, 1).run(0.1); const y = d.run(3)[0]; let n = 0, quiet = 99; for (let i = 2; i < y.length; i++) { quiet++; if (Math.abs(y[i] - 2 * y[i - 1] + y[i - 2]) > 0.0005 && quiet > 24) { n++; quiet = 0 } } return n / 3 }, f = [0, 32, 64].map(fall); near(f[1] / f[0], 2, 0.7, 'a quarter of the way doubles them'); near(f[2] / f[0], 4, 1.6)
  const on = wheel => { const d = new Hands('weather_m', { rain: 0, gusts: 0, focus: 100, attack: 0.05 }); d.cc(1, wheel).down(60).run(0.5); return share(d.run(1.5)[0], C3 * 0.94, C3 * 1.06) }, k = [on(0), on(127)]; assert.ok(k[0] > 0.6 && k[1] < 0.15, k.join(' '))
  let worst = 0; for (const st of [2, -5, 7]) { const d = new Hands('weather_m', { ...calm, density: 0.3, ring: 3000, seed: alone(1.2) }); d.down(60, 100, 1).run(0.3); d.bend(st, 1).run(0.05); const y = d.run(0.6)[0], hz = C3 * 2 ** (st / 12), n = 9600, p = M.tone(y, hz, { to: n }).phase, q = M.tone(y, hz, { from: 480, to: 480 + n }).phase; let e = q - p - 2 * Math.PI * hz / 100; e -= 2 * Math.PI * Math.round(e / 2 / Math.PI); const c = 1200 * Math.log2(1 + e * 100 / 2 / Math.PI / hz); worst = Math.max(worst, Math.abs(c)); near(c, 0, 2, `bend ${st}`) }
  console.log(`# wind ${w.map(x => x.toFixed(1)).join(', ')} dBFS at pressure 0, 64, 127; ${f.map(x => x.toFixed(0)).join(', ')} drops a second at slide 0, 32, 64; power on the key ${(100 * k[0]).toFixed(0)} % and with the wheel up ${(100 * k[1]).toFixed(0)} %; a ringing drop follows the bend within ${worst.toFixed(2)} cents`)
})
test('Ring lengthens the drops of one note, Tone opens it, and both work below 0', () => {
  const left = (amt, x) => { const d = new Hands('weather_m', { ...calm, density: 0.3, ring: 400, seed: alone(0.9), press_to: 'Ring', press_amt: amt }); d.press(x, 1).down(60, 100, 1).run(0.05); const y = d.run(0.5)[0], a = i => M.tone(y, C3, { from: i * 4800, to: (i + 1) * 4800 }).amp; return M.db(a(0) / a(2)) }; near(left(100, 0), 30, 0.5); near(left(100, 127), 30 / 8, 0.3); near(left(-33, 127), 60, 2)
  const light = amt => { const d = new Hands('weather_m', { rain: 0, gusts: 0, focus: 0, tone: 1000, attack: 0.02, press_to: 'Tone', press_amt: amt }); d.press(127, 1).down(84, 100, 1).run(0.2); return share(d.run(1)[0], 3000, 20000) }; assert.ok(light(100) > 2 * light(0) && light(-100) < 0.5 * light(0), `${light(-100)} ${light(0)} ${light(100)}`)
})
test('sixteen voices, each with its own rain; more keys than that keep the bass and hang nothing; voices free themselves', () => {
  const d = new Hands('weather_m', { release: 0.1 }); assert.equal(d.voices.length, 16); d.down(36, 60); for (let i = 0; i < 40; i++) d.down(48 + i, 90, i % 16); const y = d.run(0.3); assert.equal(d.script.stateOf.filter(s => s === 1).length, 16); assert.ok(d.script.pitchOf.includes(36), 'the bass'); assert.ok(top(y) <= 0.8901)
  const sounds = d.each.map(e => e[0]); for (let i = 1; i < 16; i++) assert.ok(!equal(sounds[0], sounds[i])); for (let k = 0; k < 128; k++) for (let c = 0; c < 16; c++) d.up(k, c); d.run(1.2); assert.equal(d.playing, 0); assert.equal(top(d.run(0.1)), 0)
})
test('one key plays a chord, and its finger moves every note of it and no other', () => {
  const d = new Hands('weather_m', { chord: 'Major 7' }); d.down(48, 100, 1).down(72, 100, 2); d.run(0.05); assert.equal(d.playing, 8); d.press(90, 1).bend(1, 1); for (const k of [48, 52, 55, 59]) { near(said(d, k).bend, 1, 0.004); near(said(d, k).storm, 90 / 127 * 0.6, 1e-9) } for (const k of [72, 76, 79, 83]) { assert.equal(said(d, k).bend ?? 0, 0); assert.equal(said(d, k).storm ?? 0, 0) }
})
test('no gesture clicks, however suddenly it comes, and neither does a stolen voice', () => {
  // One ringing drop and nothing else, so that every step is that of a sine.
  const p = { ...calm, density: 0.3, ring: 3000, seed: alone(1.2), release: 3 }, rows = []
  for (const goal of ['Rain', 'Focus', 'Ring', 'Tone', 'Pitch']) { let worst = 0; for (const at of [0.5, 0.5011, 0.5023]) { const d = new Hands('weather_m', { ...p, press_to: goal, press_amt: goal === 'Pitch' ? 17 : goal === 'Rain' ? -100 : 100, tone: goal === 'Tone' ? 1000 : 16000 }); d.down(60, 100, 1).run(at); const y = d.run(0.05)[0], calmly = M.maxStep(y); d.press(127, 1); const z = d.run(0.004)[0]; d.run(0.1); worst = Math.max(worst, M.seam(y, z) / Math.max(calmly, M.maxStep(d.run(0.05)[0]))) } rows.push(`${goal} ${worst.toFixed(2)}`); assert.ok(worst < 1.3, `${goal}: ${worst}`) }
  const hiss = { ...air, focus: 60, attack: 0.02, press_to: 'Wind', press_amt: 100 }, d = new Hands('weather_m', hiss); d.down(60, 100, 1).run(0.5); const y = d.run(0.2)[0]; d.press(127, 1); const z = d.run(0.004)[0]; d.run(0.2); assert.ok(M.seam(y, z) < 1.2 * Math.max(M.maxStep(y), M.maxStep(d.run(0.2)[0])), 'Wind')
  const q = new Hands('weather_m', { ...air, focus: 80, attack: 0.02 }); for (let i = 0; i < 16; i++) q.down(48 + i, 100); q.run(0.5); const was = q.run(0.2); q.down(80, 100); const now = q.run(0.02); assert.ok(M.seam(was[0], now[0]) < 1.5 * M.maxStep(was[0]), `stolen: ${M.seam(was[0], now[0]) / M.maxStep(was[0])}`)
  console.log(`# largest step in the first 4 ms against the steepest step before or after: ${rows.join(', ')}`)
})
test('nothing leaves above -1 dBFS: 24 keys at 127, fully pressed, Output at +12 dB; below that the ceiling changes nothing', () => {
  const tops = []; for (const p of [{}, { level: 12 }, { level: 12, wind: 100, focus: 0, gusts: 100, attack: 0.005, tone: 16000, pace: 0.2 }, { level: 12, rain: 100, density: 400, ring: 3, splash: 100, tone: 16000 }]) { const d = new Hands('weather_m', p); for (let i = 0; i < 24; i++) d.down(36 + 2 * i, 127, 1 + i % 15); for (let c = 1; c < 16; c++) d.press(127, c).slide(127, c); tops.push(top(d.run(0.6))); assert.ok(tops.at(-1) <= 0.8901, `${tops.at(-1)}`) }
  const d = new Hands('weather_m'); for (const k of [48, 60, 64]) d.down(k, 90); const y = d.run(0.5); assert.ok(top(y) < 0.89); for (const s of [0, 1]) assert.ok(equal(y[s], d.each.reduce((a, v) => a.map((x, i) => x + v[s][i]), new Float64Array(24000))), 'the sum of the voices, to the last bit')
  console.log(`# highest peaks ${tops.map(x => M.db(x).toFixed(2)).join(', ')} dBFS`)
})
test('every preset comes from its menu, sounds, is as loud as the others within 3 dB, stays below full scale and has no offset', () => {
  assert.ok(presets.length >= 25); assert.equal(new Set(presets.map(p => p.name)).size, presets.length); const rows = []; let high = 0
  for (const p of [null, ...presets]) {
    const d = new Hands('weather_m'); if (p) { d.set(p.group, place(p)); for (const [k, v] of Object.entries(p.values)) { const c = d.params[k]; assert.equal(c.value, c.spec.parameter_enum ? c.spec.parameter_enum.indexOf(v) : v, `${p.name}: ${k}`) } d.run(0.1) }
    for (const k of [60, 64, 67, 71]) d.down(k, 92); const y = d.run(2.4); assert.ok(M.finite(...y)); rows.push([p?.name ?? 'as it opens', loudness(y)]); assert.ok(Math.abs(M.mean(y[0])) < 0.02 * M.rms(y[0]) + 1e-4, rows.at(-1)[0])
    d.press(127); for (let k = 40; k < 52; k++) d.down(k, 127); high = Math.max(high, top(d.run(0.2)))
  }
  const l = rows.map(r => r[1]); assert.ok(Math.max(...l) - Math.min(...l) < 3, rows.map(r => `${r[0]} ${r[1].toFixed(1)}`).join(', ')); assert.ok(high <= 0.8901, `${high}`); for (const g of menus) assert.ok(presets.filter(p => p.group === g).length >= 5, g)
  console.log(`# ${presets.length} presets, loudest 400 ms ${Math.min(...l).toFixed(1)} to ${Math.max(...l).toFixed(1)} LUFS; sixteen keys at 127, pressed, peak at ${M.db(high).toFixed(2)} dBFS`)
})
test('load: wind that is off and rain that is off cost nothing, and neither does silence', () => {
  const show = ([a, b]) => `${a.toFixed(0)} + ${b.toFixed(1)}`, both = load(code), rain = load(code, { wind: 0 }), wind = load(code, { rain: 0 }), storm = load(code, { density: 400, pour: 1 }), bus = load(busCode('weather_m'), {}, { input: 0.3, strike: false })
  for (const [x, most] of [[both, 420], [rain, 380], [wind, 290], [storm, 480], [bus, 40]]) assert.ok(x[0] + 10 * x[1] < most, `${show(x)} against ${most}`); assert.ok(rain[0] < both[0] - 30 && wind[0] < both[0] - 100)
  const d = new Hands('weather_m', { release: 0.1 }); d.ran = 0; d.run(1); assert.equal(d.ran, 0, 'silent and asleep'); for (const k of [60, 64, 67]) d.down(k); d.run(0.5); assert.equal(d.playing, 3); for (const k of [60, 64, 67]) d.up(k); d.run(1.6); assert.equal(d.playing, 0); d.ran = 0; assert.equal(top(d.run(1)), 0); assert.equal(d.ran, 0)
  console.log(`# simple + slow operations a sample. One voice: as it opens ${show(both)}; rain alone ${show(rain)}; wind alone ${show(wind)}; the worst storm ${show(storm)}. Bus ${show(bus)}. Sixteen as it opens ${show(both.map((x, i) => 16 * x + bus[i]))}. Asleep: 0 voices`)
})
test('the display shows the key and what its finger does', () => {
  const d = new Hands('weather_m'); d.press(127, 1).down(64, 100, 1); const a = d.hero.paint(); assert.match(a, /E3/); d.run(0.05); d.slide(120, 1); const b = d.hero.paint(); assert.notEqual(a, b); d.run(0.05); d.press(0, 1); assert.notEqual(d.hero.paint(), b)
})
test('a note without gestures sounds as it did before the fingers came', () => { console.log(`# four settings at 48 points each: at most ${asBefore('weather_m', code).toFixed(0)} dB below the peak apart`) })
test('a new note takes its finger as it is, whatever the last finger on this voice did', () => {
  // Rain, and wind as far as its level and speed go; its bands keep the last bit of noise they rang with, at whatever pitch that was.
  // The voice first plays a note with a finger far off, falls silent, and then plays one without. A voice that never heard a finger must sound the same.
  const play = was => { const d = voiceOf({ release: 0.05, ring: 20, attack: 0.02, gusts: 40, wind: 0 }); for (const [k, v] of Object.entries(was)) d.set(k, v); d.on(60); d.run(0.32); d.off(); d.run(3.2); for (const k of Object.keys(was)) d.set(k, 0); d.on(64); return d.run(0.1)[0] }, a = play({ bend: 0 }), b = play({ bend: 7, storm: 0.6, pour: 0.5, clarity: -0.5, glow: -0.5, air: -0.5 }), worst = Math.max(...a.map((x, i) => Math.abs(x - b[i]))) / M.peak(a)
  assert.ok(worst < 1e-6, `${worst}`)
  const gust = x => { const d = voiceOf({ release: 0.05, attack: 0.02, gusts: 0, rain: 0, focus: 100 }); d.set('storm', x); d.on(60); d.run(0.32); d.off(); d.run(3.2); d.set('storm', 0); d.on(60); return d.run(0.1)[0] }, p = gust(0), q = gust(0.6); assert.ok(p.every((x, i) => Math.abs(x - q[i]) < 1e-6 * M.peak(p)), 'the level of the wind')
})
test('a finger that stops within 33 ms of the last picture is still shown', () => { const d = new Hands('weather_m'); d.down(48, 100, 1).run(0.05); d.press(60, 1); const a = d.hero.paint(); d.press(127, 1); assert.equal(d.hero.paint(), a, 'not at once'); d.run(0.05); const b = d.hero.paint(); assert.notEqual(b, a); d.run(0.2); assert.equal(d.hero.paint(), b) })
test('with Wind and Rain at 0 a note is silent until its finger brings either', () => {
  const go = (press, slide) => { const d = new Hands('weather_m', { wind: 0, rain: 0, gusts: 0, attack: 0.05, focus: 100, scatter: 0 }); d.slide(0, 1).down(60, 100, 1).down(67, 100, 2).run(0.1); d.press(press, 1).slide(slide, 1).run(0.3); return d.run(1.5) }
  assert.equal(top(go(0, 0)), 0); const wind = go(127, 0)[0], rain = go(0, 127)[0]; assert.ok(M.rms(wind) > 0.01 && share(wind, C3 * 0.9, C3 * 1.1) > 0.6, `${M.rms(wind)} ${share(wind, C3 * 0.9, C3 * 1.1)}`); assert.ok(M.rms(rain) > 0.003 && share(rain, C3 * 0.9, C3 * 1.1) > 0.6, `${M.rms(rain)} ${share(rain, C3 * 0.9, C3 * 1.1)}`)
})
test('a gust under a pressed finger stops growing at a fixed strength', () => {
  const at = storm => { const a = 'out2 = (middle - side) * out;'; assert.ok(code.includes(a)); const d = compile(code.replace(a, 'out2 = strong;'), { params: { gusts: 100, pace: 0.2, storm } }); d.set('pitch', 60); d.set('velocity', 127); d.set('strike', 1); return M.peak(d.process([], 96000)[1]) }; assert.ok(at(0) > 0.8 && at(0) <= 1.2001); near(at(1), 0.3 * 2 ** 2.4, 0.001)
})
