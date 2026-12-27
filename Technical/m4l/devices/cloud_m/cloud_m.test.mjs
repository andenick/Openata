import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('cloud_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
// An even stream of plain grains: the output is then the input, late by 12 ms + Position + Grain Size.
const plain = { position: 100, grain: 100, density: 4, spray: 0, octaves: 0, reverse: 0, spread: 0, low_cut: 20, high_cut: 20000, dry_wet: 100 }
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { ...plain, ...p } })
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence, SR = 48000
/** Share of the energy near each frequency, out of the sum over all of them. */
const share = (y, list, from) => { const e = list.map(hz => { let s = 0; for (let d = -9; d <= 9; d += 3) s += M.tone(y, hz + d, { from }).amp ** 2; return s }), t = e.reduce((a, b) => a + b); return e.map(v => v / t) }
/** Strongest frequency between lo and hi. */
const loudest = (y, lo, hi, from) => { let best = 0, at = 0; for (let f = lo; f <= hi; f += 0.5) { const a = M.tone(y, f, { from }).amp; if (a > best) { best = a; at = f } } return at }

test('mix 0 is the input, untouched', () => {
  const x = M.noise(9600, { amp: 0.5 }), y = make({ dry_wet: 0, spray: 300 }).process([x, x], 9600)
  y.slice(0, 2).forEach(c => c.forEach((v, i) => near(v, x[i], 1e-12)))
})
test('plain grains add up to the input again, late by 12 ms + Position + Grain Size, at every sample rate', () => {
  for (const [sr, position, grain] of [[44100, 100, 100], [48000, 100, 100], [48000, 400, 60], [96000, 100, 100]]) {
    const n = sr * 2, x = M.noise(n, { amp: 0.3 }), y = make({ position, grain }, sr).process([x, x])[0], late = Math.round((12 + position + grain) * sr / 1000)
    const match = d => { let s = 0; for (let i = n - 9000; i < n; i++) s += y[i] * x[i - d]; return s / 9000 / M.rms(y, n - 9000) / M.rms(x, n - 9000 - d, n - d) }
    assert.ok(Math.max(match(late - 1), match(late), match(late + 1)) > 0.95, `${sr}: ${match(late)}`); assert.ok(Math.abs(match(late + 40)) < 0.1)
  }
  const n = SR * 2, y = make().process([M.sine(1000, n, { amp: 0.5 }), S(n)])[0]; near(M.db(M.tone(y, 1000, { from: SR }).amp / 0.5), 0, 0.05); near(M.db(M.tone(y, 1040, { from: SR }).amp / 0.5), -80, 12, 'sideband at the grain rate, 40 Hz')
})
test('Pitch transposes by equal-tempered semitones', () => {
  for (const [transpose, hz] of [[-12, 220], [7, 440 * 2 ** (7 / 12)], [12, 880], [24, 1760]]) { const n = SR * 3, y = make({ transpose, grain: 400 }).process([M.sine(440, n, { amp: 0.4 }), S(n)])[0]; near(loudest(y, hz * 0.97, hz * 1.03, SR), hz, 2.6, `${transpose} st`); assert.ok(share(y, [440, hz], SR)[1] > 0.99) }
})
test('Octaves is the chance of a grain one octave up or down', () => {
  const n = SR * 10, run = octaves => share(make({ octaves, spray: 200 }).process([M.sine(440, n, { amp: 0.4 }), S(n)])[0], [220, 440, 880], SR)
  assert.ok(run(0)[1] > 0.99); assert.ok(run(100)[1] < 0.02); const [d, m, u] = run(50); near(m, 0.5, 0.15); near(d, 0.25, 0.12); near(u, 0.25, 0.12)
})
test('Density sets how many grains sound, Grain Size how long they last', () => {
  // A constant input shows the window of each grain. Density 0.5: grain, equal gap, grain. The low cut hides DC, so use a 2 kHz tone.
  for (const [grain, density] of [[100, 0.5], [40, 0.5], [100, 0.8]]) {
    const n = SR * 2, y = make({ grain, density }).process([M.sine(2000, n, { amp: 0.5 }), S(n)])[0]; let on = 0; const starts = []
    for (let a = SR, was = false; a + 24 < n; a += 24) { const now = M.peak(y, a, a + 24) > 1e-3; on += now; if (now && !was) starts.push(a); was = now }
    near(on / ((n - SR) / 24), density, 0.06, 'share of time'); near((starts.at(-1) - starts[1]) / (starts.length - 2) / 48, grain / density, 1, 'ms between grains')
  }
})
test('the level stays within 2 dB from Density 1 to 8', () => {
  const n = SR * 6, x = M.noise(n, { amp: 0.2 }), l = [1, 2, 3, 5, 8].map(density => M.db(M.rms(make({ density, spray: 1000 }).process([x, x])[0], SR * 2) / 0.1155)); assert.ok(Math.max(...l) - Math.min(...l) < 2 && Math.abs(l[3]) < 2, l.join(' '))
})
test('Spray scatters grains over its time and no further', () => {
  const n = SR * 1.6, x = S(n); for (let i = 0; i < 48; i++) x[SR / 2 + i] = Math.sin(i * Math.PI / 6)
  const span = spray => { let a = Infinity, b = 0; for (const seed of [1, 2, 3, 4]) make({ spray, density: 8, position: 0, grain: 40, seed }).process([x, x])[0].forEach((v, i) => { if (Math.abs(v) > 0.01) { a = Math.min(a, i); b = Math.max(b, i) } }); return [(a - SR / 2) / 48, (b - SR / 2) / 48] }
  const [a, b] = span(0), [c, d] = span(1000); near(a, 52, 1); near(b, 53, 2); assert.ok(c >= 51 && c < 250 && d <= 1054 && d > 850, `${c} to ${d} ms`)
})
test('Reverse is the chance of a grain running backwards', () => {
  // Slowly rising, quickly falling: forwards most steps go up, backwards most go down.
  const n = SR * 6, x = Float64Array.from({ length: n }, (_, i) => 0.4 * ((i % 480) / 240 - 1)), up = reverse => { const y = make({ reverse, density: 1, grain: 200 }).process([x, x])[0]; let u = 0, c = 0; for (let i = SR; i < n; i++) if (Math.abs(y[i]) > 0.05) { c++; u += y[i] > y[i - 1] } return u / c }
  assert.ok(up(0) > 0.8, `forward ${up(0)}`); assert.ok(up(100) < 0.2, `backward ${up(100)}`); near(up(50), 0.5, 0.2)
})
test('Spread moves grains between the sides and leaves the middle alone at 0', () => {
  const n = SR * 6, x = M.noise(n, { amp: 0.3 }), diff = spread => { const [l, r] = make({ spread, spray: 100 }).process([x, x]); return M.rms(l.map((v, i) => v - r[i]), SR) / M.rms(l, SR) }; near(diff(0), 0, 1e-12); assert.ok(diff(100) > 0.5 && diff(50) < diff(100))
})
test('Freeze holds the sound: the level lasts and nothing new gets in', () => {
  const d = make({ spray: 300, density: 6 }), x = M.sine(440, SR * 2, { amp: 0.4 }); d.process([x, x]); d.set('freeze', 1); const hot = M.sine(2000, SR, { amp: 0.8 }), part = () => d.process([hot, hot])[0]
  part(); const a = part(); let b; for (let i = 0; i < 10; i++) b = part(); near(M.db(M.rms(b) / M.rms(a)), 0, 3); assert.ok(share(b, [440, 2000], 0)[0] > 0.999); assert.ok(M.rms(b) > 0.1)
  d.set('freeze', 0); part(); part(); const c = part(); assert.ok(share(c, [440, 2000], 0)[1] > 0.99, 'and lets go')
})
test('Position moves through the held sound', () => {
  const d = make({ position: 0, spray: 60 }), notes = M.concat(M.sine(300, SR, { amp: 0.4 }), M.sine(700, SR, { amp: 0.4 })); d.process([notes, notes]); d.set('freeze', 1); const heard = p => { d.set('position', p); d.process([S(SR), S(SR)]); return share(d.process([S(SR), S(SR)])[0], [300, 700], 0) }
  assert.ok(heard(300)[1] > 0.99); assert.ok(heard(1300)[0] > 0.99); assert.ok(heard(100)[1] > 0.99)
})
test('freezing, letting go and every jump of a control make no click', () => {
  // The jump comes at the crest of the wave, where a click would be largest.
  const n = SR / 2, wave = M.sine(200, 4 * n + 60, { amp: 0.4 }), a = wave.subarray(0, 2 * n + 60), b = wave.subarray(2 * n + 60, 3 * n + 60), c = wave.subarray(3 * n + 60), limit = 0.4 * 2 * Math.PI * 200 / SR
  for (const [k, v] of [['freeze', 1], ['position', 1500], ['grain', 25], ['density', 0.5], ['spray', 900], ['reverse', 100], ['spread', 100], ['low_cut', 1500], ['high_cut', 600], ['level', -12], ['dry_wet', 60]]) {
    const d = make({ spray: 20 }); const y = [...d.process([a, a])[0].subarray(n)]; d.set(k, v); y.push(...d.process([b, b])[0]); d.set(k, { ...plain, freeze: 0, level: 0 }[k]); y.push(...d.process([c, c])[0]); const s = M.maxStep(y); assert.ok(s < 2.2 * limit, `${k}: step ${s}, the tone alone ${limit}`)
  }
})
test('the joint on the tape between two recordings makes no click', () => {
  const n = SR / 2, x = M.sine(200, n, { amp: 0.4 }), late = M.sine(200, n, { amp: 0.4, phase: 0.25 }), d = make({ position: 0, grain: 40 })
  d.process([x, x]); d.set('freeze', 1); d.process([S(n), S(n)]); d.set('freeze', 0); assert.ok(M.maxStep(d.process([late, late])[0]) < 0.02, 'the input itself jumps by 0.4 there')
})
test('fast grains read a softened copy, so high notes fold less', () => {
  // 15 kHz an octave up is 30 kHz, which folds to 18 kHz. The two filters take 25 dB off the tone first.
  const n = SR * 2, y = make({ transpose: 12 }).process([M.sine(15000, n, { amp: 0.5 }), S(n)])[0]; assert.ok(M.db(M.rms(y, SR) / 0.35) < -20, `${M.db(M.rms(y, SR) / 0.35)}`)
  const z = make({ transpose: 12, spray: 300 }).process([M.sine(3000, n, { amp: 0.5 }), S(n)])[0]; near(M.db(M.rms(z, SR) / 0.35), 0, 2.5)
})
test('cuts are 3 dB down at their frequency', () => {
  const n = SR * 2, at = (hz, p) => { const y = q => M.tone(make(q).process([M.sine(hz, n, { amp: 0.3 }), S(n)])[0], hz, { from: SR }).amp; return M.db(y(p) / y({})) }; near(at(500, { low_cut: 500 }), -3, 0.3); near(at(2000, { high_cut: 2000 }), -3, 0.6)
})
test('the same Seed scatters the same way, another one does not', () => {
  const n = SR, x = M.noise(n), run = seed => { const d = make({ seed, spray: 500 }); d.process([x, x]); return d.process([x, x])[0] }, a = run(3), b = run(3), c = run(4); a.forEach((v, i) => assert.equal(v, b[i])); assert.ok(M.rms(a.map((v, i) => v - c[i])) > 0.5 * M.rms(a))
})
test('no DC', () => { const n = SR * 4, x = M.noise(n).map(v => 0.4 + 0.2 * v), y = make({ low_cut: 120, spray: 200 }).process([x, x])[0]; near(M.mean(y, SR), 0, 1e-3) })
test('every extreme stays finite and bounded', () => { const r = M.extremes(p => compile(code, { params: p }), { limit: 25, seconds: 0.15, corners: 10 }); assert.deepEqual(r.fail, []); assert.ok(r.worst < 25, `worst ${r.worst}`) })
test('the cloud ends when the input ends', () => { const n = SR * 6, y = compile(code, {}).process([M.concat(M.noise(SR), S(n - SR)), S(n)])[0]; assert.ok(M.peak(y, SR * 3) < 1e-6); assert.ok(M.rms(y, SR * 0.6, SR) > 0.05) })
test('a NaN or infinite sample at the input does not outlive itself', () => {
  for (const bad of [NaN, Infinity]) { const x = M.noise(SR, { amp: 0.3 }), d = make({ dry_wet: 50 }); x[100] = bad; d.process([x, x]); const y = d.process([S(SR).fill(0.1), S(SR)]); assert.ok(M.finite(y[0], y[1]), `after ${bad}`) }
})
test('the whole patch: controls reach the sound, meters reach the display', () => {
  const p = new Patch('cloud_m'), x = M.sine(500, SR, { amp: 0.5 }), a = p.hero.paint(); p.set('Pitch st', 7); assert.match(p.hero.paint(), /\+7 st/); assert.notEqual(p.hero.paint(), a)
  p.process([x, x]); assert.ok(p.hero.g.M.level > 0.05); near(p.hero.g.M.input, 0.5, 0.03); p.set('Freeze', 1); assert.match(p.hero.paint(), /held/); p.process([S(SR), S(SR)]); assert.ok(M.rms(p.process([S(SR), S(SR)])[0]) > 0.05)
})
