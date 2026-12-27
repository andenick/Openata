import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

const code = boxes(boxes(open('ember_m').doc.patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const plain = { character: 0, bias: 0, focus: 0, tone: 0, punch: 0, dry_wet: 100 }
const make = (p = {}, sr = 48000) => compile(code, { sr, params: { ...plain, ...p } })
const run = (p, x, sr = 48000) => make(p, sr).process([x, x], x.length)[0]
const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const S = M.silence, CURVES = ['Soft', 'Tape', 'Tube', 'Clip', 'Fold']
const f = [Math.tanh, x => x / Math.hypot(1, x), Math.tanh, x => Math.max(-1, Math.min(1, x)), Math.sin]
/** Loudness with the two filters of ITU-R BS.1770 at 48 kHz, without gating. */
function lufs(x, a = 0) {
  const bq = (x, [b0, b1, b2, a1, a2]) => { let p = 0, q = 0; return x.map(v => { const y = b0 * v + p; p = b1 * v - a1 * y + q; q = b2 * v - a2 * y; return y }) }
  return M.db(M.rms(bq(bq(x, [1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585]), [1, -2, 1, -1.99004745483398, 0.99007225036621]), a)) - 0.691
}
/** A made-up drum loop: kick, snare noise, hats. */
const drums = (n, amp = 0.5) => { const z = M.noise(n, { seed: 9 }); return Float64Array.from({ length: n }, (_, i) => { const k = i % 24000, s = (i + 24000) % 48000, h = i % 6000; return amp * (Math.exp(-k / 5000) * Math.sin(2 * Math.PI * (50 * k / 48000 + 1.5 * (1 - Math.exp(-k / 900)))) + (s < 12000 ? 0.4 * Math.exp(-s / 3000) * z[i] : 0) + 0.12 * Math.exp(-h / 500) * z[(i * 7) % n]) }) }

test('mix 0 and drive 0 are the input, untouched, 7 samples late as reported', () => {
  const x = M.noise(24000, { amp: 0.7 })
  for (const p of [{ dry_wet: 0, drive: 30, bias: 60 }, { drive: 0, bias: 60, focus: 50, tone: 70, punch: 100, character: 4 }]) run(p, x).forEach((v, i) => near(v, i < 7 ? 0 : x[i - 7], 1e-12))
  assert.equal(open('ember_m').doc.patcher.latency, 7)
})
test('loudness by ITU-R BS.1770 stays the same, whatever the curve, drive and material', () => {
  const n = 60000, set = { drums: drums(n), noise: M.noise(n, { amp: 0.4 }), bass: M.sine(60, n, { amp: 0.6 }) }; let worst = 0
  for (const [name, x] of Object.entries(set)) for (let character = 0; character < 5; character++) for (const drive of name === 'drums' ? [12, 36] : [36]) {
    const d = lufs(run({ character, drive, bias: 30, punch: 35 }, x), 24000) - lufs(x, 24000); worst = Math.max(worst, Math.abs(d)); near(d, 0, 1.4, `${name}, ${CURVES[character]}, drive ${drive}`)
  }
  console.log(`# largest loudness change ${worst.toFixed(2)} dB`)
})
test('turning Drive makes no jump in level, and the match is there from the first hit', () => {
  const x = M.sine(300, 96000, { amp: 0.3 }), y = run({ drive: 30 }, x); near(M.db(M.rms(y, 480, 2400) / M.rms(x, 480, 2400)), 0, 1, 'first 50 ms')
  const d = make({ drive: 6 }); d.process([x, x], 96000); d.set('drive', 36); const z = d.process([x, x], 96000)[0]; assert.ok(M.peak(z) < 0.45, `peak ${M.peak(z)}`)
})
test('each curve makes the harmonics that its formula predicts', () => {
  for (let c = 0; c < 5; c++) for (const bias of [0, 40]) {
    const drive = 12, amp = 0.5, k = 10 ** (drive / 20) - 1, b = bias / 100 + (c === 2 ? 0.45 : 0), n = 96000, ideal = M.sine(100, n, { amp: k * amp }).map(v => f[c](v + b))
    const focus = c === 1 ? -40 : 0                        // takes back the treble lean that belongs to Tape
    const y = run({ character: c, bias, drive, focus }, M.sine(100, n, { amp })), rel = (z, h) => M.tone(z, 100 * h, { from: 48000 }).amp / M.tone(z, 100, { from: 48000 }).amp
    for (const h of [2, 3, 4, 5]) near(rel(y, h), rel(ideal, h), 0.002, `${CURVES[c]}, bias ${bias}, harmonic ${h}`)
  }
})
test('low notes get the full curve at any drive, with no clean bass slipping past', () => {
  for (const hz of [40, 60, 200]) for (const drive of [12, 24, 36]) {
    const n = 96000, x = M.sine(hz, n, { amp: 0.5 }), y = run({ character: 3, drive }, x), ideal = M.sine(hz, n, { amp: (10 ** (drive / 20) - 1) * 0.5 }).map(f[3])
    const part = (z, h) => M.db(M.tone(z, hz * h, { from: 48000 }).amp / M.tone(z, hz, { from: 48000 }).amp)
    for (const h of [3, 5]) near(part(y, h), part(ideal, h), 0.3, `${hz} Hz, drive ${drive}, harmonic ${h}, dB`)
  }
})
test('bias makes even harmonics, and without it only Tube has them', () => {
  const x = M.sine(200, 96000, { amp: 0.4 }), second = p => { const y = run(p, x); return M.tone(y, 400, { from: 48000 }).amp / M.tone(y, 200, { from: 48000 }).amp }
  for (const c of [0, 1, 3, 4]) { assert.ok(second({ character: c, drive: 14 }) < 1e-4, CURVES[c]); assert.ok(second({ character: c, drive: 14, bias: 50 }) > 0.02, CURVES[c]) }
  assert.ok(second({ character: 2, drive: 14 }) > 0.03)
})
/** Gain at hz against 1 kHz for quiet sound. A pilot tone at 1 kHz holds the loudness match still. */
const tilt = (p, hz) => { const x = M.sine(hz, 48000, { amp: 0.0002 }).map((v, i) => v + 0.004 * Math.sin(2 * Math.PI * 1000 * i / 48000)), y = run({ drive: 9, ...p }, x); return M.db(M.tone(y, hz, { from: 24000 }).amp / M.tone(y, 1000, { from: 24000 }).amp * 20) }
test('focus leaves a clean sound flat and moves the drive to bass or treble', () => {
  for (const focus of [-100, 0, 100]) for (const hz of [50, 200, 5000, 10000, 15000]) near(tilt({ focus }, hz), 0, 0.35, `focus ${focus}, ${hz} Hz`)
  const dirt = (focus, hz) => M.thd(run({ focus, drive: 14 }, M.sine(hz, 96000, { amp: 0.2 })), hz, { from: 48000 })
  assert.ok(dirt(100, 80) < 0.1 * dirt(0, 80)); assert.ok(dirt(-100, 80) > 1.6 * dirt(0, 80)); assert.ok(dirt(100, 3000) > 1.4 * dirt(0, 3000)); assert.ok(dirt(-100, 3000) < 0.4 * dirt(0, 3000))
})
test('tone tilts by 6 dB each way about 1 kHz', () => {
  // b + (a - b) c / (1 - (1 - c) z^-1): a one-pole tilt with a = 1/2 for the bass and b = 2 for the treble, or the reverse.
  const c = 1 - Math.exp(-2 * Math.PI * 1000 / 48000), h = (a, b, hz) => { const w = 2 * Math.PI * hz / 48000, r = 1 - (1 - c) * Math.cos(w), i = (1 - c) * Math.sin(w), m = r * r + i * i; return M.db(Math.hypot(b + (a - b) * c * r / m, (a - b) * c * i / m)) }, u = 10 ** 0.3
  for (const [tone, a, b] of [[100, 1 / u, u], [-100, u, 1 / u]]) for (const hz of [60, 300, 4000, 12000]) near(tilt({ tone }, hz), h(a, b, hz) - h(a, b, 1000), 0.35, `tone ${tone}, ${hz} Hz`)
})
test('punch gives back the loud and soft of the input', () => {
  // A tone that steps between -6 and -18 dB every 250 ms. Heavy drive flattens the 12 dB step.
  const n = 48000 * 2, x = M.sine(500, n).map((v, i) => v * (i % 24000 < 12000 ? 0.5 : 0.125)), step = punch => { const y = run({ drive: 30, punch }, x); return M.db(M.rms(y, 55200, 59900) / M.rms(y, 67200, 71900)) }
  near(step(100), 12, 0.7); assert.ok(step(0) < 6, `${step(0)}`); assert.ok(step(50) > step(0) + 1 && step(50) < step(100) - 1)
})
test('aliasing: at least 20 dB below the bare curve, for a 5 kHz tone', () => {
  const n = 96000, hz = 5003, worst = y => { let a = 0; for (let h = 2; h <= 15; h++) { const w = h * hz % 48000, q = w > 24000 ? 48000 - w : w; if (h * hz > 24000 && q < 16000) a = Math.max(a, M.tone(y, q, { from: 48000 }).amp) } return M.db(a / M.tone(y, hz, { from: 48000 }).amp) }
  for (const [c, drive] of [[0, 14], [0, 24], [3, 24]]) {
    const x = M.sine(hz, n, { amp: 0.5 }), k = 10 ** (drive / 20) - 1, ours = worst(run({ character: c, drive }, x)), bare = worst(x.map(v => f[c](k * v))); console.log(`# ${CURVES[c]}, drive ${drive}: worst alias ${ours.toFixed(1)} dB, bare curve ${bare.toFixed(1)} dB`); assert.ok(ours < bare - 20)
  }
})
/** Largest step in the output when `change` happens at a crest of a 150 Hz tone, where a jump shows most. Counts the very first sample too. */
const jump = (d, change, ...ins) => { const n = ins[0].length, cut = n / 2 + 80, a = d.process(ins.map(c => c.subarray(0, cut)), cut)[0]; change(); return M.maxStep(M.concat(a, d.process(ins.map(c => c.subarray(cut)), n - cut)[0]), cut) }
test('changing the curve or any control does not click', () => {
  const x = M.sine(150, 48000, { amp: 0.4 }), calm = Math.max(...CURVES.map((_, character) => M.maxStep(run({ character, drive: 10 }, x), 24000)))
  for (const [a, b] of [[0, 3], [3, 4], [4, 1], [1, 2]]) { const d = make({ character: a, drive: 10 }), s = jump(d, () => d.set('character', b), x, x); assert.ok(s < calm * 1.3, `${CURVES[a]} to ${CURVES[b]}: ${s}`) }
  for (const [k, v] of [['drive', 30], ['bias', 90], ['focus', 80], ['tone', -80], ['punch', 90], ['level', -10], ['dry_wet', 40]]) { const d = make({ drive: 10 }), s = jump(d, () => d.set(k, v), x, x), after = Math.max(calm, M.maxStep(run({ drive: 10, [k]: v }, x), 24000)); assert.ok(s < after * (k === 'tone' ? 2 : 1.4), `${k}: ${s / after}`) }
})
test('no DC, even fully biased', () => { const x = M.sine(100, 192000, { amp: 0.6 }); for (const character of [0, 2, 3, 4]) near(M.mean(run({ bias: 100, drive: 30, character }, x), 96000), 0, 0.002, CURVES[character]) })
test('left and right do not leak', () => { const x = M.noise(24000, { amp: 0.4 }); assert.equal(M.peak(make({ drive: 24 }).process([x, S(24000)], 24000)[1]), 0) })
test('silence follows silence: the tail is gone within a second', () => { const n = 96000, y = run({ bias: 60, drive: 24, punch: 50 }, M.concat(M.noise(n / 2, { amp: 0.5 }), S(n))); assert.ok(M.peak(y, n / 2 + 48000) < 1e-5, `${M.peak(y, n / 2 + 48000)}`) })
test('the same sound at 44.1, 48 and 96 kHz', () => {
  const at = sr => { const y = run({ character: 1, bias: 30, drive: 18, focus: 40, tone: 20 }, M.sine(220, sr * 2, { sr, amp: 0.4 }), sr); return [1, 2, 3, 5].map(h => M.db(M.tone(y, 220 * h, { sr, from: sr }).amp)) }
  const ref = at(48000); for (const sr of [44100, 96000]) at(sr).forEach((v, i) => near(v, ref[i], 0.5, `${sr}`))
})
test('every extreme stays finite and bounded', () => { const r = M.extremes(p => compile(code, { params: p }), { limit: 14, seconds: 0.25, corners: 12 }); assert.deepEqual(r.fail, []); console.log(`# worst peak ${r.worst.toFixed(1)}`) })
test('a NaN or infinite sample does not outlive itself', () => {
  for (const bad of [NaN, Infinity]) { const x = M.noise(48000, { amp: 0.3 }), d = make({ drive: 20, bias: 30, punch: 50 }); x[100] = bad; d.process([x, x], 48000); x[100] = 0; const y = d.process([x, x], 48000); assert.ok(M.finite(...y)); assert.ok(M.peak(y[0]) < 1.5) }
})
test('the display follows the controls and the meters', () => {
  const p = new Patch('ember_m'); for (const [k, v] of [['drive', 30], ['character', 4], ['bias', 80]]) { const b = p.hero.paint(); p.set(k, v); assert.notEqual(p.hero.paint(), b, k) }
  p.process([M.sine(300, 48000, { amp: 0.7 }), M.sine(300, 48000, { amp: 0.7 })]); assert.ok(p.hero.g.M.push > 10); assert.doesNotMatch(p.hero.paint(), /match \+0\.0 dB/)
})
