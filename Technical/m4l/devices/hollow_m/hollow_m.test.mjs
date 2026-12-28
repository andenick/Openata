import { test } from 'node:test'
import assert from 'node:assert/strict'
import { compile } from '../../genexpr/genexpr.mjs'
import * as M from '../../genexpr/measure.mjs'
import { open } from '../../js_harness/amxd.mjs'
import { operations } from '../tine_m/rig.mjs'
import { bank, dull, gestures, say } from '../synth_lite/ear.mjs'
import { MENUS, Rig, SR, TEN, alone, before, below, everySample, gen, loudness, near, presetsOf, pressed, reach, ready, same, top, voiceCode } from '../bend_m/rig.mjs'

const code = voiceCode('hollow_m'), bus = gen('hollow_m', 'bus'), rig = (p, o) => ready('hollow_m', p, o)
let count = 0
/** Largest step in y, the one from the end of x into y included: a change falls exactly on that seam. */
const seam = (x, y) => Math.max(M.maxStep(y), Math.abs(y[0] - x.at(-1)))
/** One voice with the bus behind it. */
const voiceOf = (p = {}, sr = 48000) => {
  const all = [compile(code, { sr }), compile(bus, { sr })], [v, b] = all
  const d = { params: { ...v.params, ...b.params }, set(k, x) { let n = 0; for (const g of all) if (k in g.params) { g.set(k, x); n++ } assert.ok(n, k) }, process: (_, n) => { const y = v.process([], n), z = b.process(y.slice(0, 2), n); return [z[0], z[1], y[2]] } }
  for (const [k, x] of Object.entries(p)) d.set(k, x)
  return Object.assign(d, { on: (k, v = 127) => { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d }, off: () => { d.set('velocity', 0); return d }, run: s => d.process([], Math.round(s * sr)) })
}
/** Six pure tones that stand still: theory applies. */
const still = { cross: 0, again: 0, drift: 0, detune: 0, space: 0, tone: 14000, attack: 0.005, glide: 0 }
const C2 = 440 * 2 ** (-21 / 12), cents = (a, b) => 1200 * Math.log2(a / b), amp = (y, hz, sr = 48000) => M.tone(y, hz, { sr }).amp
/** Exact frequency near a guess: the phase it gains between two windows. There has to be a tone at the guess, or one elsewhere could pass for it. */
const exact = (y, hz, sr = 48000, gap = 0.01, len = 0.6) => { const g = Math.round(gap * sr), n = Math.round(len * sr), a = M.tone(y, hz, { sr, to: n }), b = M.tone(y, hz, { sr, from: g, to: n + g }); assert.ok(a.amp > 0.02 * M.rms(y, 0, n), `no tone at ${hz} Hz`); let d = b.phase - a.phase - 2 * Math.PI * hz * g / sr; d -= 2 * Math.PI * Math.round(d / 2 / Math.PI); return hz + d * sr / g / 2 / Math.PI }
/** The part between the harmonics of f0, in dB under everything. Blackman-Harris window. */
function between(x, f0, sr, n = 1 << 15) {
  const re = new Float64Array(n), im = new Float64Array(n); for (let i = 0; i < n; i++) { const a = 2 * Math.PI * i / n; re[i] = x[i] * (0.35875 - 0.48829 * Math.cos(a) + 0.14128 * Math.cos(2 * a) - 0.01168 * Math.cos(3 * a)) }
  for (let i = 1, j = 0; i < n; i++) { let m = n >> 1; for (; j & m; m >>= 1) j ^= m; j ^= m; if (i < j) { [re[i], re[j]] = [re[j], re[i]] } }
  for (let s = 2; s <= n; s *= 2) for (let k = 0; k < s / 2; k++) { const c = Math.cos(-2 * Math.PI * k / s), d = Math.sin(-2 * Math.PI * k / s); for (let i = k; i < n; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } }
  let all = 0, off = 0; for (let i = Math.ceil(40 * n / sr); i < 20000 * n / sr; i++) { const p = re[i] ** 2 + im[i] ** 2, h = Math.round(i * sr / n / f0); all += p; if (Math.abs(i - h * f0 * n / sr) > 6) off += p } return 10 * Math.log10(off / all)
}
const STACKS = [[1], [0.5, 1, 2, 4], [0.5, 1, 1.5, 2, 3, 4], [0.5, 1, 1.2, 1.5, 2, 3], [0.5, 1, 1.25, 1.5, 2, 3], [0.5, 1, 1.125, 1.5, 2, 3], [0.5, 1, 1.5, 1.75, 2.5, 3], [1, 2, 3, 5, 7, 9]]

