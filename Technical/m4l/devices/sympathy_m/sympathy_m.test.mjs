import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('sympathy_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const plain = { dry_wet: 100, pluck: 0, strings: 12, spread: 0, register: 1, spacing: 2, decay: 3, bright: 60 }
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { ...plain, ...p } })
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence, SR = 48000, hertz = midi => 440 * 2 ** ((midi - 69) / 12)
/** The ringing after a click, one side. The click itself does not reach the wet output. */
const ring = (p, sr = SR, s = 3) => { const n = Math.round(sr * s); return make(p, sr).process([M.impulse(n, 0.5), M.impulse(n, 0.5)], n)[0] }
/** Exact frequency near hz, from the phase it gains between two windows. */
function exact(y, hz, sr) {
  const len = Math.round(sr * 0.5), gap = Math.round(sr * 0.05), at = from => M.tone(y, hz, { sr, from, to: from + len }).phase, turn = x => x - Math.round(x)
  return hz + turn((at(4800 + gap) - at(4800)) / 2 / Math.PI - hz * gap / sr) / (gap / sr)
}
const cents = (a, b) => 1200 * Math.log2(a / b)

test('mix 0 is the input, untouched', () => { const x = M.noise(9600, { amp: 0.5 }), y = make({ dry_wet: 0 }).process([x, x], 9600); y.slice(0, 2).forEach(c => c.forEach((v, i) => near(v, x[i], 1e-12))) })
test('a string is in tune within 1 cent, whatever Bright and the sample rate', () => {
  for (const [sr, register, root, bright] of [[48000, 0, 0, 60], [48000, 1, 9, 60], [48000, 2, 4, 0], [48000, 4, 11, 20], [48000, 4, 0, 100], [44100, 3, 7, 60], [96000, 3, 7, 60]]) {
    const f = hertz(24 + 12 * register + root); near(cents(exact(ring({ strings: 1, register, root, bright }, sr, 1), f, sr), f), 0, 1, `${f.toFixed(1)} Hz, Bright ${bright}, ${sr}`)
  }
})
test('Fine Tune shifts in cents', () => { const f = hertz(60); near(cents(exact(ring({ strings: 1, register: 3, tune: 37 }, SR, 1), f, SR), f), 37, 1) })
test('the strings are the notes of the scale, Spacing steps apart', () => {
  const scales = [[0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 9, 10], [0, 2, 4, 5, 7, 9, 10], [0, 2, 4, 6, 7, 9, 11], [0, 1, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 8, 11], [0, 2, 4, 7, 9], [0, 3, 5, 7, 10], [0, 2, 4, 6, 8, 10], [0, 7], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]]
  scales.forEach((s, key_scale) => { for (const [root, spacing] of [key_scale % 2 ? [5, 2] : [0, 1]]) {
    const want = new Set(Array.from({ length: 12 }, (_, i) => { const d = i * spacing; return 48 + root + s[d % s.length] + 12 * Math.floor(d / s.length) }).map(m => m > 103 ? m - 12 * Math.ceil((m - 103) / 12) : m))
    // Bright 0 leaves the fundamentals. A string is there if its note stands out against the notes that no string has.
    const y = ring({ key_scale, root, spacing, register: 2, bright: 0, decay: 3 }, SR, 0.8), level = m => M.tone(y, hertz(m), { from: 9600 }).amp, there = [...want].map(level), miss = []
    for (let m = 48 + root; m < Math.max(...want); m++) if (!want.has(m) && ![12, 19, 24, 28, 31].some(o => want.has(m - o))) miss.push(level(m))
    assert.ok(Math.min(...there) > 3 * Math.max(0, ...miss), `scale ${key_scale} root ${root} spacing ${spacing}: weakest string ${Math.min(...there)}, strongest stranger ${Math.max(0, ...miss)}`)
  } })
})
test('Strings sets how many ring', () => { const y = ring({ strings: 3, key_scale: 11, spacing: 1, bright: 0, register: 2 }, SR, 1), a = m => M.tone(y, hertz(m), { from: 9600 }).amp; assert.ok(Math.min(a(48), a(49), a(50)) > 5 * a(51), [48, 49, 50, 51].map(a).join(' ')) })
test('Decay is the time to fall 60 dB at the pitch of the string', () => {
  for (const [decay, register, bright, sr] of [[1, 1, 60, 48000], [3, 1, 60, 48000], [3, 3, 0, 48000], [3, 4, 0, 48000], [8, 3, 60, 48000], [3, 3, 60, 96000]]) { const f = hertz(24 + 12 * register), y = ring({ strings: 1, decay, register, bright }, sr, 2), at = s => M.tone(y, f, { sr, from: Math.round(s * sr), to: Math.round((s + 0.3) * sr) }).amp; near(-60 / M.db(at(1.2) / at(0.2)) / decay, 1, 0.03, `${decay} s, ${f} Hz`) }
})
test('Bright sets how long the overtones last', () => {
  const f = hertz(48), life = bright => { const y = ring({ strings: 1, decay: 3, register: 2, bright }, SR, 1.2), at = s => M.tone(y, 10 * f, { from: Math.round(s * SR), to: Math.round((s + 0.2) * SR) }).amp; return -60 * 0.4 / M.db(at(0.5) / at(0.1)) }
  // At 100 all overtones decay alike, apart from the small loss of the interpolated delay. At 60 the shelf shortens far overtones 40^0.4 = 4.4 times; the 10th is on its slope, 1 + 3.4 * 100 / 164 = 3.1 times.
  const [a, b, c] = [100, 60, 20].map(life); assert.ok(a > 2.4 && a < 3.1, `100: ${a}`); assert.ok(Math.abs(b - 3 / 3.1) < 0.15, `60: ${b}`); assert.ok(c < 0.4 * b, `20: ${c}`)
})
test('a held note in the scale rings louder than one outside', () => {
  const n = SR * 2, level = m => { const x = M.sine(hertz(m), n, { amp: 0.1 }), y = make().process([x, x])[0]; return M.db(M.rms(y, SR) / M.rms(x)) }; assert.ok(level(60) > level(61) + 12, `${level(60)} ${level(61)}`); assert.ok(level(60) > -6 && level(60) < 12, `${level(60)}`)
})
test('Pluck lets attacks through and keeps held notes out', () => {
  const n = SR * 3, x = M.sine(hertz(60), n, { amp: 0.3 }), held = pluck => M.rms(make({ pluck }).process([x, x])[0], SR * 2), hit = pluck => M.rms(ring({ pluck }, SR, 1), 2400)
  assert.ok(M.db(held(100) / held(0)) < -20, `held ${M.db(held(100) / held(0))}`); near(M.db(hit(100) / hit(0)), 0, 3, 'click')
})
test('Spread places strings on both sides and keeps the sum', () => {
  const x = M.noise(SR, { amp: 0.02 }), [l, r] = make({ spread: 100 }).process([x, x]), [c, d] = make({ spread: 0 }).process([x, x]); assert.deepEqual(c, d); assert.ok(M.rms(l.map((v, i) => v - r[i])) > 0.5 * M.rms(l)); assert.ok(M.rms(l.map((v, i) => v + r[i] - 2 * c[i])) < 0.02 * M.rms(c))
})
test('loud input is held by the curve, quiet input stays clean', () => {
  const n = SR * 3, run = amp => { const x = M.sine(hertz(60), n, { amp }); return make({ bright: 0 }).process([x, x])[0] }; assert.ok(M.peak(run(1)) <= 1.001); assert.ok(M.thd(run(0.02), hertz(60), { from: SR }) < 0.003)
})
test('turning Root glides, and no control clicks', () => {
  // A string that glides upwards is steep but smooth. A click is a break: it shows in the second difference, at its full height.
  const base = { ...plain, bright: 30 }, sharpest = y => { let m = 0; for (let i = 2; i < y.length; i++) m = Math.max(m, Math.abs(y[i] - 2 * y[i - 1] + y[i - 2])); return m }
  for (const [k, v] of [['root', 7], ['key_scale', 5], ['register', 3], ['spacing', 4], ['strings', 2], ['decay', 0.3], ['bright', 100], ['pluck', 100], ['spread', 100], ['tune', 50], ['dry_wet', 0], ['level', -20]]) {
    // Back and forth every 1111 samples, so that the jumps meet the wave at different heights.
    const d = compile(code, { params: base }), long = M.sine(hertz(60), SR * 1.5, { amp: 0.2 }), y = []; for (let i = 0; i < long.length; i += 1111) { if (i > SR) d.set(k, (i / 1111) % 2 ? v : { ...base, root: 0, key_scale: 0, tune: 0, level: 0 }[k]); const part = long.subarray(i, i + 1111); y.push(...d.process([part, part])[0]) }
    const s = sharpest(y.slice(SR)); assert.ok(s < 0.015, `${k}: a break of ${s}`)
  }
})
test('the strings fall silent', () => { const y = ring({ decay: 1 }, SR, 4); assert.ok(M.peak(y, SR * 3) < 1e-3 * M.peak(y)); assert.ok(M.peak(y, SR * 3.9) < 1e-6) })
test('no DC', () => { const n = SR * 4, x = new Float64Array(n).fill(0.5), y = make({ decay: 20 }).process([x, x])[0]; near(M.mean(y, SR * 3), 0, 1e-3) })
test('every extreme stays finite and bounded', () => { const r = M.extremes(p => compile(code, { params: p }), { limit: 9, seconds: 0.2, corners: 12 }); assert.deepEqual(r.fail, []); assert.ok(r.worst <= 8, `worst ${r.worst}`) })
test('a NaN or infinite sample at the input does not outlive itself', () => {
  for (const bad of [NaN, Infinity]) { const x = M.noise(4800, { amp: 0.3 }), d = make({ dry_wet: 50 }); x[100] = bad; d.process([x, x]); const y = d.process([S(4800).fill(0.1), S(4800)]); assert.ok(M.finite(y[0], y[1]), `after ${bad}`) }
})
test('the whole patch: controls reach the sound, every string has its meter', () => {
  const p = new Patch('sympathy_m'), a = p.hero.paint(); p.set('Root', 9); p.set('Scale', 8); assert.notEqual(p.hero.paint(), a); assert.match(p.hero.paint(), /A Minor Pent/)
  // C1 + A = midi 45. Its third string (spacing 2 in the minor pentatonic) is 45 + 10 = 55.
  const x = M.sine(hertz(45 + 5), SR * 2, { amp: 0.3 }), g = p.hero.g; p.process([x, x]); const m = Array.from({ length: 12 }, (_, i) => g.M[`s${i + 1}`]); assert.ok(m[1] === Math.max(...m) && m[1] > 0.05, m.map(v => v.toFixed(3)).join(' '))
})
