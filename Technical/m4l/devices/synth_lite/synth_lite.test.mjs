import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'
import { operations } from '../tine_m/rig.mjs'
import { Rig, note, voiceCode, busCode, sharedCode } from './rig.mjs'
import { bank, dull, gestures, say } from './ear.mjs'

const near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
const below = (a, b, m = '') => assert.ok(a < b, `${m} got ${a}, expected below ${b}`)
const above = (a, b, m = '') => assert.ok(a > b, `${m} got ${a}, expected above ${b}`)
const swap = (a, b, c = voiceCode()) => { assert.ok(c.includes(a), a); return c.replaceAll(a, b) }
const SR = 48000, hz = k => 440 * 2 ** ((k - 69) / 12), cents = (a, b) => 1200 * Math.log2(a / b), dB = M.db, f1 = x => x.toFixed(1)
const SAW = 0, PULSE = 1, BOTH = 2, TRIANGLE = 3, POLY = 0, MONO = 1, LEGATO = 2, FILTER = 0, LEVEL = 1, PITCH = 2
const GOAL = { Off: 0, Pitch: 1, Bright: 2, Level: 3, Shake: 4, Reson: 5, Detune: 6, Pulse: 7, Drive: 8, Wobble: 9, Ring: 10 }
/** One oscillator, open filter, no movement: what is left is what the code makes of the wave. */
const plain = { drift: 0, detune: 0, balance: 0, wave_1: SAW, attack: 1, decay: 12000, sustain: 100, release: 30, filter_env: 0, touch: 0, drive: 0, resonance: 0, key_follow: 0, cutoff: 18000, pulse_motion: 0, width: 0 }
const dry = { ...plain, chorus: 0, echo: 0, room: 0 }
const presets = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, 'presets.json'))).presets, menus = [...new Set(presets.map(p => p.group))]
const top = ([l, r]) => Math.max(M.peak(l), M.peak(r)), both = ([l, r]) => l.map((x, i) => x + r[i]), TEN = [36, 43, 48, 52, 55, 60, 64, 67, 71, 74]
const ready = (p = {}, o = {}) => { const d = new Rig(o); for (const [k, v] of Object.entries(p)) d.set(k, v); d.run(0.75); return d }
/** Frequency of one partial from how its phase moves on: first over six cycles, then over the whole span. */
const advance = (y, guess, a, n, sr) => { const at = i => M.tone(y, guess, { sr, from: i, to: i + n }).phase; let d = (at(a + n) - at(a)) / (2 * Math.PI) - guess * n / sr; d -= Math.round(d); return guess + d * sr / n }
const pitch = (y, guess, from, to, sr = SR) => { const a = Math.round(from * sr); return advance(y, advance(y, guess, a, Math.round(Math.min(Math.max(0.04, 6 / guess), (to - from) / 2) * sr), sr), a, Math.floor((to - from) * sr / 2), sr) }
const line = (y, f, from = 0.2, to = y.length / SR, sr = SR) => dB(M.tone(y, f, { sr, from: Math.round(from * sr), to: Math.round(to * sr) }).amp)
function fft(x, from, n) {
  const re = new Float64Array(n), im = new Float64Array(n)
  for (let i = 0; i < n; i++) { const a = 2 * Math.PI * i / n; re[i] = x[from + i] * (0.35875 - 0.48829 * Math.cos(a) + 0.14128 * Math.cos(2 * a) - 0.01168 * Math.cos(3 * a)) / 0.35875 / n * 2 }
  for (let i = 0, j = 0; i < n; i++) { if (i < j) [re[i], re[j]] = [re[j], re[i]]; let m = n >> 1; while (m && j & m) { j ^= m; m >>= 1 } j |= m }
  for (let s = 2; s <= n; s *= 2) for (let k = 0; k < s / 2; k++) { const c = Math.cos(-2 * Math.PI * k / s), d = Math.sin(-2 * Math.PI * k / s); for (let i = k; i < n; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } }
  return re.subarray(0, n / 2).map((r, i) => Math.hypot(r, im[i]))
}
/** Where the weight of a sound lies, in Hz. */
const centre = (y, from = 4800, n = 16384) => { const s = fft(y, from, n); let a = 0, b = 0; for (let i = 4; i < n / 2; i++) { a += s[i] * i; b += s[i] } return a / b * SR / n }
/** Loudness of a phrase after ITU-R BS.1770-4 with both gates (48 kHz), in LUFS. */
function loudness(pair) {
  const bq = (x, [b0, b1, b2, a1, a2]) => { let x1 = 0, x2 = 0, y1 = 0, y2 = 0; return x.map(v => { const y = b0 * v + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2; x2 = x1; x1 = v; y2 = y1; y1 = y; return y }) }
  const k = pair.map(c => bq(bq(c, [1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585]), [1, -2, 1, -1.99004745483398, 0.99007225036621])), p = [], l = x => -0.691 + 10 * Math.log10(x), mean = a => a.reduce((s, x) => s + x, 0) / a.length
  for (let i = 0; i + 19200 <= k[0].length; i += 4800) { let s = 0; for (const c of k) for (let j = i; j < i + 19200; j++) s += c[j] * c[j]; p.push(s / 19200) }
  const loud = p.filter(x => l(x) > -70), gate = l(mean(loud)) - 10; return l(mean(loud.filter(x => l(x) > gate)))
}
/** Pitch over time in semitones above key k, from the distance of the zero crossings of a dark sound. */
const course = (y, k, sr = SR) => { const out = []; let last = -1; for (let i = 1; i < y.length; i++) if (y[i - 1] < 0 && y[i] >= 0) { const t = i - y[i] / (y[i] - y[i - 1]); if (last >= 0) out.push([t / sr, 12 * Math.log2(sr / (t - last) / hz(k))]); last = t } return out }