test('a key without a gesture sounds as it did before every finger had a voice of its own', () => {
  // The old device had one voice, which is Mono now. With Glide at 0 only the drift and the filter are drawn in lines of 32 samples. Glide runs in such lines too:
  // that leaves each of the six sines up to a few thousandths of a turn away from where it was.
  const e = before('hollow_m', c => c.set.glide === 0 ? 2e-7 : 6e-3, { mode: 1 }); console.log(`# largest difference to the old device: ${e.map(x => x.toExponential(1)).join(', ')} (the last two glide)`)
})
test('one key at velocity 100 peaks between -23 and -14 dBFS over eight seconds, in every stack', () => {
  const got = []; for (const [k, p] of [[48, {}], [36, {}], [72, {}], ...[0, 1, 3, 4, 5, 6, 7].map(stack => [48, { stack }]), [48, { space: 0 }], [48, { cross: 0 }], [48, { cross: 100 }]]) { const a = M.db(Math.max(...voiceOf(p).on(k, 100).run(Object.keys(p).length ? 2.5 : 8).slice(0, 2).map(y => M.peak(y)))); got.push(a); assert.ok(a > -23 && a < -14, `key ${k} ${JSON.stringify(p)}: ${a}`) }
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
  let worst = 0; for (const pace of [1, 3]) { const z = voiceOf({ ...still, stack: 7, pace, drift: 100 }).on(72).run(5)[0]; for (const [i, speed] of [[0, 0.71], [1, 1.13], [4, 1]]) { const f = C2 * 4 * STACKS[7][i], want = path(number + i * 104729, speed / pace); for (let t = 0.3; t < 4.8; t += 0.3) { const got = cents(exact(z.subarray(Math.round((t - 0.055) * 48000)), f * 2 ** (want(t) / 80), 48000, 0.01, 0.1), f); worst = Math.max(worst, Math.abs(got - 15 * want(t))); near(got, 15 * want(t), 1.2, `pace ${pace}, voice ${i + 1}, ${t.toFixed(1)} s`) } } }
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
test('every extreme stays finite and bounded', () => {
  const r = M.extremes(p => { const d = voiceOf(p), run = d.process; let n = 0; d.process = (x, m) => { if (!(n++ % 3)) d.set('strike', n + 1); return run(x, m) }; return d }, { limit: 0.98, seconds: 0.15, corners: 12 }); assert.deepEqual(r.fail, []); console.log(`# worst peak over ${r.cases} extremes ${r.worst.toFixed(2)} with Output at +12 dB`)
  const d = voiceOf({ cross: 100, again: 100, space: 100, tone: 14000, drift: 100, detune: 50 }).on(48); const y = d.run(8)[0]; assert.ok(M.finite(y) && M.db(M.peak(y)) < -4, `${M.db(M.peak(y))}`)
})
test('the display follows the controls', () => {
  const p = new Rig('hollow_m'); assert.match(p.hero.paint(), /Fifths/); assert.match(p.hero.paint(), /3\/2/); for (const [k, v] of [['stack', 6], ['cross', 90], ['again', 80], ['drift', 5], ['detune', 40], ['space', 95], ['hold', 1]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) } assert.match(p.hero.paint(), /7\/4/)
  for (const v of [0, 1]) { for (const [id, q] of Object.entries(p.params)) p.set(id, v ? q.spec.parameter_mmax : q.spec.parameter_mmin ?? 0); assert.doesNotThrow(() => p.hero.paint()) }
})

const FINGER = k => ({ snarl: 0.5 * k.press / 127, bright: 0.6 * (k.slide - 40) / 127, bend: k.bend, feed: 0, swell: 0, roam: 0, loose: 0 })
test('1, 4, 8, 16 and 24 notes, each with its own pressure, slide and bend: every finger changes its own note and not one sample of another', () => {
  const rows = []; for (const n of [1, 4, 8, 16, 24]) { const r = alone('hollow_m', n, { attack: 0.05 }, FINGER, { hold: 0.1, seconds: 0.12 }); below(r.peak, 0.98); assert.ok(r.least > 0.01, `${n}: a finger did nothing`); rows.push(`${n}: ${r.sounding} sound, peak ${M.db(r.peak).toFixed(1)} dBFS`) }
  console.log('#', rows.join('; '))
})
/** Two keys on fingers of their own, one of them moves. Gives the sound of each voice. */
const settled = (act, p = {}, s = 1) => { const d = rig({ ...still, stack: 7, ...p }); d.cc(74, 64, 1).cc(74, 64, 2); d.down(36, 127, 1).down(43, 127, 2); act(d); d.run(0.5); const out = d.run(s, true); return Object.assign(d.keys.map(k => d.each[k.i][0]), { out, told: d.keys.map(k => k.told) }) }
test('pressure crosses the ring of its note, slide opens its filter, side bends, the strip bends all, the wheel feeds the chamber back', () => {
  const f = C2 / 2, rich = y => { let s = 0; for (const h of [4, 6, 8, 10, 11, 12, 13, 14, 15, 16]) s += M.tone(y, h * f).amp ** 2; return Math.sqrt(s) / M.rms(y) }, none = settled(() => {}), half = settled(d => d.press(64, 1)), hard = settled(d => d.press(127, 1))
  assert.ok(rich(none[0]) < 1e-3 && rich(half[0]) > 0.05 && rich(hard[0]) > 1.4 * rich(half[0]), `${[none, half, hard].map(y => rich(y[0]))}`); same(hard[1], none[1], 'the other note')
  // The finger goes the part of the way that is left: 50 % of it from 0 is Cross at 50 by the dial, and louder by half of what the finger adds.
  const dial = settled(() => {}, { cross: 50 })[0]; near(M.db(rich(hard[0]) / rich(dial)), 0, 0.05); near(M.db(M.rms(hard[0]) / M.rms(dial)), M.db(1.25), 0.1)
  const from = settled(d => d.press(127, 1), { cross: 40 })[0]; near(M.db(rich(from) / rich(settled(() => {}, { cross: 70 })[0])), 0, 0.05, 'and from 40 it is 70'); near(M.db(rich(settled(d => d.press(127, 1), { cross: 40, press_amt: -50 })[0]) / rich(settled(() => {}, { cross: 20 })[0])), 0, 0.05, 'and down to 20')
  const dark = settled(() => {}, { tone: 200 }), lit = settled(d => d.cc(74, 127, 1), { tone: 200 }), up = 3 * 0.6 * 63 / 127, lets = (x, t) => { const w = Math.tan(Math.PI * x / SR) / Math.tan(Math.PI * t / SR); return -10 * Math.log10((1 - w * w) ** 2 + (w / 0.8) ** 2) }
  for (const h of [2, 5, 9]) near(M.db(M.tone(lit[0], h * f).amp / M.tone(dark[0], h * f).amp), lets(h * f, 200 * 2 ** up) - lets(h * f, 200), 0.1, `slide, ${h} times the key`); same(lit[1], dark[1])
  for (const [act, goal] of [[d => d.bend(7, 1), [7, 0]], [d => d.bend(-2), [-2, -2]]]) settled(act).forEach((y, i) => { const g = 440 * 2 ** (([36, 43][i] + goal[i] - 69) / 12); near(cents(exact(y, g, SR, 0.01, 0.6), g), 0, 0.5) })
  const growl = y => { const r = Float64Array.from(y); for (const h of STACKS[7]) { const t = M.tone(y, h * f); for (let i = 0; i < r.length; i++) r[i] -= t.amp * Math.cos(2 * Math.PI * h * f * i / SR + t.phase) } return M.rms(r) / M.rms(y) }, wheel = x => growl(settled(d => { d.run(3); d.cc(1, x) }, { space: 30 })[0]), listens = wheel(0), howls = wheel(127); below(listens, 0.01); assert.ok(howls > 0.1, `wheel ${howls}`); console.log(`# share of the sound that is not one of the six tones: ${(100 * listens).toFixed(1)} %, with the wheel up ${(100 * howls).toFixed(0)} %`)
})
test('Level, Drift and Detune by a finger, and Off does nothing', () => {
  const go = (goal, amt, p = {}, x = 127, s = 1) => settled(d => d.press(x, 1), { press_to: goal, press_amt: amt, ...p }, s), rest = go(0, 100); same(rest[0], go(0, 0)[0], 'Off'); near(M.db(M.rms(go(5, 100)[0]) / M.rms(rest[0])), 6.02, 0.05, 'Level doubles')
  below(M.peak(go(5, 100, { rest: 0 }, 0)[0]), 1e-9, 'Rest Level 0 is silent'); near(M.db(M.rms(go(5, 100, { rest: 0 })[0]) / M.rms(rest[0])), 0, 0.05)
  const f = C2 / 2, bent = go(7, 80, {}, 127, 1.5)[0]; near(cents(exact(bent, 5 * f * 2 ** (40 / 1200)), 5 * f), 40, 0.6, 'Detune, voice 4'); near(cents(exact(bent, 9 * f * 2 ** (-40 / 1200)), 9 * f), -40, 0.6, 'voice 6')
  const y = go(6, 100, { pace: 0.7 }, 127, 3)[0], p = []; for (let t = 0; t < 2.7; t += 0.2) p.push(cents(exact(y.subarray(Math.round(t * SR)), 2 * f, SR, 0.005, 0.2), 2 * f)); assert.ok(Math.max(...p) - Math.min(...p) > 5, `Drift ${p}`)
})
test('no two keys of a chord drift alike, and a lone note drifts as it always did', () => {
  // Two keys on one pitch would beat or cancel if their paths were the same. Seen in the numbers of their paths.
  const d = rig({ drift: 100, pace: 1, stack: 0 }), places = () => d.poly.voices.filter(v => v.dsp.told.velocity).map(v => v.dsp.told.place ?? 0); for (let i = 0; i < 16; i++) d.down(30 + i, 100, 0); assert.equal(new Set(places()).size, 16); for (let i = 0; i < 16; i++) d.up(30 + i); d.down(60); assert.deepEqual(places(), [0])
  const pair = rig({ ...still, drift: 100, pace: 1, stack: 0 }); pair.down(48, 100, 1).down(60, 100, 2); pair.run(2); pair.run(0.3, true); const [a, b] = pair.keys.map((k, i) => cents(exact(pair.each[k.i][0], C2 * (i + 1), SR, 0.005, 0.2), C2 * (i + 1))); assert.ok(Math.abs(a - b) > 0.3, `${a} and ${b} cents`)
})
test('a key struck again and again on a ringing note, at any sample, leaves its drift where it was', () => {
  const go = again => { const d = voiceOf({ ...still, drift: 100, pace: 1, stack: 2 }).on(48); let y; for (let i = 0; i < 150; i++) { y = d.process([], 481)[0]; if (again) d.on(48) } return d.run(0.1)[0] }, a = go(false), b = go(true); const off = M.db(M.peak(a.map((v, i) => v - b[i])) / M.peak(a)); console.log(`# 150 blows on a ringing note change it by ${off.toFixed(0)} dB`); below(off, -80)
})
test('Hold: a grip sounds on after the keys are up, the wheel still reaches it, the next grip takes over, the pedal adds to it, and turning it off ends it', () => {
  const d = rig({ ...still, stack: 0, hold: 1, release: 0.1 }), told = () => d.poly.voices.map(v => v.dsp.told), sound = () => d.playing, level = () => { d.run(0.3); return M.db(M.rms(d.run(0.3)[0])) }
  d.down(48).down(55).down(60); const a = level(); d.up(48).up(55).up(60); assert.equal(told().filter(t => t.velocity).length, 0, 'each key-up reaches its voice'); near(level(), a, 1.5); d.run(5); assert.equal(sound(), 3); near(level(), a, 1.5, 'after six seconds')
  d.cc(1, 127); assert.equal(told().filter(t => t.feed > 0.6).length, 3, 'the wheel reaches all three'); d.cc(1, 0)
  d.down(50); d.down(57); d.run(3); assert.equal(sound(), 2, 'the first key of a new grip ends the old one'); d.up(50).up(57); d.run(1); assert.equal(sound(), 2)
  d.cc(64, 127); d.down(65).up(65); d.cc(64, 0); d.run(2); d.run(2); assert.equal(sound(), 3, 'with the pedal down it is added'); d.down(65).up(65); d.run(3); assert.equal(sound(), 1, 'without it a new grip begins')
  d.set('ambient', 3); d.run(1); assert.equal(sound(), 1, 'a preset leaves Hold alone'); assert.equal(d.params.hold.value, 1); d.set('hold', 0); d.set('release', 0.1); d.set('space', 0); d.run(3); assert.equal(sound(), 0, 'Hold off'); assert.equal(top(d.run(0.1)), 0)
  // Switching it on catches what is down, and everything that ends all notes ends these too.
  d.set('hold', 1); d.down(48).up(48); d.run(1); assert.equal(sound(), 1); d.cc(123, 0); d.run(3); assert.equal(sound(), 0, 'all notes off'); d.down(48); d.run(0.2); d.cc(120, 0); d.run(3); assert.equal(sound(), 0, 'all sound off while a key is down'); d.set('hold', 0); d.down(48); d.run(0.2); d.set('hold', 1); d.up(48); d.run(2); assert.equal(sound(), 1); d.power(0); d.run(3); assert.equal(sound(), 0, 'switched off'); d.power(1); d.down(48).up(48); d.run(2); assert.equal(sound(), 1); assert.deepEqual(d.errors(), [])
})
test('Mono is the drone it was: one voice, another key moves it there within Glide, and the key still down takes over again', () => {
  const d = rig({ ...still, stack: 0, mode: 1, hold: 1, glide: 1, release: 0.1 }), f = y => exact(y, 1.41 * C2, 48000, 0.0005, 0.05); d.down(48); d.run(0.5); d.up(48); d.run(0.5); assert.equal(d.playing, 1); d.down(60); d.up(60); d.run(0.1); near(cents(f(d.run(0.06)[0]), C2 * 2 ** (1 - Math.exp(-3 * 0.13))), 0, 40, 'on the way'); d.run(2); near(cents(exact(d.run(0.7)[0], 2 * C2), 2 * C2), 0, 3); assert.equal(d.playing, 1)
  d.set('hold', 0); d.run(4); assert.equal(d.playing, 0); d.down(48); d.run(0.2); d.down(60); d.run(2.5); near(cents(exact(d.run(0.7)[0], 2 * C2), 2 * C2), 0, 3); d.up(60); d.run(2.5); near(cents(exact(d.run(0.7)[0], C2), C2), 0, 3, 'back to the key still held')
})
test('sixteen voices, the seventeenth key takes one, but never the lowest, and rest is silent and free', () => {
  const d = rig({ release: 0.05, space: 0, attack: 0.02 }), was = d.ran; assert.equal(d.poly.voices.length, 16); assert.equal(d.playing, 0); assert.equal(top(d.run(1)), 0); assert.equal(d.ran, was, 'silent voices cost nothing')
  for (let k = 0; k < 17; k++) { d.down(40 + k); d.run(0.01) } d.run(0.3); assert.equal(d.playing, 16); assert.ok(d.keys.some(v => v.pitch === 40) && d.keys.some(v => v.pitch === 56)); for (let k = 0; k < 17; k++) d.up(40 + k); d.run(4); assert.equal(d.playing, 0); assert.equal(top(d.run(0.1)), 0)
})
test('every preset is reached from its menu, sounds, stays within 3 dB of the others and below full scale with ten hard notes and all fingers down', () => {
  const all = presetsOf('hollow_m'), rows = [], tops = []; assert.ok(all.length >= 25); assert.equal(new Set(all.map(p => p.name)).size, all.length); for (const g of MENUS) assert.ok(all.filter(p => p.group === g).length >= 5, g)
  for (const p of [null, ...all]) {
    const d = rig(), one = ['Mono', 'Legato'].includes(p?.values.mode); if (p) d.set(p.group, p.place); d.run(0.1)
    if (p) for (const [k, v] of Object.entries(p.values)) { const c = d.params[k]; assert.equal(c.value, c.spec.parameter_enum ? c.spec.parameter_enum.indexOf(v) : v, `${p.name}: ${k}`) }
    if (p?.values.rest !== undefined) d.press(90); for (const k of one ? [36] : [36, 48]) d.down(k, 92); const y = d.run(7); let l = -99; for (let i = 0; i + 19200 <= y[0].length; i += 9600) l = Math.max(l, loudness(y.map(c => c.subarray(i, i + 19200)))); rows.push([p?.name ?? 'as it opens', l, one])
    d.press(127).cc(74, 127).cc(1, 127); for (const k of TEN) d.down(k, 127); const z = d.run(0.6); assert.ok(M.finite(...z)); tops.push(M.db(top(z))); below(tops.at(-1), -0.17, rows.at(-1)[0]); assert.deepEqual(d.errors(), [])
  }
  const l = rows.map(r => r[1]); below(Math.max(...l) - Math.min(...l), 5.5); for (const one of [true, false]) { const x = rows.filter(r => r[2] === one).map(r => r[1]); below(Math.max(...x) - Math.min(...x), 3, one ? 'one voice' : 'two keys') }
  console.log(`# ${all.length} presets, loudest 0.4 s at ${Math.min(...l).toFixed(1)} to ${Math.max(...l).toFixed(1)} LUFS; ten notes at 127 with all fingers down peak at up to ${Math.max(...tops).toFixed(2)} dBFS`)
})
test('a full press never makes a chord quieter, as it opens and in every preset', () => {
  const all = pressed('hollow_m', 1.5); for (const [name, x] of all) assert.ok(x > -1, `${name}: ${x} LU`); console.log(`# a full press adds ${all[0][1].toFixed(1)} LU as it opens, ${Math.min(...all.map(x => x[1])).toFixed(1)} at least, ${Math.max(...all.map(x => x[1]).filter(isFinite)).toFixed(1)} at most`)
})
test('no knob position passes full scale or gets stuck: 16 random settings, mostly at their ends, 24 notes at 127, all fingers down', () => {
  let s = 7; const rnd = () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296, spec = new Rig('hollow_m').params; let most = 0
  for (let i = 0; i < 16; i++) {
    const set = {}; for (const [id, c] of Object.entries(spec)) if (!MENUS.includes(id)) { const lo = c.spec.parameter_mmin ?? 0, hi = c.spec.parameter_enum ? c.spec.parameter_enum.length - 1 : c.spec.parameter_mmax; set[id] = rnd() < 0.4 ? lo : rnd() < 0.7 ? hi : lo + (hi - lo) * rnd(); if (c.spec.parameter_enum || c.spec.parameter_type === 1) set[id] = Math.round(set[id]) }
    const d = rig({ ...set, release: 0.05, attack: 0.01, space: Math.min(set.space, 40) }); d.press(127).cc(74, rnd() < 0.5 ? 127 : 0).cc(1, 127).bend(rnd() < 0.5 ? 2 : -2); for (let k = 0; k < 24; k++) d.down(24 + 4 * k, 127); const y = d.run(0.5); assert.ok(M.finite(...y)); most = Math.max(most, top(y)); d.cc(120, 0); d.run(6); assert.equal(d.playing, 0, `setting ${i}`); assert.equal(top(d.run(0.05)), 0); assert.deepEqual(d.errors(), [])
  }
  below(most, 0.98); console.log(`# highest peak ${M.db(most).toFixed(2)} dBFS`)
})
test('a finger arrives in time: bend within 6 ms, everything else within 15 ms, and letting go fast or slowly changes nothing', () => {
  const r = reach('hollow_m', { ...still, stack: 0, attack: 0.02, tone: 8000 }, 5); near(r.bend, 6, 1, 'bend'); near(r.level, 12, 3, 'Level'); near(r.last, 2, 0.01); console.log(`# bend arrives after ${r.bend.toFixed(1)} ms, Level after ${r.level.toFixed(0)} ms`)
  const end = v => { const d = rig({ release: 0.3 }); d.down(57, 100, 1); d.run(0.1); d.up(57, 1, v); return d.run(0.2)[0] }; same(end(127), end(1), 'release velocity')
})
test('no finger clicks', () => {
  const calm = { ...still, stack: 0, tone: 900, attack: 0.03, slide_amt: 100, press_amt: 100 }, rows = {}
  for (const [name, p, act] of [['Cross', { press_to: 2 }, d => d.press(80)], ['Tone', { tone: 300 }, d => d.cc(74, 127)], ['Feed', { press_to: 4, space: 40, cross: 10 }, d => d.press(90)], ['Level', { press_to: 5 }, d => d.press(127)], ['Drift', { press_to: 6 }, d => d.press(127)], ['Detune', { press_to: 7 }, d => d.press(127)], ['strip', {}, d => d.bend(2)]]) {
    let worst = 0; for (const at of [0.5, 0.5031, 0.5063]) { const d = rig({ ...calm, ...p }); d.down(48, 110); d.run(at); const x = d.run(0.1)[0]; act(d); const y = d.run(0.1)[0]; d.run(0.2); const z = d.run(0.6)[0]; worst = Math.max(worst, M.seam(x, y) / Math.max(M.maxStep(x), M.maxStep(z))) } rows[name] = worst; below(worst, 1.5, name)
  }
  console.log('# largest step against the steady sound:', Object.entries(rows).map(([k, v]) => `${k} ${v.toFixed(2)}`).join(', '))
})
test('load: one note costs a third of what it did', () => {
  const v = everySample(code, operations, c => /ready/.test(c) ? 0 : /abs\(\)/.test(c) ? 1 : null), b = everySample(bus, operations); below(v.dear, 3, 'sines, powers and the like for each sample'); below(v.plain, 460); below(b.plain, 60)
  console.log(`# for each sample: voice ${v.plain.toFixed(0)} simple operations, ${v.divide.toFixed(1)} divisions or roots, ${v.dear.toFixed(2)} dear ones; bus ${b.plain.toFixed(0)}`)
})
test('the display follows the finger on the latest note and counts what sounds', () => { const d = rig({ hold: 1 }), a = d.hero.paint(); assert.match(a, /held/); d.down(60).down(64); d.run(0.1); assert.match(d.hero.paint(), /2 notes, held/); const b = d.hero.paint(); d.press(127); d.run(0.1); assert.notEqual(d.hero.paint(), b)
  const e = rig(); e.down(48, 100, 1).down(60, 100, 2).press(20, 1).press(127, 2); e.run(0.1)
  const pins = e.hero.g.V, [first, latest] = e.keys
  assert.equal(pins.all[0], 2); assert.equal(pins.all[1], latest.i)
  for (const [key, pressure] of [[first, 20], [latest, 127]]) {
    const pin = pins[`v${key.i}`]
    assert.equal(pin[0], key.pitch + 1)
    near(pin[2], 0.5 * pressure / 127, 1e-6, `Cross on key ${key.pitch}`)
  }
})
test('every gesture is heard as it opens, press grows along the whole pad and does not stand at its end too soon', () => {
  const r = gestures(() => rig()); console.log('#', say(r)); assert.ok(r.press.colour > 6 && r.press.colour < 12 && r.half.colour > 3 && r.half.colour < 0.75 * r.press.colour && r.up.colour > 3 && r.down.colour > 3 && r.wheel.colour > 3, say(r)); for (const g of ['press', 'up', 'down', 'wheel']) assert.ok(r[g].level > -3 && r[g].level < 6, `${g}: ${r[g].level} LU`)
  // The whole dial of the amount does something, and so does the last quarter of the pad.
  const to = (amt, x) => { const d = rig({ press_amt: amt, attack: 0.02 }); d.down(48, 100, 1); d.press(x, 1); return d.keys[0].told.snarl }; near(to(100, 127), 1, 1e-9); near(to(100, 96) / to(100, 127), 96 / 127, 0.02)
})
test('in every preset press, slide up, slide down and wheel are heard, and no two presets sound alike', () => {
  const rows = bank(presetsOf('hollow_m'), p => () => { const d = rig(); d.set(p.group, p.place); d.run(0.1); return d }, p => ['Mono', 'Legato'].includes(p.values.mode) ? [p.group === 'bands' ? 67 : 36] : [55, 60, 64, 71]); assert.deepEqual(dull(rows), [])
  const least = g => Math.min(...rows.map(r => Math.max(r[g].colour, Math.abs(r[g].level)))).toFixed(1); console.log(`# the weakest of ${rows.length} presets: press ${least('press')} dB, slide up ${least('up')}, down ${least('down')}, wheel ${least('wheel')}; the two most alike are ${Math.min(...rows.map(r => r.near[1])).toFixed(1)} dB apart`)
})
test('a limiter turns ten hard keys down instead of bending them', () => {
  // The same chord 24 dB quieter shows what it would be without a limit. What differs apart from the level is distortion.
  const go = level => { const d = rig({ ...still, stack: 0, level, touch: 0 }); [36, 43, 48, 52, 55, 60, 64, 67, 72, 76].forEach((k, i) => d.down(k, 127, i + 1)); d.run(1); return d.run(1)[0] }, soft = go(-12), hard = go(12), peak = M.peak(hard), e = i => { const a = hard.subarray(i, i + 480), b = soft.subarray(i, i + 480), g = a.reduce((t, x, j) => t + x * b[j], 0) / b.reduce((t, x) => t + x * x, 0); return M.rms(a.map((x, j) => x - g * b[j])) / M.rms(a) }
  const off = M.db(M.mean(Array.from({ length: 90 }, (_, i) => e(480 * i)))); below(peak, 0.98); assert.ok(peak > 0.6, `${peak}`); below(off, -30, 'distortion'); console.log(`# ten keys with Output at +12 dB: peak ${M.db(peak).toFixed(1)} dBFS, ${off.toFixed(0)} dB of distortion`)
})
test('a key that goes down and up in one instant still sounds, as loud as one of 20 ms', () => {
  const go = (wait, v) => {
    const d = rig({ attack: 0.005, release: 0.1, space: 0 }); d.down(60, v, 1)
    const attack = wait ? d.run(0.02) : null
    d.up(60, 1); const tail = d.run(wait ? 0.48 : 0.5)
    assert.equal(d.playing, 1); d.run(3); assert.equal(d.playing, 0)
    return wait ? tail.map((channel, i) => M.concat(attack[i], channel)) : tail
  }
  for (const v of [30, 100]) {
    const tap = go(false, v), held = go(true, v)
    assert.ok(top(tap) > 0.01)
    for (const c of [0, 1]) same(tap[c], held[c], `velocity ${v}, channel ${c}`)
  }
  const d = rig({ attack: 0.005 }); d.down(60, 100, 1).up(60, 1).down(60, 100, 1); d.run(0.3); assert.equal(d.keys.length, 1); assert.ok(top(d.run(0.1)) > 0.05)
})
test('it speaks at once: as it opens a key is within 3 dB of its level after a fifth of a second', () => { const d = rig({ drift: 0, space: 0 }); d.down(48, 100, 1); const y = d.run(1.5)[0]; assert.ok(M.db(M.rms(y, 7200, 12000) / M.rms(y, 48000, 72000)) > -3) })
test('whatever a finger is led to, the display moves, and not only for the newest note', () => {
  for (const [name, set, act] of [['press', {}, d => d.press(90, 1)], ['slide', {}, d => d.cc(74, 100, 1)], ['side', {}, d => d.bend(1, 1)], ['strip', {}, d => d.bend(1)], ['wheel', {}, d => d.cc(1, 90)], ...['Pitch', 'Cross', 'Tone', 'Feed', 'Level', 'Drift', 'Detune'].map((g, i) => [g, { press_to: i + 1, press_amt: 100 }, d => d.press(110, 1)])]) {
    const d = rig(set); d.cc(74, 64, 1).cc(74, 64, 2).down(48, 100, 1).down(60, 100, 2); d.run(0.1); const still = d.hero.paint(); act(d); d.run(0.1); assert.notEqual(d.hero.paint(), still, `${name} on the older of two notes`) }
  const d = rig(), empty = d.hero.paint(); for (let i = 0; i < 16; i++) d.down(24 + 6 * i, 100, 1 + i % 15); d.press(127, 3).cc(1, 127); d.run(0.1); assert.match(d.hero.paint(), /16 notes/); for (let i = 0; i < 16; i++) d.up(24 + 6 * i, 1 + i % 15); d.cc(1, 0); d.run(0.1); assert.equal(d.hero.paint(), empty); assert.deepEqual(d.errors(), [])
})
test('Live is told that the device takes MPE', () => { assert.equal(open('hollow_m').doc.patcher.is_mpe, 1) })
