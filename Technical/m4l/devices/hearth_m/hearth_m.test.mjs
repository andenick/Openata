import { test } from 'node:test'
import assert from 'node:assert/strict'
import { compile } from '../../genexpr/genexpr.mjs'
import { open } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

import { operations } from '../tine_m/rig.mjs'
import { bank, dull, gestures, loud, say } from '../synth_lite/ear.mjs'
import { MENUS, Rig, SR, TEN, alone, before, below, cents, everySample, gen, hz, loudness, near, presetsOf, pressed, reach, ready, same, top, voiceCode } from '../bend_m/rig.mjs'

const code = voiceCode('hearth_m'), bus = gen('hearth_m', 'bus'), common = gen('hearth_m', 'shared'), rig = (p, o) => ready('hearth_m', p, o)
/** Swap one piece of the code, and insist that it was there. */
const swap = (a, b, c = code) => { assert.ok(c.includes(a), a); return c.replace(a, b) }
let count = 0
/** One voice with the clock before it and the ensemble behind it. voice and bus may be changed code; dry gives the voice itself. */
const chain = (p = {}, sr = 48000, { voice = code, behind = bus, dry = false } = {}) => {
  const all = [compile(voice, { sr }), compile(behind, { sr }), compile(common, { sr })], [v, b, s] = all
  const d = { params: { ...v.params, ...b.params }, set(k, x) { let n = 0; for (const g of all) if (k in g.params) { g.set(k, x); n++ } assert.ok(n, k) }, process(_, n) { const y = v.process(s.process([], n), n); return dry ? y : b.process(y.slice(0, 2), n) } }
  for (const [k, x] of Object.entries(p)) d.set(k, x)
  return Object.assign(d, { on(k, x = 100) { d.set('pitch', k); d.set('velocity', x); d.set('strike', ++count); return d }, off() { d.set('velocity', 0); return d }, run: t => d.process([], Math.round(t * sr)) })
}
const voiceOf = (p, sr, o) => chain(p, sr, o)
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
// Three lines that stand still would add up to more than three that wander. So each gives this much of the sound at Ensemble 0, and 0.6 from 30 on.
const STILL = 0.432
const plain = { stops: 50, tone: 14000, attack: 2, depth: 0, phaser: 0, age: 0, width: 0, touch: 0 }