test('every key from C-1 to C8 is in tune, all waves, at three sample rates, with Tune, bend, Pitch 2 and Detune', () => {
  let worst = 0
  for (const wave_1 of [SAW, PULSE, BOTH, TRIANGLE]) for (let k = 12; k <= 108; k += wave_1 ? 7 : 1) { const s = k < 30 ? 1.2 : 0.5, c = cents(pitch(note({ ...plain, wave_1 }).on(k).run(s), hz(k), s / 5, s), hz(k)); worst = Math.max(worst, Math.abs(c)); near(c, 0, 0.5, `wave ${wave_1}, key ${k}`) }
  for (const sr of [44100, 96000]) for (const k of [28, 60, 96]) near(cents(pitch(note(plain, { sr }).on(k).run(0.5), hz(k), 0.1, 0.5, sr), hz(k)), 0, 0.5, `${sr}`)
  for (const [tune, bend] of [[-12, 0], [7, 0], [0, 2], [0, -7.5], [0, 48]]) { const f = hz(60 + tune + bend); near(cents(pitch(note({ ...plain, tune, bend }).on(60).run(0.5), f, 0.1, 0.5), f), 0, 0.5, `tune ${tune}, bend ${bend}`) }
  for (const pitch_2 of [-24, 7, 36]) near(cents(pitch(note({ ...plain, balance: 100, pitch_2 }).on(60).run(0.5), hz(60 + pitch_2), 0.1, 0.5), hz(60 + pitch_2)), 0, 0.5, `Pitch 2 ${pitch_2}`)
  // Detune: at Osc Balance 50 one is as far below the key as the other above it.
  for (const [balance, want] of [[0, 0], [100, 0]]) near(cents(pitch(note({ ...plain, balance, wave_2: SAW, detune: 40 }).on(60).run(0.6), hz(60), 0.1, 0.6), hz(60)), want, 0.5, 'Detune at the ends of Osc Balance')
  const two = note({ ...plain, balance: 50, wave_2: SAW, detune: 40 }).on(84).run(2.2), a = [-20, 20].map(c => line(two, hz(84) * 2 ** (c / 1200))); near(a[0], a[1], 1); below(line(two, hz(84)), a[0] - 20, 'nothing in the middle')
  let far = 0; for (let k = 40; k < 80; k++) far = Math.max(far, Math.abs(cents(pitch(note({ ...plain, drift: 25 }).on(k).run(0.4), hz(k), 0.1, 0.4), hz(k)))); assert.ok(far > 1 && far < 4.1, `Drift 25: ${far}`)
  console.log(`# largest error ${worst.toFixed(2)} cents; Drift 25 puts notes up to ${f1(far)} cents off`)
})
test('high notes stay clean: nothing between the harmonics', () => {
  const N = 32768, rows = [], KEYS = [60, 72, 84, 96, 108]
  // The loudest line below 20 kHz that is no multiple of the note, against the loudest line.
  const false_ = (p, k, deep) => { const s = fft(note({ ...plain, ...p }).on(k, 127).run(0.78), 4000, N), f = hz(k) * (deep ? 0.5 : 1) / SR * N; let most = 0, bad = 0; for (let i = 20; i < 20000 / SR * N; i++) if (Math.abs(i / f - Math.round(i / f)) * f < 6) most = Math.max(most, s[i]); else bad = Math.max(bad, s[i]); return dB(bad / most) }
  for (const [name, p, limits, deep] of [['Saw', {}, [-88, -88, -80, -76, -70]], ['Pulse 30 %', { wave_1: PULSE, pulse_width: 30 }, [-88, -86, -80, -75, -70]], ['Triangle', { wave_1: TRIANGLE }, [-90, -90, -90, -90, -88]], ['Both with Sub', { wave_1: BOTH, sub_osc: 100 }, [-88, -86, -80, -74, -68], true],
    ['Saw, Drive 24', { drive: 24 }, [-70, -64, -58, -52, -46]], ['Saw, Drive 24, Resonance 90 at 2 kHz', { drive: 24, resonance: 90, cutoff: 2000 }, [-44, -38, -34, -31, -28]]]) {
    const got = KEYS.map(k => false_(p, k, deep)); got.forEach((x, i) => below(x, limits[i], `${name}, key ${KEYS[i]}`)); rows.push(`${name} ${got.map(x => x.toFixed(0)).join(' ')}`)
  }
  console.log(`# loudest false line in dB, C3 to C7 by octaves: ${rows.join('; ')}`)
  // What the smoothing of the edges and the averaging in Drive are worth.
  const rough = compile(swap('rest(a) {', 'rest(a) {\n\ta = 2;'), { sr: SR, params: plain }); rough.set('pitch', 96); rough.set('velocity', 127); rough.set('strike', 1); const s = fft(rough.process([], 40000)[0], 4000, N), f = hz(96) / SR * N; let bad = 0; for (let i = 20; i < 20000 / SR * N; i++) if (Math.abs(i / f - Math.round(i / f)) * f >= 6) bad = Math.max(bad, s[i]); above(dB(bad / Math.max(...s)), -45, 'without smoothing')
})
test('the filter stands where Cutoff says, falls by 24 or 12 dB an octave, and sings in tune', () => {
  // Quiet waves, so that nothing saturates. Against the open filter; a filter of four equal stages is 12 dB down at its cutoff, of two 6 dB.
  const quiet = swap('0.35 * push', '0.0004 * push')
  const level = (k, p) => line(note({ ...plain, wave_1: TRIANGLE, ...p }, { code: quiet }).on(k).run(0.5), hz(k)), rows = []
  for (const k of [36, 60, 84, 96]) for (const slope of [0, 1]) { const x = level(k, { slope, cutoff: hz(k) }) - level(k, { slope, cutoff: 18000 }); near(x, slope ? -6 : -12, 0.8, `key ${k}, slope ${slope}`); rows.push(f1(x)) }
  for (const slope of [0, 1]) { const x = level(84, { slope, cutoff: hz(48) }) - level(84, { slope, cutoff: hz(60) }); near(x, slope ? -12 : -24, 1.2, 'an octave') }
  const peak = [0, 40, 80].map(resonance => level(60, { resonance, cutoff: hz(60) }) - level(60, { resonance, cutoff: 18000 })); assert.ok(peak[1] > peak[0] + 5 && peak[2] > peak[1] + 8, `${peak}`)
  // Alone at Resonance 100: the pitch is Cutoff, and with Key Follow 100 it follows the keys. At 85 it does not sing.
  const sing = (cutoff, p = {}, k = 60, s = 1.6) => note({ ...plain, resonance: 100, cutoff, ...p }, { code: quiet }).on(k).run(s), off = []
  for (const f of [55, 110, 220, 440, 880, 1760, 3520, 7040, 12000]) { const y = sing(f, {}, 60, 3), c = cents(pitch(y, f, 2, 3), f); off.push(c); near(c, 0, 1, `sings at ${f} Hz`); above(dB(M.rms(y, 96000)), -30, `${f} Hz`) }
  for (const k of [36, 48, 72, 84, 96]) near(cents(pitch(sing(hz(60), { key_follow: 100 }, k), hz(k), 1, 1.6), hz(k)), 0, 1.5, `sings key ${k}`)
  below(dB(M.rms(sing(1000, { resonance: 85 }), 48000)), dB(M.rms(sing(1000), 48000)) - 25, 'silent at 85'); above(dB(M.rms(sing(1000, { resonance: 95 }), 48000)), -32, 'sings at 95')
  for (const sr of [44100, 96000]) near(cents(pitch(note({ ...plain, resonance: 100, cutoff: 2000 }, { code: quiet, sr }).on(60).run(1.5), 2000, 1, 1.5, sr), 2000), 0, 1, `${sr}`)
  // Filter Env 100 opens it by seven octaves.
  const up = 100 * 2 ** (7 * 0.6); near(cents(pitch(sing(100, { filter_env: 60, filter_attack: 0.3, filter_sustain: 100 }), up, 1, 1.6), up), 0, 3, 'Filter Env 60 is 4.2 octaves')
  console.log(`# at Cutoff, 24 and 12 dB, keys 36 to 96: ${rows.join(' ')} dB; peak at Resonance 0, 40, 80: ${peak.map(f1).join(', ')} dB; it sings 55 Hz to 12 kHz off by ${off.map(x => x.toFixed(2)).join(', ')} cents`)
})
test('the envelopes keep their times, begin where a note stands, and velocity counts as Velocity says', () => {
  const T = i => i / SR, when = (e, f) => T(e.findIndex(f))
  for (const attack of [0.3, 20, 400, 3000]) { const d = note({ ...plain, attack }).on(60); d.run(attack / 1000 * 1.2 + 0.01); near(when(d.env, x => x >= 0.999) * 1000, attack, 0.05 * attack + 0.8, `Attack ${attack}`) }
  for (const decay of [80, 1500]) { const d = note({ ...plain, decay, sustain: 0 }).on(60); d.run(decay / 1000); near(dB(d.env[Math.round(SR * decay / 2000)]), -30, 2, `Decay ${decay}`) }
  for (const sustain of [25, 70]) { const d = note({ ...plain, decay: 200, sustain }).on(60); d.run(0.6); near(d.env.at(-1), sustain / 100, 0.01) }
  for (const release of [20, 900]) { const d = note({ ...plain, release }).on(60); d.run(0.1); d.off().run(release / 2000); near(dB(d.env.at(-1)), -30, 2, `Release ${release}`); d.run(release / 1000); assert.equal(d.env.at(-1), 0, 'ends') }
  // Struck again while it rings, it rises from there. A key let go during a slow attack falls from there.
  const d = note({ ...plain, attack: 100, sustain: 50, decay: 100 }).on(60); d.run(0.6); const a = d.env.at(-1); d.on(60); d.run(0.01); assert.ok(d.env[0] > 0.95 * a && d.env.at(-1) > a); const s = note({ ...plain, attack: 4000, release: 500 }).on(60); s.run(0.5); const b = s.env.at(-1); s.off().run(0.01); assert.ok(s.env[0] <= b + 1e-9 && s.env.at(-1) < b)
  // Filter envelope: where the filter sings tells how far it is open.
  const sing = p => note({ ...plain, resonance: 100, cutoff: 200, filter_env: 40, ...p }, { code: swap('0.35 * push', '0.0004 * push') }).on(60), low = sing({ filter_attack: 0.3, filter_decay: 500, filter_sustain: 50 }).run(3), f = 200 * 2 ** (7 * 0.4 * 0.5); near(cents(pitch(low, f, 2, 3), f), 0, 5, 'Filter Sustain 50')
  const level = (touch, v) => dB(M.rms(note({ ...plain, touch }).on(60, v).run(0.3), 4800)), soft = [0, 50, 100].map(t => level(t, 20) - level(t, 127)); near(soft[0], 0, 0.01); assert.ok(soft[1] < -3 && soft[2] < soft[1] - 6, `${soft}`)
  console.log(`# velocity 20 against 127 at Velocity 0, 50, 100: ${soft.map(f1).join(', ')} dB`)
})
test('every preset is reached from its menu, sounds, stays within 3 dB of the others and below full scale, and ends', () => {
  assert.ok(presets.length >= 40); assert.equal(new Set(presets.map(p => p.name)).size, presets.length); for (const g of menus) assert.ok(presets.filter(p => p.group === g).length >= 6, g)
  const rows = [], tops = [], offsets = [], hands = new Set(), P = new Rig().params, valueOf = (k, v) => P[k].spec.parameter_enum ? P[k].spec.parameter_enum.indexOf(v) : v
  for (const p of [null, ...presets]) {
    const d = new Rig(), v = p?.values ?? {}; if (p) d.choose(p.group, p.name); d.run(0.1); const name = p?.name ?? 'as it opens'
    for (const [k, x] of Object.entries(v)) { if (typeof x === 'string') assert.ok(valueOf(k, x) >= 0, `${name}: ${k} ${x}`); assert.equal(d.params[k].value, valueOf(k, x), `${name}: ${k}`) }
    if (p) { for (const k of ['press_to', 'press_amt', 'slide_to', 'slide_amt', 'wheel_to', 'wheel_amt']) assert.ok(k in v, `${name} has its own ${k}`); assert.ok(v.press_to !== 'Off' && v.slide_to !== 'Off'); hands.add(['press', 'slide', 'side', 'wheel'].map(s => `${v[`${s}_to`]} ${v[`${s}_amt`]}`).join()) }
    const out = [], play = (keys, hold, rest) => { for (const k of keys) d.down(k, 92); if (v.press_to === 'Level' && v.press_amt > 0) d.press(64); out.push(d.run(hold)); for (const k of keys) d.up(k); d.press(0); out.push(d.run(rest)) }
    if (p && v.mode !== undefined && v.mode !== 'Poly') for (const k of p.group === 'basses' ? [28, 33, 40] : [60, 67, 72]) play([k], 0.45, 0.05)
    else if (p?.group === 'plucks') for (const c of [[60, 63, 67], [58, 62, 65], [56, 60, 63]]) play(c, 0.3, 0.1)
    else { const slow = (v.attack ?? 12) > 150; play([48, 55, 60, 63], slow ? 2 : 0.9, 0.1); if (!slow) play([46, 53, 58, 62], 0.8, 0.1) }
    const y = [0, 1].map(c => M.concat(...out.map(o => o[c]))); assert.ok(M.finite(...y)); rows.push([name, loudness(y)]); offsets.push(Math.max(...y.map(c => Math.abs(M.mean(c)))) / M.rms(y[0])); below(offsets.at(-1), 0.02, `${name}, offset`)
    // The worst that hands can do: ten notes as hard as they go, all pressed fully.
    d.press(127); for (const k of TEN) d.down(k, 127); tops.push(dB(top(d.run(0.5)))); below(tops.at(-1), -0.17, name)
    d.press(0); for (const k of TEN) d.up(k); d.set('release', 60); d.run(1.2); assert.equal(d.playing, 0, `${name} ends`); assert.deepEqual(d.errors(), [])
  }
  const l = rows.map(r => r[1]); below(Math.max(...l) - Math.min(...l), 3); above(hands.size, 40, 'different hands')
  console.log(`# ${presets.length} presets, ${hands.size} different sets of gestures, loudness ${f1(Math.min(...l))} to ${f1(Math.max(...l))} LUFS; ten notes at 127 with full pressure peak at ${f1(Math.min(...tops))} to ${f1(Math.max(...tops))} dBFS; largest mean ${(100 * Math.max(...offsets)).toFixed(2)} % of the level`)
})
test('no knob position passes full scale, gets stuck or leaves an offset: 30 random settings at their ends, ten notes at 127, full pressure', () => {
  let s = 7; const rnd = () => (s = (s * 1664525 + 1013904223) >>> 0) / 4294967296; let most = 0, muted = 0
  for (let i = 0; i < 30; i++) {
    const d = new Rig(); for (const [id, c] of Object.entries(d.params)) if (!menus.includes(id)) { const lo = c.spec.parameter_mmin ?? 0, hi = c.spec.parameter_enum ? c.spec.parameter_enum.length - 1 : c.spec.parameter_mmax; d.set(id, rnd() < 0.4 ? lo : rnd() < 0.7 ? hi : lo + (hi - lo) * rnd()) }
    const slide = rnd() < 0.5 ? 127 : 0, wheel = rnd() < 0.5 ? 127 : 0, keys = TEN.map(k => k + Math.floor(rnd() * 24) - 12)
    const play = () => {
      d.press(127).slide(slide).cc(1, wheel)
      for (const k of keys) d.down(k, 127)
      const y = d.run(0.4); assert.ok(M.finite(...y)); return top(y)
    }
    d.set('attack', 5)
    // At landing only pressure and the wheel can move Level. Check intentional silence, then play the same keys audibly.
    const level = source => d.params[`${source}_to`].value === GOAL.Level ? d.params[`${source}_amt`].value : 0
    if (d.params.rest.value + level('press') + (wheel ? level('wheel') : 0) <= 0) {
      assert.equal(play(), 0, `setting ${i} mutes`); muted++
      d.cc(120, 0); d.set('rest', 100)
      for (const source of ['press', 'wheel']) if (level(source) < 0) d.set(`${source}_amt`, 0)
    }
    const peak = play(); most = Math.max(most, peak); above(peak, 0.00001, `setting ${i} sounds`)
    for (const [id, v] of [['release', 60], ['echo', 0], ['echo_time', 0]]) d.set(id, v)
    // Return the wheel too. When routed to Ring it can extend the release sixfold.
    d.press(0).cc(1, 0).cc(120, 0); d.run(1); assert.equal(d.playing, 0, `setting ${i}`); d.run(6); assert.equal(top(d.run(0.1)), 0, `setting ${i}`)
  }
  assert.ok(muted > 0); below(most, 0.98); console.log(`# ${muted} muted settings also checked at full Rest Level, highest peak ${dB(most).toFixed(2)} dBFS`)
})
test('1, 4, 8, 16 and 24 notes, every finger with its own pressure, slide and bend: each finger moves its own note and no other', () => {
  const rows = [], KEYS = [48, 55, 60, 64, 67, 71, 74, 79, 52, 57, 62, 65, 69, 72, 76, 81, 50, 53, 59, 77, 83, 84, 86, 88]
  for (const n of [1, 4, 8, 16, 24]) {
    // Channels 2 to 16, as Push hands them out. From the 16th note on, two notes share a channel, and with it bend and slide.
    const keys = KEYS.slice(0, n), channel = i => 1 + i % 15, finger = i => ({ press: 10 + i * 37 % 110, slide: 64 + (i * 29 % 100) - 50, bend: (i * 7 % 9 - 4) / 2 })
    const play = act => { const d = ready({ ...dry, cutoff: 900, balance: 50, wave_2: SAW, press_amt: 60, slide_amt: 60 }); keys.forEach((k, i) => d.slide(64, channel(i)).bend(0, channel(i)).press(0, channel(i)).down(k, Math.min(127, 60 + 3 * i), channel(i))); d.run(0.1); keys.forEach((k, i) => { const f = finger(i); d.press(f.press, channel(i)).slide(f.slide, channel(i)).bend(f.bend, channel(i)) }); d.run(0.1); act?.(d); const y = d.run(0.2, { each: true }); assert.ok(M.finite(...y)); below(top(y), 0.98); return d }
    const calm = play(); assert.equal(calm.playing, n); assert.equal(calm.of(48).dsp.told.pitch, 48, 'the lowest note is kept')
    // Every voice was told its own finger, and sounds at its own bend.
    keys.forEach((k, i) => { const v = calm.of(k); const last = keys.map((_, j) => j).filter(j => channel(j) === channel(i)).at(-1), f = finger(last), t = v.dsp.told; near(t.bright, 0.6 * f.press / 127, 0.001, `pressure of key ${k}`); near(t.peak, 0.6 * (f.slide - 64) / 127, 0.001, `slide of key ${k}`); near(t.bend ?? 0, f.bend, 0.01, `bend of key ${k}`)
      const y = calm.each[calm.poly.voices.indexOf(v)], want = hz(k + (t.bend ?? 0)); near(cents(pitch(y, want, 0, 0.2), want), 0, 3, `${n} notes, key ${k} sounds`) })
    if (n <= 15) assert.equal(new Set(keys.map(k => calm.of(k).dsp.told.bright)).size, n)
    for (const i of n === 1 ? [0] : [0, n >> 1, n - 1]) {
      const d = play(d => d.press(127, channel(i)).slide(20, channel(i)).bend(5, channel(i))); let own = 0, same = 0
      d.poly.voices.forEach((v, j) => { if (!v.dsp.told.velocity) return; const mine = channel(keys.indexOf(v.dsp.told.pitch)) === channel(i), diff = M.peak(d.each[j].map((x, m) => x - calm.each[j][m])); if (mine) { own++; above(diff, 0.01, `finger ${i} moves its note`) } else { same++; assert.equal(diff, 0, `finger ${i} of ${n} leaves key ${v.dsp.told.pitch} alone`) } })
      assert.ok(own >= 1); assert.equal(own + same, n); if (i === n - 1) rows.push(`${n}: ${same} of ${same} others to the bit the same`)
    }
  }
  // Pressure for each key of one channel, as controllers without MPE send it. Channel 1 speaks for all.
  const d = ready(dry); d.down(60).down(64).touch(60, 127); assert.equal(d.of(60).dsp.told.bright, 0.45); assert.equal(d.of(64).dsp.told.bright ?? 0, 0); d.press(127); assert.equal(d.of(64).dsp.told.bright, 0.45)
  console.log(`# one finger moved, ${rows.join('; ')}`)
})
test('what pressure, slide and the rest can do: Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring', () => {
  const go = (to, x, p = {}, source = 'press', s = 0.4) => { const d = ready({ ...dry, press_to: 0, slide_to: 0, side_to: 0, strip_to: 0, wheel_to: 0, [`${source}_to`]: GOAL[to], [`${source}_amt`]: 100, ...p }); d.slide(64, 1); d.down(60, 100, 1); d.run(0.05); if (source === 'press') d.press(x, 1); if (source === 'slide') d.slide(x, 1); if (source === 'side') d.bend(x, 1); if (source === 'strip') d.bend(x, 0); if (source === 'wheel') d.cc(1, x); d.run(0.15); return both(d.run(s)) }, dark = { cutoff: 500 }
  const bright = [0, 64, 127].map(x => centre(go('Bright', x, dark), 0)); assert.ok(bright[1] > 1.5 * bright[0] && bright[2] > 1.5 * bright[1], `${bright}`); below(centre(go('Bright', 127, { cutoff: 4000, press_amt: -100 }), 0), 0.6 * centre(go('Bright', 0, { cutoff: 4000 }), 0), 'a negative depth')
  const level = [0, 40, 80, 127].map(x => dB(M.rms(go('Level', x, { press_amt: 90, rest: 10 })))); level.reduce((a, b) => { above(b, a + 2, `Level follows the finger: ${level}`); return b }); above(level[3] - level[0], 15); below(dB(M.rms(go('Level', 127, { press_amt: -100 }))), -80, 'Level at -100 mutes'); near(dB(M.rms(go('Level', 127)) / M.rms(go('Level', 0))), 6.02, 0.1, 'Level doubles'); below(M.peak(go('Level', 0, { rest: 0 })), 1e-6, 'Rest Level 0 is silent'); near(dB(M.rms(go('Bright', 0, { rest: 50 })) / M.rms(go('Bright', 0))), -6.02, 0.1, 'Rest Level counts whatever Press is led to')
  const shake = course(go('Shake', 127, dark, 'press', 1), 60).map(x => x[1]), deep = 50 * (Math.max(...shake) - Math.min(...shake)); near(deep, 60, 4, 'Shake'); const calm = course(go('Shake', 0, dark, 'press', 1), 60).map(x => x[1]); below(Math.max(...calm) - Math.min(...calm), 0.01)
  const sung = (x, source) => line(go('Reson', x, { cutoff: hz(79) }, source), 3 * hz(60), 0); above(sung(127, 'press'), sung(0, 'press') + 12, 'Reson by pressure'); above(sung(127, 'slide'), sung(64, 'slide') + 9, 'Reson by slide')
  const split = x => { const y = go('Detune', x, { balance: 0, wave_2: SAW }, 'press', 2), at = c => line(y, 4 * hz(60) * 2 ** (c / 1200), 0); return Math.max(at(27), at(28), at(29)) - at(0) }; above(split(127), split(0) + 20, 'Detune, although only one oscillator is up')
  const second = x => line(go('Pulse', x, { wave_1: PULSE }), 2 * hz(60), 0) - line(go('Pulse', x, { wave_1: PULSE }), hz(60), 0); below(second(0), -50, 'a square has no second harmonic'); above(second(127), -12); above(centre(go('Pulse', 127, { wave_1: TRIANGLE }), 0), 1.5 * centre(go('Pulse', 0, { wave_1: TRIANGLE }), 0), 'Pulse on a triangle')
  const third = x => line(go('Drive', x, { wave_1: TRIANGLE }), 3 * hz(60), 0) - line(go('Drive', x, { wave_1: TRIANGLE }), hz(60), 0); above(third(127), third(0) + 6, 'Drive'); near(dB(M.rms(go('Drive', 127)) / M.rms(go('Drive', 0))), 0, 2.5, 'Drive is not a level knob')
  const waves = (x, p, s = 'press') => { const y = go('Wobble', x, { wobble_to: LEVEL, wobble_rate: 5, ...p }, s, 1), e = Array.from({ length: 100 }, (_, i) => M.rms(y, i * 480, i * 480 + 480)); return dB(Math.max(...e) / Math.min(...e)) }; below(waves(0), 1.5); above(waves(127), 15); above(waves(127, {}, 'wheel'), 15)
  for (const [s, x, want] of [['press', 127, 12], ['slide', 127, 12 * 63 / 127], ['slide', 0, -12 * 64 / 127], ['side', 7, 7], ['side', -3.5, -3.5], ['strip', 2, 2], ['wheel', 127, 12]]) near(cents(pitch(go('Pitch', x, {}, s), hz(60 + want), 0, 0.4), hz(60 + want)), 0, 1, `Pitch by ${s}`)
  // Ring: how fast a pluck fades, in dB a second.
  const fades = (x, s = 'slide') => { const y = go('Ring', x, { decay: 1500, sustain: 0 }, s); return dB(M.rms(y, 0, 4800) / M.rms(y, 14400, 19200)) / 0.3 }, tail = [0, 64, 127].map(x => fades(x)); near(tail[1], 40, 3); above(tail[0], 4 * tail[1], 'slide down damps'); below(tail[2], 0.3 * tail[1], 'slide up lets it ring')
  const side = [-2, 0, 2].map(x => centre(go('Bright', x, { cutoff: 1500 }, 'side'), 0)); assert.ok(side[0] < 0.7 * side[1] && side[2] > 1.4 * side[1], `left dark, right bright: ${side}`)
  console.log(`# pressure 0, half, full on Bright moves the middle of the sound to ${bright.map(x => x.toFixed(0)).join(', ')} Hz; on Level at 90: ${level.map(f1).join(', ')} dB for 0, 40, 80, 127; Shake ${deep.toFixed(0)} cents`)
})
test('one key plays a chord, a strum follows, and the finger on the key moves every note of it and no other', () => {
  const d = ready({ chord: 4 }), told = () => d.poly.voices.filter(v => v.dsp.told.velocity).map(v => [v.dsp.told.pitch, v.dsp.told.bright ?? 0]).sort((a, b) => a[0] - b[0])
  d.down(48, 90, 1); d.down(60, 90, 2); d.press(127, 2); assert.deepEqual(told(), [[48, 0], [52, 0], [55, 0], [60, 0.45], [64, 0.45], [67, 0.45]]); d.up(60, 2); d.up(48, 1); assert.deepEqual(told(), [])
  d.set('strum', 100); d.down(48); d.run(0.05); assert.equal(told().length, 1); d.run(0.2); assert.equal(told().length, 3); d.up(48); d.set('release', 60); d.run(1); assert.equal(d.playing, 0)
  d.choose('pads', presets[0].name); assert.equal(d.params.chord.value, 4, 'a preset leaves the chord to the player'); assert.equal(d.params.strum.value, 100)
  // Every chord of the menu, each with ten keys at once, below full scale.
  const many = d.params.chord.spec.parameter_enum.length; let most = 0; for (let c = 1; c < many; c++) { const e = ready({ chord: c, spread: c % 3 }); e.press(127); for (const k of TEN) e.down(k, 127); const y = e.run(0.15); assert.ok(e.playing > 9); most = Math.max(most, top(y)); assert.deepEqual(e.errors(), []) } below(most, 0.98)
})
test('strummed notes measure slide from the original landing even when the finger moves before they start', () => {
  for (const strum of [100, -100]) {
    const d = ready({ chord: 4, strum })
    d.slide(64, 1).down(60, 90, 1).slide(120, 1).bend(3, 1).press(127, 1)
    d.clock.advance(210)
    for (const pitch of [60, 64, 67]) {
      const t = d.of(pitch).dsp.told
      near(t.peak ?? 0, 0.8 * (120 - 64) / 127, 0.001, `slide of ${pitch}`)
      near(t.bend ?? 0, 3, 0.01)
      near(t.bright ?? 0, 0.45, 0.001)
    }
  }
})
test('strummed notes under the pedal keep their finger when its MPE channel is reused', () => {
  const d = ready({ chord: 4, strum: 100 })
  d.cc(64, 127).slide(64, 1).down(60, 90, 1).slide(120, 1).bend(3, 1).up(60, 1)
  d.slide(32, 1).bend(-3, 1).press(127, 1).down(72, 90, 1).bend(1, 0)
  d.clock.advance(210)
  for (const pitch of [60, 64, 67]) {
    const t = d.of(pitch).dsp.told
    near(t.bend ?? 0, 4, 0.01, `released finger plus strip on ${pitch}`)
    near(t.peak ?? 0, 0.8 * (120 - 64) / 127, 0.001)
    assert.equal(t.bright ?? 0, 0)
  }
  d.cc(64, 0)
  for (const pitch of [60, 64, 67]) assert.equal(d.of(pitch), undefined)
  for (const pitch of [72, 76, 79]) near(d.of(pitch).dsp.told.bend, -2, 0.01)
})
test('one voice: Mono strikes every key anew, Legato slides without a new blow, Glide takes its time, Priority decides, let go returns', () => {
  const q = { ...dry, wave_1: TRIANGLE, cutoff: 3000 }, line_ = p => { const d = ready({ ...q, ...p }); return d }, keys = d => d.poly.voices.filter(v => v.dsp.told.velocity).map(v => v.dsp.told.pitch)
  for (const mode of [MONO, LEGATO]) { const d = line_({ mode, decay: 150, sustain: 10 }); d.down(60, 100); d.run(0.5); const a = M.rms(d.run(0.05)[0]); d.down(67, 100); d.run(0.01); const b = M.rms(d.run(0.05)[0]); assert.equal(d.playing, 1); assert.deepEqual(keys(d), [67]); if (mode === MONO) above(b, 3 * a, 'Mono strikes again'); else near(dB(b / a), 0, 1.5, 'Legato does not'); d.up(67); assert.deepEqual(keys(d), [60], 'back to the key that is still down'); d.up(60); assert.deepEqual(keys(d), []) }
  for (const [priority, want] of [[0, 55], [1, 48], [2, 64]]) { const d = line_({ mode: LEGATO, priority }); d.down(48).down(64).down(55); assert.deepEqual(keys(d), [want], `priority ${priority}`) }
  const slide = (p, gap) => { const d = line_({ glide: 300, ...p }); d.down(48); d.run(0.4); if (gap) { d.up(48); d.run(gap) } d.down(60); return course(d.run(0.5)[0], 60) }, at = (c, t) => c.reduce((a, b) => Math.abs(b[0] - t) < Math.abs(a[0] - t) ? b : a)[1]
  const s = slide({ mode: LEGATO }); near(at(s, 0.1), -12 * Math.exp(-1), 0.5, 'a third of the time'); near(at(s, 0.3), -0.6, 0.25, 'at Glide'); near(at(slide({ mode: LEGATO }, 0.2), 0.02), 0, 0.05, 'after a rest Legato does not slide'); near(at(slide({ mode: LEGATO, glide: 0 }), 0.03), 0, 0.05)
  below(at(slide({ mode: MONO }, 0.01), 0.05), -5, 'Mono slides from the last note'); const p = line_({ glide: 300 }); p.down(48); p.run(0.2); p.up(48); p.down(48); p.run(0.2); assert.ok(keys(p).length === 1)
  const c = line_({ mode: LEGATO, width: 100 }); c.down(84); const [l, r] = c.run(0.2); assert.deepEqual(l, r, 'one voice stands in the middle'); const w = line_({ width: 100 }); w.down(60); const [a, b] = w.run(0.2); above(Math.abs(dB(M.rms(a) / M.rms(b))), 0.5); const n = line_({ width: 100 }); n.down(36); const [e, f] = n.run(0.2); assert.deepEqual(e, f, 'low notes too')
})
test('Vibrato, Filter LFO and Wobble run at their depth and rate, in time with the Set, and begin again after a rest', () => {
  const y = (p, s = 2, act) => { const d = ready({ ...dry, cutoff: 500, ...p }); act?.(d); d.down(60); d.run(0.8); return both(d.run(s)) }, dips = x => { const e = Array.from({ length: Math.floor(x.length / 240) }, (_, i) => M.rms(x, i * 240, i * 240 + 240)), m = (Math.max(...e) + Math.min(...e)) / 2; let n = 0; for (let i = 1; i < e.length; i++) if (e[i - 1] < m && e[i] >= m) n++; return n }
  const v = course(y({ vibrato: 50, vibrato_rate: 5 }), 60), c = v.map(x => 100 * x[1]); near(Math.max(...c), 50, 3); near(Math.min(...c), -50, 3); let ups = 0; for (let i = 1; i < c.length; i++) if (c[i - 1] < 0 && c[i] >= 0) ups++; near(ups, 10, 1, 'five a second')
  const square = { wobble: 100, wobble_to: LEVEL, wobble_shape: 2 }; near(dips(y({ ...square, wobble_rate: 3 })), 6, 1); for (const [sync, tempo, want] of [[3, 120, 4], [4, 120, 8], [4, 90, 6], [5, 120, 12], [6, 120, 16], [2, 120, 2], [1, 120, 1]]) near(dips(y({ ...square, wobble_sync: sync }, 2, d => d.setTempo(tempo))), want, 1, `Sync ${sync} at ${tempo}`)
  const octave = course(y({ wobble: 100, wobble_to: PITCH, wobble_rate: 1 }, 1.5), 60).map(x => x[1]); near(Math.max(...octave), 12, 0.3); near(Math.min(...octave), -12, 0.3)
  const sweep = p => { const x = y({ resonance: 60, ...p }, 2), e = Array.from({ length: 60 }, (_, i) => centre(x, i * 1400, 2048)); return Math.max(...e) / Math.min(...e) }; below(sweep({}), 1.1); above(sweep({ wobble: 60, wobble_rate: 1 }), 2); above(sweep({ lfo_filter: 100, vibrato_rate: 1 }), 2)
  // Whenever the first key after a rest comes, the wave starts with it.
  const phrase = gap => { const d = ready({ ...dry, ...square, wobble_shape: 1, wobble_rate: 2 }); d.run(gap); d.down(60); const x = both(d.run(0.6)); return Array.from({ length: 60 }, (_, i) => M.rms(x, i * 480, i * 480 + 480)) }, a = phrase(0.011), b = phrase(0.249); a.forEach((x, i) => { if (i > 2) near(x, b[i], 0.02) }); const two = ready({ ...dry, ...square }); two.down(60); const n = two.shared.dsp.told.again; two.down(64); assert.equal(two.shared.dsp.told.again, n, 'the second key leaves it alone'); two.up(60).up(64); two.down(62); assert.equal(two.shared.dsp.told.again, n + 1)
  const dice = y({ wobble: 100, wobble_to: PITCH, wobble_shape: 3, wobble_rate: 10 }, 2), steps = new Set(course(dice, 60).map(x => Math.round(x[1] * 2))); above(steps.size, 8, 'Random')
})
test('Chorus and Room widen, Echo keeps the tempo and changes sides, Output is in dB, the limiter holds', () => {
  const play = (p, s = 0.5, act) => { const d = ready({ ...dry, cutoff: 2000, ...p }); act?.(d); d.down(60, 110); return d.run(s) }, wide = ([a, b]) => M.rms(a.map((v, i) => v - b[i])) / M.rms(a)
  assert.equal(wide(play({})), 0); above(wide(play({ chorus: 100 })), 0.3); above(wide(play({ room: 100 })), 0.05)
  // Echo of a tick: where it comes back, and on which side after a note from the left.
  const echo = (p, tempo) => { const d = ready({ ...dry, sustain: 0, decay: 20, release: 20, echo: 60, ...p }); d.setTempo(tempo); d.run(0.6); d.down(60, 110); d.run(0.02); d.up(60); const [l] = d.run(2.2), e = Array.from({ length: 220 }, (_, i) => M.rms(l, i * 480, i * 480 + 480)); let best = 8; for (let i = 8; i < 218; i++) if (e[i] > e[best]) best = i; return best / 100 + 0.02 }
  for (const [time, tempo, want] of [[0, 120, 0.125], [1, 120, 0.1667], [2, 120, 0.25], [3, 120, 0.375], [4, 120, 0.5], [5, 120, 0.75], [3, 80, 0.5625], [5, 40, 1.125], [4, 30, 1], [5, 20, 1.125], [6, 75, 0.125], [8, 270, 0.375], [11, 170, 1]]) near(echo({ echo_time: time }, tempo), want, 0.021, `Echo Time ${time} at ${tempo}`)
  const gone = ready({ ...dry, room: 100, release: 20 }); gone.down(60, 110); gone.run(0.3); gone.up(60); gone.run(0.3); const a = M.rms(gone.run(0.1)[0]); gone.run(0.6); near(dB(M.rms(gone.run(0.1)[0]) / a), -30, 8, 'the room rings about 1.4 s')
  const level = x => dB(M.rms(play({ level: x })[0], 9600)); near(level(0) - level(-12), 12, 0.1); near(level(6) - level(0), 6, 0.2)
  const loud = ready({ ...dry, level: 12 }); for (const k of TEN) loud.down(k, 127); const y = loud.run(1); below(top(y), 0.98); above(loud.hero.g.M.limit, 0.2, 'the limiter says so'); below(play({}, 1).length && M.peak(play({})[0]), 0.7, 'one note never reaches it')
  // It turns down evenly: a held loud chord keeps its shape, no pumping of more than 3 dB after the first tenth of a second.
  const e = Array.from({ length: 16 }, (_, i) => dB(M.rms(y[0], 4800 + i * 2400, 7200 + i * 2400))); below(Math.max(...e) - Math.min(...e), 4)
})
test('no click when a voice is taken, a key is let go, a key repeats or a control jumps', () => {
  // A click is a jump of the fourth difference. The notes are dark triangles, so that it would stand out.
  const rough = (x, a = 0, b = x.length) => { let m = 0; for (let i = Math.max(4, a); i < b; i++) m = Math.max(m, Math.abs(x[i] - 4 * x[i - 1] + 6 * x[i - 2] - 4 * x[i - 3] + x[i - 4])); return m }
  const dark = { ...dry, wave_1: TRIANGLE, cutoff: 900, attack: 8, release: 60 }, play = (act, p = {}) => { const d = ready({ ...dark, ...p }); d.down(33, 100, 1).down(57, 100, 2); d.run(0.4); act(d); return rough(d.run(0.12)[0]) }
  const calm = play(() => {}), hit = rough(ready(dark).down(33, 127).down(57, 127).run(0.12)[0]), rows = { 'new note': play(d => d.down(64, 127, 3)), 'let go': play(d => d.up(33, 1).up(57, 2)), repeat: play(d => d.down(57, 127, 2)), 'full pressure': play(d => d.press(127, 1)), 'full slide': play(d => d.slide(127, 1)), 'bend by 2': play(d => d.bend(2, 2)), 'Shake to full': play(d => d.press(127, 1), { press_to: 4 }), 'Level to full': play(d => d.press(127, 1), { press_to: 3 }) }
  const settled = {}; for (const [id, to] of [['cutoff', 200], ['cutoff', 4000], ['resonance', 60], ['balance', 100], ['wave_1', PULSE], ['detune', 60], ['drive', 24], ['sustain', 10], ['width', 100], ['slope', 1], ['sub_osc', 60], ['level', -24], ['chorus', 100], ['echo', 100], ['room', 100], ['key_follow', 100], ['press_amt', -100], ['wobble', 100], ['tune', 5]]) {
    const d = ready({ ...dark, wave_2: TRIANGLE, wobble_to: LEVEL }).down(33, 100).down(57, 100); d.press(80); d.run(0.4); const x = d.run(0.12)[0]; d.set(id, to); const y = d.run(0.12)[0], z = d.run(0.12)[0], name = `${id} to ${to}`; rows[name] = rough(y); settled[name] = Math.max(rough(x), rough(z)) }
  for (const [k, v] of Object.entries(rows)) below(v, 3 * Math.max(hit, settled[k] ?? 0), k)
  // A step of -60 dBFS would be six times as rough as that, so it could not hide.
  above(6 * 10 ** (-60 / 20), 2 * hit); below(calm, 1.1 * hit)
  // 17 notes on 16 voices: one of them gives way, and it goes over to its new pitch without a jump.
  const { chorus, echo, room, ...lone } = dark, steal = (code = voiceCode()) => { const v = note(lone, { code }).on(45, 127), x = v.run(0.41), y = M.concat(x.slice(-8), v.on(81, 60).run(0.02)); return rough(y) / rough(note(lone, { code }).on(81, 127).run(0.05)) }, soft = steal(), hard = steal(swap('if (!alive) {', 'if (hit) {')); below(soft, 3); above(hard, 10 * soft, 'a voice that begins from nothing')
  console.log('# roughness against a hard blow:', Object.entries(rows).map(([k, v]) => `${k} ${(v / Math.max(hit, settled[k] ?? 0)).toFixed(2)}`).join(', '), `; taking a voice ${soft.toFixed(1)}, if it began from nothing ${hard.toFixed(0)}`)
})
test('rest is silent and free: voices switch off, the effects sleep, a held note that has died away stops counting', () => {
  const d = new Rig(); d.run(0.7); assert.equal(d.playing, 0); const before = d.ran; assert.equal(top(d.run(1)), 0); assert.equal(d.ran, before, 'silent voices cost nothing')
  d.set('echo_time', 0); d.down(60, 100).down(64, 100); d.run(0.2); assert.equal(d.playing, 2); d.up(60).up(64); d.run(1.8); assert.equal(d.playing, 0); d.run(6); const ran = d.ran; assert.equal(top(d.run(0.5)), 0); assert.equal(d.ran, ran)
  const h = ready({ decay: 300, sustain: 0 }); h.down(60, 100); h.run(1.5); assert.equal(h.playing, 0, 'held, but gone'); h.up(60); h.down(60, 100); above(top(h.run(0.1)), 0.02)
  d.set('cutoff', 2000); d.set('drive', 3); d.run(1); assert.equal(d.playing, 0, 'turning a control does not keep voices awake')
})
test('pedal, repeated keys and more notes than voices: nothing hangs, the bass stays, the pedal lets go at once', () => {
  const d = ready({ release: 60 }); d.cc(64, 127); d.down(48).down(60); d.run(0.1); d.up(48).up(60); d.run(0.5); assert.equal(d.playing, 2, 'kept by the pedal'); above(M.rms(d.run(0.1)[0]), 0.01)
  d.down(48); d.run(0.05); assert.equal(d.playing, 2, 'the same key uses its own voice'); d.cc(64, 0); d.run(0.3); d.up(48); d.run(1.2); assert.equal(d.playing, 0)
  const b = ready(dry); b.down(31, 110); b.run(0.05); for (let k = 0; k < 31; k++) { b.down(60 + k, 60); b.run(0.01) } assert.equal(b.playing, 24); above(line(b.run(0.4)[0], hz(31), 0), -40, 'the bass was taken'); for (let k = 0; k < 31; k++) b.up(60 + k); b.up(31); b.run(2); assert.equal(b.playing, 0)
  const s = ready(); s.cc(64, 127); for (const k of TEN) s.down(k).up(k); s.cc(123, 0); s.run(2); assert.equal(s.playing, 0, 'all notes off')
  const o = ready(); o.down(60); o.run(0.1); o.power(0); o.run(2); assert.equal(o.playing, 0, 'switched off'); o.power(1); o.down(62); o.run(0.1); assert.equal(o.playing, 1)
  // With a low Rest Level and Press To on Level, the note nobody presses gives way before the one that is pressed.
  const q = ready({ ...dry, press_to: 3, press_amt: 90, rest: 10 }); for (let k = 0; k < 24; k++) { q.down(40 + k, 100, k % 15 + 1); } for (let c = 1; c < 16; c++) if (c !== 6) q.press(120, c); q.run(0.05); q.down(90, 100, 6); assert.ok(!q.of(45) !== !q.of(60), 'one of the two quiet ones'); for (let k = 0; k < 24; k++) if (k % 15 !== 5) assert.ok(q.of(40 + k), `key ${40 + k}`)
})
test('bad input: broken bytes, notes at the ends of the keyboard, NaN and floods of notes leave a clean, silent instrument', () => {
  const d = ready(); for (const b of [NaN, undefined, -5, 300, 'x', 0xf8, 0xfe, 60, 60, 0xf0, 1, 2, 0xf7, 3, 0xc0, 5, 0x90]) d.send(b); d.run(0.1); assert.equal(d.playing, 0); assert.deepEqual(d.errors(), [])
  for (const k of [0, 1, 126, 127]) { d.down(k, 127); const y = d.run(0.1); assert.ok(M.finite(...y) && top(y) < 0.98, `key ${k}`); d.up(k) }
  d.run(2); d.send(0x90, 60, 100, 64, 100, 60, 0, 64, 0); d.run(2); assert.equal(d.playing, 0, 'running status')
  const v = note({ resonance: 100, drive: 24 }); v.on(60); for (const [id, x] of [['pitch', 1e9], ['bend', -500], ['bright', 50], ['peak', 50], ['velocity', 1e6], ['swell', -9]]) { v.set(id, x); assert.ok(M.finite(v.run(0.05)), id) } const n = note(); n.on(60); assert.ok(M.finite(n.run(0.1, new Float64Array(4800).fill(NaN))), 'the shared LFO is broken')
  // Not a number from one voice must not stay in the effects.
  const b = compile(busCode(), { sr: SR, params: { chorus: 50, echo: 50, room: 50 } }), nan = new Float64Array(4800).fill(NaN), sine = M.sine(200, 4800), ones = new Float64Array(SR).fill(0.5); b.process([sine, sine], 4800); b.process([nan, sine], 4800); b.process([sine, nan], 4800); const z = b.process([sine, sine], 4800); assert.ok(M.finite(z[0], z[1]) && M.peak(z[0]) > 0.01)
  const c = compile(busCode(), { sr: SR, params: { echo: 0, room: 0 } }).process([ones, ones], SR); below(Math.abs(c[0].at(-1)), 1e-4, 'a constant does not pass')
  const f = ready(); let most = 0; for (let i = 0; i < 1500; i++) { const k = 30 + i * 7 % 60; f.down(k, 1 + i * 13 % 127, i % 16); if (i % 3) f.up(k, i % 16); f.cc(74, i % 128, i % 16); f.press(i * 5 % 128, i % 16); f.bend(i % 9 - 4, i % 16); if (i % 10 === 0) { const y = f.run(0.002); assert.ok(M.finite(...y)); most = Math.max(most, top(y)) } }
  below(most, 0.98); for (let c = 0; c < 16; c++) for (let k = 30; k < 90; k++) f.up(k, c); f.cc(123, 0); f.run(2); assert.equal(f.playing, 0); assert.deepEqual(f.errors(), [])
})
test('a saved Set opens as it was: stored menus do not call their preset again, later choices do, and the other menus go back to the line', () => {
  const saved = values => { const f = open('synth_lite'), doc = structuredClone(f.doc); for (const b of boxes(doc.patcher)) if (b.varname in values && b.saved_attribute_attributes) b.saved_attribute_attributes.valueof.parameter_initial = [values[b.varname]]; return new Rig({}, { doc, files: f.files }) }
  const d = saved({ pads: 1, cutoff: 4400, chorus: 33, wave_1: 1 }); assert.equal(d.params.cutoff.value, 4400); assert.equal(d.params.pads.value, 1); assert.equal(d.poly.voices[5].dsp.told.cutoff, 4400); assert.equal(d.poly.voices[0].dsp.told.wave_1, 1); assert.equal(d.behind.dsp.told.chorus, 33)
  d.set('pads', 1); assert.equal(d.params.cutoff.value, 4400, 'the same choice again'); const p = presets.filter(x => x.group === 'leads')[1]; d.choose('leads', p.name); assert.equal(d.params.cutoff.value, p.values.cutoff); assert.equal(d.poly.voices[15].dsp.told.cutoff, p.values.cutoff); assert.equal(d.params.pads.value, 0); assert.equal(d.params.mode.value, LEGATO)
  const q = presets.find(x => x.group === 'pads' && !('mode' in x.values)); d.choose('pads', q.name); assert.equal(d.params.mode.value, POLY, 'what a preset does not name goes back to where it opens')
  // What was sounding goes on through a change of preset, below full scale.
  d.down(48, 127).down(60, 127); let most = 0; for (const g of menus) for (let i = 1; i <= 8; i++) { d.set(g, i); const y = d.run(0.05); assert.ok(M.finite(...y)); most = Math.max(most, top(y)) } below(most, 0.98); assert.deepEqual(d.errors(), [])
})
test('same sound at 44.1, 48 and 96 kHz; every control is heard', () => {
  const l = [44100, 48000, 96000].map(sr => { const d = new Rig({ sr }); d.run(0.7); d.down(48, 110); d.run(0.1); return dB(M.rms(d.run(0.5)[0])) }); near(l[0], l[1], 0.3); near(l[2], l[1], 0.3)
  const base = { wave_1: BOTH, sub_osc: 20, hiss: 20, lfo_filter: 20, vibrato: 10, wobble: 40, chorus: 30, echo: 30, echo_time: 0, room: 30, glide: 30, strum: 20, chord: 4, press_amt: 60, wheel_to: 7, strip_to: 2, cutoff: 1500 }
  const y = p => { const d = ready({ ...base, ...p }); d.press(80); d.slide(20); d.cc(1, 90); d.bend(-1); d.down(52, 90, 1); d.run(0.03); d.down(59, 70, 2); d.bend(1, 1); d.press(60, 1); d.slide(90, 1); const a = d.run(0.35); d.up(52, 1); const b = d.run(0.15); return M.concat(a[0], b[0], a[1], b[1]) }
  const quiet = [], against = {}; for (const [id, c] of Object.entries(new Rig().params)) {
    if (menus.includes(id)) continue
    const more = id === 'priority' ? { mode: 1 } : id === 'glide' ? { mode: 2 } : id === 'slide_curve' ? { slide_amt: 100 } : id === 'wobble_rate' ? { wobble_sync: 0 } : {}, key = JSON.stringify(more), ref = against[key] ??= y(more), v = c.spec, hi = v.parameter_enum ? v.parameter_enum.length - 1 : v.parameter_mmax, lo = v.parameter_mmin ?? 0, now = more[id] ?? base[id] ?? c.value, other = id === 'priority' ? 1 : Math.abs(hi - now) > Math.abs(now - lo) ? hi : lo
    const z = y({ ...more, [id]: other }), diff = dB(M.peak(z.map((x, i) => x - ref[i])) / M.peak(ref)); if (!(diff > -30)) quiet.push(`${id} ${diff.toFixed(0)}`)
  }
  assert.deepEqual(quiet, [])
})
test('the display shows the chord, the filter with a dot for each note, and a pad for each finger', () => {
  const d = ready(), paint = () => d.hero.paint(), rest = paint(); assert.match(rest, />Synth</); for (const s of ['Press', 'Slide', 'Side', 'Bright', 'Reson', 'Shake']) assert.ok(rest.includes(`>${s}<`), s)
  d.down(60, 100, 1); d.run(0.05); assert.match(paint(), />C3</); d.down(63, 100, 2).down(67, 100, 3).down(70, 100, 4); d.run(0.05); assert.match(paint(), />Cm7</); for (const n of ['C', 'Eb', 'G', 'Bb']) assert.ok(paint().includes(`>${n}<`), n)
  // The last place of a finger that stops moving is shown as well, although only 30 pictures a second are sent.
  d.press(20, 2); d.press(70, 2); d.press(127, 2); d.slide(100, 2); d.bend(1, 2); d.run(0.1); const i = d.poly.voices.indexOf(d.of(63)), v = d.hero.g.V; near(v[`v${i}`][1], 1, 0.01); assert.equal(v[`v${i}`][2], 1); near(v[`v${i}`][3], 100 / 127, 0.01); near(v[`c${i}`][0], 0.45, 0.001); above(v[`c${i}`][1], 0.2)
  let sent = 0; const show = d.hero.g.show; d.hero.g.show = (...a) => { sent++; show(...a) }; for (let k = 0; k < 1000; k++) { d.press(k % 128, 1); d.slide(k % 100, 3); d.run(0.001) } below(sent, 130, 'messages to the display in a second of two moving fingers'); above(sent, 40)
  const held = paint(); d.cc(64, 127); d.up(60, 1); d.run(0.05); assert.notEqual(paint(), held, 'only the pedal'); d.cc(64, 0); for (const [k, c] of [[63, 2], [67, 3], [70, 4]]) d.up(k, c); d.run(0.05); assert.match(paint(), />Synth</); assert.deepEqual(d.errors(), [])
  // Chord names, and settings at their ends.
  for (const [keys, name] of [[[48, 52, 55], 'C'], [[52, 55, 60], 'C/E'], [[50, 53, 57, 60, 64], 'Dm9'], [[55, 59, 62, 65], 'G7'], [[48, 55], 'C5'], [[48, 52, 57, 62, 67], 'C6/9'], [[48, 49, 50], '3 notes'], [[45, 48, 52, 55, 59], 'Am9']]) { const e = ready(); for (const k of keys) e.down(k); e.run(0.05); assert.ok(e.hero.paint().includes(`>${name}<`), name) }
  for (const [k, x] of [['cutoff', 30], ['cutoff', 18000], ['resonance', 100], ['filter_env', -100], ['slope', 1], ['tune', -24]]) { d.set(k, x); d.down(0, 127); d.down(127, 1); assert.ok(paint().length > 500 && !paint().includes('NaN'), k) }
})
test('it stays light: eight notes cost at most one and a half times what the piano with tines costs', () => {
  // Counted the same way as there: one for a plain step, five for a division or a root, fifteen for a sine or a power. Near an edge the waves cost more, so it matters how high the notes are.
  const steps = code => 1 / +/\bblock = (\d+);/.exec(code)[1], share = (k, s = {}) => c => { const d = 4 * hz(k) / (2 * SR), t = { hit: 0, un: 0, alive: 1, 'count <= 0': steps(voiceCode()), 'stage == 1 && env >= 1': 0, 'env <= 0': 0, 'f_stage == 1 && f_env >= 1': 0, 'z > e1': d, 'z < near1': d, 'z > e2': d, 'z < near2': d, ...s }; assert.ok(c in t, c); return t[c] }
  const bus = s => operations(busCode(), c => { const t = { awake: 1, 'count <= 0': steps(busCode()), fresh: 0, ...s }; assert.ok(c in t, c); return t[c] }).weighed, lfo = operations(sharedCode(), () => 0).weighed, chord = [43, 48, 52, 55, 59, 62, 65, 69], one = k => operations(voiceCode(), share(k)).weighed
  const eight = chord.reduce((s, k) => s + one(k), 0) + bus() + lfo, high = chord.reduce((s, k) => s + one(k + 24), 0) + bus() + lfo, many = [...chord, ...chord.map(k => k + 12), ...chord.map(k => k - 12)].reduce((s, k) => s + one(k), 0) + bus() + lfo, still = operations(voiceCode(), share(60, { alive: 0 })).weighed
  let other = 1605, from = 'its last count'; try { const f = open('tine_m'), gen = p => boxes(p).find(b => b.maxclass === 'codebox').code, v = gen(boxes(JSON.parse(Object.entries(f.files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher).find(b => b.varname === 'dsp').patcher), b = gen(boxes(f.doc.patcher).find(b => b.varname === 'bus').patcher); other = 8 * operations(v, c => ({ alive: 1, 'count <= 0': 1 / 64, ringing: 1 })[c] ?? 0).weighed + operations(b, c => ({ awake: 1, 'count <= 0': 1 / 32 })[c] ?? 0).weighed; from = 'counted now' } catch { /* not in this build */ }
  below(eight, 1.5 * other, 'eight notes'); below(high, 1.6 * other, 'eight notes two octaves higher'); below(many, 6600); below(bus({ awake: 0 }) + lfo, 170, 'at rest'); below(still, 10)
  console.log(`# weighed steps a sample: one voice ${one(60).toFixed(0)} at C3, ${one(96).toFixed(0)} at C6, awake but silent ${still.toFixed(0)}, muted 0; effects ${bus().toFixed(0)}, asleep ${bus({ awake: 0 }).toFixed(0)}; LFO ${lfo.toFixed(0)}; eight notes ${eight.toFixed(0)}, two octaves higher ${high.toFixed(0)}, twenty-four ${many.toFixed(0)}. The piano: eight notes ${other.toFixed(0)} (${from}), so this is ${(eight / other).toFixed(2)} times as much`)
})
test('every gesture is heard as it opens: press 6 dB or more, slide and wheel about 3, and none of them moves the level much', () => {
  const r = gestures(() => { const d = new Rig(); d.run(0.1); return d }); console.log('#', say(r)); assert.ok(r.press.colour > 6 && r.half.colour > 3 && r.up.colour > 3 && r.down.colour > 3 && r.wheel.colour > 3, say(r)); for (const g of ['press', 'up', 'down', 'wheel']) assert.ok(r[g].level > -3 && r[g].level < 6, `${g}: ${r[g].level} LU`)
})
test('in every preset press, slide up, slide down and wheel are heard, and no two presets sound alike', () => {
  const rows = bank(presets, p => () => { const d = new Rig(); d.choose(p.group, p.name); d.run(0.1); return d }, p => p.group === 'basses' ? [36] : ['Mono', 'Legato'].includes(p.values.mode) ? [67] : [55, 60, 64, 71], { plucks: { at: 0.12, listen: 0.4 } }); assert.deepEqual(dull(rows), [])
  const least = g => Math.min(...rows.map(r => Math.max(r[g].colour, Math.abs(r[g].level)))).toFixed(1); console.log(`# the weakest of ${rows.length} presets: press ${least('press')} dB, slide up ${least('up')}, down ${least('down')}, wheel ${least('wheel')}; the two most alike are ${Math.min(...rows.map(r => r.near[1])).toFixed(1)} dB apart`)
})
test('a key that goes down and up in one instant still sounds, as loud as one of 20 ms', () => {
  const go = (wait, v) => {
    const d = ready({ ...dry, touch: 100 }); d.down(60, v, 1)
    const attack = wait ? d.run(0.02) : null
    d.up(60, 1); const tail = d.run(wait ? 0.28 : 0.3)
    d.run(1); assert.equal(d.playing, 0)
    return wait ? tail.map((channel, i) => M.concat(attack[i], channel)) : tail
  }
  for (const v of [30, 100]) {
    const tap = go(false, v), held = go(true, v)
    above(top(tap), 0.01, `velocity ${v}`); assert.deepEqual(tap, held, `velocity ${v}`)
  }
  const d = ready(dry); d.down(60, 100, 1).up(60, 1).down(60, 100, 1); d.run(0.2); assert.equal(d.playing, 1); above(top(d.run(0.1)), 0.02)
})
test('whatever a finger is led to, the display moves, and not only for the newest note; it has room for 24 notes', () => {
  for (const [name, set, act] of [['press', {}, d => d.press(90, 1)], ['slide', {}, d => d.slide(100, 1)], ['side', {}, d => d.bend(1, 1)], ['strip', {}, d => d.bend(1)], ['wheel', {}, d => d.cc(1, 90)], ...Object.keys(GOAL).slice(1).filter(g => g !== 'Wobble').map(g => [g, { wheel_to: GOAL[g], wheel_amt: 100 }, d => d.cc(1, 110)])]) {
    const d = ready(set); d.slide(64, 1).slide(64, 2).down(48, 100, 1).down(60, 100, 2); d.run(0.1); const picture = () => { d.hero.g.M.level = 0.1; d.hero.g.M.limit = 0; return d.hero.paint() }, still = picture(); act(d); d.run(0.1); assert.notEqual(picture(), still, `${name} on the older of two notes`) }
  const d = ready(); for (let i = 0; i < 24; i++) d.down(30 + 3 * i, 100, 1 + i % 15); d.run(0.1); assert.equal(Object.keys(d.hero.g.V).filter(k => /^v\d+$/.test(k) && d.hero.g.V[k][0] > 0).length, 24); assert.doesNotThrow(() => d.hero.paint()); assert.deepEqual(d.errors(), [])
})
test('Live is told that the device takes MPE, and the last held chord is kept in the Set', () => { const { doc } = open('synth_lite'); assert.equal(doc.patcher.is_mpe, 1); assert.ok(JSON.stringify(doc).includes('Last Held Chord')) })
