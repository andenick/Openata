import { test } from 'node:test'
import assert from 'node:assert/strict'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'
import { Rig, key, voiceCode, busCode, operations } from './rig.mjs'

const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const below = (a, b, m = '') => assert.ok(a < b, `${m} got ${a}, expected below ${b}`)
const swap = (a, b, c) => { assert.ok(c.includes(a), a); return c.replace(a, b) }
const hz = k => 440 * 2 ** ((k - 69) / 12), cents = (a, b) => 1200 * Math.log2(a / b), SR = 48000
const plain = { wear: 0, action: 0 }
const top = ([l, r]) => Math.max(M.peak(l), M.peak(r))
/** Frequency of one partial from its phase advance: first over six cycles, then over the whole span. */
const advance = (y, guess, a, n, sr) => { const at = i => M.tone(y, guess, { sr, from: i, to: i + n }).phase; let d = (at(a + n) - at(a)) / (2 * Math.PI) - guess * n / sr; d -= Math.round(d); return guess + d * sr / n }
const pitch = (y, guess, from, to, sr) => { const a = Math.round(from * sr); return advance(y, advance(y, guess, a, Math.round(Math.min(Math.max(0.04, 6 / guess), (to - from) / 2) * sr), sr), a, Math.floor((to - from) * sr / 2), sr) }
const harmonics = (y, k, { from = 0.05, to = 0.25, n = 16, sr = 2 * SR } = {}) => Array.from({ length: n }, (_, i) => M.tone(y, (i + 1) * hz(k), { sr, from: Math.round(from * sr), to: Math.round(to * sr) }).amp)
/** A rig that has slept: all voices muted, controls set. */
const ready = (p = {}, o = {}) => { const d = new Rig('tine_m', o); for (const [k, v] of Object.entries(p)) d.set(k, v); d.run(0.75); return d }
function fft(x, from, n) {
  const re = new Float64Array(n), im = new Float64Array(n)
  for (let i = 0; i < n; i++) { const a = 2 * Math.PI * i / n; re[i] = x[from + i] * (0.35875 - 0.48829 * Math.cos(a) + 0.14128 * Math.cos(2 * a) - 0.01168 * Math.cos(3 * a)) / 0.35875 / n * 2 }
  for (let i = 0, j = 0; i < n; i++) { if (i < j) [re[i], re[j]] = [re[j], re[i]]; let m = n >> 1; while (m && j & m) { j ^= m; m >>= 1 } j |= m }
  for (let s = 2; s <= n; s *= 2) for (let k = 0; k < s / 2; k++) { const c = Math.cos(-2 * Math.PI * k / s), d = Math.sin(-2 * Math.PI * k / s); for (let i = k; i < n; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } }
  return re.subarray(0, n / 2).map((r, i) => Math.hypot(r, im[i]))
}
const KIND = ['tine', 'reed']