test('a key without a gesture sounds as it did before every finger had a voice of its own', () => {
  const e = before('hearth_m'); console.log(`# largest difference to the old device in ${e.length} phrases, 20 samples each: ${Math.max(...e).toExponential(1)}`)
})
test('one note at velocity 100 peaks between -18 and -9 dBFS on every register, and an eight-note chord stays below full scale', () => {
  const got = []; for (const k of [36, 60, 84]) for (const stops of [0, 45, 100]) { const a = M.db(top(new Rig('hearth_m', { stops }).down(k).run(1))); got.push(a.toFixed(1)); assert.ok(a > -18 && a < -9, `key ${k}, register ${stops}: ${a}`) }
  const p = new Rig('hearth_m'); for (const k of [36, 48, 55, 60, 64, 67, 72, 76]) p.down(k, 127); const a = M.db(top(p.run(2))); below(a, -0.17); console.log(`# single notes ${got.join(', ')} dBFS, eight keys at full velocity ${a.toFixed(1)} dBFS`)
})
test('Register mixes 16, 8 and 4 foot saws with the partials of theory', () => {
  // A saw at n times f/2 has partials 2 / (pi m) at n m f/2.
  const f = hz(57) / 2, voice = swap('dull = dull + loss * (lp - dull);', 'dull = x + 0 * loss * lp;'); let worst = 0
  for (const register of [0, 10, 25, 50, 80, 100]) {
    const r = register / 50, near8 = Math.min(1, 2.5 * r, (2 - r) / 0.6), g = [Math.min(1, Math.max(0, 1.5 - r)), (0.65 + 0.35 * (1 - Math.abs(r - 1))) * near8, Math.min(1, Math.max(0, r - 0.4))], y = voiceOf({ ...plain, stops: register }, 48000, { voice }).on(57).run(1)[0]
    for (let n = 1; n * f < 8000; n++) { const want = g[0] * 2 / Math.PI / n + (n % 2 ? 0 : g[1] * 4 / Math.PI / n) + (n % 4 ? 0 : g[2] * 8 / Math.PI / n); if (want < 0.002) continue; const e = M.db(M.tone(y, n * f, { from: 24000 }).amp / (3 * 0.052 * STILL * (1.5 - 0.5 * near8 + 0.25 * Math.abs(r - 1))) / want); worst = Math.max(worst, Math.abs(e)); near(e, 0, 0.7, `register ${register}, partial ${n}`) }
  }
  console.log(`# partials to 8 kHz within ${worst.toFixed(2)} dB of theory`)
})
test('aliasing stays below -80 dB over five octaves, with all registers open', () => {
  const at = (k, register) => alias(voiceOf({ ...plain, stops: register }).on(k).run(0.6)[0], hz(k) / 2, { from: 6000 }), got = [48, 60, 72, 84, 96, 108].flatMap(k => [50, 100].map(r => at(k, r)))
  got.forEach(v => assert.ok(v < -80, got.join())); const was = alias(voiceOf({ ...plain }, 48000, { voice: swap('- 2 * jump * residue((q - m) / d)', '') }).on(96).run(0.6)[0], hz(96) / 2, { from: 6000 }); assert.ok(was > -45, `${was}`); console.log(`# loudest alias ${Math.max(...got).toFixed(0)} dB, C2 to C7; without the step correction ${was.toFixed(0)} dB at C6`)
})
test('the halfband that ends the oversampling: flat to 18 kHz, and tones above 28 kHz are gone by 75 dB', () => {
  const at = f => { const s = k => `sin(twopi * ${f} * (2 * elapsed + ${k}) / (2 * samplerate))`, y = voiceOf(plain, 48000, { dry: true, voice: swap('out2 = 0;', `out2 = half(${s(0)}, ${s(1)});`) }).run(0.3)[1]; return M.db(M.rms(y, 4800) * Math.SQRT2) }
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
  for (const attack of [20, 400, 2000]) near(voiceOf({ ...plain, attack }, 48000, { dry: true }).on(60).run(attack / 1000)[2].at(-1), 1 - Math.exp(-3), 0.002, `attack ${attack}`)
  for (const fall of [50, 1000, 4000]) { const d = voiceOf({ ...plain, fall }, 48000, { dry: true }); d.on(60).run(0.1); near(M.db(d.off().run(fall / 1000)[2].at(-1)), -60, 0.1, `release ${fall}`) }
})
test('Ensemble: each line bends the pitch by the derivative of its swing, 120 degrees apart; at 0 it is a plain delay', () => {
  // Read the delay times themselves: they are the whole effect.
  const behind = swap('out2 = r;', 'out2 = far3;', swap('out1 = l;', 'out1 = far1;', swap('line.write(wet);', 'line.write(wet);\nfar1 = t1;\nfar3 = t3;', bus))), n = 480000, [a, b] = voiceOf({ depth: 100, speed: 0.5 }, 48000, { behind }).on(60).process([], n)
  near(M.tone(a, 0.5, { from: 96000 }).amp, 2.6, 0.02); near(M.tone(b, 0.5, { from: 96000 }).amp, 2.6, 0.02); const f = 7.7 * Math.sqrt(0.5); near(M.tone(a, f, { from: 96000 }).amp, 0.2, 0.01)
  let turn = (M.tone(b, 0.5, { from: 96000 }).phase - M.tone(a, 0.5, { from: 96000 }).phase) * 180 / Math.PI; turn = ((turn % 360) + 360) % 360; near(turn, 240, 0.5)
  const [l, r] = voiceOf({ ...plain, width: 100 }).on(60).run(0.5); let e = 0; l.forEach((v, i) => { e = Math.max(e, Math.abs(v - r[i])) }); assert.equal(e, 0, 'no movement, no width')
  const wide = voiceOf({ ...plain, depth: 60, width: 100 }).on(60).run(2), mono = voiceOf({ ...plain, depth: 60, width: 0 }).on(60).run(2); assert.ok(M.rms(wide[0].map((v, i) => v - wide[1][i])) > 0.3 * M.rms(wide[0])); assert.equal(M.rms(mono[0].map((v, i) => v - mono[1][i])), 0)
  near(M.db(M.rms(wide[0].map((v, i) => (v + wide[1][i]) / 2)) / M.rms(mono[0])), 0, 0.01, 'the mono sum does not depend on Width')
})
test('one ensemble for all keys: two keys together are the sum of each alone', () => {
  const play = (keys, skip = []) => { const d = new Rig('hearth_m'); d.run(0.15); for (const k of keys) { if (!skip.includes(k)) d.down(k); d.run(0.0625) } return d.run(1)[0] }, both = play([48, 55]), a = play([48, 55], [55]), b = play([48, 55], [48]); below(M.db(M.rms(both.map((v, i) => v - a[i] - b[i])) / M.rms(both)), -200)
})
test('the ensemble and the drift go on while no key is down, although silent voices stand still and the bus sleeps', () => {
  // out2 of a voice tells its pitch. The swing of the ensemble is on the third outlet of the bus.
  const probe = () => { const d = open('hearth_m'), files = Object.fromEntries(Object.entries(d.files).map(([n, f]) => [n, n.endsWith('.maxpat') ? f.replace('out2 = 0;', 'out2 = hz;') : f])); return new Rig({ ...d, files }, { fall: 50, age: 100 }) }
  const p = probe(), q = probe(); for (const x of [p, q]) x.run(1); assert.equal(p.playing, 0); for (const v of q.poly.voices) Object.defineProperty(v, 'muted', { get: () => false, set() {} })     // q never lets a voice rest
  const play = x => { x.down(60); x.run(0.2); x.up(60); x.run(4.7); x.down(63); x.run(0.2); x.run(0.5, true); const k = x.keys[0].i; return x.each[k][1] }, a = play(p), b = play(q)
  assert.equal(p.playing, 1); assert.ok(M.peak(a) > 300); a.forEach((v, i) => near(v, b[i], 1e-4)); const t = p.clock.now / 1000 - 0.1, turn = ((0.6 * t - p.hero.g.M.slow) % 1 + 1) % 1; assert.ok(turn < 0.03 || turn > 0.97, `the swing is ${turn} turns off`)
})
test('Phaser carves notches of a four-stage allpass, and 0 is off', () => {
  // Without its feedback, x + H^4 x is silent where one stage turns by 45 or 135 degrees: at tan(22.5) and tan(67.5) times the centre.
  // Register 0 plays only the 16-foot saw, one octave below the key. Check for a real dry partial before dividing.
  const behind = swap('750 * exp2(1.5 * turned(sweeping - 0.25))', '1000 * (1 + 0 * sweeping)', swap('0.45 * amount * back', '0 * back', bus))
  const key = 39, f0 = hz(key) / 2, y = q => voiceOf({ ...plain, stops: 0, phaser: q }, 48000, { behind }).on(key).run(3)[0], z = y(100), o = y(0)
  const harmonic = f => Math.round(f / f0) * f0
  const g = f => {
    const amp = wave => M.tone(wave, harmonic(f), { from: 48000 }).amp, dry = amp(o)
    assert.ok(dry > 1e-4, `no reference partial at ${harmonic(f)} Hz`)
    return M.db(amp(z) / dry)
  }
  const theory = f => M.db(2 / 1.4 * Math.abs(Math.cos(4 * Math.atan(Math.tan(Math.PI * harmonic(f) / 48000) / Math.tan(Math.PI * 1000 / 48000)))))
  for (const f of [120, 300, 414, 700, 1000, 1600, 2414, 5000]) if (theory(f) > -30) near(g(f), theory(f), 0.3, `${f} Hz`); assert.ok(g(414) < -12)
})
test('Tone is a low-pass of the second order, Velocity scales the level', () => {
  const y = tone => voiceOf({ ...plain, tone }).on(45).run(1)[0], a = y(500), b = y(14000), f = 110, g = n => M.db(M.tone(a, n * f, { from: 24000 }).amp / M.tone(b, n * f, { from: 24000 }).amp), want = n => { const t = Math.tan(Math.PI * n * f / 48000) / Math.tan(Math.PI * 500 / 48000), u = Math.tan(Math.PI * n * f / 48000) / Math.tan(Math.PI * 14000 / 48000), h = w => -10 * Math.log10((1 - w * w) ** 2 + (w / 0.75) ** 2); return h(t) - h(u) }
  for (const n of [1, 2, 4, 10, 20]) near(g(n), want(n), 0.1, `${n * f} Hz`)
  const v = (touch, vel) => M.rms(voiceOf({ ...plain, touch }).on(60, vel).run(0.4)[0]); near(M.db(v(100, 64) / v(100, 127)), M.db(64 / 127), 0.05); near(v(0, 1), v(0, 127), 1e-12)
})
test('in the patch: twenty-four voices, release frees them, the twenty-fifth note takes one, but never the lowest', () => {
  const d = rig({ fall: 100 }); assert.equal(d.poly.voices.length, 24); assert.equal(top(d.run(0.1)), 0); for (let k = 0; k < 25; k++) { d.down(48 + k); d.run(0.002) } d.run(0.2); assert.equal(d.playing, 24); assert.ok(d.keys.some(v => v.pitch === 48) && d.keys.some(v => v.pitch === 72))
  for (let k = 0; k < 25; k++) d.up(48 + k); d.run(1); assert.equal(d.playing, 0); d.run(1.2); assert.equal(top(d.run(0.1)), 0)
})
test('no DC, sample rates agree, nothing clicks: not a stolen voice, not a control', () => {
  near(M.mean(voiceOf({}).on(45).run(2.1)[0], 4800, 4800 + 96000), 0, 0.0005); const r = [44100, 48000, 96000].map(sr => M.db(M.rms(voiceOf({ depth: 0 }, sr).on(48).run(1)[0]))); near(r[0], r[1], 0.15); near(r[2], r[1], 0.15)
  const base = { tone: 900, attack: 50 }; for (const [k, v] of [['level', -24], ['stops', 100], ['tone', 5000], ['depth', 0], ['phaser', 100], ['width', 0], ['age', 100]]) { let worst = 0; for (const at of [0.503, 0.5047, 0.5063, 0.5079]) { const d = voiceOf(base).on(48); d.run(at); const y = d.run(0.2)[0], a = M.maxStep(y); d.set(k, v); const b = M.maxStep(M.concat(y.subarray(-1), d.run(0.05)[0])); d.run(0.1); const c = M.maxStep(d.run(0.2)[0]); worst = Math.max(worst, b / Math.max(a, c)) } assert.ok(worst < 1.5, `${k}: ${worst}`) }
  // The saws' own edges hide a jump of the registers, so their gain is looked at by itself.
  const g = voiceOf({ stops: 0 }, 48000, { dry: true, voice: swap('out2 = 0;', 'out2 = high;') }).on(48); g.run(0.3); const from = g.run(0.01)[1].at(-1); g.set('stops', 100); const move = g.run(0.5)[1]; near(from, 0, 1e-6); near(move.at(-1), 1, 1e-3); assert.ok(M.maxStep(move) < 0.01 && move[0] < 0.01, `register jump ${move[0]}`)
  const d = voiceOf(base).on(48); d.run(0.503); const was = d.run(0.2)[0], a = M.maxStep(was), b = M.seam(was, d.on(55).run(0.2)[0]); assert.ok(b < 2 * a, `steal ${b / a}`)
})
test('every extreme stays finite and bounded', () => {
  const r = M.extremes(p => { const d = chain(p), go = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) d.set('strike', n + 1); return go(x, m) }; return d }, { limit: 0.98, seconds: 0.2 }); assert.deepEqual(r.fail, []); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)}`)
})
test('the display follows the controls and draws at every extreme', () => {
  const p = new Rig('hearth_m'); assert.match(p.hero.paint(), /Strings/); assert.match(p.hero.paint(), /three delay lines/); for (const [k, v] of [['stops', 100], ['depth', 10], ['speed', 2]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  // The bold line swings as often in its four seconds as Rate says.
  const swings = speed => { const q = new Rig('hearth_m'); q.set('speed', speed); q.set('depth', 100); const line = [...q.hero.paint().matchAll(/<path[^>]*>/g)].map(m => m[0]).find(s => s.includes('stroke-width="2.6"')), y = [...line.matchAll(/[ML ]\s*-?[\d.]+[ ,](-?[\d.]+)/g)].map(m => +m[1]), mid = (Math.max(...y) + Math.min(...y)) / 2; let n = 0; for (let i = 1; i < y.length; i++) if (y[i - 1] < mid !== y[i] < mid) n++; return n / 2 }
  for (const speed of [0.5, 1, 2]) near(swings(speed), 4 * speed, 0.6, `Rate ${speed}`)
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})

const FINGER = k => ({ bright: 0.75 * k.press / 127, upper: 0.6 * (k.slide - 40) / 127, bend: k.bend, swell: 0, beat: 0, shake: 0 })
test('1, 4, 8, 16 and 24 notes, each with its own pressure, slide and bend: every finger changes its own note and not one sample of another', () => {
  const rows = []; for (const n of [1, 4, 8, 16, 24]) { const r = alone('hearth_m', n, { attack: 5 }, FINGER); below(r.peak, 0.98); assert.equal(r.sounding, n); assert.ok(r.least > 0.01, `${n}: a finger did nothing`); rows.push(`${n}: peak ${M.db(r.peak).toFixed(1)} dBFS`) }
  console.log('#', rows.join('; '))
})
const settled = (act, p = {}, s = 0.6) => { const d = rig({ ...plain, age: 0, attack: 5, stops: 50, ...p }); d.cc(74, 64, 1).cc(74, 64, 2); d.down(45, 100, 1).down(64, 100, 2); act(d); d.run(0.3); const out = d.run(s, true); return Object.assign(d.keys.map(k => d.each[k.i][0]), { out }) }, line = (y, f) => M.db(M.tone(y, f).amp)
test('pressure opens the filter of its note, slide brings in its violins or its cellos, side bends, the strip bends all', () => {
  const none = settled(() => {}, { tone: 800 }), hard = settled(d => d.press(127, 1), { tone: 800 }), half = settled(d => d.press(64, 1), { tone: 800 }), rich = y => line(y, 12 * hz(45)) - line(y, hz(45))
  // Bright at 75 % opens the filter by three octaves. What that does to the first and the twelfth partial follows from the filter.
  const lets = (f, tone) => -10 * Math.log10((1 - (f / tone) ** 2) ** 2 + (f / tone / 0.75) ** 2), tilt = tone => lets(12 * hz(45), tone) - lets(hz(45), tone)
  for (const [y, x] of [[hard, 1], [half, 64 / 127]]) near(rich(y[0]) - rich(none[0]), tilt(800 * 2 ** (3 * x)) - tilt(800), 0.1, `pressure ${x}`)
  same(hard[1], none[1], 'the other note')
  const f = hz(45) / 2, open_ = { stops: 20, slide_amt: 100, tone: 9000 }, foot = y => [1, 2, 4].map(n => line(y, n * f)), at = act => foot(settled(act, open_)[0]), rest = at(() => {}), up = at(d => d.cc(74, 127, 1)), low = foot(settled(d => d.cc(74, 0, 1), { ...open_, stops: 80 })[0]), was = foot(settled(() => {}, { ...open_, stops: 80 })[0])
  assert.ok(up[2] > rest[2] + 3, `violins ${rest} to ${up}`); assert.ok(low[0] > was[0] + 6, `cellos ${was} to ${low}`)
  // CC 74 starts at 64 in settled(). Slide amount applies to the full 127 steps of travel from the landing point.
  const dial = (stops, act, amt) => foot(settled(act, { ...open_, stops, slide_amt: amt })[0])
  for (const [stops, cc] of [[20, 127], [80, 0]]) {
    const expected = dial(stops + 60 * (cc - 64) / 127, () => {}, 60)
    dial(stops, d => d.cc(74, cc, 1), 60).forEach((x, i) => near(x, expected[i], 0.05, `CC 74 at ${cc}, ${[16, 8, 4][i]} foot`))
  }
  near(dial(20, d => d.cc(74, 0, 1), 100)[0], dial(0, () => {}, 100)[0], 0.05, 'slide down')
  for (const [act, goal] of [[d => d.bend(7, 1), [7, 0]], [d => d.bend(-2), [-2, -2]]]) settled(act).forEach((y, i) => { const g = hz([45, 64][i] + goal[i]); near(cents(pitch(y, g, 0, 0.6), g), 0, 0.5) })
})
test('Level, Beat, Shake and Swirl do what they say, and Off does nothing', () => {
  const go = (goal, amt, p = {}, x = 127) => settled(d => d.press(x, 1), { press_to: goal, press_amt: amt, ...p }, 1), env = y => Array.from({ length: 100 }, (_, i) => M.rms(y, i * 480, i * 480 + 480)), rest = go(0, 100); same(rest[0], go(0, 0)[0], 'Off')
  near(M.db(M.rms(go(4, 100)[0]) / M.rms(rest[0])), 6.02, 0.05, 'Level doubles'); below(M.peak(go(4, 100, { rest: 0 }, 0)[0]), 1e-9, 'Rest Level 0 is silent'); near(M.db(M.rms(go(4, 100, { rest: 0 })[0]) / M.rms(rest[0])), 0, 0.05)
  const b = env(go(5, 100)[0]), deep = M.db(Math.max(...b) / Math.min(...b)); assert.ok(deep > 12, `Beat ${deep} dB`); same(go(5, 100)[1], rest[1], 'the other note'); let turns = 0; const mid = M.mean(b); for (let i = 1; i < b.length; i++) if (b[i - 1] < mid && b[i] >= mid) turns++; near(turns, 5.8, 1)
  const a = hz(45), sway = (y, n = 1920) => { const f = []; for (let i = 0; i + n + 480 <= y.length; i += 480) { const p = M.tone(y, a, { from: i, to: i + n }).phase, q = M.tone(y, a, { from: i + 480, to: i + n + 480 }).phase; let d = (q - p) / 2 / Math.PI - a * 0.01; d -= Math.round(d); f.push(cents(a + d * 100, a)) } return (Math.max(...f) - Math.min(...f)) / 2 }
  const swing = sway(go(6, 100, { stops: 20 })[0]); assert.ok(swing > 38 && swing < 55, `Shake ${swing} cents`)
  // Swirl is one for all notes: the strongest finger or the wheel decides. It goes to the bus and not to the voices.
  const d = rig(), told = () => d.behind.dsp.told.swirl ?? 0; d.cc(1, 127); near(told(), 1, 1e-9, 'the wheel, without a note'); d.cc(1, 0); near(told(), 0, 1e-9); d.set('press_to', 7); d.set('press_amt', 80); d.down(50, 100, 1).down(57, 100, 2).press(127, 1).press(30, 2); near(told(), 0.8, 1e-9); d.up(50, 1); near(told(), 0.8 * 30 / 127, 1e-9); assert.ok(d.poly.voices.every(v => !('swirl' in v.dsp.told)))
  // Stirred, the delay lines swing further and faster. Below 0 they come to rest.
  const lines = x => { const e = rig({ ...plain, stops: 20, depth: 40, attack: 5, wheel_amt: x }); e.cc(1, 127); e.down(45); e.run(0.6); return sway(e.run(2)[0], 9600) }, still = lines(0), stirred = lines(100), calm = lines(-100); assert.ok(stirred > 1.8 * still, `${still} to ${stirred}`); below(calm, 0.3)
  console.log(`# Beat ${deep.toFixed(0)} dB deep, Shake ${swing.toFixed(0)} cents to each side; the ensemble moves the pitch by ${still.toFixed(1)} cents, stirred ${stirred.toFixed(1)}, calmed ${calm.toFixed(1)}`)
})
test('the vibrato of every note begins at rest and rises first, whenever it is struck', () => {
  for (const wait of [0, 0.03, 0.07, 0.11]) { const d = voiceOf({ ...plain, age: 0, shake: 1 }, 48000, { dry: true, voice: swap('out2 = 0;', 'out2 = hz;') }); d.run(wait); const y = d.on(57).run(0.05)[1]; near(cents(y[32], hz(57)), 0, 2, `at once, after ${wait} s`); near(cents(y[2069], hz(57)), 50, 1, 'a quarter of a swing later') }
})
test('one key plays a chord, a strum follows, and the finger on the key moves every note of it and no other', () => {
  const d = rig({ chord: 5 }), told = () => d.keys.map(v => [v.pitch, +(v.told.bright ?? 0).toFixed(3)])
  d.down(48, 90, 1).down(60, 90, 2).press(127, 2); assert.deepEqual(told(), [[48, 0], [51, 0], [55, 0], [60, 0.75], [63, 0.75], [67, 0.75]]); d.up(60, 2).up(48, 1); assert.deepEqual(told(), [])
  d.set('strum', 100); d.down(48); d.run(0.05); assert.equal(told().length, 1); d.run(0.2); assert.equal(told().length, 3); d.up(48); d.set('songs', 2); assert.equal(d.params.chord.value, 5, 'a preset leaves the chord to the player')
})
test('every preset is reached from its menu, sounds, stays within 3 dB of the others and below full scale with ten hard notes and all fingers down', () => {
  const all = presetsOf('hearth_m'), rows = [], tops = []; assert.ok(all.length >= 25); assert.equal(new Set(all.map(p => p.name)).size, all.length); for (const g of MENUS) assert.ok(all.filter(p => p.group === g).length >= 5, g)
  for (const p of [null, ...all]) {
    const d = rig(); if (p) d.set(p.group, p.place); d.run(0.2)
    if (p) for (const [k, v] of Object.entries(p.values)) { const c = d.params[k]; assert.equal(c.value, c.spec.parameter_enum ? c.spec.parameter_enum.indexOf(v) : v, `${p.name}: ${k}`) }
    if (p?.values.rest !== undefined) d.press(90); for (const k of [60, 64, 67, 71]) d.down(k, 92); const y = d.run(3); let l = -99; for (let i = 0; i + 19200 <= y[0].length; i += 9600) l = Math.max(l, loudness(y.map(c => c.subarray(i, i + 19200)))); rows.push([p?.name ?? 'as it opens', l])
    d.press(127).cc(74, 127).cc(1, 127); for (const k of TEN) d.down(k, 127); const z = d.run(0.5); assert.ok(M.finite(...z)); tops.push(M.db(top(z))); below(tops.at(-1), -0.17, rows.at(-1)[0]); assert.deepEqual(d.errors(), [])
  }
  const l = rows.map(r => r[1]); below(Math.max(...l) - Math.min(...l), 3); console.log(`# ${all.length} presets, loudest 0.4 s at ${Math.min(...l).toFixed(1)} to ${Math.max(...l).toFixed(1)} LUFS; ten notes at 127 with all fingers down peak at up to ${Math.max(...tops).toFixed(2)} dBFS`)
})
test('a full press never makes a chord quieter, as it opens and in every preset', () => {
  const all = pressed('hearth_m', 0.6); for (const [name, x] of all) assert.ok(x > -1, `${name}: ${x} LU`); console.log(`# a full press adds ${all[0][1].toFixed(1)} LU as it opens, ${Math.min(...all.map(x => x[1])).toFixed(1)} at least, ${Math.max(...all.map(x => x[1]).filter(isFinite)).toFixed(1)} at most`)
})
test('no knob position passes full scale or gets stuck: 20 random settings, mostly at their ends, 24 notes at 127, all fingers down', () => {
  let s = 7; const rnd = () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296, spec = new Rig('hearth_m').params; let most = 0
  for (let i = 0; i < 20; i++) {
    const set = {}; for (const [id, c] of Object.entries(spec)) if (!MENUS.includes(id)) { const lo = c.spec.parameter_mmin ?? 0, hi = c.spec.parameter_enum ? c.spec.parameter_enum.length - 1 : c.spec.parameter_mmax; set[id] = rnd() < 0.4 ? lo : rnd() < 0.7 ? hi : lo + (hi - lo) * rnd(); if (c.spec.parameter_enum) set[id] = Math.round(set[id]) }
    const d = rig({ ...set, fall: 60, attack: 5 }); d.press(127).cc(74, rnd() < 0.5 ? 127 : 0).cc(1, 127).bend(rnd() < 0.5 ? 2 : -2); for (let k = 0; k < 24; k++) d.down(24 + 4 * k, 127); const y = d.run(0.4); assert.ok(M.finite(...y)); most = Math.max(most, top(y)); d.cc(120, 0); d.run(2.6); assert.equal(d.playing, 0, `setting ${i}`); assert.equal(top(d.run(0.05)), 0); assert.deepEqual(d.errors(), [])
  }
  below(most, 0.98); console.log(`# highest peak ${M.db(most).toFixed(2)} dBFS`)
})
test('a finger arrives in time: bend within 5 ms, everything else within 18 ms, and letting go fast or slowly changes nothing', () => {
  const r = reach('hearth_m', { ...plain, age: 0, attack: 5, stops: 50 }, 4); near(r.bend, 5, 1, 'bend'); near(r.level, 15, 3, 'Level'); near(r.last, 2, 0.01); console.log(`# bend arrives after ${r.bend.toFixed(1)} ms, Level after ${r.level.toFixed(0)} ms`)
  const end = v => { const d = rig({ fall: 300 }); d.down(57, 100, 1); d.run(0.1); d.up(57, 1, v); return d.run(0.2)[0] }; same(end(127), end(1), 'release velocity')
})
test('no finger clicks', () => {
  // The dark register alone has no steep edges that could hide a jump.
  const calm = { ...plain, stops: 0, tone: 500, attack: 30, slide_amt: 100 }, rows = {}
  for (const [name, p, act] of [['Bright', {}, d => d.press(127)], ['Violin', {}, d => d.cc(74, 127)], ['Level', { press_to: 4, press_amt: 100 }, d => d.press(127)], ['Beat', { press_to: 5, press_amt: 100 }, d => d.press(127)], ['Shake', { press_to: 6, press_amt: 100 }, d => d.press(127)], ['Swirl', { depth: 40, phaser: 30 }, d => d.cc(1, 127)], ['calm', { depth: 80, phaser: 60, wheel_amt: -100 }, d => d.cc(1, 127)], ['strip', {}, d => d.bend(2)]]) {
    let worst = 0; for (const at of [0.5, 0.5031, 0.5063]) { const d = rig({ ...calm, ...p }); d.down(48, 110); d.run(at); const x = d.run(0.1)[0]; act(d); const y = d.run(0.1)[0]; d.run(0.2); const z = d.run(0.4)[0]; worst = Math.max(worst, M.seam(x, y) / Math.max(M.maxStep(x), M.maxStep(z))) } rows[name] = worst; below(worst, 1.5, name)
  }
  console.log('# largest step against the steady sound:', Object.entries(rows).map(([k, v]) => `${k} ${v.toFixed(2)}`).join(', '))
})
test('load: silence is free, and twenty-four notes cost about as much as eight did', () => {
  const d = rig(), was = d.ran; assert.equal(d.playing, 0); assert.equal(top(d.run(1)), 0); assert.equal(d.ran, was, 'silent voices cost nothing'); d.down(60).down(64); d.run(0.1); assert.equal(d.playing, 2); d.press(90).cc(74, 10).cc(1, 99).bend(1); d.up(60).up(64); d.run(3.5); assert.equal(d.playing, 0)
  const v = everySample(code, operations), b = everySample(bus, operations, c => /quiet|awake/.test(c) ? 1 : null), asleep = everySample(bus, operations, c => /quiet|awake/.test(c) ? 0 : null); below(v.dear, 0.6, 'sines, powers and the like for each sample'); below(v.plain, 300); below(asleep.plain, 0.4 * b.plain); below(24 * v.weighed + b.weighed, 8 * 1100, 'the whole chord')
  console.log(`# for each sample: voice ${v.plain.toFixed(0)} simple operations, ${v.divide.toFixed(1)} divisions or roots, ${v.dear.toFixed(2)} dear ones; bus ${b.plain.toFixed(0)}, ${b.divide.toFixed(1)}, ${b.dear.toFixed(2)}, asleep ${asleep.plain.toFixed(0)}`)
})
test('the display follows the finger, the notes and the ensemble', () => { const d = rig(), a = d.hero.paint(); d.down(60).down(64); d.run(0.1); const b = d.hero.paint(); assert.match(b, /2 notes/); assert.notEqual(b, a); d.cc(74, 127); d.run(0.1); assert.notEqual(d.hero.paint(), b); d.up(60).up(64); d.run(4); const c = d.hero.paint(); d.run(0.5); assert.equal(d.hero.paint(), c, 'at rest it stands still')
  // Whatever a finger is led to, the display moves, and not only for the newest note.
  for (const [name, set, act] of [['press', {}, d => d.press(90, 1)], ['slide', {}, d => d.cc(74, 100, 1)], ['side', {}, d => d.bend(1, 1)], ['strip', {}, d => d.bend(1)], ['wheel', {}, d => d.cc(1, 90)], ...['Pitch', 'Bright', 'Violin', 'Level', 'Beat', 'Shake', 'Swirl'].map((g, i) => [g, { press_to: i + 1, press_amt: 100, speed: 1 }, d => d.press(110, 1)])]) {
    const e = rig(set); e.cc(74, 64, 1).cc(74, 64, 2).down(48, 100, 1).down(60, 100, 2); e.run(0.1); const still = shot(e); act(e); e.run(0.1); assert.notEqual(shot(e), still, `${name} on the older of two notes`); e.up(48, 1).up(60, 2); e.run(0.1); assert.doesNotThrow(() => e.hero.paint()) }
  const e = rig(); for (let i = 0; i < 24; i++) e.down(30 + 3 * i, 100, 1 + i % 15); e.press(127, 3).cc(1, 127); e.run(0.1); assert.match(e.hero.paint(), /24 notes/); assert.deepEqual(e.errors(), []) })
