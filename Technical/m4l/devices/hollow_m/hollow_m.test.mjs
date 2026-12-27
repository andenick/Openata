import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const voice = JSON.parse(Object.entries(open('hollow_m').files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher
const code = boxes(boxes(voice).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
let count = 0
/** Equal to the last bit. Not deepEqual: on two long signals that differ it runs out of memory while it writes the difference. */
const same = (a, b, m = 'the signals differ') => assert.ok(a.length === b.length && a.every((v, i) => v === b[i]), m)
/** Largest step in y, the one from the end of x into y included: a change falls exactly on that seam. */
const seam = (x, y) => Math.max(M.maxStep(y), Math.abs(y[0] - x.at(-1)))
const voiceOf = (p = {}, sr = 48000, src = code) => { const d = compile(src, { sr, params: p }); return Object.assign(d, { on: (k, v = 127) => { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d }, off: () => { d.set('velocity', 0); return d }, run: s => d.process([], Math.round(s * sr)) }) }
/** Six pure tones that stand still: theory applies. */
const still = { cross: 0, again: 0, drift: 0, detune: 0, space: 0, tone: 14000, attack: 0.005, glide: 0 }
const C2 = 440 * 2 ** (-21 / 12), cents = (a, b) => 1200 * Math.log2(a / b), amp = (y, hz, sr = 48000) => M.tone(y, hz, { sr }).amp
/** Exact frequency near a guess: the phase it gains between two windows. */
const exact = (y, hz, sr = 48000, gap = 0.01, len = 0.6) => { const g = Math.round(gap * sr), n = Math.round(len * sr), a = M.tone(y, hz, { sr, to: n }), b = M.tone(y, hz, { sr, from: g, to: n + g }); let d = b.phase - a.phase - 2 * Math.PI * hz * g / sr; d -= 2 * Math.PI * Math.round(d / 2 / Math.PI); return hz + d * sr / g / 2 / Math.PI }
/** The part between the harmonics of f0, in dB under everything. Blackman-Harris window. */
function between(x, f0, sr, n = 1 << 15) {
  const re = new Float64Array(n), im = new Float64Array(n); for (let i = 0; i < n; i++) { const a = 2 * Math.PI * i / n; re[i] = x[i] * (0.35875 - 0.48829 * Math.cos(a) + 0.14128 * Math.cos(2 * a) - 0.01168 * Math.cos(3 * a)) }
  for (let i = 1, j = 0; i < n; i++) { let m = n >> 1; for (; j & m; m >>= 1) j ^= m; j ^= m; if (i < j) { [re[i], re[j]] = [re[j], re[i]] } }
  for (let s = 2; s <= n; s *= 2) for (let k = 0; k < s / 2; k++) { const c = Math.cos(-2 * Math.PI * k / s), d = Math.sin(-2 * Math.PI * k / s); for (let i = k; i < n; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } }
  let all = 0, off = 0; for (let i = Math.ceil(40 * n / sr); i < 20000 * n / sr; i++) { const p = re[i] ** 2 + im[i] ** 2, h = Math.round(i * sr / n / f0); all += p; if (Math.abs(i - h * f0 * n / sr) > 6) off += p } return 10 * Math.log10(off / all)
}
const STACKS = [[1], [0.5, 1, 2, 4], [0.5, 1, 1.5, 2, 3, 4], [0.5, 1, 1.2, 1.5, 2, 3], [0.5, 1, 1.25, 1.5, 2, 3], [0.5, 1, 1.125, 1.5, 2, 3], [0.5, 1, 1.5, 1.75, 2.5, 3], [1, 2, 3, 5, 7, 9]]

test('one key at velocity 100 peaks between -18 and -9 dBFS over eight seconds, in every stack', () => {
  const got = []; for (const [k, p] of [[48, {}], [36, {}], [72, {}], ...[0, 1, 3, 4, 5, 6, 7].map(stack => [48, { stack }]), [48, { space: 0 }], [48, { cross: 0 }], [48, { cross: 100 }]]) { const a = M.db(Math.max(...voiceOf(p).on(k, 100).run(Object.keys(p).length ? 2.5 : 8).slice(0, 2).map(y => M.peak(y)))); got.push(a); assert.ok(a > -18 && a < -9, `key ${k} ${JSON.stringify(p)}: ${a}`) }
  console.log(`# default C2 ${got[0].toFixed(1)} dBFS, all ${Math.min(...got).toFixed(1)} to ${Math.max(...got).toFixed(1)}`)
})
test('Stack: the six voices stand at pure ratios over the key, and nothing else sounds', () => {
  let worst = 0
  STACKS.forEach((ratios, stack) => {
    const d = voiceOf({ ...still, stack, width: 0 }).on(48); d.run(0.3); const y = d.run(1)[0], rest = Float64Array.from(y)
    for (const r of ratios) { const f = C2 * r, c = cents(exact(y, f), f); worst = Math.max(worst, Math.abs(c)); near(c, 0, 1, `stack ${stack}, ratio ${r}`); const t = M.tone(y, f); assert.ok(M.db(t.amp) > -45); for (let i = 0; i < rest.length; i++) rest[i] -= t.amp * Math.cos(2 * Math.PI * f * i / 48000 + t.phase) }
    assert.ok(M.db(M.rms(rest) / M.rms(y)) < -45, `stack ${stack}: left over ${M.db(M.rms(rest) / M.rms(y))}`)
  }); console.log(`# largest pitch error ${worst.toFixed(3)} cents`)
})
test('Detune moves the voices by its value in cents', () => {
  const d = voiceOf({ ...still, stack: 7, detune: 40 }).on(48); d.run(0.5); const y = d.run(1)[0]; [0, 0.55, -0.7, 1, -0.45, -1].forEach((lean, i) => { const f = C2 * STACKS[7][i]; near(cents(exact(y, f * 2 ** (40 * lean / 1200)), f), 40 * lean, 0.5, `voice ${i + 1}`) })
})
test('Cross bends each voice by the one before: sidebands as large as Bessel functions say', () => {
  // Harmonics: voice 1 at f, voice 2 at 2f, and so on. With a small depth b, voice 6 (9f) bent by voice 5 (7f) puts b/2 of its level at 16f, where no voice sounds.
  // That depth is small enough for J1(b) = b / 2, and the bend counts in full only up to 2000 Hz.
  const b = c => c * Math.sqrt(c) * 0.003, y = cross => { const d = voiceOf({ ...still, stack: 7, cross, width: 0, tone: 14000 }, 48000).on(24); d.run(0.5); return d.run(1)[0] }, f = C2 / 4, two = y(4)
  near(M.db(amp(two, 16 * f) / amp(two, 9 * f)), M.db(b(4) / 2), 0.4)
  const rich = c => { const x = y(c); let s = 0; for (const h of [4, 6, 8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]) s += amp(x, h * f) ** 2; return Math.sqrt(s) / M.rms(x) }, r = [0, 15, 35, 60].map(rich); for (let i = 1; i < 4; i++) assert.ok(r[i] > 1.4 * r[i - 1], r.join(' ')); assert.ok(r[0] < 1e-3)
})
test('little folds back: with everything standing still, the sound holds only harmonics', () => {
  const at = (key, cross) => { const f = 440 * 2 ** ((key - 69) / 12), d = voiceOf({ ...still, stack: 7, cross }).on(key); d.run(0.5); return between(d.run(0.75)[0], f, 48000) }, low = at(48, 50), high = at(84, 60); assert.ok(low < -60, `${low}`); assert.ok(high < -45, `${high}`); console.log(`# between the harmonics: C2 ${low.toFixed(0)} dB, C5 ${high.toFixed(0)} dB`)
})
test('Feedback lets the chamber bend the voices, and at 0 it only listens', () => {
  const dry = (again, space) => { const d = voiceOf({ ...still, stack: 2, again, space }).on(48); d.run(2); return d.run(1)[0] }, new_ = y => { const r = Float64Array.from(y); for (const q of STACKS[2]) { const t = M.tone(y, C2 * q); for (let i = 0; i < r.length; i++) r[i] -= t.amp * Math.cos(2 * Math.PI * C2 * q * i / 48000 + t.phase) } return M.rms(r) / M.rms(y) }, [none, some, lots] = [0, 30, 100].map(a => new_(dry(a, 60)))
  assert.ok(none < 0.05 && some > 5 * none && lots > 2 * some, `${none} ${some} ${lots}`); console.log(`# share of the sound that is not one of the six tones: ${[none, some, lots].map(x => (100 * x).toFixed(1)).join(', ')} % at Feedback 0, 30, 100`)
})
test('Drift moves pitch within 15 cents and level, repeats for a seed, differs between seeds, and is off at 0', () => {
  const y = (p, s = 3) => voiceOf({ ...still, stack: 0, pace: 1, ...p }).on(60).run(s)[0], a = y({ drift: 100 }), b = y({ drift: 100 }), c = y({ drift: 100, seed: 2 }); same(a, b); assert.ok(M.rms(a.map((v, i) => v - c[i])) > 0.3 * M.rms(a))
  // Seen on the lowest of the harmonics alone: its pitch in 0.2 s windows.
  const d = voiceOf({ ...still, stack: 7, pace: 1, drift: 100 }).on(60), z = d.run(8)[0], f = 2 * C2, p = [], l = []; for (let t = 0.2; t < 7.7; t += 0.2) { const s = z.subarray(Math.round(t * 48000), Math.round((t + 0.25) * 48000)); p.push(cents(exact(s, f, 48000, 0.005, 0.2), f)); l.push(M.db(amp(s, f))) }
  const wide = Math.max(...p.map(Math.abs)); assert.ok(wide > 5 && wide < 15.5, `${wide}`); assert.ok(Math.max(...l) - Math.min(...l) > 3); const flat = y({ drift: 0 }, 3); near(M.db(M.rms(flat, 48000, 72000) / M.rms(flat, 96000, 120000)), 0, 0.01); console.log(`# full Drift moves the lowest voice by up to ${wide.toFixed(1)} cents and ${(Math.max(...l) - Math.min(...l)).toFixed(1)} dB`)
})
test('Pace: each voice follows the path that its random numbers and its speed prescribe', () => {
  // The same path from whole numbers: smooth moves between the values of the Park and Miller generator, 15 cents at full Drift.
  const roll = s => Number(BigInt(s) * 16807n % 2147483647n), value = s => s / 1073741823.5 - 1, number = 1 + 7919
  const path = (start, rate) => t => { let a = value(start), s = roll(start), b = value(s), p = t * rate; for (; p >= 1; p--) { a = b; s = roll(s); b = value(s) } return a + (b - a) * p * p * (3 - 2 * p) }
  let worst = 0; for (const pace of [1, 3]) { const z = voiceOf({ ...still, stack: 7, pace, drift: 100 }).on(72).run(5)[0]; for (const [i, speed] of [[0, 0.71], [1, 1.13], [4, 1]]) { const f = C2 * 4 * STACKS[7][i], want = path(number + i * 104729, speed / pace); for (let t = 0.3; t < 4.8; t += 0.3) { const got = cents(exact(z.subarray(Math.round((t - 0.055) * 48000)), f, 48000, 0.01, 0.1), f); worst = Math.max(worst, Math.abs(got - 15 * want(t))); near(got, 15 * want(t), 1.2, `pace ${pace}, voice ${i + 1}, ${t.toFixed(1)} s`) } } }
  console.log(`# three voices stay within ${worst.toFixed(2)} cents of their path`)
})
test('Tone is a second-order low-pass at its frequency', () => {
  // Voice 1 of the harmonics lies at 1046.5 Hz.
  const a = tone => { const d = voiceOf({ ...still, stack: 7, tone }).on(84); d.run(0.5); return amp(d.run(0.5)[0], 8 * C2) }; near(M.db(a(1046.5) / a(14000)), M.db(0.8), 0.3); assert.ok(M.db(a(261.6) / a(14000)) < -23)
})
test('Space sets the 60 dB time of the chamber, and 0 is dry', () => {
  // A short burst of all six voices, then the tail. Three low chords, averaged, because each meets other echoes of the chamber.
  const time = (space, stack, key) => { const d = voiceOf({ ...still, stack, space, release: 0.02 }).on(key); d.run(0.6); d.off().run(0.15); const T = 0.4 * 2 ** (6 * space / 100), y = d.run(T * 0.6)[0], n = Math.floor(T * 0.12 * 48000) - 1; return 60 * 4 * T * 0.12 / M.db(M.rms(y, 0, n) / M.rms(y, 4 * n, 5 * n)) }
  const got = [30, 50, 75].map(space => { const T = 0.4 * 2 ** (6 * space / 100), t = M.mean([[0, 48], [7, 36], [1, 40]].map(([stack, key]) => time(space, stack, key))); near(t / T, 1, 0.04, `space ${space}`); return t })
  const d = voiceOf({ ...still, space: 0, release: 0.02 }).on(48); d.run(0.5); d.off().run(0.2); assert.ok(M.peak(d.run(0.2)[0]) < 1e-5); console.log(`# 60 dB times ${got.map(t => t.toFixed(2)).join(', ')} s at Space 30, 50, 75`)
})
test('Attack, Release and Velocity do what they say', () => {
  const lone = { ...still, stack: 0, width: 0 }, env = (y, t) => M.peak(y, Math.round((t - 0.012) * 48000), Math.round((t + 0.012) * 48000))
  for (const attack of [0.4, 1.2]) { const y = voiceOf({ ...lone, attack }).on(60).run(attack * 5)[0]; near(env(y, attack) / env(y, attack * 4.5), 0.9, 0.02, `attack ${attack}`) }
  for (const release of [0.3, 1]) { const d = voiceOf({ ...lone, release }).on(60); d.run(0.5); d.off(); const y = d.run(release)[0]; near(M.db(env(y, release * 0.2) / env(y, release * 0.7)), 30, 0.8, `release ${release}`) }
  const v = (touch, vel) => env(voiceOf({ ...lone, touch }).on(60, vel).run(0.5)[0], 0.4); near(M.db(v(100, 64) / v(100, 127)), M.db((64 / 127) ** 2), 0.05); near(v(0, 1), v(0, 127), 1e-9)
})
test('Hold keeps the drone until it is turned off, another key moves it, and Glide is the time of that move', () => {
  const d = voiceOf({ ...still, stack: 0, hold: 1, glide: 1, release: 0.1 }).on(48); d.run(0.5); d.off(); const a = M.rms(d.run(0.5)[0]); near(M.db(M.rms(d.run(3)[0]) / a), 0, 0.1, 'held'); const f = y => exact(y, 1.41 * C2, 48000, 0.0005, 0.05)
  d.on(60); d.off(); d.run(0.1); const mid = f(d.run(0.06)[0]), want = C2 * 2 ** (1 - Math.exp(-3 * 0.13)); near(cents(mid, want), 0, 40, 'on the way'); d.run(2); near(cents(exact(d.run(0.7)[0], 2 * C2), 2 * C2), 0, 3); d.set('hold', 0); d.run(0.3); assert.ok(M.peak(d.run(0.1)[0]) < 1e-5, 'let go')
  const e = voiceOf({ ...still, stack: 0, glide: 5, release: 0.05 }).on(48); e.run(0.3); e.off().run(1); e.on(60); e.run(0.05); near(cents(exact(e.run(0.7)[0], 2 * C2), 2 * C2), 0, 1, 'from silence it starts in tune')
})
test('44.1, 48 and 96 kHz agree, pitch bend is exact, no DC', () => {
  const r = [44100, 48000, 96000].map(sr => { const d = voiceOf({ ...still, cross: 40, space: 40, again: 0 }, sr).on(48); d.run(1); return M.db(M.rms(d.run(1)[0])) }); near(r[0], r[1], 0.6); near(r[2], r[1], 0.6)
  const d = voiceOf({ ...still, stack: 0, bend: 2 }).on(48); d.run(0.3); near(cents(exact(d.run(0.7)[0], C2 * 2 ** (1 / 6)), C2 * 2 ** (1 / 6)), 0, 1); near(M.mean(voiceOf({ cross: 90, again: 90 }).on(36).run(4)[0]), 0, 0.0005)
})
test('Width 0 is mono, and the mono sum does not depend on it', () => { const y = width => voiceOf({ width }).on(48).run(1), a = y(0), b = y(100); same(a[0], a[1]); assert.ok(M.peak(a[0].map((v, i) => v + a[1][i] - b[0][i] - b[1][i])) < 1e-12); assert.ok(M.rms(b[0].map((v, i) => v - b[1][i])) > 0.2 * M.rms(b[0])) })
test('no control clicks while the drone sounds, nor does a new key', () => {
  for (const [k, v] of [['level', -24], ['width', 0], ['tone', 300], ['cross', 60], ['again', 60], ['space', 0], ['space', 100], ['detune', 50], ['drift', 100], ['stack', 3], ['hold', 1], ['bend', 2], ['level', -23], ['level', -22]]) { const d = voiceOf({ cross: 20, again: 10, drift: 30, glide: 0.2, width: 100 }).on(48); d.run(1.5 + (k === 'level' ? (v + 24) * 0.0017 : 0)); const x = d.run(0.5)[0], a = M.maxStep(x); d.set(k, v); const b = seam(x, d.run(0.05)[0]); d.run(0.2); const c = M.maxStep(d.run(0.5)[0]); assert.ok(b < 1.5 * Math.max(a, c), `${k}: ${b / Math.max(a, c)}`) }
  const d = voiceOf({ cross: 0, glide: 0 }).on(48); d.run(2); const x = d.run(0.5)[0]; d.on(55); assert.ok(seam(x, d.run(0.05)[0]) < 2.2 * M.maxStep(x))
})
test('in the patch: one voice, silent before the first key, held by the button, freed after the tail', () => {
  const p = new Patch('hollow_m'); assert.equal(p.poly.voices.length, 1); assert.equal(M.peak(p.process([], 4800)[0]), 0); p.set('release', 0.1); p.set('space', 10); p.set('hold', 1); p.note(48, 100); p.process([], 24000); p.note(48, 0); p.process([], 48000); assert.ok(M.rms(p.process([], 24000)[0]) > 0.02); assert.equal(p.poly.voices[0].active, true)
  p.set('hold', 0); p.process([], 120000); assert.equal(p.poly.voices[0].active, false); assert.ok(M.peak(p.process([], 4800)[0]) < 1e-5)
})
test('every extreme stays finite and bounded', () => {
  const r = M.extremes(p => { const d = compile(code, { params: p }), run = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) d.set('strike', n + 1); return run(x, m) }; return d }, { limit: 3.2, seconds: 0.15, corners: 12 }); assert.deepEqual(r.fail, []); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)} with Output at +12 dB`)
  const d = voiceOf({ cross: 100, again: 100, space: 100, tone: 14000, drift: 100, detune: 50 }).on(48); const y = d.run(8)[0]; assert.ok(M.finite(y) && M.db(M.peak(y)) < -4, `${M.db(M.peak(y))}`)
})
test('the display follows the controls', () => {
  const p = new Patch('hollow_m'); assert.match(p.hero.paint(), /Fifths/); assert.match(p.hero.paint(), /3\/2/); for (const [k, v] of [['stack', 6], ['cross', 90], ['again', 80], ['drift', 5], ['detune', 40], ['space', 95], ['hold', 1]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) } assert.match(p.hero.paint(), /7\/4/)
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})