test('every note from C1 to C7 is in tune, tine and reed, at three sample rates, with Tune and bend', () => {
  const worst = {}
  // A reed that swings far is flat on purpose: 6 cents at a full swing, with the square of the swing. A tine is not.
  const sag = v => 6.1 * Math.min(1, (1.27 * (1 - 0.85 * (1 - (v / 127) ** 1.4))) ** 2)
  for (const type of [0, 1]) for (const v of [60, 127]) {
    let w = 0; for (let k = 24; k <= 108; k++) { const c = cents(pitch(key({ ...plain, type }).on(k, v).run(0.5), hz(k), 0.1, 0.5, 2 * SR), hz(k)); w = Math.max(w, Math.abs(c)); near(c, 0, 0.6 + type * sag(v), `${KIND[type]} key ${k} velocity ${v}`) }
    worst[`${KIND[type]} at velocity ${v}`] = +w.toFixed(3)
  }
  for (const sr of [44100, 96000]) for (const k of [28, 60, 96]) near(cents(pitch(key(plain, { sr }).on(k, 80).run(0.5), hz(k), 0.1, 0.5, 2 * sr), hz(k)), 0, 0.6, `${sr}`)
  for (const [tune, lift] of [[-12, 0], [7, 0], [0, 2], [0, -7.5]]) { const d = key({ ...plain, tune, lift }).on(60, 80), f = hz(60 + tune + lift); near(cents(pitch(d.run(0.5), f, 0.1, 0.5, 2 * SR), f), 0, 0.6, `tune ${tune}, bend ${lift}`) }
  console.log('# largest error in cents, keys 24 to 108:', JSON.stringify(worst))
})
test('ring times follow the measured table, and Decay and Release mean what they say', () => {
  // Swing itself (out3), in dB per second between 0.5 and 2.5 s, as time for 60 dB.
  const ring = (k, p = {}, from = 0.5, to = 2.5) => { const d = key({ ...plain, ...p }).on(k, 60); d.run(to); return 60 * (to - from) / M.db(d.loud[Math.round(from * SR)] / d.loud.at(-1)) }
  const row = []; for (const [type, table] of [[0, [[29, 35], [45, 35], [50, 25], [55, 25], [59, 19], [71, 14], [76, 10], [86, 6], [91, 4]]], [1, [[44, 19], [56, 11], [61, 8], [73, 4.5]]]]) for (const [k, want] of table) { const t = ring(k, { type, decay: 27400 }, 0.3, 1.8); row.push(`${KIND[type]} ${k}: ${t.toFixed(1)} s (${want})`); assert.ok(t / want > 0.6 && t / want < 1.45, row.at(-1)) }
  const d = key({ ...plain, decay: 4000 }).on(48, 80); d.run(4); near(M.db(d.loud.at(-1) / M.peak(d.loud)), -60, 3, 'Decay at key 48')
  for (const fall of [100, 1000]) { const d = key({ ...plain, fall }).on(60, 80); d.run(0.4); const a = d.loud.at(-1); d.off().run(fall / 2000); near(M.db(d.loud.at(-1) / a), -30, 2, `Release ${fall}`) }
  console.log('# time to 60 dB down at Decay 27.4 s, in brackets the real instrument:', row.join(', '))
})
test('playing harder changes the tone, not only the level: the bark comes from the shape of the pickup', () => {
  const rows = []; let last
  for (const type of [0, 1]) {
    const upper = v => { const h = harmonics(key({ ...plain, type }).on(50, v).run(0.26), 50); return M.db(Math.hypot(...h.slice(2)) / h[0]) }, got = [30, 70, 127].map(upper)
    assert.ok(got[1] > got[0] + 4 && got[2] > got[1] + 4, `${KIND[type]} ${got}`); rows.push(`${KIND[type]} ${got.map(x => x.toFixed(1)).join(', ')}`); if (type) assert.ok(got[1] > last[1] + 1, 'the reed growls sooner')
    last = got
  }
  console.log(`# harmonics 3 to 16 against the first at velocity 30, 70, 127, D3: ${rows.join('; ')} dB`)
  // With a straight pickup in its place (output = speed), the same notes keep their colour: the swing itself has no harmonics.
  const flat = voiceCode().replaceAll(/gain \* u \* (v[ab]) \/ \(q \* sqrt\(q\) \* \(reed \? 1 : q\)\)/g, '0.5 * $1 + 0 * gain * u * q'); assert.notEqual(flat, voiceCode())
  for (const v of [30, 127]) { const h = harmonics(key({ ...plain, bell: 0 }, { code: flat }).on(50, v).run(0.26), 50); below(M.db(Math.hypot(...h.slice(1)) / h[0]), -60, `straight pickup, velocity ${v}`) }
  // The wave is the theory: for a swing y = a sin, (1 + u^2)^-2.5 u v. Measured harmonics of a real D3 struck hard: +11 +5 +6 +4 -4 dB for 2 to 6.
  const h = harmonics(key({ ...plain, distance: 1.33, offset: 0.44, bell: 0, touch: 0 }).on(50).run(0.1), 50, { from: 0.012, to: 0.08 }), real = [11, 5, 6, 4, -4], got = real.map((_, i) => M.db(h[i + 1] / h[0]))
  got.forEach((x, i) => near(x, real[i], 3.5, `harmonic ${i + 2}`)); console.log('# harmonics 2 to 6 of a hard D3', got.map(x => x.toFixed(1)).join(' '), 'dB; a real one', real.join(' '))
  // And of a real reed E2 at medium velocity: -2 +2 -29.
  const r = harmonics(key({ ...plain, type: 1 }).on(40, 64).run(0.26), 40), e = [1, 2, 3].map(i => M.db(r[i] / r[0])); near(e[0], -2, 3.5); near(e[1], 2, 3.5); below(e[2], -18); console.log('# harmonics 2 to 4 of a medium reed E2', e.map(x => x.toFixed(1)).join(' '), 'dB; a real one -2 2 -29')
})
test('the bell lies where real tines have it, grows with Hardness, velocity and Bell, and reeds have next to none', () => {
  // Overtone ratios measured on a 1977 instrument: 7.3 up to E5, 6.5 at D6; third 20.3.
  const bell = (k, ratio, p, v = 110) => { const y = key({ ...plain, distance: 6, offset: 3, ...p }).on(k, v).run(0.3), a = M.tone(y, ratio * hz(k), { sr: 2 * SR, from: 960, to: 13440 }).amp; return M.db(a / M.tone(y, hz(k), { sr: 2 * SR, from: 960, to: 13440 }).amp) }
  for (const [k, r] of [[50, 7.3], [62, 7.3], [86, 6.5]]) { const at = bell(k, r, { bell: 200, hardness: 100 }), off = Math.max(bell(k, r * 0.93, { bell: 200, hardness: 100 }), bell(k, r * 1.07, { bell: 200, hardness: 100 })); assert.ok(at > off + 12, `key ${k}: ${at} against ${off}`) }
  const b = (p, v) => bell(50, 7.3, p, v); assert.ok(b({ hardness: 100 }) > b({ hardness: 0 }) + 10); assert.ok(b({}, 127) > b({}, 40) + 6); near(b({ bell: 160 }) - b({ bell: 80 }), 6, 1); below(b({ bell: 0 }), -50); below(bell(50, 4.5, { type: 1 }), b({}) - 15)
  console.log(`# bell against the note, D3 hard, Bell 80: tine ${b({}).toFixed(0)} dB, reed ${bell(50, 4.5, { type: 1 }).toFixed(0)} dB`)
})
test('Pickup Distance and Offset: near growls, far is pure, centred sounds an octave up; the level hardly moves', () => {
  const h = p => harmonics(key({ ...plain, bell: 0, ...p }).on(50, 100).run(0.26), 50), up = p => { const x = h(p); return M.db(Math.hypot(...x.slice(2)) / x[0]) }, level = p => M.db(M.rms(key({ ...plain, ...p }).on(50, 100).run(0.5)))
  for (const type of [0, 1]) { const g = [0.3, 1.4, 6].map(distance => up({ type, distance })); assert.ok(g[0] > g[1] + 5 && g[1] > g[2] + 15, `${g}`) }
  const c = h({ offset: 0 }); assert.ok(M.db(c[1] / c[0]) > 40); below(M.db(h({ offset: 1.5 })[1] / h({ offset: 1.5 })[0]), 0)
  const levels = [0.3, 0.7, 1.4, 3, 6].map(distance => level({ distance })); console.log('# level at 0.3, 0.7, 1.4, 3 and 6 mm:', levels.map(x => x.toFixed(1)).join(', '), 'dB')
})
/** Loudness of a phrase after ITU-R BS.1770 (48 kHz, no gate), in LUFS. */
const loudness = pair => { const bq = (x, [b0, b1, b2, a1, a2]) => { let x1 = 0, x2 = 0, y1 = 0, y2 = 0; return x.map(v => { const y = b0 * v + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2; x2 = x1; x1 = v; y2 = y1; y1 = y; return y }) }; return -0.691 + 10 * Math.log10(pair.reduce((s, c) => s + M.rms(bq(bq(c, [1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585]), [1, -2, 1, -1.99004745483398, 0.99007225036621])) ** 2, 0)) }
const presets = JSON.parse((await import('node:fs')).readFileSync(new URL('./presets.json', import.meta.url))).presets, menus = ['electronic', 'hiphop', 'ambient', 'songs', 'bands']
const place = p => presets.filter(x => x.group === p.group).indexOf(p) + 1
const TEN = [36, 40, 43, 48, 52, 55, 60, 64, 67, 72]