/** What the display draws, with the ensemble standing still. */
const shot = d => { d.hero.g.M.slow = -1; d.hero.g.M.fast = -1; return d.hero.paint() }
test('every gesture is heard as it opens: press 5 dB or more, slide 3 each way, the wheel 3, and none of them moves the level much', () => {
  const r = gestures(() => rig()); console.log('#', say(r)); assert.ok(r.press.colour > 5 && r.half.colour > 3 && r.up.colour > 3 && r.down.colour > 3 && r.wheel.colour > 3, say(r)); for (const g of ['press', 'up', 'down', 'wheel']) assert.ok(r[g].level > -3 && r[g].level < 6, `${g}: ${r[g].level} LU`)
})
test('in every preset press, slide up, slide down and wheel are heard, and no two presets sound alike', () => {
  const rows = bank(presetsOf('hearth_m'), p => () => { const d = rig(); d.set(p.group, p.place); d.run(0.1); return d }, () => [55, 60, 64, 71]); assert.deepEqual(dull(rows), [])
  const least = g => Math.min(...rows.map(r => Math.max(r[g].colour, Math.abs(r[g].level)))).toFixed(1); console.log(`# the weakest of ${rows.length} presets: press ${least('press')} dB, slide up ${least('up')}, down ${least('down')}, wheel ${least('wheel')}; the two most alike are ${Math.min(...rows.map(r => r.near[1])).toFixed(1)} dB apart`)
})
test('Register moves something everywhere on its way and keeps the level, and so does Ensemble', () => {
  const y = set => { const d = rig({ phaser: 0, ...set }); [55, 60, 64, 71].forEach((k, i) => d.down(k, 90, i + 1)); return d.run(1.6) }, level = set => loud(y(set), 0.6, 1.6)
  const f = hz(57) / 2, foot = stops => { const z = voiceOf({ ...plain, stops }).on(57).run(0.8)[0]; return [1, 2, 4].map(n => M.db(M.tone(z, n * f, { from: 14400 }).amp)) }, at = Array.from({ length: 11 }, (_, i) => foot(10 * i)); for (let i = 1; i < 11; i++) { const most = Math.max(...at[i].map((x, k) => Math.abs(x - at[i - 1][k]))); assert.ok(most > 1, `Register ${10 * i - 10} to ${10 * i}: ${most} dB`) }
  const a = [0, 20, 45, 70, 100].map(stops => level({ stops })), b = [0, 10, 30, 60, 100].map(depth => level({ depth })); for (const x of [a, b]) below(Math.max(...x) - Math.min(...x), 1.5); console.log(`# Register 0 to 100 at ${a.map(x => x.toFixed(1)).join(', ')} LUFS, Ensemble 0 to 100 at ${b.map(x => x.toFixed(1)).join(', ')}`)
})
test('a key that goes down and up in one instant still sounds, as loud as one of 20 ms', () => {
  const go = (wait, v) => { const d = rig({ attack: 5 }); d.down(60, v, 1); if (wait) d.run(0.02); d.up(60, 1); const y = d.run(0.5); assert.ok(d.playing === 1); d.run(4); assert.equal(d.playing, 0); return top(y) }
  for (const v of [30, 100]) { const at = M.db(go(false, v) / go(true, v)); near(at, 0, 1.5, `velocity ${v}`) } const d = rig({ attack: 5 }); d.down(60, 100, 1).up(60, 1).down(60, 100, 1); d.run(0.3); assert.equal(d.keys.length, 1); assert.ok(top(d.run(0.1)) > 0.1)
})
test('Live is told that the device takes MPE, and the last held chord is kept in the Set', () => {
  const { doc } = open('hearth_m'); assert.equal(doc.patcher.is_mpe, 1); assert.ok(JSON.stringify(doc).includes('Last Held Chord'))
})
