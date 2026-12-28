import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const voice = JSON.parse(Object.entries(open('hearth_m').files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher
const common = boxes(boxes(open('hearth_m').doc.patcher).find(b => b.varname === 'shared').patcher).find(b => b.maxclass === 'codebox').code
/** One voice together with the signals it shares with the others: shared.genexpr runs from the start and feeds in1 to in4. */
const compiled = (c, { sr = 48000, params = {} } = {}, shared = common) => {
  const v = compile(c, { sr, params: Object.fromEntries(Object.entries(params).filter(([k]) => k !== 'speed')) }), s = compile(shared, { sr, params: 'speed' in params ? { speed: params.speed } : {} })
  return Object.assign(Object.create(v), { params: { ...v.params, ...s.params }, set: (k, x) => (k in s.params ? s : v).set(k, x), process: (x, n = x[0].length) => v.process(s.process([], n), n) })
}
const code = boxes(boxes(voice).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
/** Swap one piece of the voice's code, and insist that it was there. */
const swap = (a, b, c = code) => { assert.ok(c.includes(a), a); return c.replace(a, b) }
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
let count = 0
const voiceOf = (p = {}, sr = 48000, c = code) => { const d = compiled(c, { sr, params: p }); return Object.assign(d, { on: (k, v = 100) => { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d }, off: () => { d.set('velocity', 0); return d }, run: s => d.process([], Math.round(s * sr)) }) }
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
const plain = { stops: 50, tone: 14000, attack: 2, depth: 0, phaser: 0, age: 0, spread: 0, touch: 0 }

test('one note at velocity 100 peaks between -18 and -9 dBFS on every register, and an eight-note chord stays below full scale', () => {
  const got = []; for (const k of [36, 60, 84]) for (const register of [0, 45, 100]) { const p = new Patch('hearth_m'); p.set('stops', register); p.note(k, 100); const a = M.db(Math.max(...p.process([], 48000).map(y => M.peak(y)))); got.push(a.toFixed(1)); if (register === 45) assert.ok(a > -18 && a < -9, `key ${k}: ${a}`); else assert.ok(a > -18 && a < -9, `key ${k}, register ${register}: ${a}`) }
  const p = new Patch('hearth_m'); for (const k of [36, 48, 55, 60, 64, 67, 72, 76]) p.note(k, 127); const a = M.db(Math.max(...p.process([], 96000).map(y => M.peak(y)))); assert.ok(a < 0, `${a}`); console.log(`# single notes ${got.join(', ')} dBFS, eight keys at full velocity ${a.toFixed(1)} dBFS`)
})
test('Register mixes 16, 8 and 4 foot saws with the partials of theory', () => {
  // A saw at n times f/2 has partials 2 / (pi m) at n m f/2.
  const f = hz(57) / 2, dry = swap('dark, b1, h1 = svf(x, smooth(tone, 20), 0.75);', 'dark = x + 0 * tone;'), dry2 = swap('lowpass(dark, 15000 - 10000 * worn)', 'dark', dry); let worst = 0
  for (const register of [0, 25, 50, 80, 100]) {
    const r = register / 50, g = [Math.min(1, Math.max(0, 1.5 - r)), 0.65 + 0.35 * (1 - Math.abs(r - 1)), Math.min(1, Math.max(0, r - 0.4))], y = voiceOf({ ...plain, stops: register }, 48000, dry2).on(57).run(1)[0]
    for (let n = 1; n * f < 8000; n++) { const want = g[0] * 2 / Math.PI / n + (n % 2 ? 0 : g[1] * 4 / Math.PI / n) + (n % 4 ? 0 : g[2] * 8 / Math.PI / n); if (want < 0.002) continue; const e = M.db(M.tone(y, n * f, { from: 24000 }).amp / (0.0936 * (1 + 0.25 * Math.abs(r - 1))) / want); worst = Math.max(worst, Math.abs(e)); near(e, 0, 0.7, `register ${register}, partial ${n}`) }
  }
  console.log(`# partials to 8 kHz within ${worst.toFixed(2)} dB of theory`)
})
test('aliasing stays below -80 dB over five octaves, with all registers open', () => {
  const at = (k, register) => alias(voiceOf({ ...plain, stops: register }).on(k).run(0.6)[0], hz(k) / 2, { from: 6000 }), got = [48, 60, 72, 84, 96, 108].flatMap(k => [50, 100].map(r => at(k, r)))
  got.forEach(v => assert.ok(v < -80, got.join())); const was = alias(voiceOf({ ...plain }, 48000, swap('- 2 * jump * residue((q - m) / d)', '')).on(96).run(0.6)[0], hz(96) / 2, { from: 6000 }); assert.ok(was > -45, `${was}`); console.log(`# loudest alias ${Math.max(...got).toFixed(0)} dB, C2 to C7; without the step correction ${was.toFixed(0)} dB at C6`)
})
test('the halfband that ends the oversampling: flat to 18 kHz, and tones above 28 kHz are gone by 75 dB', () => {
  const at = f => { const s = k => `sin(twopi * ${f} * (2 * elapsed + ${k}) / (2 * samplerate))`, y = voiceOf(plain, 48000, swap('out2 = nodc(sum - side) * gain;', `out2 = half(${s(0)}, ${s(1)});`)).run(0.3)[1]; return M.db(M.rms(y, 4800) * Math.SQRT2) }
  for (const f of [100, 5000, 12000, 18000]) near(at(f), 0, 0.02, `${f} Hz`); for (const f of [28500, 30000, 35000, 45000]) assert.ok(at(f) < -74, `${f} Hz: ${at(f)}`)
})
test('notes are in tune at every sample rate, and bend works', () => {
  let worst = 0; for (const sr of [44100, 48000, 96000]) for (const [k, bend] of [[36, 0], [69, 0], [60, -2]]) { const c = cents(pitch(voiceOf({ ...plain, bend }, sr).on(k).run(1)[0], hz(k + bend), 0.3, 0.9, sr), hz(k + bend)); worst = Math.max(worst, Math.abs(c)); near(c, 0, 0.5) } console.log(`# largest tuning error ${worst.toFixed(4)} cents`)
})
test('Age detunes each note of the octave its own way, but octaves stay locked to each other', () => {
  const at = (k, age) => cents(pitch(voiceOf({ ...plain, age }).on(k).run(1.2)[0], hz(k), 0.2, 1.2), hz(k)), off = Array.from({ length: 12 }, (_, i) => at(60 + i, 100))
  const spread = Math.max(...off) - Math.min(...off); assert.ok(spread > 12 && spread < 42, `${spread}`); assert.ok(new Set(off.map(v => v.toFixed(1))).size === 12)
  for (const i of [0, 4, 7]) for (const o of [-24, -12, 12]) near(at(60 + i + o, 100), off[i], 0.05, `octave ${o}`); near(at(64, 50), at(64, 100) / 2, 0.1); near(at(64, 0), 0, 0.01)
  // Struck five seconds apart, the drift of two octaves is still the same.
  const hear = (k, wait) => { const d = voiceOf({ ...plain, age: 100 }); if (wait) d.run(wait); d.on(k); if (!wait) d.run(3); return cents(pitch(d.run(1.2)[0], hz(k), 0.2, 1.2), hz(k)) }; near(hear(48, 3), hear(60, 0), 0.05)
  console.log(`# at Age 100 the twelve notes lie ${spread.toFixed(0)} cents apart, octaves within 0.05 cents`)
})
test('Attack and Release take the time they say', () => {
  const probe = swap('out2 = nodc(sum - side) * gain;', 'out2 = env;')
  for (const attack of [20, 400, 2000]) { const y = voiceOf({ ...plain, attack }, 48000, probe).on(60).run(attack / 1000)[1]; near(y.at(-1), 1 - Math.exp(-3), 0.002, `attack ${attack}`) }
  for (const fall of [50, 1000, 4000]) { const d = voiceOf({ ...plain, fall }, 48000, probe); d.on(60).run(0.1); const y = d.off().run(fall / 1000)[1]; near(M.db(y.at(-1)), -60, 0.1, `release ${fall}`) }
})
test('Ensemble: each line bends the pitch by the derivative of its swing, 120 degrees apart; at 0 it is a plain delay', () => {
  // Read the delay times themselves: they are the whole effect.
  const c = swap('out2 = nodc(sum - side) * gain;', 'out2 = 9 - swing * (quad + 0.5 * main);', swap('out1 = nodc(sum + side) * gain;', 'out1 = 9 + swing * main;')), n = 480000, [a, b] = voiceOf({ depth: 100, speed: 0.5 }, 48000, c).on(60).process([], n)
  near(M.tone(a, 0.5, { from: 96000 }).amp, 2.6, 0.02); near(M.tone(b, 0.5, { from: 96000 }).amp, 2.6, 0.02); const f = 7.7 * Math.sqrt(0.5); near(M.tone(a, f, { from: 96000 }).amp, 0.2, 0.01)
  let turn = (M.tone(b, 0.5, { from: 96000 }).phase - M.tone(a, 0.5, { from: 96000 }).phase) * 180 / Math.PI; turn = ((turn % 360) + 360) % 360; near(turn, 240, 0.5)
  const [l, r] = voiceOf({ ...plain, spread: 100 }).on(60).run(0.5); let e = 0; l.forEach((v, i) => { e = Math.max(e, Math.abs(v - r[i])) }); assert.equal(e, 0, 'no movement, no width')
  const wide = voiceOf({ ...plain, depth: 60, spread: 100 }).on(60).run(2), mono = voiceOf({ ...plain, depth: 60, spread: 0 }).on(60).run(2); assert.ok(M.rms(wide[0].map((v, i) => v - wide[1][i])) > 0.3 * M.rms(wide[0])); assert.equal(M.rms(mono[0].map((v, i) => v - mono[1][i])), 0)
  near(M.db(M.rms(wide[0].map((v, i) => (v + wide[1][i]) / 2)) / M.rms(mono[0])), 0, 0.01, 'the mono sum does not depend on Width')
})
test('one ensemble per voice sounds the same as one ensemble for all: two keys together are the sum of each alone', () => {
  const play = keys => { const p = new Patch('hearth_m'); p.process([], 7000); for (const k of keys) { p.note(k, 100); p.process([], 3000) } return p.process([], 48000)[0] }, both = play([48, 55]), p = new Patch('hearth_m')
  const a = (() => { const q = new Patch('hearth_m'); q.process([], 7000); q.note(48, 100); q.process([], 6000); return q.process([], 48000)[0] })(), b = (() => { q2: { const q = p; q.process([], 10000); q.note(55, 100); q.process([], 3000); return q.process([], 48000)[0] } })()
  near(M.db(M.rms(both.map((v, i) => v - a[i] - b[i])) / M.rms(both)), -300, 200)
})
test('the ensemble and the drift go on while no key is down, although silent voices stand still', () => {
  // Heard are the swing, the phaser and the pitch themselves: the phase of the saws is free, and a voice that rests takes it up where it left it.
  const probe = () => { const d = open('hearth_m'), files = Object.fromEntries(Object.entries(d.files).map(([n, f]) => [n, n.endsWith('.maxpat') ? f.replace('out1 = nodc(sum + side) * gain;', 'out1 = (main + in1) * (env > 0.01);').replace('out2 = nodc(sum - side) * gain;', 'out2 = hz * (env > 0.01);') : f])); return new Patch({ ...d, files }) }
  const p = probe(), q = probe(), rest = v => v.poly.voices.filter(x => x.muted).length
  for (const x of [p, q]) { x.set('fall', 50); x.set('age', 100); x.process([], 48000) }
  assert.equal(rest(p), 8); for (const v of q.poly.voices) Object.defineProperty(v, 'muted', { get: () => false, set() {} })     // q never lets a voice rest
  const play = x => { x.note(60, 100); x.process([], 9600); x.note(60, 0); x.process([], 240000); x.note(63, 100); return x.process([], 48000).map(y => y.subarray(9600)) }, a = play(p), b = play(q)
  assert.equal(rest(p), 7); assert.ok(M.peak(a[0]) > 0.5 && M.peak(a[1]) > 300); for (const c of [0, 1]) a[c].forEach((v, i) => near(v, b[c][i], 1e-6 * (c ? 300 : 1)))
})
test('Phaser carves notches of a four-stage allpass, and 0 is off', () => {
  // Without its feedback, x + H^4 x is silent where one stage turns by 45 or 135 degrees: at tan(22.5) and tan(67.5) times the centre.
  const c = swap('750 * exp2(1.5 * in1)', '1000', swap('0.45 * amount * back', '0 * back')), y = q => voiceOf({ ...plain, stops: 100, phaser: q }, 48000, c).on(24 + 3).run(3)[0], f0 = hz(27), z = y(100), o = y(0)
  const g = f => { const n = Math.round(f / f0); return M.db(M.tone(z, n * f0, { from: 48000 }).amp / M.tone(o, n * f0, { from: 48000 }).amp) }; const theory = f => { const n = Math.round(f / f0) * f0; return M.db(2 / 1.4 * Math.abs(Math.cos(4 * Math.atan(Math.tan(Math.PI * n / 48000) / Math.tan(Math.PI * 1000 / 48000))))) }
  for (const f of [120, 300, 414, 700, 1000, 1600, 2414, 5000]) if (theory(f) > -30) near(g(f), theory(f), 0.3, `${f} Hz`); assert.ok(g(414) < -12)
})
test('Tone is a low-pass of the second order, Velocity scales the level', () => {
  const y = tone => voiceOf({ ...plain, tone }).on(45).run(1)[0], a = y(500), b = y(14000), f = 110, g = n => M.db(M.tone(a, n * f, { from: 24000 }).amp / M.tone(b, n * f, { from: 24000 }).amp), want = n => { const t = Math.tan(Math.PI * n * f / 48000) / Math.tan(Math.PI * 500 / 48000), u = Math.tan(Math.PI * n * f / 48000) / Math.tan(Math.PI * 14000 / 48000), h = w => -10 * Math.log10((1 - w * w) ** 2 + (w / 0.75) ** 2); return h(t) - h(u) }
  for (const n of [1, 2, 4, 10, 20]) near(g(n), want(n), 0.1, `${n * f} Hz`)
  const v = (touch, vel) => M.rms(voiceOf({ ...plain, touch }).on(60, vel).run(0.4)[0]); near(M.db(v(100, 64) / v(100, 127)), M.db(64 / 127), 0.05); near(v(0, 1), v(0, 127), 1e-12)
})
test('in the patch: eight voices, release frees them, a ninth note steals without a crash, silence before the first note', () => {
  const p = new Patch('hearth_m'); assert.equal(p.poly.voices.length, 8); assert.equal(M.peak(p.process([], 4800)[0]), 0); p.set('fall', 100); for (let k = 0; k < 9; k++) p.note(48 + k, 100); p.process([], 9600); assert.equal(p.poly.voices.filter(v => v.active).length, 8)
  for (let k = 0; k < 9; k++) p.note(48 + k, 0); p.process([], 48000); assert.equal(p.poly.voices.filter(v => v.active).length, 0); assert.ok(M.peak(p.process([], 4800)[0]) < 1e-5)
})
test('no DC, sample rates agree, nothing clicks: not a stolen voice, not a control', () => {
  near(M.mean(voiceOf({}).on(45).run(2.1)[0], 4800, 4800 + 96000), 0, 0.0005); const r = [44100, 48000, 96000].map(sr => M.db(M.rms(voiceOf({ depth: 0 }, sr).on(48).run(1)[0]))); near(r[0], r[1], 0.15); near(r[2], r[1], 0.15)
  const base = { tone: 900, attack: 50 }; for (const [k, v] of [['level', -24], ['stops', 100], ['tone', 5000], ['depth', 0], ['phaser', 100], ['spread', 0], ['age', 100]]) { let worst = 0; for (const at of [0.503, 0.5047, 0.5063, 0.5079]) { const d = voiceOf(base).on(48); d.run(at); const y = d.run(0.2)[0], a = M.maxStep(y); d.set(k, v); const b = M.maxStep(M.concat(y.subarray(-1), d.run(0.05)[0])); d.run(0.1); const c = M.maxStep(d.run(0.2)[0]); worst = Math.max(worst, b / Math.max(a, c)) } assert.ok(worst < 1.5, `${k}: ${worst}`) }
  // The saws' own edges hide a jump of the registers, so their gain is looked at by itself.
  const g = voiceOf({ stops: 0 }, 48000, swap('out2 = nodc(sum - side) * gain;', 'out2 = high;')).on(48); g.run(0.3); const from = g.run(0.01)[1].at(-1); g.set('stops', 100); const move = g.run(0.5)[1]; near(from, 0, 1e-6); near(move.at(-1), 1, 1e-3); assert.ok(M.maxStep(move) < 0.01 && move[0] < 0.01, `register jump ${move[0]}`)
  const d = voiceOf(base).on(48); d.run(0.503); const was = d.run(0.2)[0], a = M.maxStep(was), b = M.seam(was, d.on(55).run(0.2)[0]); assert.ok(b < 2 * a, `steal ${b / a}`)
})
test('every extreme stays finite and bounded', () => {
  const r = M.extremes(p => { const d = compiled(code, { params: p }), go = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) d.set('strike', n + 1); return go(x, m) }; return d }, { limit: 2.5, seconds: 0.2 }); assert.deepEqual(r.fail, []); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)}`)
})
test('the display follows the controls and draws at every extreme', () => {
  const p = new Patch('hearth_m'); assert.match(p.hero.paint(), /Hearth M/); for (const [k, v] of [['stops', 100], ['depth', 10], ['speed', 2]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  // The bold line swings as often in its four seconds as Rate says.
  const swings = speed => { const q = new Patch('hearth_m'); q.set('speed', speed); q.set('depth', 100); const line = [...q.hero.paint().matchAll(/<path[^>]*>/g)].map(m => m[0]).find(s => s.includes('stroke-width="2.6"')), y = [...line.matchAll(/[ML ]\s*-?[\d.]+[ ,](-?[\d.]+)/g)].map(m => +m[1]), mid = (Math.max(...y) + Math.min(...y)) / 2; let n = 0; for (let i = 1; i < y.length; i++) if (y[i - 1] < mid !== y[i] < mid) n++; return n / 2 }
  for (const speed of [0.5, 1, 2]) near(swings(speed), 4 * speed, 0.6, `Rate ${speed}`)
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})