test('every preset is reached from its menu, sounds, stays within 3 dB of the others and far from full scale, and ends', () => {
  assert.ok(presets.length >= 24); assert.equal(new Set(presets.map(p => p.name)).size, presets.length); for (const g of menus) assert.ok(presets.filter(p => p.group === g).length >= 5, g)
  const rows = [], tops = [], offsets = []
  for (const p of [null, ...presets]) {
    const d = ready(); if (p) d.set(p.group, place(p)); d.run(0.2)
    if (p) for (const [k, v] of Object.entries(p.values)) { const c = d.params[k]; assert.equal(c.value, c.spec.parameter_enum ? c.spec.parameter_enum.indexOf(v) : v, `${p.name}: ${k}`) }
    if (p?.values.press_to === 'Swell') d.press(76)
    const bass = p?.values.tune === -12, out = [[], []], add = y => { out[0].push(y[0]); out[1].push(y[1]) }
    for (const c of [[60, 64, 67, 71], [57, 60, 65, 69]].map(c => bass ? [c[0] - 12] : c)) { for (const k of c) d.down(k, 92); add(d.run(0.8)); for (const k of c) d.up(k); add(d.run(0.2)) }
    const y = out.map(a => M.concat(...a)); assert.ok(M.finite(...y)); rows.push([p?.name ?? 'as it opens', loudness(y)])
    // The worst that hands can do: ten notes as hard as they go, all pressed fully.
    d.press(127); for (const k of TEN) d.down(k, 127); const z = d.run(0.5); tops.push(M.db(top(z))); below(tops.at(-1), -0.17, rows.at(-1)[0])
    offsets.push(Math.max(...y.map(c => Math.abs(M.mean(c)))) / M.rms(y[0])); below(offsets.at(-1), 0.02, `${rows.at(-1)[0]}, offset`)
    assert.deepEqual(d.errors(), [])
  }
  const l = rows.map(r => r[1]); below(Math.max(...l) - Math.min(...l), 3)
  console.log(`# ${presets.length} presets, loudness ${Math.min(...l).toFixed(1)} to ${Math.max(...l).toFixed(1)} LUFS; ten notes at 127 with full pressure peak at ${Math.min(...tops).toFixed(1)} to ${Math.max(...tops).toFixed(1)} dBFS; largest mean ${(100 * Math.max(...offsets)).toFixed(2)} % of the level`)
})
test('no knob position passes full scale, gets stuck or leaves an offset: 30 random settings at their ends, ten notes at 127, full pressure', () => {
  let s = 7; const rnd = () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296; let most = 0
  for (let i = 0; i < 30; i++) {
    const d = new Rig(); for (const [id, c] of Object.entries(d.params)) if (!menus.includes(id)) { const lo = c.spec.parameter_mmin ?? 0, hi = c.spec.parameter_enum ? c.spec.parameter_enum.length - 1 : c.spec.parameter_mmax; d.set(id, rnd() < 0.4 ? lo : rnd() < 0.7 ? hi : lo + (hi - lo) * rnd()) }
    d.set('fall', 60); d.press(127); d.cc(74, rnd() < 0.5 ? 127 : 0); for (const k of TEN) d.down(k + Math.floor(rnd() * 24) - 12, 127); const y = d.run(0.4); assert.ok(M.finite(...y)); most = Math.max(most, top(y))
    d.press(0); d.cc(120, 0); d.run(0.8); assert.equal(d.playing, 0, `setting ${i}`); d.run(4.2); const [l, r] = d.run(0.1); assert.equal(top([l, r]), 0, `setting ${i}`)
  }
  below(most, 0.98); console.log(`# highest peak ${M.db(most).toFixed(2)} dBFS`)
})
test('high hard notes stay clean: nothing appears that the same notes at four times the sample rate do not have', () => {
  const through = (y, sr, p) => { const b = compile(busCode(), { sr, params: { tremolo: 0, speaker: 0, room: 0, ...p } }), n = y.length / 2; return b.process([new Float64Array(n).map((_, i) => y[2 * i]), new Float64Array(n).map((_, i) => y[2 * i + 1])], n)[0] }
  const N = 16384, worst = {}
  for (const [name, p, q, most] of [['default', {}, {}, -95], ['pickup 0.3 mm, Drive 30', { distance: 0.3, hardness: 100, bell: 100 }, { drive: 30 }, -70]]) for (const type of [0, 1]) for (const k of [72, 84, 96, 108]) {
    const o = { type, ...plain, ...p }, a = fft(through(key(o).on(k, 127).run(0.4), SR, q), 2400, N), b = fft(through(key(o, { sr: 4 * SR }).on(k, 127).run(0.4), 4 * SR, q), 9600, 4 * N), loudest = Math.max(...b.subarray(0, N / 2))
    let bad = 0; for (let i = 10; i < 20000 / SR * N; i++) bad = Math.max(bad, a[i] - 2 * Math.max(...b.subarray(Math.max(0, i - 6), i + 7)))
    const dB = M.db(Math.max(bad, 1e-9) / loudest); worst[name] = Math.max(worst[name] ?? -999, dB); below(dB, most, `${name}, ${KIND[type]} ${k}`)
  }
  console.log('# loudest false line below 20 kHz, against the loudest true one:', Object.entries(worst).map(([k, v]) => `${k} ${v.toFixed(0)} dB`).join(', '))
})
test('no click when a voice is taken, a key is let go, a key repeats or a control jumps', () => {
  // A click is a jump of the fourth difference. Compared with the same two keys struck hard from rest, or with the sound before and after the control moves.
  const rough = (x, a, b) => { let m = 0; for (let i = Math.max(4, a); i < b; i++) m = Math.max(m, Math.abs(x[i] - 4 * x[i - 1] + 6 * x[i - 2] - 4 * x[i - 3] + x[i - 4])); return m }
  const mute = { action: 0, wear: 0, bell: 0, hardness: 20 }, still = { ...mute, tremolo: 0 }, play = (act, p = {}, code) => { const d = ready({ ...still, ...p }, code); d.down(33, 120).down(57, 120); d.run(0.4); act(d); const y = d.run(0.12)[0]; return rough(y, 0, y.length) }
  const first = ready(still).down(33, 127).down(57, 127).run(0.12)[0], hit = rough(first, 0, first.length), rows = { calm: play(() => {}), 'new note': play(d => d.down(64, 127)) }
  rows['let go'] = play(d => { d.up(33); d.up(57) }, { fall: 30 }); rows.repeat = play(d => d.down(57, 127))
  const settled = {}; for (const [id, to] of [['distance', 6], ['distance', 0.3], ['offset', -3], ['bell', 200], ['drive', 30], ['level', -24], ['tone', 100], ['speaker', 100], ['chorus', 100], ['room', 100], ['tremolo', 100], ['stereo', 0], ['press_amt', -100], ['decay', 300], ['tune', 12]]) { const d = ready(still).down(33, 120).down(57, 120); d.press(127); d.run(0.3); const x = d.run(0.12)[0]; d.set(id, to); const y = d.run(0.12)[0], z = d.run(0.12)[0]; rows[`${id} to ${to}`] = rough(y, 0, y.length); settled[`${id} to ${to}`] = Math.max(rough(x, 0, x.length), rough(z, 0, z.length)) }
  // A jump of -70 dBFS would stand out ten times above this. A repeat may be rougher: the tine swings wider than after one blow, so it barks more.
  for (const [k, v] of Object.entries(rows)) below(v, (k === 'repeat' ? 4 : 3) * Math.max(hit, settled[k] ?? 0), k)
  assert.ok(6 * 10 ** (-70 / 20) > 10 * hit / 2)
  // 17 notes on 16 voices: the oldest key above the lowest gives way.
  const steal = code => { const v = key(mute, { code }), x = v.on(45, 127).run(0.41), y = M.concat(x.slice(-8), v.on(81, 30).run(0.02)); return rough(y, 0, 700) / rough(key(mute, { code }).on(81, 30).run(0.02), 0, 700) }
  const soft = steal(voiceCode()), hard = steal(swap('wait = was > 0 ? was - 1 : hit && alive && pitch != key ? floor(0.003 * samplerate) : 0;', 'wait = 0;', voiceCode())); below(soft, 6); assert.ok(hard > 10 * soft, `${hard} without the fade, ${soft} with it`)
  console.log('# roughness against a hard blow:', Object.entries(rows).map(([k, v]) => `${k} ${(v / Math.max(hit, settled[k] ?? 0)).toFixed(2)}`).join(', '), `; taking a voice ${soft.toFixed(1)}, without the fade ${hard.toFixed(0)}`)
})
test('rest is silent and free: voices switch off, the bus sleeps, a held note that has died away stops counting', () => {
  const d = new Rig(); d.run(0.7); assert.equal(d.playing, 0); const before = d.ran; assert.equal(top(d.run(1)), 0); assert.equal(d.ran, before, 'silent voices cost nothing')
  d.down(60, 100).down(64, 100); d.run(0.2); assert.equal(d.playing, 2); d.up(60).up(64); d.run(1.6); assert.equal(d.playing, 0); d.run(4); assert.equal(top(d.run(0.5)), 0); assert.ok(d.bus.dsp.state?.quiet === undefined || d.bus.dsp.state.quiet > 0)
  const h = ready({ decay: 300 }); h.down(60, 100); h.run(2.5); assert.equal(h.playing, 0, 'held, but gone'); h.up(60); h.down(60, 100); assert.ok(top(h.run(0.1)) > 0.05)
  // Turning a control wakes the voices only for a moment.
  d.set('tone', 20); d.set('distance', 3); d.run(1); assert.equal(d.playing, 0)
})
test('pedal, repeated keys and more notes than voices: nothing hangs, the bass stays, the pedal lets go at once', () => {
  const d = ready({ fall: 60 }); d.cc(64, 127); d.down(48).down(60); d.run(0.1); d.up(48).up(60); d.run(0.5); assert.equal(d.playing, 2, 'kept by the pedal'); const held = M.rms(d.run(0.1)[0]); assert.ok(held > 0.005)
  d.down(48); d.run(0.05); assert.equal(d.playing, 2, 'the same key uses its own voice'); d.cc(64, 0); d.run(0.3); d.up(48); d.run(1.2); assert.equal(d.playing, 0)
  // 24 keys on 16 voices, the lowest first: it must still sound, and every key-up must be heard.
  const b = ready({ action: 0, wear: 0, tremolo: 0, room: 0 }); b.down(31, 110); b.run(0.05); for (let k = 0; k < 23; k++) { b.down(60 + k, 60); b.run(0.01) } assert.equal(b.playing, 16); const y = b.run(0.4)[0], f = hz(31); assert.ok(M.tone(y, f).amp + M.tone(y, 2 * f).amp > 0.02, 'the bass was taken'); for (let k = 0; k < 23; k++) b.up(60 + k); b.up(31); b.run(2); assert.equal(b.playing, 0)
  const s = ready(); s.cc(64, 127); for (const k of TEN) s.down(k).up(k); s.cc(123, 0); s.run(2); assert.equal(s.playing, 0, 'all notes off')
  const o = ready(); o.down(60); o.run(0.1); o.power(0); o.run(2); assert.equal(o.playing, 0, 'switched off'); o.power(1); o.down(62); o.run(0.1); assert.equal(o.playing, 1)
})
test('one key plays a chord, a strum follows, and the finger on the key moves every note of it and no other', () => {
  const d = ready({ chord: 4 }), told = () => d.poly.voices.filter(v => v.dsp.told.velocity).map(v => [v.dsp.told.pitch, v.dsp.told.push ?? 0]).sort((a, b) => a[0] - b[0])
  d.down(48, 90, 1); d.down(60, 90, 2); d.press(127, 2); assert.deepEqual(told(), [[48, 0], [52, 0], [55, 0], [60, 1], [64, 1], [67, 1]]); d.up(60, 2); d.up(48, 1); assert.deepEqual(told(), [])
  d.set('strum', 100); d.down(48); d.run(0.05); assert.equal(told().length, 1); d.run(0.2); assert.equal(told().length, 3); d.up(48); d.run(1); assert.equal(d.playing, 0)
  d.set('songs', 2); assert.equal(d.params.chord.value, 4, 'a preset leaves the chord to the player')
})
test('bad input: broken bytes, notes at the ends of the keyboard, NaN and floods of notes leave a clean, silent instrument', () => {
  const d = ready(); for (const b of [NaN, undefined, -5, 300, 'x', 0xf8, 0xfe, 60, 60, 0xf0, 1, 2, 0xf7, 3, 0xc0, 5, 0x90]) d.send(b); d.run(0.1); assert.equal(d.playing, 0); assert.deepEqual(d.errors(), [])
  for (const k of [0, 1, 126, 127]) { d.down(k, 127); const y = d.run(0.1); assert.ok(M.finite(...y) && top(y) < 0.98, `key ${k}`); d.up(k) }
  // Running status, as many keyboards send it.
  d.run(2); d.send(0x90, 60, 100, 64, 100, 60, 0, 64, 0); d.run(2); assert.equal(d.playing, 0)
  const v = key(); v.on(60); for (const [id, x] of [['pitch', 1e9], ['push', 50], ['lift', -500], ['velocity', 1e6]]) { v.set(id, x); assert.ok(M.finite(v.run(0.05)), id) }
  // Not a number from one voice must not stay in the filters behind.
  const b = compile(busCode(), { sr: SR, params: { drive: 30 } }), n = new Float64Array(4800).fill(NaN), sine = M.sine(200, 4800), ones = new Float64Array(SR).fill(0.5); b.process([sine, sine], 4800); b.process([n, sine], 4800); b.process([sine, n], 4800); const z = b.process([sine, sine], 4800); assert.ok(M.finite(z[0], z[1]) && M.peak(z[0]) > 0.01)
  // Nor does a constant pass.
  const c = b.process([ones, ones], SR); below(Math.abs(c[0].at(-1)), 1e-4, 'constant')
  const f = ready(); let most = 0; for (let i = 0; i < 1500; i++) { const k = 30 + i * 7 % 60; f.down(k, 1 + i * 13 % 127, i % 16); if (i % 3) f.up(k, i % 16); f.cc(74, i % 128, i % 16); f.press(i * 5 % 128, i % 16); f.bend(i % 9 - 4, i % 16); if (i % 10 === 0) { const y = f.run(0.002); assert.ok(M.finite(...y)); most = Math.max(most, top(y)) } }
  below(most, 0.98); for (let c = 0; c < 16; c++) for (let k = 30; k < 90; k++) f.up(k, c); f.cc(123, 0); f.run(2); assert.equal(f.playing, 0); assert.deepEqual(f.errors(), [])
})
test('MPE: pressure, slide and bend reach one note alone; without MPE they reach all; a new note starts from its own finger', () => {
  // Two notes on channels 2 and 3, only the first is touched. Its partner must sound as if nobody had.
  const p = { action: 0, wear: 0, tremolo: 0 }, dry = (act, q = {}) => { const d = ready({ ...p, ...q }); d.down(45, 100, 1).down(63, 100, 2); d.run(0.1); act(d); d.run(0.4); return d.dry.map(c => c.slice(4800)) }
  const at = (y, k, n = 1) => { const f = n * hz(k); return M.db(M.tone(y[0], f).amp) }, none = dry(() => {})
  const up = dry(d => d.press(127, 1)); assert.ok(at(up, 45, 4) - at(up, 45) > at(none, 45, 4) - at(none, 45) + 8, 'pressure makes the first note growl'); near(at(up, 63), at(none, 63), 0.5); near(at(up, 63, 2), at(none, 63, 2), 0.5)
  const off = dry(d => d.cc(74, 127, 1)); assert.ok(Math.abs(at(off, 45, 2) - at(off, 45) - at(none, 45, 2) + at(none, 45)) > 3, 'slide moves the pickup of the first note'); near(at(off, 63, 2), at(none, 63, 2), 0.5)
  const bent = dry(d => d.bend(7, 1)); assert.ok(at(bent, 52) > at(bent, 45) + 25); near(at(bent, 63), at(none, 63), 0.5)
  const upper = (y, k) => M.db(Math.hypot(...[3, 4, 5, 6, 7, 8].map(n => M.tone(y[0], n * hz(k)).amp))) - at(y, k), all = dry(d => d.press(127, 0)); assert.ok(upper(all, 63) > upper(none, 63) + 8 && upper(all, 45) > upper(none, 45) + 8, 'channel 1 speaks for all')
  const poly = ready(p); poly.down(60); poly.down(64); poly.send(0xa0, 60, 127); assert.deepEqual(poly.poly.voices.filter(v => !v.muted).map(v => v.dsp.told.push ?? 0), [1, 0])
})
test('what pressure and slide can do: Growl, Hold, Tremolo, Mute, Swell; Offset, Bell, Tremolo', () => {
  const q = { action: 0, wear: 0, room: 0, tremolo: 0, press_amt: 100, slide_amt: 100 }, go = (p, press, s = 1.2, k = 60, slide = 0) => { const d = ready({ ...q, ...p }); d.press(press); d.cc(74, slide); d.down(k); d.run(s); return d }
  const level = d => M.db(M.rms(d.run(0.25)[0])), depth = d => { const [l, r] = d.run(0.5), e = x => Array.from({ length: 50 }, (_, i) => M.rms(x, i * 480, i * 480 + 480)); const a = e(l), b = e(r), c = a.map((v, i) => Math.log(v / b[i])); return Math.max(...c) - Math.min(...c) }
  const quick = { decay: 1500 }, HOLD = 1, TREM = 2, MUTE = 3, SWELL = 4
  assert.ok(level(go({ ...quick, press_to: HOLD }, 127, 3)) > level(go({ ...quick, press_to: HOLD }, 0, 3)) + 25, 'Hold'); const h = go({ ...quick, press_to: HOLD }, 127, 3), a = level(h); h.run(4); near(level(h), a, 1, 'Hold stays')
  assert.ok(level(go({ press_to: MUTE }, 127, 0.5)) < level(go({ press_to: MUTE }, 0, 0.5)) - 20, 'Mute')
  below(level(go({ press_to: SWELL }, 0, 0.4)), -50, 'Swell, untouched'); assert.ok(level(go({ press_to: SWELL }, 127, 0.8)) > -28, 'Swell, pressed'); const s = [40, 80, 127].map(x => level(go({ press_to: SWELL }, x, 1.5))); assert.ok(s[1] > s[0] + 2 && s[2] > s[1] + 1, `Swell follows the finger: ${s}`)
  below(depth(go({ press_to: TREM }, 0)), 0.05); assert.ok(depth(go({ press_to: TREM }, 127)) > 1.5, 'Tremolo by pressure'); assert.ok(depth(go({ slide_to: 2 }, 0, 0.3, 60, 127)) > 1.5, 'Tremolo by slide'); const w = go({}, 0); w.cc(1, 127); w.run(0.1); assert.ok(depth(w) > 1.5, 'Tremolo by the mod wheel')
  const bell = x => { const d = go({ slide_to: 1, bell: 20, distance: 4 }, 0, 0.01, 60, x), y = d.run(0.15)[0]; return M.db(M.tone(y, 7.3 * hz(60)).amp) }; assert.ok(bell(127) > bell(0) + 12, 'Bell by slide')
  // Growl with a negative depth softens instead.
  const up = x => { const d = go({ press_amt: x }, 127, 0.1, 48), y = d.run(0.3)[0]; return M.db(M.tone(y, 4 * hz(48)).amp / M.tone(y, hz(48)).amp) }; assert.ok(up(100) > up(0) + 6 && up(0) > up(-100) + 6)
})
test('tremolo runs at its rate, side to side with steady power or both together; Chorus, Room, Speaker, Tone and Drive do what they say', () => {
  const y = (p, v = 90, s = 1) => { const d = ready({ ...plain, tremolo: 0, room: 0, ...p }); d.down(60, v); d.run(0.3); return d.run(s) }, env = x => Array.from({ length: 100 }, (_, i) => M.rms(x, i * 480, i * 480 + 480))
  const side = y({ tremolo: 100, speed: 4, stereo: 100 }), [l, r] = side.map(env), pan = l.map((v, i) => Math.log(v / r[i])); let turns = 0; for (let i = 1; i < 100; i++) if (pan[i - 1] < 0 && pan[i] >= 0) turns++; near(turns, 4, 1); const power = l.map((v, i) => 10 * Math.log10(v * v + r[i] * r[i])), slope = (M.mean(power.slice(50)) - M.mean(power.slice(0, 50))) / 50, flat = power.map((v, i) => v - slope * i); below(Math.max(...flat) - Math.min(...flat), 1.5, 'power, apart from the decay')
  const both = y({ tremolo: 100, speed: 4, stereo: 0 }); assert.deepEqual(both[0], both[1]); const e = env(both[0]); assert.ok(M.db(Math.max(...e) / Math.min(...e)) > 20)
  const wide = ([a, b]) => M.rms(a.map((v, i) => v - b[i])) / M.rms(a); assert.equal(wide(y({})), 0); assert.ok(wide(y({ chorus: 100 })) > 0.3 && wide(y({ room: 100 })) > 0.1)
  const gone = ready({ ...plain, room: 100, fall: 30 }); gone.down(60, 110); gone.run(0.3); gone.up(60); gone.run(0.3); const a = M.rms(gone.run(0.1)[0]); gone.run(0.6); near(M.db(M.rms(gone.run(0.1)[0]) / a), -30, 8, 'the room rings about 1.4 s')
  const line = (x, k, n) => M.db(M.tone(x[0], n * hz(k)).amp), low = p => { const d = ready({ ...plain, tremolo: 0, room: 0, distance: 6, offset: 2, bell: 0, drive: 0, ...p }); d.down(28, 60); d.run(0.2); return line(d.run(0.4), 28, 1) }; below(low({ speaker: 100 }), low({ speaker: 0 }) - 5, 'no deep bass')
  const tilt = p => { const x = y(p, 110); return line(x, 60, 6) - line(x, 60, 1) }; assert.ok(tilt({ tone: 100 }) > tilt({ tone: 0 }) + 3 && tilt({ tone: 0 }) > tilt({ tone: -100 }) + 3)
  const drives = [0, 6, 12, 20, 30].map(drive => M.db(M.rms(y({ drive }, 100, 0.4)[0]))); below(Math.max(...drives) - Math.min(...drives), 3); console.log('# level of one note at Drive 0, 6, 12, 20, 30:', drives.map(x => x.toFixed(1)).join(', '), 'dB')
})
test('a saved Set opens as it was: stored menus do not call their preset again, later choices do, and the other menus go back to the line', () => {
  const saved = (values) => { const f = open('tine_m'); const doc = structuredClone(f.doc); for (const b of boxes(doc.patcher)) if (b.varname in values && b.saved_attribute_attributes) b.saved_attribute_attributes.valueof.parameter_initial = [values[b.varname]]; return new Rig({ doc, files: f.files }) }
  const d = saved({ hiphop: 1, distance: 4.4, drive: 3, type: 1 }); assert.equal(d.params.distance.value, 4.4); assert.equal(d.params.hiphop.value, 1); assert.equal(d.poly.voices[5].dsp.told.distance, 4.4); assert.equal(d.poly.voices[0].dsp.told.type, 1); assert.equal(d.bus.dsp.told.drive, 3)
  d.set('hiphop', 1); assert.equal(d.params.distance.value, 4.4, 'the same choice again'); d.set('songs', 2); const p = presets.filter(x => x.group === 'songs')[1]; assert.equal(d.params.distance.value, p.values.distance); assert.equal(d.poly.voices[15].dsp.told.distance, p.values.distance); assert.equal(d.params.hiphop.value, 0); assert.equal(d.params.type.value, 0)
  d.set('distance', 2.2); assert.equal(d.params.songs.value, 2); d.set('songs', 0); assert.equal(d.params.distance.value, 2.2, 'the line leaves the sound alone'); d.set('songs', 2); assert.equal(d.params.distance.value, p.values.distance)
  // What was sounding goes on through a change of preset, below full scale.
  d.down(48, 127).down(60, 127); let most = 0; for (const g of menus) for (let i = 1; i <= 6; i++) { d.set(g, i); const y = d.run(0.05); assert.ok(M.finite(...y)); most = Math.max(most, top(y)) } below(most, 0.98); assert.deepEqual(d.errors(), [])
})
test('same sound at 44.1, 48 and 96 kHz; every control is heard; Velocity at 0 makes all blows alike', () => {
  for (const type of [0, 1]) { const l = [44100, 48000, 96000].map(sr => { const d = new Rig('tine_m', { sr }); d.set('type', type); d.run(0.7); d.down(48, 110); return M.db(M.rms(d.run(0.5)[0])) }); near(l[0], l[1], 0.3); near(l[2], l[1], 0.3) }
  const base = { chorus: 30, tremolo: 60, slide_to: 1, chord: 4 }, y = p => { const d = ready({ ...base, ...p }); d.press(90); d.cc(74, 90); d.down(52, 90); const a = d.run(0.35); d.up(52); const b = d.run(0.15); return M.concat(a[0], b[0], a[1], b[1]) }, ref = y({}), quiet = []
  for (const [id, c] of Object.entries(new Rig().params)) { if (menus.includes(id)) continue; const v = c.spec, hi = v.parameter_enum ? v.parameter_enum.length - 1 : v.parameter_mmax, lo = v.parameter_mmin ?? 0, now = base[id] ?? c.value, other = Math.abs(hi - now) > Math.abs(now - lo) ? hi : lo, z = y({ [id]: other }), dB = M.db(M.peak(z.map((x, i) => x - ref[i])) / M.peak(ref)); if (dB < -30) quiet.push(`${id} ${dB.toFixed(0)}`) }
  assert.deepEqual(quiet, []); const a = key({ ...plain, touch: 0 }).on(60, 10).run(0.1), b = key({ ...plain, touch: 0 }).on(60, 127).run(0.1); assert.deepEqual(a, b)
})
test('the display follows the sound: name, note, swing, pickup', () => {
  const d = ready(), paint = () => d.hero.paint(), a = paint(); assert.match(a, />Tine</); d.set('type', 1); assert.match(paint(), />Reed</); d.set('type', 0); d.down(60, 120); d.run(0.3); const b = paint(); assert.match(b, />C3</); assert.notEqual(a, b); assert.ok(Math.abs(d.hero.g.M.size) > 0.1); d.run(0.2); assert.notEqual(paint(), b, 'it moves')
  d.press(127); d.run(0.1); assert.equal(d.hero.g.V.note[2], 1); for (const [k, v] of [['distance', 0.3], ['offset', -3], ['offset', 3], ['distance', 6], ['touch', 0]]) { d.set(k, v); assert.ok(paint().length > 500) }
  d.up(60); d.run(6); assert.ok(Math.abs(d.hero.g.M.swing) < 0.01, 'at rest again')
})
test('it stays light: arithmetic of one sample, counted the same way as in nettle_m', () => {
  const share = s => c => { const t = { go: 0, fresh: 0, let_go: 0, 'count <= 0': 1 / 64, alive: 1, 'left > 0': 0, ringing: 0, 'thump > 0.0001': 0, 'wait > 0': 0, ...s }; assert.ok(c in t, c); return t[c] }, on = s => c => { const t = { awake: 1, 'count <= 0': 1 / 32, fresh: 0, ...s }; assert.ok(c in t, c); return t[c] }
  const codeOf = slug => boxes(boxes(JSON.parse(Object.entries(open(slug).files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
  const v = voiceCode(), late = operations(v, share({})), early = operations(v, share({ ringing: 1 })), hit = operations(v, share({ ringing: 1, 'left > 0': 1, 'thump > 0.0001': 1 })), still = operations(v, share({ alive: 0 })), bus = operations(busCode(), on({})), asleep = operations(busCode(), on({ awake: 0 }))
  const show = o => `${o.plain.toFixed(0)} plain + ${o.divide.toFixed(1)} divisions and roots + ${o.dear.toFixed(1)} sines and powers = ${o.weighed.toFixed(0)}`
  below(early.weighed, 200); below(bus.weighed, 350); below(asleep.weighed, 100)
  console.log(`# a voice: ringing on ${show(late)}; with bell ${show(early)}; the first milliseconds ${show(hit)}; awake but silent ${show(still)}; muted 0`); console.log(`# bus ${show(bus)}; asleep ${show(asleep)}`)
  let other = 'not built here'; try { other = show(operations(codeOf('nettle_m'))) } catch {} console.log(`# nettle_m, its one voice: ${other}`); console.log(`# eight notes ${(8 * early.weighed + bus.weighed).toFixed(0)}, all sixteen ${(16 * early.weighed + bus.weighed).toFixed(0)}`)
})
